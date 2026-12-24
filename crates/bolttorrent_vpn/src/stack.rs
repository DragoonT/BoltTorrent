//! TCP and UDP over a tunnel of our own: what the system does for its adapters, done here for one that
//! the system does not know.
//!
//! TCP is smoltcp's. It has no queue of those who knock, so a socket is made for each when its first
//! packet comes. UDP is only a table of ports: a datagram is a header in front of the bytes, and a DHT
//! with a socket of smoltcp's would copy each of them twice.
//!
//! Whoever holds a socket works on the shared [`Inner`] and wakes the tunnel ([`Stack::work`]); the
//! tunnel puts packets in ([`Stack::take_in`]), lets the stack think ([`Stack::think`]) and carries
//! away what it wants to send ([`Stack::take_out`]).

use std::{
    collections::{HashMap, VecDeque},
    io::{self, IoSlice},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    pin::Pin,
    sync::{Arc, Weak},
    task::{Context, Poll, Waker},
    time::{Duration, Instant},
};

use librqbit_dualstack_sockets::{VirtualListener, VirtualStream, VirtualUdp};
use parking_lot::Mutex;
use smoltcp::{
    iface::{Config, Interface, SocketHandle, SocketSet},
    phy::{ChecksumCapabilities, Device, DeviceCapabilities, Medium, RxToken, TxToken},
    socket::tcp,
    wire::{HardwareAddress, IpCidr, IpProtocol, IpRepr, Ipv4Packet, Ipv6Packet, TcpPacket, UdpPacket, UdpRepr},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    sync::Notify,
};

/// What one connection may have on the way: 1 MB is 10 MB/s from a peer 100 ms away. The memory is the
/// system's until it is written to, and the ring begins at its start whenever it runs empty, so a
/// connection that is slow never takes it all.
const RX: usize = 1 << 20;
const TX: usize = 1 << 19;
/// Packets that wait to be sent; with more the connections wait too.
const OUT: usize = 512;
/// What a UDP socket may have unread, in bytes: as the system's would after uTP asked for more.
const UNREAD: usize = 4 << 20;
/// Who has knocked and was not let in yet, together.
const KNOCKING: usize = 256;
/// How long the other end may leave our bytes, or a goodbye, without an answer.
const SILENT: smoltcp::time::Duration = smoltcp::time::Duration::from_secs(60);
const GOODBYE: Duration = Duration::from_secs(15);

const FIRST_PORT: u16 = 49152;

type Key = (u16, SocketAddr);

pub(crate) struct Stack {
    inner: Mutex<Inner>,
    /// There is something for the tunnel to carry or for the stack to think about.
    pub(crate) work: Notify,
}

struct Inner {
    iface: Interface,
    wire: Wire,
    sockets: SocketSet<'static>,
    ipv4: Option<Ipv4Addr>,
    ipv6: Option<Ipv6Addr>,
    began: Instant,
    conns: HashMap<Key, SocketHandle>,
    listeners: HashMap<u16, Weak<Listening>>,
    knocking: Vec<(SocketHandle, Key, Instant)>,
    /// Nobody holds them any more; they say goodbye.
    leaving: Vec<(SocketHandle, Key, Instant)>,
    udp: HashMap<u16, Weak<Port>>,
    /// Who waits for room among the packets to send.
    waiting: Vec<Waker>,
    /// The tunnel is gone for good.
    over: bool,
}

/// The packets themselves, both ways.
struct Wire {
    rx: VecDeque<Vec<u8>>,
    tx: VecDeque<Vec<u8>>,
    mtu: usize,
}

struct In(Vec<u8>);
struct Out<'a>(&'a mut VecDeque<Vec<u8>>);

impl RxToken for In {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

impl TxToken for Out<'_> {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut packet = vec![0; len];
        let r = f(&mut packet);
        self.0.push_back(packet);
        r
    }
}

impl Device for Wire {
    type RxToken<'a> = In;
    type TxToken<'a> = Out<'a>;

    fn receive(&mut self, _: smoltcp::time::Instant) -> Option<(In, Out<'_>)> {
        let packet = self.rx.pop_front()?;
        Some((In(packet), Out(&mut self.tx)))
    }

    fn transmit(&mut self, _: smoltcp::time::Instant) -> Option<Out<'_>> {
        (self.tx.len() < OUT).then_some(Out(&mut self.tx))
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut c = DeviceCapabilities::default();
        c.medium = Medium::Ip;
        c.max_transmission_unit = self.mtu;
        c
    }
}

fn over() -> io::Error {
    io::Error::new(io::ErrorKind::NotConnected, "the VPN connection is over")
}

/// The two ends of a TCP or UDP packet and its flags, before anybody has looked at the rest.
fn ends(packet: &[u8]) -> Option<(IpProtocol, IpAddr, IpAddr, &[u8])> {
    match packet.first()? >> 4 {
        4 => {
            let p = Ipv4Packet::new_checked(packet).ok()?;
            // A piece of a packet: nothing here sends any that has to be cut.
            if p.more_frags() || p.frag_offset() != 0 {
                return None;
            }
            Some((p.next_header(), p.src_addr().into(), p.dst_addr().into(), p.payload()))
        }
        6 => {
            let p = Ipv6Packet::new_checked(packet).ok()?;
            Some((p.next_header(), p.src_addr().into(), p.dst_addr().into(), p.payload()))
        }
        _ => None,
    }
}

impl Inner {
    fn now(&self) -> smoltcp::time::Instant {
        smoltcp::time::Instant::from_micros(i64::try_from(self.began.elapsed().as_micros()).unwrap_or(i64::MAX))
    }

    fn own(&self, of: &SocketAddr) -> Option<IpAddr> {
        if of.is_ipv4() { self.ipv4.map(IpAddr::V4) } else { self.ipv6.map(IpAddr::V6) }
    }

    fn socket() -> tcp::Socket<'static> {
        let mut s = tcp::Socket::new(tcp::SocketBuffer::new(vec![0; RX]), tcp::SocketBuffer::new(vec![0; TX]));
        // Peers' messages are small and wait for each other.
        s.set_nagle_enabled(false);
        s.set_timeout(Some(SILENT));
        s.set_keep_alive(Some(SILENT));
        s
    }

    /// The first packet of somebody who comes to a port where we listen gets a socket to be taken by.
    fn knock(&mut self, port: u16, from: SocketAddr) {
        let listens = self.listeners.get(&port).is_some_and(|l| l.strong_count() > 0);
        if !listens || self.conns.contains_key(&(port, from)) || self.knocking.len() >= KNOCKING {
            return;
        }
        let mut socket = Self::socket();
        if socket.listen(port).is_ok() {
            let handle = self.sockets.add(socket);
            self.conns.insert((port, from), handle);
            self.knocking.push((handle, (port, from), Instant::now()));
        }
    }

    fn take_in(&mut self, packet: Vec<u8>) {
        let Some((kind, from, to, payload)) = ends(&packet) else { return };
        if self.ipv4.map(IpAddr::V4) != Some(to) && self.ipv6.map(IpAddr::V6) != Some(to) {
            return;
        }
        match kind {
            IpProtocol::Udp => {
                let Ok(udp) = UdpPacket::new_checked(payload) else { return };
                if let Some(port) = self.udp.get(&udp.dst_port()).and_then(Weak::upgrade) {
                    port.deliver(udp.payload(), SocketAddr::new(from, udp.src_port()));
                }
            }
            IpProtocol::Tcp => {
                let Ok(tcp) = TcpPacket::new_checked(payload) else { return };
                if tcp.syn() && !tcp.ack() {
                    self.knock(tcp.dst_port(), SocketAddr::new(from, tcp.src_port()));
                }
                self.wire.rx.push_back(packet);
            }
            IpProtocol::Icmp | IpProtocol::Icmpv6 => self.wire.rx.push_back(packet),
            _ => {}
        }
    }

    fn forget(&mut self, handle: SocketHandle, key: &Key) {
        self.sockets.remove(handle);
        self.conns.remove(key);
    }

    /// Who has been let in goes to the listener; who is gone is forgotten. The listeners it held are for
    /// the caller to let go of once nothing is locked: the last holder of one closes what waits in it.
    fn tidy(&mut self, stack: &Arc<Stack>) -> Vec<Arc<Listening>> {
        let mut held = Vec::new();
        for (handle, key, since) in std::mem::take(&mut self.knocking) {
            let socket = self.sockets.get_mut::<tcp::Socket>(handle);
            match socket.state() {
                tcp::State::Listen | tcp::State::SynReceived if since.elapsed() < GOODBYE => {
                    self.knocking.push((handle, key, since));
                }
                tcp::State::Established | tcp::State::CloseWait => {
                    if let Some(l) = self.listeners.get(&key.0).and_then(Weak::upgrade) {
                        l.arrived(Stream { stack: stack.clone(), handle, key, unseen: 0 }, key.1);
                        held.push(l);
                    } else {
                        socket.abort();
                        self.leaving.push((handle, key, since));
                    }
                }
                _ => self.forget(handle, &key),
            }
        }
        for (handle, key, since) in std::mem::take(&mut self.leaving) {
            let socket = self.sockets.get_mut::<tcp::Socket>(handle);
            // One that was cut off still has a last word to send.
            let said = match socket.state() {
                tcp::State::TimeWait => true,
                tcp::State::Closed => socket.remote_endpoint().is_none(),
                _ => false,
            };
            if said || since.elapsed() > 2 * GOODBYE {
                self.forget(handle, &key);
            } else {
                if since.elapsed() > GOODBYE {
                    socket.abort();
                }
                self.leaving.push((handle, key, since));
            }
        }
        self.listeners.retain(|_, l| l.strong_count() > 0);
        self.udp.retain(|_, u| u.strong_count() > 0);
        held
    }

    fn free_port(&self, taken: impl Fn(u16) -> bool) -> Option<u16> {
        (0..200).map(|_| rand::random_range(FIRST_PORT..=u16::MAX)).find(|p| !taken(*p))
    }
}

impl Stack {
    pub(crate) fn new(ipv4: Option<Ipv4Addr>, ipv6: Option<Ipv6Addr>, mtu: u16) -> Arc<Self> {
        let mut wire = Wire { rx: VecDeque::new(), tx: VecDeque::new(), mtu: usize::from(mtu) };
        let mut config = Config::new(HardwareAddress::Ip);
        config.random_seed = rand::random();
        let mut iface = Interface::new(config, &mut wire, smoltcp::time::Instant::ZERO);
        iface.update_ip_addrs(|all| {
            // Everything beyond is through the tunnel, whatever the file calls the size of its network.
            all.extend(ipv4.map(|ip| IpCidr::new(ip.into(), 32)));
            all.extend(ipv6.map(|ip| IpCidr::new(ip.into(), 128)));
        });
        if let Some(ip) = ipv4 {
            let _ = iface.routes_mut().add_default_ipv4_route(ip);
        }
        if let Some(ip) = ipv6 {
            let _ = iface.routes_mut().add_default_ipv6_route(ip);
        }
        Arc::new(Self {
            inner: Mutex::new(Inner {
                iface,
                wire,
                sockets: SocketSet::new(Vec::new()),
                ipv4,
                ipv6,
                began: Instant::now(),
                conns: HashMap::new(),
                listeners: HashMap::new(),
                knocking: Vec::new(),
                leaving: Vec::new(),
                udp: HashMap::new(),
                waiting: Vec::new(),
                over: false,
            }),
            work: Notify::new(),
        })
    }

    pub(crate) fn take_in(&self, packets: impl Iterator<Item = Vec<u8>>) {
        let mut inner = self.inner.lock();
        for p in packets {
            inner.take_in(p);
        }
    }

    /// Lets TCP answer, send and give up. How long nothing will be to do unless somebody wakes it.
    pub(crate) fn think(self: &Arc<Self>) -> Option<Duration> {
        let mut inner = self.inner.lock();
        let now = inner.now();
        let Inner { iface, wire, sockets, .. } = &mut *inner;
        iface.poll(now, wire, sockets);
        let held = inner.tidy(self);
        let Inner { iface, sockets, .. } = &mut *inner;
        let delay = iface.poll_delay(now, sockets).map(Into::into);
        drop(inner);
        drop(held);
        delay
    }

    /// Up to `most` packets that have to go out.
    pub(crate) fn take_out(&self, most: usize) -> Vec<Vec<u8>> {
        let mut inner = self.inner.lock();
        let n = inner.wire.tx.len().min(most);
        let out = inner.wire.tx.drain(..n).collect();
        if inner.wire.tx.len() < OUT {
            inner.waiting.drain(..).for_each(Waker::wake);
        }
        out
    }

    /// The tunnel is gone and does not come back: whoever holds a socket hears of it.
    pub(crate) fn end(&self) {
        let mut inner = self.inner.lock();
        inner.over = true;
        for (_, socket) in inner.sockets.iter_mut() {
            let smoltcp::socket::Socket::Tcp(s) = socket;
            s.abort();
        }
        inner.waiting.drain(..).for_each(Waker::wake);
        for port in inner.udp.values().filter_map(Weak::upgrade) {
            port.unread.lock().wake();
        }
        let held: Vec<_> = inner.listeners.values().filter_map(Weak::upgrade).collect();
        drop(inner);
        for l in held {
            l.queue.lock().wake();
        }
    }

    pub(crate) fn connect(self: &Arc<Self>, to: SocketAddr) -> io::Result<Connecting> {
        let mut inner = self.inner.lock();
        if inner.over {
            return Err(over());
        }
        let own = inner.own(&to).ok_or(io::ErrorKind::NetworkUnreachable)?;
        let port = inner.free_port(|p| inner.conns.contains_key(&(p, to))).ok_or(io::ErrorKind::AddrInUse)?;
        let mut socket = Inner::socket();
        socket
            .connect(inner.iface.context(), (smoltcp::wire::IpAddress::from(to.ip()), to.port()), (own, port))
            .map_err(|e| io::Error::other(e.to_string()))?;
        let handle = inner.sockets.add(socket);
        inner.conns.insert((port, to), handle);
        drop(inner);
        self.work.notify_one();
        Ok(Connecting(Some(Stream { stack: self.clone(), handle, key: (port, to), unseen: 0 })))
    }

    pub(crate) fn listen(self: &Arc<Self>, port: u16) -> io::Result<Arc<dyn VirtualListener>> {
        let mut inner = self.inner.lock();
        if inner.over {
            return Err(over());
        }
        let taken = |p| inner.listeners.get(&p).is_some_and(|l| l.strong_count() > 0);
        let port = if port == 0 { inner.free_port(taken).ok_or(io::ErrorKind::AddrInUse)? } else { port };
        if inner.listeners.get(&port).is_some_and(|l| l.strong_count() > 0) {
            return Err(io::ErrorKind::AddrInUse.into());
        }
        let l = Arc::new(Listening { stack: Arc::downgrade(self), port, queue: Default::default() });
        inner.listeners.insert(port, Arc::downgrade(&l));
        Ok(l)
    }

    pub(crate) fn udp(self: &Arc<Self>, port: u16) -> io::Result<Arc<dyn VirtualUdp>> {
        let mut inner = self.inner.lock();
        if inner.over {
            return Err(over());
        }
        let taken = |p| inner.udp.get(&p).is_some_and(|l| l.strong_count() > 0);
        let port = if port == 0 { inner.free_port(taken).ok_or(io::ErrorKind::AddrInUse)? } else { port };
        if inner.udp.get(&port).is_some_and(|l| l.strong_count() > 0) {
            return Err(io::ErrorKind::AddrInUse.into());
        }
        let own = inner.ipv4.map(IpAddr::V4).or(inner.ipv6.map(IpAddr::V6)).unwrap_or(Ipv4Addr::UNSPECIFIED.into());
        let p = Arc::new(Port { stack: self.clone(), addr: SocketAddr::new(own, port), unread: Default::default() });
        inner.udp.insert(port, Arc::downgrade(&p));
        Ok(p)
    }

    fn poll_send_udp(&self, cx: &mut Context<'_>, port: u16, bufs: &[IoSlice<'_>], to: SocketAddr) -> Poll<io::Result<usize>> {
        let mut inner = self.inner.lock();
        if inner.over {
            return Poll::Ready(Err(over()));
        }
        let Some(own) = inner.own(&to) else {
            return Poll::Ready(Err(io::ErrorKind::NetworkUnreachable.into()));
        };
        if inner.wire.tx.len() >= OUT {
            inner.waiting.push(cx.waker().clone());
            return Poll::Pending;
        }
        let len = bufs.iter().map(|b| b.len()).sum();
        let udp = UdpRepr { src_port: port, dst_port: to.port() };
        let ip = IpRepr::new(own.into(), to.ip().into(), IpProtocol::Udp, udp.header_len() + len, 64);
        // As the system says it of an adapter: uTP learns from it how much goes into one packet.
        if ip.buffer_len() > inner.wire.mtu {
            return Poll::Ready(Err(too_big()));
        }
        let mut packet = vec![0; ip.buffer_len()];
        let sums = ChecksumCapabilities::default();
        ip.emit(&mut packet[..], &sums);
        let mut body = UdpPacket::new_unchecked(&mut packet[ip.header_len()..]);
        let fill = |mut into: &mut [u8]| {
            for b in bufs {
                let (head, rest) = into.split_at_mut(b.len());
                head.copy_from_slice(b);
                into = rest;
            }
        };
        udp.emit(&mut body, &own.into(), &to.ip().into(), len, fill, &sums);
        inner.wire.tx.push_back(packet);
        drop(inner);
        self.work.notify_one();
        Poll::Ready(Ok(len))
    }
}

/// "Message too long", by the number each system has for it.
fn too_big() -> io::Error {
    #[cfg(windows)]
    let number = 10040;
    #[cfg(target_os = "macos")]
    let number = 40;
    #[cfg(not(any(windows, target_os = "macos")))]
    let number = 90;
    io::Error::from_raw_os_error(number)
}

/// Things that wait for one reader.
struct Waiting<T> {
    list: VecDeque<T>,
    size: usize,
    reader: Option<Waker>,
}

impl<T> Default for Waiting<T> {
    fn default() -> Self {
        Self { list: VecDeque::new(), size: 0, reader: None }
    }
}

impl<T> Waiting<T> {
    fn wake(&mut self) {
        if let Some(w) = self.reader.take() {
            w.wake();
        }
    }
}

struct Listening {
    stack: Weak<Stack>,
    port: u16,
    queue: Mutex<Waiting<(Stream, SocketAddr)>>,
}

impl Listening {
    fn arrived(&self, stream: Stream, from: SocketAddr) {
        let mut q = self.queue.lock();
        q.list.push_back((stream, from));
        q.wake();
    }
}

impl VirtualListener for Listening {
    fn port(&self) -> u16 {
        self.port
    }

    fn poll_accept(&self, cx: &mut Context<'_>) -> Poll<io::Result<(VirtualStream, SocketAddr)>> {
        let mut q = self.queue.lock();
        if let Some((stream, from)) = q.list.pop_front() {
            return Poll::Ready(Ok((Box::new(stream), from)));
        }
        q.reader = Some(cx.waker().clone());
        drop(q);
        if self.stack.upgrade().is_none_or(|s| s.inner.lock().over) {
            return Poll::Ready(Err(over()));
        }
        Poll::Pending
    }
}

struct Port {
    stack: Arc<Stack>,
    addr: SocketAddr,
    unread: Mutex<Waiting<(Vec<u8>, SocketAddr)>>,
}

impl Port {
    fn deliver(&self, bytes: &[u8], from: SocketAddr) {
        let mut u = self.unread.lock();
        if u.size + bytes.len() > UNREAD {
            return;
        }
        u.size += bytes.len();
        u.list.push_back((bytes.to_vec(), from));
        u.wake();
    }
}

impl VirtualUdp for Port {
    fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    fn poll_recv_from(&self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<(usize, SocketAddr)>> {
        let mut u = self.unread.lock();
        if let Some((bytes, from)) = u.list.pop_front() {
            u.size -= bytes.len();
            let n = bytes.len().min(buf.len());
            buf[..n].copy_from_slice(&bytes[..n]);
            return Poll::Ready(Ok((n, from)));
        }
        u.reader = Some(cx.waker().clone());
        drop(u);
        if self.stack.inner.lock().over {
            return Poll::Ready(Err(over()));
        }
        Poll::Pending
    }

    fn poll_send_to(&self, cx: &mut Context<'_>, bufs: &[IoSlice<'_>], to: SocketAddr) -> Poll<io::Result<usize>> {
        self.stack.poll_send_udp(cx, self.addr.port(), bufs, to)
    }
}

/// A connection that is being made.
pub(crate) struct Connecting(Option<Stream>);

impl Future for Connecting {
    type Output = io::Result<Stream>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let stream = self.0.as_ref().expect("not asked again after its answer");
        let state = {
            let mut inner = stream.stack.inner.lock();
            let socket = inner.sockets.get_mut::<tcp::Socket>(stream.handle);
            socket.register_send_waker(cx.waker());
            socket.state()
        };
        match state {
            tcp::State::SynSent | tcp::State::SynReceived => Poll::Pending,
            tcp::State::Closed => {
                self.0 = None;
                Poll::Ready(Err(io::ErrorKind::ConnectionRefused.into()))
            }
            _ => Poll::Ready(Ok(self.0.take().expect("there a moment ago"))),
        }
    }
}

pub(crate) struct Stream {
    stack: Arc<Stack>,
    handle: SocketHandle,
    key: Key,
    /// Read since the other end was told how much room there is.
    unseen: usize,
}

impl Stream {
    fn with<R>(&self, f: impl FnOnce(&mut tcp::Socket<'static>) -> R) -> R {
        f(self.stack.inner.lock().sockets.get_mut::<tcp::Socket>(self.handle))
    }
}

impl AsyncRead for Stream {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let r: Poll<io::Result<usize>> = self.with(|s| {
            if s.can_recv() {
                let n = s.recv_slice(buf.initialize_unfilled()).unwrap_or(0);
                return Poll::Ready(Ok(n));
            }
            match s.state() {
                // It said goodbye and everything is read. A connection that broke has no goodbye.
                tcp::State::CloseWait | tcp::State::LastAck | tcp::State::Closing | tcp::State::TimeWait => Poll::Ready(Ok(0)),
                tcp::State::Closed => Poll::Ready(Err(io::ErrorKind::ConnectionReset.into())),
                _ => {
                    s.register_recv_waker(cx.waker());
                    Poll::Pending
                }
            }
        });
        let n = std::task::ready!(r)?;
        buf.advance(n);
        self.unseen += n;
        if self.unseen >= RX / 8 {
            self.unseen = 0;
            self.stack.work.notify_one();
        }
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Stream {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        self.poll_write_vectored(cx, &[IoSlice::new(buf)])
    }

    fn poll_write_vectored(self: Pin<&mut Self>, cx: &mut Context<'_>, bufs: &[IoSlice<'_>]) -> Poll<io::Result<usize>> {
        let r = self.with(|s| {
            if !s.may_send() {
                return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
            }
            let mut sent = 0;
            for b in bufs.iter().filter(|b| !b.is_empty()) {
                let n = s.send_slice(b).unwrap_or(0);
                sent += n;
                if n < b.len() {
                    break;
                }
            }
            if sent == 0 && bufs.iter().any(|b| !b.is_empty()) {
                s.register_send_waker(cx.waker());
                return Poll::Pending;
            }
            Poll::Ready(Ok(sent))
        });
        if r.is_ready() {
            self.stack.work.notify_one();
        }
        r
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.with(tcp::Socket::close);
        self.stack.work.notify_one();
        Poll::Ready(Ok(()))
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let mut inner = self.stack.inner.lock();
        let socket = inner.sockets.get_mut::<tcp::Socket>(self.handle);
        // Unread bytes at a goodbye: the other end is told that nobody will read them.
        if socket.can_recv() { socket.abort() } else { socket.close() }
        inner.leaving.push((self.handle, self.key, Instant::now()));
        drop(inner);
        self.stack.work.notify_one();
    }
}
