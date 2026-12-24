//! The tunnel against the server of `testing`.

use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

use librqbit_dualstack_sockets::{BindDevice, BindOpts, ConnectOpts, TcpListener, UdpSocket, VirtualNet as _, register, tcp_connect};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    time::timeout,
};

use crate::{
    conf::{Disguise, Piece},
    testing::{CLIENT, SERVER, Server, conf},
    wg::Tunnel,
};

async fn until(what: &str, limit: Duration, is: impl Fn() -> bool) {
    let began = Instant::now();
    while !is() {
        assert!(began.elapsed() < limit, "{what}: not in {limit:?}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

const SOON: Duration = Duration::from_secs(15);

/// There and back, with everything a peer does: many bytes both ways at once, a goodbye.
async fn talk(device: &BindDevice, bytes: usize) {
    let to = SocketAddr::from((SERVER, 7));
    let s = tcp_connect(to, ConnectOpts { bind_device: Some(device), ..Default::default() }).await.unwrap();
    let (mut r, mut w) = tokio::io::split(s);
    let sent: Vec<u8> = (0..bytes).map(|i| u8::try_from(i * 7 % 251).unwrap()).collect();
    let all = sent.clone();
    let write = tokio::spawn(async move {
        w.write_all(&all).await.unwrap();
        w.shutdown().await.unwrap();
    });
    let mut got = Vec::new();
    timeout(Duration::from_secs(60), r.read_to_end(&mut got)).await.unwrap().unwrap();
    write.await.unwrap();
    assert!(got == sent, "{} of {bytes} came back", got.len());
}

fn disguised() -> Disguise {
    Disguise {
        noise: 3,
        noise_size: 20..=90,
        padding: [33, 21, 0, 12],
        kinds: [1000..=2000, 3000..=3000, 4000..=4999, 70_000..=80_000],
        mimic: vec![vec![Piece::Bytes(vec![0xc0, 0]), Piece::Time, Piece::Random(9), Piece::Letters(3), Piece::Digits(2)]],
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tunnel_carries_everything_both_ways() {
    for how in [None, Some(disguised())] {
        let server = Server::start("127.0.0.1:0".parse().unwrap(), how.clone()).await;
        let tunnel = Tunnel::start("test-both-ways", "Test", conf(server.at, how.clone()));
        let known = register(tunnel.clone());
        assert!(BindDevice::new_from_name("vpn:test-both-ways").is_err(), "not up yet: like an adapter that is down");
        until("up", SOON, || tunnel.health().up).await;
        assert!(tunnel.health().round_trip.unwrap() < Duration::from_secs(1));
        let device = BindDevice::new_from_name("vpn:test-both-ways").unwrap();
        assert_eq!((device.ipv4(), device.name()), (Some(CLIENT), "Test"));

        talk(&device, 20_000_000).await;
        // Several at once.
        futures::future::join_all((0..20).map(|_| talk(&device, 300_000))).await;

        // Somebody comes to us, and we know who.
        let opts = BindOpts { device: Some(&device), ..Default::default() };
        let l = TcpListener::bind_tcp("[::]:6881".parse().unwrap(), opts).unwrap();
        assert_eq!(l.bind_addr(), SocketAddr::from((CLIENT, 6881)));
        assert!(TcpListener::bind_tcp("0.0.0.0:6881".parse().unwrap(), opts).is_err(), "taken");
        let mut there = server.stack.connect(SocketAddr::from((CLIENT, 6881))).unwrap().await.unwrap();
        let (mut here, from) = timeout(SOON, l.accept()).await.unwrap().unwrap();
        assert_eq!(from.ip(), SERVER);
        there.write_all(b"hello").await.unwrap();
        let mut b = [0; 5];
        here.read_exact(&mut b).await.unwrap();
        assert_eq!(&b, b"hello");
        drop(there);
        assert_eq!(here.read(&mut b).await.unwrap(), 0, "a goodbye is an end, not a fault");
        // A closed door says so at once.
        let refused = server.stack.connect(SocketAddr::from((CLIENT, 6882))).unwrap();
        assert!(timeout(Duration::from_secs(5), refused).await.unwrap().is_err());

        // Datagrams: to the server and back, and none that would have to be cut.
        let u = UdpSocket::bind_udp("[::]:0".parse().unwrap(), opts).unwrap();
        let mut q = vec![7u8; 1200];
        q[2] = 0;
        u.send_to(&q, SocketAddr::from((SERVER, 53))).await.unwrap();
        let mut buf = vec![0; 1500];
        let (n, from) = timeout(SOON, u.recv_from(&mut buf)).await.unwrap().unwrap();
        assert_eq!((n, from), (1200, SocketAddr::from((SERVER, 53))));
        assert!(u.send_to(&[0; 1500], from).await.is_err());

        // Gone is gone: whoever is bound to it finds nothing, and nothing else is found in its place.
        drop(known);
        assert!(BindDevice::new_from_name("vpn:test-both-ways").is_err());
    }
}

/// The server goes and comes back; what is bound to the tunnel sees an adapter that is down and up again.
#[tokio::test(flavor = "multi_thread")]
async fn a_server_that_returns_is_found_again() {
    let server = Server::start("127.0.0.1:0".parse().unwrap(), None).await;
    let at = server.at;
    let tunnel = Tunnel::start("test-returns", "Test", conf(at, None));
    until("up", SOON, || tunnel.health().up).await;
    drop(server);
    until("down", Duration::from_secs(40), || !tunnel.health().up).await;
    assert_eq!(tunnel.state().port, None);
    let server = Server::start(at, None).await;
    *server.opens.lock() = Some(51413);
    until("up again", Duration::from_secs(90), || tunnel.health().up).await;
    assert_eq!(tunnel.state().port, Some(51413), "with the port it opens, from the first moment");
    let device = BindDevice::of_net(tunnel.clone());
    talk(&device, 100_000).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_that_is_not_there_is_said() {
    let tunnel = Tunnel::start("test-nobody", "Test", conf("127.0.0.1:9".parse().unwrap(), None));
    assert_eq!(tunnel.health().trouble, None, "still trying");
    let mut c = conf("127.0.0.1:9".parse().unwrap(), None);
    c.peer.endpoint = "no such name.invalid:51820".to_owned();
    let lost = Tunnel::start("test-lost", "Test", c);
    until("told", SOON, || lost.health().trouble.is_some()).await;
    assert!(lost.health().trouble.unwrap().contains("not known"));
    assert!(!tunnel.health().up && !lost.health().up && !tunnel.state().up);
}
