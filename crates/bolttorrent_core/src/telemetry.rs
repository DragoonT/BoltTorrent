use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Context;
use chrono::{DateTime, Local, NaiveDate};
use parking_lot::Mutex;

use crate::{
    miles::copy_milestones,
    status::{Event, EventKind, History, Sample, WindowShare, sanitize},
    store::{AirHours, CopyMark, DayTotals, Kind, Seed, UpDown, save_json},
    trend::{
        ChartSpan, GivenDays, LastUploads, MonthGiven, Moved, Part, Received, Trend, UploadDays,
    },
};

mod half_hour;
use half_hour::HalfHour;

const EVENT_CAP: usize = 1000;
/// What comes by the hundred (a list of dead trackers, the checks of every start) leaves a full
/// journal before anything else does, until this many of the kind are left.
const ROUTINE_CAPS: [(EventKind, usize); 3] = [
    (EventKind::TrackerError, 200),
    (EventKind::CheckDone, 100),
    (EventKind::Upload, 400),
];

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
    /// When the download was last seen receiving nothing, and the milliseconds not counted yet.
    stall_mark: Option<Instant>,
    stall_carry_ms: u64,
    /// Since when it runs (not checking, not paused).
    running_since: Option<Instant>,
}

/// What a download is doing, for the time it stands (`Seed::stalled_secs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fetching {
    /// Running and unfinished.
    Going,
    /// Not running, and nobody stopped it: the session starts or stops, or the check every start
    /// begins with. The time stands still, so a restart does not begin it again.
    Held,
    /// Paused, queued, finished or failed.
    Over,
}

/// The longest step of a counter: the PC slept, or the program hung, for the rest.
const LONGEST_STEP_SECS: u64 = 60;

/// A look that brings this many new seconds was only late (the disk, a command): each of them gets
/// its share of what moved. With more there was a pause, and it all goes to the last one.
pub const SHARED_SECS: u64 = 3;

/// How far back the clock may step as part of its ordinary correction.
const CLOCK_SLACK_SECS: u64 = 5;

impl Observation {
    /// Adds the time seeding since the last look to the seed's total.
    pub fn count_seeding(&mut self, seed: &mut Seed, seeding: bool, now: Instant) {
        if !seeding {
            self.seeding_mark = None;
            return;
        }
        if let Some(mark) = self.seeding_mark {
            // `Instant` runs on while the PC sleeps. A night asleep is neither seeding nor idle
            // time: counted, it would reach a share limit (and its action) at the first look.
            let step = u64::try_from(now.saturating_duration_since(mark).as_millis()).unwrap_or(0);
            let ms = self.seeding_carry_ms + step.min(LONGEST_STEP_SECS * 1000);
            seed.seeding_secs = seed.seeding_secs.saturating_add(ms / 1000);
            self.seeding_carry_ms = ms % 1000;
        }
        self.seeding_mark = Some(now);
    }

    /// Adds the time without a received byte since the last look to the seed's `stalled_secs`.
    pub fn count_stall(&mut self, seed: &mut Seed, fetching: Fetching, received: bool, now: Instant) {
        if fetching == Fetching::Over || received {
            seed.stalled_secs = 0;
            self.stall_carry_ms = 0;
        }
        if fetching != Fetching::Going {
            self.stall_mark = None;
            return;
        }
        if let Some(mark) = self.stall_mark.filter(|_| !received) {
            let step = u64::try_from(now.saturating_duration_since(mark).as_millis()).unwrap_or(0);
            let ms = self.stall_carry_ms + step.min(LONGEST_STEP_SECS * 1000);
            seed.stalled_secs = seed.stalled_secs.saturating_add(ms / 1000);
            self.stall_carry_ms = ms % 1000;
        }
        self.stall_mark = Some(now);
    }

    pub fn note_running(&mut self, running: bool, now: Instant) {
        self.running_since = running.then(|| self.running_since.unwrap_or(now));
    }

    pub fn running_secs(&self, now: Instant) -> u64 {
        self.running_since
            .map_or(0, |since| now.saturating_duration_since(since).as_secs())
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

struct UploadSpell {
    name: String,
    kind: Kind,
    start: u64,
    date: Option<NaiveDate>,
    last: u64,
    bytes: u64,
    peers: u32,
}

impl UploadSpell {
    fn ended(&self, at_unix: u64, date: Option<NaiveDate>) -> bool {
        at_unix.saturating_sub(self.last) >= 600 || date != self.date
    }
}

pub(crate) struct Telemetry {
    path: PathBuf,
    /// Newest first, each with the revision it made.
    events: VecDeque<(u64, Event)>,
    events_rev: u64,
    dirty: bool,
    /// Held by whoever writes the file, from before the copy to write is taken: the last one taken is
    /// the last one written.
    file: Arc<Mutex<()>>,
    half_hour: HalfHour,
    /// This run has counted a second: the ones before it are an earlier run's.
    counted: bool,
    /// When the last look was, unix milliseconds.
    looked_ms: u64,
    /// What is remembered past the half hour; `trend_new`: nothing was kept before this start.
    trend: Trend,
    trend_new: bool,
    pub observed: HashMap<String, Observation>,
    pending: HashMap<String, PendingTraffic>,
    spells: HashMap<String, UploadSpell>,
    /// Bytes up and down of each torrent since the program started: only of those that moved any.
    moved: HashMap<String, UpDown>,
    /// The incoming counter of Air's session at the last look, and when that was.
    air_seen: Option<(u64, u64)>,
    /// Issue #37: every event goes into the journal of torrents too.
    pub told: Option<Arc<librqbit::Journal>>,
}

/// Keeps a file that cannot be read beside the new one that is begun; behind a symbolic link that is where it leads.
pub(crate) fn set_damaged_aside(path: &Path) {
    if let Ok(real) = librqbit::sync::behind_links(path) {
        let _ = std::fs::rename(&real, real.with_extension("json.damaged"));
    }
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
                    set_damaged_aside(&path);
                    VecDeque::new()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => VecDeque::new(),
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        };
        events.truncate(EVENT_CAP);
        let events_rev = events.len() as u64;
        let (trend, kept) = Trend::load(data_dir);
        let mut out = Self {
            path,
            events_rev,
            events: (1..=events_rev).rev().zip(events).collect(),
            dirty: false,
            file: Arc::default(),
            half_hour: HalfHour::default(),
            counted: false,
            looked_ms: 0,
            trend,
            trend_new: !kept,
            observed: HashMap::new(),
            pending: HashMap::new(),
            spells: HashMap::new(),
            moved: HashMap::new(),
            air_seen: None,
            told: None,
        };
        out.resume(unix_now());
        Ok(out)
    }

    /// The half hour goes on over a restart: its seconds before this start are those of the ten
    /// second steps kept.
    fn resume(&mut self, now: u64) {
        for (at, secs, moved, shares) in self.trend.recent(now) {
            self.half_hour.pad(at, false);
            for i in 0..secs {
                let of = |v: u64, i: u64| share_of(v, i, secs);
                let sample = Sample {
                    at_unix: at + i,
                    up: of(moved.up, i),
                    air_up: of(moved.air_up, i),
                    down: of(moved.down, i),
                    disk: of(moved.disk, i),
                };
                let part = |s: &'_ WindowShare| (of(s.up, i), of(s.down, i));
                let parts: Vec<Part> = shares
                    .iter()
                    .map(|s| {
                        let (up, down) = part(s);
                        Part { info_hash: &s.info_hash, name: &s.name, air: s.air, up, down, peers: s.peers_max }
                    })
                    .collect();
                self.half_hour.push(sample, true, &parts);
            }
        }
    }

    /// What the list knows, at the start: the hours the long history misses, and the torrents
    /// that are still there.
    pub fn settle(&mut self, daily: &BTreeMap<String, DayTotals>, seeds: &[Seed], now: u64) {
        self.trend.import(daily, seeds, now, self.trend_new);
        self.trend.keep_only(seeds);
    }

    /// A copy to write with no lock held.
    pub fn trend(&self) -> Trend {
        self.trend.clone()
    }

    pub fn record_event(&mut self, kind: EventKind, seed: Option<&Seed>, text: &str) {
        self.record_event_at(kind, seed, text, unix_now());
    }

    fn record_event_at(&mut self, kind: EventKind, seed: Option<&Seed>, text: &str, at_unix: u64) {
        self.push_event(
            kind,
            seed.map(|s| s.kind),
            seed.map(|s| s.info_hash.as_str()),
            seed.map(|s| s.shown_name()),
            text,
            at_unix,
        );
    }

    /// A download that never came to the list: it has a name and no torrent.
    pub fn record_not_added(&mut self, name: &str, text: &str) {
        self.push_event(EventKind::TorrentError, Some(Kind::Intake), None, Some(name), text, unix_now());
    }

    pub fn record_link_event(&mut self, kind: EventKind, scope: Kind, text: &str) {
        self.push_event(kind, Some(scope), None, None, text, unix_now());
    }

    fn push_event(
        &mut self,
        kind: EventKind,
        scope: Option<Kind>,
        hash: Option<&str>,
        name: Option<&str>,
        text: &str,
        at_unix: u64,
    ) {
        self.events_rev += 1;
        let event = Event {
            at_unix,
            kind,
            scope,
            info_hash: hash.map(str::to_owned),
            name: name.map(str::to_owned),
            text: sanitize(text),
            hidden: false,
        };
        if let Some(journal) = &self.told {
            crate::engine::tell_event(journal, &event, false);
        }
        self.events.push_front((self.events_rev, event));
        if self.events.len() > EVENT_CAP {
            self.drop_one_event();
        }
        self.dirty = true;
    }

    /// Makes room in a full journal: the oldest of a routine kind that has more than its share,
    /// else the oldest of all.
    fn drop_one_event(&mut self) {
        let too_many = |kind: EventKind| {
            ROUTINE_CAPS.iter().any(|&(routine, cap)| {
                routine == kind && self.events.iter().filter(|(_, e)| e.kind == kind).count() > cap
            })
        };
        let crowded: Vec<EventKind> = ROUTINE_CAPS
            .iter()
            .map(|&(kind, _)| kind)
            .filter(|&kind| too_many(kind))
            .collect();
        match self
            .events
            .iter()
            .rposition(|(_, e)| crowded.contains(&e.kind))
        {
            Some(oldest) => {
                self.events.remove(oldest);
            }
            None => {
                self.events.pop_back();
            }
        }
    }

    /// Something in it is not in its file yet, or only on its way there.
    pub fn is_unsaved(&self) -> bool {
        self.dirty || self.file.is_locked()
    }

    /// Something in it waits for somebody to write it.
    pub fn waits_for_a_save(&self) -> bool {
        self.dirty && !self.file.is_locked()
    }

    pub fn events_rev(&self) -> u64 {
        self.events_rev
    }

    pub fn events(&self) -> Vec<Event> {
        self.events.iter().map(|(_, e)| e.clone()).collect()
    }

    /// Revisions identify rows for this run, even after a new event moves them down the list.
    pub fn journal(&self) -> (u64, Vec<(u64, Event)>) {
        (self.events_rev, self.events.iter().cloned().collect())
    }

    pub fn events_since(&self, revision: u64) -> (u64, Vec<Event>) {
        let new = self.events.iter().take_while(|(rev, _)| *rev > revision);
        (self.events_rev, new.map(|(_, e)| e.clone()).collect())
    }

    pub fn update_copy_marks(
        &mut self,
        seed: &mut Seed,
        selected_bytes: u64,
        at_unix: u64,
    ) -> bool {
        let total = seed.uploaded_total.checked_div(selected_bytes).unwrap_or(0);
        let first_copy_unix = seed.first_copy_unix;
        let reached = copy_milestones().take_while(|&copies| {
            u64::from(copies) <= total || (copies == 1 && first_copy_unix.is_some())
        });
        if seed.copy_marks_since.is_none() {
            seed.copy_marks.extend(reached.map(|copies| CopyMark {
                copies,
                at_unix: if copies == 1 { first_copy_unix } else { None },
            }));
            seed.copy_marks_since = Some(at_unix);
            return true;
        }
        let mut highest = None;
        for copies in reached {
            if seed.copy_marks.iter().any(|mark| mark.copies == copies) {
                continue;
            }
            seed.copy_marks.push(CopyMark {
                copies,
                at_unix: Some(if copies == 1 {
                    first_copy_unix.unwrap_or(at_unix)
                } else {
                    at_unix
                }),
            });
            if copies == 1 && first_copy_unix.is_none() {
                seed.first_copy_unix = Some(at_unix);
                self.record_event_at(
                    EventKind::FirstCopy,
                    Some(seed),
                    "Uploaded one full copy",
                    at_unix,
                );
            }
            highest = Some(copies);
        }
        if let Some(copies) = highest.filter(|&copies| copies > 1) {
            self.record_event_at(EventKind::Copies, Some(seed), &copies.to_string(), at_unix);
        }
        highest.is_some()
    }

    pub fn add_traffic(&mut self, seed: &mut Seed, now: (u64, u64, u64), peers: u32, at_unix: u64) {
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
        if up > 0 {
            seed.up_hours.add(at_unix, up);
            self.trend.count_day(&seed.info_hash, at_unix, up);
            let name = seed.shown_name();
            self.trend.count_month(&seed.info_hash, name, seed.total_bytes, at_unix, up);
            self.add_spell_upload(seed, up, peers, at_unix);
        }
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
        self.count_moved(&seed.info_hash, up, down);
    }

    fn count_moved(&mut self, hash: &str, up: u64, down: u64) {
        if up == 0 && down == 0 {
            return;
        }
        if let Some(moved) = self.moved.get_mut(hash) {
            moved.up = moved.up.saturating_add(up);
            moved.down = moved.down.saturating_add(down);
        } else {
            self.moved.insert(hash.to_owned(), UpDown { up, down });
        }
    }

    /// Bytes of each torrent since the program started. One that is not here moved nothing.
    pub fn moved(&self) -> &HashMap<String, UpDown> {
        &self.moved
    }

    /// What a direct download (issue #46) received since the last look: it counts with the
    /// torrents' traffic, in the chart, the day and its own.
    pub fn count_direct(&mut self, id: &str, name: &str, bytes: u64) {
        let traffic = self.pending.entry(id.to_owned()).or_insert_with(|| PendingTraffic {
            name: name.into(),
            ..Default::default()
        });
        traffic.down = traffic.down.saturating_add(bytes);
        traffic.disk = traffic.disk.saturating_add(bytes);
        self.count_moved(id, 0, bytes);
    }

    pub fn record_direct_event(&mut self, kind: EventKind, id: &str, name: &str, text: &str) {
        self.push_event(kind, Some(Kind::Intake), Some(id), Some(name), text, unix_now());
    }

    /// A look at Air's running session: the peers that connected since the last one, and the
    /// time it ran.
    pub fn count_air(&mut self, hours: &mut AirHours, incoming: u64, at_unix: u64) {
        let (seen, last) = self.air_seen.unwrap_or((0, at_unix));
        let secs = at_unix.saturating_sub(last).min(LONGEST_STEP_SECS);
        hours.add(at_unix, counter_delta(seen, incoming), secs);
        self.air_seen = Some((incoming, at_unix));
    }

    /// Air's session is over: the next one counts from zero.
    pub fn air_stopped(&mut self) {
        self.air_seen = None;
    }

    fn add_spell_upload(&mut self, seed: &Seed, up: u64, peers: u32, at_unix: u64) {
        let date = local_date(at_unix);
        // A refresh can see fresh traffic before the next tick closes the previous spell.
        if self
            .spells
            .get(&seed.info_hash)
            .is_some_and(|s| s.ended(at_unix, date))
            && let Some(spell) = self.spells.remove(&seed.info_hash)
        {
            self.record_upload_spell(&seed.info_hash, spell);
        }
        let spell = self
            .spells
            .entry(seed.info_hash.clone())
            .or_insert_with(|| UploadSpell {
                name: seed.shown_name().to_owned(),
                kind: seed.kind,
                start: at_unix,
                date,
                last: at_unix,
                bytes: 0,
                peers: 0,
            });
        spell.last = spell.last.max(at_unix);
        spell.bytes = spell.bytes.saturating_add(up);
        spell.peers = spell.peers.max(peers);
    }

    /// A spell that ended goes into the journal at the time of its last upload, so it stays on
    /// the day its traffic went out (a spell cut by midnight is dated 23:59, not 00:00).
    fn record_upload_spell(&mut self, hash: &str, spell: UploadSpell) {
        if spell.bytes >= 64 * 1024 {
            let secs = spell.last.saturating_sub(spell.start).saturating_add(1);
            let text = format!("bytes={};secs={secs};peers={}", spell.bytes, spell.peers);
            self.push_event(
                EventKind::Upload,
                Some(spell.kind),
                Some(hash),
                Some(&spell.name),
                &text,
                spell.last,
            );
        }
    }

    /// A tab's session stops (the app closes, the adapter goes): its spells of uploading end
    /// here and go into the journal, instead of being lost with the memory they live in.
    pub fn close_spells(&mut self, kind: Kind) {
        let ended: Vec<_> = self
            .spells
            .extract_if(|_, spell| spell.kind == kind)
            .collect();
        for (hash, spell) in ended {
            self.record_upload_spell(&hash, spell);
        }
    }

    /// The torrent leaves the list. What it sent day by day, for one that may come back
    /// (`Trend::put`).
    pub fn remove_seed(&mut self, hash: &str) -> Vec<(u64, u64)> {
        self.observed.remove(hash);
        self.spells.remove(hash);
        self.moved.remove(hash);
        self.trend.take(hash)
    }

    /// The torrent is back with what `remove_seed` gave.
    pub fn put_days(&mut self, hash: &str, days: Vec<(u64, u64)>) {
        self.trend.put(hash, days);
    }

    /// A new version of a torrent took its place in the list (issue #196): what the old one sent on each day and its
    /// lines in the journal are the new one's from now on.
    pub fn goes_on_as(&mut self, old: &str, new: &str) {
        let days = self.remove_seed(old);
        self.put_days(new, days);
        for (_, event) in &mut self.events {
            if event.info_hash.as_deref() == Some(old) {
                event.info_hash = Some(new.to_owned());
                self.dirty = true;
            }
        }
        // The window reads the journal again (`hide_events`).
        self.events_rev += 1;
    }

    /// A look at a whole second.
    #[cfg(test)]
    pub fn tick(&mut self, at_unix: u64) -> (Sample, TickDetail) {
        self.tick_at(at_unix * 1000)
    }

    /// How many new seconds a look at `at_ms` brings after the last one counted, `last`. Looks come
    /// about a second apart, and never exactly: by the clock's seconds alone one early by a
    /// hair falls into the second that is counted already, and the next one leaves a hole (issue #102).
    /// So the time between the looks says how many, and the clock only keeps it within a second of itself.
    fn new_seconds(&self, at_ms: u64, last: u64) -> u64 {
        let ms = |v: u64| i64::try_from(v).unwrap_or(i64::MAX);
        let since_last = ms(at_ms) - ms(last.saturating_mul(1000));
        let between = (ms(at_ms) - ms(self.looked_ms) + 500).div_euclid(1000);
        let least = (since_last - 1500).div_euclid(1000) + 1;
        let most = (since_last + 500).div_euclid(1000);
        u64::try_from(between.clamp(least, most)).unwrap_or(0)
    }

    /// Counts what moved since the last look, at `at_ms` (unix milliseconds).
    pub fn tick_at(&mut self, at_ms: u64) -> (Sample, TickDetail) {
        let at_unix = at_ms / 1000;
        self.follow_clock(at_ms);
        if !self.spells.is_empty() {
            let date = local_date(at_unix);
            let ended: Vec<_> = self
                .spells
                .extract_if(|_, spell| spell.ended(at_unix, date))
                .collect();
            for (hash, spell) in ended {
                self.record_upload_spell(&hash, spell);
            }
        }
        let mut sample = Sample {
            at_unix,
            up: 0,
            air_up: 0,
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
        sample.air_up = detail.air.up;
        let moved = Moved {
            up: sample.up,
            air_up: sample.air_up,
            down: sample.down,
            disk: sample.disk,
        };
        let parts: Vec<Part> = shares
            .iter()
            .filter(|(_, s)| s.up > 0 || s.down > 0)
            .map(|(hash, s)| Part {
                info_hash: hash,
                name: &s.name,
                air: s.air,
                up: s.up,
                down: s.down,
                peers: s.peers_max,
            })
            .collect();
        let first = !std::mem::replace(&mut self.counted, true);
        let last = self.half_hour.last().map(|last| last.at_unix);
        let new = match last {
            Some(last) if !first => self.new_seconds(at_ms, last),
            last => last.map_or(1, |last| at_unix.saturating_sub(last)),
        };
        self.looked_ms = at_ms;
        match last {
            Some(last) if new == 0 => {
                sample.at_unix = last;
                self.trend.add(last, moved, parts.iter().copied());
                self.half_hour.add_to_last(sample, &parts);
            }
            Some(last) if !first && new <= SHARED_SECS => {
                for i in 0..new {
                    let of = |v| share_of(v, i, new);
                    let at_unix = last + 1 + i;
                    let share = Sample {
                        at_unix,
                        up: of(sample.up),
                        air_up: of(sample.air_up),
                        down: of(sample.down),
                        disk: of(sample.disk),
                    };
                    let moved = Moved {
                        up: share.up,
                        air_up: share.air_up,
                        down: share.down,
                        disk: share.disk,
                    };
                    let parts: Vec<Part> = parts
                        .iter()
                        .map(|p| Part { up: of(p.up), down: of(p.down), ..*p })
                        .filter(|p| p.up > 0 || p.down > 0)
                        .collect();
                    self.trend.add(at_unix, moved, parts.iter().copied());
                    self.half_hour.push(share, true, &parts);
                }
                sample.at_unix = last + new;
            }
            _ => {
                // A look that came late still looked; after a minute the computer slept, and before
                // the first look BoltTorrent was closed.
                let late = last.is_some_and(|last| at_unix.saturating_sub(last) <= LONGEST_STEP_SECS);
                self.trend.add(at_unix, moved, parts.iter().copied());
                self.half_hour.pad(at_unix, late && !first);
                self.half_hour.push(sample, true, &parts);
            }
        }
        (sample, detail)
    }

    /// The clock was set back (a PC that started with a wrong time, then asked a time server):
    /// what was recorded moves with it, so the graph goes on from here. Without this every
    /// second would be added to the last one until the clock is there again.
    fn follow_clock(&mut self, at_ms: u64) {
        let at_unix = at_ms / 1000;
        let Some(last) = self.half_hour.last().map(|last| last.at_unix) else {
            return;
        };
        if at_unix.saturating_add(CLOCK_SLACK_SECS) >= last {
            return;
        }
        let back = last - at_unix + 1;
        self.half_hour.set_back(back);
        self.looked_ms = at_ms.saturating_sub(1000);
        for spell in self.spells.values_mut() {
            spell.start = spell.start.saturating_sub(back);
            spell.last = spell.last.saturating_sub(back);
            spell.date = local_date(spell.start);
        }
        self.trend.set_back(back);
    }

    /// The last second this run counted.
    pub fn sample(&self) -> Option<Sample> {
        self.half_hour.last().filter(|_| self.counted)
    }

    pub fn history(&self, span: ChartSpan) -> History {
        let last = self.half_hour.last().map(|last| last.at_unix);
        if span != ChartSpan::HalfHour {
            return self.trend.history(span, last.unwrap_or_else(unix_now));
        }
        let all = |of: fn(Sample) -> u64| self.half_hour.seconds().map(|(s, _)| of(s)).collect();
        History {
            end_unix: last.unwrap_or(0),
            step: 1,
            secs: self.half_hour.seconds().map(|(_, ran)| u32::from(ran)).collect(),
            up: all(|s| s.up),
            air_up: all(|s| s.air_up),
            down: all(|s| s.down),
            disk: all(|s| s.disk),
            ..History::default()
        }
    }

    /// What came down in the last `secs` seconds, bytes: in all, and by torrent (or file from a
    /// link). None until this run has counted that many in a row.
    pub fn down_of_late(&self, secs: u64) -> Option<(u64, HashMap<&str, u64>)> {
        self.half_hour.down_of_late(usize::try_from(secs).ok()?)
    }

    pub fn minutes(&self, hash: &str) -> Vec<u64> {
        let [up, _] = self.half_hour.minutes(hash, 0);
        up
    }

    /// What the torrent received since `since`, when it was added.
    pub fn received(&self, hash: &str, since: u64) -> Received {
        let [_, minutes] = self.half_hour.minutes(hash, since);
        let now = self.half_hour.last().map_or_else(unix_now, |last| last.at_unix);
        Received { minutes, ..self.trend.received(hash, since, now) }
    }

    pub fn upload_days(&self, hash: &str) -> UploadDays {
        self.trend.upload_days(hash, unix_now())
    }

    pub fn last_uploads(&self) -> LastUploads {
        self.trend.last_uploads(unix_now())
    }

    pub fn months(&self) -> Vec<MonthGiven> {
        self.trend.months()
    }

    pub fn given(&self, days: u64) -> GivenDays {
        self.trend.given(days, unix_now())
    }

    pub fn window(&self, span: ChartSpan, from_unix: u64, to_unix: u64) -> Vec<WindowShare> {
        if span != ChartSpan::HalfHour {
            return self.trend.window(span, from_unix, to_unix);
        }
        self.half_hour.window(from_unix, to_unix)
    }
}

/// Writes the journal when something in it is new. Blocks for the disk, `telemetry` locked for the copy alone.
pub(crate) fn save_events(telemetry: &Mutex<Telemetry>) -> anyhow::Result<()> {
    let file = telemetry.lock().file.clone();
    let _turn = file.lock();
    let (path, events) = {
        let mut t = telemetry.lock();
        if !std::mem::take(&mut t.dirty) {
            return Ok(());
        }
        (t.path.clone(), t.events())
    };
    let saved = save_json(&path, &events);
    if saved.is_err() {
        telemetry.lock().dirty = true;
    }
    saved
}

/// Clears rows (by their revisions) from the journal's lists, or brings them back
/// (`hidden` false). Nothing is removed: what counts events (the charts' losses of the
/// adapter, Health, the awards, the programs) reads hidden ones as before. The file is
/// written first, then the rows change: a failed write leaves them as they were. Returns the
/// new revision. Blocks as `save_events` does.
pub(crate) fn hide_events(
    telemetry: &Mutex<Telemetry>,
    ids: &[u64],
    hidden: bool,
) -> anyhow::Result<u64> {
    let ids: HashSet<u64> = ids.iter().copied().collect();
    let file = telemetry.lock().file.clone();
    let _turn = file.lock();
    let (path, events, was_dirty) = {
        let mut t = telemetry.lock();
        if !t.events.iter().any(|(id, e)| ids.contains(id) && e.hidden != hidden) {
            return Ok(t.events_rev);
        }
        let mut events = t.events();
        for ((id, _), e) in t.events.iter().zip(&mut events) {
            if ids.contains(id) {
                e.hidden = hidden;
            }
        }
        (t.path.clone(), events, std::mem::take(&mut t.dirty))
    };
    let saved = save_json(&path, &events);
    let mut t = telemetry.lock();
    if let Err(e) = saved {
        t.dirty |= was_dirty;
        return Err(e);
    }
    for (id, e) in &mut t.events {
        if ids.contains(id) {
            e.hidden = hidden;
        }
    }
    // A new revision without a new row: the window reads the journal again, and nothing
    // in it is news (`events_since` goes by the rows' own revisions).
    t.events_rev += 1;
    Ok(t.events_rev)
}

/// These torrents are back in the list: the newest «removed» of each leaves the journal, as
/// if they had never left (`hide_events`: it is kept for what counts events).
pub(crate) fn hide_removals(telemetry: &Mutex<Telemetry>, hashes: &[String]) {
    let ids: Vec<u64> = {
        let t = telemetry.lock();
        let removal_of = |hash: &String| {
            let of_it = |e: &Event| e.kind == EventKind::Removed && e.info_hash.as_ref() == Some(hash);
            t.events.iter().find(|(_, e)| of_it(e)).map(|(id, _)| *id)
        };
        hashes.iter().filter_map(removal_of).collect()
    };
    if let Err(e) = hide_events(telemetry, &ids, true) {
        tracing::warn!("The journal still says removed: {e:#}");
    }
}

/// Second `i` of `secs` gets its part of `v`; the first has the rest of the division too.
fn share_of(v: u64, i: u64, secs: u64) -> u64 {
    v / secs + if i == 0 { v % secs } else { 0 }
}

fn counter_delta(last: u64, now: u64) -> u64 {
    now.checked_sub(last).unwrap_or(now)
}

fn local_date(at_unix: u64) -> Option<NaiveDate> {
    DateTime::from_timestamp(i64::try_from(at_unix).ok()?, 0)
        .map(|time| time.with_timezone(&Local).date_naive())
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests;
