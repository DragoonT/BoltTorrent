//! A quick look at a .torrent and a folder before adding: do the files exist with the
//! right sizes? This costs a few `stat` calls, no hashing, so the UI can show the answer
//! while the user is still choosing.

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, anyhow, bail};
use librqbit::torrent_from_bytes;

use crate::{engine::PreviewFile, status::host_of};

#[derive(Debug, Clone)]
pub struct Analysis {
    /// Lower-case hex.
    pub info_hash: String,
    pub name: String,
    pub total_bytes: u64,
    pub files_total: usize,
    pub files_found: usize,
    pub missing: Vec<String>,
    pub wrong_size: Vec<String>,
    /// The folder the files are really read from (the chosen one, or the release folder
    /// inside it).
    pub folder: PathBuf,
    pub private: bool,
    pub tracker_hosts: Vec<String>,
}

impl Analysis {
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty() && self.wrong_size.is_empty()
    }

    /// Why this torrent cannot be seeded from the chosen folder, in plain words.
    pub fn problem(&self) -> Option<String> {
        if self.is_complete() {
            return None;
        }
        let show = |v: &[String]| {
            let mut s = v.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
            if v.len() > 3 {
                s.push_str(&format!(" и ещё {}", v.len() - 3));
            }
            s
        };
        let mut parts = Vec::new();
        if !self.missing.is_empty() {
            parts.push(format!("нет файлов: {}", show(&self.missing)));
        }
        if !self.wrong_size.is_empty() {
            parts.push(format!("размер не совпадает: {}", show(&self.wrong_size)));
        }
        Some(format!(
            "В папке {} найдено {} из {} файлов; {}",
            self.folder.display(),
            self.files_found,
            self.files_total,
            parts.join("; ")
        ))
    }
}

fn sizes_match(base: &Path, files: &[(PathBuf, u64)]) -> usize {
    files
        .iter()
        .filter(|(rel, len)| {
            std::fs::metadata(base.join(rel))
                .map(|m| m.is_file() && m.len() == *len)
                .unwrap_or(false)
        })
        .count()
}

#[derive(Debug)]
pub(crate) struct Metainfo {
    pub info_hash: String,
    pub name: String,
    pub total_bytes: u64,
    pub private: bool,
    pub tracker_hosts: Vec<String>,
    pub files: Vec<PreviewFile>,
    pub multi_file: bool,
}

impl Metainfo {
    pub fn parse(bytes: &[u8]) -> anyhow::Result<Self> {
        let meta = torrent_from_bytes(bytes)
            .map_err(|e| anyhow!("это не похоже на .torrent файл ({e})"))?;
        Self::from_torrent(meta)
    }

    pub fn from_torrent<B: AsRef<[u8]>>(meta: librqbit::TorrentMetaV1<B>) -> anyhow::Result<Self> {
        let mut tracker_hosts: Vec<_> = meta
            .iter_announce()
            .filter_map(|t| std::str::from_utf8(t.as_ref()).ok())
            .map(host_of)
            .collect();
        tracker_hosts.sort_unstable();
        tracker_hosts.dedup();
        let info = meta
            .info
            .data
            .validate()
            .map_err(|e| anyhow!("повреждённый .torrent: {e}"))?;

        let mut files = Vec::new();
        let mut total_bytes = 0u64;
        for (index, fd) in info.iter_file_details().enumerate() {
            if fd.attrs().padding {
                continue;
            }
            let path: Vec<_> = fd
                .filename
                .iter_components()
                .map(|c| c.into_owned())
                .collect();
            for component in &path {
                validate_component(component)?;
            }
            total_bytes += fd.len;
            files.push(PreviewFile {
                index,
                path,
                length: fd.len,
            });
        }
        anyhow::ensure!(!files.is_empty(), "в .torrent нет файлов");

        let name = info.name().map(|n| n.into_owned()).unwrap_or_default();
        if !name.is_empty() {
            validate_component(&name)?;
        }
        Ok(Self {
            info_hash: meta.info_hash.as_string(),
            name,
            total_bytes,
            private: info.info().private,
            tracker_hosts,
            files,
            multi_file: info.info().files.is_some(),
        })
    }

    pub fn selected_bytes(&self, selection: Option<&[usize]>) -> u64 {
        match selection {
            None => self.total_bytes,
            Some(indices) => indices
                .iter()
                .filter_map(|i| self.files.binary_search_by_key(i, |f| f.index).ok())
                .map(|pos| self.files[pos].length)
                .sum(),
        }
    }

    pub fn validate_selection(&self, selection: &mut Vec<usize>) -> anyhow::Result<()> {
        selection.sort_unstable();
        selection.dedup();
        anyhow::ensure!(!selection.is_empty(), "выберите хотя бы один файл");
        for index in selection {
            anyhow::ensure!(
                self.files.binary_search_by_key(index, |f| f.index).is_ok(),
                "в .torrent нет доступного файла с индексом {index}"
            );
        }
        Ok(())
    }

    pub fn paths(&self) -> impl Iterator<Item = (PathBuf, u64)> + '_ {
        self.files
            .iter()
            .map(|f| (f.path.iter().collect(), f.length))
    }
}

pub(crate) fn validate_component(name: &str) -> anyhow::Result<()> {
    let path = Path::new(name);
    let mut parts = path.components();
    let normal = matches!(parts.next(), Some(Component::Normal(part)) if part == name);
    if !normal || parts.next().is_some() || name.contains(['/', '\\', '\0']) {
        bail!("в .torrent есть небезопасное имя: {name}");
    }
    #[cfg(windows)]
    {
        let device = name
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end()
            .to_ascii_uppercase();
        let reserved = matches!(
            device.as_str(),
            "CON" | "CONIN$" | "CONOUT$" | "PRN" | "AUX" | "NUL"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            device.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
        if reserved
            || name.ends_with(['.', ' '])
            || name.chars().any(|c| c < ' ' || ":<>\"|?*".contains(c))
        {
            bail!("в .torrent есть небезопасное имя Windows: {name}");
        }
    }
    Ok(())
}

/// Parses the torrent and compares it with the folder. The folder may be the release
/// folder itself or the folder that contains it.
pub fn analyze(torrent_bytes: &[u8], chosen: &Path) -> anyhow::Result<Analysis> {
    analyze_metainfo(&Metainfo::parse(torrent_bytes)?, chosen)
}

pub(crate) fn analyze_metainfo(meta: &Metainfo, chosen: &Path) -> anyhow::Result<Analysis> {
    let files: Vec<_> = meta.paths().collect();
    let mut candidates = Vec::new();
    if chosen.is_file() {
        if let Some(parent) = chosen.parent() {
            candidates.push(parent.to_path_buf());
        }
    } else {
        candidates.push(chosen.to_path_buf());
        if meta.multi_file && !meta.name.is_empty() {
            candidates.push(chosen.join(&meta.name));
        }
    }
    let folder = candidates
        .iter()
        .max_by_key(|c| {
            // max_by_key keeps the last of equal elements; prefer the first (chosen) one.
            (
                sizes_match(c, &files),
                std::cmp::Reverse(c.as_os_str().len()),
            )
        })
        .cloned()
        .context("no folder")?;

    let mut missing = Vec::new();
    let mut wrong_size = Vec::new();
    let mut found = 0;
    for (rel, len) in &files {
        match std::fs::metadata(folder.join(rel)) {
            Ok(m) if m.is_file() && m.len() == *len => found += 1,
            Ok(m) if m.is_file() => wrong_size.push(rel.display().to_string()),
            _ => missing.push(rel.display().to_string()),
        }
    }

    Ok(Analysis {
        info_hash: meta.info_hash.clone(),
        name: meta.name.clone(),
        total_bytes: meta.total_bytes,
        files_total: files.len(),
        files_found: found,
        missing,
        wrong_size,
        folder,
        private: meta.private,
        tracker_hosts: meta.tracker_hosts.clone(),
    })
}
