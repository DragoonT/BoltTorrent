//! qBittorrent 5.3 parity for how a download fetches and stores its data (Intake only):
//! sequential download and first-and-last-pieces-first per torrent; preallocation, the folder
//! for incomplete downloads and the ending of unfinished files as engine settings; renaming files
//! and folders inside a torrent. The file side lives in `crate::disk`.

use std::{
    collections::{BTreeSet, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, ensure};
use librqbit::{Session, TorrentStatsState, file_info::PieceOrder};

use super::{Answer, Engine, Shared, again, endings, off_workers, path_key, paths, rename, torrent_handle};
use crate::{
    disk::{self, DiskLayout},
    preflight::Metainfo,
    store::{Kind, Seed},
};

pub(super) fn piece_order(seed: &Seed) -> PieceOrder {
    PieceOrder {
        sequential: seed.kind == Kind::Intake && seed.sequential,
        first_last: seed.kind == Kind::Intake && seed.first_last_pieces,
    }
}

impl Engine {
    /// Downloads the pieces in the torrent's order (qBittorrent's "Download in sequential
    /// order"). Pieces a player waits for still come first. Intake only; applies at once.
    pub fn set_sequential(&self, hash: &str, on: bool) -> Answer<()> {
        let hash = hash.to_owned();
        self.run(|sh| async move { sh.set_piece_order(&hash, Some(on), None).await })
    }

    /// Fetches the first and last pieces of each file before the others (qBittorrent's
    /// "Download first and last pieces first"). Intake only; applies at once.
    pub fn set_first_last_pieces(&self, hash: &str, on: bool) -> Answer<()> {
        let hash = hash.to_owned();
        self.run(|sh| async move { sh.set_piece_order(&hash, None, Some(on)).await })
    }

    /// Renames a file of a download, or a folder (every file under it), on disk and in the
    /// list: `from` is the path inside the torrent as `files()` gives it, `new_name` the new
    /// last part. Kept across restarts, rechecks and moves. Never for Air.
    pub fn rename_path(&self, hash: &str, from: Vec<String>, new_name: String) -> Answer<()> {
        let hash = hash.to_owned();
        self.run(|sh| async move { sh.rename_path(&hash, from, new_name).await })
    }

    /// Intake's disk options (qBittorrent: Options → Downloads): preallocate wanted files,
    /// keep new downloads in `incomplete_folder` until finished, name unfinished files
    /// `<name>.!qB` (or with another ending, `endings.rs`), and with `move_completed_files` move
    /// each finished file of such a download to its own folder at once. The folder applies to
    /// downloads added from now on; the rest at once. Files moved already stay where they are when that is turned off.
    pub fn set_disk_options(
        &self,
        preallocate: bool,
        incomplete_folder: Option<PathBuf>,
        incomplete_ext: bool,
        move_completed_files: bool,
    ) -> Answer<()> {
        let incomplete_folder = incomplete_folder.filter(|p| !p.as_os_str().is_empty());
        self.run(|sh| async move {
            let folder = incomplete_folder
                .map(|folder| {
                    std::path::absolute(&folder)
                        .with_context(|| format!("{} is not a valid folder path", folder.display()))
                })
                .transpose()?;
            sh.settings_in_turn(|s| {
                s.preallocate = preallocate;
                s.incomplete_folder = folder;
                s.incomplete_ext = incomplete_ext;
                s.move_completed_files = move_completed_files;
                Ok(())
            })
            .await?;
            for layout in sh.layouts.lock().values() {
                layout.set_incomplete_ext(incomplete_ext);
            }
            Ok(())
        })
    }
}

/// Whether a new download starts in the folder for incomplete downloads. Not when the hash
/// check is skipped (qBittorrent: a torrent added as finished uses its save path), nor when
/// the chosen folder already holds some of its files (adding existing data): those are
/// checked and seeded where they are, and no move on completion would meet them there.
/// `content`: where its files would be in the chosen folder, its own folder included.
pub(super) fn starts_incomplete(skip_check: bool, meta: &Metainfo, content: &Path) -> bool {
    if skip_check {
        return false;
    }
    !meta.paths().any(|(rel, _)| {
        disk::names_of(&content.join(rel), &meta.endings)
            .iter()
            .any(|p| std::fs::symlink_metadata(p).is_ok())
    })
}

impl Shared {
    /// For a new download while a folder for incomplete downloads is set (its category's, else
    /// the global one): puts that folder in `folder` and returns the chosen one, where it moves
    /// when finished.
    pub(super) fn incomplete_target(
        &self,
        folder: &mut PathBuf,
        category: Option<&str>,
    ) -> Option<PathBuf> {
        let incomplete =
            crate::category::incomplete_folder(&self.store.lock().settings, category)?;
        if path_key(&incomplete).ok()? == path_key(folder).ok()? {
            return None;
        }
        Some(std::mem::replace(folder, incomplete))
    }

    /// Files newly chosen in a download that is in its own folder download in the folder for
    /// incomplete downloads, when one is set, and come into the download's folder when they
    /// are finished (`Seed::split`). Only those not on the disk in either folder: a file that is
    /// there stays where it is, and the finished ones never move back. Written to the list
    /// before the session can make the files. Returns the files put there. Call with `op_lock`
    /// held.
    pub(super) async fn keep_new_files_apart(
        &self,
        seed: &Seed,
        files: &[usize],
    ) -> anyhow::Result<Option<BTreeSet<usize>>> {
        let incomplete =
            crate::category::incomplete_folder(&self.store.lock().settings, seed.category.as_deref());
        let Some(incomplete) = incomplete else {
            return Ok(None);
        };
        // Still in the folder for incomplete downloads: new files are made there anyway.
        if seed.final_folder.is_some() {
            return Ok(None);
        }
        // Everything was chosen: nothing is new.
        let Some(before) = &seed.only_files else {
            return Ok(None);
        };
        let meta = self.metainfo(&seed.info_hash)?;
        let mut folder = seed.content_in(meta.multi_file, &incomplete);
        if path_key(&folder)? == path_key(&seed.folder)? {
            return Ok(None);
        }
        match &seed.split {
            // More of them: in the same folder, by the name the list has for it.
            Some(split) if path_key(&split.folder)? == path_key(&folder)? => {
                folder = split.folder.clone();
            }
            // Kept apart in another folder (the setting changed): the new ones stay home.
            Some(_) => return Ok(None),
            None => {}
        }
        let mut new = BTreeSet::new();
        for file in meta.files.iter().filter(|f| files.contains(&f.index)) {
            if before.contains(&file.index) || seed.file_folder(file.index) != seed.folder {
                continue;
            }
            let rel: PathBuf = file.path.iter().collect();
            let mut names = disk::names_of(&seed.folder.join(&rel), &seed.endings())
                .into_iter()
                .chain(disk::names_of(&folder.join(&rel), &seed.endings()));
            if !names.any(|p| std::fs::symlink_metadata(p).is_ok()) {
                new.insert(file.index);
            }
        }
        if new.is_empty() {
            return Ok(None);
        }
        // Never where Air or another download has its files, nor through a link.
        if let Err(e) = self.check_download_paths(&folder, &paths::only_files(&meta, &new)) {
            tracing::info!(
                "\"{}\": the new files download in its folder, not in {}: {e:#}",
                seed.shown_name(),
                folder.display()
            );
            return Ok(None);
        }
        self.edit_seed(&seed.info_hash, |s| s.put_files(&new, &folder)).await?;
        // Out of the lock first: `forget_new_files_apart` takes it again.
        let layout = self.layouts.lock().get(&seed.info_hash).cloned();
        if let Some(layout) = layout {
            let list: Vec<usize> = new.iter().copied().collect();
            if let Err(e) = layout.place_new(&list, &folder) {
                // One appeared meanwhile: everything stays as it was.
                self.forget_new_files_apart(&seed.info_hash, &new).await;
                return Err(e);
            }
        }
        tracing::info!(
            "\"{}\": {} new file(s) download in {}",
            seed.shown_name(),
            new.len(),
            folder.display()
        );
        Ok(Some(new))
    }

    /// Takes back `keep_new_files_apart` when the files are not chosen after all. The list and
    /// the layout always agree, whatever fails: a file the session made or opened meanwhile stays
    /// where it is, and is kept there on the list; only the others come home. The layout says
    /// which, and the list in memory follows it at once; it is saved now, or by the next save that
    /// works (`supervise` saves every half minute) when seeds.json cannot be written now.
    pub(super) async fn forget_new_files_apart(&self, hash: &str, new: &BTreeSet<usize>) {
        let Ok(seed) = self.seed(hash) else { return };
        let Some(split) = seed.split.clone() else { return };
        let Ok(meta) = self.metainfo(hash) else { return };
        let home = seed.folder.clone();
        let mut back: BTreeSet<usize> = meta
            .files
            .iter()
            .filter(|f| new.contains(&f.index) && split.files.contains(&f.index))
            .filter(|f| {
                let rel: PathBuf = f.path.iter().collect();
                !disk::names_of(&split.folder.join(rel), &seed.endings())
                    .into_iter()
                    .any(|p| std::fs::symlink_metadata(p).is_ok())
            })
            .map(|f| f.index)
            .collect();
        let layout = self.layouts.lock().get(hash).cloned();
        if let Some(layout) = layout {
            // One by one: one the layout has opened, or that is on the disk now, stays apart.
            // One it never took apart (it refused them all) is at home already.
            back.retain(|&index| match layout.place_new(&[index], &home) {
                Ok(()) => true,
                Err(e) => {
                    tracing::info!("{e:#}: it stays in {}", split.folder.display());
                    false
                }
            });
        }
        if back.is_empty() {
            return;
        }
        {
            let mut store = self.store.lock();
            let Some(seed) = store.find_mut(hash) else { return };
            if let Err(e) = seed.put_files(&back, &home) {
                // Never: they come into the download's own folder.
                tracing::warn!("{e:#}");
                return;
            }
        }
        if let Err(e) = self.save_list().await {
            // Not taken back in memory: the layout has them at home.
            tracing::warn!("{e:#}. The list is saved again later");
        }
    }

    /// The layout a download's storage opens its files with, kept for renames and the ending of
    /// unfinished files.
    pub(super) fn disk_layout(&self, seed: &Seed, meta: &Metainfo) -> Arc<DiskLayout> {
        let (preallocate, ext) = {
            let store = self.store.lock();
            (store.settings.preallocate, store.settings.incomplete_ext)
        };
        let layout = DiskLayout::of_seed(seed, meta, preallocate, ext);
        self.layouts
            .lock()
            .insert(seed.info_hash.clone(), layout.clone());
        layout
    }

    /// Gives every file of the open downloads its name for now, with the ending while unfinished,
    /// and closes the complete ones for writing. Whether the list changed (`endings.rs`).
    pub(super) async fn sync_disk_names(&self, session: Option<&Arc<Session>>) -> bool {
        let Some(session) = session else { return false };
        // One that waits for the user's word keeps every name: a file in it may not be its own.
        let (chosen, waiting) = {
            let store = self.store.lock();
            let waiting: HashSet<String> = store
                .seeds
                .iter()
                .filter(|s| s.found_part.is_some())
                .map(|s| s.info_hash.clone())
                .collect();
            (disk::checked_suffix(Some(&store.settings.incomplete_suffix)).to_owned(), waiting)
        };
        fn not_read(unread: &[u64]) -> impl Fn(usize) -> bool + '_ {
            |index| unread.get(index).is_some_and(|bytes| *bytes > 0)
        }
        // A name a rename left may be another torrent's by now: `mend_left_names` asks.
        let strange_names = |hash: &str, layout: &DiskLayout| match self.names_left(hash) {
            true => layout.strange_names(),
            false => BTreeSet::new(),
        };
        let mut changed = false;
        let mut others: Vec<endings::Candidate> = Vec::new();
        let layouts: Vec<(String, Arc<DiskLayout>)> = self
            .layouts
            .lock()
            .iter()
            .filter(|(h, _)| !waiting.contains(*h))
            .map(|(h, l)| (h.clone(), l.clone()))
            .collect();
        let mut patience = Duration::from_millis(50);
        for (hash, layout) in layouts {
            let Some(handle) = torrent_handle(Some(session), &hash) else {
                continue;
            };
            // Complete ones, most of a long list, are done here: nothing of them has changed.
            let wants_ending = layout.wants_ending(&chosen);
            let have = handle.bytes_in_files();
            // `op_lock` is held here, and the window's numbers wait for it: in a second, then (issue #100).
            // Not asked of one still being checked: the wait would let its check end behind `waiting`.
            if have.is_some() && layout.is_busy(patience) {
                patience = Duration::ZERO;
                continue;
            }
            if !wants_ending && have.is_some_and(|have| layout.in_order(have)) {
                continue;
            }
            // Before the progress: a file with a piece not read yet may be whole, and keeps the
            // name it has until its check has said so (issue #32).
            let unread = handle.unread_files();
            let stats = handle.stats();
            if !matches!(
                stats.state,
                TorrentStatsState::Live | TorrentStatsState::Paused
            ) {
                continue;
            }
            // Its check may have ended after `collect` looked.
            if self.store.lock().find(&hash).is_some_and(|s| again::is_untold(s, &handle, &stats)) {
                continue;
            }
            if wants_ending
                && layout.has_unfinished(&stats.file_progress, stats.finished)
            {
                others.push((hash, layout, stats.file_progress, unread));
                continue;
            }
            let strange = strange_names(&hash, &layout);
            let keep = |index| not_read(&unread)(index) || strange.contains(&index);
            for problem in off_workers(|| layout.sync_names_but(&stats.file_progress, keep)) {
                tracing::debug!("{problem}");
            }
            changed |= self.forget_past_endings(&hash, &layout);
            let complete = layout.to_settle(&stats.file_progress);
            if !complete.is_empty() {
                // Waits for the disk, so not here with `op_lock` held.
                tokio::task::spawn_blocking(move || layout.settle(&complete));
            }
        }
        if !others.is_empty() {
            changed |= self.take_ending(&chosen, &others).await;
            for (hash, layout, progress, unread) in others {
                let strange = strange_names(&hash, &layout);
                let keep = |index| not_read(&unread)(index) || strange.contains(&index);
                for problem in off_workers(|| layout.sync_names_but(&progress, keep)) {
                    tracing::debug!("{problem}");
                }
                changed |= self.forget_past_endings(&hash, &layout);
            }
        }
        self.mend_left_names().await;
        changed
    }

    async fn set_piece_order(
        &self,
        hash: &str,
        sequential: Option<bool>,
        first_last: Option<bool>,
    ) -> anyhow::Result<()> {
        let _guard = self.op_lock.lock().await;
        ensure!(
            self.seed(hash)?.kind == Kind::Intake,
            "Air only seeds, it has no pieces to download"
        );
        let seed = self.edit_seed(hash, |s| {
            if let Some(on) = sequential {
                s.sequential = on;
            }
            if let Some(on) = first_last {
                s.first_last_pieces = on;
            }
            Ok(())
        })
        .await?;
        if let Some(handle) = torrent_handle(self.session(Kind::Intake).as_ref(), hash) {
            handle.set_piece_order(piece_order(&seed));
        }
        self.publish();
        Ok(())
    }

    async fn rename_path(
        &self,
        hash: &str,
        from: Vec<String>,
        new_name: String,
    ) -> anyhow::Result<()> {
        // As `names::plan` takes it.
        let new_name = new_name.trim();
        let _guard = self.op_lock.lock().await;
        let (seed, meta) = self.to_rename(hash).await?;
        let moved = disk::plan_rename(&rename::named(&meta), &from, new_name)?;
        if !self.rename_moved(&seed, &meta, moved).await? {
            return Ok(());
        }
        tracing::info!(
            "Renamed {} in \"{}\" to {new_name}",
            from.join("\\"),
            seed.shown_name()
        );
        Ok(())
    }
}
