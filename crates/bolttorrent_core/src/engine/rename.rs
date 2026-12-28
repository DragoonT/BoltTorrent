//! New names for many files of a download at once (issue #170): all of them or none. A rename of one
//! file or folder (`Engine::rename_path`) goes the same way, and so do the torrent's own names put back.
//!
//! The end is looked at first: no two files with one name, none where a strange one lies, none of
//! Air's. A name another file of the same rename has now, or that differs in case only, is reached
//! through a name in between, "bolttorrent-renaming-…": first all those files go there, then every
//! file to its new name. When one cannot be renamed, all that were go back.
//!
//! The list (seeds.json) is written once, at the end, and says what holds. Before the first file is
//! touched a record of all names goes to `renames/<hash>.json` in the data folder. After a crash or a
//! power cut the next start reads it before anything opens a file, looks where each file is, and
//! gives it the name the list has for it: the old ones when the list was not written yet, else the
//! new ones. After a circle both names are taken either way: there each file is told by its number on
//! the drive, or by its size and time. A drive that is away keeps the download out of its session
//! with that reason (`DropState::Renaming`), and the next look at it tries again.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{
    drop_files::DropState,
    moves::journal::{DriveAway, Stamp, volume},
    *,
};
use crate::disk::{self, DiskLayout, Endings};

/// Said when a rename that was cut off cannot be finished.
const LEFT: &str = "The renaming of its files was interrupted";

/// The renames under way or cut off, in `renames/<hash>.json` of the data folder.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Record {
    hash: String,
    files: Vec<Step>,
}

/// A file on the disk and its way.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Step {
    index: usize,
    /// The folder its names start from, and the drive that holds it.
    folder: PathBuf,
    volume: u64,
    /// The names in it, with the ending of unfinished files when it has one.
    from: PathBuf,
    to: PathBuf,
    ending: String,
    /// The name in between, for one whose old or new name another file needs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    via: Option<Via>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Via {
    path: PathBuf,
    /// Tells the file from the one it changes names with.
    stamp: Stamp,
}

fn record_path(data: &Path, hash: &str) -> PathBuf {
    data.join("renames").join(format!("{hash}.json"))
}

fn read_record(path: &Path) -> anyhow::Result<Option<Record>> {
    match std::fs::read(path) {
        Ok(bytes) => {
            let record = serde_json::from_slice(&bytes);
            Ok(Some(record.with_context(|| format!("{} is damaged", path.display()))?))
        }
        Err(e) if paths::is_absent(&e) => Ok(None),
        Err(e) => Err(e).with_context(|| format!("Could not read {}", path.display())),
    }
}

impl Record {
    fn save(&self, data: &Path) -> anyhow::Result<()> {
        let path = record_path(data, &self.hash);
        std::fs::create_dir_all(data.join("renames"))?;
        crate::store::save_json(&path, self)
            .context("Could not note what is being renamed, so nothing was")
    }

    fn forget(&self, data: &Path) {
        if let Err(e) = std::fs::remove_file(record_path(data, &self.hash))
            && !paths::is_absent(&e)
        {
            tracing::warn!("Could not remove the record of a rename: {e}");
        }
    }
}

fn is_there(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// A name as two of them are compared on the disk.
fn as_one(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

/// Which files go through a name in between: those whose name another one gets, those that get one
/// another has, and those that change only their case.
fn tangle(steps: &mut [Step], hash: &str) -> anyhow::Result<()> {
    let from: HashSet<String> = steps.iter().map(|s| as_one(&s.from)).collect();
    let to: HashSet<String> = steps.iter().map(|s| as_one(&s.to)).collect();
    let short = hash.get(..8).unwrap_or(hash);
    let mut n = 0;
    for step in steps {
        if !from.contains(&as_one(&step.to)) && !to.contains(&as_one(&step.from)) {
            continue;
        }
        let stamp = Stamp::at(&step.from)
            .with_context(|| format!("Could not open {}", step.from.display()))?
            .with_context(|| format!("{} is gone", step.from.display()))?;
        let path = loop {
            n += 1;
            let path = step.to.with_file_name(format!("bolttorrent-renaming-{short}-{n}"));
            if !is_there(&path) {
                break path;
            }
        };
        step.via = Some(Via { path, stamp });
    }
    Ok(())
}

/// Gives one file the name `path`, wherever it is `now`. One that is nowhere has none to give.
fn bring(now: &mut Option<PathBuf>, path: &Path) -> anyhow::Result<()> {
    if let Some(from) = now.as_ref().filter(|now| now.as_os_str() != path.as_os_str()) {
        disk::rename_file(from, path)?;
        *now = Some(path.to_owned());
    }
    Ok(())
}

/// Brings every file from where it is (`at`) to its new name, those with a name in between through
/// it. Stops at the first that cannot be renamed; `at` says where each is.
fn carry(steps: &[Step], at: &mut [Option<PathBuf>], between: impl FnOnce()) -> anyhow::Result<()> {
    for (step, at) in steps.iter().zip(&mut *at) {
        if let Some(via) = step.via.as_ref().filter(|_| at.as_ref() != Some(&step.to)) {
            bring(at, &via.path)?;
        }
    }
    between();
    for (step, at) in steps.iter().zip(at) {
        bring(at, &step.to)?;
    }
    Ok(())
}

/// Back to the old names, each file on its own: one that another program holds for a moment is waited
/// for and leaves the others theirs. False when one did not get its name.
fn carry_back(steps: &[Step], at: &mut [Option<PathBuf>]) -> bool {
    for attempt in 0..20 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(50));
        }
        let mut failed = None;
        for (step, at) in steps.iter().zip(&mut *at) {
            if let Some(via) = step.via.as_ref().filter(|_| at.as_ref() != Some(&step.from)) {
                failed = bring(at, &via.path).err().or(failed);
            }
        }
        for (step, at) in steps.iter().zip(&mut *at) {
            let on_way = step.via.as_ref().is_none_or(|via| at.as_ref() == Some(&via.path));
            if on_way {
                failed = bring(at, &step.from).err().or(failed);
            }
        }
        match failed {
            None => return true,
            Some(e) if attempt == 19 => tracing::warn!("Could not put a name back: {e:#}"),
            Some(_) => {}
        }
    }
    false
}

/// The names are on the drive, not only in the system's memory, as far as the drive lets us ask for it:
/// what is written after them counts on them.
fn flush_folders(steps: &[Step]) {
    let folders: HashSet<&Path> =
        steps.iter().flat_map(|s| [&s.from, &s.to]).filter_map(|p| p.parent()).collect();
    for folder in folders {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt as _;
            use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;
            options.write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
        }
        // A folder left empty is not there any more; a network drive may refuse.
        if let Err(e) = options.open(folder).and_then(|dir| dir.sync_all()) {
            tracing::debug!("{}: {e}", folder.display());
        }
    }
}

/// Removes the folders the files have left empty.
fn clean(steps: &[Step], which: fn(&Step) -> &PathBuf) {
    let mut by_folder: HashMap<&Path, Vec<&Path>> = HashMap::new();
    for step in steps {
        if let Ok(rel) = which(step).strip_prefix(&step.folder) {
            by_folder.entry(&step.folder).or_default().push(rel);
        }
    }
    for (folder, rels) in by_folder {
        disk::remove_empty_parents(folder, rels);
    }
}

impl Step {
    /// Where the file is now, None when it is nowhere. `goal`: the name it should have. After a
    /// circle that was cut off both its names may be another file's; true when nothing told which.
    fn find(&self, goal: &Path) -> (Option<PathBuf>, bool) {
        let there = |p: &Path| is_there(p).then(|| p.to_owned());
        let Some(via) = &self.via else {
            let at = there(goal).or_else(|| there(&self.from)).or_else(|| there(&self.to));
            return (at, false);
        };
        if is_there(&via.path) {
            return (Some(via.path.clone()), false);
        }
        if as_one(&self.from) == as_one(&self.to) {
            // One name to a drive that does not tell case apart: given once more, it is right.
            let other = [&self.from, &self.to].into_iter().find(|p| *p != goal && is_there(p));
            return (other.cloned().or_else(|| there(goal)), false);
        }
        let mut places: Vec<(PathBuf, Stamp)> = Vec::new();
        for path in [goal, &self.from, &self.to] {
            if places.iter().all(|(p, _)| as_one(p) != as_one(path))
                && let Ok(Some(stamp)) = Stamp::at(path)
            {
                places.push((path.to_owned(), stamp));
            }
        }
        for level in 0..Stamp::LIKE {
            let mut like = places.iter().filter(|(_, s)| via.stamp.is_like(s, level));
            if let (Some((path, _)), None) = (like.next(), like.next()) {
                return (Some(path.clone()), false);
            }
        }
        // Two that are the same to look at, or it was changed since: it stays, and is read again.
        (None, !places.is_empty())
    }
}

/// The torrent's own name of each file, as a rename takes it. One in qBittorrent's folder
/// `.unwanted` (issue #54) stays there.
fn own_paths(now: &Metainfo, own: &Metainfo) -> BTreeMap<usize, Vec<String>> {
    let mut paths = BTreeMap::new();
    for (now, own) in now.files.iter().zip(&own.files) {
        let mut path = own.path.clone();
        if let Some(at) = now.path.len().checked_sub(2)
            && now.path[at] == crate::unwanted::FOLDER
            && now.path.len() == path.len() + 1
        {
            path.insert(at, crate::unwanted::FOLDER.to_owned());
        }
        paths.insert(now.index, path);
    }
    paths
}

/// The files with the names the list shows: one deleted from the disk (issue #34) has only a small
/// file there, which keeps its name. It gets the new one in the list, for when it is back.
pub(super) fn named(meta: &Metainfo) -> Metainfo {
    let mut named = meta.clone();
    for file in &mut named.files {
        file.path = meta.own_path(file).to_vec();
    }
    named
}

impl Engine {
    /// Gives files of a download new names, all of them or none: `names` by the torrent's index of
    /// the file, without its folder, where it stays. Names may change places. Kept across restarts,
    /// rechecks and moves; the download goes on meanwhile and nothing is checked again. Never for Air.
    pub fn rename_files(&self, hash: &str, names: BTreeMap<usize, String>) -> Answer<()> {
        let hash = hash.to_owned();
        self.run(|sh| async move { sh.rename_files(&hash, names).await })
    }

    /// Gives every file and folder of a download the torrent's own name again, all or none.
    pub fn restore_names(&self, hash: &str) -> Answer<()> {
        let hash = hash.to_owned();
        self.run(|sh| async move { sh.restore_names(&hash).await })
    }

    /// Whether a file of it has another name than the torrent gives it.
    pub fn has_new_names(&self, hash: &str) -> bool {
        self.shared.store.lock().find(hash).is_some_and(|s| !s.renames.is_empty())
    }
}

impl Shared {
    /// The record and the files of a download that is renamed, once nothing stands in the way of it.
    /// Call with `op_lock` held.
    pub(super) async fn to_rename(&self, hash: &str) -> anyhow::Result<(Seed, Arc<Metainfo>)> {
        let seed = self.seed(hash)?;
        ensure!(
            seed.kind == Kind::Intake,
            "Files seeded in Air are never renamed. Air seeds your originals as they are"
        );
        self.ensure_not_moving(hash)?;
        self.ensure_drop_over(hash)?;
        self.ensure_no_leftover(hash)?;
        self.end_file_check(hash, FilesCheckEnd::Interrupted).await;
        let meta = match self.metainfo(hash) {
            Ok(meta) => meta,
            Err(_) => Arc::new(read_seed_metainfo(&seed)?.1),
        };
        Ok((seed, meta))
    }

    async fn rename_files(&self, hash: &str, names: BTreeMap<usize, String>) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let (seed, meta) = self.to_rename(hash).await?;
        let named = named(&meta);
        let mut paths = BTreeMap::new();
        for (index, name) in names {
            let file = named.files.iter().find(|f| f.index == index);
            let mut path = file.context("No such file in the torrent")?.path.clone();
            *path.last_mut().context("bug: no name")? = name.trim().to_owned();
            paths.insert(index, path);
        }
        let own = original(&seed).ok();
        self.rename_all(&seed, &meta, &named, own.as_ref(), paths).await
    }

    async fn restore_names(&self, hash: &str) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        let (seed, meta) = self.to_rename(hash).await?;
        let (named, own) = (named(&meta), original(&seed)?);
        let paths = own_paths(&named, &own);
        self.rename_all(&seed, &meta, &named, Some(&own), paths).await
    }

    async fn rename_all(
        &self,
        seed: &Seed,
        meta: &Metainfo,
        named: &Metainfo,
        own: Option<&Metainfo>,
        paths: BTreeMap<usize, Vec<String>>,
    ) -> anyhow::Result<()> {
        let moved = crate::names::plan_all(named, own, paths)?;
        let count = moved.len();
        if self.rename_moved(seed, meta, moved).await? {
            tracing::info!("Renamed {count} files in \"{}\"", seed.shown_name());
        }
        Ok(())
    }

    /// Renames the files of `moved` to these paths on the disk and in the list, all or none. False:
    /// there was nothing to do. Call with `op_lock` held and the names compared with one another.
    pub(super) async fn rename_moved(
        &self,
        seed: &Seed,
        meta: &Metainfo,
        moved: Vec<(usize, Vec<String>)>,
    ) -> anyhow::Result<bool> {
        if moved.is_empty() {
            return Ok(false);
        }
        let hash = seed.info_hash.as_str();
        let mut renamed = meta.clone();
        let mut changes: Vec<Change> = Vec::new();
        let places: HashMap<usize, usize> =
            renamed.files.iter().enumerate().map(|(at, f)| (f.index, at)).collect();
        for (index, path) in &moved {
            if let Some(gone) = renamed.deleted.get_mut(index) {
                gone.path.clone_from(path);
                continue;
            }
            let at = *places.get(index).context("No such file in the torrent")?;
            let old = std::mem::replace(&mut renamed.files[at].path, path.clone());
            changes.push(Change { index: *index, old, new: path.clone() });
        }
        // The new names must not be Air's files, nor another download's, nor any file already there.
        self.check_seed_paths(seed, meta)?;
        self.check_seed_paths(seed, &renamed)?;

        let layout = self.layouts.lock().get(hash).cloned();
        let done = off_workers(|| self.rename_on_disk(seed, &meta.endings, layout.as_deref(), &changes));
        let (record, mut at) = match done {
            Ok(done) => done,
            Err(NotDone { error, stuck }) => {
                if stuck {
                    self.names_stuck(hash, layout.is_some());
                }
                return Err(error);
            }
        };
        let put_back = |at: &mut Vec<Option<PathBuf>>| {
            if !off_workers(|| self.names_back(&record, at, layout.as_deref(), &changes)) {
                self.names_stuck(hash, layout.is_some());
            }
        };
        // Issue #146: with another case only, Windows and a Mac took the files for being there already, and
        // the folder kept its name. It gets the new one itself, wherever files of it are.
        let name_folder = |parent: &Path, name: &str| {
            off_workers(|| match &layout {
                Some(layout) => layout.rename_folder(parent, name),
                None => disk::rename_folder_case(parent, name),
            })
        };
        let mut folders: Vec<(PathBuf, String)> = Vec::new();
        let undo_folders = |folders: &[(PathBuf, String)]| {
            for (parent, name) in folders.iter().rev() {
                if let Err(back) = name_folder(parent, name) {
                    tracing::warn!("Could not name the folder {} again: {back:#}", parent.join(name).display());
                }
            }
        };
        for (parent, name) in folders_by_case(seed, &changes) {
            match name_folder(&parent, name) {
                Ok(had) => folders.extend(had.map(|had| (parent, had))),
                Err(e) => {
                    undo_folders(&folders);
                    put_back(&mut at);
                    return Err(e);
                }
            }
        }
        #[cfg(test)]
        tests::reached(hash, tests::At::Renamed);

        // Kept in seeds.json against the .torrent's own names.
        let own = original(seed).ok();
        let own: HashMap<usize, &Vec<String>> =
            own.iter().flat_map(|m| &m.files).map(|f| (f.index, &f.path)).collect();
        let saved = self.edit_seed(hash, |s| {
            for (index, path) in &moved {
                if own.get(index) == Some(&path) {
                    s.renames.remove(index);
                } else {
                    s.renames.insert(*index, path.clone());
                }
            }
            Ok(())
        })
        .await;
        if let Err(e) = saved {
            // The list keeps the old names, so the files get them back.
            undo_folders(&folders);
            put_back(&mut at);
            return Err(e);
        }
        #[cfg(test)]
        tests::reached(hash, tests::At::ListSaved);
        if !record.files.is_empty() {
            record.forget(&self.data_dir);
        }
        self.metadata.lock().insert(hash.to_owned(), Arc::new(renamed));
        self.publish();
        Ok(true)
    }

    /// The files of `changes` on the disk: what stands in the way is looked for, the record written, and
    /// every file renamed, or none. Returns where each is. Blocks.
    fn rename_on_disk(
        &self,
        seed: &Seed,
        endings: &Endings,
        layout: Option<&DiskLayout>,
        changes: &[Change],
    ) -> Result<(Record, Vec<Option<PathBuf>>), NotDone> {
        let folders: HashSet<&Path> = changes.iter().map(|c| seed.file_folder(c.index)).collect();
        let mut volumes: HashMap<&Path, u64> = HashMap::new();
        for folder in folders {
            // Names cannot be changed where nobody sees the files: they would be looked for by the new ones.
            let away = || format!("Could not open {}. Is its drive connected?", folder.display());
            let on = seed.drive.as_deref().filter(|d| folder.starts_with(d));
            let there = disk::volume_is_there(&disk::volume_root(folder)) && on.is_none_or(disk::is_mounted);
            if !there {
                return Err(anyhow!(away()).into());
            }
            volumes.insert(folder, volume(folder).with_context(away)?);
        }
        let work = |held: &mut Option<disk::Held>| -> Result<(Record, Vec<Option<PathBuf>>), NotDone> {
            let mut steps = Vec::new();
            for change in changes {
                // The parts of a file left out (issue #55) are named by the torrent, not by the file.
                if seed.part_of(change.index).is_some() {
                    continue;
                }
                let folder = seed.file_folder(change.index);
                let (old, new) = (change.old_in(folder), change.new_in(folder));
                let names = match held {
                    Some(held) => held.names(change.index)?,
                    None => disk::names_there(&old, endings),
                };
                for (from, ending) in names {
                    let to = disk::with_incomplete_ext(&new, &ending);
                    let (folder, volume) = (folder.to_owned(), volumes[folder]);
                    steps.push(Step { index: change.index, folder, volume, from, to, ending, via: None });
                }
            }
            let mut own = HashSet::with_capacity(steps.len());
            for step in &steps {
                own.insert(path_key(&step.from)?);
            }
            for change in changes {
                for to in disk::names_of(&change.new_in(seed.file_folder(change.index)), endings) {
                    let free = !to.try_exists().map_err(anyhow::Error::from)?;
                    if !free && !own.contains(&path_key(&to)?) {
                        let text = format!("{} already exists. Choose a different name", to.display());
                        return Err(anyhow!(text).into());
                    }
                }
            }
            tangle(&mut steps, &seed.info_hash)?;
            let mut at: Vec<Option<PathBuf>> = steps.iter().map(|s| Some(s.from.clone())).collect();
            let record = Record { hash: seed.info_hash.clone(), files: steps };
            if record.files.is_empty() {
                if let Some(held) = held {
                    held.renamed(changes.iter().map(|c| (c.index, c.new.iter().collect(), None)));
                }
                return Ok((record, at));
            }
            record.save(&self.data_dir)?;
            #[cfg(test)]
            tests::reached(&record.hash, tests::At::Recorded);
            let between = || {
                #[cfg(test)]
                tests::reached(&record.hash, tests::At::Between);
            };
            if let Err(error) = carry(&record.files, &mut at, between) {
                let back = carry_back(&record.files, &mut at);
                clean(&record.files, |s| &s.to);
                if let Some(held) = held {
                    held.renamed(located(&record, &at, changes, |c| &c.old));
                }
                if back {
                    record.forget(&self.data_dir);
                }
                return Err(NotDone { error, stuck: !back });
            }
            clean(&record.files, |s| &s.from);
            flush_folders(&record.files);
            if let Some(held) = held {
                held.renamed(located(&record, &at, changes, |c| &c.new));
            }
            Ok((record, at))
        };
        match layout {
            Some(layout) => layout.hold(work),
            None => work(&mut None),
        }
    }

    /// The files go back to their old names after all. False when one could not: the record stays.
    fn names_back(
        &self,
        record: &Record,
        at: &mut [Option<PathBuf>],
        layout: Option<&DiskLayout>,
        changes: &[Change],
    ) -> bool {
        let mut work = |held: &mut Option<disk::Held>| {
            let back = carry_back(&record.files, at);
            clean(&record.files, |s| &s.to);
            if let Some(held) = held {
                held.renamed(located(record, at, changes, |c| &c.old));
            }
            back
        };
        let back = match layout {
            Some(layout) => layout.hold(work),
            None => work(&mut None),
        };
        if back && !record.files.is_empty() {
            record.forget(&self.data_dir);
        }
        back
    }

    /// A file did not get its old name back. A download in its session reads it where it is and tries
    /// the name again each second (`DiskLayout::sync_names_but`); one out of it waits.
    fn names_stuck(&self, hash: &str, open: bool) {
        tracing::warn!("{LEFT}: a file of {hash} could not get its name back yet");
        if !open {
            self.drops.lock().insert(hash.to_owned(), DropState::Renaming);
        }
    }

    /// Gives the files of a rename that was cut off the names the list has for them. An error leaves
    /// the record: it can be tried again. Call with the download out of its session.
    async fn settle_names(&self, record: &Record) -> anyhow::Result<()> {
        let doubt = off_workers(|| self.settle_on_disk(record))?;
        if doubt && self.seed(&record.hash).is_ok() {
            tracing::warn!("{LEFT}, and some of them look the same: every piece is read again");
            self.verified.lock().remove(&record.hash);
            self.forget_pieces(Kind::Intake, &record.hash).await?;
        }
        record.forget(&self.data_dir);
        Ok(())
    }

    fn settle_on_disk(&self, record: &Record) -> anyhow::Result<bool> {
        let listed: HashMap<usize, PathBuf> = match self.seed(&record.hash) {
            Ok(seed) => {
                let (_, meta) = read_seed_metainfo(&seed)?;
                meta.files.iter().map(|f| (f.index, meta.own_path(f).iter().collect())).collect()
            }
            // Off the list since: the names of before.
            Err(_) => HashMap::new(),
        };
        let mut drives: HashMap<&Path, bool> = HashMap::new();
        for step in &record.files {
            let there = *drives
                .entry(&step.folder)
                .or_insert_with(|| volume(&step.folder).ok() == Some(step.volume));
            if !there {
                return Err(DriveAway::new(format!(
                    "{LEFT}. Is the drive of {} connected?",
                    step.folder.display()
                ))
                .into());
            }
        }
        let goals: Vec<PathBuf> = record
            .files
            .iter()
            .map(|s| match listed.get(&s.index) {
                Some(rel) => disk::with_incomplete_ext(&s.folder.join(rel), &s.ending),
                None => s.from.clone(),
            })
            .collect();
        let mut doubt = false;
        let mut at = Vec::new();
        let mut steps = record.files.clone();
        for (step, goal) in steps.iter_mut().zip(goals) {
            let (now, unsure) = step.find(&goal);
            doubt |= unsure;
            at.push(now);
            step.to = goal;
        }
        carry(&steps, &mut at, || ()).context(LEFT)?;
        clean(&record.files, |s| &s.from);
        clean(&record.files, |s| &s.to);
        flush_folders(&steps);
        Ok(doubt)
    }

    /// The renames a crash or a power cut stopped, settled before any session opens a file.
    pub(super) async fn recover_renames(&self) {
        for entry in std::fs::read_dir(self.data_dir.join("renames")).into_iter().flatten().flatten() {
            if entry.path().extension().is_none_or(|e| e != "json") {
                continue;
            }
            let record = match read_record(&entry.path()) {
                Ok(Some(record)) => record,
                Ok(None) => continue,
                Err(e) => {
                    // The names in it are lost; a file that has one in between is missing, and is told so.
                    tracing::warn!("{e:#}");
                    continue;
                }
            };
            if let Err(e) = self.settle_names(&record).await {
                tracing::warn!("\"{}\": {e:#}", record.hash);
                if self.seed(&record.hash).is_ok() {
                    self.drops.lock().insert(record.hash, DropState::Renaming);
                }
            }
        }
    }

    /// The same for one download, before it goes into its session. Call with `op_lock` held.
    pub(super) async fn finish_left_names(&self, hash: &str) -> anyhow::Result<()> {
        if let Some(record) = read_record(&record_path(&self.data_dir, hash))? {
            self.settle_names(&record).await?;
        }
        self.drops.lock().remove(hash);
        Ok(())
    }

    /// The same for one that is about to leave the list: its files get the names the list has, or the
    /// record stays for the next start, which gives them the names of before.
    pub(super) fn settle_names_now(&self, hash: &str) {
        if self.drops.lock().get(hash) != Some(&DropState::Renaming) {
            return;
        }
        if let Ok(Some(record)) = read_record(&record_path(&self.data_dir, hash)) {
            match off_workers(|| self.settle_on_disk(&record)) {
                Ok(_) => record.forget(&self.data_dir),
                Err(e) => tracing::warn!("\"{hash}\": {e:#}"),
            }
        }
    }
}

/// The .torrent's own names, by the rules the record reads them.
fn original(seed: &Seed) -> anyhow::Result<Metainfo> {
    let bytes = std::fs::read(&seed.torrent_file)
        .with_context(|| format!("File not found: {}", seed.torrent_file.display()))?;
    Metainfo::parse_with(&bytes, seed.name_rules())
}

/// A file and its paths in the torrent.
struct Change {
    index: usize,
    old: Vec<String>,
    new: Vec<String>,
}

impl Change {
    fn old_in(&self, folder: &Path) -> PathBuf {
        folder.join(self.old.iter().collect::<PathBuf>())
    }

    fn new_in(&self, folder: &Path) -> PathBuf {
        folder.join(self.new.iter().collect::<PathBuf>())
    }
}

/// Nothing was renamed, but for what is `stuck` under a new name or one in between.
struct NotDone {
    error: anyhow::Error,
    stuck: bool,
}

impl From<anyhow::Error> for NotDone {
    fn from(error: anyhow::Error) -> Self {
        Self { error, stuck: false }
    }
}

/// Every file of a rename for `Held::renamed`: its path in the torrent, and where it is on the disk.
fn located<'a>(
    record: &'a Record,
    at: &'a [Option<PathBuf>],
    changes: &'a [Change],
    rel: fn(&Change) -> &Vec<String>,
) -> impl Iterator<Item = (usize, PathBuf, Option<PathBuf>)> + 'a {
    let mut on_disk: HashMap<usize, &PathBuf> = HashMap::new();
    for (step, at) in record.files.iter().zip(at) {
        if let Some(at) = at {
            on_disk.entry(step.index).or_insert(at);
        }
    }
    changes
        .iter()
        .map(move |c| (c.index, rel(c).iter().collect(), on_disk.get(&c.index).map(|p| (*p).clone())))
}

/// The folders whose name changes only its case, with the folder over each: the upper ones first.
fn folders_by_case<'a>(seed: &Seed, changes: &'a [Change]) -> Vec<(PathBuf, &'a str)> {
    let mut seen = HashSet::new();
    let mut folders = Vec::new();
    for change in changes {
        let home = seed.file_folder(change.index);
        for depth in 0..change.new.len().min(change.old.len()).saturating_sub(1) {
            let (old, new) = (&change.old[depth], &change.new[depth]);
            if old == new || old.to_lowercase() != new.to_lowercase() {
                continue;
            }
            let parent = home.join(change.new[..depth].iter().collect::<PathBuf>());
            if seen.insert((parent.clone(), new)) {
                folders.push((depth, parent, new.as_str()));
            }
        }
    }
    folders.sort_by_key(|(depth, ..)| *depth);
    folders.into_iter().map(|(_, parent, new)| (parent, new)).collect()
}

#[cfg(test)]
#[path = "rename_tests.rs"]
mod tests;
