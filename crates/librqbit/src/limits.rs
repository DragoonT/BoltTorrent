//! BoltTorrent: the speed limits of a session and of a torrent.
//!
//! The limit of a download is taken where the data comes in: whoever has read a block waits for
//! its turn ([`Limits::prepare_for_download`]) before it reads on, and TCP or uTP slows the other
//! side down. rqbit asked the limit only before a block was requested, so what had been requested
//! before came in as fast as the peers could send it (issue #158).
//!
//! That alone would let the peers fill every buffer on the way, so the requests are held too
//! ([`Limits::ask`]): they go out no faster than the limit, and no more than [`ON_THE_WAY`] of it
//! waits to be answered, whatever the number of peers. This is another account than that of the
//! data: nothing is paid twice. A peer that has not answered yet, or not for a while, is asked for
//! [`FOR_THE_SILENT`] blocks only and counted apart, so that such peers do not take the places of
//! those that send.
//!
//! Without a limit nobody waits, locks or allocates anything here; the requests on their way are
//! counted all the same, for a limit that is set while they are.

use std::{
    num::{NonZeroU32, NonZeroU64},
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed},
    },
    time::Duration,
};

use arc_swap::ArcSwapOption;
use librqbit_core::constants::CHUNK_SIZE;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tokio::{sync::Notify, time::Instant};
use tokio_util::sync::CancellationToken;

use crate::torrent_state::ManagedTorrentShared;

#[derive(Default, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitsConfig {
    pub upload_bps: Option<NonZeroU32>,
    pub download_bps: Option<NonZeroU32>,
}

/// So much of the limit may come at once after a rest (issue #150; it was a whole second), and one
/// block. Not less: the system wakes a sleeper up to 16 ms late, and this makes up for it.
const BURST: Duration = Duration::from_millis(100);
/// Nothing went for longer than this: a rest. What a shorter stop has cost (a disk that is busy, a
/// thread that had to wait) is made up for, at no more than 5/4 of the limit: with the burst alone a
/// limit of 100 MiB/s gave a third of it on a busy computer.
const REST: Duration = Duration::from_secs(1);
/// A peer waits for so much of the limit at once and uses it up block by block: with each block in
/// line by itself, a limit of hundreds of megabytes per second cost twice the processor time.
/// From some 4 MiB/s down it is one block.
const PORTIONS_IN_A_SECOND: u32 = 250;
/// So much of the limit is asked for ahead. Slow peers answer after seconds, and with less on the
/// way they would not fill the limit together.
const ON_THE_WAY: u64 = 3;
/// The least that is asked for ahead, in blocks.
const LEAST_ON_THE_WAY: usize = 4;
/// The most blocks that are asked for from a peer that has not answered.
pub(crate) const FOR_THE_SILENT: usize = 2;
/// The silent peers have all that they may have: one more is tried after so long, or sooner, in the
/// time of so many blocks.
const TRY_ANOTHER: Duration = Duration::from_secs(2);
const SOON_BLOCKS: u32 = 8;
/// Nobody has answered for so long: one more block may be asked for, from somebody else.
const NO_ANSWER: Duration = Duration::from_secs(10);

/// The most a new limit takes over from the one before it, or one block.
const MOST_OWED: Duration = Duration::from_secs(1);

/// Lets bytes through at the pace of the limit, in the order they came.
struct Pace {
    /// When all that was let through is paid for, and the same at 5/4 of the limit.
    paid: Mutex<(Instant, Instant)>,
    /// Only the first in line looks at the clock.
    line: tokio::sync::Mutex<()>,
}

impl Pace {
    fn new(paid: Instant) -> Self {
        Self { paid: Mutex::new((paid, paid)), line: Default::default() }
    }

    async fn turn(&self, bps: NonZeroU32, size: NonZeroU32) {
        let _first = self.line.lock().await;
        self.pay(bps, size).await;
    }

    /// Call as the first in line. What is bigger than the burst goes too, and the next one waits longer.
    async fn pay(&self, bps: NonZeroU32, size: NonZeroU32) {
        let (paid, at_most) = *self.paid.lock();
        let turn = paid.max(at_most);
        if turn > Instant::now() {
            tokio::time::sleep_until(turn).await;
        }
        let now = Instant::now();
        let burst = now.checked_sub(BURST).unwrap_or(now);
        let from = if now.duration_since(paid) > REST { burst } else { paid };
        let time = time_of(u64::from(size.get()), bps);
        *self.paid.lock() = (from + time, at_most.max(burst) + time * 4 / 5);
    }

    /// The time until everything is paid for.
    fn debt(&self) -> Duration {
        self.paid.lock().0.saturating_duration_since(Instant::now())
    }
}

/// How long `bytes` take at the limit.
fn time_of(bytes: u64, bps: NonZeroU32) -> Duration {
    Duration::from_nanos((bytes * 1_000_000_000).div_ceil(NonZeroU64::from(bps).get()))
}

#[derive(Default)]
struct Room {
    line: tokio::sync::Mutex<()>,
    /// A request was answered or given up.
    more: Notify,
}

/// A limit that is set.
struct Rate {
    bps: NonZeroU32,
    data: Pace,
    requests: Pace,
    /// Those who wait until less is on its way: the peers that answer, and the silent ones.
    room: [Room; 2],
    /// Another limit, or none, has taken its place: who waits here asks that one.
    gone: CancellationToken,
}

impl Rate {
    fn new(bps: NonZeroU32, before: Option<&Self>) -> Self {
        let now = Instant::now();
        // What came last is still paid for, so that turning the limit about lets nothing more in. But
        // after a much higher limit that would be minutes of nothing.
        let owed = before.map_or(Duration::ZERO, |b| {
            let debt = b.data.debt().mul_f64(f64::from(b.bps.get()) / f64::from(bps.get()));
            debt.min(time_of(u64::from(CHUNK_SIZE), bps).max(MOST_OWED))
        });
        Self {
            bps,
            data: Pace::new(now + owed),
            requests: Pace::new(now),
            room: Default::default(),
            gone: CancellationToken::new(),
        }
    }

    /// What is `left` of a portion, as far as this limit gives so much at once.
    fn left(&self, left: &AtomicU32) -> u32 {
        left.load(Relaxed).min(self.bps.get() / PORTIONS_IN_A_SECOND)
    }

    /// Takes `size` bytes from what is left. If that is not enough: how many to wait for.
    fn missing(&self, size: NonZeroU32, left: &AtomicU32) -> Option<NonZeroU32> {
        let have = self.left(left);
        let more = NonZeroU32::new(size.get().saturating_sub(have));
        if more.is_none() {
            left.store(have - size.get(), Relaxed);
        }
        more.map(|m| m.max(NonZeroU32::new(self.bps.get() / PORTIONS_IN_A_SECOND).unwrap_or(m)))
    }

    /// `more` was waited for.
    fn take(&self, size: NonZeroU32, more: NonZeroU32, left: &AtomicU32) {
        left.store(self.left(left).saturating_add(more.get()).saturating_sub(size.get()), Relaxed);
    }

    /// The most blocks on their way.
    fn most(&self, silent: bool) -> usize {
        let blocks = u64::from(self.bps.get()) * ON_THE_WAY / u64::from(CHUNK_SIZE);
        let most = usize::try_from(blocks).unwrap_or(usize::MAX).max(LEAST_ON_THE_WAY);
        if silent { most / 2 } else { most }
    }
}

/// Blocks that were asked for and have not come, and the peers that owe them.
#[derive(Default)]
struct OnTheWay {
    blocks: AtomicUsize,
    peers: AtomicUsize,
}

#[derive(Default)]
struct Limit {
    rate: ArcSwapOption<Rate>,
    current_bps: AtomicU32,
    /// One sets it at a time, so that the two above agree.
    setting: Mutex<()>,
    /// Of the peers that answer, and of the silent ones.
    on_the_way: [OnTheWay; 2],
}

impl Limit {
    fn new(bps: Option<NonZeroU32>) -> Self {
        let limit = Self::default();
        limit.set(bps);
        limit
    }

    fn set(&self, bps: Option<NonZeroU32>) {
        let _one = self.setting.lock();
        if self.get() == bps {
            return;
        }
        let new = bps.map(|bps| Arc::new(Rate::new(bps, self.rate.load().as_deref())));
        let old = self.rate.swap(new);
        self.current_bps.store(bps.map_or(0, NonZeroU32::get), Relaxed);
        if let Some(old) = old {
            old.gone.cancel();
        }
    }

    fn get(&self) -> Option<NonZeroU32> {
        NonZeroU32::new(self.current_bps.load(Relaxed))
    }

    /// Waits until `size` bytes may go.
    async fn acquire(&self, size: NonZeroU32) {
        while self.get().is_some()
            && let Some(rate) = self.rate.load_full()
        {
            let turn = rate.data.turn(rate.bps, size);
            if rate.gone.run_until_cancelled(turn).await.is_some() {
                return;
            }
        }
    }

    /// The same for one of many: `left` is what it has waited for and not used yet.
    async fn acquire_portion(&self, size: NonZeroU32, left: &AtomicU32) {
        while self.get().is_some()
            && let Some(rate) = self.rate.load_full()
        {
            let Some(more) = rate.missing(size, left) else { return };
            let turn = rate.data.turn(rate.bps, more);
            if rate.gone.run_until_cancelled(turn).await.is_some() {
                rate.take(size, more, left);
                return;
            }
        }
    }

    /// Waits until a block of `size` bytes may be asked for, from a peer that is `silent` or not.
    async fn ask(&self, size: NonZeroU32, left: &AtomicU32, silent: bool) {
        while self.get().is_some()
            && let Some(rate) = self.rate.load_full()
        {
            let Some(more) = rate.missing(size, left) else { return };
            let turn = async {
                let room = &rate.room[usize::from(silent)];
                let _first = room.line.lock().await;
                let a_block = time_of(u64::from(CHUNK_SIZE), rate.bps);
                let wait = if silent { TRY_ANOTHER.min(SOON_BLOCKS * a_block) } else { NO_ANSWER + 2 * a_block };
                while self.on_the_way[usize::from(silent)].blocks.load(Relaxed) >= rate.most(silent) {
                    // Only the first in line is here, so one is told, and never too early.
                    if tokio::time::timeout(wait, room.more.notified()).await.is_err() {
                        // Out of turn: an answer is not to be expected, and the others go on as before.
                        return false;
                    }
                }
                rate.requests.turn(rate.bps, more).await;
                true
            };
            match rate.gone.run_until_cancelled(turn).await {
                Some(true) => return rate.take(size, more, left),
                Some(false) => return,
                None => {}
            }
        }
    }

    /// The part of one peer in what may be on its way.
    fn share(&self, silent: bool) -> Option<usize> {
        self.get()?;
        if silent {
            return Some(FOR_THE_SILENT);
        }
        let most = self.rate.load().as_ref()?.most(false);
        Some(most.div_ceil(self.sending()))
    }

    /// How many peers send us something, one at least.
    fn sending(&self) -> usize {
        self.on_the_way[0].peers.load(Relaxed).max(1)
    }

    /// A peer owed `before` blocks and owes `now`.
    fn owes(&self, silent: bool, before: usize, now: usize) {
        let OnTheWay { blocks, peers } = &self.on_the_way[usize::from(silent)];
        match (before, now) {
            (0, 1..) => _ = peers.fetch_add(1, Relaxed),
            (1.., 0) => _ = peers.fetch_sub(1, Relaxed),
            _ => {}
        }
        if now >= before {
            blocks.fetch_add(now - before, Relaxed);
            return;
        }
        blocks.fetch_sub(before - now, Relaxed);
        if self.get().is_some()
            && let Some(rate) = &*self.rate.load()
        {
            rate.room[usize::from(silent)].more.notify_one();
        }
    }
}

pub struct Limits {
    down: Limit,
    up: Arc<Limit>,
}

impl Limits {
    pub fn new(config: LimitsConfig) -> Self {
        Self {
            down: Limit::new(config.download_bps),
            up: Arc::new(Limit::new(config.upload_bps)),
        }
    }

    /// Use the same upload bucket with an independent download limit.
    pub fn share_upload(&self, download_bps: Option<NonZeroU32>) -> Self {
        Self {
            down: Limit::new(download_bps),
            up: self.up.clone(),
        }
    }

    pub async fn prepare_for_upload(&self, len: NonZeroU32) {
        self.up.acquire(len).await
    }

    /// For bytes that have come: waits for their turn. Read on after that.
    pub async fn prepare_for_download(&self, len: NonZeroU32) {
        self.down.acquire(len).await
    }

    /// The same for a block that a peer has sent.
    pub(crate) async fn came(&self, len: NonZeroU32, left: &Portions) {
        self.down.acquire_portion(len, &left.data).await
    }

    /// Waits until a peer may be asked for a block of `len` bytes. Its bytes are paid for when they come.
    pub(crate) async fn ask(&self, len: NonZeroU32, left: &Portions, silent: bool) {
        self.down.ask(len, &left.requests, silent).await
    }

    /// Whether anything is on its way to us.
    pub(crate) fn expects_something(&self) -> bool {
        self.down.on_the_way.iter().any(|w| w.blocks.load(Relaxed) > 0)
    }

    /// How many blocks one peer may owe us under the download limit. None: there is no limit.
    pub(crate) fn share_of_a_peer(&self, silent: bool) -> Option<usize> {
        self.down.share(silent)
    }

    /// How long a piece of `bytes` takes when the peers that send share the download limit.
    pub(crate) fn time_of_a_piece(&self, bytes: u32) -> Option<Duration> {
        let peers = u32::try_from(self.down.sending()).unwrap_or(u32::MAX);
        Some(time_of(u64::from(bytes), self.down.get()?).saturating_mul(peers))
    }

    pub fn set_upload_bps(&self, bps: Option<NonZeroU32>) {
        self.up.set(bps);
    }

    pub fn set_download_bps(&self, bps: Option<NonZeroU32>) {
        self.down.set(bps);
    }

    pub fn get_upload_bps(&self) -> Option<NonZeroU32> {
        self.up.get()
    }

    pub fn get_download_bps(&self) -> Option<NonZeroU32> {
        self.down.get()
    }

    pub fn get_config(&self) -> LimitsConfig {
        LimitsConfig {
            upload_bps: self.get_upload_bps(),
            download_bps: self.get_download_bps(),
        }
    }
}

/// What a peer has left of its last portions of a limit, in bytes.
#[derive(Default)]
pub(crate) struct Portions {
    data: AtomicU32,
    requests: AtomicU32,
}

/// The blocks one peer owes us, as its torrent's and the session's limits count them.
pub(crate) struct Owed {
    of: Option<(Arc<ManagedTorrentShared>, Arc<Limits>)>,
    blocks: usize,
    /// It has not answered, or not for a while.
    silent: bool,
    /// Something came since [`Self::look`] was here last.
    heard: bool,
    /// What came last waits for the limits: that is not the peer's silence.
    paying: bool,
    /// The limits are not for this peer: it takes no part of what may be on its way.
    pub exempt: bool,
}

impl Owed {
    pub fn new(torrent: Arc<ManagedTorrentShared>, session: Arc<Limits>) -> Self {
        Self { of: Some((torrent, session)), ..Default::default() }
    }

    /// The limits that count.
    fn limits(&self) -> impl Iterator<Item = &Limit> {
        self.of.iter().flat_map(|(torrent, session)| [&torrent.ratelimits.down, &session.down])
    }

    pub fn is_silent(&self) -> bool {
        self.silent
    }

    /// Nothing is read from it now: what came last waits for the limits.
    pub fn is_paying(&self) -> bool {
        self.paying
    }

    /// A block came; `paying`: the limits are asked for it now.
    pub fn answered(&mut self, paying: bool) {
        (self.heard, self.paying) = (true, paying);
        if self.silent {
            self.set_silent(false);
        }
    }

    /// Looks every few seconds whether the peer still answers; `waits`: its oldest request is that
    /// old. True: it does not.
    pub fn look(&mut self, waits: bool) -> bool {
        let heard = std::mem::take(&mut self.heard);
        if !self.silent && !heard && !self.paying && waits {
            self.set_silent(true);
        }
        self.silent
    }

    fn set_silent(&mut self, silent: bool) {
        for limit in self.limits() {
            limit.owes(self.silent, self.blocks, 0);
            limit.owes(silent, 0, self.blocks);
        }
        self.silent = silent;
    }

    pub fn set(&mut self, blocks: usize) {
        let blocks = if self.exempt { 0 } else { blocks };
        let before = std::mem::replace(&mut self.blocks, blocks);
        if before != blocks {
            self.limits().for_each(|limit| limit.owes(self.silent, before, blocks));
        }
    }
}

impl Default for Owed {
    fn default() -> Self {
        Self { of: None, blocks: 0, silent: true, heard: false, paying: false, exempt: false }
    }
}

impl Drop for Owed {
    fn drop(&mut self) {
        self.set(0);
    }
}

impl std::fmt::Debug for Owed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} blocks", self.blocks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: NonZeroU32 = NonZeroU32::new(CHUNK_SIZE).unwrap();
    const MIB: u32 = 1 << 20;

    fn limit(bps: u32) -> Limit {
        Limit::new(NonZeroU32::new(bps))
    }

    /// A block bigger than a second of the limit waits for it instead of failing.
    #[tokio::test(start_paused = true)]
    async fn a_block_above_the_limit_takes_its_time() {
        let l = limit(CHUNK_SIZE / 2);
        let from = Instant::now();
        for _ in 0..4 {
            l.acquire(BLOCK).await;
        }
        // The first one goes at once, what a second of rest had saved up is in it.
        let took = from.elapsed();
        assert!(took >= Duration::from_secs(5) && took <= Duration::from_millis(6100), "{took:?}");
    }

    /// Issue #150: neither at the start nor after a rest does twice the limit come in one second.
    #[tokio::test(start_paused = true)]
    async fn a_rest_saves_up_a_tenth_of_a_second() {
        let l = limit(MIB);
        let mut went = Vec::new();
        for _ in 0..2 {
            let from = Instant::now();
            while from.elapsed() < Duration::from_secs(3) {
                l.acquire(BLOCK).await;
                went.push(Instant::now());
            }
            tokio::time::sleep(Duration::from_secs(8)).await;
        }
        let in_a_second = |from: Instant| went.iter().filter(|t| (from..from + Duration::from_secs(1)).contains(t)).count();
        let most = went.iter().map(|t| in_a_second(*t)).max().unwrap();
        // 64 blocks are a second of the limit, 6 the tenth, and one goes over.
        assert!((64..=72).contains(&most), "{most} blocks in a second");
    }

    /// Time that was lost to a short stop is made up for, but not all at once.
    #[tokio::test(start_paused = true)]
    async fn a_short_stop_costs_no_speed() {
        let l = limit(MIB);
        let from = Instant::now();
        let mut blocks = 0;
        while from.elapsed() < Duration::from_secs(20) {
            let second = Instant::now();
            let before = blocks;
            while second.elapsed() < Duration::from_millis(1700) {
                l.acquire(BLOCK).await;
                blocks += 1;
            }
            assert!(blocks - before <= 64 * 17 / 8 + 8, "{} blocks in 1.7 s", blocks - before);
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        let speed = f64::from(blocks) / from.elapsed().as_secs_f64() / 64.;
        assert!((0.97..1.01).contains(&speed), "{speed} MiB/s");
    }

    /// Who waits under a limit goes on when it is lifted, and under the new one when it is changed.
    #[tokio::test(start_paused = true)]
    async fn nobody_waits_for_a_limit_that_is_gone() {
        let l = Arc::new(limit(1));
        let from = Instant::now();
        l.acquire(BLOCK).await;
        let waits = [0, 1, 2].map(|_| {
            let l = l.clone();
            tokio::spawn(async move { l.acquire(BLOCK).await })
        });
        tokio::time::sleep(Duration::from_secs(1)).await;
        l.set(NonZeroU32::new(CHUNK_SIZE));
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(waits.iter().any(|w| w.is_finished()) && waits.iter().any(|w| !w.is_finished()));
        l.set(None);
        for w in waits {
            w.await.unwrap();
        }
        assert!(from.elapsed() < Duration::from_secs(3), "{:?}", from.elapsed());
    }

    /// Three seconds of the limit are asked for ahead; then an answer makes room for the next.
    #[tokio::test(start_paused = true)]
    async fn no_more_is_asked_for_than_the_limit_can_take() {
        let l = limit(16 * CHUNK_SIZE);
        let none = AtomicU32::new(0);
        for n in 0..48 {
            l.ask(BLOCK, &none, false).await;
            l.owes(false, n, n + 1);
        }
        assert_eq!(l.share(false), Some(48));
        let soon = Duration::from_secs(5);
        assert!(tokio::time::timeout(soon, l.ask(BLOCK, &none, false)).await.is_err());
        let (asked, ()) = tokio::join!(tokio::time::timeout(soon, l.ask(BLOCK, &none, false)), async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            l.owes(false, 48, 47);
        });
        assert!(asked.is_ok());
        // Peers that never answer do not stop the others for ever.
        l.owes(false, 47, 48);
        l.ask(BLOCK, &none, false).await;
        // Another peer gets its part.
        l.owes(false, 0, 1);
        assert_eq!(l.share(false), Some(24));
        // The silent ones have places of their own, and are tried slowly when these are taken.
        assert_eq!(l.share(true), Some(FOR_THE_SILENT));
        let from = Instant::now();
        l.ask(BLOCK, &none, true).await;
        assert!(from.elapsed() < Duration::from_millis(100), "{:?}", from.elapsed());
        l.owes(true, 0, 24);
        for _ in 0..4 {
            l.ask(BLOCK, &none, true).await;
        }
        assert!(from.elapsed() >= Duration::from_secs(2), "{:?}", from.elapsed());
    }

    /// Portions let through what the limit says, as single blocks do.
    #[tokio::test(start_paused = true)]
    async fn a_high_limit_reaches_its_speed() {
        for mib in [1, 100, 1000] {
            let l = limit(mib * MIB);
            let left = AtomicU32::new(0);
            let from = Instant::now();
            let mut bytes = 0;
            while from.elapsed() < Duration::from_secs(5) {
                l.acquire_portion(BLOCK, &left).await;
                bytes += u64::from(CHUNK_SIZE);
            }
            let speed = bytes as f64 / from.elapsed().as_secs_f64() / f64::from(mib * MIB);
            assert!((0.99..1.03).contains(&speed), "{speed} of {mib} MiB/s");
        }
    }
}
