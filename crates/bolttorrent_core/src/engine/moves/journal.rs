//! Write-ahead manifest for one download. seeds.json is the commit point. If it
//! still names the source, only verified files missing there are moved back.
use super::*;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Stamp {
    volume: u64,
    id: u64,
    bytes: u64,
    modified: SystemTime,
}

impl Stamp {
    pub(super) fn read(file: &File) -> std::io::Result<Self> {
        let meta = file.metadata()?;
        #[cfg(windows)]
        let (volume, id) = {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::Storage::FileSystem::{
                BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
            };
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            // SAFETY: the File owns the live handle and info is writable throughout the call.
            if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
                return Err(std::io::Error::last_os_error());
            }
            (
                u64::from(info.dwVolumeSerialNumber),
                (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
            )
        };
        #[cfg(unix)]
        let (volume, id) = {
            use std::os::unix::fs::MetadataExt;
            (meta.dev(), meta.ino())
        };
        Ok(Self {
            volume,
            id,
            bytes: meta.len(),
            modified: meta.modified()?,
        })
    }

    pub(super) fn at(path: &Path) -> anyhow::Result<Option<Self>> {
        match fs::symlink_metadata(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
            Ok(m) => {
                ensure!(m.is_file(), "Not a regular file: {}", path.display());
                Ok(Some(Self::read(&File::open(path)?)?))
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Entry {
    rel: PathBuf,
    original: Stamp,
}

/// A drive letter can be reused by an entirely different disk between launches.
/// Record the volume hosting each folder, including when a new folder has no files.
fn volume(path: &Path) -> anyhow::Result<u64> {
    let existing = path
        .ancestors()
        .find(|p| p.is_dir())
        .context("Drive unavailable")?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;
        let dir = File::options()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(existing)?;
        Ok(Stamp::read(&dir)?.volume)
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(existing.metadata()?.dev())
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct Journal {
    hash: String,
    operation: u64,
    volumes: [u64; 2],
    from: PathBuf,
    to: PathBuf,
    entries: Vec<Entry>,
    #[serde(skip)]
    path: PathBuf,
    #[serde(skip)]
    pub(super) share: Arc<MoveShare>,
}

impl Journal {
    pub(super) fn begin(
        data: &Path,
        hash: &str,
        from: &Path,
        to: &Path,
        files: &[(PathBuf, u64)],
    ) -> anyhow::Result<Self> {
        let path = data.join("moves").join(format!("{hash}.json"));
        ensure!(!path.try_exists()?, "A previous move still needs recovery");
        let mut entries = Vec::new();
        for (rel, _) in files {
            if let Some(original) = Stamp::at(&from.join(rel))? {
                ensure!(
                    !to.join(rel).try_exists()?,
                    "Destination already exists: {}",
                    to.join(rel).display()
                );
                entries.push(Entry {
                    rel: rel.clone(),
                    original,
                });
            }
        }
        let plan = Self {
            hash: hash.into(),
            operation: rand::random(),
            volumes: [volume(from)?, volume(to)?],
            from: from.into(),
            to: to.into(),
            entries,
            path,
            share: Arc::default(),
        };
        fs::create_dir_all(data.join("moves"))?;
        crate::store::save_json(&plan.path, &plan)?;
        Ok(plan)
    }

    // A rename keeps its file ID. A copy gets a new ID, recorded before publication.
    pub(super) fn receipt(&self, n: usize, forward: bool) -> PathBuf {
        self.path.with_extension(format!(
            "{}.{n}.{}",
            self.operation,
            if forward { "out" } else { "back" }
        ))
    }

    fn verified(&self, n: usize, forward: bool, stamp: &Stamp) -> anyhow::Result<bool> {
        if *stamp == self.entries[n].original {
            return Ok(true);
        }
        let proof = self.receipt(n, forward);
        if !proof.try_exists()? {
            return Ok(false);
        }
        Ok(serde_json::from_slice::<Stamp>(&fs::read(proof)?)? == *stamp)
    }

    pub(super) fn transfer(&self, forward: bool, name: &str) -> anyhow::Result<()> {
        ensure!(
            self.volumes == [volume(&self.from)?, volume(&self.to)?],
            "A different disk is mounted at the saved path"
        );
        let (from, to) = if forward {
            (&self.from, &self.to)
        } else {
            (&self.to, &self.from)
        };
        let mut progress = MoveProgress {
            name,
            total: self
                .entries
                .iter()
                .fold(0u64, |n, e| n.saturating_add(e.original.bytes)),
            done: 0,
            logged: Instant::now(),
            share: &self.share,
        };
        let mut pending = Vec::new();
        // Preflight every entry before changing even one. A detached volume must not
        // be mistaken for an empty source or for a successful rollback.
        for (i, entry) in self.entries.iter().enumerate() {
            let src = from.join(&entry.rel);
            let dst = to.join(&entry.rel);
            if let Some(found) = Stamp::at(&dst)? {
                ensure!(
                    !forward && self.verified(i, false, &found)?,
                    "File already exists or changed: {}",
                    dst.display()
                );
                continue;
            }
            let found = Stamp::at(&src)?.with_context(|| {
                format!("File missing from both folders: {}", entry.rel.display())
            })?;
            ensure!(
                self.verified(i, !forward, &found)?,
                "File changed: {}",
                src.display()
            );
            pending.push((i, src, dst, found));
        }
        for (i, src, dst, stamp) in pending {
            ensure!(
                Stamp::at(&src)?.as_ref() == Some(&stamp),
                "File changed: {}",
                src.display()
            );
            move_file(&src, &dst, &mut progress, Some(&self.receipt(i, forward)))?;
            progress.done = progress.done.saturating_add(stamp.bytes);
            progress.report(0);
        }
        Ok(())
    }

    pub(super) fn clear(&self) -> anyhow::Result<()> {
        fs::remove_file(&self.path)?;
        // Most moves are on one volume and have no receipts. Avoid a pair of
        // failing filesystem operations per file in that common case.
        let prefix = format!("{}.{}.", self.hash, self.operation);
        if let Some(dir) = self.path.parent()
            && let Ok(entries) = fs::read_dir(dir)
        {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(tail) = name.to_str().and_then(|s| s.strip_prefix(&prefix)) else {
                    continue;
                };
                if let Some((index, "out" | "back")) = tail.split_once('.')
                    && index.parse::<usize>().is_ok_and(|i| i < self.entries.len())
                {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
        Ok(())
    }

    fn recover(&self, shared: &Shared) -> anyhow::Result<()> {
        let seed = shared.seed(&self.hash)?;
        ensure!(
            seed.kind == Kind::Intake && (seed.folder == self.from || seed.folder == self.to),
            "The saved folder has changed"
        );
        let meta = shared.metainfo(&self.hash)?;
        ensure!(
            self.from.is_absolute()
                && self.to.is_absolute()
                && path_key(&self.from)? != path_key(&self.to)?,
            "Invalid move roots"
        );
        shared.check_download_paths(&self.from, &meta)?;
        shared.check_download_paths(&self.to, &meta)?;
        let mut allowed: HashSet<_> = meta
            .paths()
            .flat_map(|(p, _)| crate::disk::both_names(&p))
            .collect();
        for entry in &self.entries {
            ensure!(allowed.remove(&entry.rel), "Unknown file in move manifest");
        }
        if seed.folder == self.from {
            self.transfer(false, seed.shown_name())?;
        } else {
            // A committed move may have lost the last directory write. Fail closed
            // if any destination is missing or has since been replaced.
            for (i, item) in self.entries.iter().enumerate() {
                let file = self.to.join(&item.rel);
                let stamp =
                    Stamp::at(&file)?.with_context(|| format!("Missing {}", file.display()))?;
                ensure!(
                    self.verified(i, true, &stamp)?,
                    "Destination changed: {}",
                    file.display()
                );
            }
        }
        self.clear()
    }
}

/// Runs before either session opens any files. Unreadable records are kept for inspection.
pub(in crate::engine) fn recover_all(shared: &Shared) -> anyhow::Result<()> {
    let dir = shared.data_dir.join("moves");
    if !dir.try_exists()? {
        return Ok(());
    }
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let mut plan: Journal = serde_json::from_slice(&fs::read(&path)?)
            .with_context(|| format!("Unreadable move manifest: {}", path.display()))?;
        ensure!(
            path.file_stem() == Some(plan.hash.as_ref()) && Id20::from_str(&plan.hash).is_ok(),
            "Invalid move manifest: {}",
            path.display()
        );
        plan.path = path;
        plan.recover(shared).with_context(|| format!("Cannot recover a file move between {} and {}. Reconnect both drives and retry. Manifest: {}", plan.from.display(), plan.to.display(), plan.path.display()))?;
    }
    Ok(())
}
