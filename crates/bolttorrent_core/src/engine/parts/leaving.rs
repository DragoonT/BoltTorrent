//! The small files go: of a torrent that is off the list, or of files that need them no more.

use super::*;

/// Removes the small files of a torrent but those to `keep`, and its folder when nothing is left in
/// it. Only what is named as such a file is touched.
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
}

impl Shared {
    /// The torrent is off the list for good: the parts of its files go.
    pub(in crate::engine) fn forget_parts(&self, seed: &Seed) {
        if let Some(parts) = seed.parts.clone().filter(|p| !p.files.is_empty()) {
            let (hash, leaving) = (seed.info_hash.clone(), self.parts.leaving.clone());
            let folder = parts.folder;
            leaving.lock().insert(hash.clone(), (folder.clone(), Arc::default()));
            // It is off the list already.
            let is_over = !self.names_parts_in(&folder);
            self.on_blocking(move || {
                sweep_leaving(&leaving, &hash);
                if is_over {
                    drop_parts_folder(&folder);
                }
            });
        }
        self.parts.due.lock().remove(&seed.info_hash);
        self.parts.again.lock().remove(&seed.info_hash);
        self.parts.refused.lock().remove(&seed.info_hash);
        self.parts.tried.lock().remove(&seed.info_hash);
        self.parts.stuck.lock().remove(&seed.info_hash);
    }

    fn names_parts_in(&self, folder: &Path) -> bool {
        let store = self.store.lock();
        store.seeds.iter().filter_map(|s| s.parts.as_ref()).any(|p| p.folder == folder && !p.files.is_empty())
    }

    /// The folder beside the downloads goes once no record of the list names files in it, if nothing else is there.
    pub(in crate::engine) fn parts_folder_over(&self, folder: &Path) {
        if is_beside(folder) && !self.names_parts_in(folder) {
            off_workers(|| drop_parts_folder(folder));
        }
    }

    /// The torrent has its small files in `folder` from now on: what was to go from there when it left
    /// the list the last time stays, for they are the same files. Before the list says so.
    pub(in crate::engine) fn parts_come(&self, hash: &str, folder: &Path) {
        let Some((from, going)) = self.parts.leaving.lock().get(hash).cloned() else { return };
        if !crate::disk::same_folder(&from, folder).unwrap_or(true) {
            return;
        }
        // Going at this moment, they are waited for: only by the torrent whose they are.
        let _held = going.lock();
        take_off(&self.parts.leaving, hash, &going);
    }
}

/// The torrents whose small files are to go, with the folder. The lock of each is held while they go; the one around all
/// of them never while a drive is asked.
pub(super) type Leaving = Mutex<HashMap<String, (PathBuf, Arc<Mutex<()>>)>>;

fn take_off(leaving: &Leaving, hash: &str, going: &Arc<Mutex<()>>) {
    let mut leaving = leaving.lock();
    // It may have been back and gone again.
    if leaving.get(hash).is_some_and(|(_, now)| Arc::ptr_eq(now, going)) {
        leaving.remove(hash);
    }
}

/// The small files of a torrent that left the list go, unless it is back (`Shared::parts_come`, which
/// waits for this).
pub(super) fn sweep_leaving(leaving: &Leaving, hash: &str) {
    let Some((folder, going)) = leaving.lock().get(hash).cloned() else { return };
    let _held = going.lock();
    // Noted until they are gone: `parts_come` waits for the end then.
    let is_still = leaving.lock().get(hash).is_some_and(|(_, now)| Arc::ptr_eq(now, &going));
    if is_still {
        sweep(&folder, hash, |_| false);
        take_off(leaving, hash, &going);
    }
}
