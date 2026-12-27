//! A data folder that lies in another place than when its files were written: moved by hand, on a drive that has
//! another letter today, carried to another computer (issue #93). What is kept in it as a whole path is found again.

use std::path::{Component, Path, PathBuf};

use anyhow::Context;

use crate::store::Seed;

/// Our copies of the .torrent files.
pub(crate) const TORRENTS: &str = "torrents";

/// Where the data folder was, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    from: Vec<PathBuf>,
    to: PathBuf,
}

/// What is left of `path` behind `root`. Windows does not tell capital letters apart.
fn behind<'a>(path: &'a Path, root: &Path) -> Option<&'a Path> {
    let mut rest = path.components();
    for part in root.components() {
        let own: Component = rest.next()?;
        let same = own == part || cfg!(windows) && own.as_os_str().eq_ignore_ascii_case(part.as_os_str());
        if !same {
            return None;
        }
    }
    Some(rest.as_path())
}

impl Moved {
    /// Takes the .torrent files that lie in `to` for the ones the records name. The one beside the list wins, also
    /// where the old one is still there: that belongs to the folder this one was copied from. A name that is not there
    /// stays as it was. None: nothing was moved.
    pub(crate) fn torrents(seeds: &mut [Seed], to: &Path) -> Option<Self> {
        let own = to.join(TORRENTS);
        let mut from: Vec<PathBuf> = Vec::new();
        for seed in seeds {
            let Some(folder) = seed.torrent_file.parent().filter(|f| **f != *own) else { continue };
            if !folder.file_name().is_some_and(|n| n.eq_ignore_ascii_case(TORRENTS)) {
                continue;
            }
            let Some(here) = seed.torrent_file.file_name().map(|n| own.join(n)).filter(|p| p.is_file()) else {
                continue;
            };
            if let Some(root) = folder.parent()
                && !from.iter().any(|f| f == root)
            {
                from.push(root.to_owned());
            }
            seed.torrent_file = here;
        }
        // The same folder under another name (a link, a drive letter of its own) was not moved.
        from.retain(|root| !crate::disk::same_folder(root, to).unwrap_or(false));
        (!from.is_empty()).then(|| Self { from, to: to.to_owned() })
    }

    fn here(&self, path: &Path) -> Option<PathBuf> {
        self.from.iter().find_map(|root| behind(path, root)).map(|rest| self.to.join(rest))
    }

    /// The new place of what lay in the data folder and came along with it, also where the old one is still there: that
    /// is the original's, and may be gone tomorrow. None: it was never in there, or it did not come along.
    pub fn path(&self, path: &Path) -> Option<PathBuf> {
        let here = self.here(path)?;
        // An empty folder may have been made here: it takes the place only of one that is gone.
        let is_full = here.is_file() || std::fs::read_dir(&here).is_ok_and(|mut all| all.next().is_some());
        (is_full || here.exists() && !path.exists()).then_some(here)
    }

    pub(crate) fn mend(&self, path: &mut PathBuf) {
        if let Some(here) = self.path(path) {
            *path = here;
        }
    }

    /// The same for every text of saved settings that is such a path. Says whether there was one.
    pub fn mend_json(&self, value: &mut serde_json::Value) -> bool {
        mend_texts(value, &|path| self.path(path))
    }

    /// What was under way when the folder was carried off: moves of files (`moves`), of the parts of files left out
    /// (`parts`), deletions (`drops`, `removed`). Before anything goes on with it.
    ///
    /// In a copy it is set aside: it is the original that finishes it, and here it would remove files the original
    /// has in its list. An error when that cannot be done, for then nothing may start.
    pub(crate) fn take_over(&self) -> anyhow::Result<()> {
        // The direct downloads, an unfinished one with the part of its file.
        mend_file(&self.to.join("direct.json"), &|path| self.path(path));
        let is_copy = self.from.iter().any(|root| root.join("seeds.json").exists());
        // Also what is to be made there yet.
        let place = |path: &Path| self.path(path).or_else(|| self.here(path).filter(|_| !path.exists()));
        for folder in ["moves", "parts", "drops", "removed"] {
            for entry in std::fs::read_dir(self.to.join(folder)).into_iter().flatten().flatten() {
                let path = entry.path();
                if !path.extension().is_some_and(|x| x == "json" || x == "left" || x == "removed") || !path.is_file() {
                    continue;
                }
                if is_copy {
                    let mut aside = path.clone().into_os_string();
                    aside.push(".copied");
                    std::fs::rename(&path, &aside)
                        .with_context(|| format!("Could not set {} aside", path.display()))?;
                    tracing::warn!("{} is left to the folder this one was copied from", path.display());
                } else {
                    mend_file(&path, &place);
                }
            }
        }
        Ok(())
    }
}

fn mend_texts(value: &mut serde_json::Value, place: &dyn Fn(&Path) -> Option<PathBuf>) -> bool {
    use serde_json::Value;
    match value {
        Value::String(text) => {
            let here = place(Path::new(text)).and_then(|p| p.to_str().map(str::to_owned));
            here.map(|p| *text = p).is_some()
        }
        Value::Array(all) => all.iter_mut().fold(false, |any, v| mend_texts(v, place) | any),
        Value::Object(all) => all.values_mut().fold(false, |any, v| mend_texts(v, place) | any),
        _ => false,
    }
}

/// One that is not there or is damaged is for its own reader.
fn mend_file(file: &Path, place: &dyn Fn(&Path) -> Option<PathBuf>) {
    let Some(mut json) =
        std::fs::read(file).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
    else {
        return;
    };
    if mend_texts(&mut json, place)
        && let Err(e) = crate::store::save_json(file, &json)
    {
        tracing::warn!("{} still names folders of the old place: {e:#}", file.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lay_in_the_folder_is_found_in_its_new_place() {
        let tmp = tempfile::tempdir().unwrap();
        let (old, new) = (tmp.path().join("old"), tmp.path().join("new"));
        std::fs::create_dir_all(new.join(TORRENTS)).unwrap();
        std::fs::create_dir_all(new.join("downloads").join("Show")).unwrap();
        std::fs::write(new.join(TORRENTS).join("a.torrent"), "a").unwrap();
        let seed = |file: PathBuf| Seed { torrent_file: file, ..Seed::default() };
        let (lost, others) = (old.join(TORRENTS).join("b.torrent"), tmp.path().join("mine").join("a.torrent"));
        let mut seeds =
            [seed(old.join(TORRENTS).join("a.torrent")), seed(lost.clone()), seed(others.clone())];
        let moved = Moved::torrents(&mut seeds, &new).unwrap();
        assert_eq!(seeds[0].torrent_file, new.join(TORRENTS).join("a.torrent"));
        assert_eq!(seeds[1].torrent_file, lost, "not here either: the message names what is missing");
        assert_eq!(seeds[2].torrent_file, others, "not one of our copies");
        assert_eq!(Moved::torrents(&mut seeds[..1], &new), None, "once is enough");

        let show = old.join("downloads").join("Show");
        assert_eq!(moved.path(&show), Some(new.join("downloads").join("Show")));
        assert_eq!(moved.path(&old.join("elsewhere")), None, "it did not come along");
        assert_eq!(moved.path(&tmp.path().join("older").join("downloads")), None);
        let mut json = serde_json::json!({"dirs": [show.to_str(), "D:\\Films"], "port": 1});
        assert!(moved.mend_json(&mut json));
        assert_eq!(json["dirs"][0].as_str(), new.join("downloads").join("Show").to_str());
        assert_eq!(json["dirs"][1], "D:\\Films");
        assert!(!moved.mend_json(&mut json));
        std::fs::create_dir_all(&show).unwrap();
        assert_eq!(moved.path(&show), None, "it is still there, and here is only an empty folder");
        std::fs::write(new.join("downloads").join("Show").join("1.mkv"), "x").unwrap();
        assert_eq!(moved.path(&show), Some(new.join("downloads").join("Show")), "a copy has its own");
    }

    #[test]
    fn direct_downloads_follow_the_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let (old, new) = (tmp.path().join("old"), tmp.path().join("new"));
        std::fs::create_dir_all(new.join(TORRENTS)).unwrap();
        std::fs::create_dir_all(new.join("downloads")).unwrap();
        std::fs::write(new.join(TORRENTS).join("a.torrent"), "a").unwrap();
        std::fs::write(new.join("downloads").join("film.iso.!qB"), "half").unwrap();
        let direct = |folder: PathBuf| crate::direct::Direct {
            name: "film.iso".into(),
            ending: ".!qB".into(),
            have: 4,
            folder,
            ..serde_json::from_value(serde_json::json!({
                "id": "1", "url": "https://h/film.iso", "name": "", "folder": "", "ending": "", "added_unix": 1
            }))
            .unwrap()
        };
        let file = new.join("direct.json");
        crate::direct::save(&file, &[direct(old.join("downloads")), direct("D:\\Films".into())]).unwrap();
        let mut seeds = [Seed { torrent_file: old.join(TORRENTS).join("a.torrent"), ..Seed::default() }];
        Moved::torrents(&mut seeds, &new).unwrap().take_over().unwrap();
        assert_eq!(crate::direct::load(&file), [direct(new.join("downloads")), direct("D:\\Films".into())]);
    }
}
