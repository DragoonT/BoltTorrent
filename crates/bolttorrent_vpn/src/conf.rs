//! Reading a WireGuard file: the `.conf` that a VPN provider's site gives, or AmneziaWG's.

use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    ops::RangeInclusive,
};

use anyhow::{Context as _, bail, ensure};
use base64::Engine as _;

pub type Key = [u8; 32];

/// What the file says, the parts a program of its own needs. What it says to the system (`Table`,
/// `PostUp`) and which addresses it lets through (`AllowedIPs`) is for one that changes routes.
#[derive(Clone, PartialEq, Eq)]
pub struct Conf {
    pub private_key: Key,
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
    pub dns: Vec<IpAddr>,
    pub mtu: Option<u16>,
    pub peer: Peer,
    pub disguise: Option<Disguise>,
}

/// The keys stay out of every log.
impl std::fmt::Debug for Conf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Conf")
            .field("ipv4", &self.ipv4)
            .field("ipv6", &self.ipv6)
            .field("dns", &self.dns)
            .field("mtu", &self.mtu)
            .field("endpoint", &self.peer.endpoint)
            .field("disguised", &self.disguise.is_some())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Peer {
    pub public_key: Key,
    pub preshared_key: Option<Key>,
    /// `host:port`; the name is looked up at each try, providers move their servers.
    pub endpoint: String,
    pub keepalive: Option<u16>,
}

/// How AmneziaWG hides that it is WireGuard, versions 1 to 2. Kinds of messages in the order of
/// their numbers: the greeting, its answer, a cookie, data.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Disguise {
    /// `Jc`, `Jmin`, `Jmax`: packets of noise before a greeting.
    pub noise: u16,
    pub noise_size: RangeInclusive<u16>,
    /// `S1` to `S4`: random bytes in front of each kind.
    pub padding: [u16; 4],
    /// `H1` to `H4`: what stands for the number of each kind.
    pub kinds: [RangeInclusive<u32>; 4],
    /// `I1` to `I5`: packets that look like another protocol, sent first of all.
    pub mimic: Vec<Vec<Piece>>,
}

/// A piece of such a packet.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Piece {
    Bytes(Vec<u8>),
    Random(usize),
    Letters(usize),
    Digits(usize),
    Time,
}

/// What AmneziaWG 3 added. A server that has them on understands nobody without them.
const VERSION_3: [&str; 9] = [
    "headerprotectionkey",
    "randomtrailers",
    "contentpaddingaddition",
    "rekeyaftertime",
    "rekeytimeout",
    "rejectaftertime",
    "keepalivetimeout",
    "maxhandshakeattempts",
    "disablecookies",
];

/// Only the first two change what goes over the wire in a way the server insists on.
const VERSION_3_BOTH_SIDES: usize = 2;

fn key(text: &str, what: &str) -> anyhow::Result<Key> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text)
        .ok()
        .and_then(|b| Key::try_from(b).ok());
    bytes.with_context(|| format!("{what} in this file is not a WireGuard key"))
}

fn on(value: &str) -> bool {
    !matches!(value.to_ascii_lowercase().as_str(), "" | "0" | "false" | "off" | "(off)" | "no")
}

fn number<T: std::str::FromStr>(value: &str, name: &str) -> anyhow::Result<T> {
    value.parse().ok().with_context(|| format!("{name} in this file is not a number that fits: {value}"))
}

/// `5` or `5-9`.
fn range(value: &str, name: &str) -> anyhow::Result<RangeInclusive<u32>> {
    let (from, to) = value.split_once('-').unwrap_or((value, value));
    let (from, to) = (number(from.trim(), name)?, number(to.trim(), name)?);
    ensure!(from <= to, "{name} in this file is not a range: {value}");
    Ok(from..=to)
}

/// `<b 0xc0ff><r 16><t>`.
fn pieces(value: &str, name: &str) -> anyhow::Result<Vec<Piece>> {
    let wrong = || format!("{name} in this file cannot be read");
    let mut out = Vec::new();
    let mut rest = value.trim();
    while !rest.is_empty() {
        let (tag, after) = rest.strip_prefix('<').and_then(|r| r.split_once('>')).with_context(wrong)?;
        rest = after.trim_start();
        let (kind, arg) = tag.trim().split_once(char::is_whitespace).unwrap_or((tag.trim(), ""));
        let arg = arg.trim();
        let size = || -> anyhow::Result<usize> {
            let n = arg.parse().ok().with_context(wrong)?;
            ensure!(n <= 1000, wrong());
            Ok(n)
        };
        out.push(match kind {
            "b" => {
                let hex = arg.strip_prefix("0x").unwrap_or(arg);
                ensure!(hex.len().is_multiple_of(2) && hex.is_ascii(), wrong());
                let bytes = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16));
                Piece::Bytes(bytes.collect::<Result<_, _>>().with_context(wrong)?)
            }
            "r" => Piece::Random(size()?),
            "rc" => Piece::Letters(size()?),
            "rd" => Piece::Digits(size()?),
            "t" => Piece::Time,
            _ => bail!(wrong()),
        });
    }
    Ok(out)
}

/// The smallest that IPv6 may have, and the biggest that makes sense over the Internet.
const MTU: RangeInclusive<u16> = 576..=1500;

impl Conf {
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let mut section = String::new();
        let (mut private_key, mut ipv4, mut ipv6, mut dns, mut mtu) = (None, None, None, Vec::new(), None);
        let (mut public_key, mut preshared_key, mut endpoint, mut keepalive) = (None, None, None, None);
        let mut peers = 0;
        let mut disguise = Disguise {
            noise: 0,
            noise_size: 0..=0,
            padding: [0; 4],
            kinds: [1..=1, 2..=2, 3..=3, 4..=4],
            mimic: Vec::new(),
        };
        let plain = disguise.clone();
        let (mut noise_min, mut noise_max) = (0u16, 0u16);
        let mut mimic: [Vec<Piece>; 5] = Default::default();

        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.split(['#', ';']).next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim().to_ascii_lowercase();
                peers += usize::from(section == "peer");
                continue;
            }
            let Some((name, value)) = line.split_once('=') else { continue };
            let (name, value) = (name.trim(), value.trim());
            let lower = name.to_ascii_lowercase();
            // Everything after the first server is another road to other addresses.
            if value.is_empty() || section == "peer" && peers > 1 {
                continue;
            }
            let numbered = |letter: char| {
                let n: usize = lower.strip_prefix(letter)?.parse().ok()?;
                (1..=5).contains(&n).then(|| n - 1)
            };
            match (section.as_str(), lower.as_str()) {
                ("interface", "privatekey") => private_key = Some(key(value, "PrivateKey")?),
                ("interface", "address") => {
                    for part in value.split(',') {
                        let ip = part.trim().split('/').next().unwrap_or_default();
                        match ip.parse().with_context(|| format!("Address in this file is not an IP address: {ip}"))? {
                            IpAddr::V4(ip) => ipv4 = ipv4.or(Some(ip)),
                            IpAddr::V6(ip) => ipv6 = ipv6.or(Some(ip)),
                        }
                    }
                }
                // Names in it are where to look for short names first.
                ("interface", "dns") => dns.extend(value.split(',').filter_map(|s| s.trim().parse::<IpAddr>().ok())),
                ("interface", "mtu") => {
                    let n = number(value, "MTU")?;
                    mtu = Some(if n == 0 { continue } else { n });
                }
                ("interface", "jc") => disguise.noise = number(value, name)?,
                ("interface", "jmin") => noise_min = number(value, name)?,
                ("interface", "jmax") => noise_max = number(value, name)?,
                ("interface", l) if VERSION_3[..VERSION_3_BOTH_SIDES].contains(&l) && on(value) => bail!(
                    "This file is for AmneziaWG 3, which BoltTorrent cannot connect by itself. Turn it on in the \
                     Amnezia app and choose its adapter here"
                ),
                ("interface", l) if VERSION_3.contains(&l) => {}
                ("interface", _) if let Some(n) = numbered('s').filter(|n| *n < 4) => {
                    disguise.padding[n] = number(value, name)?;
                }
                ("interface", _) if let Some(n) = numbered('h').filter(|n| *n < 4) => {
                    disguise.kinds[n] = range(value, name)?;
                }
                ("interface", _) if let Some(n) = numbered('i') => mimic[n] = pieces(value, name)?,
                ("peer", "publickey") => public_key = Some(key(value, "PublicKey")?),
                ("peer", "presharedkey") => preshared_key = Some(key(value, "PresharedKey")?),
                ("peer", "endpoint") => endpoint = Some(value.to_owned()),
                // AmneziaWG 3 writes a range.
                ("peer", "persistentkeepalive") if on(value) => {
                    keepalive = Some(number(value.split('-').next().unwrap_or(value).trim(), name)?);
                }
                _ => {}
            }
        }

        ensure!(
            private_key.is_some() || public_key.is_some(),
            "This is not a WireGuard file: it has neither [Interface] nor [Peer] with keys"
        );
        let private_key = private_key.context("The file has no key of yours (PrivateKey)")?;
        let endpoint = endpoint.context("The file does not say where the server is (Endpoint)")?;
        ensure!(
            endpoint.rsplit_once(':').is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok_and(|p| p != 0)),
            "Endpoint in this file is not an address with a port: {endpoint}"
        );
        ensure!(ipv4.is_some() || ipv6.is_some(), "The file has no address of yours in the VPN (Address)");
        ensure!(mtu.is_none_or(|m| MTU.contains(&m)), "MTU in this file is out of the ordinary");
        ensure!(noise_min <= noise_max || disguise.noise == 0, "Jmin in this file is more than Jmax");
        ensure!(noise_max <= 1500 && disguise.noise <= 128, "Jc and Jmax in this file are too much");
        ensure!(disguise.padding.iter().all(|p| *p <= 1000), "S1 to S4 in this file are too much");
        disguise.noise_size = noise_min..=noise_max;
        disguise.mimic = mimic.into_iter().filter(|m| !m.is_empty()).collect();
        for (i, a) in disguise.kinds.iter().enumerate() {
            let meets = |b: &RangeInclusive<u32>| a.start() <= b.end() && b.start() <= a.end();
            ensure!(!disguise.kinds[i + 1..].iter().any(meets), "H1 to H4 in this file overlap");
        }
        Ok(Self {
            private_key,
            ipv4,
            ipv6,
            dns,
            mtu,
            peer: Peer {
                public_key: public_key.context("The file has no key of the server's (PublicKey)")?,
                preshared_key,
                endpoint,
                keepalive,
            },
            disguise: (disguise != plain).then_some(disguise),
        })
    }

    /// Whom to ask for names: the file's servers, else public ones. Through the tunnel, both.
    pub fn dns_servers(&self) -> Vec<SocketAddr> {
        let own = self.dns.iter().filter(|ip| ip.is_ipv4() && self.ipv4.is_some() || ip.is_ipv6() && self.ipv6.is_some());
        let own: Vec<_> = own.map(|ip| SocketAddr::new(*ip, 53)).collect();
        if own.is_empty() { crate::public_dns(self.ipv4.is_some()) } else { own }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const PROTON: &str = "[Interface]\n# Bouncing = 0\nPrivateKey = yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=\n\
        Address = 10.2.0.2/32, 2a07:b944::2:2/128\nDNS = 10.2.0.1, 2a07:b944::2:1\n\n[Peer]\n# NL-FREE#1\n\
        PublicKey = xTIBA5rboUvnH4htodjb6e697QjLERt1NAB4mZqp8Dg=\nAllowedIPs = 0.0.0.0/0, ::/0\nEndpoint = 185.107.56.83:51820\n";

    #[test]
    fn a_providers_file_is_read() {
        let c = Conf::parse(PROTON).unwrap();
        assert_eq!((c.ipv4, c.ipv6), (Some([10, 2, 0, 2].into()), "2a07:b944::2:2".parse().ok()));
        assert_eq!(c.dns_servers().len(), 2);
        assert_eq!(c.peer.endpoint, "185.107.56.83:51820");
        assert_eq!((c.disguise, c.mtu, c.peer.keepalive), (None, None, None));
        // Written by hand, with Windows' line ends and a mark at the beginning.
        let by_hand = format!("\u{feff}{}", PROTON.replace('\n', "\r\n").replace("PrivateKey = ", "privatekey=").replace("DNS", "MTU=1380\r\nDNS"));
        let c = Conf::parse(&by_hand).unwrap();
        assert_eq!(c.mtu, Some(1380));
        assert!(!format!("{c:?}").contains("yAnz"), "the key is in no log");
    }

    #[test]
    fn what_is_wrong_with_a_file_is_said() {
        for (from, to, says) in [
            ("[Interface]", "[Other]", "PrivateKey"),
            ("PublicKey = xT", "PublicKey = x", "PublicKey"),
            ("Endpoint = 185.107.56.83:51820", "", "Endpoint"),
            ("Endpoint = 185.107.56.83:51820", "Endpoint = 185.107.56.83", "port"),
            ("Address = 10.2.0.2/32, 2a07:b944::2:2/128", "", "Address"),
            ("DNS", "HeaderProtectionKey = abc\nDNS", "AmneziaWG 3"),
            ("DNS", "H1 = 5-9\nH2 = 9\nDNS", "overlap"),
        ] {
            let e = Conf::parse(&PROTON.replace(from, to)).unwrap_err().to_string();
            assert!(e.contains(says), "{from} -> {to}: {e}");
        }
        assert!(Conf::parse("d8:announce35:udp://").unwrap_err().to_string().contains("not a WireGuard file"));
        assert!(Conf::parse("").is_err());
    }

    #[test]
    fn a_disguise_is_read() {
        let more = "Jc = 4\nJmin = 10\nJmax = 50\nS1 = 110\nS2 = 15\nH1 = 100-200\nH2 = 300\nH3 = 400\nH4 = 500-600\n\
            I1 = <b 0xc0ff><r 3><rc 2> <rd 4><t>\nRandomTrailers = false\nRekeyTimeout = 4-6\nDNS";
        let c = Conf::parse(&PROTON.replacen("DNS", more, 1)).unwrap();
        let d = c.disguise.unwrap();
        assert_eq!((d.noise, d.noise_size, d.padding), (4, 10..=50, [110, 15, 0, 0]));
        assert_eq!(d.kinds, [100..=200, 300..=300, 400..=400, 500..=600]);
        assert_eq!(d.mimic, [vec![Piece::Bytes(vec![0xc0, 0xff]), Piece::Random(3), Piece::Letters(2), Piece::Digits(4), Piece::Time]]);
        for bad in ["<b 0xc0f>", "<x 1>", "<r 5000>", "r 5", "<b 0xé1>"] {
            assert!(Conf::parse(&PROTON.replacen("DNS", &format!("I1 = {bad}\nDNS"), 1)).is_err(), "{bad}");
        }
    }

    /// Two servers in one file: the first is the way out.
    #[test]
    fn only_the_first_server_counts() {
        let two = format!("{PROTON}\n[Peer]\nPublicKey = nonsense\nEndpoint = 1.2.3.4:5\n");
        assert_eq!(Conf::parse(&two).unwrap().peer.endpoint, "185.107.56.83:51820");
    }
}
