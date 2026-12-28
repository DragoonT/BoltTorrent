//! Whether the folders with the parts of files left out are there and can be used, and what follows when one is not: what
//! the window says, the pieces that are read again, the parts that go among the torrent's files.

use super::*;

impl Shared {
    /// The files of `seed` that cannot be written now, the folder of their parts being away.
    /// Remembers what was seen, so that a change of it is seen too.
    pub(in crate::engine) fn no_place_for(&self, seed: &Seed) -> Vec<usize> {
        let Some(parts) = seed.parts.as_ref().filter(|p| !p.files.is_empty()) else {
            return Vec::new();
        };
        let is_here = parts.folder.is_dir() && !is_name_taken(&parts.folder);
        // Beside the downloads the folder may be there for the parts of others alone.
        let (key, there) = match is_beside(&parts.folder) {
            true => (parts.folder.join(&seed.info_hash), parts.folder.join(&seed.info_hash).is_dir()),
            false => (parts.folder.clone(), is_here),
        };
        self.parts.here.lock().entry(key).or_insert(there);
        // Beside the download it is made with the first part: it is only missing when something else has its name,
        // or when the download is elsewhere by now.
        let is_to_come = || {
            let base = parts.folder.parent().filter(|_| is_beside(&parts.folder) && !is_name_taken(&parts.folder));
            base.is_some_and(|base| seed.folder.starts_with(base))
        };
        if is_here {
            return Vec::new();
        }
        if is_to_come() {
            // Somebody deleted it, or it is a record from elsewhere. Not where a drive is away: that is no place of ours.
            let is_mounted = seed.drive.as_deref().is_none_or(crate::disk::is_mounted);
            if is_mounted
                && parts.folder.parent().is_some_and(Path::is_dir)
                && let Err(e) = make_parts_folder(&parts.folder)
            {
                tracing::debug!("{e:#}");
            }
            return Vec::new();
        }
        parts.files.keys().copied().collect()
    }

    pub(in crate::engine) fn parts_gone(&self) -> Option<PartsGone> {
        self.parts.gone.lock().clone()
    }

    /// Whether the folders in use are there, what changed for their downloads, and what the window
    /// says of one that is not.
    pub(super) async fn watch_folders(&self, used: &HashMap<PathBuf, Vec<String>>, looks_beside: bool) {
        let folders: Vec<PathBuf> = used.keys().filter(|f| looks_beside || !is_beside(f)).cloned().collect();
        // Beside the downloads, the torrents that have a folder of their own in it.
        let of: HashMap<PathBuf, Vec<String>> =
            folders.iter().filter(|f| is_beside(f)).map(|f| (f.clone(), used[f].clone())).collect();
        let look = move || {
            let theirs = |f: &PathBuf| {
                let hashes = of.get(f).into_iter().flatten();
                hashes.filter(|hash| f.join(hash).is_dir()).cloned().collect::<HashSet<_>>()
            };
            folders.into_iter().map(|f| (f.is_dir(), theirs(&f), f)).collect::<Vec<_>>()
        };
        let Ok(now) = tokio::task::spawn_blocking(look).await else { return };
        let mut gone: Option<(PathBuf, usize)> = None;
        let mut emptied: Vec<String> = Vec::new();
        {
            let mut here = self.parts.here.lock();
            here.retain(|at, _| {
                let of_torrent = || used.get(at.parent()?)?.iter().find(|hash| at.ends_with(hash));
                used.contains_key(at) || of_torrent().is_some()
            });
            for (is_here, theirs, folder) in now {
                if is_beside(&folder) {
                    // The one of a torrent comes with its first part and goes with its last one: nobody is told. But when
                    // somebody deleted it, the pieces it had a part of are to be downloaded again. The one around it may
                    // be there anew by then, for a neighbour.
                    for hash in &used[&folder] {
                        let is_there = theirs.contains(hash);
                        if here.insert(folder.join(hash), is_there) == Some(true) && !is_there {
                            emptied.push(hash.clone());
                        }
                    }
                    continue;
                }
                if here.insert(folder.clone(), is_here).is_some_and(|was| was != is_here) {
                    self.parts.again.lock().extend(used[&folder].iter().cloned());
                }
                // One message for all of it: of two folders the one more downloads need.
                let count = used[&folder].len();
                if !is_here && gone.as_ref().is_none_or(|(_, most)| count > *most) {
                    gone = Some((folder, count));
                }
            }
        }
        for hash in emptied {
            if self.has_shared_pieces(&hash).await {
                self.parts.again.lock().insert(hash);
            }
        }
        let known = self.parts_gone();
        let Some((folder, count)) = gone else {
            *self.parts.gone.lock() = None;
            return;
        };
        if known.is_some_and(|k| k.folder == folder && k.torrents as usize == count) {
            return;
        }
        let seeds: Vec<Seed> = used[&folder].iter().filter_map(|h| self.seed(h).ok()).collect();
        let pieces = tokio::task::spawn_blocking(move || seeds.iter().map(pieces_apart).sum::<u32>());
        let pieces = pieces.await.unwrap_or(0);
        let torrents = u32::try_from(count).unwrap_or(u32::MAX);
        tracing::warn!(
            "The folder for parts of files left out is not there: {}. {torrents} downloads, {pieces} pieces",
            folder.display()
        );
        *self.parts.gone.lock() = Some(PartsGone { folder, torrents, pieces });
    }

    /// It has a piece with a part in the folder for them, as far as its session knows.
    pub(super) async fn has_shared_pieces(&self, hash: &str) -> bool {
        let handle = torrent_handle(self.session(Kind::Intake).as_ref(), hash);
        let (Some(handle), Ok(seed)) = (handle, self.seed(hash)) else { return false };
        let Ok((have, _)) = handle.have_pieces() else { return false };
        let look = move || {
            let layout = TorrentLayout::of(read_seed_metainfo(&seed).ok()?.0, seed.name_rules()).ok()?;
            let mut pieces = kept_apart(&seed).flat_map(|(index, _)| shared_pieces(&layout, index));
            Some(pieces.any(|p| has(&have, p)))
        };
        tokio::task::spawn_blocking(look).await.ok().flatten().unwrap_or(false)
    }

    /// The downloads whose parts cannot be in the folder beside them: something else has its name, or a download
    /// stopped and the folder cannot be written. A full disk is not that.
    pub(super) async fn cannot_be_beside(&self, used: &HashMap<PathBuf, Vec<String>>, looks: bool) -> Vec<String> {
        let session = self.session(Kind::Intake);
        let stopped = |hash: &String| {
            let handle = torrent_handle(session.as_ref(), hash);
            handle.is_some_and(|h| matches!(h.stats().state, TorrentStatsState::Error))
        };
        let beside: Vec<(PathBuf, Vec<String>, bool)> = used
            .iter()
            .filter(|(folder, _)| is_beside(folder))
            .map(|(folder, hashes)| (folder.clone(), hashes.clone(), hashes.iter().any(stopped)))
            .filter(|(_, _, any_stopped)| looks || *any_stopped)
            .collect();
        if beside.is_empty() {
            return Vec::new();
        }
        let look = move || {
            let cannot = |(folder, _, any_stopped): &(PathBuf, Vec<String>, bool)| {
                is_name_taken(folder) || *any_stopped && make_parts_folder(folder).is_err()
            };
            beside.into_iter().filter(cannot).flat_map(|(_, hashes, _)| hashes).collect::<Vec<_>>()
        };
        let mut hashes = tokio::task::spawn_blocking(look).await.unwrap_or_default();
        hashes.retain(|hash| !self.parts.refused.lock().contains_key(hash));
        hashes
    }

    /// The parts of its files left out are among its files from now on, as without a folder for them. What the
    /// folder has of them goes along when it can be read.
    pub(super) async fn leave_beside(&self, hash: &str) {
        let _guard = self.op_lock.lock().await;
        let Ok(seed) = self.seed(hash) else { return };
        let Some(parts) = seed.parts.clone().filter(|p| !p.files.is_empty()) else { return };
        if self.ensure_not_moving(hash).is_err()
            || self.ensure_drop_over(hash).is_err()
            || self.ensure_no_leftover(hash).is_err()
            || self.held_moves.lock().contains_key(hash)
        {
            return;
        }
        let working = self.works.begin(What::MoveParts, hash, None, None);
        working.pace().goes(&parts.folder, &seed.folder);
        match self.out_of_parts(hash, &parts.files.keys().copied().collect()).await {
            Ok(()) => {
                tracing::warn!(
                    "\"{}\": {} cannot be used, so the parts of its files left out are among its files",
                    seed.shown_name(),
                    parts.folder.display()
                );
                self.seed_errors.lock().remove(hash);
                self.back_to_session(hash).await;
            }
            Err(e) => self.parts_stay(hash, parts.folder, &e),
        }
    }

    /// The download leaves its session and comes back, so that its storage finds the parts, or does
    /// without them. False: not now.
    pub(super) async fn attach_anew(&self, hash: &str) -> bool {
        let _guard = self.op_lock.lock().await;
        let Ok(session) = self.require_session(Kind::Intake) else { return false };
        let Some(handle) = torrent_handle(Some(&session), hash) else {
            // Off the list, or on its way in: it looks for itself.
            return true;
        };
        if self.ensure_not_moving(hash).is_err() || handle.is_checking() {
            return false;
        }
        if let Err(e) = self.take_out(&session, &handle).await {
            tracing::warn!("{e:#}");
            return false;
        }
        self.back_to_session(hash).await;
        true
    }
}

/// How many pieces of a download chosen files share with files whose parts are kept apart. The
/// sizes and the list of chosen files say it: nothing on the disk is asked but the .torrent.
fn pieces_apart(seed: &Seed) -> u32 {
    let (Some(parts), Ok((bytes, _))) = (&seed.parts, read_seed_metainfo(seed)) else {
        return 0;
    };
    let Ok(layout) = TorrentLayout::of(bytes, seed.name_rules()) else { return 0 };
    let chosen = |index: usize| seed.only_files.as_ref().is_none_or(|c| c.contains(&index));
    let pieces: BTreeSet<u32> = parts
        .files
        .keys()
        .flat_map(|index| shared_pieces(&layout, *index))
        .filter(|p| layout.files_of_piece(*p).any(chosen))
        .collect();
    u32::try_from(pieces.len()).unwrap_or(u32::MAX)
}
