//! What the demo does with its disk (issue #181). In every scenario the torrents that are checked, moved
//! or get their room are jobs; `--scenario jobs` has one of each kind the engine knows, and one for each
//! thing a job can wait for.

use std::{
    path::Path,
    sync::LazyLock,
    time::{Duration, Instant},
};

use super::{ContentHint, GB, Kind, MB, PauseReason, Scenario, Seed, State, StateName};
use crate::{
    api::types::{DiskJob, JobKind, JobState, JobUnit, Torrent, WaitsFor},
    i18n::L,
};

/// What `ago` counts from: a job began at one moment, however often it is asked for.
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

fn ago(secs: u64) -> Option<Instant> {
    START.checked_sub(Duration::from_secs(secs))
}

pub(super) fn seeds() -> Vec<Seed> {
    use ContentHint::*;
    let of = |name, size: f64, content, amount, queue, state| Seed {
        ratio: Some(2.0),
        queue: Some(queue),
        state: Some(state),
        ..Seed::new(name, Kind::Intake, size * GB, content, amount)
    };
    use StateName as S;
    vec![
        of("Blender Open Movies 4K", 64.0, Video, 0.0, 0, S::Reserving),
        of("Sintel 4K", 4.4, Video, 1.0, 1, S::Moving),
        of("OpenStreetMap — Europe extract", 28.9, Archive, 0.6, 2, S::Checking),
        of("Kdenlive — editing lessons", 6.2, Video, 0.4, 3, S::Checking),
        of("Project Gutenberg, July 2026", 11.0, Book, 0.9, 4, S::Checking),
        Seed {
            pause: Some(PauseReason::Manual),
            ..of("Photo archive 2019–2023 (RAW)", 182.0, Image, 1.0, 5, S::Paused)
        },
        Seed { down: Some(4.8 * MB), peers: Some(22), ..of("Arch Linux 2026.12.01", 1.3, Disk, 0.64, 6, S::Downloading) },
        of("Freesound — nature sounds", 0.9, Audio, 1.0, 7, S::Seeding),
        of("Elephants Dream 4K", 2.3, Video, 1.0, 8, S::Seeding),
        of("Tears of Steel 4K", 6.6, Video, 1.0, 9, S::Seeding),
        of("Open course 18.06: linear algebra", 6.2, Book, 1.0, 10, S::Seeding),
    ]
}

/// `--scenario moves` and `movestands`: one goes to another drive, three finished ones go there after it.
pub(super) fn moves() -> Vec<Seed> {
    use ContentHint::*;
    use StateName as S;
    let of = |name, size: f64, content, queue, state| Seed {
        ratio: Some(2.0),
        queue: Some(queue),
        state: Some(state),
        ..Seed::new(name, Kind::Intake, size * GB, content, 1.0)
    };
    vec![
        of("Blender Open Movies 4K", 60.0, Video, 0, S::Moving),
        Seed { down: Some(4.4 * MB), peers: Some(22), amount: 0.64, ..of("Arch Linux 2026.12.01", 1.3, Disk, 1, S::Downloading) },
        of("Sintel 4K", 4.4, Video, 2, S::Seeding),
        of("Godot 4.5 — demo projects", 1.7, Archive, 3, S::Seeding),
        of("Big Buck Bunny 60fps", 0.9, Video, 4, S::Seeding),
        Seed { pause: Some(PauseReason::Manual), ..of("Freesound — nature sounds", 0.9, Audio, 5, S::Paused) },
    ]
}

/// The first of the checks reads, the others wait for it.
pub(super) fn set(st: &mut State) {
    let mut checks = 0;
    for t in &mut st.torrents {
        t.t.check_fraction = match t.t.state {
            StateName::Reserving => Some(0.34),
            StateName::Moving => Some(if st.opts.scenario == Scenario::Jobs { 0.58 } else { 0.39 }),
            StateName::Checking => {
                checks += 1;
                (checks == 1).then_some(0.21)
            }
            _ => t.t.check_fraction,
        };
    }
}

/// A test's own jobs in place of the demo's, and how often the window asked.
#[cfg(test)]
#[derive(Default)]
pub struct TestJobs {
    pub list: Option<Vec<DiskJob>>,
    pub asked: usize,
    pub counted: usize,
}

#[cfg(test)]
impl super::DemoBackend {
    pub fn test_jobs<R>(&self, f: impl FnOnce(&mut TestJobs) -> R) -> R {
        f(&mut self.state.lock().test_jobs)
    }
}

fn job(kind: JobKind, state: JobState, t: &Torrent) -> DiskJob {
    DiskJob {
        id: format!("{kind:?}-{}", t.info_hash),
        kind,
        state,
        info_hash: Some(t.info_hash.clone()),
        name: Some(t.name.clone()),
        listed: true,
        folder: Some(t.folder.clone().into()),
        to: None,
        file: None,
        files: None,
        unit: JobUnit::Bytes,
        done: 0,
        total: 0,
        since: None,
        moved: None,
        at_once: false,
        note: None,
    }
}

impl State {
    pub(super) fn disk_jobs(&self) -> Vec<DiskJob> {
        #[cfg(test)]
        if let Some(list) = &self.test_jobs.list {
            return list.clone();
        }
        let (mut running, mut queued) = (Vec::new(), Vec::new());
        for t in self.torrents.iter().map(|t| &t.t) {
            let kind = match t.state {
                StateName::Reserving => JobKind::Reserving,
                StateName::Moving => JobKind::Moving,
                StateName::Checking => JobKind::Checking,
                _ => continue,
            };
            let Some(share) = t.check_fraction else {
                let place = queued.len() as u32 + 1;
                queued.push(job(kind, JobState::Queued { place }, t));
                continue;
            };
            let began = 40 + 70 * running.len() as u64;
            running.push(DiskJob {
                to: (kind == JobKind::Moving).then(|| Path::new(&t.folder).with_file_name("Films")),
                file: t.check.as_ref().and_then(|c| Some(c.file.as_ref()?.path.iter().collect())),
                done: (t.total_bytes as f64 * f64::from(share)) as u64,
                total: t.total_bytes,
                since: ago(began),
                moved: Some(Instant::now()),
                ..job(kind, JobState::Running, t)
            });
        }
        if matches!(self.opts.scenario, Scenario::Moves | Scenario::MoveStands) {
            self.one_after_another(&mut running, &mut queued);
        }
        if let Some((done, total)) = self.creating {
            running.push(creating(done, total));
        }
        if self.opts.scenario == Scenario::Jobs {
            self.the_rest(&mut running, &mut queued);
        }
        running.sort_by_key(|j| (j.since.is_none(), j.since));
        running.append(&mut queued);
        running
    }

    /// The move goes at 140 MB/s, or has stood for four minutes, and those seeds wait for it.
    fn one_after_another(&self, running: &mut [DiskJob], queued: &mut Vec<DiskJob>) {
        let away = |name: &str| Some(Path::new("E:\\Films").join(name));
        for j in running.iter_mut().filter(|j| j.kind == JobKind::Moving) {
            j.to = away("Blender Open Movies 4K");
            j.file = Some("Tears of Steel 2160p.mkv".into());
            if self.opts.scenario == Scenario::MoveStands {
                (j.since, j.moved) = (ago(900), ago(250));
            } else {
                j.since = ago(170);
                j.done = (j.done + (START.elapsed().as_secs_f64() * 140.0 * MB) as u64).min(j.total);
            }
        }
        for t in self.torrents.iter().map(|t| &t.t).filter(|t| t.state == StateName::Seeding) {
            let place = queued.len() as u32 + 1;
            queued.push(DiskJob { to: away(&t.name), since: ago(150), ..job(JobKind::Moving, JobState::Queued { place }, t) });
        }
    }

    /// What no torrent's state tells of. A torrent somebody took off the list has no job here any more.
    fn the_rest(&self, running: &mut Vec<DiskJob>, queued: &mut Vec<DiskJob>) {
        let named = |start: &str| self.torrents.iter().map(|t| &t.t).find(|t| t.name.starts_with(start));
        if self.creating.is_none() {
            running.push(creating((3.1 * GB) as u64, (7.8 * GB) as u64));
        }
        // Two that were removed: the files of one go, and the drive has been silent for two minutes.
        if let Some(like) = named("Arch") {
            let removed = |id: &str, name: &str, state| DiskJob {
                id: format!("delete-{id}"),
                info_hash: Some(id.repeat(40)),
                name: Some(name.to_owned()),
                listed: false,
                folder: Some(Path::new(&like.folder).with_file_name(name)),
                unit: JobUnit::Files,
                ..job(JobKind::Deleting, state, like)
            };
            running.push(DiskJob {
                file: Some("LibriVox 0412.flac".into()),
                done: 411,
                total: 960,
                since: ago(600),
                moved: ago(120),
                at_once: true,
                ..removed("a", "LibriVox — 2025 collection", JobState::Running)
            });
            queued.push(removed("b", "Wikipedia dump, November 2026", JobState::Queued { place: 1 }));
        }
        let mut waits = |start: &str, kind, state, edit: &dyn Fn(&mut DiskJob)| {
            if let Some(t) = named(start) {
                let mut job = job(kind, state, t);
                edit(&mut job);
                if state == JobState::Running { running.push(job) } else { queued.push(job) }
            }
        };
        waits("Freesound", JobKind::CheckingFiles, JobState::Running, &|j| {
            (j.files, j.done, j.total) = (Some(3), (0.1 * GB) as u64, (0.3 * GB) as u64);
            (j.since, j.moved) = (ago(5), Some(Instant::now()));
        });
        waits("Elephants", JobKind::Moving, JobState::Queued { place: 1 }, &|j| {
            j.to = j.folder.as_ref().map(|f| f.with_file_name("Films"));
            j.since = ago(150);
        });
        waits("Photo", JobKind::Moving, JobState::Waiting(WaitsFor::Drive), &|j| {
            j.to = Some("E:\\Photos".into());
            j.since = ago(3 * 3600);
            j.note = Some(L(
                "The move was interrupted. E:\\ is not connected. Connect the drive and check again",
                "Перенос прерван. Диск E:\\ не подключён. Подключите его и проверьте файлы ещё раз",
            ).into());
        });
        waits("Tears", JobKind::DeletingOriginals, JobState::Waiting(WaitsFor::NextTry(in_time(240))), &|j| {
            j.unit = JobUnit::Files;
        });
        waits("Open course", JobKind::Moving, JobState::Waiting(WaitsFor::User), &|j| {
            j.id = format!("held-{}", j.id);
            j.to = Some("D:\\Books".into());
            j.since = ago(900);
        });
    }
}

fn in_time(secs: u64) -> Option<Instant> {
    Instant::now().checked_add(Duration::from_secs(secs))
}

fn creating(done: u64, total: u64) -> DiskJob {
    DiskJob {
        id: "create".into(),
        kind: JobKind::Creating,
        state: JobState::Running,
        info_hash: None,
        name: Some("Family films".into()),
        listed: false,
        folder: Some("D:\\Family films".into()),
        to: Some("D:\\Family films.torrent".into()),
        file: None,
        files: None,
        unit: JobUnit::Bytes,
        done,
        total,
        since: ago(20),
        moved: Some(Instant::now()),
        at_once: false,
        note: None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::api::{Backend as _, demo::{DemoBackend, DemoOptions}, types::*};
    use futures::FutureExt as _;

    /// What the window is drawn with has every state, each job once, and what runs first.
    #[test]
    fn the_scenario_has_something_of_everything() {
        let opts = DemoOptions { scenario: super::Scenario::Jobs, ..Default::default() };
        let demo = DemoBackend::without_clock(opts);
        let jobs = demo.disks().disk_jobs().now_or_never().unwrap().unwrap();
        let ids: HashSet<&str> = jobs.iter().map(|j| &*j.id).collect();
        assert_eq!(ids.len(), jobs.len());
        let first_waits = jobs.iter().position(|j| j.state != JobState::Running).unwrap();
        assert!(first_waits > 4 && jobs[first_waits..].iter().all(|j| j.state != JobState::Running));
        for what in [WaitsFor::Drive, WaitsFor::User] {
            assert!(jobs.iter().any(|j| j.state == JobState::Waiting(what)));
        }
        assert!(jobs.iter().any(|j| !j.listed && j.kind == JobKind::Deleting && j.at_once));
        let n = demo.disks().disk_job_counts().now_or_never().unwrap().unwrap();
        assert_eq!((n.running as usize, n.needs_user), (first_waits, 2));
    }
}
