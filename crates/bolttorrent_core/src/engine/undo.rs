//! Bringing back a torrent just removed from the list, as if it had never left: its place, its
//! category, its limits, its counters, its history and the pieces it is known to have.
//!
//! The removal itself is a removal: the saved list is at every moment either with the torrent or
//! without it, so a crash, a quit or a restart in between leaves it removed, as it was asked.
//! Only what would be deleted with it is put aside for `KEPT_FOR`: the record in memory, our copy
//! of the .torrent and its saved pieces in `removed\` of the data folder. `Engine::bring_back`
//! puts them where they were. What is left there by the end of the program goes at the next start.
//!
//! Kept is only what the window took off the list without its files (`Engine::remove_many`,
//! attended): files that went do not come back with the record, and a script or a phone that
//! removes a torrent has nobody here to change their mind.

use super::*;
use std::time::SystemTime;

/// How long a removed torrent can be brought back.
pub const KEPT_FOR: Duration = Duration::from_secs(600);

/// The folder of what is put aside, in the data folder.
const FOLDER: &str = "removed";

/// The extensions of what is put aside of a torrent, beside `torrent`: its saved pieces
/// (`librqbit`'s two forms of them).
const PIECES: [&str; 2] = ["bitv", "part"];

/// A torrent taken off the list that can still come back.
pub(super) struct Kept {
    seed: Seed,
    /// Its place in the list, and by that in every order that follows the list's.
    at: usize,
    /// What it sent on each quarter of a day (`Trend`).
    days: Vec<(u64, u64)>,
    /// Where its pieces were confirmed in this run (`Shared::verified`).
    verified: Option<PathBuf>,
    /// When it let go of its files: one written to later is not the file that was checked.
    since: SystemTime,
    gone: Instant,
    /// Another record reads the same copy of the .torrent: it stays in its place.
    shared: bool,
}

/// What to sweep at the next start when the program ended before `let_go`: what is kept of a
/// torrent's deleted files (issue #34) lies in its own folder, not in ours.
#[derive(serde::Serialize, serde::Deserialize)]
struct Sides {
    hash: String,
    folder: PathBuf,
}

/// The name of what is put aside of a torrent.
fn aside(data: &Path, hash: &str, extension: &str) -> PathBuf {
    data.join(FOLDER).join(format!("{hash}.{extension}"))
}

/// The saved pieces of a torrent, as `librqbit` names them.
fn pieces(data: &Path, seed: &Seed, extension: &str) -> Option<PathBuf> {
    let id = Id20::from_str(&seed.info_hash).ok()?;
    let folder = match seed.kind {
        Kind::Intake => "session-intake",
        Kind::Air => "session",
    };
    Some(data.join(folder).join(format!("{id:?}.{extension}")))
}

/// Moves a file; one that is not there is no error.
fn carry(from: &Path, to: &Path) -> std::io::Result<()> {
    match std::fs::rename(from, to) {
        Err(e) if paths::is_absent(&e) => Ok(()),
        r => r,
    }
}

fn drop_aside(data: &Path, hash: &str) {
    for extension in ["torrent", "json"].into_iter().chain(PIECES) {
        let path = aside(data, hash, extension);
        match std::fs::remove_file(&path) {
            Err(e) if !paths::is_absent(&e) => tracing::debug!("{}: {e}", path.display()),
            _ => {}
        }
    }
}

/// Puts our copy of the .torrent and the saved pieces aside. `shared`: another record reads the
/// same copy, so it stays where it is.
fn put_aside(data: &Path, seed: &Seed, shared: bool) -> anyhow::Result<()> {
    std::fs::create_dir_all(data.join(FOLDER))?;
    drop_aside(data, &seed.info_hash);
    let torrent = aside(data, &seed.info_hash, "torrent");
    if shared {
        std::fs::copy(&seed.torrent_file, &torrent)?;
    } else {
        std::fs::rename(&seed.torrent_file, &torrent)?;
    }
    for extension in PIECES {
        if let Some(saved) = pieces(data, seed, extension) {
            carry(&saved, &aside(data, &seed.info_hash, extension))?;
        }
    }
    if !seed.deleted_files.is_empty() {
        let sides = Sides {
            hash: seed.info_hash.clone(),
            folder: seed.folder.clone(),
        };
        crate::store::save_json(&aside(data, &seed.info_hash, "json"), &sides)?;
    }
    Ok(())
}

/// Puts it all back where it was.
fn take_back(data: &Path, seed: &Seed) -> anyhow::Result<()> {
    let torrent = aside(data, &seed.info_hash, "torrent");
    std::fs::rename(&torrent, &seed.torrent_file)
        .with_context(|| format!("Could not put {} back", seed.torrent_file.display()))?;
    for extension in PIECES {
        if let Some(saved) = pieces(data, seed, extension) {
            if let Some(folder) = saved.parent() {
                std::fs::create_dir_all(folder)?;
            }
            // Without them its files are checked, no more.
            if let Err(e) = carry(&aside(data, &seed.info_hash, extension), &saved) {
                tracing::warn!("\"{}\": {e}", seed.shown_name());
            }
        }
    }
    Ok(())
}

/// No file of the torrent was written to since `at` (asks only for names and times). FAT keeps
/// times to two seconds.
fn untouched_since(seed: &Seed, meta: &Metainfo, at: SystemTime) -> bool {
    let last = at + Duration::from_secs(2);
    meta.files.iter().all(|f| {
        let path = seed.file_folder(f.index).join(meta.own_path(f).iter().collect::<PathBuf>());
        crate::disk::names_of(&path, &meta.endings)
            .into_iter()
            .filter_map(|p| std::fs::metadata(p).ok())
            .all(|m| m.modified().is_ok_and(|t| t <= last))
    })
}

/// The start: whatever was removed before the program ended stays removed, and what was put aside
/// of it goes.
pub(super) fn sweep(data: &Path, listed: impl Fn(&str) -> bool) {
    let folder = data.join(FOLDER);
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        if path.extension().is_some_and(|x| x == "json")
            && let Some(sides) = std::fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Sides>(&bytes).ok())
            && !listed(&sides.hash)
        {
            drop_files::sweep_kept_ends(&sides.folder, &sides.hash);
        }
    }
    if let Err(e) = std::fs::remove_dir_all(&folder) {
        tracing::debug!("{}: {e}", folder.display());
    }
}

/// Puts a kept record into the list: into its place, with its place in the queue. Whatever has
/// taken that one meanwhile moves down, and so does what is behind it.
fn insert(seeds: &mut Vec<Seed>, seed: Seed, at: usize) {
    let queued = |s: &Seed| s.kind == Kind::Intake && s.queue_pos >= seed.queue_pos;
    if seed.kind == Kind::Intake
        && (seeds.iter()).any(|s| s.kind == Kind::Intake && s.queue_pos == seed.queue_pos)
    {
        for s in seeds.iter_mut().filter(|s| queued(s)) {
            s.queue_pos = s.queue_pos.saturating_add(1);
        }
    }
    seeds.insert(at.min(seeds.len()), seed);
}

impl Shared {
    /// Whether a torrent that leaves the list now can be kept: not one a deletion of some of its
    /// files was cut off in (issue #34), whose record would point at half of the work.
    pub(super) fn can_keep(&self, hash: &str) -> bool {
        !self.drops.lock().contains_key(hash)
    }

    /// Puts aside what `after_removal` would delete. The torrent is out of the saved list and out
    /// of its session already. False: it could not be done, and it is deleted as ever.
    pub(super) async fn keep(&self, seed: &Seed, at: usize, days: Vec<(u64, u64)>) -> bool {
        let verified = self.verified.lock().remove(&seed.info_hash);
        let shared = (self.store.lock().seeds.iter())
            .any(|s| s.torrent_file.as_os_str() == seed.torrent_file.as_os_str());
        let (data, of) = (self.data_dir.clone(), seed.clone());
        let done = tokio::task::spawn_blocking(move || {
            let done = put_aside(&data, &of, shared);
            if done.is_err() {
                // Half of it put aside is not a torrent that can come back.
                let _ = take_back(&data, &of);
                drop_aside(&data, &of.info_hash);
            }
            done
        })
        .await;
        if let Err(e) = done.map_err(anyhow::Error::from).and_then(|r| r) {
            tracing::warn!("\"{}\" cannot be brought back: {e:#}", seed.shown_name());
            return false;
        }
        self.kept.lock().push(Kept {
            seed: seed.clone(),
            at,
            days,
            verified,
            since: SystemTime::now(),
            gone: Instant::now(),
            shared,
        });
        true
    }

    /// Lets go of what is kept of these torrents: they are gone for good. Before the same torrent
    /// is added again (it begins anew), when their time is over.
    fn let_go(&self, going: impl Fn(&Kept) -> bool) {
        let over: Vec<Kept> = self.kept.lock().extract_if(.., |k| going(k)).collect();
        if over.is_empty() {
            return;
        }
        for k in &over {
            self.forget_journal(&k.seed.info_hash);
            self.forget_deleted_files(&k.seed, false);
        }
        let data = self.data_dir.clone();
        let sweep = move || {
            for k in &over {
                drop_aside(&data, &k.seed.info_hash);
            }
        };
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => drop(runtime.spawn_blocking(sweep)),
            Err(_) => sweep(),
        }
    }

    /// The torrent is added again: what is kept of its last time here is of no use. The files put
    /// aside go before this returns, so that they are never taken for the new ones.
    pub(super) fn let_go_of(&self, hash: &str) {
        let over: Vec<Kept> = (self.kept.lock())
            .extract_if(.., |k| k.seed.info_hash == hash)
            .collect();
        for k in over {
            self.forget_journal(hash);
            self.forget_deleted_files(&k.seed, false);
            drop_aside(&self.data_dir, hash);
        }
    }

    /// Those whose time is over (each second, `tick`).
    pub(super) fn let_go_of_old(&self) {
        if !self.kept.lock().is_empty() {
            self.let_go(|k| k.gone.elapsed() >= KEPT_FOR);
        }
    }

    async fn bring_torrents_back(&self, hashes: Vec<String>) -> anyhow::Result<Batch> {
        let _guard = self.op_lock.lock().await;
        ensure!(!self.shutdown.is_cancelled(), "Engine stopped");
        let mut batch = Batch::default();
        let mut back = Vec::new();
        {
            let mut kept = self.kept.lock();
            for hash in hashes {
                match kept.iter().position(|k| k.seed.info_hash == hash) {
                    Some(i) => back.push(kept.remove(i)),
                    None => batch.fail(&hash, &anyhow!("It is not kept any more. Add it again")),
                }
            }
        }
        // In the order they stood in, so that each finds its own place.
        back.sort_by_key(|k| k.at);
        let mut ready: Vec<(Kept, Metainfo)> = Vec::new();
        for k in back {
            match self.ready(&k) {
                Ok(meta) => ready.push((k, meta)),
                Err(e) => {
                    batch.fail(&k.seed.info_hash, &e);
                    self.kept.lock().push(k);
                }
            }
        }
        if ready.is_empty() {
            return Ok(batch);
        }
        let saved = {
            let mut store = self.store.lock();
            let before = store.seeds.clone();
            for (k, _) in &mut ready {
                // The session may have been paused or resumed meanwhile.
                if k.seed.pause_reason == Some(PauseReason::Session)
                    && !store.paused_sessions.contains(&k.seed.kind)
                {
                    k.seed.set_pause_reason(None);
                }
                Shared::added_while_session_paused(&store.paused_sessions, &mut k.seed);
                insert(&mut store.seeds, k.seed.clone(), k.at);
            }
            let saved = store.save();
            if saved.is_err() {
                store.seeds = before;
            }
            saved
        };
        if let Err(e) = saved {
            // As it was: removed, and kept.
            for (k, _) in ready {
                if let Err(e) = put_aside(&self.data_dir, &k.seed, k.shared) {
                    tracing::warn!("\"{}\": {e:#}", k.seed.shown_name());
                }
                self.kept.lock().push(k);
            }
            return Err(e);
        }
        let sessions = self.view.lock().sessions.clone();
        for (k, meta) in ready {
            let hash = k.seed.info_hash.clone();
            self.telemetry.lock().put_days(&hash, k.days);
            moves::journal::listed_again(&self.data_dir, &hash);
            let meta = Arc::new(meta);
            if let Some(folder) = k.verified {
                // A look at every file of it: not on an async thread.
                let (seed, of) = (k.seed.clone(), meta.clone());
                let look = tokio::task::spawn_blocking(move || untouched_since(&seed, &of, k.since));
                if look.await.unwrap_or(false) {
                    self.verified.lock().insert(hash.clone(), folder);
                }
            }
            self.metadata.lock().insert(hash.clone(), meta);
            if let Some(session) = sessions.get(k.seed.kind) {
                self.attach(session, &k.seed, Vec::new(), false).await;
            }
            drop_aside(&self.data_dir, &hash);
            batch.done.push(hash);
        }
        // They never left, as far as the journal is concerned.
        self.telemetry.lock().hide_removals(&batch.done);
        self.settle(&sessions).await;
        Ok(batch)
    }

    /// Whether a kept torrent can come back now; its files of ours are in their places then.
    fn ready(&self, k: &Kept) -> anyhow::Result<Metainfo> {
        let hash = &k.seed.info_hash;
        ensure!(
            self.store.lock().find(hash).is_none(),
            "\"{}\" is already in the list",
            k.seed.shown_name()
        );
        take_back(&self.data_dir, &k.seed)?;
        let ready = read_seed_metainfo(&k.seed).and_then(|(_, meta)| {
            // Another download may have taken its files meanwhile.
            if k.seed.kind == Kind::Intake {
                self.check_seed_paths(&k.seed, &meta)?;
            } else {
                self.ensure_apart_from_intake(&k.seed.folder, &meta)?;
            }
            Ok(meta)
        });
        if ready.is_err()
            && let Err(e) = put_aside(&self.data_dir, &k.seed, k.shared)
        {
            tracing::warn!("\"{}\": {e:#}", k.seed.shown_name());
        }
        ready
    }
}

impl Engine {
    /// Brings back torrents removed from the list in the last `KEPT_FOR` (`remove_many`, without
    /// their files), as if they had never left. `Batch::failed` tells of those that cannot come
    /// back: their time is over, they were added again, another download has their files.
    pub fn bring_back(
        &self,
        hashes: Vec<String>,
    ) -> impl Future<Output = anyhow::Result<Batch>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        self.on_rt(async move { sh.bring_torrents_back(hashes).await })
    }
}

#[cfg(test)]
#[path = "undo_tests.rs"]
mod tests;
