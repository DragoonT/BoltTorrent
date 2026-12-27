//! BoltTorrent: networks of our own that stand in place of an adapter.
//!
//! A WireGuard tunnel inside the program and a proxy on this computer are both a way out for one
//! program only: no adapter of the system's belongs to them. Here each is a [`VirtualNet`], found by
//! [`BindDevice`](crate::BindDevice) under its name like an adapter, and the sockets of a session
//! bound to it are its own. Whoever asks a virtual device for a socket of the system's gets an error
//! (`BindDevice::bind_sref`), so nothing can leave past it.

use std::{
    io::{self, IoSlice},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use futures::future::BoxFuture;
use parking_lot::RwLock;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::bind_device::AdapterSummary;

/// The system's names of such networks begin with it; no adapter's does.
pub const VIRTUAL: &str = "vpn:";

/// Their interface numbers begin here: far above what a system gives out.
const FIRST_INDEX: u32 = 0x7f00_0000;

pub trait Duplex: AsyncRead + AsyncWrite + Send + Sync + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Sync + Unpin> Duplex for T {}

/// A connection over a virtual network.
pub type VirtualStream = Box<dyn Duplex>;

/// What one of them is at this moment, as an adapter would say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualState {
    /// Traffic can go through it now. While it cannot, it is an adapter that is down.
    pub up: bool,
    /// Its address there. `0.0.0.0`: IPv4 goes through, and nobody says with what address (a proxy).
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
    /// The DNS servers behind it.
    pub dns: Vec<SocketAddr>,
    /// Datagrams go through too: a proxy can be for connections only.
    pub udp: bool,
    /// The port that the VPN opened for us at its end: whoever listens, listens there.
    pub port: Option<u16>,
}

pub trait VirtualNet: Send + Sync + std::fmt::Debug + 'static {
    /// The name people know it by.
    fn name(&self) -> String;
    /// `vpn:` and an identifier that stays when the name changes.
    fn system_name(&self) -> String;
    /// What it is, in the words of an adapter's driver ("WireGuard tunnel").
    fn description(&self) -> &'static str;
    fn state(&self) -> VirtualState;
    fn connect(&self, to: SocketAddr) -> BoxFuture<'static, io::Result<VirtualStream>>;
    /// Whoever comes to `port` of its address; port 0: any free one.
    fn listen(&self, port: u16) -> io::Result<Arc<dyn VirtualListener>>;
    fn udp(&self, port: u16) -> io::Result<Arc<dyn VirtualUdp>>;
}

pub trait VirtualListener: Send + Sync {
    fn port(&self) -> u16;
    fn poll_accept(&self, cx: &mut Context<'_>) -> Poll<io::Result<(VirtualStream, SocketAddr)>>;
}

pub trait VirtualUdp: Send + Sync {
    fn local_addr(&self) -> SocketAddr;
    fn poll_recv_from(&self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<(usize, SocketAddr)>>;
    fn poll_send_to(&self, cx: &mut Context<'_>, bufs: &[IoSlice<'_>], to: SocketAddr) -> Poll<io::Result<usize>>;
}

struct Known {
    index: u32,
    net: Arc<dyn VirtualNet>,
}

static NETS: RwLock<Vec<Known>> = RwLock::new(Vec::new());

/// Makes `net` known to [`BindDevice::new_from_name`](crate::BindDevice::new_from_name) and
/// [`list_adapters`](crate::list_adapters) until the answer is dropped. One with the same system name
/// takes the place of the one before it, with a number of its own: whoever is bound to the old one
/// sees another adapter.
pub fn register(net: Arc<dyn VirtualNet>) -> Registration {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(FIRST_INDEX);
    let index = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let name = net.system_name();
    let mut nets = NETS.write();
    nets.retain(|k| k.net.system_name() != name);
    nets.push(Known { index, net });
    Registration { index }
}

/// Keeps a virtual network known.
#[derive(Debug)]
pub struct Registration {
    index: u32,
}

impl Drop for Registration {
    fn drop(&mut self) {
        NETS.write().retain(|k| k.index != self.index);
    }
}

pub(crate) fn find(wanted: &str) -> Option<(u32, Arc<dyn VirtualNet>)> {
    let wanted = wanted.trim();
    if !wanted.starts_with(VIRTUAL) {
        return None;
    }
    NETS.read().iter().find(|k| k.net.system_name() == wanted).map(|k| (k.index, k.net.clone()))
}

/// The network of ours with this interface number: its system name, and what it is now. None: the number
/// is an adapter's of the system's, or nobody's any more.
pub fn virtual_net(index: u32) -> Option<(String, VirtualState)> {
    if index < FIRST_INDEX {
        return None;
    }
    let net = NETS.read().iter().find(|k| k.index == index).map(|k| k.net.clone())?;
    Some((net.system_name(), net.state()))
}

/// They in the list of adapters.
pub(crate) fn summaries() -> Vec<AdapterSummary> {
    let nets: Vec<_> = NETS.read().iter().map(|k| (k.index, k.net.clone())).collect();
    nets.into_iter()
        .map(|(index, net)| {
            let state = net.state();
            let all = state.ipv4.map(IpAddr::V4).into_iter().chain(state.ipv6.map(IpAddr::V6));
            AdapterSummary {
                name: net.name(),
                guid: net.system_name(),
                description: net.description().to_owned(),
                internal: false,
                ipv4_metric: u32::MAX,
                dns_servers: state.dns,
                index,
                up: state.up,
                ipv4: state.ipv4.into_iter().collect(),
                ipv6: state.ipv6.into_iter().collect(),
                all_addresses: all.collect(),
                ipv6_index: index,
                of_ours: true,
            }
        })
        .collect()
}

/// A TCP connection: the system's, or one over a virtual network.
pub enum TcpStream {
    System(tokio::net::TcpStream),
    Virtual(VirtualStream),
}

impl std::fmt::Debug for TcpStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::System(s) => s.fmt(f),
            Self::Virtual(_) => f.write_str("TcpStream over a virtual network"),
        }
    }
}

impl TcpStream {
    pub fn set_nodelay(&self, on: bool) -> io::Result<()> {
        match self {
            Self::System(s) => s.set_nodelay(on),
            // Theirs never waits (`tunnel::stack`, a proxy's own socket).
            Self::Virtual(_) => Ok(()),
        }
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        match self {
            Self::System(s) => s.local_addr(),
            Self::Virtual(_) => Err(io::ErrorKind::Unsupported.into()),
        }
    }
}

impl AsyncRead for TcpStream {
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::System(s) => Pin::new(s).poll_read(cx, buf),
            Self::Virtual(s) => Pin::new(s).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for TcpStream {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        match self.get_mut() {
            Self::System(s) => Pin::new(s).poll_write(cx, buf),
            Self::Virtual(s) => Pin::new(s).poll_write(cx, buf),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::System(s) => Pin::new(s).poll_flush(cx),
            Self::Virtual(s) => Pin::new(s).poll_flush(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::System(s) => Pin::new(s).poll_shutdown(cx),
            Self::Virtual(s) => Pin::new(s).poll_shutdown(cx),
        }
    }

    fn poll_write_vectored(self: Pin<&mut Self>, cx: &mut Context<'_>, bufs: &[IoSlice<'_>]) -> Poll<io::Result<usize>> {
        match self.get_mut() {
            Self::System(s) => Pin::new(s).poll_write_vectored(cx, bufs),
            Self::Virtual(s) => Pin::new(s).poll_write_vectored(cx, bufs),
        }
    }

    fn is_write_vectored(&self) -> bool {
        match self {
            Self::System(s) => s.is_write_vectored(),
            Self::Virtual(s) => s.is_write_vectored(),
        }
    }
}

/// A TCP listener: the system's, or one of a virtual network.
pub enum TcpListener {
    System(crate::socket::MaybeDualstackSocket<tokio::net::TcpListener>),
    Virtual { listener: Arc<dyn VirtualListener>, addr: SocketAddr },
}

impl TcpListener {
    pub fn bind_tcp(addr: SocketAddr, opts: crate::BindOpts) -> crate::Result<Self> {
        let Some(net) = opts.device.and_then(crate::BindDevice::virtual_net) else {
            return crate::socket::MaybeDualstackSocket::<tokio::net::TcpListener>::bind_tcp(addr, opts).map(Self::System);
        };
        let listener = net.listen(addr.port()).map_err(crate::Error::Bind)?;
        let addr = own_address(&net.state(), addr, listener.port());
        Ok(Self::Virtual { listener, addr })
    }

    pub fn bind_addr(&self) -> SocketAddr {
        match self {
            Self::System(s) => s.bind_addr(),
            Self::Virtual { addr, .. } => *addr,
        }
    }

    pub fn is_dualstack(&self) -> bool {
        matches!(self, Self::System(s) if s.is_dualstack())
    }

    pub async fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        match self {
            Self::System(s) => s.accept().await.map(|(s, addr)| (TcpStream::System(s), addr)),
            Self::Virtual { listener, .. } => {
                let (s, addr) = std::future::poll_fn(|cx| listener.poll_accept(cx)).await?;
                Ok((TcpStream::Virtual(s), addr))
            }
        }
    }
}

/// Where a socket of a virtual network stands: at the network's own address. A network that has none
/// (a proxy does not tell it) stands at the address asked for, with the port it has.
pub(crate) fn own_address(state: &VirtualState, asked: SocketAddr, port: u16) -> SocketAddr {
    let own = match asked {
        SocketAddr::V6(_) if state.ipv6.is_some() => state.ipv6.map(IpAddr::V6),
        _ => state.ipv4.map(IpAddr::V4),
    };
    SocketAddr::new(own.unwrap_or(asked.ip()), port)
}

/// A UDP socket: the system's (a pair of them where one cannot do both families), or one of a virtual
/// network.
pub enum UdpSocket {
    System(crate::socket::MaybeDualstackSocket<tokio::net::UdpSocket>),
    Virtual { socket: Arc<dyn VirtualUdp>, addr: SocketAddr, v6: bool },
}

impl UdpSocket {
    pub fn bind_udp(addr: SocketAddr, opts: crate::BindOpts) -> crate::Result<Self> {
        let Some(net) = opts.device.and_then(crate::BindDevice::virtual_net) else {
            return crate::socket::MaybeDualstackSocket::<tokio::net::UdpSocket>::bind_udp(addr, opts).map(Self::System);
        };
        let socket = net.udp(addr.port()).map_err(crate::Error::Bind)?;
        let state = net.state();
        let addr = own_address(&state, addr, socket.local_addr().port());
        Ok(Self::Virtual { socket, addr, v6: state.ipv6.is_some() })
    }

    /// The system's socket. None: this one has none.
    pub fn socket(&self) -> Option<&tokio::net::UdpSocket> {
        match self {
            Self::System(s) => Some(s.socket()),
            Self::Virtual { .. } => None,
        }
    }

    /// The system's second one, for IPv4, where one cannot do both families.
    pub fn v4_socket(&self) -> Option<&tokio::net::UdpSocket> {
        match self {
            Self::System(s) => s.v4_socket(),
            Self::Virtual { .. } => None,
        }
    }

    pub fn bind_addr(&self) -> SocketAddr {
        match self {
            Self::System(s) => s.bind_addr(),
            Self::Virtual { addr, .. } => *addr,
        }
    }

    pub fn is_dualstack(&self) -> bool {
        match self {
            Self::System(s) => s.is_dualstack(),
            Self::Virtual { v6, .. } => *v6,
        }
    }

    /// Whether there is a way for addresses of this family.
    pub fn can_send_to(&self, target: &SocketAddr) -> bool {
        match self {
            Self::System(s) => s.can_send_to(target),
            Self::Virtual { v6, .. } => *v6 || target.is_ipv4(),
        }
    }

    pub async fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        match self {
            Self::System(s) => s.recv_from(buf).await,
            Self::Virtual { socket, .. } => std::future::poll_fn(|cx| socket.poll_recv_from(cx, buf)).await,
        }
    }

    pub async fn send_to(&self, buf: &[u8], target: SocketAddr) -> io::Result<usize> {
        match self {
            Self::System(s) => s.send_to(buf, target).await,
            Self::Virtual { socket, .. } => {
                std::future::poll_fn(|cx| socket.poll_send_to(cx, &[IoSlice::new(buf)], target)).await
            }
        }
    }

    pub fn poll_send_to(&self, cx: &mut Context<'_>, buf: &[u8], target: SocketAddr) -> Poll<io::Result<usize>> {
        match self {
            Self::System(s) => s.poll_send_to(cx, buf, target),
            Self::Virtual { socket, .. } => socket.poll_send_to(cx, &[IoSlice::new(buf)], target),
        }
    }
}

impl crate::PollSendToVectored for UdpSocket {
    fn poll_send_to_vectored(&self, cx: &mut Context<'_>, bufs: &[IoSlice<'_>], target: SocketAddr) -> Poll<io::Result<usize>> {
        match self {
            Self::System(s) => s.poll_send_to_vectored(cx, bufs, target),
            Self::Virtual { socket, .. } => socket.poll_send_to(cx, bufs, target),
        }
    }
}
