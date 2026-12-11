//! I2P peers inside an engine that keys peers by `SocketAddr`.
//!
//! Each I2P peer gets a stand-in address in 240.0.0.0/4 (IPv4 "reserved for future use",
//! never routed, so no real peer has one), made from its destination hash: the same peer gets
//! the same address from a tracker, from PEX and when it connects to us. The registry maps it
//! back to the hash and, once known, the whole destination.
//!
//! The registry is shared by the process: a hash names the same peer for every session.

use std::{
    collections::HashMap,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::LazyLock,
};

use parking_lot::Mutex;

use crate::codec::{Destination, b32_name, short_b32};

/// Most entries kept; past it the registry starts over (peers in use are added again when
/// they are seen next).
const MAX_ENTRIES: usize = 100_000;

#[derive(Clone, Debug)]
pub struct KnownPeer {
    pub hash: [u8; 32],
    pub destination: Option<Destination>,
}

static REGISTRY: LazyLock<Mutex<HashMap<SocketAddr, KnownPeer>>> =
    LazyLock::new(Default::default);

/// Whether the address is an I2P peer's stand-in.
pub fn is_i2p(addr: &SocketAddr) -> bool {
    is_i2p_ip(&addr.ip())
}

/// Whether the IP is in the stand-ins' range.
pub fn is_i2p_ip(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(a) => a.octets()[0] & 0xF0 == 0xF0,
        std::net::IpAddr::V6(_) => false,
    }
}

/// The stand-in address of a destination hash: 28 bits of the hash after 240.0.0.0/4 and 16
/// bits for the port (never 0).
pub fn stand_in(hash: &[u8; 32]) -> SocketAddr {
    let ip = 0xF000_0000 | (u32::from_be_bytes([hash[0], hash[1], hash[2], hash[3]]) >> 4);
    let port = u16::from_be_bytes([hash[4], hash[5]]).max(1);
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::from(ip), port))
}

fn insert(hash: [u8; 32], destination: Option<Destination>) -> SocketAddr {
    let addr = stand_in(&hash);
    let mut reg = REGISTRY.lock();
    if reg.len() >= MAX_ENTRIES && !reg.contains_key(&addr) {
        reg.clear();
    }
    let entry = reg.entry(addr).or_insert(KnownPeer {
        hash,
        destination: None,
    });
    if entry.hash != hash {
        // Another peer with the same 44 bits: the newer one wins.
        *entry = KnownPeer {
            hash,
            destination: None,
        };
    }
    if destination.is_some() {
        entry.destination = destination;
    }
    addr
}

/// Notes a peer known by its hash only (a compact tracker answer, I2P PEX).
pub fn remember_hash(hash: [u8; 32]) -> SocketAddr {
    insert(hash, None)
}

/// Notes a peer whose whole destination is known.
pub fn remember(destination: &Destination) -> SocketAddr {
    insert(destination.hash(), Some(destination.clone()))
}

pub fn lookup(addr: &SocketAddr) -> Option<KnownPeer> {
    if !is_i2p(addr) {
        return None;
    }
    REGISTRY.lock().get(addr).cloned()
}

/// The `.b32.i2p` name of an I2P peer's stand-in address.
pub fn b32_of(addr: &SocketAddr) -> Option<String> {
    lookup(addr).map(|p| b32_name(&p.hash))
}

/// A short `.b32.i2p` name for tables.
pub fn short_b32_of(addr: &SocketAddr) -> Option<String> {
    lookup(addr).map(|p| short_b32(&p.hash))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stand_in_addresses() {
        let mut hash = [0xAB; 32];
        let a = stand_in(&hash);
        assert!(is_i2p(&a));
        assert_eq!(a, stand_in(&hash));
        hash[0] = 0;
        hash[4] = 0;
        hash[5] = 0;
        let b = stand_in(&hash);
        assert!(is_i2p(&b));
        assert_ne!(a, b);
        assert_eq!(b.port(), 1);
        for real in ["1.2.3.4:5", "239.255.255.255:1", "[::1]:3", "[f000::1]:3"] {
            assert!(!is_i2p(&real.parse().unwrap()), "{real}");
        }
    }

    #[test]
    fn registry_keeps_the_whole_destination() {
        let mut raw: Vec<u8> = (0..384u32).map(|i| (i * 7 + 1) as u8).collect();
        raw.extend_from_slice(&[5, 0, 4, 0, 7, 0, 0]);
        let dest = Destination::from_bytes(raw).unwrap();
        let by_hash = remember_hash(dest.hash());
        let known = lookup(&by_hash).unwrap();
        assert_eq!(known.hash, dest.hash());
        assert!(known.destination.is_none());
        // The same peer from a full destination: same address, now with the destination.
        assert_eq!(remember(&dest), by_hash);
        assert_eq!(lookup(&by_hash).unwrap().destination, Some(dest.clone()));
        // A hash alone again keeps it.
        remember_hash(dest.hash());
        assert_eq!(lookup(&by_hash).unwrap().destination, Some(dest.clone()));
        assert_eq!(b32_of(&by_hash), Some(dest.b32()));
        assert!(lookup(&"1.2.3.4:5".parse().unwrap()).is_none());
    }
}
