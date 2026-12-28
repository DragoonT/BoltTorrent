//! `GET transfer/diskJobs` (issue #181): what is done with the disk now, and what waits for it. It only
//! reads; what can be done about a job are the calls there are already (`torrents/stop`, …).

use std::time::Instant;

use bolttorrent_core::{DiskJob, Engine, JobKind, JobState, JobUnit, WaitsFor, status::sanitize};
use serde_json::{Value, json};

pub fn all(engine: &Engine) -> Value {
    let now = Instant::now();
    let jobs = engine.disk_jobs();
    let n = bolttorrent_core::JobCounts::of(jobs.iter().map(|j| j.state));
    json!({
        "running": n.running,
        "queued": n.queued,
        "waiting": n.waiting,
        "needs_user": n.needs_user,
        "jobs": jobs.iter().map(|job| one(job, now)).collect::<Vec<_>>(),
    })
}

fn kind(kind: JobKind) -> &'static str {
    match kind {
        JobKind::Reserving => "reserving",
        JobKind::Moving => "moving",
        JobKind::MovingBack => "moving_back",
        JobKind::Deleting => "deleting",
        JobKind::DeletingFiles => "deleting_files",
        JobKind::DeletingOriginals => "deleting_originals",
        JobKind::Checking => "checking",
        JobKind::CheckingFiles => "checking_files",
        JobKind::CheckingFolder => "checking_folder",
        JobKind::Renaming => "renaming",
        JobKind::MovingParts => "moving_parts",
        JobKind::Creating => "creating",
    }
}

fn one(job: &DiskJob, now: Instant) -> Value {
    let ago = |at: Option<Instant>| at.map(|at| now.saturating_duration_since(at).as_secs());
    let (state, place, waits, next) = match job.state {
        JobState::Running => ("running", None, None, None),
        JobState::Queued { place } => ("queued", Some(place), None, None),
        JobState::Waiting(what) => {
            let (word, next) = match what {
                WaitsFor::Drive => ("drive", None),
                WaitsFor::User => ("user", None),
                WaitsFor::OtherJob => ("other_job", None),
                WaitsFor::ListOpening => ("list_opening", None),
                WaitsFor::NextTry(at) => ("next_try", at),
            };
            ("waiting", None, Some(word), next)
        }
    };
    // The API tells of nothing that is not in the list but that it was removed: which files a removed
    // torrent had, and its name, are nobody's business any more.
    let known = job.listed || job.info_hash.is_none();
    let path = |p: &Option<std::path::PathBuf>| p.as_ref().filter(|_| known).map(|p| p.display().to_string());
    json!({
        "id": job.id,
        "kind": kind(job.kind),
        "state": state,
        "place": place,
        "waits_for": waits,
        "next_try": next.map(|at| at.saturating_duration_since(now).as_secs()),
        "hash": job.info_hash,
        "name": job.name.as_ref().filter(|_| known),
        "listed": job.listed,
        "folder": path(&job.folder),
        "to": path(&job.to),
        "file": path(&job.file),
        "files": job.files,
        "unit": match job.unit {
            JobUnit::Bytes => "bytes",
            JobUnit::Files => "files",
        },
        "done": job.done,
        "total": job.total,
        "since": ago(job.since),
        "last_progress": ago(job.moved),
        "at_once": job.at_once,
        "note": job.note.as_ref().filter(|_| known).map(|n| sanitize(n)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removed_torrent_is_told_without_its_name() {
        let now = Instant::now();
        let mut job = DiskJob {
            id: "delete-aa".into(),
            kind: JobKind::Deleting,
            state: JobState::Queued { place: 2 },
            info_hash: Some("aa".into()),
            name: Some("Holiday".into()),
            listed: false,
            folder: Some("D:/Holiday".into()),
            to: None,
            file: Some("beach.mkv".into()),
            files: None,
            unit: JobUnit::Files,
            done: 1,
            total: 3,
            since: Some(now),
            moved: None,
            at_once: true,
            note: Some("Holiday stays".into()),
        };
        let v = one(&job, now);
        assert!(!v.to_string().contains("Holiday") && !v.to_string().contains("beach"), "{v}");
        assert_eq!((&v["hash"], &v["place"], &v["done"]), (&json!("aa"), &json!(2), &json!(1)));
        assert_eq!((&v["since"], &v["last_progress"]), (&json!(0), &Value::Null));
        (job.listed, job.state) = (true, JobState::Waiting(WaitsFor::NextTry(None)));
        let v = one(&job, now);
        assert_eq!((&v["name"], &v["file"]), (&json!("Holiday"), &json!("beach.mkv")));
        assert_eq!((&v["state"], &v["waits_for"], &v["next_try"]), (&json!("waiting"), &json!("next_try"), &Value::Null));
    }
}
