//! The hint of the add dialog: a torrent on its way into the list looks like a new version of one that is there. It only
//! decides whether to say so; `Look::take` says what is true.

use super::*;

/// What two torrents have in common by the paths and sizes of their files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Likeness {
    /// The bytes of the files that are the same.
    pub same: u64,
    /// Some file has one path in both, whatever its size.
    pub shares_a_path: bool,
    /// Those files are at least half of the old torrent.
    pub is_half: bool,
}

/// The files of a torrent on its way into the list, made once for all it is compared with.
pub struct Offered(HashMap<PathBuf, u64>);

impl Offered {
    pub fn new<'a>(files: impl Iterator<Item = (&'a [String], u64)>) -> Self {
        Self(files.map(|(path, length)| (place(path), length)).collect())
    }
}

/// None when both have the very same files: that is another swarm of one release, and no update.
pub fn likeness<'a>(new: &Offered, old: impl Iterator<Item = (&'a [String], u64)>) -> Option<Likeness> {
    let new = &new.0;
    let (mut same, mut total, mut files, mut same_files, mut shares_a_path) = (0u64, 0u64, 0, 0, false);
    for (path, length) in old {
        (total, files) = (total + length, files + 1);
        let Some(there) = new.get(&place(path)) else { continue };
        shares_a_path = true;
        if *there == length {
            (same, same_files) = (same + length, same_files + 1);
        }
    }
    let is_half = same > 0 && same.saturating_mul(2) >= total;
    (same_files != files || files != new.len()).then_some(Likeness { same, shares_a_path, is_half })
}

impl Engine {
    /// Of which download in the list the torrent `info_hash` with these `files` (paths and sizes) is probably an update:
    /// files with the same path and size are at least half of what that one has, or it would write over that one's files
    /// in `folder`. None when both have the very same files: that is another swarm of one release. Looks at what is known
    /// already, away from the caller's thread.
    pub fn likely_update_of(
        &self,
        info_hash: &str,
        name: &str,
        multi_file: bool,
        files: Vec<(Vec<String>, u64)>,
        folder: Option<PathBuf>,
    ) -> Answer<Option<String>> {
        let (hash, name, sh) = (info_hash.to_owned(), name.to_owned(), self.shared.clone());
        self.on_rt(async move {
            let look = move || sh.likely_update_of(&hash, &name, multi_file, &files, folder.as_deref());
            Ok(tokio::task::spawn_blocking(look).await?)
        })
    }
}

impl Shared {
    fn likely_update_of(
        &self,
        hash: &str,
        name: &str,
        multi_file: bool,
        files: &[(Vec<String>, u64)],
        folder: Option<&Path>,
    ) -> Option<String> {
        let into: Vec<PathBuf> = folder
            .into_iter()
            .flat_map(|base| [base.to_owned(), base.join(name)])
            .filter_map(|folder| paths::listed_key(&folder).ok())
            .collect();
        let hashes: Vec<String> = {
            let store = self.store.lock();
            let downloads = store.seeds.iter().filter(|s| s.kind == Kind::Intake);
            downloads.map(|s| s.info_hash.clone()).collect()
        };
        if hashes.iter().any(|h| h == hash) {
            return None;
        }
        let new = Offered::new(files.iter().map(|(path, length)| (path.as_slice(), *length)));
        let mut best: Option<(u64, String)> = None;
        for hash in hashes {
            let Ok(meta) = self.metainfo(&hash) else { continue };
            if meta.multi_file != multi_file {
                continue;
            }
            let Ok(seed) = self.seed(&hash) else { continue };
            // Of one with files renamed here the .torrent has the names to compare.
            let meta = match seed.renames.is_empty() {
                true => meta,
                false => match std::fs::read(&seed.torrent_file).map_err(anyhow::Error::from)
                    .and_then(|bytes| Metainfo::parse_with(&bytes, seed.name_rules()))
                {
                    Ok(meta) => Arc::new(meta),
                    Err(_) => continue,
                },
            };
            let old = meta.files.iter().map(|f| (meta.own_path(f), f.length));
            let Some(like) = likeness(&new, old) else { continue };
            let is_there = || paths::listed_key(&seed.folder).is_ok_and(|there| into.contains(&there));
            let is_likely = like.is_half || like.shares_a_path && is_there();
            if is_likely && best.as_ref().is_none_or(|(most, _)| like.same > *most) {
                best = Some((like.same, hash));
            }
        }
        best.map(|(_, hash)| hash)
    }
}
