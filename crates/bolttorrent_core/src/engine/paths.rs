//! File ownership, aliases, and checks shared by add, rename, move and removal.
use super::*;

impl Shared {
    /// Every file an Air or Intake entry uses, with the torrent's name. A download being
    /// moved uses its files in both folders.
    pub(super) fn files_for_kind(&self, kind: Kind) -> anyhow::Result<HashMap<PathBuf, String>> {
        let mut seeds: Vec<Seed> = self
            .store
            .lock()
            .seeds
            .iter()
            .filter(|s| s.kind == kind)
            .cloned()
            .collect();
        if kind == Kind::Intake {
            let moving = self.moving.lock().clone();
            let targets: Vec<Seed> = seeds
                .iter()
                .filter_map(|seed| {
                    let folder = moving.get(&seed.info_hash)?.clone();
                    Some(Seed {
                        folder,
                        ..seed.clone()
                    })
                })
                .collect();
            seeds.extend(targets);
        }
        let mut out = HashMap::new();
        for seed in &seeds {
            let meta = match self.metainfo(&seed.info_hash) {
                Ok(meta) => meta,
                Err(_) => Arc::new(
                    read_seed_metainfo(seed)
                        .with_context(|| {
                            format!(
                                "Could not check the file paths for torrent \"{}\"",
                                seed.name
                            )
                        })?
                        .1,
                ),
            };
            for (rel, _) in meta.paths() {
                let path = seed.folder.join(rel);
                if kind == Kind::Intake {
                    // A download's unfinished file is `<name>.!qB` on disk.
                    let marked = crate::disk::with_incomplete_ext(&path);
                    out.insert(path_key(&marked)?, seed.name.clone());
                }
                out.insert(path_key(&path)?, seed.name.clone());
            }
        }
        Ok(out)
    }

    /// A download writes to (and may later delete) every file of its torrent in its folder.
    /// None of them may be a file Air seeds: that file is the user's original.
    pub(super) fn ensure_apart_from_air(
        &self,
        folder: &Path,
        meta: &Metainfo,
    ) -> anyhow::Result<()> {
        let air = self.files_for_kind(Kind::Air)?;
        for (rel, _) in meta.paths() {
            // Its `.!qB` name too: the download writes there while the file is unfinished.
            for path in crate::disk::both_names(&folder.join(&rel)) {
                if let Some(name) = air.get(&path_key(&path)?) {
                    anyhow::bail!(
                        "{} is being seeded in Air ({name}). The download would overwrite it. Choose a different folder",
                        path.display()
                    );
                }
            }
        }
        Ok(())
    }

    pub(super) fn ensure_apart_from_intake(
        &self,
        folder: &Path,
        meta: &Metainfo,
    ) -> anyhow::Result<()> {
        let intake = self.files_for_kind(Kind::Intake)?;
        for (rel, _) in meta.paths() {
            let path = folder.join(rel);
            if let Some(name) = intake.get(&path_key(&path)?) {
                bail!(
                    "{} belongs to the download \"{name}\" in Intake. Remove it from the list first and keep its files",
                    path.display()
                );
            }
        }
        Ok(())
    }

    /// Old lists can contain multiple downloads writing the same file. Block both
    /// owners before either one starts. Scan the list only once per session restore.
    pub(super) fn saved_download_conflicts(&self, seeds: &[Seed]) -> HashMap<String, PathBuf> {
        let mut owners = HashMap::new();
        let mut conflicts = HashMap::new();
        for seed in seeds.iter().filter(|s| s.kind == Kind::Intake) {
            let (Ok(root), Ok(meta)) = (path_key(&seed.folder), self.metainfo(&seed.info_hash))
            else {
                // attach reports a missing torrent or inaccessible folder separately.
                continue;
            };
            for path in download_names(&root, &meta) {
                if let Some(other) = owners.insert(path.clone(), &seed.info_hash) {
                    conflicts.insert(other.clone(), path.clone());
                    conflicts.insert(seed.info_hash.clone(), path);
                }
            }
        }
        conflicts
    }

    /// Both names are reserved even before a queued download has opened its files.
    /// A move reserves its new paths as well until the record changes folders.
    pub(super) fn check_download_paths(
        &self,
        folder: &Path,
        meta: &Metainfo,
    ) -> anyhow::Result<()> {
        check_output_paths(folder, meta)?;
        self.ensure_apart_from_air(folder, meta)?;
        let root = path_key(folder)?;
        let wanted: HashSet<_> = download_names(&root, meta).collect();
        let moving = self.moving.lock().clone();
        let others: Vec<_> = self
            .store
            .lock()
            .seeds
            .iter()
            .filter(|s| s.kind == Kind::Intake && s.info_hash != meta.info_hash)
            .map(|s| {
                (
                    s.info_hash.clone(),
                    s.folder.clone(),
                    s.shown_name().to_owned(),
                )
            })
            .collect();
        for (hash, old, name) in others {
            for other in std::iter::once(&old).chain(moving.get(&hash)) {
                let other_root = path_key(other)?;
                if !root.starts_with(&other_root) && !other_root.starts_with(&root) {
                    continue;
                }
                let info = self.metainfo(&hash).with_context(|| {
                    format!("Could not check the file paths for torrent \"{name}\"")
                })?;
                if let Some(path) = download_names(&other_root, &info).find(|p| wanted.contains(p))
                {
                    if other != &old {
                        return Err(MoveBusy(format!(
                            "The download \"{name}\" is being moved to {}. Try again when that move is done",
                            path.display()
                        ))
                        .into());
                    }
                    bail!(
                        "{} belongs to the download \"{name}\". Choose a different folder",
                        path.display()
                    );
                }
            }
        }
        Ok(())
    }
}

/// Refuses a finished download whose files were deleted or moved by hand, or whose drive is not
/// there. Attached without this, it would count as a new download into empty files.
pub(super) fn ensure_files_in_place(seed: &Seed, meta: &Metainfo) -> anyhow::Result<()> {
    let wanted: Vec<_> = meta
        .files
        .iter()
        .filter(|f| {
            f.length > 0
                && seed
                    .only_files
                    .as_ref()
                    .is_none_or(|chosen| chosen.contains(&f.index))
        })
        .collect();
    let missing = wanted
        .iter()
        .filter(|f| {
            let path = seed.folder.join(f.path.iter().collect::<PathBuf>());
            !crate::disk::both_names(&path)
                .iter()
                .any(|p| p.try_exists().unwrap_or(false))
        })
        .count();
    // No ": " in these messages: the window translates them link by link at ": ".
    let todo = "Put them back and check again. A check without them downloads them once more";
    let folder = seed.folder.display();
    ensure!(
        missing < wanted.len() || wanted.is_empty(),
        "The files are not in {folder}. {todo}"
    );
    ensure!(
        missing == 0,
        "{missing} of {} files are not in {folder}. {todo}",
        wanted.len()
    );
    Ok(())
}

pub(super) fn normalize_path_case(part: &std::ffi::OsStr) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(part.to_string_lossy().replace('/', "\\").to_lowercase())
    } else {
        PathBuf::from(part)
    }
}

pub(super) fn path_key(path: &Path) -> anyhow::Result<PathBuf> {
    let full =
        std::path::absolute(path).with_context(|| format!("Invalid path: {}", path.display()))?;
    for ancestor in full.ancestors().take_while(|path| path.is_absolute()) {
        let mut canonical = match std::fs::canonicalize(ancestor) {
            Ok(path) => path,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                return Err(e).with_context(|| format!("Could not check {}", path.display()));
            }
        };
        let tail = full.strip_prefix(ancestor).expect("ancestor is a prefix");
        for component in tail.components() {
            match component {
                Component::ParentDir => {
                    canonical.pop();
                }
                Component::Normal(name) => canonical.push(name),
                _ => {}
            }
        }
        return Ok(normalize_path_case(canonical.as_os_str()));
    }
    Ok(normalize_path_case(full.as_os_str()))
}

/// root has already been canonicalized. All components below it are checked for links.
fn download_names(root: &Path, meta: &Metainfo) -> impl Iterator<Item = PathBuf> {
    meta.paths()
        .flat_map(move |(rel, _)| crate::disk::both_names(&root.join(rel)))
        .map(|p| normalize_path_case(p.as_os_str()))
}

pub(super) fn check_output_paths(folder: &Path, meta: &Metainfo) -> anyhow::Result<()> {
    fn check(path: &Path, directory: bool) -> anyhow::Result<bool> {
        let metadata = match std::fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => {
                return Err(e).with_context(|| format!("Could not check {}", path.display()));
            }
        };
        let link = metadata.is_symlink();
        #[cfg(windows)]
        let link = {
            use std::os::windows::fs::MetadataExt;
            link || metadata.file_attributes() & 0x400 != 0
        };
        ensure!(
            !link
                && if directory {
                    metadata.is_dir()
                } else {
                    metadata.is_file()
                },
            "Unsafe download path: {}",
            path.display()
        );
        Ok(true)
    }

    ensure!(!folder.as_os_str().is_empty(), "Choose a download folder");
    check(folder, true)?;
    let mut names = HashSet::new();
    for (file, _) in meta.paths() {
        for rel in crate::disk::both_names(&file) {
            ensure!(
                names.insert(normalize_path_case(rel.as_os_str())),
                "Two files in the torrent would use the same path: {}",
                rel.display()
            );
        }
        let mut path = folder.to_owned();
        if let Some(parent) = file.parent() {
            for part in parent.components() {
                path.push(part);
                check(&path, true)?;
            }
        }
        let path = folder.join(file);
        let marked = crate::disk::with_incomplete_ext(&path);
        let full_exists = check(&path, false)?;
        let marked_exists = check(&marked, false)?;
        ensure!(
            !(full_exists && marked_exists),
            "Both {} and {} exist. Move one of them away first",
            path.display(),
            marked.display()
        );
    }
    Ok(())
}

pub(super) fn delete_intake_files(
    folder: &Path,
    meta: &Metainfo,
    own_folder: bool,
) -> anyhow::Result<()> {
    let mut directories = HashSet::new();
    for (rel, _) in meta.paths() {
        // An unfinished file may still have its `.!qB` ending.
        for path in crate::disk::both_names(&folder.join(&rel)) {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(e).with_context(|| format!("Could not delete {}", path.display()));
                }
            }
        }
        directories.extend(
            rel.ancestors()
                .skip(1)
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| folder.join(p)),
        );
    }
    let mut directories: Vec<_> = directories.into_iter().collect();
    directories.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    if own_folder {
        directories.push(folder.to_owned());
    }
    for dir in directories {
        match std::fs::remove_dir(&dir) {
            Ok(()) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::DirectoryNotEmpty
                ) => {}
            Err(e) => {
                return Err(e).with_context(|| format!("Could not delete {}", dir.display()));
            }
        }
    }
    Ok(())
}
