//! "Watch folders": a .torrent that lands in one of the chosen folders goes to Intake on its
//! own, like rqbit's --watch-folder. Each folder can have its own download folder, category,
//! "start paused" and content layout (qBittorrent's watched folder options). Afterwards the
//! file is renamed to `.added` / `.error` so it is taken only once, or deleted as Settings →
//! Downloads says ("Delete .torrent files afterwards").

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use bolttorrent_core::{
    AddOptions, AddRequest, AddingSettings, EngineSettings, Kind, Source, TorrentFileAfter,
    WatchFolder, task::off_workers,
};

use crate::state::AppState;

#[cfg(windows)]
mod windows;

/// A .torrent that does not read is taken for a broken one when it has stood unchanged for this
/// long: a share, a sync program or a browser may still be writing it (issue #120).
const STILL_COMING: Duration = Duration::from_secs(60);

pub async fn run(state: Arc<AppState>) {
    let mut seen = Seen::default();
    while state.tasks.rest(Duration::from_secs(3)).await {
        let (on, dirs, folder) = {
            let s = state.settings.lock();
            (
                s.watch_enabled,
                s.watch_dirs.clone(),
                s.download_dir.clone(),
            )
        };
        if !on || dirs.is_empty() || !state.engine.snapshot().intake_link.is_up() {
            continue;
        }
        // The folder may be on a share that does not answer: asked away from the runtime (issue #100).
        off_workers(|| {
            seen.stuck.0.retain(|path, _| path.exists());
            seen.unread.0.retain(|path, _| path.exists());
        });
        let mut failed = Vec::new();
        for dir in &dirs {
            for path in off_workers(|| torrents_in(Path::new(dir))) {
                if state.tasks.are_stopping() {
                    return;
                }
                failed.extend(take(&state, &path, Path::new(dir), &folder, &mut seen).await);
            }
        }
        crate::notify::on_watch_failed(&state, &failed);
    }
}

/// What the rounds before found.
#[derive(Default)]
struct Seen {
    stuck: Stuck,
    unread: Unread,
    links: HashSet<PathBuf>,
}

/// Adds the file at `path` if it is ready, and puts it away. Its name when it was not added.
async fn take(state: &AppState, path: &Path, dir: &Path, folder: &str, seen: &mut Seen) -> Option<String> {
    let before = match off_workers(|| Watched::open(path)) {
        Ok(before) => before,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::InvalidInput && seen.links.insert(path.to_owned()) {
                tracing::warn!(
                    "Watch folder: {} is a link to another place and is left alone",
                    path.display()
                );
            }
            return None;
        }
    };
    // a file still being written waits for the next round; a browser makes an empty one first
    let age = before.metadata.modified().ok().and_then(|t| t.elapsed().ok());
    if before.metadata.len() == 0 || age.is_some_and(|age| age < Duration::from_secs(2)) {
        return None;
    }
    let settings = state.engine.snapshot().settings.clone();
    let after = settings.adding.watch_after;
    let before = off_workers(|| seen.stuck.still_new(path, before, after))?;
    if seen.unread.waits(path, &before) {
        return None;
    }
    let req = request(path, dir, folder, &settings);
    let result = state.engine.add_request(req).await;
    let mut failed = None;
    if let Err(e) = &result {
        let text = format!("{e:#}");
        if does_not_read(&text) && !seen.unread.is_broken(path, &before) {
            tracing::info!("Watch folder: {} is not a whole .torrent yet: {text}", path.display());
            return None;
        }
        tracing::warn!("Watch folder: could not add {}: {text}", path.display());
        if !text.contains("already in the list") {
            let name = path.file_name().unwrap_or_default();
            failed = Some(name.to_string_lossy().into_owned());
        }
    }
    seen.unread.0.remove(path);
    match off_workers(|| seen.stuck.put_away(path, before, result.is_ok(), after)) {
        Err(e) => {
            tracing::warn!("Watch folder: {e:#}. The file stays there and is not added again")
        }
        Ok(true) if result.is_ok() => tracing::info!("Watch folder: added {}", path.display()),
        Ok(_) => {}
    }
    failed
}

/// The engine's words for bytes that are no .torrent (`Metainfo::parse`): of half a file too.
fn does_not_read(text: &str) -> bool {
    ["Invalid .torrent file", "Corrupt .torrent file"].iter().any(|s| text.starts_with(s))
}

/// Files that did not read as a .torrent, as they were then, and since when they are so.
#[derive(Default)]
struct Unread(HashMap<PathBuf, (Mark, Instant)>);

impl Unread {
    /// Whether nothing has changed since it did not read, and it is too early to give it up.
    fn waits(&self, path: &Path, file: &Watched) -> bool {
        (self.0.get(path)).is_some_and(|(mark, since)| mark.is(file) && since.elapsed() < STILL_COMING)
    }

    /// It did not read, once more or for the first time: whether nobody is writing it any more.
    fn is_broken(&mut self, path: &Path, file: &Watched) -> bool {
        if let Some((mark, since)) = self.0.get(path)
            && mark.is(file)
        {
            return since.elapsed() >= STILL_COMING;
        }
        self.0.insert(path.to_owned(), (file.mark(), Instant::now()));
        false
    }
}

/// The .torrent files that lie in `dir`; none of a folder that cannot be read.
fn torrents_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(list) = std::fs::read_dir(dir) else { return Vec::new() };
    let is_torrent = |p: &PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("torrent"));
    list.flatten().map(|entry| entry.path()).filter(|p| is_torrent(p) && p.is_file()).collect()
}

/// Files that were taken but could not be renamed or deleted (a share without the right to, a
/// file some program holds), with whether the torrent was added. They are not taken again.
#[derive(Default)]
struct Stuck(HashMap<PathBuf, (Mark, bool)>);

impl Stuck {
    /// The file back when it is still to be added. One that was taken is only put away, if that
    /// works by now.
    fn still_new(
        &mut self,
        path: &Path,
        file: Watched,
        after: TorrentFileAfter,
    ) -> Option<Watched> {
        match self.0.get(path) {
            Some((mark, added)) if mark.is(&file) => {
                if finish(path, file, *added, after).is_ok() {
                    self.0.remove(path);
                }
                None
            }
            // another file under the same name
            Some(_) => {
                self.0.remove(path);
                Some(file)
            }
            None => Some(file),
        }
    }

    fn put_away(
        &mut self,
        path: &Path,
        file: Watched,
        added: bool,
        after: TorrentFileAfter,
    ) -> anyhow::Result<bool> {
        let mark = file.mark();
        let done = finish(path, file, added, after);
        if done.is_err() {
            self.0.insert(path.to_owned(), (mark, added));
        }
        done
    }
}

/// What a .torrent found in `dir` is added with: the folder's own options, else the defaults.
fn request(path: &Path, dir: &Path, download_dir: &str, settings: &EngineSettings) -> AddRequest {
    let adding: &AddingSettings = &settings.adding;
    let opts: WatchFolder = adding.watch_folder(dir).cloned().unwrap_or_default();
    // The engine refuses a category it does not have. One removed since must not stop the
    // folder: its torrents come without a category.
    let category = opts
        .category
        .as_deref()
        .and_then(|c| settings.categories.iter().find(|x| x.name == c));
    let category_dir = category.and_then(|x| x.folder.clone());
    let folder = opts
        .save_path
        .clone()
        .or(category_dir)
        .unwrap_or_else(|| PathBuf::from(download_dir));
    AddRequest {
        source: Source::File(path.to_owned()),
        kind: Kind::Intake,
        folder,
        only_files: None,
        start_paused: opts.start_paused.unwrap_or(adding.start_paused),
        ratio_limit: settings.default_ratio_limit,
        opts: AddOptions {
            layout: opts.layout,
            category: category.map(|c| c.name.clone()),
            // A folder of its own wins over automatic mode.
            auto_tmm: opts.save_path.is_some().then_some(false),
            ..AddOptions::default()
        },
    }
}

/// Only the desktop add command can request this. Reuse the watcher's identity checks,
/// but never rename a manual file, even when adding it fails.
pub(crate) struct ManualFile {
    path: PathBuf,
    before: Watched,
}

impl ManualFile {
    pub(crate) fn prepare(path: &Path, data: &Path) -> Option<Self> {
        if !path.extension()?.eq_ignore_ascii_case("torrent") {
            return None;
        }
        off_workers(|| {
            if !path.symlink_metadata().ok()?.is_file() {
                return None;
            }
            // Never clean up the engine's own copies, even through a directory link.
            let real = path.canonicalize().ok()?;
            if real.starts_with(data.canonicalize().ok()?.join("torrents")) {
                return None;
            }
            Some(Self { path: path.to_owned(), before: Watched::open(path).ok()? })
        })
    }

    pub(crate) fn delete(self) {
        let Self { path, before } = self;
        match off_workers(|| finish(&path, before, true, TorrentFileAfter::IfAdded)) {
            Ok(true) => {}
            Ok(false) => tracing::warn!("The original .torrent changed, leaving {} in place", path.display()),
            Err(e) => tracing::warn!("Could not delete the original .torrent: {e:#}"),
        }
    }
}

struct Watched {
    metadata: std::fs::Metadata,
    // Keeping the original handle alive also prevents reuse of its file ID during the add.
    #[cfg(windows)]
    original: windows::File,
}

/// What tells a file from another one of the same name, without keeping it open.
struct Mark {
    metadata: std::fs::Metadata,
    #[cfg(windows)]
    id: (u32, u32, u32),
}

impl Mark {
    fn is(&self, file: &Watched) -> bool {
        #[cfg(windows)]
        if self.id != file.original.id {
            return false;
        }
        file.unchanged(&self.metadata)
    }
}

impl Watched {
    fn mark(&self) -> Mark {
        Mark {
            metadata: self.metadata.clone(),
            #[cfg(windows)]
            id: self.original.id,
        }
    }

    fn open(path: &Path) -> std::io::Result<Self> {
        #[cfg(windows)]
        {
            let original = windows::File::open(path, false)?;
            Ok(Self {
                metadata: original.handle.metadata()?,
                original,
            })
        }
        #[cfg(not(windows))]
        {
            Ok(Self {
                metadata: path.metadata()?,
            })
        }
    }

    fn unchanged(&self, now: &std::fs::Metadata) -> bool {
        let before = &self.metadata;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if before.dev() != now.dev() || before.ino() != now.ino() {
                return false;
            }
        }
        now.len() == before.len()
            && now.modified().ok() == before.modified().ok()
            && now.created().ok() == before.created().ok()
    }
}

/// False leaves a replacement for the next scan, including in "always delete" mode.
fn finish(
    path: &Path,
    before: Watched,
    added: bool,
    after: TorrentFileAfter,
) -> anyhow::Result<bool> {
    #[cfg(windows)]
    let file = {
        let file = windows::File::open(path, true)?;
        if file.id != before.original.id || !before.unchanged(&file.handle.metadata()?) {
            return Ok(false);
        }
        file
    };
    #[cfg(not(windows))]
    if !before.unchanged(&path.metadata()?) {
        return Ok(false);
    }
    let delete = match after {
        TorrentFileAfter::Never => false,
        TorrentFileAfter::IfAdded => added,
        TorrentFileAfter::Always => true,
    };
    if delete {
        #[cfg(windows)]
        let result = file.delete();
        #[cfg(not(windows))]
        let result = std::fs::remove_file(path);
        result.map_err(|e| anyhow::anyhow!("could not delete {}: {e}", path.display()))?;
        return Ok(true);
    }
    let suffix = if added { ".added" } else { ".error" };
    for n in 0u32.. {
        let mut done = path.as_os_str().to_owned();
        done.push(suffix);
        if n != 0 {
            done.push(format!(".{n}"));
        }
        #[cfg(windows)]
        let result = file.rename_noreplace(Path::new(&done));
        #[cfg(not(windows))]
        let result = bolttorrent_core::disk::rename_noreplace(path, Path::new(&done));
        match result {
            Ok(()) => return Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => anyhow::bail!("could not rename {}: {e}", path.display()),
        }
    }
    anyhow::bail!("no free archive name for {}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bolttorrent_core::{Category, ContentLayout};

    #[test]
    fn a_watched_folder_adds_with_its_own_options() {
        let mut settings = EngineSettings::default();
        settings.categories.push(Category::new("Films", Some("D:\\Films".into())));
        settings.adding.start_paused = true;
        settings.adding.watch.push(WatchFolder {
            folder: "D:\\Watch\\Films".into(),
            category: Some("Films".into()),
            start_paused: Some(false),
            layout: Some(ContentLayout::NoSubfolder),
            ..WatchFolder::default()
        });
        let f = Path::new("D:\\Watch\\Films\\a.torrent");
        let req = request(f, Path::new("d:\\watch\\films\\"), "D:\\dl", &settings);
        assert_eq!(req.folder, PathBuf::from("D:\\Films"));
        assert!(!req.start_paused);
        assert_eq!(req.opts.category.as_deref(), Some("Films"));
        assert_eq!(req.opts.layout, Some(ContentLayout::NoSubfolder));
        // Another folder takes the defaults.
        let req = request(f, Path::new("D:\\Other"), "D:\\dl", &settings);
        assert_eq!(req.folder, PathBuf::from("D:\\dl"));
        assert!(req.start_paused);
        assert_eq!(req.opts, AddOptions::default());
        // The category was removed: the torrent still comes, without it.
        settings.categories.clear();
        let req = request(f, Path::new("D:\\Watch\\Films"), "D:\\dl", &settings);
        assert_eq!(req.folder, PathBuf::from("D:\\dl"));
        assert_eq!(req.opts.category, None);
        assert_eq!(req.opts.layout, Some(ContentLayout::NoSubfolder));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn manual_cleanup_only_after_a_new_download() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::testserver::offline_state(dir.path());
        let services = crate::Services { state: state.clone() };
        let path = dir.path().join("manual.TORRENT");
        let mut bytes = b"d4:infod6:lengthi5e4:name5:a.bin12:piece lengthi16384e6:pieces20:".to_vec();
        bytes.extend([7; 20]);
        bytes.extend(b"ee");
        let mut req = AddRequest {
            source: Source::File(path.clone()),
            kind: Kind::Intake,
            folder: dir.path().join("downloads"),
            only_files: None,
            start_paused: true,
            ratio_limit: None,
            opts: AddOptions::default(),
        };
        std::fs::write(&path, &bytes).unwrap();
        services.add_any(req.clone()).await.unwrap();
        assert!(path.exists());

        let mut settings = services.snapshot().settings.adding.clone();
        settings.delete_manual_torrent = true;
        services.set_adding(settings).await.unwrap();
        assert!(services.snapshot().settings.adding.delete_manual_torrent);
        req.opts.merge_trackers = Some(false);
        assert!(services.add_any(req.clone()).await.is_err());
        assert!(path.exists());
        req.opts.merge_trackers = Some(true);
        services.add_any(req.clone()).await.unwrap();
        assert!(path.exists());

        std::fs::write(&path, b"broken").unwrap();
        assert!(services.add_any(req.clone()).await.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"broken");

        // A different info hash, but the original download already owns a.bin.
        let piece = bytes.len() - 3;
        bytes[piece] = 8;
        std::fs::write(&path, &bytes).unwrap();
        assert!(services.add_any(req.clone()).await.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);

        // A separate destination allows the new download. Keep its saved copy.
        req.folder = dir.path().join("other");
        let hash = services.add_any(req).await.unwrap();
        assert!(!path.exists());
        let copy = state.engine.data_dir().join("torrents").join(format!("{hash}.torrent"));
        assert_eq!(std::fs::read(&copy).unwrap(), bytes);
        assert!(ManualFile::prepare(&copy, state.engine.data_dir()).is_none());
    }

    /// A .torrent can be a file of a torrent in the list, and that one goes on seeding it.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_torrent_file_of_another_torrent_stays() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::testserver::offline_state(dir.path());
        let services = crate::Services { state: state.clone() };
        let torrent = |name: &str| {
            let mut t = format!("d4:infod6:lengthi5e4:name{}:{name}12:piece lengthi16384e6:pieces20:", name.len()).into_bytes();
            t.extend([7; 20]);
            t.extend(b"ee");
            t
        };
        let request = |path: &Path, folder: &str| AddRequest {
            source: Source::File(path.to_owned()),
            kind: Kind::Intake,
            folder: dir.path().join(folder),
            only_files: None,
            start_paused: true,
            ratio_limit: None,
            opts: AddOptions::default(),
        };
        let mut settings = services.snapshot().settings.adding.clone();
        settings.delete_manual_torrent = true;
        services.set_adding(settings).await.unwrap();
        let first = dir.path().join("first.torrent");
        std::fs::write(&first, torrent("inner.torrent")).unwrap();
        services.add_any(request(&first, "in")).await.unwrap();
        assert!(!first.exists());

        let inner = dir.path().join("in").join("inner.torrent");
        std::fs::create_dir_all(inner.parent().unwrap()).unwrap();
        std::fs::write(&inner, torrent("a.bin")).unwrap();
        services.add_any(request(&inner, "out")).await.unwrap();
        assert!(inner.exists());
    }

    #[test]
    fn manual_cleanup_leaves_replacements_and_non_torrents_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manual.torrent");
        let other = dir.path().join("notes.txt");
        std::fs::write(&path, b"original").unwrap();
        std::fs::write(&other, b"other").unwrap();
        assert!(ManualFile::prepare(&other, dir.path()).is_none());
        let file = ManualFile::prepare(&path, dir.path()).unwrap();
        std::fs::rename(&path, dir.path().join("old")).unwrap();
        std::fs::write(&path, b"replacement").unwrap();
        file.delete();
        assert_eq!(std::fs::read(&path).unwrap(), b"replacement");
    }

    /// Issue #120: half a file is no broken file. One that nobody writes any more is, once.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_torrent_that_comes_slowly_is_added_when_it_is_whole() {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::testserver::offline_state(dir.path());
        let watched = dir.path().join("watched");
        std::fs::create_dir(&watched).unwrap();
        let (slow, broken, empty) =
            (watched.join("slow.torrent"), watched.join("broken.torrent"), watched.join("empty.torrent"));
        let mut whole = b"d4:infod6:lengthi5e4:name5:a.bin12:piece lengthi16384e6:pieces20:".to_vec();
        whole.extend([7; 20]);
        whole.extend(b"ee");
        // Written `ago`, so that nothing here waits for a clock.
        let write = |path: &Path, bytes: &[u8], ago: u64| {
            std::fs::write(path, bytes).unwrap();
            let file = std::fs::File::options().write(true).open(path).unwrap();
            file.set_modified(std::time::SystemTime::now() - Duration::from_secs(ago)).unwrap();
        };
        write(&slow, &whole[..40], 20);
        write(&broken, b"<html>", 20);
        write(&empty, b"", 9000);
        let mut seen = Seen::default();
        let downloads = dir.path().join("downloads").display().to_string();
        async fn round(state: &AppState, dir: &Path, downloads: &str, seen: &mut Seen) -> Vec<String> {
            let mut failed = Vec::new();
            for path in torrents_in(dir) {
                failed.extend(take(state, &path, dir, downloads, seen).await);
            }
            failed
        }
        let names = || {
            let list = std::fs::read_dir(&watched).unwrap().flatten();
            let mut names: Vec<_> = list.map(|e| e.file_name().into_string().unwrap()).collect();
            names.sort();
            names
        };
        for _ in 0..2 {
            assert!(round(&state, &watched, &downloads, &mut seen).await.is_empty());
            assert_eq!(names(), ["broken.torrent", "empty.torrent", "slow.torrent"]);
        }
        let a_minute_later = |seen: &mut Seen| {
            for (_, since) in seen.unread.0.values_mut() {
                *since = since.checked_sub(STILL_COMING).unwrap();
            }
        };
        // The minute counts from the last change.
        a_minute_later(&mut seen);
        write(&slow, &whole[..60], 10);
        assert_eq!(round(&state, &watched, &downloads, &mut seen).await, ["broken.torrent"]);
        assert_eq!(names(), ["broken.torrent.error", "empty.torrent", "slow.torrent"]);
        write(&slow, &whole, 5);
        assert!(round(&state, &watched, &downloads, &mut seen).await.is_empty());
        assert_eq!(names(), ["broken.torrent.error", "empty.torrent", "slow.torrent.added"]);
        assert_eq!(state.engine.torrents_snapshot().torrents.len(), 1);
        assert!(seen.unread.0.is_empty());
    }

    #[test]
    fn only_torrent_files_of_a_watched_folder_are_taken() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.torrent", "B.TORRENT", "c.torrent.added", "d.txt"] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        std::fs::create_dir(dir.path().join("e.torrent")).unwrap();
        let mut found = torrents_in(dir.path());
        found.sort();
        assert_eq!(found, [dir.path().join("B.TORRENT"), dir.path().join("a.torrent")]);
        assert!(torrents_in(&dir.path().join("gone")).is_empty());
    }

    #[test]
    fn a_repeated_name_keeps_previous_results_and_a_replacement_waits() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("release.torrent");
        for suffix in ["added", "error"] {
            std::fs::write(&file, b"first").unwrap();
            let archive =
                |before| finish(&file, before, suffix == "added", TorrentFileAfter::Never).unwrap();
            assert!(archive(Watched::open(&file).unwrap()));
            std::fs::write(&file, b"still writing").unwrap();
            let before = Watched::open(&file).unwrap();
            std::fs::write(&file, b"second").unwrap();
            assert!(!archive(before));
            assert!(archive(Watched::open(&file).unwrap()));
            let archived = |tail: &str| {
                std::fs::read(dir.path().join(format!("release.torrent.{suffix}{tail}"))).unwrap()
            };
            assert_eq!(archived(""), b"first");
            assert_eq!(archived(".1"), b"second");
        }
    }

    #[cfg(windows)]
    #[test]
    fn replacement_with_identical_size_and_times_is_never_archived_or_deleted() {
        use std::{fs::FileTimes, os::windows::fs::FileTimesExt};

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("release.torrent");
        let next = dir.path().join("next");
        for after in [
            TorrentFileAfter::Never,
            TorrentFileAfter::IfAdded,
            TorrentFileAfter::Always,
        ] {
            std::fs::write(&file, b"first").unwrap();
            let before = Watched::open(&file).unwrap();
            let times = FileTimes::new()
                .set_created(before.metadata.created().unwrap())
                .set_modified(before.metadata.modified().unwrap());
            std::fs::write(&next, b"other").unwrap();
            std::fs::rename(&next, &file).unwrap();
            std::fs::File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_times(times)
                .unwrap();
            let replacement = Watched::open(&file).unwrap();
            assert!(before.unchanged(&replacement.metadata)); // old size/time check alone passes
            assert_ne!(before.original.id, replacement.original.id);
            assert!(!finish(&file, before, true, after).unwrap());
            assert_eq!(std::fs::read(&file).unwrap(), b"other");
            assert!(!dir.path().join("release.torrent.added").exists());
        }
    }

    /// A file that cannot be renamed is added once, and put away as soon as that works.
    #[cfg(windows)]
    #[test]
    fn a_file_that_stays_is_not_taken_again() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.torrent");
        let after = TorrentFileAfter::Never;
        let mut stuck = Stuck::default();
        let look = |stuck: &mut Stuck| stuck.still_new(&file, Watched::open(&file).unwrap(), after);
        let hold = || {
            let mut o = std::fs::File::options();
            o.read(true).share_mode(1).open(&file).unwrap()
        };
        std::fs::write(&file, b"d").unwrap();
        let held = hold();
        let new = look(&mut stuck).expect("not seen before");
        assert!(stuck.put_away(&file, new, true, after).is_err());
        assert!(look(&mut stuck).is_none() && look(&mut stuck).is_none());
        assert!(file.exists());
        drop(held);
        assert!(look(&mut stuck).is_none());
        assert!(dir.path().join("a.torrent.added").exists() && !file.exists());
        // another file of that name is a new one
        std::fs::write(&file, b"d").unwrap();
        let held = hold();
        let new = look(&mut stuck).expect("a new file");
        assert!(stuck.put_away(&file, new, false, after).is_err());
        drop(held);
        std::fs::write(&file, b"longer").unwrap();
        assert!(look(&mut stuck).is_some());
        assert!(stuck.0.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn a_read_only_file_is_deleted_when_asked() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.torrent");
        std::fs::write(&file, b"d").unwrap();
        let mut p = std::fs::metadata(&file).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&file, p).unwrap();
        let before = Watched::open(&file).unwrap();
        assert!(finish(&file, before, true, TorrentFileAfter::IfAdded).unwrap());
        assert!(!file.exists());
    }

    #[test]
    fn torrent_files_are_renamed_or_deleted_afterwards() {
        let dir = tempfile::tempdir().unwrap();
        let file = |n: &str| {
            let p = dir.path().join(n);
            std::fs::write(&p, b"d").unwrap();
            p
        };
        let a = file("a.torrent");
        finish(
            &a,
            Watched::open(&a).unwrap(),
            true,
            TorrentFileAfter::Never,
        )
        .unwrap();
        assert!(dir.path().join("a.torrent.added").exists() && !a.exists());
        let b = file("b.torrent");
        finish(
            &b,
            Watched::open(&b).unwrap(),
            false,
            TorrentFileAfter::IfAdded,
        )
        .unwrap();
        assert!(dir.path().join("b.torrent.error").exists());
        let c = file("c.torrent");
        finish(
            &c,
            Watched::open(&c).unwrap(),
            true,
            TorrentFileAfter::IfAdded,
        )
        .unwrap();
        assert!(!c.exists() && !dir.path().join("c.torrent.added").exists());
        let d = file("d.torrent");
        finish(
            &d,
            Watched::open(&d).unwrap(),
            false,
            TorrentFileAfter::Always,
        )
        .unwrap();
        assert!(!d.exists() && !dir.path().join("d.torrent.error").exists());
    }
}
