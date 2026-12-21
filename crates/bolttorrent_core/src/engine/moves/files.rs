//! Finished files of a download that still downloads go to its own folder one by one
//! (`EngineSettings::move_completed_files`): from the folder for incomplete downloads into the
//! folder it moves to when finished, or the newly chosen files kept in the folder for incomplete
//! downloads back into the download's folder (`Seed::split`). Files already in the download's own
//! folder follow it when that folder changes (a category, automatic mode), whatever the option.
//!
//! The download goes on meanwhile: a file is renamed by the layout that reads it, or copied to
//! another drive and read from the copy once that is whole. One move at a time, by one worker,
//! with a manifest of a move of single files (`journal.rs`), saved when the list has the files in
//! the new folder. A copy keeps its original until then.
use super::*;
use journal::{Journal, Planned};

/// The files of one download to move now, all from one folder to another.
pub(in crate::engine) struct FileMove {
    pub(super) hash: String,
    pub(super) files: BTreeSet<usize>,
    pub(super) from: PathBuf,
    pub(super) to: PathBuf,
}

/// The worker that moves single files, and each download's failed moves: (when it is tried
/// again, failures so far). Kept for this run only.
#[derive(Default)]
pub(in crate::engine) struct FileMoves {
    worker: AtomicBool,
    failures: Mutex<HashMap<String, (Instant, u32)>>,
}

impl Shared {
    /// Starts the worker that moves finished files one by one, when a file is due to move.
    /// Called every tick, with `op_lock` held.
    pub(in crate::engine) fn start_file_moves(self: &Arc<Self>) {
        let moves = &self.placing.files;
        if self.moves_held.load(Ordering::SeqCst)
            || self.shutdown.is_cancelled()
            || moves.worker.load(Ordering::SeqCst)
        {
            return;
        }
        let Some(first) = self.next_file_move() else {
            return;
        };
        if moves.worker.swap(true, Ordering::SeqCst) {
            return;
        }
        let sh = self.clone();
        tokio::spawn(async move {
            let _flag = WorkerFlag(&sh.placing.files.worker);
            let mut next = Some(first);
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

    /// The next files due to move, of any download. Call with `op_lock` held.
    pub(super) fn next_file_move(&self) -> Option<FileMove> {
        let session = self.session(Kind::Intake);
        let (one_by_one, seeds) = {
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
            (one_by_one, seeds)
        };
        let now = Instant::now();
        for seed in seeds {
            let hash = &seed.info_hash;
            if self.moving.lock().contains_key(hash)
                || self.held_moves.lock().contains_key(hash)
                || self
                    .placing
                    .files
                    .failures
                    .lock()
                    .get(hash)
                    .is_some_and(|(next, _)| now < *next)
            {
                continue;
            }
            match self.file_move_of(&seed, session.as_ref(), one_by_one) {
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
    ) -> anyhow::Result<Option<FileMove>> {
        let meta = self.metainfo(&seed.info_hash)?;
        // Where its files belong: the folder it moves to when finished, or its own.
        let home = match &seed.final_folder {
            Some(base) => {
                crate::adding::content_folder(seed.layout.unwrap_or_default(), &meta, base)
            }
            None => seed.folder.clone(),
        };
        let home_key = path_key(&home)?;
        if seed.final_folder.is_some() && home_key == path_key(&seed.folder)? {
            return Ok(None);
        }
        let mut to = home;
        if let (Some(split), Some(_)) = (&seed.split, &seed.final_folder) {
            if path_key(&split.folder)? != home_key {
                // Its folder changed: the files there already follow it, all together.
                return Ok(Some(FileMove {
                    hash: seed.info_hash.clone(),
                    files: split.files.clone(),
                    from: split.folder.clone(),
                    to,
                }));
            }
            // By the name the list has for it.
            to = split.folder.clone();
        }
        if !one_by_one {
            return Ok(None);
        }
        // Complete and checked: as the download in its session has it now.
        let Some(handle) = torrent_handle(session, &seed.info_hash) else {
            return Ok(None);
        };
        let stats = handle.stats();
        if !matches!(
            stats.state,
            TorrentStatsState::Live | TorrentStatsState::Paused
        ) {
            return Ok(None);
        }
        let Some(layout) = self.layouts.lock().get(&seed.info_hash).cloned() else {
            return Ok(None);
        };
        for (index, folder) in layout.complete_elsewhere(&stats.file_progress, &to) {
            // Where the list has it too, and truly another folder.
            if folder != seed.file_folder(index) || path_key(&folder)? == home_key {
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

    /// Moves the files of `job`; a failure is told once and tried again later, each time later.
    async fn move_files(self: &Arc<Self>, job: FileMove) {
        let result = self.try_move_files(&job).await;
        let failures = &self.placing.files.failures;
        let Err(e) = result else {
            failures.lock().remove(&job.hash);
            return;
        };
        let count = {
            let mut all = failures.lock();
            let entry = all.entry(job.hash.clone()).or_insert((Instant::now(), 0));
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
        let _in_flight = self.moves_in_flight.read().await;
        let hash = job.hash.as_str();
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
        let planned: Vec<Planned> = meta
            .files
            .iter()
            .filter(|f| job.files.contains(&f.index))
            .map(|f| Planned {
                rel: f.path.iter().collect(),
                from: None,
                file: Some(f.index),
            })
            .collect();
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
        .await
        .context("File move worker stopped")
        .and_then(|r| r);
        let (journal, copied) = match moved {
            Ok(moved) => moved,
            Err(e) => {
                let _guard = self.op_lock.lock().await;
                if journal::path_of(&self.data_dir, hash)
                    .try_exists()
                    .unwrap_or(true)
                {
                    // The worker stopped half way: the manifest settles it at the next start.
                    self.leave_session(hash, layout.is_some()).await;
                    let text = format!("{e:#}");
                    self.hold_move(hash, e);
                    self.publish();
                    bail!(text);
                }
                // Nothing was moved: the manifest could not even be written.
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
            Err(e) => return self.undo_file_move(job, journal, layout.is_some(), e).await,
        };
        // The folder it came from goes once empty, when nothing of the download is to be in it.
        let multi_file = crate::adding::own_folder(seed.layout, &meta);
        let root_too = multi_file
            && after.folder != job.from
            && after.split.as_ref().is_none_or(|s| s.folder != job.from);
        let from = job.from.clone();
        let cleared = tokio::task::spawn_blocking(move || {
            journal.drop_originals();
            let cleared = journal.clear();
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
        if let Err(e) = cleared {
            // The list is saved: the next start finds nothing left to do but the manifest.
            tracing::warn!("The record of a finished move stays: {e:#}");
        }
        let _guard = self.op_lock.lock().await;
        self.moving.lock().remove(hash);
        tracing::info!(
            "Moved {} finished file(s) of \"{}\" to {}",
            job.files.len(),
            after.shown_name(),
            job.to.display()
        );
        let session = self.session(Kind::Intake);
        if let Some(session) = &session
            && torrent_handle(Some(session), hash).is_none()
        {
            // Its session started again meanwhile, without it.
            self.attach(session, &after, Vec::new(), false).await;
            if let Err(e) = self.finish_action(Kind::Intake, Some(session)).await {
                tracing::warn!("{e:#}");
            }
        } else {
            self.publish();
        }
        Ok(())
    }

    /// Takes a download whose files are being put back out of its session, its saved pieces kept;
    /// its layout goes too. Call with `op_lock` held.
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

    /// The files go back where the list has them. The download leaves its session for that:
    /// nothing reads the files while they are renamed back, and it opens them anew afterwards.
    async fn undo_file_move(
        self: &Arc<Self>,
        job: &FileMove,
        journal: Journal,
        live: bool,
        error: anyhow::Error,
    ) -> anyhow::Result<()> {
        let hash = job.hash.as_str();
        {
            let _guard = self.op_lock.lock().await;
            self.leave_session(hash, live).await;
        }
        let name = self
            .seed(hash)
            .map(|s| s.shown_name().to_owned())
            .unwrap_or_default();
        let undone = tokio::task::spawn_blocking(move || {
            journal.undo(&name)?;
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
        let session = self.session(Kind::Intake);
        if let (Some(session), Ok(seed)) = (&session, self.seed(hash)) {
            self.attach(session, &seed, Vec::new(), false).await;
        }
        if let Err(e) = self.finish_action(Kind::Intake, session.as_ref()).await {
            tracing::warn!("{e:#}");
        }
        Err(error)
    }
}
