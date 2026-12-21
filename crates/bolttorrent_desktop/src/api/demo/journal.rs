//! The journal of the demo's torrents (issue #37). A torrent's lines are made up when somebody
//! first looks at them, from its own trackers, peers and state, and stay as they are.

use std::collections::HashMap;

use bolttorrent_core::EventKind as CoreKind;

use super::{Kind, PeerDetail, State, StateName, Torrent, unix_ms};
use crate::api::types::{
    JournalEvent, JournalLevel, JournalLine, JournalTopic, JournalWire, LogEvent, PeerEnd,
};

#[derive(Default)]
pub(super) struct DemoJournal {
    lines: HashMap<String, Vec<JournalLine>>,
    last_id: u64,
}

/// A line of the made-up past: how many seconds ago, whose, what.
type Past = (u64, Option<String>, LogEvent);

fn told(e: JournalEvent) -> LogEvent {
    LogEvent::Session(e)
}

/// The address without its port: what a ban names.
fn alone(addr: &str) -> String {
    match addr.rsplit_once(':') {
        Some((ip, _)) => ip.trim_matches(['[', ']']).to_owned(),
        None => addr.to_owned(),
    }
}

impl DemoJournal {
    fn push(&mut self, hash: &str, at_ms: u64, peer: Option<String>, event: LogEvent) -> u64 {
        self.last_id += 1;
        let (level, topic) = match &event {
            LogEvent::Session(e) => (e.level(), e.topic()),
            LogEvent::Engine(..) => (JournalLevel::Info, JournalTopic::Torrent),
        };
        self.lines.entry(hash.to_owned()).or_default().push(JournalLine {
            id: self.last_id,
            at_ms,
            level,
            topic,
            info_hash: Some(hash.to_owned()),
            peer,
            event,
        });
        self.last_id
    }
}

impl super::DemoBackend {
    /// Something more happens to the torrent now.
    #[cfg(test)]
    pub fn tell(&self, hash: &str, peer: Option<&str>, event: JournalEvent) -> u64 {
        let peer = peer.map(str::to_owned);
        self.state.lock().journal.push(hash, unix_ms(), peer, told(event))
    }
}

impl State {
    pub(super) fn torrent_log(
        &mut self,
        hash: &str,
        peer: Option<&str>,
        after: Option<u64>,
    ) -> anyhow::Result<Vec<JournalLine>> {
        let now = unix_ms();
        if !self.journal.lines.contains_key(hash) {
            let peers = self.peers(hash)?;
            let t = self.find(hash)?.t.clone();
            let mut past = past(&t, &peers);
            past.sort_by_key(|(ago, ..)| std::cmp::Reverse(*ago));
            for (ago, peer, event) in past {
                self.journal.push(hash, now.saturating_sub(ago * 1000), peer, event);
            }
        }
        let ours = |of: &str| {
            peer.is_none_or(|p| of == p || alone(of) == p || of == alone(p))
        };
        Ok(self
            .journal
            .lines
            .get(hash)
            .into_iter()
            .flatten()
            .filter(|l| l.at_ms <= now && after.is_none_or(|a| l.id > a))
            .filter(|l| peer.is_none() || l.peer.as_deref().is_some_and(ours))
            .cloned()
            .collect())
    }
}

/// What happened to `t` since yesterday, as its trackers, its peers and its state tell it now.
fn past(t: &Torrent, peers: &[PeerDetail]) -> Vec<Past> {
    const DAY: u64 = 86_400;
    let mut out: Vec<Past> = Vec::new();
    let mut say = |ago: u64, peer: Option<&str>, event: LogEvent| {
        out.push((ago, peer.map(str::to_owned), event));
    };
    let running = matches!(t.state, StateName::Seeding | StateName::Downloading);
    let intake = t.kind == Kind::Intake;

    // Yesterday: added, checked, started, a few tracker rounds.
    let start = DAY + 1_300;
    say(start + 9, None, LogEvent::Engine(CoreKind::Added, "Torrent added".to_owned()));
    say(
        start + 4,
        None,
        told(JournalEvent::FilesChecked {
            have: if intake && !t.finished { 0 } else { t.selected_bytes },
            total: t.selected_bytes,
        }),
    );
    say(start, None, told(JournalEvent::Started));
    for (i, tr) in t.trackers.iter().enumerate() {
        let i = i as u64;
        let host: Box<str> = tr.host.as_str().into();
        for (round, ago) in [start - 3, 5_460, 3_640, 1_820].into_iter().enumerate() {
            let ago = ago - i * 2;
            say(ago, None, told(JournalEvent::TrackerAsked { host: host.clone() }));
            let event = match &tr.error {
                Some(error) => JournalEvent::TrackerFailed {
                    host: host.clone(),
                    error: error.as_str().into(),
                    again: round > 0,
                },
                None => {
                    let (seeds, leechers) = (tr.seeders.unwrap_or(0), tr.leechers.unwrap_or(0));
                    JournalEvent::TrackerAnswered {
                        host: host.clone(),
                        peers: (seeds + leechers).min(50),
                        swarm: Some((seeds, leechers)),
                    }
                }
            };
            say(ago - 1, None, told(event));
        }
    }
    if intake {
        for (ago, found) in [(start - 14, 31), (5_440, 0), (3_620, 12), (1_790, 27)] {
            say(ago, None, told(JournalEvent::DhtAsked { found }));
        }
    }
    if t.finished {
        say(2_460, None, LogEvent::Engine(CoreKind::DownloadDone, "Download complete".to_owned()));
        say(
            2_455,
            None,
            told(JournalEvent::FilesMoved {
                files: None,
                to: t.folder.as_str().into(),
            }),
        );
    }
    if t.uploaded_bytes > 0 {
        say(
            1_240,
            None,
            LogEvent::Engine(CoreKind::Upload, "bytes=734003200;secs=1560;peers=4".to_owned()),
        );
    }

    // The peers: how each came, and the ones that did not.
    let live: Vec<&PeerDetail> = peers.iter().filter(|p| p.state == "live").collect();
    for (i, p) in live.iter().enumerate() {
        let (addr, i) = (Some(p.addr.as_str()), i as u64);
        let ago = 1_760 - (i * 137) % 1_600;
        let connected = JournalEvent::PeerConnected {
            incoming: p.flags.split(' ').any(|f| f == "I"),
            over: match p.conn_kind.as_deref() {
                Some("utp") => JournalWire::Utp,
                Some("i2p") => JournalWire::I2p,
                _ => JournalWire::Tcp,
            },
            encrypted: p.encrypted,
        };
        // Every third one was here before and came back.
        if i % 3 == 0 {
            say(ago + 640, addr, told(connected.clone()));
            let why = if i % 2 == 0 { PeerEnd::Closed } else { PeerEnd::Reset };
            say(ago + 95, addr, told(JournalEvent::PeerLeft { why }));
        }
        say(ago, addr, told(connected));
        if let Some(name) = &p.client {
            let name = name.as_str().into();
            say(ago - 1, addr, told(JournalEvent::PeerClient { name }));
        }
    }
    let ends = [
        PeerEnd::TimedOut,
        PeerEnd::Refused,
        PeerEnd::TimedOut,
        PeerEnd::Unreachable,
    ];
    for (i, p) in peers.iter().filter(|p| p.state != "live").enumerate() {
        let why = ends[i % ends.len()].clone();
        let ago = 900 - (i as u64 * 173) % 860;
        say(ago, Some(&p.addr), told(JournalEvent::PeerNotReached { why }));
    }
    if !live.is_empty() {
        let bad = "91.142.77.8:51413";
        say(
            1_015,
            Some(bad),
            told(JournalEvent::PeerConnected {
                incoming: true,
                over: JournalWire::Tcp,
                encrypted: false,
            }),
        );
        if intake {
            say(960, Some(bad), told(JournalEvent::PieceBad { piece: 412, mixed: false }));
            say(884, Some(bad), told(JournalEvent::PieceBad { piece: 415, mixed: false }));
            say(884, Some(bad), told(JournalEvent::PeerDistrusted));
        }
        say(883, Some(bad), told(JournalEvent::PeerLeft { why: PeerEnd::Banned }));
        say(410, Some(&alone(bad)), told(JournalEvent::PeerBanned { incoming: true }));
    }

    if !running {
        say(35, None, told(JournalEvent::Stopped { peers: 0 }));
    }
    out
}
