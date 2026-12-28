//! BoltTorrent (issue #158): a download limit holds back the data itself, whatever was asked for
//! before and however the peers answer. The tests count the blocks the session has let in and the
//! requests its peers hold; a busy computer makes both fewer, never more.
#![allow(clippy::cast_possible_truncation)]

use std::{
    collections::{HashSet, VecDeque},
    num::NonZeroU32,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::SeqCst},
    },
    time::{Duration, Instant},
};

use peer_binary_protocol::{Message, Request};

use super::robust::{FakePeer, PIECE, leech, seeder, session_with, wait_for};
use crate::{Session, torrent_state::ManagedTorrentHandle};

const PEERS: usize = 8;
const PIECES: usize = 1200;
/// Blocks per second.
const LIMIT: usize = 16;
/// Seconds of the limit that may come at once after a rest.
const BURST: f64 = 0.1;
/// The most that is asked for ahead: three seconds of the limit, and one in the hands of each peer.
const AHEAD: usize = 3 * LIMIT + PEERS;
const WITHIN: Duration = Duration::from_secs(60);

/// Seeds that take requests and answer them when they are told to, each twenty in a second.
#[derive(Default)]
struct Seeds {
    answer: AtomicBool,
    /// How often they have choked us for a moment, which drops the requests they hold.
    chokes: AtomicU32,
    /// Requests they hold, and those we took back.
    held: AtomicUsize,
    taken_back: AtomicUsize,
    /// They had sent everything before they heard of a cancel.
    deaf: AtomicBool,
    /// Blocks one of them was asked for again, and sent again.
    twice: AtomicUsize,
}

impl Seeds {
    async fn play(self: Arc<Self>, mut p: FakePeer, data: Arc<Vec<u8>>) {
        p.offer_all(PIECES).await;
        let mut queue = VecDeque::<Request>::new();
        let mut sent = HashSet::new();
        let mut choked = 0;
        let mut next = Instant::now();
        loop {
            // What was read of a message stays in the buffer when the time is up.
            match p.next(Duration::from_millis(10)).await {
                Ok(Message::Request(r)) => {
                    queue.push_back(r);
                    self.held.fetch_add(1, SeqCst);
                }
                Ok(Message::Cancel(_)) if self.deaf.load(SeqCst) => {}
                Ok(Message::Cancel(r)) => {
                    let before = queue.len();
                    queue.retain(|q| (q.index, q.begin) != (r.index, r.begin));
                    self.held.fetch_sub(before - queue.len(), SeqCst);
                    self.taken_back.fetch_add(before - queue.len(), SeqCst);
                }
                Ok(_) | Err(crate::Error::Timeout(_)) => {}
                Err(_) => return,
            }
            if choked < self.chokes.load(SeqCst) {
                choked += 1;
                self.held.fetch_sub(queue.len(), SeqCst);
                queue.clear();
                p.send(Message::Choke).await;
                p.send(Message::Unchoke).await;
            }
            if self.answer.load(SeqCst)
                && next <= Instant::now()
                && let Some(r) = queue.pop_front()
            {
                next = Instant::now() + Duration::from_millis(50);
                self.held.fetch_sub(1, SeqCst);
                p.answer(&r, &data).await;
                if !sent.insert((r.index, r.begin)) {
                    self.twice.fetch_add(1, SeqCst);
                }
            }
        }
    }
}

struct Bench {
    session: Arc<Session>,
    torrent: ManagedTorrentHandle,
    seeds: Arc<Seeds>,
    data: Arc<Vec<u8>>,
}

fn blocks(n: usize) -> Option<NonZeroU32> {
    NonZeroU32::new((n * PIECE) as u32)
}

impl Bench {
    /// `mute`: so many of the peers never answer.
    async fn new(dir: &Path, limit: Option<NonZeroU32>, mute: usize) -> Self {
        let (seed, _, torrent) = seeder(&dir.join("s"), PIECES).await;
        let data = Arc::new(std::fs::read(dir.join("s").join("data.bin")).unwrap());
        seed.stop().await;
        let session = session_with(&dir.join("l"), |o| o.ratelimits.download_bps = limit).await;
        let torrent = leech(&session, &torrent, &dir.join("l"), None).await;
        let seeds = Arc::new(Seeds::default());
        for id in 0..PEERS {
            let to = session.listen_addr().unwrap();
            let p = FakePeer::connect_as(100 + id as u8, to, torrent.info_hash()).await;
            let seeds = if id < mute { Arc::default() } else { seeds.clone() };
            tokio::spawn(seeds.play(p, data.clone()));
        }
        Self { session, torrent, seeds, data }
    }

    fn held(&self) -> usize {
        self.seeds.held.load(SeqCst)
    }

    /// Blocks let in so far.
    fn came(&self) -> usize {
        self.torrent.live().unwrap().stats_snapshot().fetched_bytes as usize / PIECE
    }

    /// For some seconds no more comes in than the limit lets, but it does come.
    async fn keeps_the_limit(&self) {
        let (from, before) = (Instant::now(), self.came());
        while from.elapsed() < Duration::from_secs(4) {
            let came = self.came() - before;
            // The burst, a block that was paid for just before and one that goes over.
            // A stop of a second at most is made up for, a quarter faster.
            let time = from.elapsed().as_secs_f64();
            let most = (LIMIT as f64 * ((time * 1.25).min(time + 1.) + BURST)) as usize + 2;
            assert!(came <= most, "{came} blocks after {:?}", from.elapsed());
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        wait_for("three seconds of the limit", WITHIN, || self.came() - before >= 3 * LIMIT).await;
    }

    async fn completes(self) {
        wait_for("the whole file", WITHIN, || self.torrent.stats().finished).await;
        let file = self.torrent.shared().options.output_folder.join("data.bin");
        assert!(std::fs::read(file).unwrap() == *self.data);
        self.session.stop().await;
    }
}

/// The seeds stay silent for a while and then answer everything at once (case 2 of the issue).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn seeds_that_answer_all_at_once_do_not_break_the_limit() {
    let dir = tempfile::tempdir().unwrap();
    let b = Bench::new(dir.path(), blocks(LIMIT), 0).await;
    wait_for("requests", WITHIN, || b.held() >= PEERS).await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert!(b.held() <= AHEAD, "{} requests on their way", b.held());
    b.seeds.answer.store(true, SeqCst);
    b.keeps_the_limit().await;
    // What a choke drops is asked for again, no faster either.
    b.seeds.chokes.fetch_add(1, SeqCst);
    b.keeps_the_limit().await;
    assert!(b.held() <= AHEAD, "{} requests on their way", b.held());
    // Nobody goes on waiting for the old limit.
    b.session.ratelimits.set_download_bps(blocks(100 * LIMIT));
    b.completes().await;
}

/// A limit is set while thousands of blocks are on their way from slow seeds (case 4).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_limit_set_during_a_download_holds_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let b = Bench::new(dir.path(), None, 0).await;
    wait_for("full windows", WITHIN, || b.held() == PEERS * 128).await;
    b.session.ratelimits.set_download_bps(blocks(LIMIT));
    b.seeds.answer.store(true, SeqCst);
    b.keeps_the_limit().await;
    assert!(b.held() <= AHEAD, "{} requests on their way", b.held());
    assert!(b.seeds.taken_back.load(SeqCst) > PEERS * 64);
    b.session.ratelimits.set_download_bps(None);
    b.completes().await;
}

/// Fast seeds have sent what was asked for before they hear that we take it back: it is not asked for again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_on_its_way_does_not_come_twice() {
    let dir = tempfile::tempdir().unwrap();
    let b = Bench::new(dir.path(), None, 0).await;
    wait_for("full windows", WITHIN, || b.held() == PEERS * 128).await;
    b.seeds.deaf.store(true, SeqCst);
    b.session.ratelimits.set_download_bps(blocks(4 * LIMIT));
    b.seeds.answer.store(true, SeqCst);
    wait_for("the old blocks and some new ones", WITHIN, || b.came() >= PEERS * 128 + 2 * LIMIT).await;
    let twice = b.seeds.twice.load(SeqCst);
    assert!(twice <= 2 * PEERS, "{twice} blocks came twice");
    b.session.stop().await;
}

/// Most of the peers never answer: they do not take the places of those that do, neither from the
/// start nor when the limit is set later.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn silent_peers_do_not_hold_up_the_others() {
    for limit in [blocks(LIMIT), None] {
        let dir = tempfile::tempdir().unwrap();
        let b = Bench::new(dir.path(), limit, PEERS - 1).await;
        wait_for("requests", WITHIN, || b.held() > 0).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
        b.session.ratelimits.set_download_bps(blocks(LIMIT));
        b.seeds.answer.store(true, SeqCst);
        let from = b.came();
        wait_for("a limit's worth", Duration::from_secs(30), || b.came() - from >= 10 * LIMIT).await;
        b.session.stop().await;
    }
}
