//! Small JSON files in the data folder (rss.json, indexers.json, schedule.json), ids and time.

use std::{
    collections::HashSet,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use parking_lot::Mutex;
use serde::{Serialize, de::DeserializeOwned};

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// FNV-1a: stable across runs, which item ids need (an item keeps its id on every refresh).
pub fn fnv(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            h = (h ^ 0x1f).wrapping_mul(0x100000001b3);
        }
        for b in p.bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// A fresh short id for a feed or a rule.
pub fn new_id(seed: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let h = fnv(&[seed, &nanos.to_string(), &n.to_string()]);
    format!("{:012x}", h & 0xffff_ffff_ffff)
}

/// The previous good version of `path`, kept by `save`.
fn backup_of(path: &Path) -> std::path::PathBuf {
    path.with_extension("json.bak")
}

/// A name for a damaged file that no earlier one has: `x.json.bad-<unix time>[-n]`.
fn bad_name(path: &Path) -> std::path::PathBuf {
    let stamp = now_unix();
    let mut n = 0u32;
    loop {
        let ext = if n == 0 {
            format!("json.bad-{stamp}")
        } else {
            format!("json.bad-{stamp}-{n}")
        };
        let p = path.with_extension(ext);
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

/// Files that are there and could not be read: `save` leaves them alone, as what it would write
/// began as the default and not as what they hold.
static UNREAD: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

/// How often a file that some other program holds is tried.
const READ_TRIES: u32 = 10;

/// A file's bytes, or None when there is none. One that a backup or an antivirus holds for a
/// moment is tried again for about a second.
fn read(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    let mut tries = 1;
    loop {
        match std::fs::read(path) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                return Ok(None);
            }
            Err(e) if tries == READ_TRIES => return Err(e),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
        tries += 1;
    }
}

/// Reads a file; a missing one gives the default. A damaged one is set aside under a name of
/// its own (`.bad-<time>`, so a second damage never overwrites the first), and the previous
/// good version `save` kept (`.bak`) is read instead when there is one. One that cannot be read
/// gives the default too, and is not written over until it was read.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let bytes = match read(path) {
        Ok(bytes) => {
            if let Some(unread) = &mut *UNREAD.lock() {
                unread.remove(path);
            }
            match bytes {
                Some(bytes) => bytes,
                None => return T::default(),
            }
        }
        Err(e) => {
            tracing::error!(
                "{} could not be read ({e}): it is left as it is until BoltTorrent starts again",
                path.display()
            );
            let mut unread = UNREAD.lock();
            unread.get_or_insert_default().insert(path.to_owned());
            return T::default();
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(e) => {
            let bad = bad_name(path);
            let archived = bolttorrent_core::disk::rename_noreplace(path, &bad);
            match &archived {
                Ok(()) => tracing::warn!(
                    "{} is damaged ({e}); kept as {}",
                    path.display(),
                    bad.display()
                ),
                Err(err) => tracing::warn!(
                    "{} is damaged ({e}); could not set it aside: {err}",
                    path.display()
                ),
            }
            let bak = backup_of(path);
            match std::fs::read(&bak)
                .ok()
                .and_then(|b| serde_json::from_slice::<T>(&b).ok().map(|value| (value, b)))
            {
                Some((v, bytes)) => {
                    tracing::warn!("{}: read the previous version {}", path.display(), bak.display());
                    // put it back in place, so the next start reads it even before a save
                    if archived.is_ok()
                        && let Err(e) = bolttorrent_core::store::write_atomic(path, &bytes)
                    {
                        tracing::warn!("Could not restore {}: {e}", path.display());
                    }
                    v
                }
                None => {
                    tracing::warn!("{}: no previous version, started anew", path.display());
                    T::default()
                }
            }
        }
    }
}

/// Use the same durable replacement and validated previous generation as the torrent list.
pub fn save<T: Serialize + DeserializeOwned>(path: &Path, value: &T) -> anyhow::Result<()> {
    if UNREAD.lock().as_ref().is_some_and(|u| u.contains(path)) {
        anyhow::bail!(
            "{} could not be read when BoltTorrent started. Start it again, so that nothing in the file is lost",
            path.display()
        );
    }
    bolttorrent_core::store::save_json_with_backup(path, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_stable_or_fresh_as_needed() {
        assert_eq!(fnv(&["a", "b"]), fnv(&["a", "b"]));
        assert_ne!(fnv(&["ab", ""]), fnv(&["a", "b"]));
        assert_ne!(new_id("x"), new_id("x"));
        assert_eq!(new_id("x").len(), 12);
    }

    /// Held by another program at the start: nothing is written over it, not even later.
    #[cfg(windows)]
    #[test]
    fn a_file_that_could_not_be_read_is_never_written_over() {
        use std::os::windows::fs::OpenOptionsExt as _;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.json");
        assert!(load::<Vec<u32>>(&path).is_empty(), "no file yet");
        save(&path, &vec![1u32, 2]).unwrap();
        let hold = || {
            let mut o = std::fs::File::options();
            o.read(true).share_mode(0).open(&path).unwrap()
        };
        let held = hold();
        assert!(load::<Vec<u32>>(&path).is_empty());
        drop(held);
        for _ in 0..3 {
            let e = save(&path, &Vec::<u32>::new()).unwrap_err();
            assert!(e.to_string().contains("could not be read"), "{e}");
        }
        // the next start reads it, and then it is saved again
        assert_eq!(load::<Vec<u32>>(&path), [1, 2]);
        save(&path, &vec![3u32]).unwrap();
        // held for a moment only
        let held = hold();
        let free = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            drop(held);
        });
        assert_eq!(load::<Vec<u32>>(&path), [3]);
        free.join().unwrap();
    }

    #[test]
    fn a_damaged_file_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.json");
        std::fs::write(&path, b"{not json").unwrap();
        let v: Vec<u32> = load(&path);
        assert!(v.is_empty());
        let bads = |dir: &Path| {
            std::fs::read_dir(dir)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().starts_with("x.json.bad-"))
                .count()
        };
        assert_eq!(bads(dir.path()), 1);
        save(&path, &vec![1u32, 2]).unwrap();
        assert_eq!(load::<Vec<u32>>(&path), vec![1, 2]);
        save(&path, &vec![3u32]).unwrap();
        // the version before is kept
        assert_eq!(load::<Vec<u32>>(&dir.path().join("x.json.bak")), vec![1, 2]);
        // a file of zeros (an unclean shutdown): set aside next to the first one, and the
        // previous good version comes back
        std::fs::write(&path, [0u8; 100]).unwrap();
        assert_eq!(load::<Vec<u32>>(&path), vec![1, 2]);
        assert_eq!(bads(dir.path()), 2);
        assert_eq!(load::<Vec<u32>>(&path), vec![1, 2], "put back in place");
        for bad in [b"[1,".as_slice(), b"{}", &[0u8; 100]] {
            std::fs::write(&path, bad).unwrap();
            save(&path, &vec![4u32]).unwrap();
            assert_eq!(load::<Vec<u32>>(&dir.path().join("x.json.bak")), vec![1, 2]);
        }
    }
}
