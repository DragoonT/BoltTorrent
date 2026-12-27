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
/// looked at a moment ago. `keeps_tail`: a longer file that is not cut (`ChunkTracker::keeps_tail`): what it has
/// after its end is the user's (issue #100).
pub(crate) fn size_chosen_files(
    shared: &ManagedTorrentShared,
    metadata: &TorrentMetadata,
    files: &dyn TorrentStorage,
    chosen: impl Iterator<Item = usize>,
    on_disk: Option<&[Option<u64>]>,
    keeps_tail: impl Fn(usize) -> bool,
) {
    for idx in chosen {
        let Some(fi) = metadata.file_infos.get(idx) else {
            continue;
        };
        if fi.attrs.padding {
            continue;
        }
        let is_longer = || {
            // Of a file with no bytes of its own `on_disk` has not asked.
            let there = match on_disk.filter(|_| fi.len > 0) {
                Some(lengths) => lengths.get(idx).copied().flatten(),
                None => files.length_on_disk(idx).ok().flatten(),
            };
            there.is_some_and(|there| there > fi.len)
        };
        if keeps_tail(idx) && is_longer() {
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

    /// `added` are the files that were not chosen before: they get their length when the torrent goes on, as the
    /// ones chosen from the start do (issue #115).
    pub(crate) fn update_only_files(
        &mut self,
        only_files: &HashSet<usize>,
        added: &[usize],
    ) -> anyhow::Result<()> {
        self.chunk_tracker
            .update_only_files(&self.metadata.file_infos, only_files)?;
        let (chunks, infos) = (&self.chunk_tracker, &self.metadata.file_infos);
        for &i in added {
            let Some(file) = infos.get(i) else { continue };
            if file.len > 0 && chunks.may_be_whole(file) {
                continue;
            }
            let there = self.files.length_on_disk(i).ok().flatten();
            let is_longer = there > Some(file.len);
            if is_longer && chunks.keeps_tail(i, infos) {
                // What it has after its end is the user's.
                continue;
            }
            if is_longer && self.shared.asks_first() && chunks.has_nothing_of(i, infos) {
                self.shared.note_other_files(vec![i], vec![i]);
            }
            let mut unsized_files = self.shared.left_unsized.lock();
            if !unsized_files.contains(&i) {
                unsized_files.push(i);
            }
        }
        Ok(())
    }

    pub(crate) fn hns(&self) -> &HaveNeededSelected {
        self.chunk_tracker.get_hns()
    }
}
