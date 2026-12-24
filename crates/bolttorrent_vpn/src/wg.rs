//! A WireGuard tunnel inside the program.
//!
//! One task carries everything: datagrams of the server's are opened and given to the [`Stack`], what
//! the stack wants to send is sealed and sent. A tunnel says little of itself, and WireGuard is silent
//! when nothing is to be said, so a second task asks a name server behind the tunnel for something every
//! few seconds when it is quiet: only an answer from there means that the way is open.

use std::{
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::Context as _;
use boringtun::{
    noise::{Tunn, TunnResult, errors::WireGuardError},
    x25519::{PublicKey, StaticSecret},
};
use futures::future::BoxFuture;
use librqbit_dualstack_sockets::{VIRTUAL, VirtualListener, VirtualNet, VirtualState, VirtualStream, VirtualUdp};
use parking_lot::{Mutex, RwLock};
use tokio::{net::UdpSocket, task::JoinHandle, time::Instant as Then};

use crate::{conf::Conf, disguise::Dress, stack::Stack};

/// What the outer packet adds: a header of IPv6 and of UDP, WireGuard's own and its seal, and the
/// bytes that make the inside a multiple of 16.
const OVERHEAD: u16 = 80;
const USUAL_MTU: u16 = 1420;
/// A home router forgets a quiet connection after half a minute at the soonest.
const KEEPALIVE: u16 = 25;
/// Quiet for so long: ask.
const QUIET: Duration = Duration::from_secs(8);
/// Nothing for so long although asked: the way is shut.
const SHUT: Duration = Duration::from_secs(20);
/// Shut for so long: begin anew, the server can have moved and so can we.
const ANEW: Duration = Duration::from_secs(40);
const AGAIN: Duration = Duration::from_secs(5);
const SILENT: &str = "The VPN server does not answer";
/// When a VPN that opened no port is asked again.
const NO_PORT: Duration = Duration::from_secs(60);
/// Datagrams taken at once before the answers go out.
const BURST: usize = 128;
const UDP_BUFFER: usize = 4 << 20;

/// How a tunnel or a proxy is doing, for people.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Health {
    pub up: bool,
    /// How long an answer from behind it takes.
    pub round_trip: Option<Duration>,
    /// Why it is not up; None while the first try goes on.
    pub trouble: Option<String>,
}

#[derive(Debug, Default)]
struct Shared {
    health: Health,
    /// When something came from behind the tunnel, and since when keys are agreed.
    heard: Option<Instant>,
    agreed: bool,
    /// The port the VPN opened for us.
    port: Option<u16>,
}

pub struct Tunnel {
    system_name: String,
    name: RwLock<String>,
    conf: Conf,
    stack: Arc<Stack>,
    shared: Arc<Mutex<Shared>>,
    tasks: [JoinHandle<()>; 2],
}

impl std::fmt::Debug for Tunnel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tunnel").field("name", &*self.name.read()).field("conf", &self.conf).finish_non_exhaustive()
    }
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        self.tasks.iter().for_each(JoinHandle::abort);
        self.stack.end();
    }
}

impl Tunnel {
    /// Starts to connect, on the runtime it is called in, and goes on until it is dropped. `id` is what
    /// stays when `name` changes.
    pub fn start(id: &str, name: &str, conf: Conf) -> Arc<Self> {
        let dress = conf.disguise.clone().map(|d| {
            let own = PublicKey::from(&StaticSecret::from(conf.private_key));
            Arc::new(Dress::new(d, &conf.peer.public_key, own.as_bytes()))
        });
        let more = dress.as_ref().map_or(0, |d| d.overhead());
        let mtu = conf.mtu.unwrap_or(USUAL_MTU).min(1500 - OVERHEAD - more).max(576);
        let stack = Stack::new(conf.ipv4, conf.ipv6, mtu);
        let shared = Arc::new(Mutex::new(Shared::default()));
        Arc::new_cyclic(|me: &std::sync::Weak<Self>| {
            let carry = carry(conf.clone(), dress, stack.clone(), shared.clone());
            let watch = watch(me.clone(), shared.clone());
            Self {
                system_name: format!("{VIRTUAL}{id}"),
                name: RwLock::new(name.to_owned()),
                tasks: [tokio::spawn(carry), tokio::spawn(watch)],
                conf,
                stack,
                shared,
            }
        })
    }

    pub fn health(&self) -> Health {
        self.shared.lock().health.clone()
    }

    pub fn rename(&self, name: &str) {
        name.clone_into(&mut self.name.write());
    }

    pub fn conf(&self) -> &Conf {
        &self.conf
    }
}

impl VirtualNet for Tunnel {
    fn name(&self) -> String {
        self.name.read().clone()
    }

    fn system_name(&self) -> String {
        self.system_name.clone()
    }

    fn description(&self) -> &'static str {
        if self.conf.disguise.is_some() { "AmneziaWG tunnel" } else { "WireGuard tunnel" }
    }

    fn state(&self) -> VirtualState {
        let s = self.shared.lock();
        VirtualState {
            up: s.health.up,
            ipv4: self.conf.ipv4,
            ipv6: self.conf.ipv6,
            dns: self.conf.dns_servers(),
            udp: true,
            port: s.port,
        }
    }

    fn connect(&self, to: SocketAddr) -> BoxFuture<'static, io::Result<VirtualStream>> {
        let connecting = self.stack.connect(to);
        Box::pin(async move { Ok(Box::new(connecting?.await?) as VirtualStream) })
    }

    fn listen(&self, port: u16) -> io::Result<Arc<dyn VirtualListener>> {
        self.stack.listen(port)
    }

    fn udp(&self, port: u16) -> io::Result<Arc<dyn VirtualUdp>> {
        self.stack.udp(port)
    }
}

/// The server's address now, IPv4 before IPv6: it is what works in most homes.
async fn find(endpoint: &str) -> anyhow::Result<SocketAddr> {
    let found: Vec<_> = tokio::net::lookup_host(endpoint)
        .await
        .with_context(|| format!("The address of the VPN server is not known: {endpoint}"))?
        .collect();
    let first = found.iter().find(|a| a.is_ipv4()).or(found.first());
    first.copied().with_context(|| format!("The address of the VPN server is not known: {endpoint}"))
}

fn open_socket(to: &SocketAddr) -> anyhow::Result<UdpSocket> {
    let (domain, any): (_, IpAddr) = if to.is_ipv4() {
        (socket2::Domain::IPV4, Ipv4Addr::UNSPECIFIED.into())
    } else {
        (socket2::Domain::IPV6, Ipv6Addr::UNSPECIFIED.into())
    };
    let s = socket2::Socket::new(domain, socket2::Type::DGRAM, Some(socket2::Protocol::UDP))?;
    // As much as the system gives.
    let _ = s.set_recv_buffer_size(UDP_BUFFER);
    let _ = s.set_send_buffer_size(UDP_BUFFER);
    s.set_nonblocking(true)?;
    s.bind(&SocketAddr::new(any, 0).into())?;
    Ok(UdpSocket::from_std(s.into())?)
}

async fn carry(conf: Conf, dress: Option<Arc<Dress>>, stack: Arc<Stack>, shared: Arc<Mutex<Shared>>) {
    loop {
        shared.lock().agreed = false;
        let trouble = match carry_once(&conf, dress.as_deref(), &stack, &shared).await {
            Ok(()) => SILENT.to_owned(),
            Err(e) => format!("{e:#}"),
        };
        tracing::debug!("the tunnel begins anew: {trouble}");
        shared.lock().health.trouble = Some(trouble);
        tokio::time::sleep(AGAIN).await;
    }
}

struct Pump<'a> {
    tunn: Tunn,
    dress: Option<&'a Dress>,
    socket: UdpSocket,
    server: SocketAddr,
    /// Where a packet is sealed or opened.
    room: Vec<u8>,
}

impl Pump<'_> {
    /// Sends one message of WireGuard's own, in its dress if it has one. What the system does not take
    /// now is lost, as on any wire; TCP inside sends it again.
    fn send(&self, message: &[u8]) {
        let send = |p: &[u8]| {
            if let Err(e) = self.socket.try_send_to(p, self.server)
                && e.kind() != io::ErrorKind::WouldBlock
            {
                tracing::trace!("sending to the VPN server: {e}");
            }
        };
        match self.dress {
            Some(d) => d.on(message, send),
            None => send(message),
        }
    }

    fn seal(&mut self, packet: &[u8]) {
        let mut room = std::mem::take(&mut self.room);
        if let TunnResult::WriteToNetwork(m) = self.tunn.encapsulate(packet, &mut room) {
            self.send(m);
        }
        self.room = room;
    }

    fn greet(&mut self) {
        let mut room = std::mem::take(&mut self.room);
        if let TunnResult::WriteToNetwork(m) = self.tunn.format_handshake_initiation(&mut room, false) {
            self.send(m);
        }
        self.room = room;
    }

    /// Opens a datagram of the server's; the packet inside, if there is one.
    fn open(&mut self, datagram: &mut [u8], from: SocketAddr) -> Option<Vec<u8>> {
        let start = match self.dress {
            Some(d) => d.off(datagram)?,
            None => 0,
        };
        let mut room = std::mem::take(&mut self.room);
        let mut inside = None;
        match self.tunn.decapsulate(Some(from.ip()), &datagram[start..], &mut room) {
            TunnResult::WriteToNetwork(m) => {
                self.send(m);
                // Agreed on keys: what waited for them goes out.
                while let TunnResult::WriteToNetwork(m) = self.tunn.decapsulate(None, &[], &mut room) {
                    self.send(m);
                }
            }
            TunnResult::WriteToTunnelV4(p, _) | TunnResult::WriteToTunnelV6(p, _) => inside = Some(p.to_vec()),
            TunnResult::Err(e) => tracing::trace!("a datagram that is no message of the VPN server's: {e:?}"),
            TunnResult::Done => {}
        }
        self.room = room;
        inside
    }

    /// WireGuard's clocks. False: it has given up.
    fn tick(&mut self) -> bool {
        let mut room = std::mem::take(&mut self.room);
        let goes_on = match self.tunn.update_timers(&mut room) {
            TunnResult::WriteToNetwork(m) => {
                self.send(m);
                true
            }
            TunnResult::Err(WireGuardError::ConnectionExpired) => false,
            _ => true,
        };
        self.room = room;
        goes_on
    }
}

/// Until the server is silent for too long.
async fn carry_once(conf: &Conf, dress: Option<&Dress>, stack: &Arc<Stack>, shared: &Mutex<Shared>) -> anyhow::Result<()> {
    let server = find(&conf.peer.endpoint).await?;
    let tunn = Tunn::new(
        StaticSecret::from(conf.private_key),
        PublicKey::from(conf.peer.public_key),
        conf.peer.preshared_key,
        Some(conf.peer.keepalive.unwrap_or(KEEPALIVE)),
        rand::random_range(0..1 << 24),
        None,
    );
    let mut pump = Pump { tunn, dress, socket: open_socket(&server)?, server, room: vec![0; 1 << 16] };
    pump.greet();

    let began = Instant::now();
    let mut datagram = vec![0; 1 << 16];
    let mut clock = tokio::time::interval(Duration::from_millis(250));
    clock.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut next: Option<Then> = None;
    loop {
        let sleep = async {
            match next {
                Some(t) => tokio::time::sleep_until(t).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            r = pump.socket.readable() => r?,
            () = stack.work.notified() => {}
            () = sleep => {}
            _ = clock.tick() => {
                if !pump.tick() {
                    return Ok(());
                }
                let mut s = shared.lock();
                s.agreed = pump.tunn.time_since_last_handshake().is_some();
                if s.heard.map_or(began, |h| h.max(began)).elapsed() > ANEW {
                    return Ok(());
                }
            }
        }

        let mut inside = Vec::new();
        for _ in 0..BURST {
            match pump.socket.try_recv_from(&mut datagram) {
                Ok((n, from)) => inside.extend(pump.open(&mut datagram[..n], from)),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                // Windows tells here that an earlier packet was refused.
                Err(_) => {}
            }
        }
        if !inside.is_empty() {
            shared.lock().heard = Some(Instant::now());
            stack.take_in(inside.into_iter());
        }
        let wait = stack.think();
        let out = stack.take_out(BURST);
        let more = out.len() == BURST;
        for p in out {
            pump.seal(&p);
        }
        next = if more { Some(Then::now()) } else { wait.map(|w| Then::now() + w) };
    }
}

/// Keeps `health` true to what is.
async fn watch(me: std::sync::Weak<Tunnel>, shared: Arc<Mutex<Shared>>) {
    // When the port is asked for next, and how many times in a row nobody gave one.
    let (mut due, mut in_vain) = (Instant::now(), 0u32);
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let Some(net) = me.upgrade() else { continue };
        let (agreed, heard) = {
            let s = shared.lock();
            (s.agreed, s.heard)
        };
        let quiet = heard.map(|h| h.elapsed());
        let unknown = shared.lock().health.round_trip.is_none();
        if agreed && (unknown || quiet.is_none_or(|q| q > QUIET)) {
            let device = librqbit_dualstack_sockets::BindDevice::of_net(net.clone());
            let servers = [net.conf.dns_servers(), crate::public_dns(net.conf.ipv4.is_some())].concat();
            let trip = crate::ask::round_trip(&device, &servers).await;
            if trip.is_some() {
                shared.lock().health.round_trip = trip;
            }
        }
        let works = |s: &Shared| s.agreed && s.heard.is_some_and(|h| h.elapsed() < SHUT);
        let asked = works(&shared.lock());
        if asked && Instant::now() >= due {
            // Before anybody is let in, so that whoever listens begins at the right one.
            let device = librqbit_dualstack_sockets::BindDevice::of_net(net.clone());
            let given = crate::port::ask(&device, &crate::port::gateways(&net.conf)).await;
            let mut s = shared.lock();
            if given.is_some() {
                if s.port != given {
                    tracing::info!("the VPN \"{}\" opened port {}", net.name.read(), given.unwrap_or_default());
                }
                (s.port, in_vain) = (given, 0);
                due = Instant::now() + crate::port::AGAIN;
            } else {
                in_vain += 1;
                let had = s.port.is_some();
                // It is held for a while after the last time it was given: one lost answer is not the end.
                if in_vain > 3 {
                    s.port = None;
                }
                due = Instant::now() + if had { AGAIN } else { NO_PORT * in_vain.min(10) };
            }
        }
        let mut s = shared.lock();
        let up = works(&s) && (asked || s.health.up);
        if up != s.health.up {
            tracing::info!("the VPN connection \"{}\" is {}", net.name.read(), if up { "up" } else { "down" });
        }
        s.health.up = up;
        if up {
            s.health.trouble = None;
        } else {
            s.health.round_trip = None;
            // Another server, or the same one started anew, opens another.
            (s.port, due) = (None, Instant::now());
            if s.agreed {
                // Keys that were agreed on before it went silent say nothing of now.
                let says = if s.heard.is_none() { "The VPN server answers, but nothing comes through it" } else { SILENT };
                s.health.trouble = Some(says.to_owned());
            }
        }
    }
}
