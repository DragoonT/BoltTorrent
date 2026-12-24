//! A server for tests, made of the tunnel's own parts: `Tunn` answers instead of asking, and a stack of its
//! own has a name server and an echo. It is a network too ([`Server`] is a `VirtualNet`), so whatever is
//! bound to an adapter can stand at the other end.

use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use boringtun::{
    noise::{Tunn, TunnResult},
    x25519::{PublicKey, StaticSecret},
};
use futures::future::BoxFuture;
use librqbit_dualstack_sockets::{VirtualListener, VirtualNet, VirtualState, VirtualStream, VirtualUdp};
use tokio::io::AsyncWriteExt as _;

use crate::{
    conf::{Conf, Disguise, Peer},
    disguise::Dress,
    stack::Stack,
};

pub const SERVER: Ipv4Addr = Ipv4Addr::new(10, 9, 0, 1);
pub const CLIENT: Ipv4Addr = Ipv4Addr::new(10, 9, 0, 2);

fn keys(n: u8) -> ([u8; 32], [u8; 32]) {
    let private = StaticSecret::from([n; 32]);
    (private.to_bytes(), *PublicKey::from(&private).as_bytes())
}

pub struct Server {
    pub at: SocketAddr,
    pub(crate) stack: Arc<Stack>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Server {
    /// At `at` of this computer; port 0 is any.
    ///
    /// # Panics
    /// When it cannot be there: it is a test's.
    pub async fn start(at: SocketAddr, how: Option<Disguise>) -> Self {
        let socket = tokio::net::UdpSocket::bind(at).await.unwrap();
        let at = socket.local_addr().unwrap();
        let stack = Stack::new(Some(SERVER), None, 1400);
        let ((private, public), (_, client)) = (keys(1), keys(2));
        let dress = how.map(|h| Dress::new(h, &client, &public));
        let mut tunn = Tunn::new(StaticSecret::from(private), PublicKey::from(client), None, None, 7, None);
        let s = stack.clone();
        let task = tokio::spawn(async move {
            let (mut buf, mut room) = (vec![0; 1 << 16], vec![0; 1 << 16]);
            let mut to = None;
            let mut clock = tokio::time::interval(Duration::from_millis(100));
            loop {
                tokio::select! {
                    r = socket.recv_from(&mut buf) => {
                        let Ok((n, from)) = r else { continue };
                        let start = match &dress {
                            Some(d) => match d.off(&mut buf[..n]) { Some(s) => s, None => continue },
                            None => 0,
                        };
                        let mut first = true;
                        loop {
                            let m = if first { &buf[start..n] } else { &[][..] };
                            match tunn.decapsulate(Some(from.ip()), m, &mut room) {
                                TunnResult::WriteToNetwork(m) => { to = Some(from); send(&socket, dress.as_ref(), m, from); }
                                TunnResult::WriteToTunnelV4(p, _) => { to = Some(from); s.take_in(std::iter::once(p.to_vec())); break }
                                _ => break,
                            }
                            first = false;
                        }
                    }
                    () = s.work.notified() => {}
                    _ = clock.tick() => {
                        if let (TunnResult::WriteToNetwork(m), Some(to)) = (tunn.update_timers(&mut room), to) {
                            send(&socket, dress.as_ref(), m, to);
                        }
                    }
                }
                s.think();
                for p in s.take_out(usize::MAX) {
                    if let (TunnResult::WriteToNetwork(m), Some(to)) = (tunn.encapsulate(&p, &mut room), to) {
                        send(&socket, dress.as_ref(), m, to);
                    }
                }
            }
        });
        let me = Self { at, stack, task };
        me.names();
        me.echo();
        me
    }

    /// A name server that knows nothing, which is an answer.
    fn names(&self) {
        let socket = self.stack.udp(53).unwrap();
        tokio::spawn(async move {
            let mut buf = vec![0; 1500];
            loop {
                let Ok((n, from)) = std::future::poll_fn(|cx| socket.poll_recv_from(cx, &mut buf)).await else { return };
                buf[2] |= 0x80;
                let m = buf[..n].to_vec();
                let _ = std::future::poll_fn(|cx| socket.poll_send_to(cx, &[std::io::IoSlice::new(&m)], from)).await;
            }
        });
    }

    fn echo(&self) {
        let l = self.stack.listen(7).unwrap();
        tokio::spawn(async move {
            while let Ok((s, _)) = std::future::poll_fn(|cx| l.poll_accept(cx)).await {
                tokio::spawn(async move {
                    let (mut r, mut w) = tokio::io::split(s);
                    let _ = tokio::io::copy(&mut r, &mut w).await;
                    let _ = w.shutdown().await;
                });
            }
        });
    }
}

fn send(socket: &tokio::net::UdpSocket, dress: Option<&Dress>, m: &[u8], to: SocketAddr) {
    match dress {
        Some(d) => d.on(m, |p| drop(socket.try_send_to(p, to))),
        None => drop(socket.try_send_to(m, to)),
    }
}

/// The file of a client of the server at `at`.
pub fn conf(at: SocketAddr, disguise: Option<Disguise>) -> Conf {
    Conf {
        private_key: keys(2).0,
        ipv4: Some(CLIENT),
        ipv6: None,
        dns: vec![SERVER.into()],
        mtu: None,
        peer: Peer { public_key: keys(1).1, preshared_key: None, endpoint: at.to_string(), keepalive: None },
        disguise,
    }
}

impl std::fmt::Debug for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "a server for tests at {}", self.at)
    }
}

impl VirtualNet for Server {
    fn name(&self) -> String {
        "Server".to_owned()
    }

    fn system_name(&self) -> String {
        format!("vpn:server-{}", self.at.port())
    }

    fn description(&self) -> &'static str {
        "WireGuard server"
    }

    fn state(&self) -> VirtualState {
        VirtualState { up: true, ipv4: Some(SERVER), ipv6: None, dns: vec![(SERVER, 53).into()], udp: true, port: None }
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
