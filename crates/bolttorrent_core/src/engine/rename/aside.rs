//! What a rename that was cut off left in a folder the download is not in any more: it was taken off the
//! list, or added again to another folder. Its record is set aside then (`renames/<hash>.<n>.left`): it
//! keeps no download from starting, and waits for as long as the drive is away.
//!
//! Only a name in between is ours there; whatever has any other name is the user's. Such a file gets the name
//! it had before, or goes where the others went when the download was removed with its files. In the list
//! again and in the same folder, it gets the name the list has for it, before a session looks for it.

use super::*;
use crate::adding::{self, RemoveMode};

const ASIDE: &str = "left";

/// The download was removed with its files: what "remove with files" did with them, and to whom they belonged.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Removed {
    name: String,
    mode: RemoveMode,
    /// The folder was the download's own.
    own_folder: bool,
}

/// The records set aside, with the download of each.
fn set_aside(data: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for path in std::fs::read_dir(data.join("renames")).into_iter().flatten().flatten().map(|e| e.path()) {
        if path.extension().is_some_and(|e| e == ASIDE)
            && let Some((hash, _)) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.split_once('.'))
        {
            found.push((hash.to_owned(), path.clone()));
        }
    }
    found.sort();
    found
}

/// Whether two paths are written alike. The disk is not asked: a drive may be away.
pub(super) fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(target_os = "linux") { a == b } else { as_one(a) == as_one(b) }
}

/// Deletes these files the way the user chose for the download, with nobody there to answer a question.
fn delete(paths: &[PathBuf], mode: RemoveMode) -> Vec<adding::Kept> {
    if mode == RemoveMode::Delete {
        return adding::delete(paths);
    }
    let unfit = paths.iter().find_map(|p| adding::ensure_recycle_bin(p.parent().unwrap_or(p)).err());
    match unfit {
        Some(e) => {
            let why = format!("{e:#}");
            paths.iter().map(|p| adding::Kept { path: p.clone(), why: why.clone() }).collect()
        }
        None => adding::recycle(paths, false),
    }
}

impl Record {
    /// Nothing of it is under a name in between, on a drive that is there.
    fn is_over(&self) -> bool {
        let mut vias = self.files.iter().filter_map(|s| Some((s, s.via.as_deref()?)));
        vias.all(|(step, via)| !is_there(via) && volume(&step.folder).ok() == Some(step.volume))
    }
}

impl Shared {
    /// Out of the way of the download, if it has one by now. Its own record is to go after that.
    pub(super) fn set_names_aside(&self, record: &Record) -> anyhow::Result<()> {
        let folder = self.data_dir.join("renames");
        let path = (1..)
            .map(|n| folder.join(format!("{}.{n}.{ASIDE}", record.hash)))
            .find(|p| !is_there(p))
            .context("bug: no number is left")?;
        crate::store::save_json(&path, record).context("Could not write the record of a rename")?;
        self.names_aside.lock().insert(record.hash.clone());
        Ok(())
    }

    /// The download is off the list, which is saved, and a file of it still has a wrong name. Call with
    /// `op_lock` held.
    pub(in crate::engine) fn hand_over_names(&self, seed: &Seed, deletion: Option<&placing::Deletion>) {
        let hash = seed.info_hash.as_str();
        let removed = deletion.map(|d| Removed {
            name: seed.shown_name().to_owned(),
            mode: d.mode,
            own_folder: seed.owns_folder(d.meta.multi_file),
        });
        if removed.is_some() {
            // Removed before without its files, brought back, and removed with them now.
            off_workers(|| {
                for path in self.names_set_aside(hash) {
                    let Ok(Some(record)) = read_record(&path) else { continue };
                    let is_here = |s: &Step| same_path(seed.file_folder(s.index), &s.folder);
                    if record.removed.is_none()
                        && record.files.iter().all(is_here)
                        && let Err(e) =
                            crate::store::save_json(&path, &Record { removed: removed.clone(), ..record })
                    {
                        tracing::warn!("\"{}\": {e:#}", seed.shown_name());
                    }
                }
            });
        }
        if !self.names_left(hash) {
            return;
        }
        off_workers(|| {
            let done = read_record(&record_path(&self.data_dir, hash)).and_then(|record| {
                let Some(record) = record else { return Ok(()) };
                self.set_names_aside(&Record { removed: removed.clone(), ..record })
            });
            match done {
                Ok(()) => self.forget_names(hash),
                // The next start sets it aside, and gives the files their names again.
                Err(e) => tracing::warn!("\"{}\": {e:#}", seed.shown_name()),
            }
        });
    }

    /// The records set aside of a download.
    pub(super) fn names_set_aside(&self, hash: &str) -> Vec<PathBuf> {
        if !self.names_aside.lock().contains(hash) {
            return Vec::new();
        }
        set_aside(&self.data_dir).into_iter().filter(|(of, _)| of == hash).map(|(_, path)| path).collect()
    }

    /// The files of a removed download are deleted: a record of them that was set aside goes, unless one is
    /// still there.
    pub(in crate::engine) fn forget_deleted_names(&self, hash: &str) {
        if !self.names_aside.lock().contains(hash) {
            return;
        }
        off_workers(|| {
            for path in self.names_set_aside(hash) {
                if matches!(read_record(&path), Ok(Some(record)) if record.is_over()) {
                    let _ = std::fs::remove_file(&path);
                }
            }
            if self.names_set_aside(hash).is_empty() {
                self.names_aside.lock().remove(hash);
            }
        });
    }

    /// Every record set aside, at the start.
    pub(super) fn recover_names_aside(&self) {
        let hashes: BTreeSet<String> = set_aside(&self.data_dir).into_iter().map(|(hash, _)| hash).collect();
        for hash in hashes {
            self.names_aside.lock().insert(hash.clone());
            if let Err(e) = self.settle_names_aside(&hash) {
                tracing::warn!("\"{hash}\": {e:#}");
            }
        }
    }

    /// Settles what was set aside of a download, as far as its drive is there. False: there was nothing. An
    /// error only when a file the download has in the list is there and cannot have its name now: it would be
    /// a missing one. Never while the download is in its session. Call with `op_lock` held.
    pub(in crate::engine) fn settle_names_aside(&self, hash: &str) -> anyhow::Result<bool> {
        if !self.names_aside.lock().contains(hash) {
            return Ok(false);
        }
        off_workers(|| {
            let mut held = None;
            let mut is_over = true;
            for path in self.names_set_aside(hash) {
                let done = read_record(&path).and_then(|record| match record {
                    Some(record) => self.settle_one_aside(record, &path),
                    None => Ok(true),
                });
                is_over &= matches!(done, Ok(true));
                held = held.or(done.err());
            }
            if is_over {
                self.names_aside.lock().remove(hash);
            }
            held.map_or(Ok(true), |e| Err(e.context(LEFT)))
        })
    }

    /// False: something of it has to wait.
    fn settle_one_aside(&self, record: Record, path: &Path) -> anyhow::Result<bool> {
        let seed = self.seed(&record.hash).ok();
        let names = seed.as_ref().map(names_in_list).transpose()?.unwrap_or_default();
        // The name the list has for a file of it, in the very folder.
        let listed = |step: &Step| -> Option<PathBuf> {
            let folder = seed.as_ref()?.file_folder(step.index);
            let rel = names.get(&step.index).filter(|_| same_path(folder, &step.folder))?;
            Some(disk::with_incomplete_ext(&step.folder.join(rel), &step.ending))
        };
        let mut groups: BTreeMap<(&Path, bool), Vec<&Step>> = BTreeMap::new();
        for step in &record.files {
            groups.entry((&step.folder, listed(step).is_some())).or_default().push(step);
        }
        let (mut rest, mut held): (Vec<Step>, Option<anyhow::Error>) = (Vec::new(), None);
        for ((folder, is_listed), group) in groups {
            let mut steps: Vec<Step> = group.iter().map(|s| (*s).clone()).collect();
            let goals: Vec<PathBuf> =
                steps.iter().map(|s| listed(s).unwrap_or_else(|| s.from.clone())).collect();
            let Located { mut at, mut doubt } = match locate(&steps, &goals) {
                Ok(located) => located,
                Err(e) => {
                    tracing::debug!("{e:#}");
                    rest.append(&mut steps);
                    continue;
                }
            };
            doubt |= !self.leave_to_others(&record.hash, &goals, &mut at).is_empty();
            // `from` is where each is to go from here on.
            for (step, goal) in steps.iter_mut().zip(goals) {
                step.from = goal;
            }
            // Those with a name in between that nobody waits for: not in the list, or it has another file there.
            let known: Vec<PathBuf> = at.iter().flatten().cloned().collect();
            let mut nobodys = vec![false; steps.len()];
            for (i, step) in steps.iter().enumerate() {
                let is_between = at[i].is_some() && at[i] == step.via;
                nobodys[i] = is_between
                    && (!is_listed || is_there(&step.from) && !known.iter().any(|p| same_path(p, &step.from)));
                if !is_listed && !is_between {
                    at[i] = None;
                }
            }
            let mut told = Vec::new();
            if let Some(removed) = &record.removed {
                let files: Vec<PathBuf> =
                    at.iter().zip(&nobodys).filter(|(_, n)| **n).filter_map(|(at, _)| at.clone()).collect();
                told = delete(&files, removed.mode);
                for at in &mut at {
                    *at = at.take().filter(|at| is_there(at));
                }
            }
            let there = steps.iter().zip(&at).filter(|(_, at)| at.is_some()).map(|(s, _)| &s.from);
            let done = make_folders(there).and_then(|()| carry_back(&steps, &mut at));
            flush_folders(&steps);
            let mut is_missing = false;
            for (i, step) in steps.iter().enumerate() {
                let Some(at) = &at[i] else { continue };
                if *at != step.from {
                    is_missing |= is_listed && !nobodys[i];
                    rest.push(group[i].clone());
                } else if let Some(kept) = told.iter().find(|k| step.via.as_ref() == Some(&k.path)) {
                    self.tell_name_kept(&record, at, &kept.why);
                }
            }
            match done {
                Err(e) if is_missing => held = held.or(Some(e)),
                Err(e) => tracing::warn!("{LEFT}: {e:#}. It is tried again at the next start"),
                Ok(()) => {}
            }
            if doubt && is_listed {
                self.read_again(&record.hash)?;
            }
            clean(&steps, |s| &s.to);
            clean(&steps, |s| &s.from);
            if !is_listed && record.removed.as_ref().is_some_and(|r| r.own_folder) {
                // Fails on a folder that still holds something: it stays.
                let _ = std::fs::remove_dir(folder);
            }
        }
        let is_over = rest.is_empty();
        if is_over {
            std::fs::remove_file(path).with_context(|| format!("Could not remove {}", path.display()))?;
        } else {
            crate::store::save_json(path, &Record { files: rest, ..record })?;
        }
        held.map_or(Ok(is_over), Err)
    }

    /// A file that was to go with its download stays, under its own name: the events say so.
    fn tell_name_kept(&self, record: &Record, path: &Path, why: &str) {
        let Some(removed) = &record.removed else { return };
        let seed = Seed {
            info_hash: record.hash.clone(),
            name: removed.name.clone(),
            kind: Kind::Intake,
            ..Seed::default()
        };
        let text = format!("Removed from the list, but {} stays: {why}", path.display());
        tracing::warn!("\"{}\": {text}", removed.name);
        self.event(EventKind::TorrentError, Some(&seed), &text);
    }
}
