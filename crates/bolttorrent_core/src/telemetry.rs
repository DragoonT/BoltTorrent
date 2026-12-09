use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Context;

use crate::{
    status::{Event, EventKind, History, Sample, WindowShare, sanitize},
    store::{Kind, Seed, UpDown, save_json},
};

#[derive(Default)]
pub(crate) struct Observation {
    pub traffic: (u64, u64, u64),
    pub checking: bool,
    pub finished: Option<bool>,
    pub errored: bool,
    /// When the torrent was last seen seeding, to add the time since to `seeding_secs`.
    pub seeding_mark: Option<Instant>,
    /// Milliseconds of seeding not yet counted as a whole second.
    pub seeding_carry_ms: u64,
}

impl Observation {
    /// Adds the time seeding since the last look to the seed's total.
    pub fn count_seeding(&mut self, seed: &mut Seed, seeding: bool, now: Instant) {
        if !seeding {
            self.seeding_mark = None;
            return;
        }
        if let Some(mark) = self.seeding_mark {
            let ms = self.seeding_carry_ms
                + u64::try_from(now.saturating_duration_since(mark).as_millis()).unwrap_or(0);
            seed.seeding_secs = seed.seeding_secs.saturating_add(ms / 1000);
            self.seeding_carry_ms = ms % 1000;
        }
        self.seeding_mark = Some(now);
    }
}

#[derive(Default)]
pub(crate) struct PendingTraffic {
    name: String,
    /// An Air torrent's: the daily history keeps Air's part apart.
    air: bool,
    up: u64,
    down: u64,
    disk: u64,
    peers_max: u32,
}

/// What a tick adds to the day besides its sample: Air's part of the traffic and how many peers
/// exchanged data in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TickDetail {
    pub air: UpDown,
    pub peers: u32,
}

struct Frame {
    sample: Sample,
    shares: HashMap<String, PendingTraffic>,
}

pub(crate) struct Telemetry {
    path: PathBuf,
    events: VecDeque<Event>,
    events_rev: u64,
    dirty: bool,
    history: VecDeque<Frame>,
    pub observed: HashMap<String, Observation>,
    pending: HashMap<String, PendingTraffic>,
}

impl Telemetry {
    pub fn load(data_dir: &Path) -> anyhow::Result<Self> {
        let path = data_dir.join("events.json");
        let mut events: VecDeque<Event> = match std::fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(events) => events,
                Err(e) => {
                    tracing::warn!(
                        "{} is damaged ({e}); starting a new journal",
                        path.display()
                    );
                    let _ = std::fs::rename(&path, path.with_extension("json.damaged"));
                    VecDeque::new()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => VecDeque::new(),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        };
        events.truncate(300);
        Ok(Self {
            path,
            events_rev: events.len() as u64,
            events,
            dirty: false,
            history: VecDeque::new(),
            observed: HashMap::new(),
            pending: HashMap::new(),
        })
    }

    pub fn record_event(&mut self, kind: EventKind, seed: Option<&Seed>, text: &str) {
        self.push_event(kind, seed.map(|s| s.kind), seed, text);
    }

    pub fn record_link_event(&mut self, kind: EventKind, scope: Kind, text: &str) {
        self.push_event(kind, Some(scope), None, text);
    }

    fn push_event(
        &mut self,
        kind: EventKind,
        scope: Option<Kind>,
        seed: Option<&Seed>,
        text: &str,
    ) {
        self.events.push_front(Event {
            at_unix: unix_now(),
            kind,
            scope,
            info_hash: seed.map(|s| s.info_hash.clone()),
            name: seed.map(|s| s.shown_name().to_owned()),
            text: sanitize(text),
        });
        self.events.truncate(300);
        self.events_rev += 1;
        self.dirty = true;
    }

    pub fn save_events(&mut self) -> anyhow::Result<()> {
        if self.dirty {
            save_json(&self.path, &self.events)?;
            self.dirty = false;
        }
        Ok(())
    }

    pub fn events_rev(&self) -> u64 {
        self.events_rev
    }

    pub fn events(&self) -> Vec<Event> {
        self.events.iter().cloned().collect()
    }

    pub fn events_since(&self, revision: u64) -> (u64, Vec<Event>) {
        let count = self
            .events_rev
            .saturating_sub(revision)
            .min(self.events.len() as u64);
        (
            self.events_rev,
            self.events.iter().take(count as usize).cloned().collect(),
        )
    }

    pub fn add_traffic(&mut self, seed: &mut Seed, now: (u64, u64, u64), peers: u32) {
        let last = &mut self
            .observed
            .entry(seed.info_hash.clone())
            .or_default()
            .traffic;
        let up = counter_delta(last.0, now.0);
        let down = counter_delta(last.1, now.1);
        let disk = counter_delta(last.2, now.2);
        *last = now;
        seed.uploaded_total = seed.uploaded_total.saturating_add(up);
        seed.downloaded_total = seed.downloaded_total.saturating_add(down);
        if up != 0 || down != 0 || disk != 0 {
            let pending = self
                .pending
                .entry(seed.info_hash.clone())
                .or_insert_with(|| PendingTraffic {
                    name: seed.shown_name().to_owned(),
                    air: seed.kind == Kind::Air,
                    ..Default::default()
                });
            pending.up = pending.up.saturating_add(up);
            pending.down = pending.down.saturating_add(down);
            pending.disk = pending.disk.saturating_add(disk);
            pending.peers_max = pending.peers_max.max(peers);
        }
    }

    pub fn tick(&mut self, at_unix: u64) -> (Sample, TickDetail) {
        let mut sample = Sample {
            at_unix,
            up: 0,
            down: 0,
            disk: 0,
        };
        let mut detail = TickDetail::default();
        let shares = std::mem::take(&mut self.pending);
        for traffic in shares.values() {
            sample.up = sample.up.saturating_add(traffic.up);
            sample.down = sample.down.saturating_add(traffic.down);
            sample.disk = sample.disk.saturating_add(traffic.disk);
            if traffic.air {
                detail.air.up = detail.air.up.saturating_add(traffic.up);
                detail.air.down = detail.air.down.saturating_add(traffic.down);
            }
            detail.peers = detail.peers.saturating_add(traffic.peers_max);
        }
        if let Some(last) = self.history.back_mut()
            && sample.at_unix <= last.sample.at_unix
        {
            sample.at_unix = last.sample.at_unix;
            last.sample.up = last.sample.up.saturating_add(sample.up);
            last.sample.down = last.sample.down.saturating_add(sample.down);
            last.sample.disk = last.sample.disk.saturating_add(sample.disk);
            for (hash, share) in shares {
                let prev = last.shares.entry(hash).or_insert_with(|| PendingTraffic {
                    name: share.name.clone(),
                    air: share.air,
                    ..Default::default()
                });
                prev.up = prev.up.saturating_add(share.up);
                prev.down = prev.down.saturating_add(share.down);
                prev.peers_max = prev.peers_max.max(share.peers_max);
            }
        } else {
            if let Some(last) = self.sample() {
                let start = (last.at_unix + 1).max(at_unix.saturating_sub(1799));
                for at_unix in start..at_unix {
                    self.push_frame(Frame {
                        sample: Sample {
                            at_unix,
                            up: 0,
                            down: 0,
                            disk: 0,
                        },
                        shares: HashMap::new(),
                    });
                }
            }
            self.push_frame(Frame { sample, shares });
        }
        (sample, detail)
    }

    fn push_frame(&mut self, frame: Frame) {
        if self.history.len() == 1800 {
            self.history.pop_front();
        }
        self.history.push_back(frame);
    }

    pub fn sample(&self) -> Option<Sample> {
        self.history.back().map(|frame| frame.sample)
    }

    pub fn history(&self) -> History {
        History {
            end_unix: self.sample().map_or(0, |sample| sample.at_unix),
            up: self.history.iter().map(|f| f.sample.up).collect(),
            down: self.history.iter().map(|f| f.sample.down).collect(),
            disk: self.history.iter().map(|f| f.sample.disk).collect(),
        }
    }

    pub fn window(&self, from_unix: u64, to_unix: u64) -> Vec<WindowShare> {
        let mut totals: HashMap<&str, WindowShare> = HashMap::new();
        for frame in &self.history {
            if !(from_unix..=to_unix).contains(&frame.sample.at_unix) {
                continue;
            }
            for (hash, share) in &frame.shares {
                let total = totals.entry(hash).or_insert_with(|| WindowShare {
                    info_hash: hash.clone(),
                    name: share.name.clone(),
                    up: 0,
                    down: 0,
                    peers_max: 0,
                });
                total.up = total.up.saturating_add(share.up);
                total.down = total.down.saturating_add(share.down);
                total.peers_max = total.peers_max.max(share.peers_max);
            }
        }
        let mut shares: Vec<_> = totals
            .into_values()
            .filter(|s| s.up > 0 || s.down > 0)
            .collect();
        shares.sort_unstable_by(|a, b| {
            b.up.saturating_add(b.down)
                .cmp(&a.up.saturating_add(a.down))
                .then_with(|| a.info_hash.cmp(&b.info_hash))
        });
        shares
    }
}

fn counter_delta(last: u64, now: u64) -> u64 {
    now.checked_sub(last).unwrap_or(now)
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_tells_airs_part_and_the_peers_that_exchanged_data() {
        let dir = tempfile::tempdir().unwrap();
        let mut telemetry = Telemetry::load(dir.path()).unwrap();
        let seed = |hash: &str, kind| Seed {
            info_hash: hash.into(),
            kind,
            ..Seed::default()
        };
        let (mut air, mut intake, mut idle) = (
            seed("a", Kind::Air),
            seed("b", Kind::Intake),
            seed("c", Kind::Intake),
        );
        telemetry.add_traffic(&mut air, (100, 0, 0), 7);
        telemetry.add_traffic(&mut intake, (30, 500, 500), 20);
        telemetry.add_traffic(&mut idle, (0, 0, 0), 50);
        let (sample, detail) = telemetry.tick(1000);
        assert_eq!((sample.up, sample.down), (130, 500));
        assert_eq!(detail.air, UpDown { up: 100, down: 0 });
        // The idle torrent moved nothing: its peers did not exchange data.
        assert_eq!(detail.peers, 27);
        let (sample, detail) = telemetry.tick(1001);
        assert_eq!((sample.up, detail), (0, TickDetail::default()));
    }
}
