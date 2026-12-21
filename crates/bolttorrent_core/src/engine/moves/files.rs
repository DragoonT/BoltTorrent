//! Finished files of a download that still downloads go to its own folder one by one
//! (`EngineSettings::move_completed_files`): from the folder for incomplete downloads into the
//! folder it moves to when finished (`move_completed_to` when that is set), or the newly chosen
//! files kept in the folder for incomplete downloads back into the download's folder
//! (`Seed::split`). Files already in the download's own folder follow it when that folder changes
//! (a category, automatic mode), whatever the option, once each of them is complete.
//!
//! The download goes on meanwhile: a file is renamed by the layout that reads it, or copied to
//! another drive and read from the copy once that is whole. One move at a time, by one worker,
//! with a manifest of a move of single files (`journal.rs`), saved when the list has the files in
//! the new folder. A copy keeps its original until then. An original another program holds, or
//! a manifest that could not be deleted, is kept on record and done later (`settle_leftover`),
//! before anything else moves that download's files.
use super::*;
use journal::{Journal, Planned};

/// How long a left original waits before it is tried again.
const LEFTOVER_RETRY: Duration = Duration::from_secs(30);

/// A download and its file moved by itself, or None for the files that follow its folder.
type FailureKey = (String, Option<usize>);

/// The files of one download to move now, all from one folder to another.
pub(in crate::engine) struct FileMove {
    pub(super) hash: String,
    pub(super) files: BTreeSet<usize>,
    pub(super) from: PathBuf,
    pub(super) to: PathBuf,
}

impl FileMove {
    /// What its failures are counted for: the file moved by itself, or (None) the files that
    /// follow a new folder of the download.
    fn key(&self) -> FailureKey {
        let file = match self.files.len() {
            1 => self.files.first().copied(),
            _ => None,
        };
        (self.hash.clone(), file)
    }
}

/// The worker that moves single files and what it keeps for this run.
#[derive(Default)]
pub(in crate::engine) struct FileMoves {
    worker: AtomicBool,
    /// Failed moves by download and file (`FileMove::key`): when it is tried again, failures so
    /// far. A file another program holds does not hold up the other files.
    failures: Mutex<HashMap<FailureKey, (Instant, u32)>>,
    /// Downloads whose last move of single files left its manifest: when that is tried again.
    leftovers: Mutex<HashMap<String, Instant>>,
    /// Those of `leftovers` being ended now, by one caller at a time.
    settling: Mutex<HashSet<String>>,
    /// `path_key` of the folders compared, so that a tick does not ask the disk (a sleeping
    /// network drive) again and again.
    keys: Mutex<HashMap<PathBuf, PathBuf>>,
}

impl Shared {
    /// Starts the worker that moves finished files one by one, when a file is due to move or a
    /// left original is due to go. Called every tick, with `op_lock` held.
    pub(in crate::engine) fn start_file_moves(self: &Arc<Self>) {
        let moves = &self.placing.files;
        if self.moves_held.load(Ordering::SeqCst)
            || self.shutdown.is_cancelled()
            || moves.worker.load(Ordering::SeqCst)
        {
            return;
        }
        let now = Instant::now();
        let leftovers: Vec<String> = moves
            .leftovers
            .lock()
            .iter()
            .filter(|(_, at)| now >= **at)
            .map(|(hash, _)| hash.clone())
            .collect();
        let first = self.next_file_move();
        if first.is_none() && leftovers.is_empty() {
            return;
        }
        if moves.worker.swap(true, Ordering::SeqCst) {
            return;
        }
        let sh = self.clone();
        tokio::spawn(async move {
            let _flag = WorkerFlag(&sh.placing.files.worker);
            for hash in leftovers {
                if sh.shutdown.is_cancelled() {
                    return;
                }
                if let Err(e) = sh.settle_leftover(&hash, false).await {
                    tracing::debug!("{hash}: {e:#}");
                }
            }
            let mut next = first;
            while let Some(job) = next.take() {
                sh.move_files(job).await;
                if sh.shutdown.is_cancelled() || sh.moves_held.load(Ordering::SeqCst) {
                    break;
                }
                let _guard = sh.op_lock.lock().await;
                next = sh.next_file_move();
            }
        });
    }

    /// The next files due to move, of any download. Asks the disk only about a file that is
    /// complete and elsewhere, and only once per folder. Call with `op_lock` held.
    pub(super) fn next_file_move(&self) -> Option<FileMove> {
        let session = self.session(Kind::Intake);
        let (one_by_one, global, seeds) = {
            let store = self.store.lock();
            let one_by_one = store.settings.move_completed_files;
            let seeds: Vec<Seed> = store
                .seeds
                .iter()
                .filter(|s| {
                    s.kind == Kind::Intake
                        && s.finished_unix.is_none()
                        && (s.split.is_some() || (one_by_one && s.final_folder.is_some()))
                })
                .cloned()
                .collect();
            (one_by_one, store.settings.move_completed_to.clone(), seeds)
        };
        if seeds.is_empty() {
            return None;
        }
        let now = Instant::now();
        let failures = self.placing.files.failures.lock().clone();
        let leftovers: HashSet<String> =
            self.placing.files.leftovers.lock().keys().cloned().collect();
        for seed in seeds {
            let hash = &seed.info_hash;
            if self.moving.lock().contains_key(hash)
                || self.held_moves.lock().contains_key(hash)
                || leftovers.contains(hash)
            {
                continue;
            }
            let waits = |file: Option<usize>| {
                failures
                    .get(&(hash.clone(), file))
                    .is_some_and(|(next, _)| now < *next)
            };
            match self.file_move_of(&seed, session.as_ref(), one_by_one, global.as_deref(), &waits)
            {
                Ok(Some(job)) => return Some(job),
                Ok(None) => {}
                Err(e) => tracing::debug!("\"{}\": {e:#}", seed.shown_name()),
            }
        }
        None
    }

    /// What of this unfinished download is to move now, if anything.
    fn file_move_of(
        &self,
        seed: &Seed,
        session: Option<&Arc<Session>>,
        one_by_one: bool,
        global: Option<&Path>,
        waits: &dyn Fn(Option<usize>) -> bool,
    ) -> anyhow::Result<Option<FileMove>> {
        // Where its files belong once it is finished: where the move then takes it.
        let base = match (&seed.final_folder, global) {
            (Some(folder), global) => Some(global.unwrap_or(folder)),
            // In its own folder, going to the folder for completed downloads at the end: its
            // files go there all at once then, straight from where they are.
            (None, Some(_)) => return Ok(None),
            (None, None) => None,
        };
        let meta = self.metainfo(&seed.info_hash)?;
        let home = match base {
            Some(base) => crate::adding::content_folder(seed.layout.unwrap_or_default(), &meta, base),
            None => seed.folder.clone(),
        };
        let stats = torrent_handle(session, &seed.info_hash).map(|handle| handle.stats());
        if let Some(stats) = &stats {
            // Finished: the move of the whole download takes what is left (`moves.rs`).
            if stats.finished
                || !matches!(
                    stats.state,
                    TorrentStatsState::Live | TorrentStatsState::Paused
                )
            {
                return Ok(None);
            }
        }
        let layout = self.layouts.lock().get(&seed.info_hash).cloned();
        let mut to = home.clone();
        if let (Some(split), Some(_)) = (&seed.split, base) {
            if !self.same_folder(&split.folder, &home)? {
                // Its folder changed: the files there already follow it, all together. Not
                // while a failure of that move waits, counted as `move_files` counts it (a
                // single file by itself).
                let job = follow(seed, split, home, stats.as_ref(), layout.as_deref());
                return Ok(job.filter(|job| !waits(job.key().1)));
            }
            // By the name the list has for it.
            to = split.folder.clone();
        }
        if !one_by_one {
            return Ok(None);
        }
        // Complete and checked: as the download in its session has it now.
        let (Some(stats), Some(layout)) = (stats, layout) else {
            return Ok(None);
        };
        for (index, folder) in layout.complete_elsewhere(&stats.file_progress, &to) {
            // Where the list has it too, truly another folder, and not waiting after a failure.
            if folder != seed.file_folder(index)
                || waits(Some(index))
                || self.same_folder(&folder, &home)?
            {
                continue;
            }
            return Ok(Some(FileMove {
                hash: seed.info_hash.clone(),
                files: [index].into(),
                from: folder,
                to,
            }));
        }
        Ok(None)
    }

    /// Whether two folders are one, the disk asked once per folder.
    fn same_folder(&self, a: &Path, b: &Path) -> anyhow::Result<bool> {
        if a == b {
            return Ok(true);
        }
        Ok(self.folder_key(a)? == self.folder_key(b)?)
    }

    fn folder_key(&self, folder: &Path) -> anyhow::Result<PathBuf> {
        let keys = &self.placing.files.keys;
        if let Some(key) = keys.lock().get(folder) {
            return Ok(key.clone());
        }
        let key = path_key(folder)?;
        let mut keys = keys.lock();
        if keys.len() > 1000 {
            keys.clear();
        }
        keys.insert(folder.to_owned(), key.clone());
        Ok(key)
    }

    /// Moves the files of `job`; a failure is told once and tried again later, each time later,
    /// for that file alone.
    async fn move_files(self: &Arc<Self>, job: FileMove) {
        let result = self.try_move_files(&job).await;
        let failures = &self.placing.files.failures;
        let key = job.key();
        let Err(e) = result else {
            failures.lock().remove(&key);
            return;
        };
        let count = {
            let mut all = failures.lock();
            let entry = all.entry(key).or_insert((Instant::now(), 0));
            entry.1 += 1;
            entry.0 = Instant::now() + move_retry_delay(entry.1);
            entry.1
        };
        let seed = self.seed(&job.hash).ok();
        let name = seed.as_ref().map_or("", |s| s.shown_name());
        let text = format!(
            "Could not move finished files of \"{name}\" to {}: {e:#}. They stay in {}",
            job.to.display(),
            job.from.display()
        );
        if count == 1 {
            tracing::warn!("{text}");
            self.event(
                EventKind::TorrentError,
                seed.as_ref(),
                &format!("Could not move finished files to {}: {e:#}", job.to.display()),
            );
            self.publish();
        } else {
            tracing::debug!("{text} (try {count})");
        }
    }

    pub(super) async fn try_move_files(self: &Arc<Self>, job: &FileMove) -> anyhow::Result<()> {
        let hash = job.hash.as_str();
        // What the move before left is done first, else nothing moves.
        self.settle_leftover(hash, true).await?;
        let _in_flight = self.moves_in_flight.read().await;
        let (seed, meta, layout) = {
            let _guard = self.op_lock.lock().await;
            let Ok(seed) = self.seed(hash) else {
                return Ok(());
            };
            // Things changed since it was chosen (another move took the download, the files
            // went elsewhere, the program stops): nothing to do now, and nothing wrong.
            if self.shutdown.is_cancelled()
                || seed.kind != Kind::Intake
                || job.files.iter().any(|&i| seed.file_folder(i) != job.from)
                || self.moving.lock().contains_key(hash)
                || self.held_moves.lock().contains_key(hash)
            {
                return Ok(());
            }
            let meta = self.metainfo(hash)?;
            if let Some(handle) = torrent_handle(self.session(Kind::Intake).as_ref(), hash) {
                // Finished meanwhile (the move of the whole download takes it), or a file is
                // written again after a check: not now.
                let stats = handle.stats();
                let incomplete = meta.files.iter().any(|f| {
                    job.files.contains(&f.index)
                        && stats.file_progress.get(f.index).is_none_or(|&have| have < f.length)
                });
                if stats.finished || incomplete {
                    return Ok(());
                }
            }
            let part = paths::only_files(&meta, &job.files);
            // Not onto Air's files or another download's, not through a link, over nothing.
            self.check_download_paths(&job.to, &part)?;
            for (rel, _) in part.paths() {
                for path in crate::disk::both_names(&job.to.join(rel)) {
                    ensure!(!path.try_exists()?, "{} already exists", path.display());
                }
            }
            let layout = self.layouts.lock().get(hash).cloned();
            // Taken now: no other move, rename, check or removal while the files go.
            self.moving.lock().insert(hash.to_owned(), job.to.clone());
            (seed, meta, layout)
        };
        // By either name: out of its session a file not complete goes by the name it has.
        let mut planned = Vec::new();
        for file in meta.files.iter().filter(|f| job.files.contains(&f.index)) {
            let rel: PathBuf = file.path.iter().collect();
            for name in crate::disk::both_names(&rel) {
                planned.push(Planned {
                    rel: name,
                    from: None,
                    file: Some(file.index),
                });
            }
        }
        let rels: Vec<PathBuf> = planned.iter().map(|p| p.rel.clone()).collect();
        let name = seed.shown_name().to_owned();
        let (data, from, to, files) = (
            self.data_dir.clone(),
            job.from.clone(),
            job.to.clone(),
            job.files.clone(),
        );
        let (id, live) = (hash.to_owned(), layout.clone());
        let moved = tokio::task::spawn_blocking(move || {
            // Nothing is written or moved when this fails.
            let journal = Journal::begin_with(&data, &id, &from, &to, &planned, Some(files))?;
            let copied = journal.transfer_live(live.as_deref(), &name);
            if let (Ok(copies), Some(layout)) = (&copied, &live) {
                // Read from the copies from now on.
                for (index, dst) in copies {
                    layout.moved_to(*index, dst, &to);
                }
            }
            Ok::<_, anyhow::Error>((journal, copied))
        })
        .await;
        let (journal, copied) = match moved {
            Ok(Ok(moved)) => moved,
            Ok(Err(e)) => {
                let _guard = self.op_lock.lock().await;
                self.moving.lock().remove(hash);
                return Err(e);
            }
            Err(e) => {
                let _guard = self.op_lock.lock().await;
                let e = anyhow::Error::new(e).context("File move worker stopped");
                if journal::path_of(&self.data_dir, hash)
                    .try_exists()
                    .unwrap_or(true)
                {
                    // Stopped half way: the manifest settles it at the next start.
                    self.leave_session(hash, layout.is_some()).await;
                    let text = format!("{e:#}");
                    self.hold_move(hash, e);
                    self.publish();
                    bail!(text);
                }
                self.moving.lock().remove(hash);
                return Err(e);
            }
        };
        let saved = match copied {
            Ok(_) => {
                let _guard = self.op_lock.lock().await;
                // The commit point: the list has the files in their new folder.
                self.edit_seed(hash, |s| s.put_files(&job.files, &job.to))
            }
            Err(e) => Err(e),
        };
        let after = match saved {
            Ok(after) => after,
            Err(e) => return self.undo_file_move(job, journal, layout, e).await,
        };
        // The folder it came from goes once empty, when nothing of the download is to be in it.
        let multi_file = crate::adding::own_folder(seed.layout, &meta);
        let root_too = multi_file
            && after.folder != job.from
            && after.split.as_ref().is_none_or(|s| s.folder != job.from);
        let from = job.from.clone();
        let cleared = tokio::task::spawn_blocking(move || {
            let cleared = if journal.drop_originals() {
                journal.clear()
            } else {
                Err(anyhow!("another program has an original open"))
            };
            let listed: Vec<(PathBuf, u64)> = rels.into_iter().map(|rel| (rel, 0)).collect();
            if root_too {
                remove_empty_dirs(&from, &listed, true);
            } else {
                let rels: Vec<PathBuf> = listed.into_iter().map(|(rel, _)| rel).collect();
                crate::disk::remove_empty_parents(&from, &rels);
            }
            cleared
        })
        .await
        .context("File move worker stopped")
        .and_then(|r| r);
        let _guard = self.op_lock.lock().await;
        self.moving.lock().remove(hash);
        if let Err(e) = cleared {
            // Saved: the files are in their place. The rest is done later, before anything else
            // moves this download's files.
            tracing::warn!(
                "\"{}\": the end of a move of its files is done later: {e:#}",
                after.shown_name()
            );
            self.placing
                .files
                .leftovers
                .lock()
                .insert(hash.to_owned(), Instant::now() + LEFTOVER_RETRY);
        }
        tracing::info!(
            "Moved {} finished file(s) of \"{}\" to {}",
            job.files.len(),
            after.shown_name(),
            job.to.display()
        );
        self.back_in_session(hash, &after, layout.is_some()).await;
        Ok(())
    }

    /// A download that was in its session before its files moved is put back when its session
    /// started again meanwhile without it (nothing is attached while files move).
    async fn back_in_session(self: &Arc<Self>, hash: &str, seed: &Seed, was_in: bool) {
        let session = self.session(Kind::Intake);
        if was_in
            && let Some(session) = &session
            && torrent_handle(Some(session), hash).is_none()
        {
            self.attach(session, seed, Vec::new(), false).await;
            if let Err(e) = self.finish_action(Kind::Intake, Some(session)).await {
                tracing::warn!("{e:#}");
            }
        } else {
            self.publish();
        }
    }

    /// A download whose last move of single files left its manifest: settled when there is one.
    pub(in crate::engine) fn note_leftover(&self, hash: &str) {
        if journal::path_of(&self.data_dir, hash)
            .try_exists()
            .unwrap_or(true)
        {
            self.placing
                .files
                .leftovers
                .lock()
                .insert(hash.to_owned(), Instant::now());
        }
    }

    /// Ends what a saved move of this download's files left (`journal::settle_saved`): at once
    /// with `now`, else when it is due. Err while something of it is left: no other move of the
    /// download's files may start meanwhile.
    pub(in crate::engine) async fn settle_leftover(
        self: &Arc<Self>,
        hash: &str,
        now: bool,
    ) -> anyhow::Result<()> {
        let due = match self.placing.files.leftovers.lock().get(hash) {
            None => return Ok(()),
            Some(at) => now || Instant::now() >= *at,
        };
        let busy = || {
            anyhow::Error::new(MoveBusy(
                "The original of a moved file is still open in another program: it goes first"
                    .into(),
            ))
        };
        if !due {
            return Err(busy());
        }
        // One at a time: the worker and the move of the finished download come in the same tick,
        // and a second would find the manifest half gone, or delete the next move's.
        let settling = &self.placing.files.settling;
        if !settling.lock().insert(hash.to_owned()) {
            return Err(busy());
        }
        let _turn = Turn(settling, hash.to_owned());
        let (sh, id) = (self.clone(), hash.to_owned());
        let settled = tokio::task::spawn_blocking(move || journal::settle_saved(&sh, &id))
            .await
            .context("File move worker stopped")
            .and_then(|r| r);
        let mut all = self.placing.files.leftovers.lock();
        match settled {
            Ok(true) => {
                all.remove(hash);
                Ok(())
            }
            Ok(false) => {
                all.insert(hash.to_owned(), Instant::now() + LEFTOVER_RETRY);
                Err(busy())
            }
            Err(e) => {
                all.insert(hash.to_owned(), Instant::now() + LEFTOVER_RETRY);
                Err(e)
            }
        }
    }

    /// Takes a download whose move cannot be settled out of its session, its saved pieces
    /// kept; its layout goes too. Call with `op_lock` held.
    async fn leave_session(&self, hash: &str, live: bool) {
        let session = self.session(Kind::Intake);
        if live
            && let Some(session) = &session
            && let Some(handle) = torrent_handle(Some(session), hash)
            && let Err(e) = session
                .forget_keep_fastresume(TorrentIdOrHash::Hash(handle.info_hash()))
                .await
        {
            tracing::warn!("{e:#}");
        }
        self.telemetry.lock().observed.remove(hash);
        self.layouts.lock().remove(hash);
    }

    /// The files go back where the list has them, through the layout that reads them: the
    /// download keeps running. Only one that cannot be put back leaves its session.
    async fn undo_file_move(
        self: &Arc<Self>,
        job: &FileMove,
        journal: Journal,
        layout: Option<Arc<crate::disk::DiskLayout>>,
        error: anyhow::Error,
    ) -> anyhow::Result<()> {
        let hash = job.hash.as_str();
        let name = self
            .seed(hash)
            .map(|s| s.shown_name().to_owned())
            .unwrap_or_default();
        let live = layout.clone();
        let undone = tokio::task::spawn_blocking(move || {
            journal.undo_live(live.as_deref(), &name)?;
            journal.clear()
        })
        .await
        .context("File recovery worker stopped")
        .and_then(|r| r);
        let _guard = self.op_lock.lock().await;
        let error = match undone {
            Ok(()) => error,
            Err(back) => {
                let error = error.context(format!("The files could not be put back ({back:#})"));
                if journal::path_of(&self.data_dir, hash)
                    .try_exists()
                    .unwrap_or(true)
                {
                    // Nothing may touch either folder until the user decides.
                    self.leave_session(hash, layout.is_some()).await;
                    let text = format!("{error:#}");
                    self.hold_move(hash, error);
                    self.publish();
                    bail!(text);
                }
                // No manifest is left: the files are where the list has them.
                error
            }
        };
        self.moving.lock().remove(hash);
        if let Ok(seed) = self.seed(hash) {
            self.back_in_session(hash, &seed, layout.is_some()).await;
        }
        Err(error)
    }
}

/// The files kept in the download's old folder, to follow it into `home`: when each is complete
/// by its own name. One written again after a check stays where the list has it until it is
/// complete; the download waits for it. Out of its session nothing writes them, and they go by
/// the name they have.
fn follow(
    seed: &Seed,
    split: &crate::store::Split,
    home: PathBuf,
    stats: Option<&librqbit::TorrentStats>,
    layout: Option<&crate::disk::DiskLayout>,
) -> Option<FileMove> {
    let ready = match (stats, layout) {
        (Some(stats), Some(layout)) => {
            let complete: BTreeSet<usize> = layout
                .complete_elsewhere(&stats.file_progress, &home)
                .into_iter()
                .filter(|(_, folder)| *folder == split.folder)
                .map(|(index, _)| index)
                .collect();
            split.files.iter().all(|i| complete.contains(i))
        }
        (Some(_), None) => false,
        (None, _) => true,
    };
    ready.then(|| FileMove {
        hash: seed.info_hash.clone(),
        files: split.files.clone(),
        from: split.folder.clone(),
        to: home,
    })
}
