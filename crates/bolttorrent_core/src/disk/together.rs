//! Many files of a download renamed at once (`engine/rename.rs`): from the first name to the last
//! nothing opens a file, so none is opened by a name that is another's by then. Files that are open
//! stay so, and are read on. Everything that asks the disk is done before or after that.

use super::*;

/// The places of a download's files, held for a rename.
pub(crate) struct Held<'a> {
    layout: &'a DiskLayout,
    places: parking_lot::MutexGuard<'a, Places>,
}

/// What the layout knows of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Spot {
    /// What is kept of a deleted file, or of one left out: named by the torrent, not by the file.
    Kept,
    /// Not looked for yet, or not there when it was.
    Nowhere,
    At(PathBuf),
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

/// The ending of unfinished files `path` has as a name of `full`, "" for any other name.
pub(crate) fn ending_there(path: &Path, full: &Path, endings: &Endings) -> String {
    ending_of(path, full, endings).unwrap_or_default().to_owned()
}

impl DiskLayout {
    pub(crate) fn hold<T>(&self, work: impl FnOnce(&mut Held) -> T) -> T {
        work(&mut Held { layout: self, places: self.places.lock() })
    }

    /// No file is known to have another name than its own, or that of an unfinished one. One not found yet
    /// is not told of.
    pub(crate) fn all_named(&self) -> bool {
        let places = self.places.lock();
        let endings = self.endings.lock();
        places.iter().flatten().filter(|p| p.kept.is_none() && !p.has_its_name()).all(|p| {
            p.on_disk().is_none_or(|at| ending_of(&at, &p.full(), &endings).is_some())
        })
    }
}

impl Held<'_> {
    pub(crate) fn spot(&self, index: usize) -> anyhow::Result<Spot> {
        let place = self.places.get(index).and_then(Option::as_ref).context("No such file in the torrent")?;
        Ok(match place.on_disk() {
            _ if place.kept.is_some() => Spot::Kept,
            Some(at) => Spot::At(at.into_owned()),
            None => Spot::Nowhere,
        })
    }

    /// Its own name in its folder.
    pub(crate) fn full(&self, index: usize) -> Option<PathBuf> {
        Some(self.places.get(index)?.as_ref()?.full())
    }

    /// Each of these files has this path in its folder from now on, and is there on the disk. One that
    /// had not been looked for yet is looked for when it is opened, unless it has a name nobody would look by.
    pub(crate) fn renamed(&mut self, files: impl Iterator<Item = (usize, PathBuf, Option<PathBuf>)>) {
        let endings = self.layout.endings.lock().clone();
        for (index, rel, at) in files {
            let Some(place) = self.places.get_mut(index).and_then(Option::as_mut) else { continue };
            if place.kept.is_some() {
                continue;
            }
            let was_found = place.is_found();
            let folder = place.folder().clone();
            place.move_to(folder, Some(&rel));
            let Some(at) = at else { continue };
            let full = place.full();
            if was_found || at != full && ending_of(&at, &full, &endings).is_none() {
                place.found(Some(&at));
            }
        }
        self.layout.mark_changed();
    }
}
