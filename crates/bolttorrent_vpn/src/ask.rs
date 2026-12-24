//! Two questions asked with the smallest thing the Internet answers, a DNS query: whether a way out
//! works and how long an answer takes, and which address of ours is seen at its end.

use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::{Duration, Instant},
};

use librqbit_dualstack_sockets::{BindDevice, BindOpts, ConnectOpts, UdpSocket, tcp_connect};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    time::timeout,
};

const TYPE_A: u16 = 1;
const TYPE_NS: u16 = 2;
const TYPE_TXT: u16 = 16;
const INTERNET: u16 = 1;
/// The class for questions about the server itself.
const CHAOS: u16 = 3;

const ANSWER: Duration = Duration::from_secs(4);

fn question(id: u16, name: &str, kind: u16, class: u16) -> Vec<u8> {
    let mut q = Vec::with_capacity(name.len() + 18);
    q.extend(id.to_be_bytes());
    // Please ask others too; one question.
    q.extend([1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    for label in name.split('.').filter(|l| !l.is_empty()) {
        q.push(u8::try_from(label.len()).unwrap_or(63));
        q.extend(label.as_bytes());
    }
    q.push(0);
    q.extend(kind.to_be_bytes());
    q.extend(class.to_be_bytes());
    q
}

/// Past a name, which can end with a reference to another place.
fn past_name(m: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match *m.get(at)? {
            0 => return Some(at + 1),
            n if n & 0xC0 == 0xC0 => return Some(at + 2),
            n => at += 1 + usize::from(n),
        }
    }
}

/// The data of the first answer of `kind`.
fn answer(m: &[u8], id: u16, kind: u16) -> Option<&[u8]> {
    let word = |at: usize| Some(u16::from_be_bytes(*m.get(at..)?.first_chunk()?));
    if word(0)? != id {
        return None;
    }
    let mut at = 12;
    for _ in 0..word(4)? {
        at = past_name(m, at)? + 4;
    }
    for _ in 0..word(6)? {
        at = past_name(m, at)?;
        let (is, len) = (word(at)?, usize::from(word(at + 8)?));
        let data = m.get(at + 10..at + 10 + len)?;
        if is == kind {
            return Some(data);
        }
        at += 10 + len;
    }
    None
}

/// Whether `m` answers the question `id`, with or without what was asked for.
fn is_answer(m: &[u8], id: u16) -> bool {
    m.len() >= 12 && m[..2] == id.to_be_bytes() && m[2] & 0x80 != 0
}

async fn over_udp(device: Option<&BindDevice>, server: SocketAddr, id: u16, q: &[u8]) -> anyhow::Result<Vec<u8>> {
    let any: IpAddr = if server.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let opts = BindOpts { request_dualstack: false, device, ..Default::default() };
    let socket = UdpSocket::bind_udp(SocketAddr::new(any, 0), opts)?;
    socket.send_to(q, server).await?;
    let mut buf = vec![0; 1500];
    loop {
        let (n, from) = socket.recv_from(&mut buf).await?;
        if from.ip() == server.ip() && is_answer(&buf[..n], id) {
            buf.truncate(n);
            return Ok(buf);
        }
    }
}

async fn over_tcp(device: Option<&BindDevice>, server: SocketAddr, q: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut s = tcp_connect(server, ConnectOpts { bind_device: device, ..Default::default() }).await?;
    let mut framed = u16::try_from(q.len())?.to_be_bytes().to_vec();
    framed.extend_from_slice(q);
    s.write_all(&framed).await?;
    let mut m = vec![0; usize::from(s.read_u16().await?)];
    s.read_exact(&mut m).await?;
    Ok(m)
}

/// Whether `device` has a way for datagrams.
fn udp(device: Option<&BindDevice>) -> bool {
    device.and_then(BindDevice::virtual_net).is_none_or(|net| net.state().udp)
}

async fn ask(device: Option<&BindDevice>, server: SocketAddr, name: &str, kind: u16, class: u16) -> Option<(u16, Vec<u8>)> {
    let id = rand::random();
    let q = question(id, name, kind, class);
    if udp(device)
        && let Ok(Ok(m)) = timeout(ANSWER, over_udp(device, server, id, &q)).await
    {
        return Some((id, m));
    }
    let m = timeout(ANSWER, over_tcp(device, server, &q)).await.ok()?.ok()?;
    is_answer(&m, id).then_some((id, m))
}

/// How long the first of `servers` takes to answer through `device`. None: nobody did.
pub(crate) async fn round_trip(device: &BindDevice, servers: &[SocketAddr]) -> Option<Duration> {
    let began = Instant::now();
    let all = servers.iter().map(|s| {
        Box::pin(async move { ask(Some(device), *s, "", TYPE_NS, INTERNET).await.ok_or(()) })
    });
    futures::future::select_ok(all).await.ok().map(|_| began.elapsed())
}

/// The same over a connection only: whether datagrams go is another question.
pub(crate) async fn connection(device: &BindDevice, servers: &[SocketAddr]) -> Option<Duration> {
    let began = Instant::now();
    let all = servers.iter().map(|server| {
        Box::pin(async move {
            let id = rand::random();
            let m = timeout(ANSWER * 2, over_tcp(Some(device), *server, &question(id, "", TYPE_NS, INTERNET))).await;
            m.ok().and_then(Result::ok).filter(|m| is_answer(m, id)).map(|_| ()).ok_or(())
        })
    });
    futures::future::select_ok(all).await.ok().map(|_| began.elapsed())
}

/// The address others see when something goes out through `device`; None for the system's usual way.
/// Two public services tell it to whoever asks, and they learn nothing but that address.
pub async fn seen_address(device: Option<&BindDevice>) -> Option<IpAddr> {
    let ip = |s: &[u8]| std::str::from_utf8(s).ok()?.trim().parse::<IpAddr>().ok();
    if let Some((id, m)) = ask(device, ([1, 1, 1, 1], 53).into(), "whoami.cloudflare", TYPE_TXT, CHAOS).await
        && let Some(found) = answer(&m, id, TYPE_TXT).and_then(|t| ip(t.get(1..)?))
    {
        return Some(found);
    }
    // Some VPNs answer every question about names themselves, and then nobody says it.
    let (id, m) = ask(device, ([208, 67, 222, 222], 53).into(), "myip.opendns.com", TYPE_A, INTERNET).await?;
    let four: [u8; 4] = answer(&m, id, TYPE_A)?.try_into().ok()?;
    Some(Ipv4Addr::from(four).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_read() {
        let mut m = question(7, "whoami.cloudflare", TYPE_TXT, CHAOS);
        assert_eq!(m.len(), 12 + 1 + 6 + 1 + 10 + 1 + 4);
        (m[2], m[7]) = (0x81, 2);
        // An alias first, then the text.
        m.extend([0xC0, 12, 0, 5, 0, 3, 0, 0, 0, 0, 0, 2, 0xC0, 12]);
        m.extend([0xC0, 12, 0, 16, 0, 3, 0, 0, 0, 0, 0, 12, 11]);
        m.extend(b"203.0.113.7");
        assert!(is_answer(&m, 7) && !is_answer(&m, 8));
        assert_eq!(answer(&m, 7, TYPE_TXT).unwrap(), b"\x0b203.0.113.7");
        assert_eq!(answer(&m, 7, TYPE_A), None);
        for cut in 0..m.len() {
            let _ = answer(&m[..cut], 7, TYPE_TXT);
        }
    }
}
