//! AmneziaWG: WireGuard's own messages in another dress. Nothing of the encryption changes.
//!
//! In front of every message stand random bytes, its number is another one, and before a greeting go
//! packets of noise. The sum that guards a greeting (`mac1`) is over the changed number, so it is made
//! again here, both ways. A server under load answers a greeting with a cookie, sealed over that sum:
//! such an answer is not understood, and the next greeting is tried five seconds later as always.

use std::ops::RangeInclusive;

use blake2::{
    Blake2s256, Blake2sMac, Digest,
    digest::{FixedOutput, KeyInit, Update, consts::U16},
};

use crate::conf::{Disguise, Key, Piece};

const GREETING: usize = 148;
const ANSWER: usize = 92;
const COOKIE: usize = 64;
const DATA: usize = 32;
/// The two sums at the end of a greeting and of its answer.
const SUMS: usize = 32;

pub(crate) struct Dress {
    how: Disguise,
    /// Of the server's key and of ours: what the sums are made with.
    theirs: Key,
    ours: Key,
}

fn sum_key(public: &Key) -> Key {
    let mut h = Blake2s256::new();
    Digest::update(&mut h, b"mac1----");
    Digest::update(&mut h, public);
    h.finalize().into()
}

fn sum(key: &Key, message: &[u8]) -> [u8; 16] {
    let mut mac = <Blake2sMac<U16> as KeyInit>::new_from_slice(key).expect("a key of 32 bytes fits");
    mac.update(message);
    mac.finalize_fixed().into()
}

fn pick<T: Copy + PartialOrd + rand::distr::uniform::SampleUniform>(r: &RangeInclusive<T>) -> T {
    rand::random_range(*r.start()..=*r.end())
}

fn random(n: usize) -> Vec<u8> {
    let mut v = vec![0; n];
    rand::fill(&mut v[..]);
    v
}

fn packet(pieces: &[Piece]) -> Vec<u8> {
    let mut out = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Bytes(b) => out.extend_from_slice(b),
            Piece::Random(n) => out.extend(random(*n)),
            Piece::Letters(n) => out.extend((0..*n).map(|_| {
                let i = rand::random_range(0..52u8);
                if i < 26 { b'a' + i } else { b'A' + i - 26 }
            })),
            Piece::Digits(n) => out.extend((0..*n).map(|_| rand::random_range(b'0'..=b'9'))),
            Piece::Time => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                // Four bytes are what the format has.
                out.extend(u32::try_from(now.as_secs()).unwrap_or(u32::MAX).to_be_bytes());
            }
        }
    }
    out
}

impl Dress {
    pub(crate) fn new(how: Disguise, server: &Key, own: &Key) -> Self {
        Self { how, theirs: sum_key(server), ours: sum_key(own) }
    }

    /// What it adds to each packet of data.
    pub(crate) fn overhead(&self) -> u16 {
        self.how.padding[3]
    }

    /// The packets to send for `message` of WireGuard's own.
    pub(crate) fn on(&self, message: &[u8], mut send: impl FnMut(&[u8])) {
        let kind = match message.first() {
            Some(k @ 1..=4) => usize::from(*k) - 1,
            _ => return,
        };
        if kind == 0 {
            for m in &self.how.mimic {
                send(&packet(m));
            }
            for _ in 0..self.how.noise {
                send(&random(usize::from(pick(&self.how.noise_size))));
            }
        }
        let front = usize::from(self.how.padding[kind]);
        let mut out = random(front);
        out.extend_from_slice(message);
        let body = &mut out[front..];
        body[..4].copy_from_slice(&pick(&self.how.kinds[kind]).to_le_bytes());
        if kind < 2 {
            let (head, sums) = body.split_at_mut(message.len() - SUMS);
            sums[..16].copy_from_slice(&sum(&self.theirs, head));
            sums[16..].fill(0);
        }
        send(&out);
    }

    /// The message in `packet` as WireGuard has it: where it begins in it. None: it is none.
    pub(crate) fn off(&self, packet: &mut [u8]) -> Option<usize> {
        for (kind, size) in [GREETING, ANSWER, COOKIE].into_iter().enumerate() {
            let front = usize::from(self.how.padding[kind]);
            if packet.len() != front + size || !self.is(kind, &packet[front..]) {
                continue;
            }
            let body = &mut packet[front..];
            let number = u32::try_from(kind + 1).unwrap_or_default().to_le_bytes();
            if kind == 2 {
                body[..4].copy_from_slice(&number);
                return Some(front);
            }
            let (head, sums) = body.split_at_mut(size - SUMS);
            if sum(&self.ours, head) != sums[..16] {
                return None;
            }
            head[..4].copy_from_slice(&number);
            sums[..16].copy_from_slice(&sum(&self.ours, head));
            return Some(front);
        }
        let front = usize::from(self.how.padding[3]);
        if packet.len() < front + DATA || !self.is(3, &packet[front..]) {
            return None;
        }
        packet[front..front + 4].copy_from_slice(&4u32.to_le_bytes());
        Some(front)
    }

    fn is(&self, kind: usize, body: &[u8]) -> bool {
        let number = body.first_chunk().map(|b| u32::from_le_bytes(*b));
        number.is_some_and(|n| self.how.kinds[kind].contains(&n))
    }
}
