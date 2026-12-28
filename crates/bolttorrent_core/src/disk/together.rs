//! Many files of a download renamed at once (`engine/rename.rs`): from the first name to the last
//! nothing opens a file, so none is opened by a name that is another's by then. Files that are open
//! stay so, and are read on.

use super::*;

/// The places of a download's files, held for a rename.
pub(crate) struct Held<'a> {
    layout: &'a DiskLayout,
    places: parking_lot::MutexGuard<'a, Places>,
    endings: Endings,
}

/// The names there are on the disk of the file `full`, each with the ending of unfinished files it
/// has ("" for its own).
pub(crate) fn names_there(full: &Path, endings: &Endings) -> Vec<(PathBuf, String)> {
    std::iter::once("")
        .chain(endings.all())
        .map(|ending| (with_incomplete_ext(full, ending), ending.to_owned()))
        .filter(|(path, _)| std::fs::symlink_metadata(path).is_ok())
        .collect()
}

impl DiskLayout {
    pub(crate) fn hold<T>(&self, work: impl FnOnce(&mut Option<Held>) -> T) -> T {
        let places = self.places.lock();
        let endings = self.endings.lock().clone();
        work(&mut Some(Held { layout: self, places, endings }))
    }
}

impl Held<'_> {
    /// `names_there` of file `index`. What is kept of a deleted file is named by the torrent, not by the
    /// file: it has none.
    pub(crate) fn names(&self, index: usize) -> anyhow::Result<Vec<(PathBuf, String)>> {
        let place = self.places.get(index).and_then(Option::as_ref).context("No such file in the torrent")?;
        if place.kept.is_some() {
            return Ok(Vec::new());
        }
        let full = place.full();
        if let Some(now) = place.on_disk().filter(|now| std::fs::symlink_metadata(now).is_ok()) {
            let ending = ending_of(&now, &full, &self.endings).unwrap_or_default().to_owned();
            return Ok(vec![(now.into_owned(), ending)]);
        }
        Ok(names_there(&full, &self.endings))
    }

    /// Each of these files has this path in its folder from now on, and is there on the disk. One that
    /// had not been looked for yet is looked for when it is opened, unless it has a name nobody would look by.
    pub(crate) fn renamed(&mut self, files: impl Iterator<Item = (usize, PathBuf, Option<PathBuf>)>) {
        for (index, rel, at) in files {
            let Some(place) = self.places.get_mut(index).and_then(Option::as_mut) else { continue };
            if place.kept.is_some() {
                continue;
            }
            let was_found = place.is_found();
            let folder = place.folder().clone();
            place.move_to(folder, Some(&rel));
            let full = place.full();
            let is_named =
                |at: &PathBuf| *at == full || ending_of(at, &full, &self.endings).is_some();
            if was_found || at.as_ref().is_some_and(|at| !is_named(at)) {
                place.found(at.as_deref());
            }
        }
        self.layout.mark_changed();
    }
}
