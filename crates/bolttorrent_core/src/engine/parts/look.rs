//! Whether the folders with the parts of files left out are there and can be used, and what follows when one is not: what
//! the window says, the pieces that are read again, the parts that go among the torrent's files.

use super::*;

/// How long the answer of a drive is waited for. One that is asleep takes seconds; a share whose server is gone, minutes.
const ANSWER: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 15 });

/// Drives that are being asked, by their roots. One that has not answered yet is not asked anew.
pub(super) type Asked = Mutex<HashSet<PathBuf>>;

/// Its root is noted as asked for as long as this is held, however the asking ends.
struct Asking(Arc<Asked>, PathBuf);

impl Drop for Asking {
    fn drop(&mut self) {
        self.0.lock().remove(&self.1);
    }
}

/// Drives that do not answer before this is let go, for a test.
#[cfg(test)]
pub(super) static SILENT: Mutex<Vec<(PathBuf, Arc<Mutex<()>>)>> = Mutex::new(Vec::new());

impl Shared {
    /// Asks `ask` of each folder, the drives side by side. The answers that come in time.
    pub(super) async fn ask_drives<T: Send + 'static>(
        &self,
        folders: impl IntoIterator<Item = PathBuf>,
        ask: impl Fn(&Path) -> T + Send + Sync + 'static,
    ) -> Vec<(PathBuf, T)> {
        let mut drives: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
        for folder in folders {
            drives.entry(crate::disk::volume_root(&folder)).or_default().push(folder);
        }
        let ask = Arc::new(ask);
        let looks = drives.into_iter().filter_map(|(root, folders)| {
            if !self.parts.asked.lock().insert(root.clone()) {
                return None;
            }
            let (asking, ask) = (Asking(self.parts.asked.clone(), root), ask.clone());
            let look = tokio::task::spawn_blocking(move || {
                #[cfg(test)]
                {
                    let wait = SILENT.lock().iter().find(|(d, _)| *d == asking.1).map(|(_, wait)| wait.clone());
                    let _answers = wait.as_ref().map(|wait| wait.lock());
                }
                let answers = folders.into_iter().map(|f| (ask(&f), f)).map(|(t, f)| (f, t)).collect::<Vec<_>>();
                drop(asking);
                answers
            });
            Some(async move { tokio::time::timeout(ANSWER, look).await.ok().and_then(Result::ok).unwrap_or_default() })
        });
        futures::future::join_all(looks.collect::<Vec<_>>()).await.into_iter().flatten().collect()
    }

    /// The drive of the folder has not answered: nothing that waits for it is begun.
    pub(super) fn is_silent(&self, folder: &Path) -> bool {
        self.parts.asked.lock().contains(&crate::disk::volume_root(folder))
    }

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
        let ask = move |f: &Path| {
            let hashes = of.get(f).into_iter().flatten();
            (f.is_dir(), hashes.filter(|hash| f.join(hash).is_dir()).cloned().collect::<HashSet<_>>())
        };
        let now = self.ask_drives(folders, ask).await;
        let known = self.parts_gone();
        let mut gone: Option<(PathBuf, usize)> = None;
        let mut emptied: Vec<String> = Vec::new();
        {
            let mut here = self.parts.here.lock();
            here.retain(|at, _| {
                let of_torrent = || used.get(at.parent()?)?.iter().find(|hash| at.ends_with(hash));
                used.contains_key(at) || of_torrent().is_some()
            });
            // What was said of a folder whose drive says nothing now stands.
            let is_silent = |k: &PartsGone| !now.iter().any(|(f, _)| *f == k.folder);
            if let Some(k) = known.as_ref().filter(|k| used.contains_key(&k.folder) && is_silent(k)) {
                gone = Some((k.folder.clone(), used[&k.folder].len()));
            }
            for (folder, (is_here, theirs)) in now {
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

    /// The downloads whose parts cannot be in the folder beside them: something else has its name, or one
    /// stopped and the folder cannot be written. A full disk is not that. The folder is tried once for each error.
    pub(super) async fn cannot_be_beside(&self, used: &HashMap<PathBuf, Vec<String>>, looks: bool) -> Vec<String> {
        let session = self.session(Kind::Intake);
        let is_stopped = |hash: &&String| {
            let handle = torrent_handle(session.as_ref(), hash);
            handle.is_some_and(|h| matches!(h.stats().state, TorrentStatsState::Error))
        };
        let beside = used.iter().filter(|(folder, _)| is_beside(folder));
        let stopped: HashSet<String> = beside.clone().flat_map(|(_, hashes)| hashes).filter(is_stopped).cloned().collect();
        let anew: HashMap<PathBuf, Vec<String>> = {
            let mut tried = self.parts.tried.lock();
            tried.retain(|hash| stopped.contains(hash));
            let is_anew = |hash: &&String| stopped.contains(*hash) && !tried.contains(*hash);
            let anew = beside.clone().map(|(f, hashes)| (f.clone(), hashes.iter().filter(is_anew).cloned().collect()));
            anew.filter(|(_, hashes): &(_, Vec<_>)| !hashes.is_empty()).collect()
        };
        let folders: Vec<PathBuf> = beside.map(|(f, _)| f).filter(|f| looks || anew.contains_key(*f)).cloned().collect();
        let to_try: HashSet<PathBuf> = anew.keys().cloned().collect();
        let ask = move |f: &Path| {
            let is_taken = is_name_taken(f);
            (is_taken, !is_taken && to_try.contains(f) && make_parts_folder(f).is_err())
        };
        let mut hashes = Vec::new();
        for (folder, (is_taken, is_unfit)) in self.ask_drives(folders, ask).await {
            let anew = anew.get(&folder).cloned().unwrap_or_default();
            self.parts.tried.lock().extend(anew.iter().cloned());
            if is_taken {
                hashes.extend(used[&folder].iter().cloned());
            } else if is_unfit {
                hashes.extend(anew);
            }
        }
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
