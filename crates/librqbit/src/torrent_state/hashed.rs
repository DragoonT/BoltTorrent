//! BoltTorrent (issue #72): which pieces were hashed, known after a restart too.
//!
//! A saved bitfield can be taken on trust, each of its pieces hashed before its first upload
//! (`upload_gate`). With tens of terabytes on hard disks that hash is most of what is read, and every
//! start began it anew. So the pieces that were hashed are saved next to the bitfield, with what
//! tells whether their files are still the ones that were read: the place, the length and the time of
//! the last write of each. When a peer first wants such a piece the files it lies in are looked at,
//! not read. Is every one of them as it was, the piece counts as hashed; is one not, the piece is
//! hashed as ever, and nothing hashed of that file before counts any more.
//!
//! It is the look at the first upload that decides, not one at the start: a file changed since the
//! start is found out as well. A pause withdraws the trust of the gate, and the same look gives it
//! back without a read. What was saved is not even loaded before ([`HashedPieces::sleep`]): a start with
//! thousands of torrents waits for none of it, and those nobody asks for take no memory.
//!
//! # What a piece must have to be here
//!
//! * Its files were looked at before it was read and after, and were the same.
//! * A file whose time says "just now" may be written to once more within the same tick of its clock
//!   (two seconds on FAT), which nobody could tell. So its stamp has to have been there for a while
//!   ([`SETTLES`], [`LONG_AGO`]) before the read.
//! * Of a download the files change all the time, by our own writes. Before each of them the file is
//!   looked at, and has to be as our last write left it; the stamp after it is the new one
//!   ([`OwnWrite`]). That finds a program that writes to the file for a while; a single write of one is
//!   hidden when it falls into the moment of a write of ours, or into the same tick of the clock. At
//!   100 MB/s that was a third of such writes, at 10 MB/s one in eight. A drive with a coarse clock
//!   cannot tell its writers apart at all, and on a network drive each look is a question to another
//!   computer ([`SLOW_LOOK`]): pieces that come on one of these are hashed at their first upload.
//!
//! Whatever is in doubt is not here: a file that cannot be asked, a drive without times, a saved file
//! that is damaged, cut short, of another torrent or of another version. It costs one hash.
//!
//! # A sample instead of every piece (issue #172)
//!
//! With `Session::set_trust_after_sample` the same knowledge vouches for pieces nobody hashed: when
//! enough of the torrent is noted here ([`sample_of`]), and at least one piece of each file the wanted
//! one lies in, and these files are as they were ([`HashedPieces::vouch_for`]). Such a piece is not
//! noted: what is here was read and hashed, always.
//!
//! # `<hash>.hashed`
//!
//! Numbers are little-endian.
//!
//! | bytes | what |
//! | --- | --- |
//! | 8 | `BTHASH1\n`; another version has another number |
//! | 20 | the info hash |
//! | 4 + 4 | how many files and how many pieces the torrent has |
//! | 25 each | by file: 1 when it is known, else 0 and zeros; its length on the disk; the time of its last write, nanoseconds since 1970; its place ([`TorrentStorage::file_place`]) |
//! | one bit each | the pieces, as in the bitfield |
//! | 20 | SHA-1 of all before |
//!
//! It is written when the session stops, when the torrent leaves it, after a full check, and
//! otherwise once in [`SAVE_EVERY`]; whole, flushed before it takes its name, and after the data it
//! vouches for. It goes before the bitfield is replaced or removed (`BitVFactory`), and at once when
//! something is wrong with the files ([`ManagedTorrentShared::distrust_hashed`]).

use std::{
    path::Path,
    sync::{
        Arc, OnceLock, Weak,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::Context;
use bitvec::{order::Msb0, slice::BitSlice};
use futures::StreamExt;
use librqbit_core::{hash_id::Id20, lengths::ValidPieceIndex};
use parking_lot::Mutex;
use sha1w::{ISha1, Sha1};
use tracing::{debug, warn};

use super::{
    ManagedTorrentHandle, ManagedTorrentShared, TorrentMetadata, check_progress::files_in,
};
use crate::{
    Session,
    bitv::DataFlusher,
    bitv_factory::BitVFactory,
    storage::{FileStamp, TorrentStorage},
    type_aliases::BF,
};

/// A stamp seen for so long is not one of a file being written: the coarsest clock (FAT) has moved on.
const SETTLES: Duration = Duration::from_secs(4);
/// Or the file says that it was written so long ago. A network drive has a clock of its own, and it
/// may be some minutes off.
const LONG_AGO: Duration = Duration::from_secs(5 * 60);
/// Times that are multiples of this come from a coarse clock (exFAT has 10 ms, FAT and old network
/// drives whole seconds).
const COARSE: i64 = 10_000_000;
/// An open file of a drive of this computer is looked at in 3 us, one of a network drive in 140 and
/// more: with a look before and after each block a download would stand still for it.
const SLOW_LOOK: Duration = Duration::from_micros(50);
/// After so many slow ones more than fast ones the writes of the torrent are not followed any more.
const SLOW_LOOKS: u32 = 64;
/// How often what was hashed since is saved. A crash costs the hashes of so long.
const SAVE_EVERY: Duration = Duration::from_secs(10 * 60);
/// So many of a torrent's pieces have to be hashed and right before others go without it (issue #172):
/// one in a hundred, but no fewer than the first number and no more than the second.
const SAMPLE: (usize, usize) = (8, 100);
/// So many torrents at once when the session stops.
const SAVE_AT_ONCE: usize = 8;

const HEADER: &[u8; 8] = b"BTHASH1\n";
const PER_FILE: usize = 25;
const SUM: usize = 20;

/// How many pieces of a torrent with `total` have to be hashed before it is trusted ([`SAMPLE`]).
pub(crate) fn sample_of(total: usize) -> usize {
    total.div_ceil(100).clamp(SAMPLE.0, SAMPLE.1).min(total)
}

/// By what a file is told again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mark {
    len: u64,
    /// Nanoseconds since 1970.
    time: i64,
    place: u64,
}

impl Mark {
    /// None: the storage does not know the time, and the file cannot be told again.
    pub(crate) fn new(stamp: FileStamp, place: u64) -> Option<Self> {
        Some(Self { len: stamp.len, time: nanos(stamp.modified?)?, place })
    }

    /// Of files about to be read, one after another and for long: only those nobody is writing to.
    pub(crate) fn before_all_read(
        storage: &dyn TorrentStorage,
        stamps: &[Option<FileStamp>],
    ) -> Vec<Option<Self>> {
        let mark = |(file, stamp): (usize, &Option<FileStamp>)| {
            Self::new((*stamp)?, storage.file_place(file)).filter(|mark| mark.is_old())
        };
        stamps.iter().enumerate().map(mark).collect()
    }

    fn is_from(self, stamp: FileStamp) -> bool {
        Self::new(stamp, self.place) == Some(self)
    }

    fn is_old(self) -> bool {
        let age = nanos(SystemTime::now()).and_then(|now| now.checked_sub(self.time));
        age.and_then(|age| u64::try_from(age).ok()).is_some_and(|age| Duration::from_nanos(age) >= LONG_AGO)
    }
}

fn nanos(time: SystemTime) -> Option<i64> {
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) => i64::try_from(since.as_nanos()).ok(),
        Err(before) => i64::try_from(before.duration().as_nanos()).ok().map(|n| -n),
    }
}

/// By its open handle, else by its path. None: it cannot be asked now.
fn stamp_of(storage: &dyn TorrentStorage, file: usize) -> Option<FileStamp> {
    storage.file_stamp(file).or_else(|| storage.look_on_disk(file).ok()??.stamp)
}

/// A file as it was seen last.
struct FileState {
    /// What was hashed of it was hashed while it had this one.
    mark: Option<Mark>,
    seen: Instant,
    /// `mark` is how a write of ours left it.
    ours: bool,
    /// Writes of ours under way.
    writes: u32,
}

impl FileState {
    fn new() -> Self {
        Self { mark: None, seen: Instant::now(), ours: false, writes: 0 }
    }

    fn set(&mut self, mark: Option<Mark>, ours: bool) {
        (self.mark, self.ours, self.seen) = (mark, ours, Instant::now());
    }

    /// Another program that writes to it after this moment gives it another stamp.
    fn is_settled(&self) -> bool {
        self.mark.is_some_and(|m| {
            self.ours && m.time % COARSE != 0 || self.seen.elapsed() >= SETTLES || m.is_old()
        })
    }
}

/// Of one torrent, by file.
type Files = (Arc<TorrentMetadata>, Box<[Mutex<FileState>]>);

#[derive(Default)]
struct Pieces {
    hashed: BF,
    /// By file: moves on when what was hashed of it counts for nothing any more. A hash begun before
    /// that is not noted after it.
    epochs: Vec<u32>,
    /// Moves on when all of it goes.
    cleared: u64,
    /// Something is not saved yet.
    is_dirty: bool,
    /// There is a saved file, as far as we know.
    is_saved: bool,
    /// The torrent left the session: nothing is saved any more.
    is_closed: bool,
}

/// What [`HashedPieces::wake`] needs.
struct Asleep {
    metadata: Arc<TorrentMetadata>,
    flusher: Option<DataFlusher>,
    /// Where the saved file is; None: it counts for nothing.
    saved: Option<(Arc<dyn BitVFactory>, Id20)>,
}

/// See the module's documentation. It belongs to the torrent's shared part and does nothing until a
/// check ends ([`Self::sleep`], [`Self::begin`]), nor ever in a torrent that only seeds: Air's files
/// have rules of their own.
#[derive(Default)]
pub(crate) struct HashedPieces {
    /// Locked before everything else here.
    asleep: Mutex<Option<Asleep>>,
    is_asleep: AtomicBool,
    torrent: OnceLock<Files>,
    /// Locked after a file, never before.
    pieces: Mutex<Pieces>,
    flusher: Mutex<Option<DataFlusher>>,
    /// Slow looks at files we write to, less the fast ones ([`SLOW_LOOKS`]).
    slow_looks: AtomicU32,
    /// Somebody else changed a file something was hashed of ([`Self::take_changed`]).
    is_changed: AtomicBool,
    /// One save at a time.
    saving: tokio::sync::Mutex<()>,
}

/// What a look at the files of a piece found, before it is read.
pub(crate) struct Before {
    piece: ValidPieceIndex,
    epochs: Vec<(usize, u32)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// As it was.
    Same { settled: bool },
    /// We are writing to it.
    Writing { settled: bool },
    Unknown,
}

/// A write of ours to one of the files. Over when it is dropped.
pub(crate) struct OwnWrite<'a> {
    of: &'a HashedPieces,
    storage: &'a dyn TorrentStorage,
    file: usize,
}

impl Drop for OwnWrite<'_> {
    fn drop(&mut self) {
        let Some(mut state) = self.of.file(self.file) else { return };
        state.writes = state.writes.saturating_sub(1);
        if state.writes > 0 {
            return;
        }
        // Else the next look finds a file it does not know, and what was hashed of it is hashed again.
        if let Some(stamp) = self.of.look_for_write(self.storage, self.file) {
            let place = state.mark.map_or_else(|| self.storage.file_place(self.file), |m| m.place);
            state.set(Mark::new(stamp, place), true);
        }
        self.of.pieces.lock().is_dirty = true;
    }
}

impl HashedPieces {
    fn file(&self, file: usize) -> Option<parking_lot::MutexGuard<'_, FileState>> {
        Some(self.torrent.get()?.1.get(file)?.lock())
    }

    /// A check ended without reading every piece: what was saved of those hashed before counts again.
    /// It is loaded when somebody first asks for it.
    pub(crate) fn sleep(
        &self,
        metadata: &Arc<TorrentMetadata>,
        flusher: Option<DataFlusher>,
        saved: (Arc<dyn BitVFactory>, Id20),
    ) {
        let mut asleep = self.asleep.lock();
        *asleep = Some(Asleep { metadata: metadata.clone(), flusher, saved: Some(saved) });
        self.pieces.lock().is_dirty = false;
        self.is_asleep.store(true, Ordering::Release);
    }

    /// Loads what was saved, if that was not done yet. Blocks.
    fn wake(&self, storage: &dyn TorrentStorage) {
        if !self.is_asleep.load(Ordering::Acquire) {
            return;
        }
        let mut asleep = self.asleep.lock();
        let Some(Asleep { metadata, flusher, saved }) = asleep.take() else { return };
        self.begin(&metadata, flusher);
        if let Some((factory, hash)) = saved {
            match factory.load_hashed(hash) {
                Ok(None) => {}
                Ok(Some(bytes)) if self.load(storage, hash, &bytes) => {}
                Ok(Some(_)) => {
                    warn!(info_hash = ?hash, "not the hashed pieces of this torrent, ignoring them");
                    factory.forget_hashed(hash);
                }
                Err(e) => warn!(info_hash = ?hash, "error loading the hashed pieces: {e:#}"),
            }
        }
        // Whoever comes meanwhile waits for the lock.
        self.is_asleep.store(false, Ordering::Release);
    }

    /// A check has read every piece, or nothing is saved: nothing is known yet. `flusher`:
    /// `TorrentStorage::data_flusher`.
    pub(crate) fn begin(&self, metadata: &Arc<TorrentMetadata>, flusher: Option<DataFlusher>) {
        let (metadata, files) = self.torrent.get_or_init(|| {
            let files = metadata.file_infos.iter().map(|_| Mutex::new(FileState::new())).collect();
            (metadata.clone(), files)
        });
        *self.flusher.lock() = flusher;
        self.slow_looks.store(0, Ordering::Relaxed);
        for file in files {
            file.lock().set(None, false);
        }
        let mut pieces = self.pieces.lock();
        pieces.epochs.resize(files.len(), 0);
        pieces.hashed = crate::chunk_tracker::no_pieces(metadata.lengths());
        Self::clear(&mut pieces);
        (pieces.is_dirty, pieces.is_saved) = (false, false);
    }

    fn clear(pieces: &mut Pieces) {
        pieces.hashed.fill(false);
        pieces.epochs.iter_mut().for_each(|e| *e = e.wrapping_add(1));
        pieces.cleared += 1;
        pieces.is_dirty = true;
    }

    /// Something is wrong with the files, or may be: nothing counts as hashed. False when nothing did
    /// and nothing is saved.
    fn distrust(&self) -> bool {
        if let Some(asleep) = &mut *self.asleep.lock() {
            return asleep.saved.take().is_some();
        }
        if self.torrent.get().is_none() {
            return false;
        }
        let mut pieces = self.pieces.lock();
        let was = pieces.is_saved || pieces.is_dirty || pieces.hashed.any();
        Self::clear(&mut pieces);
        was
    }

    /// Something else than we wrote to the file, or it is another one.
    fn changed_by_others(&self, file: usize) {
        let Some((metadata, _)) = self.torrent.get() else { return };
        let mut pieces = self.pieces.lock();
        let range = metadata.file_infos[file].piece_range_usize();
        if let Some(of_it) = pieces.hashed.get_mut(range)
            && of_it.any()
        {
            debug!(file, "not the file it was: its pieces are hashed again before they are uploaded");
            of_it.fill(false);
            pieces.is_dirty = true;
            self.is_changed.store(true, Ordering::Release);
        }
        if let Some(epoch) = pieces.epochs.get_mut(file) {
            *epoch = epoch.wrapping_add(1);
        }
    }

    fn look_at(&self, storage: &dyn TorrentStorage, file: usize) -> Seen {
        let Some(mut state) = self.file(file) else { return Seen::Unknown };
        if state.writes > 0 {
            return Seen::Writing { settled: state.is_settled() };
        }
        let Some(stamp) = stamp_of(storage, file) else { return Seen::Unknown };
        let now = Mark::new(stamp, storage.file_place(file));
        if state.mark != now {
            self.changed_by_others(file);
            state.set(now, false);
        }
        if now.is_none() { Seen::Unknown } else { Seen::Same { settled: state.is_settled() } }
    }

    /// The files the piece has bytes in.
    fn files_of(&self, piece: ValidPieceIndex) -> impl Iterator<Item = usize> + '_ {
        let of = self.torrent.get().into_iter().flat_map(move |(metadata, _)| {
            let start = metadata.lengths().piece_offset(piece);
            let end = start + u64::from(metadata.lengths().piece_length(piece));
            files_in(&metadata.file_infos, start, end)
        });
        of.filter(|(_, f)| !f.attrs.padding).map(|(index, _)| index)
    }

    /// Before a piece is read for its hash. None: what the read finds is not to be noted. Asks the
    /// disk.
    pub(crate) fn before_read(
        &self,
        storage: &dyn TorrentStorage,
        piece: ValidPieceIndex,
    ) -> Option<Before> {
        self.wake(storage);
        self.torrent.get()?;
        let files: Vec<usize> = self.files_of(piece).collect();
        let is_settled = |file: &usize| {
            matches!(
                self.look_at(storage, *file),
                Seen::Same { settled: true } | Seen::Writing { settled: true }
            )
        };
        if !files.iter().all(is_settled) {
            return None;
        }
        let pieces = self.pieces.lock();
        let epochs = files.into_iter().map(|file| (file, pieces.epochs[file])).collect();
        Some(Before { piece, epochs })
    }

    /// The piece was read after that look, and its hash is right.
    pub(crate) fn matched(&self, storage: &dyn TorrentStorage, before: Option<Before>) {
        let Some(before) = before else { return };
        if before.epochs.iter().any(|(file, _)| self.look_at(storage, *file) == Seen::Unknown) {
            return;
        }
        let mut pieces = self.pieces.lock();
        let is_same = before.epochs.iter().all(|(file, epoch)| pieces.epochs[*file] == *epoch);
        if is_same && !pieces.hashed[before.piece.get_usize()] {
            pieces.hashed.set(before.piece.get_usize(), true);
            pieces.is_dirty = true;
        }
    }

    /// Whether [`Self::holds`] is worth asking. Asks no disk.
    pub(crate) fn may_hold(&self, piece: ValidPieceIndex) -> bool {
        self.is_asleep.load(Ordering::Acquire) || self.is_noted(piece)
    }

    fn is_noted(&self, piece: ValidPieceIndex) -> bool {
        self.pieces.lock().hashed.get(piece.get_usize()).is_some_and(|b| *b)
    }

    /// The piece was hashed, and every file it lies in is as it was then. Looks at the files.
    pub(crate) fn holds(&self, storage: &dyn TorrentStorage, piece: ValidPieceIndex) -> bool {
        self.wake(storage);
        self.is_noted(piece)
            && self.files_of(piece).all(|f| matches!(self.look_at(storage, f), Seen::Same { .. }))
            && self.is_noted(piece)
    }

    /// Whether [`Self::vouch_for`] is worth asking: enough of the torrent was hashed, and something of
    /// each file the piece lies in. Asks no disk.
    pub(crate) fn has_sample(&self, piece: ValidPieceIndex) -> bool {
        let Some((metadata, _)) = self.torrent.get() else { return false };
        let pieces = self.pieces.lock();
        let enough = sample_of(metadata.lengths().total_pieces() as usize);
        let of_file = |file: usize| {
            let range = metadata.file_infos[file].piece_range_usize();
            pieces.hashed.get(range).is_some_and(|of_it| of_it.any())
        };
        pieces.hashed.iter_ones().take(enough).count() == enough && self.files_of(piece).all(of_file)
    }

    /// BoltTorrent (issue #172): the piece itself was not hashed, but enough others were, and each file it
    /// lies in is as it was when something of it was. Looks at the files, as [`Self::holds`] does.
    pub(crate) fn vouch_for(&self, storage: &dyn TorrentStorage, piece: ValidPieceIndex) -> bool {
        self.wake(storage);
        self.has_sample(piece)
            && self.files_of(piece).all(|f| matches!(self.look_at(storage, f), Seen::Same { .. }))
            // A file that is another one now has lost what was hashed of it.
            && self.has_sample(piece)
    }

    /// Whether a file something was hashed of was changed by somebody else since the last call.
    pub(crate) fn take_changed(&self) -> bool {
        self.is_changed.load(Ordering::Acquire) && self.is_changed.swap(false, Ordering::AcqRel)
    }

    /// The piece is about to be written to.
    pub(crate) fn forget_piece(&self, storage: &dyn TorrentStorage, piece: ValidPieceIndex) {
        self.wake(storage);
        let mut pieces = self.pieces.lock();
        if pieces.hashed.get(piece.get_usize()).is_some_and(|b| *b) {
            pieces.hashed.set(piece.get_usize(), false);
            pieces.is_dirty = true;
        }
    }

    /// `stamp_of` before or after a write of ours. None too when such looks cost too much here.
    fn look_for_write(&self, storage: &dyn TorrentStorage, file: usize) -> Option<FileStamp> {
        let so_far = self.slow_looks.load(Ordering::Relaxed);
        if so_far >= SLOW_LOOKS {
            return None;
        }
        let began = Instant::now();
        let stamp = stamp_of(storage, file);
        let now = if began.elapsed() > SLOW_LOOK { so_far + 1 } else { so_far.saturating_sub(1) };
        if now != so_far {
            self.slow_looks.store(now, Ordering::Relaxed);
        }
        if now == SLOW_LOOKS {
            debug!("the drive is slow to tell of its files: what comes is hashed when it is uploaded");
        }
        stamp
    }

    /// We are about to write to the file, or to change its length: what was hashed of its other bytes
    /// stays so.
    pub(crate) fn own_write<'a>(
        &'a self,
        storage: &'a dyn TorrentStorage,
        file: usize,
    ) -> OwnWrite<'a> {
        self.wake(storage);
        if let Some(mut state) = self.file(file) {
            if state.writes == 0
                && let Some(mark) = state.mark
                && !self.look_for_write(storage, file).is_some_and(|stamp| mark.is_from(stamp))
            {
                self.changed_by_others(file);
                state.set(None, false);
            }
            state.writes += 1;
        }
        OwnWrite { of: self, storage, file }
    }

    /// A check has read every file: `have` are the pieces that match, `before` the files as they were
    /// when it began ([`Mark::before_all_read`]). Looks at them again.
    pub(crate) fn all_read(
        &self,
        storage: &dyn TorrentStorage,
        have: &BitSlice<u8, Msb0>,
        before: &[Option<Mark>],
    ) {
        let Some((metadata, _)) = self.torrent.get() else { return };
        let mut hashed: BF = have.to_bitvec().into_boxed_bitslice();
        for (file, info) in metadata.file_infos.iter().enumerate() {
            if info.attrs.padding || info.len == 0 {
                continue;
            }
            let mark = before.get(file).copied().flatten().filter(|mark| {
                let now = || storage.look_on_disk(file).ok()??.stamp;
                now().is_some_and(|stamp| mark.is_from(stamp))
            });
            if mark.is_none() {
                hashed[info.piece_range_usize()].fill(false);
            }
            if let Some(mut state) = self.file(file) {
                state.set(mark, false);
            }
        }
        let mut pieces = self.pieces.lock();
        pieces.is_dirty = hashed.any();
        pieces.hashed = hashed;
    }

    /// What was saved of it. Anything that is not right says nothing.
    fn load(&self, storage: &dyn TorrentStorage, hash: Id20, bytes: &[u8]) -> bool {
        let Some((metadata, files)) = self.torrent.get() else { return false };
        let total = metadata.lengths().total_pieces();
        let Some((marks, mut hashed)) = read(bytes, hash, files.len(), total) else { return false };
        let mut is_other = false;
        for (file, mark) in marks.iter().enumerate() {
            let info = &metadata.file_infos[file];
            // A file that is looked for in another place is another one, the same in every way as it
            // may seem: a copy keeps the time.
            let mark = mark.filter(|m| m.place == storage.file_place(file));
            if mark.is_none() && !info.attrs.padding && info.len > 0 {
                let of_it = &mut hashed[info.piece_range_usize()];
                is_other |= of_it.any();
                of_it.fill(false);
            }
            if let Some(mut state) = self.file(file) {
                state.set(mark, false);
            }
        }
        let mut pieces = self.pieces.lock();
        (pieces.hashed, pieces.is_saved, pieces.is_dirty) = (hashed, true, is_other);
        true
    }

    /// What is to be saved now: the bytes, or None for a file that is to go. With `cleared` as it was.
    fn to_save(&self, hash: Id20) -> Option<(u64, Option<Vec<u8>>)> {
        let (metadata, files) = self.torrent.get()?;
        let (epochs, cleared) = {
            let mut pieces = self.pieces.lock();
            if pieces.is_closed || !std::mem::take(&mut pieces.is_dirty) {
                return None;
            }
            if pieces.hashed.not_any() {
                return pieces.is_saved.then_some((pieces.cleared, None));
            }
            (pieces.epochs.clone(), pieces.cleared)
        };
        let marks: Vec<Option<Mark>> = files.iter().map(|f| f.lock().mark).collect();
        let mut pieces = self.pieces.lock();
        let mut hashed = pieces.hashed.clone();
        for (file, epoch) in epochs.iter().enumerate() {
            // The mark is from before the change and the pieces are from after it, or the other way.
            if pieces.epochs[file] != *epoch {
                hashed[metadata.file_infos[file].piece_range_usize()].fill(false);
            }
        }
        if pieces.cleared != cleared {
            pieces.is_dirty = true;
        }
        Some((cleared, Some(write(hash, &marks, metadata.lengths().total_pieces(), &hashed))))
    }

    fn is_dirty(&self) -> bool {
        self.torrent.get().is_some() && self.pieces.lock().is_dirty
    }

    fn is_being_saved(&self) -> bool {
        self.saving.try_lock().is_err()
    }

    /// Whether anything is known of the file: else a write of ours to it needs no look.
    pub(crate) fn knows(&self, storage: &dyn TorrentStorage, file: usize) -> bool {
        self.wake(storage);
        self.file(file).is_some_and(|state| state.mark.is_some())
    }

    /// Not to be cut off in the middle ([`ManagedTorrentShared::save_hashed`]).
    async fn save(&self, factory: &dyn BitVFactory, hash: Id20) {
        let _one = self.saving.lock().await;
        while let Some((cleared, bytes)) = self.to_save(hash) {
            let saved = async {
                // After a power cut the time of a file may be there, and what was written to it not.
                let flusher = bytes.as_ref().and(self.flusher.lock().clone());
                if let Some(flush) = flusher {
                    tokio::task::spawn_blocking(move || flush()).await.context("stopped")??;
                }
                let is_saved = bytes.is_some();
                factory.store_hashed(hash, bytes).await?;
                anyhow::Ok(is_saved)
            };
            let saved = saved.await;
            let mut pieces = self.pieces.lock();
            match saved {
                Ok(is_saved) => pieces.is_saved = is_saved,
                Err(e) => {
                    pieces.is_dirty = true;
                    drop(pieces);
                    warn!(info_hash = ?hash, "the hashed pieces are not saved: {e:#}");
                    return;
                }
            }
            // Distrusted meanwhile, and what was just saved says otherwise: once more.
            if pieces.cleared == cleared {
                return;
            }
        }
    }

    /// The torrent is leaving the session. No save is under way when this returns, and none comes.
    pub(crate) async fn close(&self) {
        let _one = self.saving.lock().await;
        self.pieces.lock().is_closed = true;
    }
}

impl ManagedTorrentShared {
    /// The files cannot be relied on: a hash did not match, a read failed, the torrent stopped with an
    /// error. Nothing of it counts as hashed, now and after a restart.
    pub(crate) fn distrust_hashed(&self) {
        if self.hashed.distrust()
            && let Some(session) = self.session.upgrade()
        {
            session.bitv_factory.forget_hashed(self.info_hash);
        }
    }

    /// Saves what was hashed since the last time. A failure costs hashes after the next start. It is a
    /// task of its own: a save cut off with the task that asked for it could still put its file into
    /// place after a later one.
    pub(crate) async fn save_hashed(self: &Arc<Self>, factory: &Arc<dyn BitVFactory>) {
        let (this, factory) = (self.clone(), factory.clone());
        let save = async move { this.hashed.save(&*factory, this.info_hash).await };
        if let Err(e) = tokio::spawn(save).await {
            warn!(info_hash = ?self.info_hash, "the hashed pieces are not saved: {e}");
        }
    }
}

impl Session {
    /// Saves what was hashed since the last time, `at_once` torrents together.
    pub(crate) async fn save_hashed(&self, at_once: usize) {
        let to_save = |t: &ManagedTorrentHandle| {
            t.shared.hashed.is_dirty() || t.shared.hashed.is_being_saved()
        };
        let torrents: Vec<ManagedTorrentHandle> = self
            .with_torrents(|all| all.filter(|(_, t)| to_save(t)).map(|(_, t)| t.clone()).collect());
        futures::stream::iter(&torrents)
            .for_each_concurrent(at_once, |t| t.shared.save_hashed(&self.bitv_factory))
            .await;
    }

    pub(crate) async fn save_hashed_at_stop(&self) {
        self.save_hashed(SAVE_AT_ONCE).await;
    }
}

/// Saves the hashed pieces of a running session, seldom and one torrent after the other.
pub(crate) async fn task_save_hashed(session: Weak<Session>) -> anyhow::Result<()> {
    loop {
        tokio::time::sleep(SAVE_EVERY).await;
        let Some(session) = session.upgrade() else { return Ok(()) };
        session.save_hashed(1).await;
    }
}

/// The files as a download writes to them.
pub(crate) struct OwnWrites<'a> {
    pub(crate) hashed: &'a HashedPieces,
    pub(crate) files: &'a dyn TorrentStorage,
}

impl TorrentStorage for OwnWrites<'_> {
    fn pwrite_all(&self, id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        let _write = self.hashed.own_write(self.files, id);
        self.files.pwrite_all(id, offset, buf)
    }
    fn pwrite_all_vectored(
        &self,
        id: usize,
        offset: u64,
        bufs: [std::io::IoSlice<'_>; 2],
    ) -> anyhow::Result<usize> {
        let _write = self.hashed.own_write(self.files, id);
        self.files.pwrite_all_vectored(id, offset, bufs)
    }
    fn pread_exact(&self, id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        self.files.pread_exact(id, offset, buf)
    }
    fn init(&mut self, _: &ManagedTorrentShared, _: &TorrentMetadata) -> anyhow::Result<()> {
        anyhow::bail!("not a storage of its own")
    }
    fn remove_file(&self, _: usize, _: &Path) -> anyhow::Result<()> {
        anyhow::bail!("a download never removes")
    }
    fn remove_directory_if_empty(&self, _: &Path) -> anyhow::Result<()> {
        anyhow::bail!("a download never removes")
    }
    fn ensure_file_length(&self, _: usize, _: u64) -> anyhow::Result<()> {
        anyhow::bail!("not a storage of its own")
    }
    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        anyhow::bail!("not a storage of its own")
    }
}

fn write(hash: Id20, marks: &[Option<Mark>], pieces: u32, hashed: &BF) -> Vec<u8> {
    let bits = hashed.as_raw_slice();
    let mut out = Vec::with_capacity(HEADER.len() + 28 + marks.len() * PER_FILE + bits.len() + SUM);
    out.extend_from_slice(HEADER);
    out.extend_from_slice(&hash.0);
    out.extend_from_slice(&u32::try_from(marks.len()).unwrap_or(u32::MAX).to_le_bytes());
    out.extend_from_slice(&pieces.to_le_bytes());
    for mark in marks {
        let m = mark.unwrap_or(Mark { len: 0, time: 0, place: 0 });
        out.push(u8::from(mark.is_some()));
        out.extend_from_slice(&m.len.to_le_bytes());
        out.extend_from_slice(&m.time.to_le_bytes());
        out.extend_from_slice(&m.place.to_le_bytes());
    }
    out.extend_from_slice(bits);
    let sum = sum(&out);
    out.extend_from_slice(&sum);
    out
}

fn sum(bytes: &[u8]) -> [u8; SUM] {
    let mut sum = Sha1::new();
    sum.update(bytes);
    sum.finish()
}

/// None: damaged, or not of this torrent with so many files and pieces.
fn read(bytes: &[u8], hash: Id20, files: usize, pieces: u32) -> Option<(Vec<Option<Mark>>, BF)> {
    let (body, saved_sum) = bytes.split_at_checked(bytes.len().checked_sub(SUM)?)?;
    let rest = body.strip_prefix(HEADER)?.strip_prefix(&hash.0)?;
    let rest = rest.strip_prefix(&u32::try_from(files).ok()?.to_le_bytes())?;
    let rest = rest.strip_prefix(&pieces.to_le_bytes())?;
    let (marks, bits) = rest.split_at_checked(files.checked_mul(PER_FILE)?)?;
    let pieces = usize::try_from(pieces).ok()?;
    if bits.len() != pieces.div_ceil(8) || sum(body) != saved_sum {
        return None;
    }
    let number = |mark: &[u8], at: usize| <[u8; 8]>::try_from(mark.get(at..at + 8)?).ok();
    let marks = marks.as_chunks::<PER_FILE>().0.iter().map(|mark| {
        let known = Mark {
            len: u64::from_le_bytes(number(mark, 1)?),
            time: i64::from_le_bytes(number(mark, 9)?),
            place: u64::from_le_bytes(number(mark, 17)?),
        };
        Some((mark[0] == 1).then_some(known))
    });
    let mut hashed = BF::from_boxed_slice(bits.into());
    hashed[pieces..].fill(false);
    Some((marks.collect::<Option<_>>()?, hashed))
}

#[cfg(test)]
#[path = "hashed_tests.rs"]
mod tests;
