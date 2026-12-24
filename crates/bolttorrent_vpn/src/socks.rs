//! A SOCKS5 proxy as a network: connections (`CONNECT`) and, where the proxy has them, datagrams (`UDP
//! ASSOCIATE`), so that DHT, uTP and UDP trackers work through it too. Nobody can come in through one.

use std::{
    collections::VecDeque,
    io::{self, IoSlice},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::{Arc, Weak},
    task::{Context, Poll, Waker},
    time::{Duration, Instant},
};

use anyhow::{Context as _, bail, ensure};
use futures::future::BoxFuture;
use librqbit_dualstack_sockets::{VIRTUAL, VirtualListener, VirtualNet, VirtualState, VirtualStream, VirtualUdp};
use parking_lot::{Mutex, RwLock};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::{TcpStream, UdpSocket},
    sync::mpsc,
    task::JoinHandle,
    time::timeout,
};

pub use crate::wg::Health;

/// How long the proxy itself may take, and what lies behind it.
const NEAR: Duration = Duration::from_secs(4);
const FAR: Duration = Duration::from_secs(20);
/// Between two looks whether it is there, and whether something comes through it.
const LOOK: Duration = Duration::from_secs(3);
const THROUGH: Duration = Duration::from_secs(15);
/// Datagrams that wait, each way.
const WAITING: usize = 512;

/// Where a proxy is and how it knows us.
#[derive(Clone, PartialEq, Eq)]
pub struct Address {
    pub host: String,
    pub port: u16,
    pub login: Option<(String, String)>,
}

impl std::fmt::Debug for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.host, self.port)
    }
}

/// What a proxy says when it does not do what it was asked for (RFC 1928).
fn refusal(code: u8) -> io::Error {
    let (kind, text) = match code {
        2 => (io::ErrorKind::PermissionDenied, "the proxy does not allow it"),
        3 => (io::ErrorKind::NetworkUnreachable, "the proxy finds no way there"),
        4 => (io::ErrorKind::HostUnreachable, "the proxy does not reach it"),
        5 => (io::ErrorKind::ConnectionRefused, "refused, says the proxy"),
        6 => (io::ErrorKind::TimedOut, "no answer, says the proxy"),
        7 => (io::ErrorKind::Unsupported, "the proxy cannot do that"),
        _ => (io::ErrorKind::Other, "the proxy failed"),
    };
    io::Error::new(kind, text)
}

const CONNECT: u8 = 1;
const ASSOCIATE: u8 = 3;

fn put_address(out: &mut Vec<u8>, a: &SocketAddr) {
    match a.ip() {
        IpAddr::V4(ip) => {
            out.push(1);
            out.extend(ip.octets());
        }
        IpAddr::V6(ip) => {
            out.push(4);
            out.extend(ip.octets());
        }
    }
    out.extend(a.port().to_be_bytes());
}

/// An address in front of the bytes of a datagram, and what follows it.
fn take_address(b: &[u8]) -> Option<(SocketAddr, &[u8])> {
    let (kind, b) = b.split_first()?;
    let (ip, b): (IpAddr, _) = match kind {
        1 => {
            let (ip, b) = b.split_first_chunk::<4>()?;
            (Ipv4Addr::from(*ip).into(), b)
        }
        4 => {
            let (ip, b) = b.split_first_chunk::<16>()?;
            (Ipv6Addr::from(*ip).to_canonical(), b)
        }
        _ => return None,
    };
    let (port, b) = b.split_first_chunk::<2>()?;
    Some((SocketAddr::new(ip, u16::from_be_bytes(*port)), b))
}

impl Address {
    /// Connected to the proxy, which knows us.
    async fn enter(&self) -> anyhow::Result<TcpStream> {
        let enter = async {
            let mut s = TcpStream::connect((self.host.as_str(), self.port)).await.context("The proxy is not there")?;
            let _ = s.set_nodelay(true);
            let hello: &[u8] = if self.login.is_some() { &[5, 2, 0, 2] } else { &[5, 1, 0] };
            s.write_all(hello).await?;
            let mut answer = [0; 2];
            s.read_exact(&mut answer).await?;
            ensure!(answer[0] == 5, "What answers there is no SOCKS5 proxy");
            match (answer[1], &self.login) {
                (0, _) => {}
                (2, Some((name, word))) => {
                    let mut m = vec![1];
                    for part in [name, word] {
                        m.push(u8::try_from(part.len()).context("The name or the password for the proxy is too long")?);
                        m.extend(part.as_bytes());
                    }
                    s.write_all(&m).await?;
                    s.read_exact(&mut answer).await?;
                    ensure!(answer[1] == 0, "The proxy does not take this name and password");
                }
                (2, None) => bail!("The proxy asks for a name and a password"),
                _ => bail!("The proxy wants to know us in a way BoltTorrent does not have"),
            }
            Ok(s)
        };
        timeout(NEAR, enter).await.context("The proxy does not answer")?
    }

    /// One request; the address in the answer.
    async fn request(&self, what: u8, about: SocketAddr) -> anyhow::Result<(TcpStream, SocketAddr)> {
        let mut s = self.enter().await?;
        let mut m = vec![5, what, 0];
        put_address(&mut m, &about);
        s.write_all(&m).await?;
        let answer = async {
            let mut head = [0; 4];
            s.read_exact(&mut head).await?;
            if head[1] != 0 {
                return Err(refusal(head[1]));
            }
            let mut rest = match head[3] {
                1 => vec![0; 6],
                4 => vec![0; 18],
                // A name: nothing here needs it.
                3 => vec![0; usize::from(s.read_u8().await?) + 2],
                _ => return Err(io::ErrorKind::InvalidData.into()),
            };
            s.read_exact(&mut rest).await?;
            rest.insert(0, head[3]);
            Ok(take_address(&rest).map_or_else(|| SocketAddr::from(([0, 0, 0, 0], 0)), |(a, _)| a))
        };
        let at = timeout(FAR, answer).await.context("The proxy does not answer")??;
        Ok((s, at))
    }
}

#[derive(Debug, Default)]
struct Shared {
    health: Health,
    /// None: not known yet.
    udp: Option<bool>,
}

pub struct Proxy {
    system_name: String,
    name: RwLock<String>,
    address: Address,
    shared: Arc<Mutex<Shared>>,
    task: JoinHandle<()>,
}

impl std::fmt::Debug for Proxy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Proxy").field("name", &*self.name.read()).field("address", &self.address).finish_non_exhaustive()
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Proxy {
    /// Watches the proxy, on the runtime it is called in, until it is dropped.
    pub fn start(id: &str, name: &str, address: Address) -> Arc<Self> {
        let shared = Arc::new(Mutex::new(Shared::default()));
        Arc::new_cyclic(|me: &Weak<Self>| Self {
            system_name: format!("{VIRTUAL}{id}"),
            name: RwLock::new(name.to_owned()),
            task: tokio::spawn(watch(me.clone(), address.clone(), shared.clone())),
            address,
            shared,
        })
    }

    pub fn health(&self) -> Health {
        self.shared.lock().health.clone()
    }

    /// Whether datagrams go through; None while it is not known.
    pub fn udp_goes(&self) -> Option<bool> {
        self.shared.lock().udp
    }

    pub fn rename(&self, name: &str) {
        name.clone_into(&mut self.name.write());
    }

    pub fn address(&self) -> &Address {
        &self.address
    }
}

/// Whether there is a SOCKS5 proxy that takes us, for the search of the VPN programs on this computer.
pub async fn is_there(address: &Address) -> bool {
    address.enter().await.is_ok()
}

impl VirtualNet for Proxy {
    fn name(&self) -> String {
        self.name.read().clone()
    }

    fn system_name(&self) -> String {
        self.system_name.clone()
    }

    fn description(&self) -> &'static str {
        "SOCKS5 proxy"
    }

    fn state(&self) -> VirtualState {
        let s = self.shared.lock();
        VirtualState {
            up: s.health.up,
            ipv4: Some(Ipv4Addr::UNSPECIFIED),
            ipv6: None,
            dns: crate::public_dns(true),
            udp: s.udp == Some(true),
            port: None,
        }
    }

    fn connect(&self, to: SocketAddr) -> BoxFuture<'static, io::Result<VirtualStream>> {
        let address = self.address.clone();
        Box::pin(async move {
            match address.request(CONNECT, to).await {
                Ok((s, _)) => Ok(Box::new(s) as VirtualStream),
                Err(e) => Err(e.downcast::<io::Error>().unwrap_or_else(|e| io::Error::other(format!("{e:#}")))),
            }
        })
    }

    fn listen(&self, port: u16) -> io::Result<Arc<dyn VirtualListener>> {
        Ok(Arc::new(Nobody(port)))
    }

    fn udp(&self, port: u16) -> io::Result<Arc<dyn VirtualUdp>> {
        let (send, to_send) = mpsc::channel(WAITING);
        let unread = Arc::new(Mutex::new(Unread::default()));
        let task = tokio::spawn(relay(self.address.clone(), to_send, unread.clone()));
        // The port others see is the proxy's own affair.
        Ok(Arc::new(Datagrams { addr: SocketAddr::from(([0, 0, 0, 0], port)), send, unread, task }))
    }
}

/// Nobody comes in through a proxy.
struct Nobody(u16);

impl VirtualListener for Nobody {
    fn port(&self) -> u16 {
        self.0
    }

    fn poll_accept(&self, _: &mut Context<'_>) -> Poll<io::Result<(VirtualStream, SocketAddr)>> {
        Poll::Pending
    }
}

#[derive(Default)]
struct Unread {
    list: VecDeque<(Vec<u8>, SocketAddr)>,
    reader: Option<Waker>,
}

struct Datagrams {
    addr: SocketAddr,
    send: mpsc::Sender<(Vec<u8>, SocketAddr)>,
    unread: Arc<Mutex<Unread>>,
    task: JoinHandle<()>,
}

impl Drop for Datagrams {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl VirtualUdp for Datagrams {
    fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    fn poll_recv_from(&self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<(usize, SocketAddr)>> {
        let mut u = self.unread.lock();
        let Some((bytes, from)) = u.list.pop_front() else {
            u.reader = Some(cx.waker().clone());
            return Poll::Pending;
        };
        let n = bytes.len().min(buf.len());
        buf[..n].copy_from_slice(&bytes[..n]);
        Poll::Ready(Ok((n, from)))
    }

    fn poll_send_to(&self, _: &mut Context<'_>, bufs: &[IoSlice<'_>], to: SocketAddr) -> Poll<io::Result<usize>> {
        // Full, or the proxy is away: lost, as on any wire.
        let bytes: Vec<u8> = bufs.iter().flat_map(|b| b.iter().copied()).collect();
        let n = bytes.len();
        let _ = self.send.try_send((bytes, to));
        Poll::Ready(Ok(n))
    }
}

/// Carries the datagrams of one socket for as long as it lives.
async fn relay(address: Address, mut to_send: mpsc::Receiver<(Vec<u8>, SocketAddr)>, unread: Arc<Mutex<Unread>>) {
    loop {
        if let Err(e) = relay_once(&address, &mut to_send, &unread).await {
            tracing::debug!("datagrams through the proxy: {e:#}");
        }
        tokio::time::sleep(LOOK).await;
        while to_send.try_recv().is_ok() {}
    }
}

/// Where the proxy takes datagrams, and the connection that keeps the place open.
async fn associate(address: &Address) -> anyhow::Result<(TcpStream, SocketAddr)> {
    let (control, at) = address.request(ASSOCIATE, SocketAddr::from(([0, 0, 0, 0], 0))).await?;
    // "Here", says a proxy that does not know its own address.
    let ip = if at.ip().is_unspecified() { control.peer_addr()?.ip() } else { at.ip() };
    Ok((control, SocketAddr::new(ip, at.port())))
}

async fn relay_once(
    address: &Address,
    to_send: &mut mpsc::Receiver<(Vec<u8>, SocketAddr)>,
    unread: &Mutex<Unread>,
) -> anyhow::Result<()> {
    let (mut control, at) = associate(address).await?;
    let any: IpAddr = if at.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let socket = UdpSocket::bind(SocketAddr::new(any, 0)).await?;
    let mut buf = vec![0; 1 << 16];
    let mut end = [0; 1];
    loop {
        tokio::select! {
            r = control.read(&mut end) => bail!("the proxy closed the connection ({r:?})"),
            m = to_send.recv() => {
                let Some((bytes, to)) = m else { return Ok(()) };
                let mut packet = vec![0, 0, 0];
                put_address(&mut packet, &to);
                packet.extend(bytes);
                let _ = socket.send_to(&packet, at).await;
            }
            r = socket.recv_from(&mut buf) => {
                // Windows tells here that an earlier packet was refused.
                let Ok((n, from)) = r else { continue };
                // Pieces of a datagram (the third byte) are sent by nobody.
                if from.port() != at.port() || n < 4 || buf[2] != 0 {
                    continue;
                }
                let Some((from, bytes)) = take_address(&buf[3..n]) else { continue };
                let mut u = unread.lock();
                if u.list.len() < 4 * WAITING {
                    u.list.push_back((bytes.to_vec(), from));
                }
                if let Some(w) = u.reader.take() {
                    w.wake();
                }
            }
        }
    }
}

/// Keeps `health` true to what is: the proxy is there, and something comes through it.
async fn watch(me: Weak<Proxy>, address: Address, shared: Arc<Mutex<Shared>>) {
    let mut through: Option<Instant> = None;
    loop {
        let there = address.enter().await;
        let mut trouble = there.as_ref().err().map(|e| e.to_string());
        if there.is_ok() && through.is_none_or(|t| t.elapsed() > THROUGH) {
            if shared.lock().udp.is_none() {
                let goes = associate(&address).await.is_ok();
                shared.lock().udp = Some(goes);
            }
            let Some(net) = me.upgrade() else { return };
            let device = librqbit_dualstack_sockets::BindDevice::of_net(net);
            match crate::ask::connection(&device, &crate::public_dns(true)).await {
                Some(trip) => {
                    shared.lock().health.round_trip = Some(trip);
                    through = Some(Instant::now());
                }
                None => {
                    through = None;
                    trouble = Some("The proxy is there, but nothing comes through it".to_owned());
                }
            }
        }
        if there.is_err() {
            through = None;
            // Another program can stand there next time.
            shared.lock().udp = None;
        }
        let up = trouble.is_none();
        {
            let mut s = shared.lock();
            if up != s.health.up {
                tracing::info!("the proxy {address:?} is {}", if up { "up" } else { "down" });
            }
            s.health.up = up;
            s.health.trouble = trouble;
            if !up {
                s.health.round_trip = None;
            }
        }
        tokio::time::sleep(LOOK).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use librqbit_dualstack_sockets::{BindDevice, BindOpts, ConnectOpts, UdpSocket as AnyUdp, register, tcp_connect};

    #[test]
    fn addresses_are_put_and_taken() {
        for a in ["1.2.3.4:5", "[2001:db8::1]:65535"] {
            let a: SocketAddr = a.parse().unwrap();
            let mut m = Vec::new();
            put_address(&mut m, &a);
            m.extend(b"rest");
            assert_eq!(take_address(&m), Some((a, &b"rest"[..])));
            for cut in 0..m.len() - 4 {
                assert_eq!(take_address(&m[..cut]), None);
            }
        }
    }

    /// A proxy that leads everybody to one name server of its own, whatever address was asked for, and
    /// counts the connections it made.
    async fn proxy(login: bool, udp: bool) -> (SocketAddr, JoinHandle<()>) {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = l.local_addr().unwrap();
        let task = tokio::spawn(async move {
            while let Ok((s, _)) = l.accept().await {
                tokio::spawn(async move { drop(serve(s, login, udp).await) });
            }
        });
        (at, task)
    }

    async fn serve(mut s: TcpStream, login: bool, udp: bool) -> io::Result<()> {
        let mut hello = vec![0; 2];
        s.read_exact(&mut hello).await?;
        let mut ways = vec![0; usize::from(hello[1])];
        s.read_exact(&mut ways).await?;
        if login {
            if !ways.contains(&2) {
                return s.write_all(&[5, 0xFF]).await;
            }
            s.write_all(&[5, 2]).await?;
            let mut m = [0; 2 + 2 + 1 + 4];
            s.read_exact(&mut m).await?;
            let right = m == *b"\x01\x02me\x04word";
            s.write_all(&[1, u8::from(!right)]).await?;
            if !right {
                return Ok(());
            }
        } else {
            s.write_all(&[5, 0]).await?;
        }
        let mut ask = [0; 10];
        s.read_exact(&mut ask).await?;
        match ask[1] {
            CONNECT => {
                s.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
                // A name server that knows nothing.
                loop {
                    let mut m = vec![0; usize::from(s.read_u16().await?)];
                    s.read_exact(&mut m).await?;
                    m[2] |= 0x80;
                    s.write_u16(u16::try_from(m.len()).unwrap()).await?;
                    s.write_all(&m).await?;
                }
            }
            ASSOCIATE if udp => {
                let u = UdpSocket::bind("127.0.0.1:0").await?;
                let port = u.local_addr()?.port().to_be_bytes();
                s.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, port[0], port[1]]).await?;
                let (mut buf, mut end) = (vec![0; 2000], [0; 1]);
                loop {
                    tokio::select! {
                        _ = s.read(&mut end) => return Ok(()),
                        r = u.recv_from(&mut buf) => {
                            let (n, from) = r?;
                            buf[10 + 2] |= 0x80;
                            u.send_to(&buf[..n], from).await?;
                        }
                    }
                }
            }
            _ => s.write_all(&[5, 7, 0, 1, 0, 0, 0, 0, 0, 0]).await,
        }
    }

    async fn until(what: &str, is: impl Fn() -> bool) {
        let began = Instant::now();
        while !is() {
            assert!(began.elapsed() < Duration::from_secs(20), "{what}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    #[tokio::test]
    async fn a_proxy_is_a_network() {
        for (login, udp) in [(false, true), (true, false)] {
            let (at, task) = proxy(login, udp).await;
            let known = login.then(|| ("me".to_owned(), "word".to_owned()));
            let address = Address { host: "127.0.0.1".into(), port: at.port(), login: known };
            assert!(is_there(&address).await);
            let net = Proxy::start("test-proxy", "Test", address.clone());
            let _known = register(net.clone());
            until("up", || net.health().up).await;
            assert_eq!(net.udp_goes(), Some(udp));
            let device = BindDevice::new_from_name("vpn:test-proxy").unwrap();

            let to = SocketAddr::from(([203, 0, 113, 5], 53));
            let mut s = tcp_connect(to, ConnectOpts { bind_device: Some(&device), ..Default::default() }).await.unwrap();
            s.write_all(&[0, 3, 1, 2, 3]).await.unwrap();
            let mut b = [0; 5];
            s.read_exact(&mut b).await.unwrap();
            assert_eq!(b, [0, 3, 1, 2, 0x83]);

            if udp {
                let u = AnyUdp::bind_udp("0.0.0.0:0".parse().unwrap(), BindOpts { device: Some(&device), ..Default::default() }).unwrap();
                let mut buf = [0; 100];
                // The way is made with the first datagram; one sent sooner may be lost, as anywhere.
                let (n, from) = loop {
                    u.send_to(b"abcd", to).await.unwrap();
                    if let Ok(r) = timeout(Duration::from_millis(300), u.recv_from(&mut buf)).await {
                        break r.unwrap();
                    }
                };
                assert_eq!((&buf[..n], from), (&b"ab\xe3d"[..], to));
            }

            task.abort();
            until("down", || !net.health().up).await;
            assert!(BindDevice::new_from_name("vpn:test-proxy").is_err());
            assert!(net.health().trouble.is_some());
        }
    }

    #[tokio::test]
    async fn a_wrong_password_and_a_wrong_program_are_said() {
        let (at, _task) = proxy(true, false).await;
        let mut address = Address { host: "127.0.0.1".into(), port: at.port(), login: None };
        assert!(!is_there(&address).await);
        address.login = Some(("me".into(), "work".into()));
        assert!(address.enter().await.unwrap_err().to_string().contains("password"));
        let web = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        address.port = web.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = web.accept().await {
                let _ = s.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await;
            }
        });
        assert!(address.enter().await.unwrap_err().to_string().contains("no SOCKS5"));
    }
}
