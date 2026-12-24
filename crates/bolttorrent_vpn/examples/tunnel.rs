//! Tries a WireGuard file without the program: connects, says what it finds, and measures.
//!
//! ```text
//! cargo run --release -p bolttorrent-vpn --example tunnel -- wg0.conf [host:port of an echo, a source and a sink]
//! ```
//!
//! With an address the three ports from it on are used: 7 sends back, 8 takes, 9 gives (`tools/vpn/server`).

use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

use bolttorrent_vpn::{Conf, seen_address, wg::Tunnel};
use librqbit_dualstack_sockets::{BindDevice, ConnectOpts, register, tcp_connect};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

fn mb(bytes: usize, began: Instant) -> String {
    let secs = began.elapsed().as_secs_f64();
    format!("{:.0} MB in {secs:.2} s, {:.0} MB/s", bytes as f64 / 1e6, bytes as f64 / 1e6 / secs)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let file = args.next().expect("the .conf file");
    let conf = Conf::parse(&std::fs::read_to_string(file)?)?;
    println!("{conf:?}");
    let tunnel = Tunnel::start("example", "Example", conf);
    let _known = register(tunnel.clone());
    let began = Instant::now();
    while !tunnel.health().up {
        anyhow::ensure!(began.elapsed() < Duration::from_secs(30), "not up: {:?}", tunnel.health());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    println!("up after {:?}: {:?}", began.elapsed(), tunnel.health());
    let device = BindDevice::new_from_name("vpn:example")?;
    let Some(to) = args.next() else {
        println!("seen as {:?}, without it as {:?}", seen_address(Some(&device)).await, seen_address(None).await);
        return Ok(());
    };
    let to: SocketAddr = to.parse()?;
    let open = |port| tcp_connect(SocketAddr::new(to.ip(), port), ConnectOpts { bind_device: Some(&device), ..Default::default() });

    let mut echo = open(7).await?;
    echo.write_all(b"hello").await?;
    let mut b = [0; 5];
    echo.read_exact(&mut b).await?;
    anyhow::ensure!(&b == b"hello");
    println!("an echo came back");

    let (began, mut got, mut buf) = (Instant::now(), 0, vec![0; 1 << 16]);
    let mut source = open(9).await?;
    loop {
        match source.read(&mut buf).await? {
            0 => break,
            n => got += n,
        }
    }
    println!("down: {}", mb(got, began));

    let (began, mut sink) = (Instant::now(), open(8).await?);
    let part = vec![1; 1 << 16];
    for _ in 0..3000 {
        sink.write_all(&part).await?;
    }
    sink.shutdown().await?;
    let taken = sink.read_u64().await?;
    anyhow::ensure!(taken == 3000 << 16, "{taken} arrived");
    println!("up: {}", mb(3000 << 16, began));
    println!("{:?}", tunnel.health());
    Ok(())
}
