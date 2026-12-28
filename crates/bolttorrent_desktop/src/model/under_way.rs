//! Torrents on their way into the list (issue #113). The engine answers an add only once it has looked at the
//! files on the disk, and a disk that sleeps or is at work takes half a minute over that. Meanwhile the
//! torrent stands in the list all the same: a row the window makes itself out of what the add dialog knows.
//! The engine never hears of it and nothing saves it, so its rules about what gets into the saved list hold
//! as they are.
//!
//! A disk that answers within `QUICK`, as nearly all do, never brings such a row about: the engine's own is
//! there by then. Later on that one takes the place of the window's, under the same hash.

use std::{borrow::Cow, time::Instant};

use super::*;
use crate::api::{AddRequest, Asked, Preview, TorrentRecord};

/// How long an add is waited for without a word: the dialog says «Запускаем…», and no row comes.
pub const QUICK: Duration = Duration::from_millis(250);

/// The list is made anew for these rows no oftener than this, however many adds begin and end meanwhile: it may have
/// thousands of torrents, and a press may bring hundreds.
const DRAWN_EVERY: Duration = Duration::from_millis(100);

/// After the engine's yes its row comes with the next snapshot. If it does not (removed at once by a rule, say), the
/// window's own goes all the same.
const LONGEST_AFTER: Duration = Duration::from_secs(5);

/// One add the engine has not answered, or answered just now.
pub struct UnderWay {
    id: u64,
    row: Torrent,
    /// It goes before the others of the queue.
    to_top: bool,
    /// `QUICK` is over: it is told of in the list.
    shown: bool,
    /// The others that were added with it are done with.
    in_turn: bool,
    /// The engine took it.
    taken: Option<Instant>,
}

impl UnderWay {
    fn is(&self, t: &Torrent) -> bool {
        t.info_hash.eq_ignore_ascii_case(&self.row.info_hash)
    }

}

/// A hash as they are compared, in whatever case it came.
fn key(hash: &str) -> Cow<'_, str> {
    match hash.bytes().any(|b| b.is_ascii_uppercase()) {
        true => hash.to_ascii_lowercase().into(),
        false => hash.into(),
    }
}

/// Puts the adds that are told of into a list that may have some of them already, each behind the one before it.
/// The list is gone through once, whatever their number.
fn put_shown(ways: &[UnderWay], s: &mut Snapshot) {
    let shown = || ways.iter().filter(|u| u.shown);
    let mut places: HashMap<String, Option<usize>> =
        shown().map(|u| (key(&u.row.info_hash).into_owned(), None)).collect();
    if places.is_empty() {
        return;
    }
    #[cfg(test)]
    WALKS.set(WALKS.get() + 1);
    let mut last = None;
    for (i, t) in s.torrents.iter().enumerate() {
        last = last.max(t.queue_pos);
        if let Some(place @ None) = places.get_mut(&*key(&t.info_hash)) {
            *place = Some(i);
        }
    }
    let (air_up, intake_up) = (s.link.is_up(), s.intake_link.is_up());
    for u in shown() {
        let Some(place) = places.get_mut(&*key(&u.row.info_hash)) else { continue };
        match *place {
            // In the list and not in its session yet, though that runs: the engine is at its files.
            Some(i) => {
                let t = &mut s.torrents[i];
                let up = if u.row.kind == Kind::Air { air_up } else { intake_up };
                if up && t.asked.is_none() && matches!(t.state, StateName::WaitingNetwork | StateName::WaitingAdapter) {
                    t.asked = Some(Asked::Look);
                    t.state = u.row.state;
                }
            }
            None => {
                let mut row = u.row.clone();
                row.asked = Some(if u.in_turn { Asked::Add } else { Asked::AddInTurn });
                // Where the engine will put it, so that its row does not move when it does.
                if row.kind == Kind::Intake {
                    row.queue_pos = Some(if u.to_top { 0 } else { last.map_or(0, |p| p.saturating_add(1)) });
                    last = last.max(row.queue_pos);
                }
                *place = Some(s.torrents.len());
                s.torrents.push(row);
            }
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How often a list was gone through to put these rows into it.
    pub static WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl AppModel {
    /// The engine is about to be asked for this. In `QUICK` it has a row, unless `add_ends` came first. `in_turn`:
    /// nothing goes before it (else `add_in_turn` says when its turn has come).
    pub fn add_begins(&mut self, req: &AddRequest, p: &Preview, in_turn: bool, cx: &mut Context<Self>) -> u64 {
        let id = self.note_way(req, p, in_turn);
        self.show_ways(id..=id, cx);
        id
    }

    /// `add_begins` for all of one press: only the first is in turn, and their rows come together. None: this one
    /// brings no row.
    pub fn adds_begin<'a>(
        &mut self,
        adds: impl IntoIterator<Item = Option<(&'a AddRequest, &'a Preview)>>,
        cx: &mut Context<Self>,
    ) -> Vec<Option<u64>> {
        let first = self.adding.last_way + 1;
        let adds = adds.into_iter().enumerate();
        let ids = adds.map(|(i, add)| add.map(|(req, p)| self.note_way(req, p, i == 0))).collect();
        self.show_ways(first..=self.adding.last_way, cx);
        ids
    }

    fn note_way(&mut self, req: &AddRequest, p: &Preview, in_turn: bool) -> u64 {
        self.adding.last_way += 1;
        let id = self.adding.last_way;
        let row = row_of(req, p);
        let usual = || self.snap.as_deref().is_some_and(|s| s.settings.adding.add_to_top);
        let to_top = req.opts.add_to_top.unwrap_or_else(usual);
        self.adding.under_way.push(UnderWay { id, row, to_top, shown: false, in_turn, taken: None });
        id
    }

    /// Those of `ids` that are not over by then are in the list after `QUICK`.
    fn show_ways(&mut self, ids: std::ops::RangeInclusive<u64>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(QUICK).await;
            let _ = this.update(cx, |m, cx| {
                let mut any = false;
                for u in m.adding.under_way.iter_mut().filter(|u| ids.contains(&u.id)) {
                    any |= !std::mem::replace(&mut u.shown, true);
                }
                if any {
                    m.redraw_under_way(cx);
                }
            });
        })
        .detach();
    }

    /// The ones before it are done with.
    pub fn add_in_turn(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(one) = self.adding.under_way.iter_mut().find(|u| u.id == id && !u.in_turn) else { return };
        one.in_turn = true;
        if one.shown {
            self.redraw_soon(cx);
        }
    }

    /// The engine answered, with the hash of what it took. A row that is there waits for the engine's own to take its place.
    pub fn add_ends(&mut self, id: u64, taken: Option<&str>, cx: &mut Context<Self>) {
        let Some(i) = self.adding.under_way.iter().position(|u| u.id == id) else { return };
        let one = &mut self.adding.under_way[i];
        let taken = taken.is_some_and(|hash| one.row.info_hash.eq_ignore_ascii_case(hash));
        if taken && one.shown && !self.snap.iter().any(|s| s.torrents.iter().any(|t| one.is(t) && !t.is_coming())) {
            one.taken = Some(Instant::now());
            return;
        }
        if self.adding.under_way.remove(i).shown {
            self.redraw_soon(cx);
        }
    }

    /// The adds a quit would cut off: the engine does not have them in its list yet.
    pub fn adds_cut_off(&self) -> Vec<String> {
        let listed: HashSet<Cow<str>> =
            self.snap.iter().flat_map(|s| &s.torrents).filter(|t| !t.is_coming()).map(|t| key(&t.info_hash)).collect();
        let here = |u: &UnderWay| listed.contains(&*key(&u.row.info_hash));
        let open = self.adding.under_way.iter().filter(|u| u.taken.is_none() && !here(u));
        open.map(|u| u.row.name.clone()).collect()
    }

    /// The engine's snapshot with the rows of the adds under way.
    pub(super) fn with_under_way(&mut self, s: Arc<Snapshot>) -> Arc<Snapshot> {
        let ways = &mut self.adding.under_way;
        if ways.iter().any(|u| u.taken.is_some()) {
            let listed: HashSet<Cow<str>> = s.torrents.iter().map(|t| key(&t.info_hash)).collect();
            ways.retain(|u| {
                u.taken.is_none_or(|at| at.elapsed() < LONGEST_AFTER && !listed.contains(&*key(&u.row.info_hash)))
            });
        }
        if !ways.iter().any(|u| u.shown) {
            return s;
        }
        let mut s = Arc::unwrap_or_clone(s);
        put_shown(ways, &mut s);
        Arc::new(s)
    }

    /// `redraw_under_way`, put together with what comes within `DRAWN_EVERY` of the last one. The end of them all
    /// does not wait.
    fn redraw_soon(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let left = self.adding.ways_drawn.and_then(|at| DRAWN_EVERY.checked_sub(now.duration_since(at)));
        match left.filter(|left| !left.is_zero() && !self.adding.under_way.is_empty()) {
            None => self.redraw_under_way(cx),
            Some(_) if self.adding.ways_wait.is_some() => {}
            Some(left) => {
                self.adding.ways_wait = Some(cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    cx.background_executor().timer(left).await;
                    let _ = this.update(cx, |m, cx| m.redraw_under_way(cx));
                }));
            }
        }
    }

    /// The list on screen follows a change of these rows without waiting for the engine's next word.
    fn redraw_under_way(&mut self, cx: &mut Context<Self>) {
        self.adding.ways_drawn = Some(cx.background_executor().now());
        if let Some(waits) = self.adding.ways_wait.take() {
            // It may be this very one.
            waits.detach();
        }
        let Some(mut s) = self.snap.as_deref().cloned() else { return };
        s.torrents.retain(|t| !t.is_coming());
        put_shown(&self.adding.under_way, &mut s);
        self.drop_missing_targets(&s);
        let was = self.merged();
        self.snap = Some(Arc::new(s));
        self.relist(was);
        cx.notify();
    }

    /// `--open adding`, for pictures: two torrents the disk never answers about, the first one picked.
    pub(super) fn show_adding(&mut self, cx: &mut Context<Self>) {
        let file = |index: u32, name: &str, length: u64| crate::api::PreviewFile { index, path: vec![name.into()], length };
        for (i, name) in ["Fedora-Workstation-Live-43", "Nature documentary, season 2"].into_iter().enumerate() {
            let ending = [".iso", ".mkv"][i];
            let files = vec![file(0, &format!("{name}{ending}"), 2_600_000_000), file(1, "CHECKSUM", 1_100)];
            let p = Preview {
                info_hash: format!("{:040x}", 113 + i),
                name: name.into(),
                total_bytes: 2_600_001_100,
                private: false,
                tracker_hosts: Vec::new(),
                files,
                multi_file: true,
                already: None,
                air: None,
                select_only: None,
                info_hash_v2: None,
                direct: None,
            };
            let req = AddRequest {
                source: Source::File(format!("C:\\Users\\you\\Downloads\\{name}.torrent")),
                kind: Kind::Intake,
                folder: self.add_folder(false),
                only_files: None,
                start_paused: false,
                ratio_limit: Some(2.),
                opts: Default::default(),
            };
            self.add_begins(&req, &p, i == 0, cx);
        }
        self.set_selected(Some(format!("{:040x}", 113)));
    }

    /// Without those that are still being added: a command on them alone is answered with the reason.
    pub(super) fn without_coming(&mut self, hashes: Vec<String>, cx: &mut Context<Self>) -> Vec<String> {
        let (coming, here): (Vec<_>, Vec<_>) =
            hashes.into_iter().partition(|h| self.torrent(h).is_some_and(Torrent::is_coming));
        if here.is_empty()
            && let Some(name) = coming.first().and_then(|h| self.torrent(h)).map(|t| t.name.clone())
        {
            self.say_still_coming(&name, cx);
        }
        here
    }

    /// Why nothing can be done with it yet.
    pub fn say_still_coming(&mut self, name: &str, cx: &mut Context<Self>) {
        let text = Lf!(
            "“{name}” is still being added. You can do this once the disk has answered.",
            "«{name}» ещё добавляется. Это можно будет сделать, когда ответит диск.",
        );
        self.say(text, ToastTone::Info, cx);
    }
}

/// The row of a torrent the engine does not have yet, as near to the one it will get as is known.
fn row_of(req: &AddRequest, p: &Preview) -> Torrent {
    let taken = |i: u32| req.only_files.as_ref().is_none_or(|only| only.contains(&i));
    let files = || p.files.iter().filter(|f| taken(f.index));
    let (content, ending) = crate::api::live::main_file(files().map(|f| (f.path.as_slice(), f.length)));
    let intake = req.kind == Kind::Intake;
    let own = bolttorrent_core::adding::own_folder_name(req.opts.layout.unwrap_or_default(), p.multi_file, &p.name)
        .filter(|_| intake)
        .map(|own| req.opts.folder_name.clone().unwrap_or(own));
    let folder = match &own {
        Some(own) => std::path::Path::new(&req.folder).join(own).display().to_string(),
        None => req.folder.clone(),
    };
    let name = if p.name.is_empty() { p.info_hash.clone() } else { p.name.clone() };
    let engine = bolttorrent_core::TorrentRecord {
        info_hash: p.info_hash.clone(),
        name: name.clone(),
        original_name: name,
        category: req.opts.category.clone().filter(|c| !c.is_empty()),
        folder: PathBuf::from(&folder),
        root: own,
        info_hash_v2: p.info_hash_v2.clone(),
        no_files: req.only_files.as_ref().is_some_and(Vec::is_empty),
        ..Default::default()
    };
    Torrent {
        record: Arc::new(TorrentRecord { engine: Arc::new(engine), folder, final_folder: None, content, ending }),
        kind: req.kind,
        // As it will stand: among those that wait, or paused. Air's files are checked first.
        state: match req.kind {
            Kind::Air => StateName::Checking,
            Kind::Intake if req.start_paused => StateName::Paused,
            Kind::Intake => StateName::Queued,
        },
        check_fraction: None,
        total_bytes: p.total_bytes,
        selected_bytes: files().map(|f| f.length).sum(),
        progress_bytes: 0,
        uploaded_bytes: 0,
        downloaded_bytes: 0,
        up_bps: 0,
        down_bps: 0,
        eta_secs: None,
        seeders: None,
        leechers: None,
        peers_connected: 0,
        peers: Vec::new(),
        error: None,
        trackers: Vec::new(),
        added_unix: unix_now(),
        finished: false,
        finished_unix: None,
        queue_pos: None,
        ratio_limit: req.ratio_limit.filter(|_| intake),
        pause_reason: req.start_paused.then_some(crate::api::PauseReason::Manual),
        paused_with_all: false,
        first_copy_unix: None,
        up_limit_kib: None,
        down_limit_kib: None,
        peer_limit: None,
        seed_time_limit_mins: None,
        seeding_secs: 0,
        forced: false,
        super_seeding: false,
        web_seeds: 0,
        availability: None,
        sequential: false,
        first_last_pieces: false,
        note: None,
        share: Default::default(),
        inactive_limit_mins: None,
        idle_secs: 0,
        stalled_secs: 0,
        running_secs: 0,
        lone_pieces: None,
        share_action: crate::api::ShareAction::Stop,
        share_from: Default::default(),
        limits_hit: Default::default(),
        asked: None,
        auto_tmm: req.opts.auto_tmm.unwrap_or(false),
        folder_by_hand: false,
        private: p.private,
        check: None,
        rest: None,
        file_check: None,
        direct: None,
        ours_to_bin: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::demo::{DemoBackend, DemoOptions};

    /// The engine has it in its list before it has looked at the files, and out of its session till then: that is no
    /// want of a network. What the engine itself says of it holds.
    #[test]
    fn the_engine_at_its_files_is_no_missing_network() {
        let demo = DemoBackend::without_clock(DemoOptions::default());
        let mut s = futures::executor::block_on(demo.snapshot()).unwrap();
        let row = |s: &Snapshot| s.torrents.iter().find(|t| t.kind == Kind::Intake).unwrap().clone();
        let mut own = row(&s);
        own.state = StateName::Queued;
        let way = UnderWay { id: 1, row: own, to_top: false, shown: true, in_turn: true, taken: None };
        let (n, at) = (s.torrents.len(), s.torrents.iter().position(|t| way.is(t)).unwrap());
        for (up, state, asked, want) in [
            (true, StateName::WaitingNetwork, None, (Some(Asked::Look), StateName::Queued)),
            (false, StateName::WaitingNetwork, None, (None, StateName::WaitingNetwork)),
            (true, StateName::WaitingNetwork, Some(Asked::Pause), (Some(Asked::Pause), StateName::WaitingNetwork)),
            (true, StateName::Checking, None, (None, StateName::Checking)),
            (true, StateName::Error, None, (None, StateName::Error)),
        ] {
            s.intake_link = match up {
                true => crate::api::IntakeLink::Up { listen_port: None },
                false => crate::api::IntakeLink::Starting { reason: String::new() },
            };
            (s.torrents[at].state, s.torrents[at].asked) = (state, asked);
            put_shown(std::slice::from_ref(&way), &mut s);
            assert_eq!((s.torrents[at].asked, s.torrents[at].state), want, "{up} {state:?}");
        }
        assert_eq!(s.torrents.len(), n, "one row for one torrent");
    }
}
