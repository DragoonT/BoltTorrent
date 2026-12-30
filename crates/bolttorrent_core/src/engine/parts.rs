//! The folder for parts of files left out (issue #55, `EngineSettings::parts_in`).
//!
//! A piece can begin in a chosen file and end in one left out. It is downloaded whole, and what of
//! it belongs to the file left out needs a place. Without this folder that is the file itself, made
//! in the torrent's folder with its whole size and next to nothing in it. With it, only the bytes
//! that are needed are kept, in a small file under `<folder>/<info hash>/`: the ends of the file,
//! as "Delete from disk" keeps them (`KeptEnds`, issue #34). The storage reads and writes them there
//! (`disk::Place::apart`), so such a piece is checked and given to others like any.
//!
//! Beside each download, unless the person says otherwise (issue #180): `<where it is saved>/.bolttorrent-parts`, on
//! the download's own drive and hidden. It is there for as long as a record of the list names files in it, also before the
//! first part comes: an older version would take it for lost. A download that was in the
//! list before that stays as it was until the option is changed by hand (`EngineSettings::parts_place`), which
//! `Seed::parts` tells: a new one names the folder beside it from the start, also with every file chosen. When its
//! files move, the parts go along at the end of the move (`parts_go_along`); whatever way it got to another place,
//! the look every few seconds sees that its parts are not beside it and brings them (`Shared::aim`). Where the
//! folder cannot be made or its name is taken, the parts are among the files (`leave_beside`). While a drive is away
//! nothing is decided about what is on it (`disk::Standing::Away`): a part that cannot be read now stays in the list.
//!
//! `Seed::parts` says which files' parts are there, and in which folder. It is the record that
//! counts: a download whose record names another folder than the settings do is brought in line
//! later, one after the other (`settle_parts`), and so is one whose files left out still lie among
//! its files when the option is turned on. For that it leaves its session for a moment. The small files
//! are written, flushed and hashed first, then the list names them, and only then do the files they
//! were made of go: one of ours that holds nothing else (`is_leftover`). What is done is noted
//! before it is begun (`record.rs`), and a start after a power cut finishes or undoes it.
//!
//! A folder chosen by hand that is not there takes nothing from the chosen files (issue #54): the shared pieces are
//! offered to nobody and asked of nobody, and the window says so once for all downloads
//! (`Snapshot::parts_gone`). When it is back, or another folder is named that has the small files, the
//! pieces are read again.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::AtomicU32,
};

use librqbit::{KeptEnds, ReadOnlyCheck, TorrentLayout};

use super::{moves::journal::Stamp, *};
use crate::{
    disk::{
        self, Endings, INCOMPLETE_EXT, Standing, are_parts_known, drop_parts_folder, is_beside, is_name_taken, make_parts_folder,
        is_base_there, part_path, standing_of,
    },
    status::PartsGone,
    store::{Parts, PartsIn},
    unwanted::{inside, outside, the_one},
};
use record::{Entry, Record};

mod back;
mod leaving;
mod look;
mod plan;
mod record;

use plan::{Item, Work, plan, shared_pieces, write_parts};
pub(super) use leaving::sweep;
pub(super) use plan::{has_only_ends, is_hollow};

/// How often it is looked whether the folders are there.
const LOOK_EVERY: Duration = Duration::from_secs(5);

/// One round of so many looks at the folders beside the downloads too: with one for each place something was saved in
/// they may be on many drives, some of them asleep or across the network.
const LOOK_BESIDE: u32 = 12;

/// How long a download that was looked at, on the disk too, and could not be brought in line is left alone.
const REST: Duration = Duration::from_secs(5 * 60);

/// A sparse file takes its room in steps, at both ends.
const ROOM_STEPS: u64 = 256 * 1024;

/// What `Shared` holds of it.
#[derive(Default)]
pub(super) struct PartsState {
    /// Downloads to bring in line with the settings, and from when on.
    due: Mutex<BTreeMap<String, Option<Instant>>>,
    /// The list was looked through for those once.
    looked: AtomicBool,
    /// A round is under way.
    busy: AtomicBool,
    last: Mutex<Option<Instant>>,
    rounds: AtomicU32,
    asked: Arc<look::Asked>,
    /// The folders each kind of look had no answer about in time: the next one begins with them.
    behind: Mutex<HashMap<look::Ask, Vec<PathBuf>>>,
    /// Whether each folder was there when its downloads went into their session.
    here: Mutex<HashMap<PathBuf, bool>>,
    /// Downloads to put into their session anew, a folder being back or gone.
    again: Mutex<BTreeSet<String>>,
    gone: Mutex<Option<PartsGone>>,
    /// Downloads whose parts could not be brought into this folder, or out of it: not tried again before the next
    /// start, or another choice.
    refused: Mutex<HashMap<String, PathBuf>>,
    /// Downloads whose parts could not go among their files, and from when on it is tried again.
    stuck: Mutex<HashMap<String, Instant>>,
    /// Stopped downloads the folder beside which was tried for this error: a try writes to the drive.
    tried: Mutex<HashSet<String>>,
    /// Folders the small files of a torrent that left the list are still to go from. They go in a
    /// moment, on a thread of their own, and the torrent may be back by then.
    leaving: Arc<leaving::Leaving>,
}

impl PartsState {
    /// The option was changed: the next round looks through the list, and it comes at once.
    pub(super) fn look_again(&self) {
        self.refused.lock().clear();
        self.stuck.lock().clear();
        self.looked.store(false, Ordering::Release);
        *self.last.lock() = None;
    }
}

/// Where the parts of a download belong.
struct Aim {
    folder: PathBuf,
    /// Only the parts that are kept apart already go there.
    follow_only: bool,
    /// What lies in qBittorrent's `.unwanted` stays there: nobody asked for another place, and qBittorrent may look
    /// for it.
    leave_aside: bool,
}

/// What became of a download that was due.
enum Settled {
    Done,
    /// Not now: it is checked, moved or not in its session yet. The next round asks again, and no drive for it.
    Later,
    /// Not now, as a look at the disk showed: it is left alone for a while (`REST`).
    Rest,
}

pub(super) fn has(have: &[u8], piece: u32) -> bool {
    have.get(piece as usize / 8).is_some_and(|b| b & (0x80 >> (piece % 8)) != 0)
}

/// The files left out whose parts are kept apart, for a check that only reads.
pub(super) fn kept_apart(seed: &Seed) -> impl Iterator<Item = (usize, KeptEnds)> + '_ {
    seed.parts.iter().flat_map(|p| p.files.iter()).map(|(index, ends)| (*index, *ends))
}

/// The folder of the parts of `seed` when its files were found in `folder`: they are not where the list has them, and
/// they are beside the files there, or among them when the torrent had no folder of its own before. The person moved it
/// all together. One among them goes beside it with the next round (`Shared::aim`).
pub(super) fn came_along(seed: &Seed, folder: &Path, multi_file: bool) -> Option<PathBuf> {
    use crate::adding::Root;
    let was = seed.parts.as_ref().filter(|p| !p.files.is_empty() && is_beside(&p.folder))?;
    let root = Some(if multi_file { Root::Found } else { Root::None });
    let beside = Seed { folder: folder.to_owned(), root, ..seed.clone() }.parts_beside(multi_file);
    let has = |parts: &Path| !is_name_taken(parts) && parts.join(&seed.info_hash).is_dir();
    if has(&was.folder) {
        return None;
    }
    [beside, crate::disk::parts_beside(folder)].into_iter().find(|parts| has(parts))
}

impl Engine {
    /// Where the parts of files left out go (issues #55, #180), chosen by the person. A folder for all of them is
    /// made when it is not there. Downloads whose parts are elsewhere are brought in line one after the other; with
    /// `Among` they stay where they are. None takes the choice back, as if there had been none: what the program does by
    /// itself, and nothing for the downloads of the list.
    pub fn set_parts_in(
        &self,
        place: impl Into<Option<PartsIn>>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static {
        let checked = place.into().map(|place| match place {
            PartsIn::Folder(folder) if folder.as_os_str().is_empty() => Err(anyhow!("Choose a folder")),
            // Such a folder is hidden, and goes when it is empty. One that has it from before stays the person's.
            PartsIn::Folder(folder) if !disk::is_own_folder(&folder) && has_our_name(&folder) => Err(anyhow!(
                "BoltTorrent gives this name to its own hidden folders beside downloads. Choose a folder with another name"
            )),
            PartsIn::Folder(folder) => std::path::absolute(&folder)
                .with_context(|| format!("{} is not a valid folder path", folder.display()))
                .map(PartsIn::Folder),
            place => Ok(place),
        });
        let checked = checked.transpose();
        let sh = self.shared.clone();
        let update = checked.map(|place| {
            let made = match &place {
                Some(PartsIn::Folder(folder)) => Some(folder.clone()),
                _ => None,
            };
            let update = self.settings_in_turn(move |s| {
                s.set_parts_in(place);
                Ok(())
            });
            (made, update)
        });
        async move {
            let (made, update) = update?;
            if let Some(folder) = made {
                tokio::task::spawn_blocking(move || {
                    std::fs::create_dir_all(&folder)
                        .with_context(|| format!("Could not create {}", folder.display()))
                })
                .await??;
            }
            update.await?;
            sh.parts.look_again();
            Ok(())
        }
    }
}

impl Shared {
    /// A new download: the parts of its files left out go into the folder for them, when there is one. A file that
    /// is on the disk already stays what it is; the look that follows sorts it out once its pieces are known.
    /// `add_request` calls it before the download is in the list. `is_brought`: another client had it, whose files
    /// stay as they are until the person chooses a place for parts.
    pub(super) fn give_parts_a_place(&self, seed: &mut Seed, meta: &Metainfo, bytes: &Bytes, is_brought: bool) {
        if seed.kind != Kind::Intake {
            return;
        }
        let (place, is_said) = self.parts_choice();
        let folder = match place {
            PartsIn::Folder(folder) if folder.is_dir() && seed.only_files.is_some() => folder,
            PartsIn::Beside if is_said || !is_brought => {
                if let Some(drive) = attach::drive_now(seed) {
                    seed.drive = Some(drive);
                }
                seed.parts_beside(meta.multi_file)
            }
            _ => return,
        };
        let mut files = BTreeMap::new();
        // With no file chosen nothing is downloaded, and nothing made: choosing some asks for a look.
        if let Some(chosen) = seed.only_files.as_ref().filter(|chosen| !chosen.is_empty())
            && let Ok(layout) = TorrentLayout::of(bytes.clone(), seed.name_rules())
        {
            let is_out = |f: &&PreviewFile| f.length > 0 && !chosen.contains(&f.index) && !seed.deleted_files.contains_key(&f.index);
            for f in meta.files.iter().filter(is_out) {
                let ends = layout.kept_ends(f.index);
                let own = seed.folder.join(f.path.iter().collect::<PathBuf>());
                // Also where qBittorrent keeps what it was not to download (issue #54): it is read there.
                let aside = seed.folder.join(inside(&f.path).iter().collect::<PathBuf>());
                let is_there = [own, aside]
                    .iter()
                    .flat_map(|p| crate::disk::names_of(p, &meta.endings))
                    .any(|p| std::fs::symlink_metadata(p).is_ok());
                if is_there {
                    self.parts_due(&seed.info_hash);
                } else if ends.stored() > 0 {
                    files.insert(f.index, ends);
                }
            }
        }
        if is_beside(&folder)
            && !files.is_empty()
            // A drive that is away says nothing of it. The download waits for it as well.
            && crate::disk::volume_is_there(&crate::disk::volume_root(&folder))
            // What is new makes the folder it is saved in.
            && let Err(e) = make_base(&folder).and_then(|()| make_parts_folder(&folder))
        {
            tracing::warn!("\"{}\": the parts of its files left out are made among its files: {e:#}", seed.shown_name());
            self.parts.due.lock().remove(&seed.info_hash);
            return;
        }
        self.parts_come(&seed.info_hash, &folder);
        let drive = disk::drive_behind(&folder).or_else(|| drive_under(seed, &folder));
        let own = disk::is_own_folder(&folder);
        seed.parts = Some(Parts { folder, files, drive, own });
    }

    /// Where the parts go, and whether the person ever said so.
    fn parts_choice(&self) -> (PartsIn, bool) {
        let store = self.store.lock();
        (store.settings.parts_in(), store.settings.parts_chosen().is_some())
    }

    /// The folder for its parts beside `seed`, where it is now.
    fn beside(&self, seed: &Seed) -> PathBuf {
        // Only an old record has to ask its .torrent.
        let multi_file = seed.root.is_some() || self.metainfo(&seed.info_hash).is_ok_and(|m| m.multi_file);
        seed.parts_beside(multi_file)
    }

    /// Where the parts of `seed` belong. None: they are to stay as they are.
    fn aim(&self, seed: &Seed, (place, is_said): &(PartsIn, bool)) -> Option<Aim> {
        let parts = seed.parts.as_ref().filter(|p| is_beside(&p.folder));
        let (folder, follow_only) = match place {
            PartsIn::Folder(folder) => (folder.clone(), false),
            // One from before this was the rule has no such record.
            PartsIn::Beside if *is_said || parts.is_some() => (self.beside(seed), false),
            // What is beside it stays that wherever it goes.
            PartsIn::Among if parts.is_some_and(|p| !p.files.is_empty()) => (self.beside(seed), true),
            _ => return None,
        };
        if follow_only && parts.is_some_and(|p| p.folder == folder) {
            return None;
        }
        Some(Aim { folder, follow_only, leave_aside: !is_said })
    }

    /// The download is looked at when its turn comes (`look_after_parts`).
    pub(super) fn parts_due(&self, hash: &str) {
        self.parts.due.lock().insert(hash.to_owned(), None);
    }

    /// From each `tick`: a round of what is to be done, when it is time and none is under way.
    pub(super) fn look_after_parts(self: &Arc<Self>) {
        let is_time = self.parts.last.lock().is_none_or(|at| at.elapsed() >= LOOK_EVERY);
        if !is_time || self.shutdown.is_cancelled() || self.parts.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        *self.parts.last.lock() = Some(Instant::now());
        let sh = self.clone();
        tokio::spawn(async move {
            sh.parts_round().await;
            sh.parts.busy.store(false, Ordering::Release);
        });
    }

    async fn parts_round(self: &Arc<Self>) {
        let choice = self.parts_choice();
        let used = {
            let store = self.store.lock();
            let is_away = |s: &Seed| {
                let aim = self.aim(s, &choice).map(|aim| aim.folder);
                aim.is_some_and(|aim| s.parts.as_ref().is_none_or(|p| p.folder != aim))
            };
            let mut due = self.parts.due.lock();
            if choice.1 && choice.0 != PartsIn::Among && !self.parts.looked.swap(true, Ordering::AcqRel) {
                let is_due = |s: &&Seed| s.kind == Kind::Intake && s.only_files.is_some() && is_away(s);
                due.extend(store.seeds.iter().filter(is_due).map(|s| (s.info_hash.clone(), None)));
            }
            let refused = self.parts.refused.lock();
            let mut used: HashMap<PathBuf, Vec<String>> = HashMap::new();
            for s in &store.seeds {
                if let Some(parts) = s.parts.as_ref().filter(|p| !p.files.is_empty()) {
                    used.entry(parts.folder.clone()).or_default().push(s.info_hash.clone());
                    // The download went elsewhere, in whatever way.
                    if is_beside(&parts.folder) && is_away(s) && !refused.contains_key(&s.info_hash) {
                        due.entry(s.info_hash.clone()).or_insert(None);
                    }
                }
            }
            used
        };
        let own = match &choice.0 {
            PartsIn::Folder(folder) => Some(folder.clone()),
            _ => None,
        };
        for behind in self.parts.behind.lock().values_mut() {
            behind.retain(|folder| used.contains_key(folder) || own.as_ref() == Some(folder));
        }
        if let Some(target) = own.clone().filter(|t| !used.contains_key(t)) {
            // Nobody misses anything in it: named in a copy of the settings, or never used.
            let made = tokio::task::spawn_blocking(move || std::fs::create_dir_all(target)).await;
            if let Ok(Err(e)) = made {
                tracing::debug!("The folder for parts of files left out: {e}");
            }
        }
        let looks_beside = cfg!(test) || self.parts.rounds.fetch_add(1, Ordering::Relaxed).is_multiple_of(LOOK_BESIDE);
        self.watch_folders(&used, looks_beside).await;
        for hash in self.cannot_be_beside(&used, looks_beside).await {
            if self.shutdown.is_cancelled() {
                return;
            }
            self.leave_beside(&hash).await;
        }
        let again: Vec<String> = self.parts.again.lock().iter().cloned().collect();
        for hash in again {
            if self.shutdown.is_cancelled() {
                return;
            }
            // Its files are beside its parts, or on the drive that waits for an answer.
            let is_silent = self.seed(&hash).is_ok_and(|s| self.is_silent(&s.folder));
            if !is_silent && self.attach_anew(&hash).await {
                self.parts.again.lock().remove(&hash);
            }
        }
        let now = Instant::now();
        let is_time = |(hash, from): (&String, &Option<Instant>)| from.is_none_or(|at| at <= now).then(|| hash.clone());
        let due: Vec<String> = self.parts.due.lock().iter().filter_map(is_time).collect();
        if let Some(own) = own.filter(|_| !due.is_empty()) {
            // One that is away is asked for once, not by each download that waits for it.
            if !self.ask_drives(look::Ask::Own, [own.clone()], Path::is_dir).await.iter().any(|(_, is_here)| *is_here) {
                return;
            }
            self.name_folder_as(&own, None).await;
        }
        for hash in due {
            if self.shutdown.is_cancelled() {
                return;
            }
            // None: what is there stays there.
            let seed = self.seed(&hash).ok();
            if let Some((aim, seed)) = seed.and_then(|s| Some((self.aim(&s, &choice)?, s))) {
                let was = seed.parts.as_ref().map(|p| &p.folder);
                if [&aim.folder, &seed.folder].into_iter().chain(was).any(|f| self.is_silent(f)) {
                    continue;
                }
                match self.settle_parts(&hash, aim).await {
                    Ok(Settled::Later) => continue,
                    Ok(Settled::Rest) => {
                        self.parts.due.lock().insert(hash, Some(Instant::now() + REST));
                        continue;
                    }
                    Ok(Settled::Done) => {}
                    Err((folder, e)) => self.parts_stay(&hash, folder, &e),
                }
            }
            self.parts.due.lock().remove(&hash);
        }
    }

    fn parts_stay(&self, hash: &str, folder: PathBuf, why: &anyhow::Error) {
        let name = self.seed(hash).map(|s| s.shown_name().to_owned());
        tracing::warn!(
            "\"{}\": the parts of its files left out stay where they are: {why:#}",
            name.unwrap_or(hash.to_owned())
        );
        self.parts.refused.lock().insert(hash.to_owned(), folder);
    }

    /// The folder of the settings may be the one downloads have their parts in already, named in
    /// another way (`disk::same_folder`): nothing is to be moved then, and from now on the list names
    /// it as the settings do. `only`: for this download alone, whose folder is the one beside it.
    async fn name_folder_as(&self, target: &Path, only: Option<&str>) {
        let is_asked = |s: &&Seed| only.is_none_or(|hash| s.info_hash == hash);
        let others: BTreeSet<PathBuf> = {
            let store = self.store.lock();
            let folders = store.seeds.iter().filter(is_asked).filter_map(|s| Some(&s.parts.as_ref()?.folder));
            folders.filter(|f| *f != target).cloned().collect()
        };
        if others.is_empty() {
            return;
        }
        let to = target.to_owned();
        let look = move || {
            let is_same = |f: &PathBuf| {
                crate::disk::same_folder(f, &to).unwrap_or_else(|e| {
                    tracing::debug!("{} and {}: {e}", f.display(), to.display());
                    false
                })
            };
            others.into_iter().filter(is_same).collect::<BTreeSet<_>>()
        };
        let same = tokio::task::spawn_blocking(look).await.unwrap_or_default();
        if same.is_empty() {
            return;
        }
        let _guard = self.op_lock.lock().await;
        for seed in self.store.lock().seeds.iter_mut().filter(|s| is_asked(&&**s)) {
            if let Some(parts) = seed.parts.as_mut().filter(|p| same.contains(&p.folder)) {
                (parts.folder, parts.drive) = (target.to_owned(), None);
                parts.own = disk::is_own_folder(target);
            }
        }
        // Both names are true: not saved now, it is with the next change.
        self.save_logged().await;
    }

    /// Its files are in another folder now: the parts that were beside them go there too. The download is out of its
    /// session and marked as moving. What fails here is tried once more by the next round; until the list names
    /// the new small files the old ones are the ones that count, a power cut included.
    pub(super) async fn parts_go_along(&self, hash: &str) {
        let Ok(seed) = self.seed(hash) else { return };
        let Some(was) = seed.parts.as_ref().filter(|p| !p.files.is_empty() && is_beside(&p.folder)) else { return };
        let aim = self.aim(&seed, &self.parts_choice()).filter(|a| is_beside(&a.folder) && a.folder != was.folder);
        let Some(aim) = aim.map(|aim| Aim { follow_only: true, ..aim }) else { return };
        self.name_folder_as(&aim.folder, Some(hash)).await;
        let Ok(seed) = self.seed(hash) else { return };
        if seed.parts.as_ref().is_some_and(|p| p.folder == aim.folder) {
            return;
        }
        let working = self.works.begin(What::MoveParts, hash, None, None);
        working.pace().goes(seed.parts.as_ref().map_or(&seed.folder, |p| &p.folder), &aim.folder);
        self.parts_come(hash, &aim.folder);
        let (data, target, name) = (self.data_dir.clone(), aim.folder.clone(), seed.shown_name().to_owned());
        let copied = tokio::task::spawn_blocking(move || {
            ensure!(!is_away(&seed), "Their drive is not there");
            let (bytes, meta) = read_seed_metainfo(&seed)?;
            let layout = TorrentLayout::of(bytes.clone(), seed.name_rules())?;
            let Some(items) = plan(&seed, &meta, &layout, &[], &aim, &|| false)? else { return Ok(None) };
            // The person has just chosen the place, and with no file chosen nothing was moved there.
            make_base(&aim.folder)?;
            make_parts_folder(&aim.folder)?;
            let work = Work { seed, bytes, meta, layout, have: Vec::new(), items };
            let record = write_parts(&work, &aim.folder, &data)?;
            anyhow::Ok(Some((record, work.items)))
        });
        let done = match copied.await.map_err(|e| anyhow!("Internal error: {e}")).and_then(|r| r) {
            Ok(None) => Ok(()),
            Ok(Some((record, items))) => {
                let _guard = self.op_lock.lock().await;
                self.commit_parts(&record, &target, &items).await
            }
            Err(e) => Err(e),
        };
        if let Err(e) = done {
            self.parts_folder_over(&target);
            tracing::warn!("\"{name}\": the parts of its files left out are not beside it yet: {e:#}");
        }
    }

    /// Whether the download can be brought in line now, and with what of it. Call with `op_lock` held.
    fn may_settle(&self, hash: &str) -> Result<(Seed, Arc<Session>, Arc<ManagedTorrent>), Settled> {
        let Ok(seed) = self.seed(hash) else { return Err(Settled::Done) };
        // One without files is in no session (issue #104). Choosing some asks for a look again.
        if seed.kind != Kind::Intake || seed.only_files.is_none() || seed.has_no_files() {
            return Err(Settled::Done);
        }
        if self.ensure_not_moving(hash).is_err()
            || self.ensure_drop_over(hash).is_err()
            || self.ensure_no_leftover(hash).is_err()
            || self.held_moves.lock().contains_key(hash)
            || seed.split.is_some()
            || seed.found_part.is_some()
        {
            return Err(Settled::Later);
        }
        let Some(session) = self.session(Kind::Intake) else { return Err(Settled::Later) };
        let Some(handle) = torrent_handle(Some(&session), hash) else { return Err(Settled::Later) };
        let is_known = matches!(
            handle.stats().state,
            TorrentStatsState::Live | TorrentStatsState::Paused
        ) && handle.unread_files().is_empty();
        if is_known { Ok((seed, session, handle)) } else { Err(Settled::Later) }
    }

    /// `settle_parts_in`, with the folder an error is about.
    async fn settle_parts(self: &Arc<Self>, hash: &str, aim: Aim) -> Result<Settled, (PathBuf, anyhow::Error)> {
        let folder = aim.folder.clone();
        let settled = self.settle_parts_in(hash, aim).await;
        self.parts_folder_over(&folder);
        settled.map_err(|e| (folder, e))
    }

    /// Brings one download in line with the settings: the parts of its files left out go where they
    /// belong. What there is to do is found out while it runs and every command with it; then it is
    /// compared with what is there once nobody else writes to it.
    async fn settle_parts_in(self: &Arc<Self>, hash: &str, aim: Aim) -> anyhow::Result<Settled> {
        let to = aim.folder.clone();
        let target = to.as_path();
        let asked = {
            let _guard = self.op_lock.lock().await;
            self.may_settle(hash).map(|_| ())
        };
        if let Err(settled) = asked {
            return Ok(settled);
        }
        if is_beside(target) {
            self.name_folder_as(target, Some(hash)).await;
        }
        let (seed, have) = {
            let _guard = self.op_lock.lock().await;
            match self.may_settle(hash) {
                Ok((seed, _, handle)) => (seed, handle.have_pieces()?.0),
                Err(settled) => return Ok(settled),
            }
        };
        let working = self.works.begin(What::MoveParts, hash, None, None);
        let was = seed.parts.as_ref().filter(|p| !p.files.is_empty()).map_or(&seed.folder, |p| &p.folder);
        working.pace().goes(was, target);
        let (sh, look) = (self.clone(), seed.clone());
        let looked = tokio::task::spawn_blocking(move || {
            let is_there = match is_beside(&aim.folder) {
                true => standing_of(&aim.folder, drive_of_files(&look).as_deref(), || has_files(&look)) != Standing::Away
                    && disk::is_base_there(&aim.folder),
                false => aim.folder.is_dir(),
            };
            if !is_there || is_away(&look) {
                return Ok(None);
            }
            let (bytes, meta) = read_seed_metainfo(&look)?;
            let layout = TorrentLayout::of(bytes.clone(), look.name_rules())?;
            let print = sh.whose_files();
            let items = plan(&look, &meta, &layout, &have, &aim, &|| sh.shutdown.is_cancelled())?;
            let items = items.map(|items| sh.apart_from_others(&look, &meta, items));
            #[cfg(test)]
            tests::reached(&look.info_hash, tests::At::Looked);
            let items = items.filter(|items| !items.is_empty());
            if items.is_some() && is_beside(&aim.folder) {
                make_parts_folder(&aim.folder)?;
            }
            anyhow::Ok(Some((bytes, meta, layout, print, items)))
        });
        let looked = looked.await.context("Could not look at the files of the torrent")??;
        let Some((bytes, meta, layout, print, items)) = looked else {
            return Ok(Settled::Rest);
        };

        // Closing the program waits for it from here on, as for a move.
        let _in_flight = self.moves_in_flight.read().await;
        let work = {
            let _guard = self.op_lock.lock().await;
            if self.shutdown.is_cancelled() {
                return Ok(Settled::Later);
            }
            let (now, session, handle) = match self.may_settle(hash) {
                Ok(now) => now,
                Err(Settled::Done) => return Ok(Settled::Done),
                Err(_) => return Ok(Settled::Rest),
            };
            if !is_same_record(&seed, &now) {
                return Ok(Settled::Rest);
            }
            let Some(items) = items else {
                self.parts_looked_at(hash, target);
                return Ok(Settled::Done);
            };
            // Another torrent may have come for one of its files.
            if print != self.whose_files() {
                return Ok(Settled::Rest);
            }
            self.end_file_check(hash, FilesCheckEnd::Interrupted).await;
            // None: it stopped with an error meanwhile.
            let have = self.take_out(&session, &handle).await?;
            // Every file is closed and has its last time now: whatever came in since the look is seen.
            let compared = tokio::task::spawn_blocking(move || {
                let is_as_read = items.iter().all(|i| i.is_as_read(&now, &meta));
                (is_as_read, now, meta, items)
            });
            let work = match (compared.await, have) {
                (Ok((true, seed, meta, items)), Some(have)) => {
                    Work { seed, bytes, meta, layout, have, items }
                }
                (compared, _) => {
                    self.back_to_session(hash).await;
                    compared.context("Could not look at the files of the torrent")?;
                    return Ok(Settled::Rest);
                }
            };
            self.parts_come(hash, target);
            // Nothing else may touch its files, and their names stay taken.
            self.moving.lock().insert(hash.to_owned(), work.seed.folder.clone());
            self.publish();
            work
        };
        let (data, to) = (self.data_dir.clone(), target.to_owned());
        let done = tokio::task::spawn_blocking(move || {
            (write_parts(&work, &to, &data), work.items)
        })
        .await
        .map_err(|e| anyhow!("Internal error: {e}"));
        let _guard = self.op_lock.lock().await;
        self.moving.lock().remove(hash);
        let result = match done {
            Ok((Ok(record), items)) => self.commit_parts(&record, target, &items).await,
            // It is as it was, and is looked at again after the next start: the disk may be full now.
            Ok((Err(e), _)) | Err(e) => Err(e),
        };
        self.back_to_session(hash).await;
        result.map(|()| Settled::Done)
    }

    /// A print of whose files are where, and of what moves.
    fn whose_files(&self) -> (u64, u64, Vec<(String, PathBuf)>) {
        let mut moving: Vec<_> = self.moving.lock().clone().into_iter().collect();
        moving.sort_unstable();
        (self.list_print(Kind::Air), self.list_print(Kind::Intake), moving)
    }

    /// `items` without the files of `seed` that another torrent of the list has too: nothing is taken
    /// from it. And one that is in `.unwanted` while its own place is another torrent's keeps the
    /// name it has there: two downloads with one file would both be kept out at the next start.
    fn apart_from_others(&self, seed: &Seed, meta: &Metainfo, items: Vec<Item>) -> Vec<Item> {
        let is_left_over = |item: &Item| item.from.as_ref().is_some_and(|f| !f.is_part);
        let path = |index: usize| {
            let file = meta.files.iter().find(|f| f.index == index);
            file.map(|f| f.path.clone()).unwrap_or_default()
        };
        let left = items.iter().filter(|i| is_left_over(i)).map(|i| (i.index, path(i.index)));
        let left = self.free_among(seed, meta, left);
        let own = items.iter().filter_map(|i| Some((i.index, i.own.clone()?)));
        let own = self.free_among(seed, meta, own);
        let mut items = items;
        items.retain(|i| !is_left_over(i) || left.contains(&i.index));
        for item in items.iter_mut().filter(|i| !own.contains(&i.index)) {
            item.own = None;
        }
        items
    }

    /// There is nothing to do for the download as it is. The list says so with its next save: there
    /// may be thousands of them, and the worst that can come is another look.
    fn parts_looked_at(&self, hash: &str, target: &Path) {
        let drive = off_workers(|| disk::drive_behind(target));
        let mut store = self.store.lock();
        let Some(seed) = store.find_mut(hash) else { return };
        // Parts that are in another folder stay there.
        if seed.parts.as_ref().is_none_or(|p| p.files.is_empty()) {
            let own = disk::is_own_folder(target);
            seed.parts = Some(Parts { folder: target.to_owned(), files: BTreeMap::new(), drive, own });
        }
    }

    /// The list has the parts of `items` in `target` from now on.
    async fn note_parts(&self, hash: &str, target: &Path, items: &[Item]) -> anyhow::Result<Seed> {
        let own = self.seed(hash).ok().and_then(|seed| {
            let bytes = std::fs::read(&seed.torrent_file).ok()?;
            Metainfo::parse_with(&bytes, seed.name_rules()).ok()
        });
        let drive = off_workers(|| disk::drive_behind(target));
        self.edit_seed(hash, |s| {
            let mut parts = s.parts.take().filter(|p| p.folder == target).unwrap_or_default();
            (parts.folder, parts.drive) = (target.to_owned(), drive);
            parts.own = disk::is_own_folder(target);
            for item in items {
                parts.files.insert(item.index, item.ends);
                // Nothing of it is in `.unwanted` any more.
                let Some(path) = &item.own else { continue };
                let own = own.as_ref().and_then(|m| m.files.iter().find(|f| f.index == item.index));
                if own.is_some_and(|f| f.path == *path) {
                    s.renames.remove(&item.index);
                } else {
                    s.renames.insert(item.index, path.clone());
                }
            }
            s.parts = Some(parts);
            Ok(())
        })
        .await
    }

    /// The small files are there: the list names them, and what they were made of goes.
    async fn commit_parts(
        &self,
        record: &Record,
        target: &Path,
        items: &[Item],
    ) -> anyhow::Result<()> {
        // It goes also when no part had come into it.
        let was = self.seed(&record.hash).ok().and_then(|s| s.parts).map(|p| p.folder);
        let seed = match self.note_parts(&record.hash, target, items).await {
            Ok(seed) => seed,
            Err(e) => {
                if let Ok(seed) = self.seed(&record.hash) {
                    record.undo(&self.data_dir, &seed);
                }
                self.parts_folder_over(target);
                return Err(e);
            }
        };
        #[cfg(test)]
        if tests::reached(&record.hash, tests::At::Listed) {
            return Ok(());
        }
        self.refresh_metainfo(&seed);
        let (record, data) = (record.clone(), self.data_dir.clone());
        let before: BTreeSet<PathBuf> = record.files.iter().map(|f| f.root.clone()).chain(was).collect();
        let gone = tokio::task::spawn_blocking(move || record.finish(&data)).await.unwrap_or(0);
        before.iter().for_each(|folder| self.parts_folder_over(folder));
        tracing::info!(
            "\"{}\": the parts of {} files left out are in {}, {gone} files made for them are gone",
            seed.shown_name(),
            items.len(),
            target.display()
        );
        Ok(())
    }

    /// What a crash or a power cut stopped is finished or undone, before any session opens a file.
    pub(super) fn recover_parts(&self) {
        for record in record::all(&self.data_dir) {
            let folders: Vec<PathBuf> =
                record.files.iter().map(|f| f.root.clone()).chain([record.target.clone()]).collect();
            match self.seed(&record.hash) {
                Ok(seed) if record.is_listed(&seed) => drop(record.finish(&self.data_dir)),
                Ok(seed) => record.undo(&self.data_dir, &seed),
                Err(_) => {
                    sweep(&record.target, &record.hash, |_| false);
                    record.forget(&self.data_dir);
                }
            }
            folders.iter().for_each(|folder| self.parts_folder_over(folder));
        }
    }

}

fn has_our_name(folder: &Path) -> bool {
    folder.file_name().is_some_and(|name| disk::is_parts_name(&name.to_string_lossy()))
}

/// The drive `folder` is on, when it is the one of the download that is noted.
fn drive_under(seed: &Seed, folder: &Path) -> Option<PathBuf> {
    seed.drive.as_deref().filter(|drive| folder.starts_with(drive)).map(Path::to_owned)
}

/// The drive its parts are on, when it is one that can go.
fn drive_of_parts(seed: &Seed) -> Option<PathBuf> {
    let parts = seed.parts.as_ref()?;
    parts.drive.clone().or_else(|| drive_under(seed, &parts.folder))
}

/// A small file for another torrent that needs the same bytes (`update_torrent.rs`).
pub(super) fn copy_part(from: &Path, to: &Path) -> anyhow::Result<()> {
    record::copy(from, to)
}

/// Makes the folder things are saved in, for the hidden one in it.
fn make_base(folder: &Path) -> anyhow::Result<()> {
    let base = folder.parent().context("bug: no parent")?;
    std::fs::create_dir_all(base).with_context(|| format!("Could not create {}", base.display()))
}

/// A file of the download is where the list has it.
fn has_files(seed: &Seed) -> bool {
    let Ok((_, meta)) = read_seed_metainfo(seed) else { return false };
    meta.files.iter().filter(|f| f.length > 0).any(|f| {
        let own = seed.file_folder(f.index).join(f.path.iter().collect::<PathBuf>());
        disk::names_of(&own, &meta.endings).iter().any(|p| p.is_file())
    })
}

/// The drive the folder beside it is on now, when the record says another one: a link was replaced, say. As long as nothing
/// of the download is there the one noted stays, for it may be away.
pub(super) fn drive_now(seed: &Seed) -> Option<Option<PathBuf>> {
    let parts = seed.parts.as_ref().filter(|p| is_beside(&p.folder))?;
    let now = disk::drive_behind(&parts.folder);
    let is_there =
        || parts.folder.join(&seed.info_hash).is_dir() || is_beside_it(seed, &parts.folder) && has_files(seed);
    (now != parts.drive && (parts.drive.is_none() || is_there())).then_some(now)
}

/// The drive its files are on: the one noted for the folder beside them knows what is behind a link, `Seed::drive` only
/// what the path says.
fn drive_of_files(seed: &Seed) -> Option<PathBuf> {
    let beside = seed.parts.as_ref().filter(|p| is_beside_it(seed, &p.folder));
    beside.and_then(|p| p.drive.clone()).or_else(|| seed.drive.as_deref().map(Path::to_owned))
}

/// Its parts are in a folder beside downloads that nothing can be said of now (`Standing::Away`): they stay in the list. That
/// a folder of the person's own is away stops nobody who named another one.
fn is_away(seed: &Seed) -> bool {
    let parts = seed.parts.as_ref().filter(|p| !p.files.is_empty() && is_beside(&p.folder));
    parts.is_some_and(|p| {
        let has_parts = || p.folder.join(&seed.info_hash).is_dir();
        standing_of(&p.folder, drive_of_parts(seed).as_deref(), has_parts) == Standing::Away
    })
}

/// An old record does not say whether the torrent has a folder of its own: either place will do then.
fn is_beside_it(seed: &Seed, parts: &Path) -> bool {
    [true, false].iter().any(|multi_file| parts == seed.parts_beside(*multi_file))
}

/// Its parts are where it was once, not beside it.
fn is_stray(seed: &Seed) -> bool {
    let parts = seed.parts.as_ref().filter(|p| !p.files.is_empty() && is_beside(&p.folder));
    parts.is_some_and(|p| !is_beside_it(seed, &p.folder))
}

/// Nothing was changed in the record that says where its files are and which of them are chosen.
fn is_same_record(a: &Seed, b: &Seed) -> bool {
    a.only_files == b.only_files
        && a.folder == b.folder
        && a.parts == b.parts
        && a.renames == b.renames
        && a.names == b.names
        && a.torrent_file == b.torrent_file
        && a.deleted_files.keys().eq(b.deleted_files.keys())
        && a.endings().all().eq(b.endings().all())
}

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;
