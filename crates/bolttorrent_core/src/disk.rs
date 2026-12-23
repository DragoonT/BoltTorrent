//! How a download keeps its files on disk (Intake only, never Air), as qBittorrent 5.3 does:
//!
//! * files and folders renamed inside a torrent (`Seed::renames`, applied to the metainfo so
//!   every path check of the engine sees the names on disk);
//! * the ending of files still downloading (`EngineSettings::incomplete_ext`), qBittorrent's
//!   `.!qB` unless another is chosen (issue #37, `Endings`): a file gets its real name once all
//!   its pieces are here, and the ending back if a recheck finds it incomplete;
//! * preallocation (`EngineSettings::preallocate`): a wanted file gets its full size on disk,
//!   not as a sparse file, once it has been checked. Skipped files are never preallocated.
//!
//! A `DiskStorage` reads and writes the files of one torrent; its `DiskLayout`, shared with
//! the engine, knows where each file is right now. Renaming a file renames it on disk while the
//! storage keeps it open (Windows allows that: files are opened with FILE_SHARE_DELETE).
//!
//! A file is opened when a piece of it is read or written, and only then: a queued or paused
//! download holds no file. A complete file is open for reading at most, so other programs can
//! run it, mount it or open it for themselves. A file nobody chose is created only when a piece
//! it shares with a chosen one is written, and then as a sparse file: without that Windows
//! fills everything before that piece with zeros on disk.

use std::{
    any::TypeId,
    collections::{BTreeMap, HashSet},
    fs::{File, OpenOptions},
    io::IoSlice,
    path::{Path, PathBuf},
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use anyhow::{Context, bail, ensure};
use librqbit::{
    KEPT_FOLDER, KeptEnds, ManagedTorrentShared, TorrentMetadata,
    storage::{
        BoxStorageFactory, StorageFactory, StorageFactoryExt, TorrentStorage,
        filesystem::{FilesystemStorageFactory, OurFileExt},
    },
};
use parking_lot::{Mutex, RwLock, RwLockWriteGuard};

use crate::preflight::{DeletedFile, Metainfo, validate_component};

/// What qBittorrent appends to the name of a file that is not complete yet. Also the ending of
/// every download added before another could be chosen, and of every one brought over from
/// qBittorrent, until the chosen one takes its place (`engine/endings.rs`).
pub const INCOMPLETE_EXT: &str = ".!qB";

/// The longest ending of unfinished files that can be chosen, in UTF-16 units (Windows counts
/// those, 255 in a name, and the file's own name needs the rest).
pub const MAX_SUFFIX_UTF16: usize = 24;
/// The longest file name, in the same units.
const MAX_NAME_UTF16: usize = 255;

/// Endings that would let a double click run an unfinished file, or let a watched folder take
/// it for a torrent to add. Compared without case, with what follows the ending's last dot.
const RISKY_ENDINGS: &[&str] = &[
    "app", "appref-ms", "application", "bat", "cmd", "com", "command", "cpl", "desktop", "dll",
    "exe", "gadget", "hta", "inf", "ins", "isp", "jar", "js", "jse", "lnk", "magnet", "msc", "msi",
    "msp", "mst", "pif", "pkg", "ps1", "ps1xml", "psc1", "psm1", "reg", "scf", "scr", "sct", "sh",
    "shb", "sys", "torrent", "url", "vb", "vbe", "vbs", "website", "workflow", "ws", "wsc", "wsf",
    "wsh",
];

/// Endings of files people have: with one of them an unfinished file would pass for a finished
/// one, and would often be the name of another file next to it.
const REAL_ENDINGS: &[&str] = &[
    "7z", "aac", "ape", "apk", "ass", "avi", "bin", "bmp", "bz2", "cbr", "cbz", "cue", "deb",
    "djvu", "dmg", "doc", "docx", "epub", "fb2", "flac", "flv", "gif", "gz", "htm", "html", "ico",
    "idx", "img", "ini", "ipa", "iso", "jpeg", "jpg", "json", "log", "m2ts", "m4a", "m4b", "m4v",
    "mds", "mdf", "mka", "mkv", "mobi", "mov", "mp3", "mp4", "mpeg", "mpg", "nfo", "nrg", "odt",
    "ogg", "ogv", "opus", "pdf", "png", "psd", "py", "rar", "rpm", "rtf", "sfv", "srt", "ssa",
    "sub", "sup", "tar", "tgz", "tif", "tiff", "ts", "txt", "vob", "wav", "webm", "webp", "wma",
    "wmv", "wv", "xls", "xlsx", "xml", "xz", "zip", "zst",
];

/// Why `suffix` cannot be the ending of unfinished files: it must start with a dot, be short,
/// be a valid end of a file name on Windows and on a Mac, and must not turn the file into one
/// that runs, a shortcut, a torrent or what passes for a finished file. `.!qB`, `.!bt`, `.part`,
/// `.incomplete` are all fine.
pub fn validate_incomplete_suffix(suffix: &str) -> anyhow::Result<()> {
    // No ": " in these messages: the window translates them link by link at ": ".
    ensure!(
        suffix.starts_with('.'),
        "The ending of unfinished files must start with a dot"
    );
    let units = suffix.encode_utf16().count();
    ensure!(units >= 2, "Type the ending after the dot");
    ensure!(
        units <= MAX_SUFFIX_UTF16,
        "The ending of unfinished files can be {MAX_SUFFIX_UTF16} characters at most"
    );
    ensure!(
        !suffix.chars().any(|c| "\\/:*?\"<>|".contains(c)),
        "The ending cannot contain any of \\/:*?\"<>|"
    );
    ensure!(
        !suffix.chars().any(|c| c.is_control() || c.is_whitespace()),
        "The ending cannot contain spaces or control characters"
    );
    ensure!(
        !suffix.ends_with('.'),
        "The ending cannot end with a dot"
    );
    let last = suffix.rsplit('.').next().unwrap_or_default().to_lowercase();
    ensure!(
        !RISKY_ENDINGS.contains(&last.as_str()),
        "This ending would let an unfinished file run or open on a double click"
    );
    ensure!(
        !REAL_ENDINGS.contains(&last.as_str()),
        "Finished files have this ending. Choose one that no file has, such as .part"
    );
    Ok(())
}

/// `suffix` when it is a valid ending, `.!qB` otherwise (a record changed by hand must never
/// lead a name astray).
pub fn checked_suffix(suffix: Option<&str>) -> &str {
    match suffix {
        Some(s) if validate_incomplete_suffix(s).is_ok() => s,
        _ => INCOMPLETE_EXT,
    }
}

/// The endings of a download's unfinished files on disk (`Seed::endings`): the one they get, and
/// the ones some of them may still have, from before another was chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Endings {
    pub now: String,
    pub before: Vec<String>,
}

impl Default for Endings {
    fn default() -> Self {
        Self::only(INCOMPLETE_EXT)
    }
}

impl Endings {
    pub fn only(now: &str) -> Self {
        Self {
            now: now.to_owned(),
            before: Vec::new(),
        }
    }

    /// `next` from now on; the files may have any of the ones before until they are renamed.
    pub fn then(&self, next: &str) -> Self {
        let mut before = Vec::new();
        for s in self.all().chain(self.before.iter().map(String::as_str)) {
            if s != next && !before.iter().any(|b| b == s) {
                before.push(s.to_owned());
            }
        }
        Self {
            now: next.to_owned(),
            before,
        }
    }

    pub fn all(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.now.as_str()).chain(self.before.iter().map(String::as_str))
    }
}

/// `path` with `suffix` appended to its file name.
pub(crate) fn with_incomplete_ext(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// The root of the drive `folder` is on, as far as its path tells: `D:\`, `\\server\share\`, a
/// Mac's `/Volumes/<name>`, else `/`. While it is not there, nothing under it can be said to be
/// missing.
pub(crate) fn volume_root(folder: &Path) -> PathBuf {
    use std::path::Component;
    let mut parts = folder.components();
    match parts.next() {
        Some(Component::Prefix(prefix)) => {
            let mut root = PathBuf::from(prefix.as_os_str());
            root.push(std::path::MAIN_SEPARATOR_STR);
            root
        }
        Some(Component::RootDir) => match (parts.next(), parts.next()) {
            (Some(Component::Normal(top)), Some(Component::Normal(name))) if top == "Volumes" => {
                Path::new("/Volumes").join(name)
            }
            _ => PathBuf::from("/"),
        },
        _ => PathBuf::from("."),
    }
}

/// Issue #32: a file under neither of its names is missing only if the folders above it answer.
/// The nearest one that is there must be a folder, or a link (a junction, a folder a drive is
/// mounted on) that leads to one. A link to a drive that is gone, or a folder that cannot be
/// asked ("access denied"), is an error: the file may well be behind it.
pub(crate) fn ensure_reachable(path: &Path) -> anyhow::Result<()> {
    for dir in path.ancestors().skip(1) {
        match std::fs::symlink_metadata(dir) {
            Ok(m) if m.file_type().is_symlink() => {
                ensure!(
                    std::fs::metadata(dir).is_ok_and(|m| m.is_dir()),
                    "Could not open {}. Is its drive connected?",
                    dir.display()
                );
                return Ok(());
            }
            Ok(m) => {
                ensure!(m.is_dir(), "{} is not a folder", dir.display());
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(e).with_context(|| format!("Could not check {}", dir.display()));
            }
        }
    }
    bail!("Could not open {}. Is its drive connected?", path.display())
}

/// Every name a download's file may have on disk: its own first, then the one with the ending of
/// unfinished files, then those with the endings before it.
pub(crate) fn names_of(path: &Path, endings: &Endings) -> Vec<PathBuf> {
    std::iter::once(path.to_owned())
        .chain(endings.all().map(|e| with_incomplete_ext(path, e)))
        .collect()
}

/// Whether the files of the torrent can have `suffix` while unfinished: no other file of it has
/// that name (`a.mkv` and `a.mkv.part` with the ending `.part`; Windows ignores case), and none
/// gets too long for a name. One deleted from the disk (issue #34) counts: it may come back.
pub(crate) fn suffix_fits(meta: &Metainfo, suffix: &str) -> bool {
    let (small, units) = (suffix.to_lowercase(), suffix.encode_utf16().count());
    let last = |f: &crate::PreviewFile| meta.own_path(f).last().cloned().unwrap_or_default();
    if meta
        .files
        .iter()
        .any(|f| last(f).encode_utf16().count() + units > MAX_NAME_UTF16)
    {
        return false;
    }
    // Only a torrent with such a file needs a look at all the names.
    if !meta.files.iter().any(|f| last(f).to_lowercase().ends_with(&small)) {
        return true;
    }
    let names: HashSet<String> = meta
        .files
        .iter()
        .map(|f| meta.own_path(f).join("/").to_lowercase())
        .collect();
    !names.iter().any(|n| names.contains(&format!("{n}{small}")))
}

/// The ending a new download gets: the one chosen in the settings when its files can have it
/// (`suffix_fits`), else qBittorrent's.
pub(crate) fn suffix_for_new(meta: &Metainfo, chosen: &str) -> String {
    let chosen = checked_suffix(Some(chosen));
    if suffix_fits(meta, chosen) || !suffix_fits(meta, INCOMPLETE_EXT) {
        chosen.to_owned()
    } else {
        INCOMPLETE_EXT.to_owned()
    }
}

/// Checks a new name for a file or folder of a torrent like qBittorrent 5.3: not empty, no
/// path separators, no characters or device names Windows refuses, no trailing dot or space.
pub fn validate_file_name(name: &str) -> anyhow::Result<()> {
    validate_file_name_with(name, INCOMPLETE_EXT)
}

/// `validate_file_name` for a download whose unfinished files end in `suffix`: a name cannot
/// end in it either, and must leave room for it.
pub fn validate_file_name_with(name: &str, suffix: &str) -> anyhow::Result<()> {
    ensure!(!name.trim().is_empty(), "Type a name");
    ensure!(
        name != "." && name != "..",
        "\"{name}\" cannot be used as a name"
    );
    // No ": " in these messages: the window translates them link by link at ": ".
    ensure!(
        !name.chars().any(|c| "\\/:*?\"<>|".contains(c)),
        "A name cannot contain any of \\/:*?\"<>|"
    );
    ensure!(
        !name.chars().any(char::is_control),
        "A name cannot contain control characters"
    );
    ensure!(
        !name.ends_with(['.', ' ']),
        "A name cannot end with a dot or a space"
    );
    for ending in [INCOMPLETE_EXT, suffix] {
        ensure!(
            !name.to_lowercase().ends_with(&ending.to_lowercase()),
            "A name cannot end with {ending}, which marks unfinished files"
        );
    }
    // Windows counts UTF-16 units, 255 of them in a name, and an unfinished file needs room for
    // its ending.
    let room = INCOMPLETE_EXT.len().max(suffix.encode_utf16().count());
    ensure!(
        name.encode_utf16().count() + room <= MAX_NAME_UTF16,
        "The name is too long"
    );
    validate_component(name).map_err(|_| anyhow::anyhow!("\"{name}\" is reserved by Windows"))
}

/// Gives the files their renamed paths (`Seed::renames`). Entries for unknown files, or that
/// are not safe paths, are ignored: the file keeps its name from the .torrent.
pub(crate) fn apply_renames(meta: &mut Metainfo, renames: &BTreeMap<usize, Vec<String>>) {
    if renames.is_empty() {
        return;
    }
    for file in &mut meta.files {
        if let Some(path) = renames.get(&file.index)
            && !path.is_empty()
            && path.iter().all(|c| validate_component(c).is_ok())
        {
            file.path = path.clone();
        }
    }
}

/// Where what is kept of the deleted file `index` of torrent `info_hash` is, in the folder the
/// file was in. Two torrents may lie in one folder: the name tells them apart.
pub(crate) fn kept_path(info_hash: &str, index: usize) -> Vec<String> {
    let hash = info_hash.get(..16).unwrap_or(info_hash);
    vec![KEPT_FOLDER.to_owned(), format!("{hash}-{index}.kept")]
}

/// Puts the small file of what is kept in the place of each file deleted from the disk
/// (`Seed::deleted_files`): from here on that is the file of the torrent there. `meta.deleted`
/// keeps its own path.
pub(crate) fn apply_deleted(meta: &mut Metainfo, deleted: &BTreeMap<usize, KeptEnds>) {
    for file in &mut meta.files {
        if let Some(kept) = deleted.get(&file.index) {
            let path = std::mem::replace(&mut file.path, kept_path(&meta.info_hash, file.index));
            meta.deleted.insert(file.index, DeletedFile { path, kept: *kept });
        }
    }
}

/// Hides the folder with what is kept of deleted files, as the dot in its name does on a Mac.
pub(crate) fn hide_kept_folder(folder: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, SetFileAttributesW};
        let dir = folder.join(KEPT_FOLDER);
        if let Ok(meta) = std::fs::symlink_metadata(&dir)
            && meta.is_dir()
            && meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN == 0
        {
            // SAFETY: the path ends with a 0. A folder that stays visible does no harm.
            unsafe {
                SetFileAttributesW(
                    wide(&dir).as_ptr(),
                    meta.file_attributes() | FILE_ATTRIBUTE_HIDDEN,
                )
            };
        }
    }
    #[cfg(not(windows))]
    let _ = folder;
}

/// What renaming `from` (a file's path, or a folder: the path shared by the files under it)
/// to `new_name` changes: the new path of every file it moves (`names::plan`).
pub(crate) fn plan_rename(
    meta: &Metainfo,
    from: &[String],
    new_name: &str,
) -> anyhow::Result<Vec<(usize, Vec<String>)>> {
    let files: Vec<(usize, &[String])> =
        meta.files.iter().map(|f| (f.index, f.path.as_slice())).collect();
    crate::names::plan(&files, from, new_name, &meta.endings.now)
}

/// A file of the torrent: where it belongs and where it is now.
struct Place {
    /// The folder its path starts from: the torrent's, or for a while another one
    /// (`Seed::split`). Every name of the file is looked for, made and changed only there.
    folder: PathBuf,
    /// Its path inside that folder.
    rel: PathBuf,
    length: u64,
    /// Deleted from the disk (issue #34): `rel` has only these ends of it. It has one name
    /// whatever the option for unfinished files, and no pass over the files touches it.
    kept: Option<KeptEnds>,
    /// Where the storage found or created it; None until then.
    on_disk: Option<PathBuf>,
    /// It got its full size on disk, so it must not become sparse.
    preallocated: bool,
}

impl Place {
    /// Its own name in its folder, without the `.!qB` ending.
    fn full(&self) -> PathBuf {
        self.folder.join(&self.rel)
    }
}

/// The handle of one file.
enum Slot {
    /// Not open: opened by the next read or write.
    Shut,
    Open { file: File, writable: bool },
    /// The torrent paused or stopped and another storage took over (`take`).
    Gone,
}

type Slots = Vec<RwLock<Slot>>;

/// Where each file of one download is, shared by the engine and the download's storage.
pub(crate) struct DiskLayout {
    /// The torrent's folder, where its files are unless a `Place` names another one.
    folder: PathBuf,
    /// By torrent file index; None for padding files.
    places: Mutex<Vec<Option<Place>>>,
    /// By torrent file index: written since its data was last sent to the drive.
    unflushed: Vec<AtomicBool>,
    /// Sent to the drive, which may still hold it in a cache of its own. Locked while data is
    /// being sent, so `flush_data` never passes over a file `settle` is busy with.
    in_drive_cache: Mutex<bool>,
    /// The handles of the storage in use now.
    open: Mutex<Weak<Slots>>,
    /// `settle` is at work.
    settling: AtomicBool,
    preallocate: bool,
    /// The files deleted from the disk with what is kept of each, and their full length.
    kept: BTreeMap<usize, (KeptEnds, u64)>,
    incomplete_ext: AtomicBool,
    /// The endings its unfinished files get and may have (`Seed::endings`). Locked after
    /// `places`, never before.
    endings: Mutex<Endings>,
    /// The ending chosen in the settings that this download did not take, for a file of that
    /// name next to its own: not tried again in this run (`engine/endings.rs`).
    refused: Mutex<Option<String>>,
    /// The engine has just found where the files are (`found_already`): the storage's `init`
    /// takes that instead of asking the disk again, once.
    found: AtomicBool,
    /// Moves on every rename, move, copy, change of size or removal of a file: pieces taken on
    /// trust are hashed again before their next upload (issue #21,
    /// `TorrentStorage::files_changed`).
    changed: AtomicU64,
}

impl DiskLayout {
    pub(crate) fn new(
        folder: &Path,
        meta: &Metainfo,
        preallocate: bool,
        incomplete_ext: bool,
    ) -> Arc<Self> {
        let count = meta.files.iter().map(|f| f.index + 1).max().unwrap_or(0);
        let mut places: Vec<Option<Place>> = (0..count).map(|_| None).collect();
        for file in &meta.files {
            places[file.index] = Some(Place {
                folder: folder.to_owned(),
                rel: file.path.iter().collect(),
                length: file.length,
                kept: meta.deleted.get(&file.index).map(|d| d.kept),
                on_disk: None,
                preallocated: false,
            });
        }
        let kept = meta
            .files
            .iter()
            .filter_map(|f| Some((f.index, (meta.deleted.get(&f.index)?.kept, f.length))))
            .collect();
        Arc::new(Self {
            folder: folder.to_owned(),
            places: Mutex::new(places),
            unflushed: (0..count).map(|_| AtomicBool::new(false)).collect(),
            in_drive_cache: Mutex::new(false),
            open: Mutex::new(Weak::new()),
            settling: AtomicBool::new(false),
            preallocate,
            kept,
            incomplete_ext: AtomicBool::new(incomplete_ext),
            endings: Mutex::new(meta.endings.clone()),
            refused: Mutex::new(None),
            found: AtomicBool::new(false),
            changed: AtomicU64::new(0),
        })
    }

    /// A file may hold other bytes now (see `changed`).
    fn mark_changed(&self) {
        self.changed.fetch_add(1, Ordering::AcqRel);
    }

    /// Where each file is on disk now, as the engine found it a moment ago with one look at each
    /// folder (`engine/look.rs`): the storage the session opens next does not look again, file
    /// by file, while the list waits for it (issue #11).
    pub(crate) fn found_already(&self, found: &[(usize, Option<PathBuf>)]) {
        let mut places = self.places.lock();
        for (index, on_disk) in found {
            if let Some(Some(place)) = places.get_mut(*index) {
                place.on_disk = on_disk.clone();
            }
        }
        self.found.store(true, Ordering::SeqCst);
    }

    /// The layout of a download as its record has it: the files of `Seed::split` in their own
    /// folder.
    pub(crate) fn of_seed(
        seed: &crate::store::Seed,
        meta: &Metainfo,
        preallocate: bool,
        incomplete_ext: bool,
    ) -> Arc<Self> {
        let layout = Self::new(&seed.folder, meta, preallocate, incomplete_ext);
        if let Some(split) = &seed.split {
            for (index, place) in layout.places.lock().iter_mut().enumerate() {
                if let Some(place) = place
                    && split.files.contains(&index)
                {
                    place.folder = split.folder.clone();
                }
            }
        }
        layout
    }

    pub(crate) fn set_incomplete_ext(&self, on: bool) {
        self.incomplete_ext.store(on, Ordering::SeqCst);
    }

    /// Where file `index` is on disk now, if it was opened.
    pub(crate) fn on_disk(&self, index: usize) -> Option<PathBuf> {
        self.places
            .lock()
            .get(index)?
            .as_ref()?
            .on_disk
            .clone()
    }

    /// The torrent's folder, then every other folder one of its files is in.
    fn folders(&self) -> Vec<PathBuf> {
        let mut folders = vec![self.folder.clone()];
        for place in self.places.lock().iter().flatten() {
            if !folders.contains(&place.folder) {
                folders.push(place.folder.clone());
            }
        }
        folders
    }

    /// The folder file `index` is in now.
    #[cfg(test)]
    pub(crate) fn folder_of(&self, index: usize) -> Option<PathBuf> {
        Some(self.places.lock().get(index)?.as_ref()?.folder.clone())
    }

    fn new_slots(&self, count: usize) -> Arc<Slots> {
        let slots = Arc::new((0..count).map(|_| RwLock::new(Slot::Shut)).collect());
        *self.open.lock() = Arc::downgrade(&slots);
        slots
    }

    /// Where `len` bytes at `offset` of file `index` are in the file on disk: the same place,
    /// but for a file deleted from the disk (issue #34). An error for bytes that are gone: a
    /// read of them never gives others.
    fn place_in_file(&self, index: usize, offset: u64, len: usize) -> anyhow::Result<u64> {
        match self.kept.get(&index) {
            None => Ok(offset),
            Some((kept, length)) => kept
                .place(*length, offset, len as u64)
                .context("the file was deleted from the disk"),
        }
    }

    /// Whichever of its names the file has on disk, if any. What is kept of a deleted one has one.
    fn find(&self, place: &Place) -> anyhow::Result<Option<PathBuf>> {
        if place.kept.is_some() {
            let full = place.full();
            return Ok(full.try_exists()?.then_some(full));
        }
        let mut found: Option<PathBuf> = None;
        for name in names_of(&place.full(), &self.endings.lock()) {
            if !name.try_exists()? {
                continue;
            }
            if let Some(first) = &found {
                bail!(
                    "Both {} and {} exist. Move one of them away first",
                    first.display(),
                    name.display()
                );
            }
            found = Some(name);
        }
        Ok(found)
    }

    /// Issue #32: the length of file `index` on the disk now, under either of its names; None
    /// when it is under neither. Where it is is noted, as `find` notes it for a read. A drive
    /// that is not connected (or a share that does not answer) is an error, never a file that
    /// is not there: its pieces would be forgotten.
    fn length_on_disk(&self, index: usize) -> anyhow::Result<Option<u64>> {
        let mut places = self.places.lock();
        let place = places
            .get_mut(index)
            .and_then(Option::as_mut)
            .context("no such file")?;
        let volume = volume_root(&place.folder);
        ensure!(
            volume.is_dir(),
            "Could not open {}. Is its drive connected?",
            place.folder.display()
        );
        place.on_disk = self.find(place)?;
        let Some(path) = &place.on_disk else {
            ensure_reachable(&place.full())?;
            return Ok(None);
        };
        let meta = std::fs::metadata(path)
            .with_context(|| format!("Could not check {}", path.display()))?;
        ensure!(meta.is_file(), "{} is not a file", path.display());
        Ok(Some(match place.kept {
            Some(kept) => kept.whole_length(place.length, meta.len()),
            None => meta.len(),
        }))
    }

    fn open_for_reading(&self, index: usize) -> anyhow::Result<File> {
        // Held while opening, so that a rename (`sync_names`) does not move the file away.
        let mut places = self.places.lock();
        let place = places
            .get_mut(index)
            .and_then(Option::as_mut)
            .context("no such file")?;
        if place.on_disk.is_none() {
            place.on_disk = self.find(place)?;
        }
        let path = place.on_disk.as_ref().context("the file is not there yet")?;
        File::open(path).with_context(|| format!("Could not open {}", path.display()))
    }

    /// Opens the file for writing. A file that was never there is created. One that was there
    /// and is gone (deleted or moved by hand) is made anew only `after_check`, which counted its
    /// pieces as missing; later they would pass for downloaded in a new empty file.
    fn open_for_writing(&self, index: usize, after_check: bool) -> anyhow::Result<File> {
        let mut places = self.places.lock();
        let place = places
            .get_mut(index)
            .and_then(Option::as_mut)
            .context("no such file")?;
        if place.on_disk.is_none() {
            place.on_disk = self.find(place)?;
        }
        let known = place.on_disk.is_some();
        let path = match &place.on_disk {
            Some(path) => path.clone(),
            None => {
                // A new file gets the ending while the option is on.
                let full = place.full();
                if place.kept.is_none() && self.incomplete_ext.load(Ordering::SeqCst) {
                    with_incomplete_ext(&full, &self.endings.lock().now)
                } else {
                    full
                }
            }
        };
        if !known || after_check {
            let dir = path.parent().context("bug: no parent")?;
            std::fs::create_dir_all(dir)
                .with_context(|| format!("Could not create {}", dir.display()))?;
        }
        // A download always resumes over its own files (`AddTorrentOptions::overwrite`).
        let file = match OpenOptions::new()
            .create(!known || after_check)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if known && !after_check && e.kind() == std::io::ErrorKind::NotFound => {
                bail!(
                    "{} is gone from the disk. Check the files again to download it once more",
                    path.display()
                );
            }
            Err(e) => {
                return Err(e).with_context(|| format!("Could not open {}", path.display()));
            }
        };
        if let Some(kept) = place.kept {
            // Both ends have their place in it from the start: `length_on_disk` goes by its size.
            if file.metadata()?.len() < kept.stored() {
                file.set_len(kept.stored())?;
            }
            hide_kept_folder(&place.folder);
            place.on_disk = Some(path);
            return Ok(file);
        }
        #[cfg(windows)]
        if !place.preallocated {
            librqbit::storage::filesystem::mark_file_sparse(&file);
        }
        place.on_disk = Some(path);
        Ok(file)
    }

    fn written(&self, index: usize) {
        if let Some(unflushed) = self.unflushed.get(index) {
            unflushed.store(true, Ordering::Release);
        }
    }

    /// Brings what was written since the last call from Windows' cache to the disk itself. The
    /// saved list of checked pieces is written after it, so that after a power cut it never
    /// vouches for data that did not reach the disk.
    pub(crate) fn flush_data(&self) -> anyhow::Result<()> {
        let mut in_drive_cache = self.in_drive_cache.lock();
        let mut last = None;
        for index in 0..self.unflushed.len() {
            if self.send_to_drive(index, &mut in_drive_cache)? {
                last = Some(index);
            }
        }
        if *in_drive_cache {
            // One flush of any file empties the cache of the drive, which all of them share:
            // with many small files that costs a small part of a flush of each.
            let file = last
                .into_iter()
                .chain(0..self.unflushed.len())
                .find_map(|index| self.flush_handle(index).ok().flatten());
            match file {
                Some(file) => file.sync_data().context("Could not flush the drive's cache")?,
                // No file is left there, or each is in use in a way that does not let us.
                None => bail!("Could not flush the drive's cache"),
            }
            *in_drive_cache = false;
        }
        Ok(())
    }

    /// Sends what was written to the file to its drive. False when there was nothing to send.
    fn send_to_drive(&self, index: usize, in_drive_cache: &mut bool) -> anyhow::Result<bool> {
        if !self.unflushed[index].swap(false, Ordering::AcqRel) {
            return Ok(false);
        }
        match self.flush_handle(index).and_then(|file| match file {
            Some(file) => Ok(Some(send_to_drive(&file)?)),
            None => Ok(None),
        }) {
            Ok(None) => Ok(false),
            Ok(Some(())) => {
                *in_drive_cache = true;
                Ok(true)
            }
            Err(e) => {
                self.unflushed[index].store(true, Ordering::Release);
                Err(e).context("Could not flush the downloaded data to the disk")
            }
        }
    }

    /// A handle of its own to flush the file with, so that reads, writes and a pause do not wait
    /// for the disk. None when the file is gone: the next check finds that.
    fn flush_handle(&self, index: usize) -> anyhow::Result<Option<File>> {
        if let Some(slots) = self.open.lock().upgrade()
            && let Some(slot) = slots.get(index)
            && let Slot::Open {
                file,
                writable: true,
            } = &*slot.read()
        {
            return Ok(Some(file.try_clone()?));
        }
        // Flushing any handle flushes all the cached data of the file.
        let places = self.places.lock();
        let Some(path) = places
            .get(index)
            .and_then(Option::as_ref)
            .and_then(|p| p.on_disk.as_ref())
        else {
            return Ok(None);
        };
        match OpenOptions::new().write(true).open(path) {
            Ok(file) => Ok(Some(file)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("Could not open {}", path.display())),
        }
    }

    /// The complete files still open for writing. `progress` is the bytes each file has.
    pub(crate) fn to_settle(&self, progress: &[u64]) -> Vec<usize> {
        let Some(slots) = self.open.lock().upgrade() else {
            return Vec::new();
        };
        let places = self.places.lock();
        places
            .iter()
            .enumerate()
            .filter(|(index, place)| {
                let complete = place.as_ref().is_some_and(|p| {
                    progress.get(*index).is_some_and(|&have| have >= p.length)
                });
                complete
                    && slots.get(*index).and_then(|s| s.try_read()).is_some_and(|s| {
                        matches!(*s, Slot::Open { writable: true, .. })
                    })
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Closes these complete files; they open again for reading. While a program holds a file
    /// open for writing, Windows does not run it, mount it, or give it to a program that wants
    /// it unchanged. Waits for the disk: not on an async thread.
    pub(crate) fn settle(&self, files: &[usize]) {
        if self.settling.swap(true, Ordering::AcqRel) {
            return;
        }
        for &index in files {
            let sent = self.send_to_drive(index, &mut self.in_drive_cache.lock());
            if let Err(e) = sent {
                tracing::debug!("{e:#}");
                continue;
            }
            let Some(slots) = self.open.lock().upgrade() else {
                break;
            };
            if let Some(slot) = slots.get(index) {
                let mut slot = slot.write();
                if matches!(*slot, Slot::Open { writable: true, .. })
                    && !self.unflushed[index].load(Ordering::Acquire)
                {
                    *slot = Slot::Shut;
                }
            }
        }
        self.settling.store(false, Ordering::Release);
    }

    /// Gives every file the name it should have now: its name and the ending (`Endings::now`)
    /// while it is incomplete and the option is on, its own name otherwise. `progress` is the
    /// bytes each file has. Returns what could not be renamed.
    #[cfg(test)]
    pub(crate) fn sync_names(&self, progress: &[u64]) -> Vec<String> {
        self.sync_names_but(progress, |_| false)
    }

    /// `sync_names`, the files `keep` names left with the name they have.
    pub(crate) fn sync_names_but(
        &self,
        progress: &[u64],
        keep: impl Fn(usize) -> bool,
    ) -> Vec<String> {
        let ext = self.incomplete_ext.load(Ordering::SeqCst);
        let mut problems = Vec::new();
        let mut places = self.places.lock();
        let suffix = self.endings.lock().now.clone();
        for (index, place) in places.iter_mut().enumerate() {
            let Some(place) = place.as_mut().filter(|p| p.kept.is_none()) else {
                continue;
            };
            let Some(current) = &place.on_disk else {
                continue;
            };
            let Some(&have) = progress.get(index).filter(|_| !keep(index)) else {
                continue;
            };
            // In its own folder: a file kept elsewhere for now is never pulled back by a rename.
            let full = place.full();
            let wanted = if ext && have < place.length {
                with_incomplete_ext(&full, &suffix)
            } else {
                full
            };
            if *current == wanted {
                continue;
            }
            if std::fs::symlink_metadata(&wanted).is_ok() {
                problems.push(format!(
                    "Could not rename {}: {} already exists",
                    current.display(),
                    wanted.display()
                ));
                continue;
            }
            match rename_noreplace(current, &wanted) {
                Ok(()) => {
                    place.on_disk = Some(wanted);
                    self.mark_changed();
                }
                Err(e) => problems.push(format!(
                    "Could not rename {} to {}: {e}",
                    current.display(),
                    wanted.display()
                )),
            }
        }
        problems
    }

    /// Moves file `index` to `rel` inside its folder, on disk too (keeping its ending, if it has
    /// one). The storage may not have opened it yet (a paused or queued download
    /// after a restart): then whichever of its names is on disk moves. Returns the old and the
    /// new place on disk when a file was moved.
    pub(crate) fn rename(
        &self,
        index: usize,
        rel: &Path,
    ) -> anyhow::Result<Option<(PathBuf, PathBuf)>> {
        let mut places = self.places.lock();
        let endings = self.endings.lock().clone();
        let place = places
            .get_mut(index)
            .and_then(Option::as_mut)
            .context("No such file in the torrent")?;
        if place.kept.is_some() {
            // What is kept of a deleted file is named by the torrent, not by the file.
            return Ok(None);
        }
        let moved = match place.on_disk.clone() {
            Some(current) => {
                let full = place.folder.join(rel);
                let target = match ending_of(&current, &place.full(), &endings) {
                    Some(ending) => with_incomplete_ext(&full, ending),
                    None => full,
                };
                rename_file(&current, &target)?;
                place.on_disk = Some(target.clone());
                Some((current, target))
            }
            None => {
                let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
                for (from, to) in names_of(&place.full(), &endings)
                    .into_iter()
                    .zip(names_of(&place.folder.join(rel), &endings))
                {
                    if std::fs::symlink_metadata(&from).is_err() {
                        continue;
                    }
                    if let Err(e) = rename_file(&from, &to) {
                        for (from, to) in moved.iter().rev() {
                            let _ = rename_noreplace(to, from);
                        }
                        return Err(e);
                    }
                    moved.push((from, to));
                }
                moved.into_iter().next()
            }
        };
        place.rel = rel.to_owned();
        self.mark_changed();
        Ok(moved)
    }
}

/// The ending of unfinished files `path` has, when it is one of the names of the file `full`.
fn ending_of<'a>(path: &Path, full: &Path, endings: &'a Endings) -> Option<&'a str> {
    endings.all().find(|e| path == with_incomplete_ext(full, e))
}

/// Another ending of unfinished files (issue #37, `engine/endings.rs`).
impl DiskLayout {
    pub(crate) fn endings(&self) -> Endings {
        self.endings.lock().clone()
    }

    /// Whether `chosen` is to be offered to this download: it has another ending, and did not
    /// refuse this one.
    pub(crate) fn wants_ending(&self, chosen: &str) -> bool {
        self.endings.lock().now != chosen && self.refused.lock().as_deref() != Some(chosen)
    }

    /// It has files the ending is for. Of a `finished` download those are only skipped files
    /// that are on the disk in part.
    pub(crate) fn has_unfinished(&self, progress: &[u64], finished: bool) -> bool {
        self.places.lock().iter().zip(progress).any(|(place, have)| {
            place.as_ref().is_some_and(|p| {
                p.kept.is_none() && *have < p.length && (!finished || p.on_disk.is_some())
            })
        })
    }

    pub(crate) fn refuse_ending(&self, chosen: &str) {
        *self.refused.lock() = Some(chosen.to_owned());
    }

    /// The first file in the download's folders that has a name one of its own files would get
    /// with `ending` and is not that file: with it there, the ending cannot be taken, for the
    /// two would be one name.
    pub(crate) fn in_the_way_of(&self, ending: &str) -> anyhow::Result<Option<PathBuf>> {
        for place in self.places.lock().iter().flatten().filter(|p| p.kept.is_none()) {
            let name = with_incomplete_ext(&place.full(), ending);
            if place.on_disk.as_ref() == Some(&name) {
                continue;
            }
            match std::fs::symlink_metadata(&name) {
                Ok(_) => return Ok(Some(name)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(e).with_context(|| format!("Could not check {}", name.display()));
                }
            }
        }
        Ok(None)
    }

    /// The endings from now on. No file is renamed here: `sync_names` does it, and until then a
    /// file is found by any of them.
    pub(crate) fn set_endings(&self, endings: Endings) {
        // Not while a name is looked for or a file is renamed.
        let _places = self.places.lock();
        *self.endings.lock() = endings;
    }

    /// No file of the download has an ending from before (`Endings::before`) any more. One deleted
    /// from the disk (issue #34) may come back out of the Recycle Bin with the ending it had then.
    pub(crate) fn past_endings_gone(&self) -> bool {
        if !self.kept.is_empty() {
            return false;
        }
        let places = self.places.lock();
        let endings = self.endings.lock();
        places.iter().flatten().all(|place| {
            let full = place.full();
            endings.before.iter().all(|e| {
                let name = with_incomplete_ext(&full, e);
                place.on_disk.as_ref() != Some(&name)
                    && (place.on_disk.is_some()
                        || std::fs::symlink_metadata(&name)
                            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound))
            })
        })
    }
}

/// Folders a rename into acts as if they were on another drive: the copy is tested so.
#[cfg(test)]
pub(crate) static OTHER_DRIVE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Files in another folder than the torrent's (`Seed::split`).
impl DiskLayout {
    /// Moves file `index` from `src` to `dst`, which is in `folder`, while nothing can open it
    /// by its old name: a complete file going to its place while the download goes on. Its
    /// handle stays good (the same file). False, and nothing done, when the two are on
    /// different drives: then it is copied, and `moved_to` points here at the copy.
    pub(crate) fn rename_to(
        &self,
        index: usize,
        src: &Path,
        dst: &Path,
        folder: &Path,
    ) -> anyhow::Result<bool> {
        let mut places = self.places.lock();
        let endings = self.endings.lock().clone();
        let place = places
            .get_mut(index)
            .and_then(Option::as_mut)
            .context("No such file in the torrent")?;
        // By its own name, or by the name of a file not complete when nothing writes it.
        let full = place.full();
        let ending = ending_of(src, &full, &endings);
        ensure!(
            place.on_disk.as_deref().is_none_or(|p| p == src) && (src == full || ending.is_some()),
            "{} is not where the download has it",
            src.display()
        );
        let place_there = folder.join(&place.rel);
        ensure!(
            dst == match ending {
                Some(ending) => with_incomplete_ext(&place_there, ending),
                None => place_there,
            },
            "bug: {} is not the place of {}",
            dst.display(),
            src.display()
        );
        if let Some(dir) = dst.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("Could not create {}", dir.display()))?;
        }
        #[cfg(test)]
        if OTHER_DRIVE.lock().iter().any(|d| dst.starts_with(d)) {
            return Ok(false);
        }
        match rename_noreplace(src, dst) {
            Ok(()) => {
                place.folder = folder.to_owned();
                place.on_disk = Some(dst.to_owned());
                self.mark_changed();
                Ok(true)
            }
            Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                bail!("{} already exists", dst.display())
            }
            Err(e) => Err(e).with_context(|| format!("Could not move {}", src.display())),
        }
    }

    /// File `index` is read from `dst` in `folder` from now on: a copy of the one it was. The
    /// handle of the old one is closed; the next read opens the copy.
    pub(crate) fn moved_to(&self, index: usize, dst: &Path, folder: &Path) {
        // A copy: its bytes were never hashed (issue #21). Counted before the switch, and again
        // with the old handle shut, so no read of the copy passes for one of the original.
        self.mark_changed();
        {
            let mut places = self.places.lock();
            if let Some(place) = places.get_mut(index).and_then(Option::as_mut) {
                place.folder = folder.to_owned();
                place.on_disk = Some(dst.to_owned());
            }
        }
        if let Some(slots) = self.open.lock().upgrade()
            && let Some(slot) = slots.get(index)
        {
            let mut slot = slot.write();
            if matches!(*slot, Slot::Open { .. }) {
                *slot = Slot::Shut;
            }
            self.mark_changed();
        } else {
            self.mark_changed();
        }
    }

    /// The complete files with their final name in a folder other than `home`, with that
    /// folder. `progress` is the bytes each file has.
    pub(crate) fn complete_elsewhere(&self, progress: &[u64], home: &Path) -> Vec<(usize, PathBuf)> {
        self.places
            .lock()
            .iter()
            .enumerate()
            .filter_map(|(index, place)| {
                let place = place.as_ref()?;
                let have = *progress.get(index)?;
                (have >= place.length
                    && place.kept.is_none()
                    && place.folder != home
                    && place.on_disk.as_ref() == Some(&place.full()))
                .then(|| (index, place.folder.clone()))
            })
            .collect()
    }

    /// Files not on disk yet are to be made in `folder`. Refused when one is on the disk in
    /// either place: then nothing changes. One whose place is `folder` already stays as it is.
    pub(crate) fn place_new(&self, files: &[usize], folder: &Path) -> anyhow::Result<()> {
        let mut places = self.places.lock();
        for &index in files {
            let Some(place) = places.get(index).and_then(Option::as_ref) else {
                continue;
            };
            if place.folder == folder {
                continue;
            }
            let there = Place {
                folder: folder.to_owned(),
                rel: place.rel.clone(),
                length: place.length,
                kept: place.kept,
                on_disk: None,
                preallocated: false,
            };
            for at in [place, &there] {
                ensure!(
                    place.on_disk.is_none() && self.find(at)?.is_none(),
                    "{} is on the disk already",
                    at.full().display()
                );
            }
        }
        for &index in files {
            if let Some(place) = places.get_mut(index).and_then(Option::as_mut) {
                place.folder = folder.to_owned();
            }
        }
        self.mark_changed();
        Ok(())
    }
}

/// Writes the file's data from Windows' cache to its drive, without the much slower order to
/// the drive to empty its own cache.
#[cfg(windows)]
fn send_to_drive(file: &File) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::{
        Wdk::Storage::FileSystem::NtFlushBuffersFileEx, Win32::System::IO::IO_STATUS_BLOCK,
    };
    /// ntifs.h: write the data and the metadata, do not send the drive a SYNC.
    const FLUSH_FLAGS_NO_SYNC: u32 = 2;
    let mut status = IO_STATUS_BLOCK::default();
    // SAFETY: the File owns the live handle, `status` is writable throughout the call, and no
    // parameters are passed.
    let code = unsafe {
        NtFlushBuffersFileEx(
            file.as_raw_handle(),
            FLUSH_FLAGS_NO_SYNC,
            std::ptr::null(),
            0,
            &mut status,
        )
    };
    if code >= 0 {
        return Ok(());
    }
    // A file system that does not know the flag.
    file.sync_data()
}

/// macOS: `fsync` sends the data to the drive; only `F_FULLFSYNC` (what `sync_data` is there)
/// also orders the drive to empty its cache.
#[cfg(target_os = "macos")]
fn send_to_drive(file: &File) -> std::io::Result<()> {
    use std::os::fd::AsRawFd as _;
    // SAFETY: the File owns the live descriptor.
    if unsafe { libc::fsync(file.as_raw_fd()) } == 0 {
        return Ok(());
    }
    file.sync_data()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn send_to_drive(file: &File) -> std::io::Result<()> {
    file.sync_data()
}

/// Gives the file its size and the room for it on the drive. Windows does both with the size;
/// elsewhere a size alone makes a sparse file.
pub(crate) fn set_len_with_room(file: &File, length: u64) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::os::{fd::AsRawFd as _, unix::fs::MetadataExt as _};
        let has = file.metadata()?.blocks() * 512;
        if length > has {
            let mut want = libc::fstore_t {
                fst_flags: libc::F_ALLOCATECONTIG | libc::F_ALLOCATEALL,
                fst_posmode: libc::F_PEOFPOSMODE,
                fst_offset: 0,
                fst_length: i64::try_from(length - has).unwrap_or(i64::MAX),
                fst_bytesalloc: 0,
            };
            // SAFETY: the File owns the live descriptor and `want` outlives both calls.
            let given = unsafe {
                libc::fcntl(file.as_raw_fd(), libc::F_PREALLOCATE, &raw mut want) == 0 || {
                    want.fst_flags = libc::F_ALLOCATEALL; // not in one piece
                    libc::fcntl(file.as_raw_fd(), libc::F_PREALLOCATE, &raw mut want) == 0
                }
            };
            if !given {
                let e = std::io::Error::last_os_error();
                // exFAT and network drives do not know it: the size alone, as before.
                if e.kind() == std::io::ErrorKind::StorageFull {
                    return Err(e);
                }
            }
        }
    }
    file.set_len(length)
}

/// Whether the file can have parts that were never written and take no room.
pub(crate) fn is_sparse(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SPARSE_FILE;
        meta.file_attributes() & FILE_ATTRIBUTE_SPARSE_FILE != 0
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::MetadataExt as _;
        meta.blocks() * 512 < meta.len()
    }
}

/// How a file of `length` lies under a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Lies {
    /// Not there, or of another size.
    Not,
    /// It has the size and parts nobody wrote: as a file only begun, though a copy on a drive that
    /// saves room looks like that too.
    WithHoles,
    Whole,
}

pub(crate) fn lies(path: &Path, length: u64) -> Lies {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() && m.len() == length => {
            if is_sparse(&m) && room_taken(path, length) < length {
                Lies::WithHoles
            } else {
                Lies::Whole
            }
        }
        _ => Lies::Not,
    }
}

#[cfg(windows)]
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// The room a file of `length` takes: less than its length when it is sparse.
pub(crate) fn room_taken(path: &Path, length: u64) -> u64 {
    #[cfg(windows)]
    if std::fs::metadata(path).is_ok_and(|m| is_sparse(&m)) {
        use windows_sys::Win32::Storage::FileSystem::{GetCompressedFileSizeW, INVALID_FILE_SIZE};
        let mut high = 0;
        // SAFETY: the path ends with a 0 and `high` is writable.
        let low = unsafe { GetCompressedFileSizeW(wide(path).as_ptr(), &mut high) };
        if low != INVALID_FILE_SIZE {
            return length.min((u64::from(high) << 32) | u64::from(low));
        }
    }
    #[cfg(not(windows))]
    if let Ok(meta) = std::fs::metadata(path) {
        use std::os::unix::fs::MetadataExt as _;
        return length.min(meta.blocks() * 512);
    }
    length
}

/// A drive as a file manager shows it, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskRoom {
    /// What is left for us.
    pub free: u64,
    pub total: u64,
}

/// The room left for us on the drive of an existing folder.
pub fn free_room(folder: &Path) -> Option<u64> {
    disk_room(folder).map(|r| r.free)
}

/// The drive of an existing folder: how big it is and how much is left. Waits for the drive.
pub fn disk_room(folder: &Path) -> Option<DiskRoom> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let (mut free, mut total) = (0, 0);
        // SAFETY: the path ends with a 0, both numbers are writable, the third is not asked for.
        let known = unsafe {
            GetDiskFreeSpaceExW(wide(folder).as_ptr(), &mut free, &mut total, std::ptr::null_mut())
        } != 0;
        known.then_some(DiskRoom { free, total })
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let path = std::ffi::CString::new(folder.as_os_str().as_bytes()).ok()?;
        // `statfs`, not `statvfs`: the latter counts blocks in 32 bits here.
        // SAFETY: all zeros is a valid statfs, the path ends with a 0.
        let mut s: libc::statfs = unsafe { std::mem::zeroed() };
        let known = unsafe { libc::statfs(path.as_ptr(), &raw mut s) } == 0;
        let bytes = |blocks: u64| blocks.saturating_mul(u64::from(s.f_bsize));
        known.then(|| DiskRoom { free: bytes(s.f_bavail), total: bytes(s.f_blocks) })
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let path = std::ffi::CString::new(folder.as_os_str().as_bytes()).ok()?;
        // SAFETY: all zeros is a valid `statvfs`, and `path` is NUL-terminated.
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        let known = unsafe { libc::statvfs(path.as_ptr(), &raw mut s) } == 0;
        known.then(|| {
            let block = if s.f_frsize > 0 { s.f_frsize } else { s.f_bsize };
            let bytes = |blocks: u64| blocks.saturating_mul(block);
            DiskRoom { free: bytes(s.f_bavail), total: bytes(s.f_blocks) }
        })
    }
}

/// "1.5 GB" for a message.
pub(crate) fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000. && unit + 1 < UNITS.len() {
        value /= 1024.;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// The destination can appear after preflight. Ask the system to check at the rename itself.
#[cfg(windows)]
pub fn rename_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

    fn wide(path: &Path) -> std::io::Result<Vec<u16>> {
        let mut units: Vec<_> = path.as_os_str().encode_wide().collect();
        if units.contains(&0) {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        if units.len() >= 248
            && let (Some(dir), Some(name)) = (path.parent(), path.file_name())
        {
            // Canonical Windows paths use the extended-length prefix. The destination
            // itself must not exist, so only resolve its parent.
            units = dir
                .canonicalize()?
                .join(name)
                .as_os_str()
                .encode_wide()
                .collect();
        }
        units.push(0);
        Ok(units)
    }
    let (from, to) = (wide(from)?, wide(to)?);
    // SAFETY: both UTF-16 buffers are NUL-terminated and live through the call.
    // No MOVEFILE_REPLACE_EXISTING and no implicit copy across volumes.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn rename_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::{ffi::OsStrExt as _, fs::MetadataExt as _};
    let c = |p: &Path| {
        std::ffi::CString::new(p.as_os_str().as_bytes())
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))
    };
    let (c_from, c_to) = (c(from)?, c(to)?);
    // SAFETY: both paths end with a 0 and live through the call.
    if unsafe { libc::renamex_np(c_from.as_ptr(), c_to.as_ptr(), libc::RENAME_EXCL) } == 0 {
        return Ok(());
    }
    let e = std::io::Error::last_os_error();
    let same_file = || {
        let id = |p: &Path| std::fs::symlink_metadata(p).map(|m| (m.dev(), m.ino()));
        id(from).is_ok_and(|a| id(to).is_ok_and(|b| a == b))
    };
    match e.raw_os_error() {
        // Only the case changes: the "other" file is this one.
        Some(libc::EEXIST) if same_file() => std::fs::rename(from, to),
        // A drive that cannot promise it (exFAT, a network share).
        Some(libc::ENOTSUP | libc::EINVAL) => {
            if std::fs::symlink_metadata(to).is_ok() {
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            std::fs::rename(from, to)
        }
        _ => Err(e),
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn rename_noreplace(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::hard_link(from, to)?;
    if let Err(e) = std::fs::remove_file(from) {
        let _ = std::fs::remove_file(to);
        return Err(e);
    }
    Ok(())
}

/// Renames a file, making its folder first. Never over another file; a change of case only
/// is allowed (the same file on Windows and macOS).
pub(crate) fn rename_file(from: &Path, to: &Path) -> anyhow::Result<()> {
    let same_file = from.to_string_lossy().to_lowercase() == to.to_string_lossy().to_lowercase();
    if !same_file && std::fs::symlink_metadata(to).is_ok() {
        bail!("{} already exists", to.display());
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("Could not create {}", dir.display()))?;
    }
    rename_noreplace(from, to)
        .with_context(|| format!("Could not rename {} to {}", from.display(), to.display()))
}

/// Removes the folders under `root` that held `rels` and are empty now (deepest first).
pub(crate) fn remove_empty_parents(root: &Path, rels: impl IntoIterator<Item = impl AsRef<Path>>) {
    let mut dirs: Vec<PathBuf> = rels
        .into_iter()
        .flat_map(|rel| {
            rel.as_ref()
                .ancestors()
                .skip(1)
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| root.join(p))
                .collect::<Vec<_>>()
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in dirs {
        // Fails on a folder that still holds something: it stays.
        let _ = std::fs::remove_dir(dir);
    }
}

/// Makes `DiskStorage`s over one `DiskLayout`. It counts as a filesystem storage, so the
/// session keeps its fast-resume data.
#[derive(Clone)]
pub(crate) struct DiskStorageFactory {
    layout: Arc<DiskLayout>,
}

impl DiskStorageFactory {
    pub(crate) fn new(layout: Arc<DiskLayout>) -> Self {
        Self { layout }
    }
}

impl StorageFactory for DiskStorageFactory {
    type Storage = DiskStorage;

    fn create(
        &self,
        _shared: &ManagedTorrentShared,
        _metadata: &TorrentMetadata,
    ) -> anyhow::Result<DiskStorage> {
        Ok(DiskStorage {
            layout: self.layout.clone(),
            slots: Arc::new(Vec::new()),
            checked: false,
        })
    }

    fn is_type_id(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<Self>() || type_id == TypeId::of::<FilesystemStorageFactory>()
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

pub(crate) struct DiskStorage {
    layout: Arc<DiskLayout>,
    /// By torrent file index.
    slots: Arc<Slots>,
    /// False until the check of the files is over (the storage that ran it is then replaced).
    checked: bool,
}

impl DiskStorage {
    fn slot(&self, index: usize) -> anyhow::Result<&RwLock<Slot>> {
        self.slots.get(index).context("no such file")
    }

    /// Runs `f` on the file, opened for reading if it is not open yet.
    fn read<R>(
        &self,
        file_id: usize,
        f: impl FnOnce(&File) -> anyhow::Result<R>,
    ) -> anyhow::Result<R> {
        let lock = self.slot(file_id)?;
        let mut slot = lock.read();
        if matches!(*slot, Slot::Shut) {
            drop(slot);
            let mut open = lock.write();
            if matches!(*open, Slot::Shut) {
                *open = Slot::Open {
                    file: self.layout.open_for_reading(file_id)?,
                    writable: false,
                };
            }
            slot = RwLockWriteGuard::downgrade(open);
        }
        let Slot::Open { file, .. } = &*slot else {
            bail!("the file is closed");
        };
        f(file)
    }

    /// Runs `f` on the file, opened for writing.
    fn write<R>(
        &self,
        index: usize,
        f: impl FnOnce(&File) -> anyhow::Result<R>,
    ) -> anyhow::Result<R> {
        let lock = self.slot(index)?;
        let mut slot = lock.read();
        if !matches!(*slot, Slot::Open { writable: true, .. }) {
            drop(slot);
            let mut open = lock.write();
            match *open {
                Slot::Open { writable: true, .. } => {}
                Slot::Gone => bail!("the file is closed"),
                _ => {
                    *open = Slot::Open {
                        file: self.layout.open_for_writing(index, !self.checked)?,
                        writable: true,
                    }
                }
            }
            slot = RwLockWriteGuard::downgrade(open);
        }
        let Slot::Open { file, .. } = &*slot else {
            bail!("the file is closed");
        };
        f(file)
    }
}

impl TorrentStorage for DiskStorage {
    /// Finds the files that are there. Nothing is opened or created yet.
    fn init(
        &mut self,
        _shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<()> {
        // An unplugged drive must not pass for a download that has nothing yet: the check
        // would forget its pieces. Each folder its files are in.
        for folder in self.layout.folders() {
            ensure!(
                folder.ancestors().any(Path::is_dir),
                "Could not open {}. Is its drive connected?",
                folder.display()
            );
        }
        {
            // Found a moment ago by the engine: once, for the storage of the check.
            let found = self.layout.found.swap(false, Ordering::SeqCst);
            let mut places = self.layout.places.lock();
            for (index, info) in metadata.file_infos.iter().enumerate() {
                if info.attrs.padding {
                    continue;
                }
                let place = places
                    .get_mut(index)
                    .and_then(Option::as_mut)
                    .with_context(|| format!("bug: no place for file {index}"))?;
                if !found {
                    place.on_disk = self.layout.find(place)?;
                }
            }
        }
        self.slots = self.layout.new_slots(metadata.file_infos.len());
        Ok(())
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        let at = self.layout.place_in_file(file_id, offset, buf.len())?;
        self.read(file_id, |file| file.pread_exact(at, buf))
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        let at = self.layout.place_in_file(file_id, offset, buf.len())?;
        self.write(file_id, |file| file.pwrite_all(at, buf))?;
        self.layout.written(file_id);
        Ok(())
    }

    fn pwrite_all_vectored(
        &self,
        file_id: usize,
        offset: u64,
        bufs: [IoSlice<'_>; 2],
    ) -> anyhow::Result<usize> {
        if bufs.iter().all(|b| b.is_empty()) {
            return Ok(0);
        }
        let len = bufs.iter().map(|b| b.len()).sum();
        let at = self.layout.place_in_file(file_id, offset, len)?;
        let written = self.write(file_id, |file| file.pwrite_all_vectored(at, bufs))?;
        self.layout.written(file_id);
        Ok(written)
    }

    fn remove_file(&self, file_id: usize, _filename: &Path) -> anyhow::Result<()> {
        let path = self
            .layout
            .places
            .lock()
            .get(file_id)
            .and_then(Option::as_ref)
            .and_then(|p| p.on_disk.clone())
            .context("no such file")?;
        self.layout.mark_changed();
        Ok(std::fs::remove_file(path)?)
    }

    fn remove_directory_if_empty(&self, path: &Path) -> anyhow::Result<()> {
        for folder in self.layout.folders() {
            let path = folder.join(path);
            if path.is_dir() && std::fs::read_dir(&path)?.next().is_none() {
                std::fs::remove_dir(&path)?;
            }
        }
        Ok(())
    }

    /// Called for every wanted file once the torrent is checked, and for a file chosen later.
    /// Preallocated files get their clusters now; the others are sparse, as rqbit's own storage
    /// makes them.
    fn ensure_file_length(&self, file_id: usize, length: u64) -> anyhow::Result<()> {
        if self.layout.kept.contains_key(&file_id) {
            // Deleted: nobody downloads it, and what is kept of it has the size it needs.
            return Ok(());
        }
        {
            let mut places = self.layout.places.lock();
            let place = places
                .get_mut(file_id)
                .and_then(Option::as_mut)
                .context("no such file")?;
            place.preallocated = self.layout.preallocate;
            // A complete file, or one that got its size before: no need to open it for writing.
            if let Some(path) = &place.on_disk
                && std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == length)
            {
                return Ok(());
            }
        }
        let reserve = self.layout.preallocate;
        // Another size, other bytes (issue #21): counted before and after, so a hash that read
        // the file meanwhile counts for nothing.
        self.layout.mark_changed();
        let sized = self.write(file_id, |file| {
            if reserve {
                set_len_with_room(file, length)?;
            } else {
                file.set_len(length)?;
            }
            Ok(())
        });
        self.layout.mark_changed();
        sized
    }

    fn data_flusher(&self) -> Option<librqbit::storage::DataFlusher> {
        let layout = self.layout.clone();
        Some(Arc::new(move || layout.flush_data()))
    }

    fn length_on_disk(&self, file_id: usize) -> anyhow::Result<Option<u64>> {
        let there = self.layout.length_on_disk(file_id)?;
        if there.is_none() {
            // Deleted by hand and still open here, it would take what is written next, and
            // vanish with it (issue #32): the next write makes it anew.
            let mut slot = self.slot(file_id)?.write();
            if matches!(*slot, Slot::Open { .. }) {
                *slot = Slot::Shut;
            }
        }
        Ok(there)
    }

    fn gone_from_disk(&self, file_id: usize) -> Option<std::ops::Range<u64>> {
        let (kept, length) = self.layout.kept.get(&file_id)?;
        Some(kept.gone(*length))
    }

    /// Issue #37: by the open handle, which asks nothing of the disk.
    fn file_stamp(&self, file_id: usize) -> Option<librqbit::storage::FileStamp> {
        self.read(file_id, |file| Ok(librqbit::storage::FileStamp::of(file)))
            .ok()?
    }

    /// Issue #21: the layout's count of renames, moves, copies, changes of size and removals.
    fn files_changed(&self) -> u64 {
        self.layout.changed.load(Ordering::Acquire)
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        for slot in self.slots.iter() {
            // Waits for a read or a write under way; later ones are refused.
            *slot.write() = Slot::Gone;
        }
        Ok(Box::new(Self {
            layout: self.layout.clone(),
            slots: self.layout.new_slots(self.slots.len()),
            checked: true,
        }))
    }
}

#[cfg(test)]
mod tests;
