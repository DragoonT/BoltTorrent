//! BoltTorrent (issue #32): a download that knows some of its pieces to be missing does not wait
//! for the check of the others. The length of its files on the disk, or the progress saved for
//! it, says which pieces are missing; the rest is held as not read yet
//! (`chunk_tracker::Unread`), and the torrent goes live. The rest is read later, when its check
//! gets its turn (`live/rest_check.rs`).

use tracing::info;

use crate::{
    bitv::BitV,
    bitv_factory::BitVFactory,
    chunk_tracker::{Unread, no_pieces},
    type_aliases::BF,
};

use super::{initializing::TorrentStateInitializing, on_disk};

/// Which pieces are known, with nothing read.
struct Known {
    /// The saved progress says that they are here.
    claimed: BF,
    missing: BF,
    /// The torrent was started this way before, and its check did not end.
    begun: bool,
}

/// The bitfield to go on with (it has no piece that was not read) and the pieces to read.
pub(super) struct KnownFirst {
    pub(super) have: Box<dyn BitV>,
    pub(super) unread: Unread,
}

impl TorrentStateInitializing {
    /// None: no wanted piece is known to be missing, the usual check has to say. `saved` is the
    /// saved bitfield, taken when it is not; it says nothing when it is `doubtful`. `absent` are
    /// the pieces with a byte on no disk.
    pub(super) async fn known_first(
        &self,
        factory: &dyn BitVFactory,
        saved: &mut Option<Box<dyn BitV>>,
        doubtful: bool,
        absent: &BF,
        wanted: &BF,
    ) -> anyhow::Result<Option<KnownFirst>> {
        let known = self.known_pieces(factory, saved.as_deref(), doubtful, absent).await?;
        let missing = wanted.iter_ones().filter(|p| known.missing[*p]).count();
        if missing == 0 && !known.begun {
            return Ok(None);
        }
        let mut unknown = no_pieces(self.metadata.lengths());
        for piece in 0..self.metadata.lengths().total_pieces() as usize {
            unknown.set(piece, !known.claimed[piece] && !known.missing[piece]);
        }
        let unread = Unread {
            claimed: known.claimed,
            unknown,
            absent: absent.clone(),
        };
        let have = match saved.take() {
            // The saved bitfield says all there is to say: it stays as it is.
            Some(have) if !unread.unknown.any() => have,
            // Before a file is made or written: pieces that were not read must never pass for
            // missing ones, nor new empty files for old ones.
            _ => factory.store_unread(self.shared.info_hash.into(), &unread).await?,
        };
        info!(
            id = ?self.shared.id,
            missing,
            to_sample = unread.claimed.count_ones(),
            to_read = unread.unknown.count_ones(),
            "the missing pieces are known: downloading them, the others wait for their check"
        );
        Ok(Some(KnownFirst { have, unread }))
    }

    async fn known_pieces(
        &self,
        factory: &dyn BitVFactory,
        saved: Option<&dyn BitV>,
        doubtful: bool,
        absent: &BF,
    ) -> anyhow::Result<Known> {
        let lengths = self.metadata.lengths();
        let len = lengths.piece_bitfield_bytes();
        let total = lengths.total_pieces() as usize;
        if let Some(saved) = saved {
            if !doubtful && saved.as_bytes().len() == len {
                let claimed = BF::from_bitslice(saved.as_slice());
                let missing = !claimed.clone();
                return Ok(Known { claimed, missing, begun: false });
            }
        } else if let Some((claimed, mut missing)) =
            factory.load_unread(self.shared.info_hash.into(), len).await?
            // Saved for files that are not there now: it says nothing true of the others.
            && !on_disk::claims_missing(&claimed, absent)
            && claimed[total..].not_any()
        {
            missing |= absent.as_bitslice();
            return Ok(Known { claimed, missing, begun: true });
        }
        Ok(Known {
            claimed: no_pieces(lengths),
            missing: absent.clone(),
            begun: false,
        })
    }
}
