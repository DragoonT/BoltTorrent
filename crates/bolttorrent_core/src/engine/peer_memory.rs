//! Issue #51: the last useful peers of each torrent, across restarts. The sessions keep them
//! (`librqbit::PeerBook`), Air and Intake each its own: who was met through Air's adapter is never
//! called past it. Here they get a file of their own, `peers.json`, away from the torrent list:
//! written when somebody came or went, at most every ten minutes, and as the program closes. It
//! may be lost at any time: the trackers name the peers again.
//!
//! In anonymous mode Intake's peers are forgotten with each of its sessions and never written: a
//! new session has a new name (peer ID), and one that called the same people at once would tell
//! them who it was before.

use std::{
    collections::{BTreeMap, HashMap},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use librqbit::{Id20, PeerBook, UsefulPeer};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

use super::Shared;
use crate::{
    store::{Kind, Seed, Store, write_atomic},
    telemetry::unix_now,
};

const FILE: &str = "peers.json";
/// One not seen for this long has another address by now, or left.
const KEPT_FOR_SECS: u64 = 7 * 86_400;

/// A peer as the file has it.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Line {
    /// "1.2.3.4:6881", or an I2P peer's ".b32.i2p" name.
    at: String,
    seen: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    seed: bool,
    /// Where it was known from (`PEER_SOURCE_*`): what a private torrent may keep goes by it.
    from: u8,
}

/// The peers by torrent.
type Lines = BTreeMap<String, Vec<Line>>;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct File {
    air: Lines,
    intake: Lines,
}

pub(super) struct PeerMemory {
    path: PathBuf,
    air: Arc<PeerBook>,
    intake: Arc<PeerBook>,
    /// Intake's running session is an anonymous one.
    anonymous: AtomicBool,
    /// The books' revisions as they were last written. Held while the file is written.
    written: Mutex<(u64, u64)>,
}

impl PeerMemory {
    /// What the file says of the torrents in the list. One that cannot be read counts for nothing.
    pub fn load(data_dir: &Path, store: &Store) -> Self {
        let path = data_dir.join(FILE);
        let file: File = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                tracing::warn!("{FILE} is damaged, the peers in it are forgotten: {e}");
                File::default()
            }),
            Err(_) => File::default(),
        };
        let anonymous = store.settings.net.anonymous;
        let kinds: HashMap<&str, Kind> =
            store.seeds.iter().map(|s: &Seed| (s.info_hash.as_str(), s.kind)).collect();
        let now = unix_now();
        let book = |kind: Kind, lines: Lines| {
            let book = PeerBook::default();
            for (hash, peers) in lines {
                if kinds.get(hash.as_str()) == Some(&kind)
                    && let Ok(hash) = hash.parse::<Id20>()
                {
                    book.put(hash, peers.iter().filter_map(|line| line.read(now)));
                }
            }
            Arc::new(book)
        };
        let intake = if anonymous { Lines::default() } else { file.intake };
        let (air, intake) = (book(Kind::Air, file.air), book(Kind::Intake, intake));
        let written = Mutex::new((air.revision(), intake.revision()));
        Self { path, air, intake, anonymous: AtomicBool::new(anonymous), written }
    }

    fn book(&self, kind: Kind) -> &Arc<PeerBook> {
        match kind {
            Kind::Air => &self.air,
            Kind::Intake => &self.intake,
        }
    }

    /// The peers a session of `kind` that is about to start calls.
    pub fn for_session(&self, kind: Kind, anonymous: bool) -> Arc<PeerBook> {
        if kind == Kind::Intake && (self.anonymous.swap(anonymous, Ordering::SeqCst) || anonymous) {
            self.intake.clear();
        }
        self.book(kind).clone()
    }

    /// The torrent is gone from the list for good.
    pub fn forget(&self, hash: &str) {
        if let Ok(hash) = hash.parse() {
            self.air.forget(hash);
            self.intake.forget(hash);
        }
    }

    /// Writes the file if somebody came or went since it was written, or if this is the `last`
    /// time: then for the days the peers were seen on. Blocks.
    fn save(&self, last: bool) -> anyhow::Result<()> {
        let mut written = self.written.lock();
        let now = (self.air.revision(), self.intake.revision());
        if now == *written && !last {
            return Ok(());
        }
        let mut file = File { air: lines(&self.air), intake: lines(&self.intake) };
        if self.anonymous.load(Ordering::SeqCst) {
            file.intake.clear();
        }
        if !file.air.is_empty() || !file.intake.is_empty() || self.path.exists() {
            write_atomic(&self.path, &serde_json::to_vec(&file)?)?;
        }
        *written = now;
        Ok(())
    }
}

fn lines(book: &PeerBook) -> Lines {
    let all = book.all().into_iter();
    all.map(|(hash, peers)| (hash.as_string(), peers.iter().filter_map(Line::of).collect()))
        .collect()
}

impl Line {
    fn of(peer: &UsefulPeer) -> Option<Self> {
        let at = if librqbit::i2p::is_i2p_addr(&peer.addr) {
            // The address stands for its name in this run only.
            librqbit::i2p::b32_of(&peer.addr)?
        } else {
            peer.addr.to_string()
        };
        Some(Self { at, seen: peer.seen, seed: peer.seed, from: peer.from })
    }

    fn read(&self, now: u64) -> Option<UsefulPeer> {
        let addr = match self.at.parse::<SocketAddr>() {
            Ok(addr) => addr,
            Err(_) => librqbit::i2p::addr_of_b32(&self.at)?,
        };
        (self.seen.saturating_add(KEPT_FOR_SECS) >= now).then_some(UsefulPeer {
            addr,
            seen: self.seen.min(now),
            seed: self.seed,
            from: self.from,
        })
    }
}

impl Shared {
    /// Writes the useful peers of both sessions, those connected now included. Blocks, so never on
    /// the tick.
    pub(super) fn save_peers(&self, last: bool) {
        for kind in [Kind::Air, Kind::Intake] {
            if let Some(session) = self.session(kind) {
                session.note_useful_peers();
            }
        }
        if let Err(e) = self.peer_memory.save(last) {
            tracing::warn!("Could not save {FILE}: {e:#}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AIR: [u8; 20] = [0xA1; 20];
    const INTAKE: [u8; 20] = [0x11; 20];

    fn store(dir: &Path) -> Store {
        let mut store = Store::load(dir.join("seeds.json")).unwrap();
        for (hash, kind) in [(AIR, Kind::Air), (INTAKE, Kind::Intake)] {
            let info_hash = Id20::new(hash).as_string();
            store.seeds.push(Seed { info_hash, kind, ..Seed::default() });
        }
        store
    }

    fn peer(addr: &str, seen: u64) -> UsefulPeer {
        UsefulPeer { addr: addr.parse().unwrap(), seen, seed: false, from: 1 }
    }

    fn addrs(book: &PeerBook) -> Vec<String> {
        let all = book.all();
        all.iter().flat_map(|(_, peers)| peers.iter().map(|p| p.addr.to_string())).collect()
    }

    #[test]
    fn peers_come_back_after_a_restart_each_to_its_network() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let memory = PeerMemory::load(dir.path(), &store);
        memory.save(true).unwrap();
        assert!(!dir.path().join(FILE).exists(), "nobody to write of");
        let now = unix_now();
        memory.air.put(Id20::new(AIR), [peer("10.0.0.1:1", now), peer("[fd00::1]:2", now)]);
        let friend = librqbit::i2p::addr_of_b32(&librqbit_b32([7; 32])).unwrap();
        let seed = UsefulPeer { addr: friend, seen: now, seed: true, from: 16 };
        memory.intake.put(Id20::new(INTAKE), [seed]);
        // The torrent it is of has left the list, or is the other network's.
        memory.intake.put(Id20::new([9; 20]), [peer("10.0.0.3:1", now)]);
        memory.intake.put(Id20::new(AIR), [peer("10.0.0.4:1", now)]);
        memory.save(false).unwrap();
        let text = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(text.contains(".b32.i2p") && !text.contains(&friend.to_string()), "{text}");

        let again = PeerMemory::load(dir.path(), &store);
        assert_eq!(addrs(&again.air), ["10.0.0.1:1", "[fd00::1]:2"]);
        assert_eq!(again.intake.all(), [(Id20::new(INTAKE), vec![seed])]);

        again.forget(&Id20::new(AIR).as_string());
        again.save(false).unwrap();
        let third = PeerMemory::load(dir.path(), &store);
        assert!(third.air.all().is_empty() && !third.intake.all().is_empty());
    }

    fn librqbit_b32(hash: [u8; 32]) -> String {
        i2p_sam::b32_name(&hash)
    }

    #[test]
    fn a_damaged_file_and_old_peers_count_for_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let path = dir.path().join(FILE);
        let hash = Id20::new(AIR).as_string();
        for damaged in [
            &b"\0\0\0\0"[..],
            b"",
            b"{\"air\":[1,2]}",
            format!("{{\"air\":{{\"{hash}\":[{{\"at\":5}}]}}}}").as_bytes(),
        ] {
            std::fs::write(&path, damaged).unwrap();
            assert!(PeerMemory::load(dir.path(), &store).air.all().is_empty());
        }
        let now = unix_now();
        let line = |at: &str, seen| Line { at: at.into(), seen, seed: false, from: 1 };
        let peers = vec![
            line("10.0.0.1:1", now - KEPT_FOR_SECS - 60),
            line("no address", now),
            line("10.0.0.2:1", now - KEPT_FOR_SECS + 60),
            line("10.0.0.3:1", u64::MAX),
        ];
        let file = File { air: [(hash, peers)].into(), intake: Lines::new() };
        std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
        let memory = PeerMemory::load(dir.path(), &store);
        assert_eq!(addrs(&memory.air), ["10.0.0.2:1", "10.0.0.3:1"]);
        let seen: Vec<u64> = memory.air.all()[0].1.iter().map(|p| p.seen).collect();
        assert!(seen.iter().all(|s| *s <= unix_now()), "the clock was ahead then: {seen:?}");
    }

    #[test]
    fn the_file_is_written_only_when_somebody_came_or_went() {
        let dir = tempfile::tempdir().unwrap();
        let memory = PeerMemory::load(dir.path(), &store(dir.path()));
        let path = dir.path().join(FILE);
        let put = |addr, seen| memory.air.put(Id20::new(AIR), [peer(addr, seen)]);
        put("10.0.0.1:1", 1);
        memory.save(false).unwrap();
        std::fs::remove_file(&path).unwrap();
        put("10.0.0.1:1", 2);
        memory.save(false).unwrap();
        assert!(!path.exists(), "written because it was seen again");
        memory.save(true).unwrap();
        assert!(path.exists());
        std::fs::remove_file(&path).unwrap();
        put("10.0.0.2:1", 2);
        memory.save(false).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn anonymous_sessions_begin_knowing_nobody() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = store(dir.path());
        let memory = PeerMemory::load(dir.path(), &store);
        let now = unix_now();
        let fill = |memory: &PeerMemory| {
            memory.intake.put(Id20::new(INTAKE), [peer("10.0.0.1:1", now)]);
            memory.air.put(Id20::new(AIR), [peer("10.0.0.2:1", now)]);
        };
        let known = |memory: &PeerMemory, anonymous| {
            addrs(&memory.for_session(Kind::Intake, anonymous)).len()
        };
        fill(&memory);
        assert_eq!((known(&memory, false), known(&memory, true)), (1, 0), "turned on");
        fill(&memory);
        memory.save(true).unwrap();
        assert_eq!(addrs(&memory.intake).len(), 1, "within the session they are called back");
        let saved = PeerMemory::load(dir.path(), &store);
        assert!(saved.intake.all().is_empty(), "nothing of it is on the disk");
        assert_eq!(addrs(&saved.for_session(Kind::Air, true)), ["10.0.0.2:1"], "Intake's only");
        assert_eq!(known(&memory, false), 0, "turned off");
        fill(&memory);
        assert_eq!(known(&memory, false), 1);
        // What was written before it was turned on.
        memory.save(true).unwrap();
        store.settings.net.anonymous = true;
        assert!(PeerMemory::load(dir.path(), &store).intake.all().is_empty());
    }
}
