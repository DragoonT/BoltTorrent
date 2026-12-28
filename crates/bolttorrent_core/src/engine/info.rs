//! What a torrent is, read out: its .torrent file and its magnet link.

use super::*;
use crate::status::TorrentInfo;

impl Engine {
    /// Our copy of the torrent's .torrent file.
    pub fn torrent_file(&self, hash: &str) -> anyhow::Result<PathBuf> {
        let seed = self.shared.seed(hash)?;
        ensure!(
            seed.torrent_file.is_file(),
            "File not found: {}",
            seed.torrent_file.display()
        );
        Ok(seed.torrent_file)
    }

    pub fn torrent_info(&self, hash: &str) -> anyhow::Result<TorrentInfo> {
        let meta = self.shared.metainfo(hash)?;
        Ok(TorrentInfo {
            comment: meta.comment.clone(),
            created_by: meta.created_by.clone(),
            creation_unix: meta.creation_unix,
            piece_length: meta.piece_length,
            pieces: meta.pieces,
            private: meta.private,
            info_hash_v2: meta.info_hash_v2.clone(),
        })
    }

    /// For each torrent a number that changes when `torrent_info`, `files`, `trackers` or
    /// `magnet_link` may say something new of it (its files renamed, its trackers changed,
    /// another .torrent file): who keeps a copy of them sees when to read them again.
    pub fn info_marks(&self) -> HashMap<String, u64> {
        let mut marks: HashMap<String, u64> = self
            .shared
            .store
            .lock()
            .seeds
            .iter()
            .map(|seed| (seed.info_hash.clone(), seed_mark(seed)))
            .collect();
        for (hash, meta) in self.shared.metadata.lock().iter() {
            if let Some(mark) = marks.get_mut(hash) {
                *mark = with_metainfo(*mark, meta);
            }
        }
        marks
    }

    /// `info_marks` of one torrent; 0 for an unknown one.
    pub fn info_mark(&self, hash: &str) -> u64 {
        let Some(mark) = self.shared.store.lock().find(hash).map(seed_mark) else {
            return 0;
        };
        match self.shared.metainfo(hash) {
            Ok(meta) => with_metainfo(mark, &meta),
            Err(_) => mark,
        }
    }

    /// A magnet link with the torrent's name and its trackers (personal keys included: the
    /// link is for the user to copy). Of a direct download (issue #46), the link it came from.
    pub fn magnet_link(&self, hash: &str) -> anyhow::Result<String> {
        if let Some(link) = self.shared.direct_link(hash) {
            return Ok(link);
        }
        let mut link = self.bare_link(hash)?;
        let (seed, meta) = (self.shared.seed(hash)?, self.shared.metainfo(hash)?);
        for tracker in effective_trackers(&seed, &meta) {
            link.push_str("&tr=");
            link.extend(url::form_urlencoded::byte_serialize(tracker.url.as_bytes()));
        }
        Ok(link)
    }

    /// `magnet_link` without a tracker, for another person: whoever opens it finds this computer
    /// through the DHT. An announce address may hold the owner's personal key, which no one can tell
    /// by looking at it, and the torrent may be in the list from the day it was made for a tracker.
    pub fn bare_link(&self, hash: &str) -> anyhow::Result<String> {
        if let Some(link) = self.shared.direct_link(hash) {
            return Ok(link);
        }
        let seed = self.shared.seed(hash)?;
        let meta = self.shared.metainfo(hash)?;
        // BEP 52: a hybrid torrent has both hashes in its link; a pure v2 one only `btmh`.
        let mut link = match meta.info_hash_v2.as_deref() {
            Some(v2) if meta.v2_only => format!("magnet:?xt=urn:btmh:1220{v2}"),
            Some(v2) => format!("magnet:?xt=urn:btih:{}&xt=urn:btmh:1220{v2}", seed.info_hash),
            None => format!("magnet:?xt=urn:btih:{}", seed.info_hash),
        };
        if !meta.name.is_empty() {
            link.push_str("&dn=");
            link.extend(url::form_urlencoded::byte_serialize(meta.name.as_bytes()));
        }
        Ok(link)
    }
}

/// What of a torrent's record its files, trackers and magnet link depend on (`info_marks`).
fn seed_mark(seed: &Seed) -> u64 {
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};
    let mut h = DefaultHasher::new();
    (seed.kind == Kind::Air, seed.added_unix, &seed.torrent_file, &seed.renames).hash(&mut h);
    for (index, kept) in &seed.deleted_files {
        (index, kept.head, kept.tail).hash(&mut h);
    }
    for t in seed.trackers.iter().flatten() {
        (&t.url, t.tier).hash(&mut h);
    }
    seed.trackers.is_some().hash(&mut h);
    h.finish()
}

fn with_metainfo(mark: u64, meta: &Arc<Metainfo>) -> u64 {
    mark.rotate_left(1) ^ (Arc::as_ptr(meta) as usize as u64)
}
