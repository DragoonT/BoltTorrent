use std::{
    net::{Ipv6Addr, SocketAddr},
    num::NonZeroUsize,
    sync::Arc,
};

use anyhow::Context;
use librqbit_dualstack_sockets::{BindOpts, TcpListener, socket::probe_listen_port};
use librqbit_utp::{BindDevice, UtpSocketUdp, UtpSocketUdpOpts};
use tokio::io::AsyncWrite;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::{stream_connect::ConnectionKind, vectored_traits::AsyncReadVectored};

pub(crate) struct ListenResult {
    pub tcp_socket: Option<TcpListener>,
    /// BoltTorrent: the one on the adapter's IPv6 address (`ListenerOptions::also_ipv6`).
    pub tcp_socket_v6: Option<TcpListener>,
    pub utp_socket: Option<Arc<UtpSocketUdp>>,
    pub enable_upnp_port_forwarding: bool,
    pub addr: SocketAddr,
    pub announce_port: Option<u16>,
    pub max_pending_incoming_handshake_checks: usize,
}

#[derive(Debug, Clone, Copy)]
pub enum ListenerMode {
    TcpOnly,
    UtpOnly,
    TcpAndUtp,
}

pub const DEFAULT_MAX_PENDING_INCOMING_HANDSHAKE_CHECKS: usize = 256;

impl ListenerMode {
    pub fn tcp_enabled(&self) -> bool {
        match self {
            ListenerMode::TcpOnly => true,
            ListenerMode::UtpOnly => false,
            ListenerMode::TcpAndUtp => true,
        }
    }

    pub fn utp_enabled(&self) -> bool {
        match self {
            ListenerMode::TcpOnly => false,
            ListenerMode::UtpOnly => true,
            ListenerMode::TcpAndUtp => true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ListenerOptions {
    pub mode: ListenerMode,
    /// Fail if the UDP listener cannot start, including when TCP is available.
    pub require_utp: bool,
    pub listen_addr: SocketAddr,
    pub enable_upnp_port_forwarding: bool,
    pub utp_opts: Option<librqbit_utp::SocketOpts>,
    pub announce_port: Option<u16>,
    pub ipv4_only: bool,
    /// BoltTorrent (issue #128): bound to an adapter, `listen_addr` is its IPv4 address. Listen on its
    /// IPv6 address too, at the same port. Where that port is taken there, IPv4 goes on alone.
    pub also_ipv6: bool,
    pub max_pending_incoming_handshake_checks: usize,
}

impl Default for ListenerOptions {
    fn default() -> Self {
        Self {
            // TODO: once uTP is stable upgrade default to both
            mode: ListenerMode::TcpOnly,
            require_utp: false,
            listen_addr: (Ipv6Addr::UNSPECIFIED, 0).into(),
            enable_upnp_port_forwarding: false,
            utp_opts: None,
            announce_port: None,
            ipv4_only: false,
            also_ipv6: false,
            max_pending_incoming_handshake_checks: DEFAULT_MAX_PENDING_INCOMING_HANDSHAKE_CHECKS,
        }
    }
}

impl ListenerOptions {
    pub(crate) async fn start(
        mut self,
        parent_span: Option<tracing::Id>,
        cancellation_token: CancellationToken,
        bind_device: Option<&BindDevice>,
    ) -> anyhow::Result<ListenResult> {
        let mut utp_opts = self.utp_opts.take().unwrap_or_default();
        utp_opts.cancellation_token = cancellation_token.clone();
        utp_opts.parent_span = parent_span;
        utp_opts.dont_wait_for_lastack = true;
        // BoltTorrent: what waits to be sent to a peer. It begins with 32 KB by itself, and doubles as soon as the
        // connection could send more than it holds.
        utp_opts.vsock_tx_bufsize_bytes_initial.get_or_insert(NonZeroUsize::new(8 << 10).unwrap());

        let mut listen_addr = if self.ipv4_only {
            if self.listen_addr.is_ipv6() && self.listen_addr.ip().is_unspecified() {
                // Force to IPv4 unspecified if IPv6 unspecified was requested but we are v4 only
                SocketAddr::from(([0, 0, 0, 0], self.listen_addr.port()))
            } else {
                self.listen_addr
            }
        } else {
            self.listen_addr
        };

        let tcp_socket = if self.mode.tcp_enabled() {
            let listener = TcpListener::bind_tcp(
                listen_addr,
                BindOpts {
                    request_dualstack: !self.ipv4_only,
                    reuseport: false,
                    device: bind_device,
                },
            )
            .context("error starting TCP listener")?;
            listen_addr = listener.bind_addr();
            info!(
                "Listening on TCP {:?} for incoming peer connections",
                listen_addr
            );
            Some(listener)
        } else {
            None
        };

        // A network of our own has no addresses to choose from: whoever comes to it comes to one listener.
        let device = bind_device.filter(|d| d.virtual_net().is_none() && d.ipv4().is_some());
        let mut ipv6 = device.and_then(BindDevice::ipv6).filter(|_| self.also_ipv6 && tcp_socket.is_some());
        let mut tcp_socket_v6 = None;
        if let Some(ip) = ipv6 {
            // Asked first: Windows lets two listeners have one port.
            let own = SocketAddr::new(ip.into(), listen_addr.port());
            let opts = BindOpts { request_dualstack: false, reuseport: false, device: bind_device };
            let bound = probe_listen_port(own, self.mode.utp_enabled())
                .map_err(anyhow::Error::from)
                .and_then(|()| Ok(TcpListener::bind_tcp(own, opts)?));
            match bound {
                Ok(listener) => {
                    info!("Listening on TCP {own:?} for incoming peer connections");
                    tcp_socket_v6 = Some(listener);
                }
                Err(e) => {
                    warn!("No incoming peers over IPv6, {own:?} cannot be listened on: {e:#}");
                    ipv6 = None;
                }
            }
        }

        let utp_socket = if self.mode.utp_enabled() {
            // Bound to an adapter, `[::]` is a socket on its IPv6 address and one on its IPv4 address.
            let addr = match ipv6 {
                Some(_) => SocketAddr::from((Ipv6Addr::UNSPECIFIED, listen_addr.port())),
                None => listen_addr,
            };
            let bind_result =
                UtpSocketUdp::new_udp_with_opts(addr, utp_opts, UtpSocketUdpOpts { bind_device }).await;
            match bind_result {
                Ok(sock) => {
                    info!(
                        "Listening on UDP {:?} for incoming uTP peer connections",
                        sock.bind_addr()
                    );
                    if ipv6.is_none() {
                        listen_addr = sock.bind_addr();
                    }
                    Some(sock)
                }
                Err(e) if tcp_socket.is_some() && !self.require_utp => {
                    // If we listen over TCP, it's not a fatal error if we can't listen over uTP.
                    tracing::error!("Error listening on UDP {listen_addr:?}: {e:#}");
                    None
                }
                Err(e) => {
                    return Err(e.into());
                }
            }
        } else {
            None
        };

        // Always report the port we really listen on (upstream reported none for loopback
        // addresses, which made trackers get a made-up port 4240).
        let announce_port = Some(self.announce_port.unwrap_or(listen_addr.port()));
        Ok(ListenResult {
            tcp_socket,
            tcp_socket_v6,
            utp_socket,
            announce_port,
            addr: listen_addr,
            enable_upnp_port_forwarding: self.enable_upnp_port_forwarding,
            max_pending_incoming_handshake_checks: self.max_pending_incoming_handshake_checks,
        })
    }
}

pub(crate) trait Accept {
    const KIND: ConnectionKind;

    async fn accept(
        &self,
    ) -> anyhow::Result<(
        SocketAddr,
        (
            impl AsyncReadVectored + Send + 'static,
            impl AsyncWrite + Unpin + Send + 'static,
        ),
    )>;
}

impl Accept for TcpListener {
    const KIND: ConnectionKind = ConnectionKind::Tcp;
    async fn accept(
        &self,
    ) -> anyhow::Result<(
        SocketAddr,
        (
            impl AsyncReadVectored + Send + 'static,
            impl AsyncWrite + Send + 'static,
        ),
    )> {
        let (stream, addr) = self.accept().await.context("error accepting TCP")?;
        // As for outgoing connections (see `StreamConnector::connect`).
        let _ = stream.set_nodelay(true);
        Ok((addr, crate::stream_connect::halves(stream)))
    }
}

impl Accept for Arc<UtpSocketUdp> {
    const KIND: ConnectionKind = ConnectionKind::Utp;
    async fn accept(
        &self,
    ) -> anyhow::Result<(
        SocketAddr,
        (
            impl AsyncReadVectored + Send + 'static,
            impl AsyncWrite + Unpin + Send + 'static,
        ),
    )> {
        let stream = self.accept().await.context("error accepting uTP")?;
        let addr = stream.remote_addr();
        let (read, write) = stream.split();
        Ok((addr, (read, write)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue #128: one port on both addresses of the adapter, over TCP and uTP.
    #[tokio::test]
    async fn an_adapter_is_listened_on_at_its_ipv6_address_too() {
        let device = crate::bound_net::tests::loopback();
        let (Some(v4), Some(v6)) = (device.ipv4(), device.ipv6()) else {
            println!("no IPv6 on this computer, nothing to test");
            return;
        };
        let start = async |port| {
            let opts = ListenerOptions {
                mode: ListenerMode::TcpAndUtp,
                require_utp: true,
                listen_addr: ([0, 0, 0, 0], port).into(),
                also_ipv6: true,
                ..Default::default()
            };
            opts.start(None, CancellationToken::new(), Some(&device)).await
        };
        let both = start(0).await.unwrap();
        let port = both.addr.port();
        assert_eq!(both.addr, SocketAddr::new(v4.into(), port));
        let (tcp, tcp6) = (both.tcp_socket.unwrap(), both.tcp_socket_v6.unwrap());
        for (listener, ip) in [(&tcp, std::net::IpAddr::from(v4)), (&tcp6, v6.into())] {
            assert_eq!(listener.bind_addr(), SocketAddr::new(ip, port));
            let _peer = tokio::net::TcpStream::connect((ip, port)).await.unwrap();
            assert_eq!(listener.accept().await.unwrap().1.ip(), ip);
            let peer = UtpSocketUdp::new_udp(SocketAddr::new(ip, 0)).await.unwrap();
            let utp = both.utp_socket.as_ref().unwrap();
            let (out, came) = tokio::join!(peer.connect(SocketAddr::new(ip, port)), utp.accept());
            assert_eq!((out.is_ok(), came.unwrap().remote_addr()), (true, peer.bind_addr()));
        }

        // Somebody else has the port over IPv6: IPv4 goes on alone.
        // Windows keeps some ports for itself, over UDP others than over TCP: one that is free for both is looked for.
        let mut found = None;
        for _ in 0..50 {
            let other = tokio::net::TcpListener::bind((v6, 0)).await.unwrap();
            let port = other.local_addr().unwrap().port();
            match start(port).await {
                Ok(one) => found = Some((other, port, one)),
                Err(_) => continue,
            }
            break;
        }
        let (_other, port, one) = found.expect("a port that is free over IPv4");
        assert!(one.tcp_socket_v6.is_none());
        assert_eq!(one.addr, SocketAddr::new(v4.into(), port));
        assert_eq!(one.utp_socket.unwrap().bind_addr(), one.addr);
    }

    /// UPnP and local discovery use `addr`, trackers and the DHT `announce_port`: a port
    /// reported to trackers never changes the one we listen on.
    #[tokio::test]
    async fn the_reported_port_is_kept_apart_from_the_listening_one() {
        let opts = ListenerOptions {
            listen_addr: "127.0.0.1:0".parse().unwrap(),
            announce_port: Some(1),
            ipv4_only: true,
            enable_upnp_port_forwarding: true,
            ..Default::default()
        };
        let r = opts.start(None, CancellationToken::new(), None).await.unwrap();
        assert_eq!(r.announce_port, Some(1));
        assert_ne!(r.addr.port(), 1);
        assert!(r.tcp_socket.is_some());
    }
}