//! BoltTorrent: the address that others say they see us at (`yourip` of BEP 10). A program whose proxy the
//! torrents go through can have a rule of its own that lets them past the VPN, and nobody on this side of it can
//! tell; the peers can.

use std::{collections::VecDeque, net::IpAddr};

/// How many peers are remembered, the ones heard last.
const PEERS: usize = 64;

/// What each peer said last. A peer can say anything: who asks waits for several to agree.
#[derive(Default, Debug)]
pub struct SeenAs(VecDeque<(IpAddr, IpAddr)>);

impl SeenAs {
    pub(crate) fn note(&mut self, peer: IpAddr, ours: IpAddr) {
        let (peer, ours) = (peer.to_canonical(), ours.to_canonical());
        self.0.retain(|(p, _)| *p != peer);
        if self.0.len() == PEERS {
            self.0.pop_front();
        }
        self.0.push_back((peer, ours));
    }

    /// How many peers see us at `ip`.
    pub fn at(&self, ip: IpAddr) -> usize {
        self.0.iter().filter(|(_, ours)| *ours == ip).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_peer_has_one_word_and_old_ones_are_forgotten() {
        let ip = |n: u8| IpAddr::from([203, 0, 113, n]);
        let mut s = SeenAs::default();
        s.note(ip(1), ip(200));
        s.note(ip(1), ip(200));
        s.note("::ffff:203.0.113.2".parse().unwrap(), "::ffff:203.0.113.200".parse().unwrap());
        assert_eq!(s.at(ip(200)), 2, "the same peer twice is one");
        s.note(ip(1), ip(201));
        assert_eq!((s.at(ip(200)), s.at(ip(201))), (1, 1), "its last word holds");
        for n in (0..=u8::MAX).take(PEERS) {
            s.note(IpAddr::from([198, 51, 100, n]), ip(202));
        }
        assert_eq!((s.at(ip(200)), s.at(ip(202))), (0, PEERS));
    }
}
