//! The small files go: of a torrent that is off the list, or of files that need them no more.

use super::*;

/// Removes the small files of a torrent but those to `keep`, and its folder when nothing is left in
/// it, with the one beside the downloads when it was the last there. Only what is named as such a file is touched.
pub(in crate::engine) fn sweep(folder: &Path, hash: &str, keep: impl Fn(usize) -> bool) {
    let dir = folder.join(hash);
    // Never through a link: the folder is made by this program, or it is not ours.
    if hash.len() != 40 || is_name_taken(folder) || !std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return;
    }
    for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let (of, finished) = match name.strip_suffix(drop_files::UNFINISHED) {
            Some(of) => (of, false),
            None => (name, true),
        };
        let index = of.strip_suffix(crate::disk::PART_EXT).and_then(|n| n.parse::<usize>().ok());
        if index.is_some_and(|index| !finished || !keep(index))
            && let Err(e) = std::fs::remove_file(entry.path())
        {
            tracing::debug!("Could not remove {}: {e}", entry.path().display());
        }
    }
    let _ = std::fs::remove_dir(&dir);
    drop_parts_folder(folder);
}

impl Shared {
    /// The torrent is off the list for good: the parts of its files go.
    pub(in crate::engine) fn forget_parts(&self, seed: &Seed) {
        if let Some(parts) = seed.parts.clone().filter(|p| !p.files.is_empty()) {
            let (hash, leaving) = (seed.info_hash.clone(), self.parts.leaving.clone());
            leaving.lock().insert(hash.clone(), parts.folder);
            self.on_blocking(move || sweep_leaving(&leaving, &hash));
        }
        self.parts.due.lock().remove(&seed.info_hash);
        self.parts.again.lock().remove(&seed.info_hash);
        self.parts.refused.lock().remove(&seed.info_hash);
    }

    /// The torrent has its small files in `folder` from now on: what was to go from there when it left
    /// the list the last time stays, for they are the same files. Before the list says so.
    pub(in crate::engine) fn parts_come(&self, hash: &str, folder: &Path) {
        let mut leaving = self.parts.leaving.lock();
        let is_it = |from: &PathBuf| crate::disk::same_folder(from, folder).unwrap_or(true);
        if leaving.get(hash).is_some_and(is_it) {
            leaving.remove(hash);
        }
    }
}

/// The small files of a torrent that left the list go, unless it is back (`Shared::parts_come`, which
/// waits for this).
pub(super) fn sweep_leaving(leaving: &Mutex<HashMap<String, PathBuf>>, hash: &str) {
    let mut leaving = leaving.lock();
    if let Some(folder) = leaving.remove(hash) {
        sweep(&folder, hash, |_| false);
    }
}
