//! The port that a VPN opens for us at its end, so that peers can come to us too. Asked for with NAT-PMP
//! (RFC 6886), the way Proton VPN wants it: any port, for a minute, again and again; what comes in at it
//! arrives here at the port of the same number. Others open one in their account, once and for all, and
//! answer nothing to this.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::Duration,
};

use librqbit_dualstack_sockets::{BindDevice, BindOpts, UdpSocket};
use tokio::time::timeout;

use crate::Conf;

const PORT: u16 = 5351;
const UDP: u8 = 1;
const TCP: u8 = 2;
const LIFETIME: u32 = 60;
/// When it is asked for anew.
pub(crate) const AGAIN: Duration = Duration::from_secs(45);
/// How long to wait for the answer to each try.
const TRIES: [Duration; 3] = [Duration::from_millis(250), Duration::from_millis(350), Duration::from_millis(500)];

/// Who could open one: the VPN's own name server, which stands at its gateway, and the first address of ours.
pub(crate) fn gateways(conf: &Conf) -> Vec<Ipv4Addr> {
    let own = conf.dns.iter().filter_map(|ip| match ip {
        IpAddr::V4(ip) if ip.is_private() || ip.octets()[0] == 100 => Some(*ip),
        _ => None,
    });
    let first = conf.ipv4.map(|ip| {
        let [a, b, c, _] = ip.octets();
        Ipv4Addr::new(a, b, c, 1)
    });
    let mut all: Vec<_> = own.chain(first.filter(|f| conf.ipv4 != Some(*f))).collect();
    all.sort_unstable();
    all.dedup();
    all
}

fn request(what: u8) -> [u8; 12] {
    let mut m = [0; 12];
    m[1] = what;
    // Private port 0, public port 1: what Proton's own instructions ask for. It gives one of its choice.
    m[7] = 1;
    m[8..].copy_from_slice(&LIFETIME.to_be_bytes());
    m
}

/// The port in an answer to `request(what)`.
fn answer(m: &[u8], what: u8) -> Option<u16> {
    let word = |at: usize| Some(u16::from_be_bytes(*m.get(at..)?.first_chunk()?));
    let granted = m.len() >= 16 && m[0] == 0 && m[1] == 128 + what && word(2)? == 0 && m[12..16] != [0; 4];
    word(10).filter(|p| granted && *p != 0)
}

/// One port for connections and datagrams alike, asked of every gateway at once. None: nobody gives one.
pub(crate) async fn ask(device: &BindDevice, gateways: &[Ipv4Addr]) -> Option<u16> {
    let opts = BindOpts { request_dualstack: false, device: Some(device), ..Default::default() };
    let socket = UdpSocket::bind_udp((Ipv4Addr::UNSPECIFIED, 0).into(), opts).ok()?;
    let (mut tcp, mut udp) = (None, None);
    let mut buf = [0; 64];
    for wait in TRIES {
        for gateway in gateways {
            for what in [UDP, TCP] {
                let _ = socket.send_to(&request(what), SocketAddr::from((*gateway, PORT))).await;
            }
        }
        let both = async {
            while tcp.is_none() || udp.is_none() {
                let Ok((n, from)) = socket.recv_from(&mut buf).await else { return };
                if from.port() == PORT && gateways.iter().any(|g| from.ip() == *g) {
                    tcp = tcp.or(answer(&buf[..n], TCP));
                    udp = udp.or(answer(&buf[..n], UDP));
                }
            }
        };
        if timeout(wait, both).await.is_ok() {
            break;
        }
    }
    // Connections are what counts.
    tcp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_is_asked_for_as_proton_wants_it() {
        let conf = Conf::parse(crate::conf::tests::PROTON).unwrap();
        assert_eq!(gateways(&conf), [Ipv4Addr::new(10, 2, 0, 1)]);
        assert_eq!(request(TCP), [0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 60]);
        let mut m = [0, 130, 0, 0, 0, 0, 0, 9, 0, 0, 0xF4, 0x92, 0, 0, 0, 60];
        assert_eq!(answer(&m, TCP), Some(62610));
        assert_eq!(answer(&m, UDP), None);
        assert_eq!(answer(&m[..15], TCP), None);
        m[3] = 2;
        assert_eq!(answer(&m, TCP), None, "refused");
    }
}
