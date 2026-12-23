//! BoltTorrent (issue #54): a running torrent learns the sums of the parts of its border pieces
//! (`torrent_state/part_sums.rs`) while it has them: once for each, one piece a second in the whole
//! session, so that a list of thousands does not keep a disk busy for it. From then on a check can tell
//! whether a chosen file is sound without the file it shares the piece with.

use std::{collections::HashSet, sync::Arc, time::Duration};

use tracing::{debug, warn};

use super::TorrentStateLive;
use crate::{Error, torrent_state::part_sums};

/// Between two pieces, of whatever torrents.
const BETWEEN: Duration = Duration::from_secs(1);
/// So many are learnt before they are saved, when there are more to come.
const SAVE_EVERY: usize = 16;

impl TorrentStateLive {
    pub(super) async fn task_border_sums(self: Arc<Self>) -> crate::Result<()> {
        let mut unreadable = HashSet::new();
        let mut unsaved = 0;
        loop {
            // Before the look: news that come during it are not missed.
            let news = self.border_news.notified();
            let next = self
                .lock_read("next_border_sum")
                .get_chunks()
                .ok()
                .and_then(|c| c.border_without_sums(|p| unreadable.contains(&p)));
            if unsaved > 0 && (next.is_none() || unsaved >= SAVE_EVERY) {
                self.save_borders().await;
                unsaved = 0;
            }
            let Some(piece) = next else {
                news.await;
                continue;
            };
            let session = self.shared.session.upgrade().ok_or(Error::SessionDestroyed)?;
            let turns = session.border_sums.clone();
            drop(session);
            let _turn = turns.acquire_owned().await?;
            let read = self
                .shared
                .spawner
                .block_in_place_with_semaphore(|| {
                    part_sums::of_piece(&self.metadata, &*self.files, piece)
                })
                .await;
            match read {
                Ok(Some(sums)) => {
                    if let Ok(pieces) = self.lock_write("note_border_sums").get_pieces_mut() {
                        pieces.note_part_sums(piece, sums);
                        unsaved += 1;
                    }
                }
                Ok(None) => {
                    // Found by the way, and true all the same: it is not offered any more.
                    warn!(
                        id = self.shared.id,
                        info_hash = ?self.shared.info_hash,
                        "piece {piece} is damaged on the disk: it is downloaded again"
                    );
                    self.revoke_damaged_piece(piece);
                }
                Err(e) => {
                    debug!(%piece, "could not be read for its sums: {e:#}");
                    unreadable.insert(piece.get());
                }
            }
            tokio::time::sleep(BETWEEN).await;
        }
    }

    /// What is known of the border pieces now goes to the disk. A failure costs a download later.
    pub(super) async fn save_borders(&self) {
        let saved = match self.lock_read("save_borders").get_chunks() {
            Ok(chunks) => chunks.saved_borders(),
            Err(_) => return,
        };
        let Some(session) = self.shared.session.upgrade() else { return };
        let factory = session.bitv_factory.clone();
        drop(session);
        if let Err(e) = factory.store_borders(self.shared.info_hash.into(), &saved).await {
            warn!(id = self.shared.id, info_hash = ?self.shared.info_hash, "error saving border pieces: {e:#}");
        }
    }
}
