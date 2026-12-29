use librqbit_core::Id20;

use crate::{
    api::TorrentIdOrHash, bitv::BitV, chunk_tracker::Unread, torrent_state::SavedBorders,
    type_aliases::BF,
};

#[async_trait::async_trait]
pub trait BitVFactory: Send + Sync {
    async fn load(&self, id: TorrentIdOrHash) -> anyhow::Result<Option<Box<dyn BitV>>>;
    async fn clear(&self, id: TorrentIdOrHash) -> anyhow::Result<()>;
    async fn store_initial_check(
        &self,
        id: TorrentIdOrHash,
        b: BF,
    ) -> anyhow::Result<Box<dyn BitV>>;
    /// BoltTorrent (issue #32): what is saved of a torrent that had pieces to read yet: the ones
    /// that are here and the ones that are missing, of a bitfield of `len` bytes. Asked when
    /// there is no plain bitfield.
    async fn load_unread(&self, _id: TorrentIdOrHash, _len: usize) -> anyhow::Result<Option<(BF, BF)>> {
        Ok(None)
    }
    /// Saves, instead of a plain bitfield, that the torrent has pieces to read yet. It is on the
    /// disk when this returns. The bitfield has none of them, and turns into a plain one by
    /// itself once all are read (`BitV::settled`).
    async fn store_unread(
        &self,
        _id: TorrentIdOrHash,
        unread: &Unread,
    ) -> anyhow::Result<Box<dyn BitV>> {
        let none = vec![0u8; unread.claimed.as_raw_slice().len()];
        Ok(Box::new(BF::from_boxed_slice(none.into_boxed_slice())))
    }
    /// BoltTorrent (issue #54): what is saved of the pieces the torrent shares with files left out
    /// (`torrent_state/left_out.rs`). What the bitfield claims of them goes with it (`clear`); all of
    /// it goes when it is stored empty.
    async fn load_borders(&self, _id: TorrentIdOrHash) -> anyhow::Result<SavedBorders> {
        Ok(SavedBorders::default())
    }
    async fn store_borders(&self, _id: TorrentIdOrHash, _borders: &SavedBorders) -> anyhow::Result<()> {
        Ok(())
    }
    /// BoltTorrent (issue #72): the pieces known to be hashed (`torrent_state/hashed.rs`), as
    /// `store_hashed` got them. They go before the bitfield is replaced (`store_initial_check`,
    /// `store_unread`) or removed: whoever does that knows of the files what the torrent does not.
    /// Blocks.
    fn load_hashed(&self, _hash: Id20) -> anyhow::Result<Option<Vec<u8>>> {
        Ok(None)
    }
    /// On the disk when this returns. None: nothing counts as hashed.
    async fn store_hashed(&self, _hash: Id20, _saved: Option<Vec<u8>>) -> anyhow::Result<()> {
        Ok(())
    }
    /// The same as None, at once.
    fn forget_hashed(&self, _hash: Id20) {}
    /// BoltTorrent (issue #190): the bitfield was saved before the torrent got its last pieces, and the run that
    /// got them ended without saving them (a crash, a drive pulled out). What is known of the pieces it had
    /// then, a bitfield if anything: a reason to read them, no more. None: it is not behind. `BitV::catch_up`
    /// ends that. Blocks.
    fn load_behind(&self, _hash: Id20) -> Option<Vec<u8>> {
        None
    }
    /// The session ends: returns when every bitfield sent to the disk so far is there.
    async fn finish_flushing(&self) {}
}

pub struct NonPersistentBitVFactory {}

#[async_trait::async_trait]
impl BitVFactory for NonPersistentBitVFactory {
    async fn load(&self, _: TorrentIdOrHash) -> anyhow::Result<Option<Box<dyn BitV>>> {
        Ok(None)
    }

    async fn clear(&self, _id: TorrentIdOrHash) -> anyhow::Result<()> {
        Ok(())
    }

    async fn store_initial_check(
        &self,
        _id: TorrentIdOrHash,
        b: BF,
    ) -> anyhow::Result<Box<dyn BitV>> {
        Ok(Box::new(b))
    }
}
