//! The jobs as the window has them. The engine is asked how many there are with the status bar's beat, and for
//! the whole list only while there is something in it; nothing is asked while nobody can see the answer.

use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::{AppContext as _, AsyncApp, Bounds, Context, Entity, Pixels, Point, Task, WeakEntity};

use crate::{
    api::{DiskJob, JobCounts, JobKind, JobState, JobUnit, WaitsFor},
    model::AppModel,
    present::Place,
    views::fixes::disk_of,
};

/// A job younger than this is not told of: the line would flash at each small deletion.
const QUIET: Duration = Duration::from_secs(2);
/// So long without a byte, and it stands.
const STANDS: Duration = Duration::from_secs(60);
/// Between two looks: at a disk that rests or only works, and while somebody follows it (the list is open, a
/// row says its place).
const SLOW: Duration = Duration::from_secs(2);
const FAST: Duration = Duration::from_secs(1);
/// The speed is that of the last seconds, and none is told of fewer than these.
const SPAN: Duration = Duration::from_secs(12);
const STEADY: Duration = Duration::from_secs(5);

/// A job as it is shown: without the moments of the engine's, so two looks at one that did nothing are equal.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub id: String,
    pub kind: JobKind,
    pub state: State,
    pub hash: Option<String>,
    pub name: Option<String>,
    pub listed: bool,
    pub folder: Option<PathBuf>,
    pub to: Option<PathBuf>,
    pub file: Option<PathBuf>,
    pub files: Option<u32>,
    pub unit: JobUnit,
    pub done: u64,
    pub total: u64,
    pub note: Option<String>,
    /// It stands for so many seconds, in whole minutes.
    pub stands: Option<u64>,
    /// Bytes a second, once there is something steady to say.
    pub speed: Option<u64>,
    pub left: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Running,
    /// Its place in its line, from 1.
    Queued(u32),
    /// A drive that is not connected.
    Drive,
    /// What the user decides about an interrupted move.
    User,
    /// It is tried again by itself.
    Again,
    /// Its turn comes after something else: the opening of the list, another job with the torrent.
    Later,
}

impl Job {
    /// It goes on only when the user does something, or it stands.
    pub fn hurts(&self) -> bool {
        matches!(self.state, State::Drive | State::User) || self.stands.is_some()
    }

    pub fn waits_in_line(&self) -> bool {
        matches!(self.state, State::Queued(_) | State::Later)
    }
}

/// What is remembered of a job from one look to the next, for as long as it is there.
struct Track {
    first: Instant,
    looks: VecDeque<(Instant, u64)>,
    total: u64,
}

/// What the disk does now. A thing of its own: a percent that moves redraws the line and the list, never the
/// views of the torrents.
#[derive(Default)]
pub struct DiskNow {
    pub jobs: Rc<Vec<Job>>,
    tracks: HashMap<String, Track>,
    /// One of them is too young to be shown: the next look comes soon.
    young: bool,
}

impl DiskNow {
    /// Takes a look of `at`; whether something shown has changed.
    pub fn take(&mut self, jobs: Vec<DiskJob>, at: Instant) -> bool {
        let mut before = std::mem::take(&mut self.tracks);
        self.young = false;
        let mut shown = Vec::with_capacity(jobs.len());
        for job in jobs {
            let track = before.remove(&job.id).unwrap_or_else(|| Track {
                first: job.since.map_or(at, |since| since.min(at)),
                looks: VecDeque::new(),
                total: job.total,
            });
            let (id, job, track) = seen(job, track, at);
            if at.duration_since(track.first) >= QUIET {
                shown.push(job);
            } else {
                self.young = true;
            }
            self.tracks.insert(id, track);
        }
        let changed = *self.jobs != shown;
        if changed {
            self.jobs = Rc::new(shown);
        }
        changed
    }

    /// Who waits for the disk in the list of torrents, and where.
    fn places(&self) -> HashMap<String, Place> {
        let mut out = HashMap::new();
        for job in self.jobs.iter().filter(|j| j.listed) {
            let (State::Queued(n), Some(hash)) = (job.state, &job.hash) else { continue };
            let place = match job.kind {
                JobKind::Checking => Place { n, check: true, to: String::new() },
                JobKind::Moving | JobKind::MovingBack => Place { n, check: false, to: away(job.folder.as_ref(), job.to.as_ref()) },
                _ => continue,
            };
            out.entry(hash.clone()).or_insert(place);
        }
        out
    }
}

/// The drive of a path by its short name; empty where a drive has none.
pub(super) fn drive(path: Option<&PathBuf>) -> String {
    let Some(path) = path else { return String::new() };
    let path = path.to_string_lossy();
    let disk = disk_of(&path);
    // Where there is no drive and no share `disk_of` gives the whole path back, and "/" tells nobody anything.
    if disk == "/" || *disk == *path && !disk.starts_with("\\\\") { String::new() } else { disk }
}

/// The drive files go to; empty where they stay on theirs.
pub(super) fn away(from: Option<&PathBuf>, to: Option<&PathBuf>) -> String {
    let to = drive(to);
    if to == drive(from) { String::new() } else { to }
}

fn seen(job: DiskJob, mut track: Track, at: Instant) -> (String, Job, Track) {
    let state = match job.state {
        JobState::Running => State::Running,
        JobState::Queued { place } => State::Queued(place),
        JobState::Waiting(WaitsFor::Drive) => State::Drive,
        JobState::Waiting(WaitsFor::User) => State::User,
        JobState::Waiting(WaitsFor::NextTry(_)) => State::Again,
        JobState::Waiting(WaitsFor::OtherJob | WaitsFor::ListOpening) => State::Later,
    };
    let runs = state == State::Running;
    let stands = (runs && !job.at_once)
        .then(|| at.saturating_duration_since(job.moved.or(job.since).unwrap_or(track.first)))
        .filter(|quiet| *quiet >= STANDS)
        .map(|quiet| quiet.as_secs() / 60 * 60);
    let looks = &mut track.looks;
    if !runs || track.total != job.total || looks.back().is_some_and(|(_, done)| job.done < *done) {
        looks.clear();
        track.total = job.total;
    }
    let mut speed = None;
    if runs && job.unit == JobUnit::Bytes {
        looks.push_back((at, job.done));
        while looks.len() > 2 && at.saturating_duration_since(looks[1].0) >= SPAN {
            looks.pop_front();
        }
        let (from, done) = looks[0];
        let span = at.saturating_duration_since(from);
        if span >= STEADY && stands.is_none() {
            speed = Some(((job.done - done) as f64 / span.as_secs_f64()) as u64).filter(|v| *v > 0);
        }
    }
    let left = speed.filter(|_| job.total > job.done).map(|v| (job.total - job.done).div_ceil(v));
    let shown = Job {
        id: job.id.clone(),
        kind: job.kind,
        state,
        hash: job.info_hash,
        name: job.name,
        listed: job.listed,
        folder: job.folder,
        to: job.to,
        file: job.file,
        files: job.files,
        unit: job.unit,
        done: job.done,
        total: job.total,
        note: job.note,
        stands,
        speed,
        left,
    };
    (job.id, shown, track)
}

/// What the window's model has of it.
pub struct DiskWatch {
    pub now: Entity<DiskNow>,
    /// Each torrent of the list that waits for the disk in a line.
    pub places: Rc<HashMap<String, Place>>,
    /// The list is open.
    pub open: bool,
    /// Where the line was drawn last: the list stands over it.
    pub at: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    /// The press beside the list that closed it: the same press on the line must not open it again.
    pub shut_at: Option<Point<Pixels>>,
    poll: Option<Task<()>>,
}

impl DiskWatch {
    pub fn new(cx: &mut Context<AppModel>) -> Self {
        Self {
            now: cx.new(|_| DiskNow::default()),
            places: Rc::default(),
            open: false,
            at: Rc::default(),
            shut_at: None,
            poll: None,
        }
    }
}

/// Whether the whole list has to be asked for, or only how many jobs there are.
enum Ask {
    /// Nobody can see it.
    Nothing,
    Counts,
    Jobs,
}

impl AppModel {
    /// Looks at the disk now, and again and again.
    pub fn watch_disk(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend();
        self.disk.poll = Some(cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                let Ok(ask) = this.read_with(cx, |m, cx| match (m.shown, m.disk.open || m.disk.now.read(cx).any()) {
                    (false, _) => Ask::Nothing,
                    (true, false) => Ask::Counts,
                    (true, true) => Ask::Jobs,
                }) else {
                    return;
                };
                let whole = match ask {
                    Ask::Nothing => false,
                    Ask::Jobs => true,
                    Ask::Counts => backend.disks().disk_job_counts().await.is_ok_and(|n| n != JobCounts::default()),
                };
                if whole
                    // An engine that does not answer leaves what was.
                    && let Ok(jobs) = backend.disks().disk_jobs().await
                    && this.update(cx, |m, cx| m.take_disk_jobs(jobs, Instant::now(), cx)).is_err()
                {
                    return;
                }
                let followed = |m: &AppModel, cx: &gpui_kit::App| {
                    m.shown && (m.disk.open || !m.disk.places.is_empty() || m.disk.now.read(cx).young)
                };
                let Ok(soon) = this.read_with(cx, followed) else { return };
                cx.background_executor().timer(if soon { FAST } else { SLOW }).await;
            }
        }));
    }

    pub fn take_disk_jobs(&mut self, jobs: Vec<DiskJob>, at: Instant, cx: &mut Context<Self>) {
        let news = self.disk.now.update(cx, |now, cx| {
            let news = now.take(jobs, at);
            if news {
                cx.notify();
            }
            news
        });
        // None: they may have been let go of while the window was hidden (`set_shown`).
        if news || self.disk.places.is_empty() {
            let places = self.disk.now.read(cx).places();
            if *self.disk.places != places {
                self.disk.places = Rc::new(places);
                cx.notify();
            }
        }
        // The line the list stands on is gone, and with it the list.
        if self.disk.open && super::line(&self.disk.now.read(cx).jobs).is_none() {
            self.open_disk(false, cx);
        }
    }

    /// Opens or closes the list of what the disk is doing.
    pub fn open_disk(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.disk.open != open {
            self.disk.open = open;
            if open {
                self.watch_disk(cx);
            }
            cx.notify();
        }
    }
}

impl DiskNow {
    fn any(&self) -> bool {
        !self.tracks.is_empty()
    }
}
