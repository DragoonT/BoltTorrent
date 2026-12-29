//! Whether the folders with the parts of files left out are there and can be used, and what follows when one is not: what
//! the window says, the pieces that are read again, the parts that go among the torrent's files.

use super::*;

/// How long the answer of a drive is waited for. One that is asleep takes seconds; a share whose server is gone, minutes.
const ANSWER: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 15 });

/// What a look is about (`Shared::ask_drives`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Ask {
    /// Whether the folder for all downloads is there.
    Own,
    /// Whether the folders in use are there (`watch_folders`).
    Folders,
    /// Whether parts can be beside the downloads (`cannot_be_beside`).
    Beside,
}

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
    /// Asks `ask` of each folder, the drives side by side. The answers that come in time: the next look of this kind
    /// begins with the rest.
    pub(super) async fn ask_drives<T: Send + 'static>(
        &self,
        about: Ask,
        folders: impl IntoIterator<Item = PathBuf>,
        ask: impl Fn(&Path) -> T + Send + Sync + 'static,
    ) -> Vec<(PathBuf, T)> {
        // Those behind that this look is not about keep their turn (`parts_round` drops the ones out of use).
        let (folders, mut behind) = {
            let mut new: HashSet<PathBuf> = folders.into_iter().collect();
            let behind = self.parts.behind.lock().remove(&about).unwrap_or_default();
            let (first, later): (Vec<_>, Vec<_>) = behind.into_iter().partition(|folder| new.remove(folder));
            (first.into_iter().chain(new).collect::<Vec<_>>(), later)
        };
        let mut drives: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
        for folder in &folders {
            drives.entry(crate::disk::volume_root(folder)).or_default().push(folder.clone());
        }
        let answers: Arc<Mutex<Vec<(PathBuf, T)>>> = Arc::default();
        let ask = Arc::new(ask);
        let looks = drives.into_iter().filter_map(|(root, folders)| {
            if !self.parts.asked.lock().insert(root.clone()) {
                return None;
            }
            let (asking, ask, answers) = (Asking(self.parts.asked.clone(), root), ask.clone(), answers.clone());
            let look = tokio::task::spawn_blocking(move || {
                #[cfg(test)]
                {
                    let wait = SILENT.lock().iter().find(|(d, _)| *d == asking.1).map(|(_, wait)| wait.clone());
                    let _answers = wait.as_ref().map(|wait| wait.lock());
                }
                // A drive that is slow and answers stops by itself, a little before nobody listens any more.
                let began = Instant::now();
                for folder in folders {
                    if began.elapsed() > ANSWER.mul_f32(0.8) {
                        break;
                    }
                    let answer = ask(&folder);
                    answers.lock().push((folder, answer));
                }
                drop(asking);
            });
            Some(tokio::time::timeout(ANSWER, look))
        });
        futures::future::join_all(looks.collect::<Vec<_>>()).await;
        let answers = std::mem::take(&mut *answers.lock());
        let known: HashSet<&PathBuf> = answers.iter().map(|(folder, _)| folder).collect();
        behind.extend(folders.into_iter().filter(|folder| !known.contains(folder)));
        if !behind.is_empty() {
            self.parts.behind.lock().insert(about, behind);
        }
        answers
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
        let is_to_come = || is_beside(&parts.folder) && !is_name_taken(&parts.folder) && !is_stray(seed);
        if is_here {
            return Vec::new();
        }
        if is_to_come() {
            // Somebody deleted it, or it is a record from elsewhere. Not where a drive is away: that is no place of ours.
            if standing_of(&parts.folder, drive_of_parts(seed).as_deref(), || has_files(seed)) != Standing::Away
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

    /// The drives of the folders beside the downloads that can go.
    fn drives_of<'a>(&self, folders: impl IntoIterator<Item = &'a PathBuf>) -> HashMap<PathBuf, PathBuf> {
        let folders: HashSet<&PathBuf> = folders.into_iter().collect();
        let store = self.store.lock();
        let of = |s: &Seed| Some((s.parts.as_ref().filter(|p| folders.contains(&p.folder))?.folder.clone(), drive_of_parts(s)?));
        store.seeds.iter().filter_map(of).collect()
    }

    /// Whether the folders in use are there, what changed for their downloads, and what the window
    /// says of one that is not.
    pub(super) async fn watch_folders(&self, used: &HashMap<PathBuf, Vec<String>>, looks_beside: bool) {
        let folders: Vec<PathBuf> = used.keys().filter(|f| looks_beside || !is_beside(f)).cloned().collect();
        // Beside the downloads, the torrents that have a folder of their own in it.
        let of: HashMap<PathBuf, Vec<String>> =
            folders.iter().filter(|f| is_beside(f)).map(|f| (f.clone(), used[f].clone())).collect();
        let drives = self.drives_of(of.keys());
        let ask = move |f: &Path| {
            let hashes = of.get(f).into_iter().flatten();
            let theirs = hashes.filter(|hash| f.join(hash).is_dir()).cloned().collect::<HashSet<_>>();
            let place = match is_beside(f) {
                true => standing_of(f, drives.get(f).map(PathBuf::as_path), || !theirs.is_empty()),
                false => Standing::Here,
            };
            // A link that leads nowhere is in the way of all of them.
            (f.is_dir(), theirs, place, is_name_taken(f))
        };
        let now = self.ask_drives(Ask::Folders, folders, ask).await;
        let known = self.parts_gone();
        // What was said of a folder that was not asked now, or whose drive says nothing, stands.
        let is_open = |k: &PartsGone| used.contains_key(&k.folder) && !now.iter().any(|(f, _)| *f == k.folder);
        let stands = known.clone().filter(is_open);
        let most_said = stands.as_ref().map_or(0, |k| k.torrents as usize);
        let mut gone: Option<(PathBuf, Vec<String>)> = None;
        let mut emptied: Vec<String> = Vec::new();
        {
            let mut here = self.parts.here.lock();
            here.retain(|at, _| {
                let of_torrent = || used.get(at.parent()?)?.iter().find(|hash| at.ends_with(hash));
                used.contains_key(at) || of_torrent().is_some()
            });
            // One message for all of it: of two folders the one more downloads need.
            let mut say = |folder: PathBuf, hashes: Vec<String>| {
                if hashes.len() > gone.as_ref().map_or(most_said, |(_, most)| most.len()) {
                    gone = Some((folder, hashes));
                }
            };
            for (folder, (is_here, theirs, place, is_in_the_way)) in now {
                let is_stray = |hash: &String| self.seed(hash).is_ok_and(|s| is_stray(&s));
                if is_beside(&folder) && place == Standing::Away {
                    // The drive of the downloads themselves is away, and they wait for it. Those that are elsewhere by now
                    // run without the pieces that have a part here.
                    let told: Vec<String> =
                        used[&folder].iter().filter(|h| is_in_the_way || is_stray(h)).cloned().collect();
                    for hash in &told {
                        if here.insert(folder.join(hash), false) == Some(true) {
                            self.parts.again.lock().insert(hash.clone());
                        }
                    }
                    if !told.is_empty() {
                        say(folder, told);
                    }
                    continue;
                }
                if is_beside(&folder) {
                    // The one of a torrent comes with its first part and goes with its last one: nobody is told. But when
                    // somebody deleted it, the pieces it had a part of are to be downloaded again. The one around it may
                    // be there anew by then, for a neighbour.
                    for hash in &used[&folder] {
                        let is_there = theirs.contains(hash);
                        match here.insert(folder.join(hash), is_there) {
                            Some(true) if !is_there => emptied.push(hash.clone()),
                            // Its drive is back.
                            Some(false) if is_there && is_stray(hash) => {
                                self.parts.again.lock().insert(hash.clone());
                                if !self.parts.refused.lock().contains_key(hash) {
                                    self.parts_due(hash);
                                }
                            }
                            _ => {}
                        }
                    }
                    continue;
                }
                if here.insert(folder.clone(), is_here).is_some_and(|was| was != is_here) {
                    self.parts.again.lock().extend(used[&folder].iter().cloned());
                }
                if !is_here {
                    let hashes = used[&folder].clone();
                    say(folder, hashes);
                }
            }
        }
        for hash in emptied {
            if self.has_shared_pieces(&hash).await {
                self.parts.again.lock().insert(hash);
            }
        }
        let Some((folder, hashes)) = gone else {
            *self.parts.gone.lock() = stands;
            return;
        };
        let count = hashes.len();
        if known.is_some_and(|k| k.folder == folder && k.torrents as usize == count) {
            return;
        }
        let seeds: Vec<Seed> = hashes.iter().filter_map(|h| self.seed(h).ok()).collect();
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
    /// stopped and the folder cannot be written. A full disk is not that, and of a drive that is away nothing is known.
    /// The folder is tried once for each error. And those that went elsewhere, where the parts could not follow, once the
    /// parts are gone from where they stayed: there is nothing left to wait for.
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
        let drives = self.drives_of(&folders);
        let left_behind: HashMap<PathBuf, Vec<String>> = {
            let refused: Vec<String> = self.parts.refused.lock().keys().cloned().collect();
            let is_left = |hash: &&String| refused.contains(*hash) && self.seed(hash).is_ok_and(|s| is_stray(&s));
            folders.iter().map(|f| (f.clone(), used[f].iter().filter(is_left).cloned().collect())).collect()
        };
        let of: HashMap<PathBuf, Vec<String>> = folders.iter().map(|f| (f.clone(), used[f].clone())).collect();
        let ask = move |f: &Path| {
            let has_parts = || of[f].iter().any(|hash| f.join(hash).is_dir());
            let place = standing_of(f, drives.get(f).map(PathBuf::as_path), has_parts);
            let is_gone = |hash: &&String| {
                std::fs::symlink_metadata(f.join(hash)).is_err_and(|e| super::paths::is_absent(&e))
            };
            let gone: Vec<String> = left_behind.get(f).into_iter().flatten().filter(is_gone).cloned().collect();
            // Without the folder things are saved in there is nothing to try.
            let is_tried = place == Standing::Here || place == Standing::Absent && is_base_there(f);
            let is_unfit = is_tried && to_try.contains(f) && make_parts_folder(f).is_err();
            (place, is_tried, is_unfit, gone)
        };
        let mut hashes = Vec::new();
        for (folder, (place, is_tried, is_unfit, gone)) in self.ask_drives(Ask::Beside, folders, ask).await {
            if place == Standing::Away {
                continue;
            }
            let anew = anew.get(&folder).cloned().unwrap_or_default();
            if is_tried {
                self.parts.tried.lock().extend(anew.iter().cloned());
            }
            if place == Standing::Taken {
                hashes.extend(used[&folder].iter().cloned());
            } else {
                hashes.extend(gone.iter().filter(|hash| !is_unfit || !anew.contains(hash)).cloned());
                if is_unfit {
                    hashes.extend(anew);
                }
            }
        }
        let (now, stuck) = (Instant::now(), self.parts.stuck.lock());
        hashes.retain(|hash| stuck.get(hash).is_none_or(|from| *from <= now));
        hashes
    }

    /// The parts of its files left out are among its files from now on, as without a folder for them. What the
    /// folder has of them goes along. While one of them is there and cannot be read, all of it stays as it is.
    pub(super) async fn leave_beside(&self, hash: &str) {
        let known = |seed: Seed| {
            let Some(parts) = &seed.parts else { return false };
            are_parts_known(&parts.folder, drive_of_parts(&seed).as_deref(), &seed.info_hash, parts.files.keys().copied())
                && standing_of(&seed.folder, drive_of_files(&seed).as_deref(), || has_files(&seed)) != Standing::Away
        };
        let Ok(seed) = self.seed(hash) else { return };
        if !tokio::task::spawn_blocking(move || known(seed)).await.unwrap_or(false) {
            self.parts.stuck.lock().insert(hash.to_owned(), Instant::now() + REST);
            return;
        }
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
            Err(e) => {
                tracing::warn!("\"{}\": the parts of its files left out stay where they are: {e:#}", seed.shown_name());
                self.parts.stuck.lock().insert(hash.to_owned(), Instant::now() + REST);
            }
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
