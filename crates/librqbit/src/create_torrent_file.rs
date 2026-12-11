use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::Context;
use bencode::{WithRawBytes, bencode_serialize_to_writer};
use buffers::ByteBufOwned;
use bytes::Bytes;
use librqbit_core::Id20;
use librqbit_core::magnet::Magnet;
use librqbit_core::torrent_metainfo::{TorrentMetaV1File, TorrentMetaV1Info, TorrentMetaV1Owned};
use sha1w::ISha1;

use crate::spawn_utils::BlockingSpawner;

/// How far the hashing of a new torrent got.
#[derive(Debug, Default)]
pub struct CreateTorrentProgress {
    done: AtomicU64,
    total: AtomicU64,
}

impl CreateTorrentProgress {
    /// (bytes hashed, bytes to hash). The total is known once the files are listed.
    pub fn get(&self) -> (u64, u64) {
        (
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct CreateTorrentOptions<'a> {
    pub name: Option<&'a str>,
    /// Announce URLs. Each one becomes its own tier, in this order, and the first one is
    /// also written as `announce`.
    pub trackers: Vec<String>,
    /// None picks a size that gives roughly 1500 pieces (16 KiB..16 MiB).
    pub piece_length: Option<u32>,
    /// Sets `private=1` in the info dictionary (no DHT, PEX or LSD for this torrent).
    pub private: bool,
    pub comment: Option<String>,
    pub progress: Option<Arc<CreateTorrentProgress>>,
    /// BEP 19 web seeds written as `url-list`.
    pub web_seeds: Vec<String>,
}

/// Every file under `dir` (symbolic links are not followed), in a stable order.
fn walk_dir_find_paths(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(dir) {
        let entry = entry.with_context(|| format!("error walking {dir:?}"))?;
        if entry.file_type().is_file() {
            out.push(entry.into_path());
        }
    }
    out.sort();
    Ok(out)
}

fn compute_info_hash(t: &TorrentMetaV1Info<ByteBufOwned>) -> anyhow::Result<(Id20, Bytes)> {
    let mut bytes = Vec::new();
    bencode_serialize_to_writer(t, &mut bytes)?;
    let hash = Id20::new({
        let mut h = sha1w::Sha1::new();
        h.update(&bytes);
        h.finish()
    });
    Ok((hash, bytes.into()))
}

fn choose_piece_length(total_bytes: u64) -> u32 {
    const MIN: u64 = 16 * 1024;
    const MAX: u64 = 16 * 1024 * 1024;
    let length = (total_bytes / 1500).next_power_of_two().clamp(MIN, MAX);
    u32::try_from(length).expect("clamped to 16 MiB")
}

fn osstr_to_bytes(o: &OsStr) -> anyhow::Result<Vec<u8>> {
    Ok(o.to_str()
        .with_context(|| format!("file name {o:?} is not valid Unicode"))?
        .as_bytes()
        .to_vec())
}

struct CreateTorrentRawResult {
    info: TorrentMetaV1Info<ByteBufOwned>,
    output_folder: PathBuf,
}

async fn create_torrent_raw<'a>(
    path: &'a Path,
    options: CreateTorrentOptions<'a>,
    spawner: &BlockingSpawner,
) -> anyhow::Result<CreateTorrentRawResult> {
    anyhow::ensure!(
        path.try_exists()
            .with_context(|| format!("cannot access {path:?}"))?,
        "path {path:?} doesn't exist"
    );
    let basename = path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("cannot determine basename of {path:?}"))?;
    let is_dir = path.is_dir();
    let single_file_mode = !is_dir;
    let name: ByteBufOwned = match options.name {
        Some(name) => name.as_bytes().into(),
        None => osstr_to_bytes(basename)?.into(),
    };
    let output_folder: PathBuf;

    let input_files = if is_dir {
        output_folder = path.to_owned();
        let files = walk_dir_find_paths(path)?;
        anyhow::ensure!(!files.is_empty(), "there are no files in {path:?}");
        files
    } else {
        output_folder = path
            .canonicalize()?
            .parent()
            .context("single file has no parent")?
            .to_path_buf();
        vec![path.to_owned()]
    };

    let mut total_bytes = 0u64;
    for file in &input_files {
        total_bytes += std::fs::metadata(file)
            .with_context(|| format!("error reading the size of {file:?}"))?
            .len();
    }
    let progress = options.progress.clone().unwrap_or_default();
    progress.done.store(0, Ordering::Relaxed);
    progress.total.store(total_bytes, Ordering::Relaxed);

    let piece_length = options
        .piece_length
        .unwrap_or_else(|| choose_piece_length(total_bytes));
    anyhow::ensure!(piece_length > 0, "piece length must be positive");

    const READ_SIZE: usize = 1024 * 1024;
    let mut read_buf = vec![0; READ_SIZE];

    let _permit = spawner.semaphore().acquire_owned().await?;

    let mut in_piece = 0u32;
    let mut piece_checksum = sha1w::Sha1::new();
    let mut piece_hashes = Vec::<u8>::new();
    let mut output_files: Vec<TorrentMetaV1File<ByteBufOwned>> = Vec::new();
    let mut single_length = 0;

    for file in input_files {
        let mut length = 0u64;
        let mut fd =
            std::fs::File::open(&file).with_context(|| format!("error opening {file:?}"))?;

        loop {
            // Reading and hashing a block happen together outside the async workers. The hash
            // state is not Send on every platform, so there is no await from here on.
            let size = spawner.block_in_place(|| -> anyhow::Result<usize> {
                let size = fd
                    .read(&mut read_buf)
                    .with_context(|| format!("error reading {file:?}"))?;
                let mut data = &read_buf[..size];
                while !data.is_empty() {
                    let room = (piece_length - in_piece) as usize;
                    let take = room.min(data.len());
                    piece_checksum.update(&data[..take]);
                    in_piece += u32::try_from(take)?;
                    data = &data[take..];
                    if in_piece == piece_length {
                        let full = std::mem::replace(&mut piece_checksum, sha1w::Sha1::new());
                        piece_hashes.extend_from_slice(&full.finish());
                        in_piece = 0;
                    }
                }
                Ok(size)
            })?;
            if size == 0 {
                break;
            }
            length += size as u64;
            progress.done.fetch_add(size as u64, Ordering::Relaxed);
        }

        if single_file_mode {
            single_length = length;
        } else {
            let relative = file
                .strip_prefix(path)
                .context("internal error, can't strip prefix")?;
            let path = relative
                .components()
                .map(|c| osstr_to_bytes(c.as_os_str()).map(ByteBufOwned::from))
                .collect::<anyhow::Result<Vec<_>>>()?;
            output_files.push(TorrentMetaV1File {
                length,
                path,
                attr: None,
                sha1: None,
                symlink_path: None,
            });
        }
    }

    // The last, shorter piece; nothing when the data ended exactly on a piece boundary.
    if in_piece > 0 {
        piece_hashes.extend_from_slice(&piece_checksum.finish());
    }
    Ok(CreateTorrentRawResult {
        info: TorrentMetaV1Info {
            name: Some(name),
            pieces: piece_hashes.into(),
            piece_length,
            length: single_file_mode.then_some(single_length),
            md5sum: None,
            files: (!single_file_mode).then_some(output_files),
            attr: None,
            sha1: None,
            symlink_path: None,
            private: options.private,
            meta_version: None,
            file_tree: None,
        },
        output_folder,
    })
}

#[derive(Debug)]
pub struct CreateTorrentResult {
    pub meta: TorrentMetaV1Owned,
    pub output_folder: PathBuf,
}

impl CreateTorrentResult {
    pub fn as_info(&self) -> &TorrentMetaV1Owned {
        &self.meta
    }

    pub fn info_hash(&self) -> Id20 {
        self.meta.info_hash
    }

    pub fn as_magnet(&self) -> Magnet {
        let trackers = self
            .meta
            .iter_announce()
            .map(|i| std::str::from_utf8(i.as_ref()).unwrap().to_owned())
            .collect();
        Magnet::from_id20(self.info_hash(), trackers, None)
    }

    pub fn as_bytes(&self) -> anyhow::Result<Bytes> {
        let mut b = Vec::new();
        bencode_serialize_to_writer(&self.meta, &mut b).context("error serializing torrent")?;
        Ok(b.into())
    }
}

pub async fn create_torrent<'a>(
    path: &'a Path,
    options: CreateTorrentOptions<'a>,
    spawner: &BlockingSpawner,
) -> anyhow::Result<CreateTorrentResult> {
    let trackers: Vec<ByteBufOwned> = options
        .trackers
        .iter()
        .map(|t| ByteBufOwned::from(t.as_bytes()))
        .collect();
    let comment = options
        .comment
        .as_deref()
        .map(|c| ByteBufOwned::from(c.as_bytes()));
    let url_list: Vec<ByteBufOwned> = options
        .web_seeds
        .iter()
        .map(|u| ByteBufOwned::from(u.as_bytes()))
        .collect();
    let res = create_torrent_raw(path, options, spawner).await?;
    let (info_hash, bytes) = compute_info_hash(&res.info).context("error computing info hash")?;
    let creation_date = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| usize::try_from(d.as_secs()).ok());
    Ok(CreateTorrentResult {
        meta: TorrentMetaV1Owned {
            announce: trackers.first().cloned(),
            announce_list: trackers.into_iter().map(|t| vec![t]).collect(),
            info: WithRawBytes {
                data: res.info,
                raw_bytes: ByteBufOwned(bytes),
            },
            comment,
            created_by: None,
            encoding: Some(b"utf-8"[..].into()),
            publisher: None,
            publisher_url: None,
            creation_date,
            url_list,
            httpseeds: Vec::new(),
            info_hash,
            piece_layers: None,
            info_hash_v2: None,
        },
        output_folder: res.output_folder,
    })
}

#[cfg(test)]
mod tests {
    use librqbit_core::torrent_metainfo::torrent_from_bytes;

    use crate::{create_torrent, spawn_utils::BlockingSpawner};

    #[tokio::test]
    async fn test_create_torrent() {
        use crate::tests::test_util;

        let dir = test_util::create_default_random_dir_with_torrents(
            3,
            1000 * 1000,
            Some("rqbit_test_create_torrent"),
        );
        let torrent = create_torrent(dir.path(), Default::default(), &BlockingSpawner::new(1))
            .await
            .unwrap();

        let bytes = torrent.as_bytes().unwrap();

        let deserialized = torrent_from_bytes(&bytes).unwrap();
        assert_eq!(torrent.info_hash(), deserialized.info_hash);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn private_flag_trackers_and_exact_piece_boundary() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Release");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        // 3 pieces of 16 KiB exactly: no extra hash for an empty last piece.
        std::fs::write(root.join("a.bin"), vec![1u8; 16 * 1024]).unwrap();
        std::fs::write(root.join("sub").join("b.bin"), vec![2u8; 32 * 1024]).unwrap();
        let progress = std::sync::Arc::new(crate::CreateTorrentProgress::default());
        let torrent = create_torrent(
            &root,
            crate::CreateTorrentOptions {
                trackers: vec![
                    "http://a.example/ann".into(),
                    "udp://b.example:1/ann".into(),
                ],
                piece_length: Some(16 * 1024),
                private: true,
                comment: Some("hello".into()),
                progress: Some(progress.clone()),
                ..Default::default()
            },
            &BlockingSpawner::new(1),
        )
        .await
        .unwrap();
        assert_eq!(progress.get(), (48 * 1024, 48 * 1024));
        let bytes = torrent.as_bytes().unwrap();
        let parsed = torrent_from_bytes(&bytes).unwrap();
        assert_eq!(parsed.info_hash, torrent.info_hash());
        assert!(parsed.info.data.private);
        assert_eq!(parsed.info.data.pieces.as_ref().len(), 3 * 20);
        assert_eq!(parsed.announce_list.len(), 2, "one tier per tracker");
        assert_eq!(
            parsed.announce.as_ref().map(|a| a.as_ref().to_vec()),
            Some(b"http://a.example/ann".to_vec())
        );
        assert_eq!(
            parsed.comment.as_ref().map(|c| c.as_ref().to_vec()),
            Some(b"hello".to_vec())
        );
    }

    #[test]
    fn automatic_piece_length() {
        use super::choose_piece_length;
        assert_eq!(choose_piece_length(0), 16 * 1024);
        assert_eq!(choose_piece_length(700_000_000), 512 * 1024);
        assert_eq!(choose_piece_length(4_000_000_000), 4 * 1024 * 1024);
        assert_eq!(choose_piece_length(u64::MAX / 2), 16 * 1024 * 1024);
    }
}
