use std::{collections::HashSet, sync::Arc, time::Instant};

use tracing::{trace, warn};

use crate::{
    chunk_tracker::{ChunkTracker, HaveNeededSelected},
    size_text::SizeText,
    storage::TorrentStorage,
    type_aliases::FileStorage,
};

use super::{ManagedTorrentShared, TorrentMetadata, streaming::TorrentStreams};

pub struct TorrentStatePaused {
    pub(crate) shared: Arc<ManagedTorrentShared>,
    pub(crate) metadata: Arc<TorrentMetadata>,
    pub(crate) files: FileStorage,
    pub(crate) chunk_tracker: ChunkTracker,
    pub(crate) streams: Arc<TorrentStreams>,
}

/// Gives the chosen files their length on disk. One that cannot get it is only logged: the
/// first piece written to it fails with the reason. `on_disk`: the lengths they have, when they were
/// looked at a moment ago.
pub(crate) fn size_chosen_files(
    shared: &ManagedTorrentShared,
    metadata: &TorrentMetadata,
    files: &dyn TorrentStorage,
    chosen: impl Iterator<Item = usize>,
    on_disk: Option<&[Option<u64>]>,
) {
    for idx in chosen {
        let Some(fi) = metadata.file_infos.get(idx) else {
            continue;
        };
        if fi.attrs.padding {
            continue;
        }
        // Issue #72: the pieces that were hashed are still here after it.
        let is_known = || shared.hashed.knows(files, idx);
        let grows = match on_disk {
            Some(lengths) => lengths.get(idx).copied().flatten() != Some(fi.len) && is_known(),
            None => {
                let there = || files.look_on_disk(idx).ok().flatten().map(|there| there.length);
                is_known() && there() != Some(fi.len)
            }
        };
        let _ours = grows.then(|| shared.hashed.own_write(files, idx));
        let now = Instant::now();
        if let Err(err) = files.ensure_file_length(idx, fi.len) {
            warn!(
                id=?shared.id, info_hash = ?shared.info_hash,
                "Error setting length for file {:?} to {}: {:#?}",
                fi.relative_filename, fi.len, err
            );
        } else {
            trace!(
                "Set length for file {:?} to {} in {:?}",
                fi.relative_filename,
                SizeText(fi.len),
                now.elapsed()
            );
        }
    }
}

impl TorrentStatePaused {
    pub(crate) fn is_whole(&self) -> bool {
        let hns = self.hns();
        hns.progress() >= hns.total()
    }

    /// The chosen files of one that lacks something get their length. One with pieces still to be read
    /// gets it when they are (`live/rest_check.rs`).
    pub(crate) fn size_files(&self, chosen: Option<&[usize]>) {
        if self.is_whole() || self.chunk_tracker.unread().is_some() {
            return;
        }
        let files = (0..self.metadata.file_infos.len()).filter(|i| chosen.is_none_or(|c| c.contains(i)));
        self.shared
            .spawner
            .block_in_place(|| size_chosen_files(&self.shared, &self.metadata, &*self.files, files, None));
    }

    /// `added` are the files that were not chosen before: they get their length now, as the
    /// ones chosen from the start did after the check.
    pub(crate) fn update_only_files(
        &mut self,
        only_files: &HashSet<usize>,
        added: &[usize],
    ) -> anyhow::Result<()> {
        self.chunk_tracker
            .update_only_files(&self.metadata.file_infos, only_files)?;
        if !added.is_empty() {
            size_chosen_files(&self.shared, &self.metadata, &*self.files, added.iter().copied(), None);
            // Closes what that opened: nothing is written while the torrent is paused.
            self.files = self.files.take()?;
        }
        Ok(())
    }

    pub(crate) fn hns(&self) -> &HaveNeededSelected {
        self.chunk_tracker.get_hns()
    }
}
