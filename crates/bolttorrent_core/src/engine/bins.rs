//! Which unfinished downloads may go to the Recycle Bin with their files without a second thought
//! (`TorrentRow::ours_to_bin`): the drive has a bin, and the bin takes them. The drive is asked
//! once for a folder and off the snapshot's thread; until it has answered, the answer is no.

use super::*;
use crate::adding::RemoveMode;

#[derive(Default)]
pub(super) struct Bins {
    /// By a download's folder: the largest file its bin takes, 0 without a bin. Only those in the
    /// list now that are asked about.
    known: HashMap<PathBuf, u64>,
    asking: bool,
}

impl Shared {
    /// Takes the mark off the rows whose files would not all go to a bin.
    pub(super) fn leave_those_with_a_bin(&self, rows: &mut [TorrentRow], mode: RemoveMode) {
        let ours = rows.iter_mut().filter(|r| r.ours_to_bin);
        if mode != RemoveMode::RecycleBin {
            ours.for_each(|r| r.ours_to_bin = false);
            self.bins.lock().known.clear();
            return;
        }
        let mut bins = self.bins.lock();
        let mut before = std::mem::take(&mut bins.known);
        let mut new: Vec<PathBuf> = Vec::new();
        for row in ours {
            let record = row.record.clone();
            for folder in [Some(&record.folder), record.apart_folder.as_ref()].into_iter().flatten() {
                let most = match before.remove_entry(folder) {
                    Some((folder, most)) => *bins.known.entry(folder).or_insert(most),
                    None => bins.known.get(folder).copied().unwrap_or_else(|| {
                        new.push(folder.clone());
                        0
                    }),
                };
                row.ours_to_bin &= row.total_bytes < most;
            }
        }
        if new.is_empty() || bins.asking {
            return;
        }
        bins.asking = true;
        drop(bins);
        let bins = self.bins.clone();
        self.on_blocking(move || {
            let found = crate::adding::bins_take(new);
            let mut bins = bins.lock();
            bins.known.extend(found);
            bins.asking = false;
        });
    }
}
