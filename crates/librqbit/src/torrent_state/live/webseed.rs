//! Web seeds (BEP 19): missing pieces are fetched over HTTP(S) with Range requests next to
//! the peers.
//!
//! Each web seed gets a few workers. A worker reserves a queued piece the way a peer does
//! (it never steals one; a slow web seed's piece can be stolen by a peer), fetches the
//! piece's byte ranges from the files that hold it, writes it and checks its hash as usual.
//! A web seed that fails (an HTTP error, a short answer) gives the piece back and backs off,
//! longer after each failure in a row. A piece with a wrong hash is that piece's fault (issue
//! #129): the web seed goes on with the others and is asked for it again when nothing else is
//! left, seldomer each time. Only several such pieces in a row make the web seed back off.
//!
//! Only for torrents that download: never in a seed-only torrent or session, and never in
//! a session bound to a network adapter (see `Session::web_seed_client`).

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr, SocketAddr},
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, bail};
use librqbit_core::lengths::ValidPieceIndex;
use parking_lot::Mutex;
use peer_binary_protocol::Piece;
use tracing::{debug, debug_span, warn};

use crate::{
    Error,
    piece_tracker::{AcquireRequest, AcquireResult},
    type_aliases::PeerHandle,
};

use super::{TorrentStateLive, TorrentStateLocked};

/// Workers per web seed, i.e. pieces fetched from it at once.
const WORKERS: usize = 3;
/// How long a web seed may send nothing: before its answer and between the parts of it. Not a
/// limit for the whole piece, which a slow server needs minutes for.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(60);
/// A worker keeps a whole piece in memory. A torrent with larger pieces (nobody makes them, the
/// usual maximum is 16 to 64 MiB) goes without web seeds.
const MAX_PIECE: u32 = 256 * 1024 * 1024;
const FIRST_BACKOFF: Duration = Duration::from_secs(5);
const MAX_BACKOFF: Duration = Duration::from_secs(300);
/// So long a piece with a wrong hash is not asked for again, twice as long each time.
const FIRST_BAD_WAIT: Duration = Duration::from_secs(30);
const MAX_BAD_WAIT: Duration = Duration::from_secs(30 * 60);
/// So many pieces with a wrong hash in a row, and the web seed itself is to blame.
const BAD_IN_A_ROW: u32 = 5;

struct WebSeed {
    url: url::Url,
    /// Stands for the web seed where the piece tracker expects a peer. Port 0 in the
    /// discard prefix (100::/64): no real peer has it.
    addr: PeerHandle,
    /// The URL of every file of the torrent; None for padding files. Empty for a BEP 17
    /// HTTP seed, which is asked for whole pieces by number instead.
    file_urls: Vec<Option<url::Url>>,
    /// A BEP 17 HTTP seed (`httpseeds`), not a BEP 19 web seed.
    bep17: bool,
    client: reqwest::Client,
    backoff: Mutex<Backoff>,
    bad: Mutex<BadPieces>,
}

/// The pieces whose hash did not match when they came from this web seed.
#[derive(Default)]
struct BadPieces {
    pieces: HashMap<ValidPieceIndex, BadPiece>,
    /// Since the last good piece.
    in_a_row: u32,
}

struct BadPiece {
    times: u32,
    again: Instant,
}

impl BadPieces {
    /// Whether it is the first time that this piece is wrong.
    fn note(&mut self, piece: ValidPieceIndex, now: Instant) -> bool {
        self.in_a_row = self.in_a_row.saturating_add(1);
        let bad = self.pieces.entry(piece).or_insert(BadPiece { times: 0, again: now });
        bad.again = now
            + FIRST_BAD_WAIT.saturating_mul(1u32 << bad.times.min(16)).min(MAX_BAD_WAIT);
        bad.times = bad.times.saturating_add(1);
        bad.times == 1
    }

    fn good(&mut self, piece: ValidPieceIndex) {
        self.in_a_row = 0;
        self.pieces.remove(&piece);
    }
}

/// The error of a piece that came whole, with a wrong hash.
#[derive(Debug)]
struct WrongHash {
    /// This piece was not wrong before.
    is_news: bool,
}

impl std::fmt::Display for WrongHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the data does not match the piece's hash")
    }
}

impl std::error::Error for WrongHash {}

#[derive(Default)]
struct Backoff {
    failures: u32,
    until: Option<Instant>,
}

impl WebSeed {
    fn wait(&self) -> Option<Duration> {
        let until = self.backoff.lock().until?;
        until.checked_duration_since(Instant::now())
    }

    fn on_success(&self) {
        *self.backoff.lock() = Backoff::default();
    }

    fn on_failure(&self) -> Duration {
        let mut b = self.backoff.lock();
        b.failures = b.failures.saturating_add(1);
        let delay = FIRST_BACKOFF
            .saturating_mul(1u32 << b.failures.saturating_sub(1).min(16))
            .min(MAX_BACKOFF);
        b.until = Some(Instant::now() + delay);
        delay
    }
}

/// Only the host goes to the log: the rest of a URL can hold a personal key.
fn host_of(url: &url::Url) -> String {
    url.host_str().unwrap_or_default().to_owned()
}

async fn not_silent<T>(
    what: &'static str,
    timeout: Duration,
    f: impl Future<Output = reqwest::Result<T>>,
) -> anyhow::Result<T> {
    tokio::time::timeout(timeout, f)
        .await
        .map_err(|_| anyhow::anyhow!("{what}: nothing came for {timeout:?}"))?
        // The URL stays out of the log (see `host_of`).
        .map_err(|e| e.without_url())
        .context(what)
}

fn without_i2p_hosts(urls: Vec<url::Url>) -> Vec<url::Url> {
    urls.into_iter()
        .filter(|u| {
            let i2p = crate::i2p::is_i2p_tracker(u);
            if i2p {
                debug!(host = %host_of(u), "I2P web seed skipped");
            }
            !i2p
        })
        .collect()
}

/// The URL of one file per BEP 19: a single-file torrent uses the URL as it is, or with the
/// torrent's name appended when it ends with a slash; a multi-file torrent appends the
/// name and the file's path.
fn file_url(base: &url::Url, multi_file: bool, name: &str, path: &[String]) -> Option<url::Url> {
    let mut url = base.clone();
    if !multi_file && !base.path().ends_with('/') {
        return Some(url);
    }
    {
        let mut segments = url.path_segments_mut().ok()?;
        segments.pop_if_empty();
        segments.push(name);
        if multi_file {
            for part in path {
                segments.push(part);
            }
        }
    }
    Some(url)
}

impl TorrentStateLive {
    pub(crate) fn start_web_seeds(self: &Arc<Self>) {
        let web_seeds = self.shared.web_seeds.read().clone();
        let http_seeds = self.shared.http_seeds.read().clone();
        if (web_seeds.is_empty() && http_seeds.is_empty()) || self.shared.options.seed_only {
            return;
        }
        let Some(session) = self.shared.session.upgrade() else {
            return;
        };
        if session.seed_only {
            return;
        }
        let Some(client) = session.web_seed_client() else {
            debug!("web seeds are not used in a session bound to a network device");
            return;
        };
        // An I2P torrent (mixed mode off) never reaches the clearnet: no web seeds.
        if session.peer_net_for(self.shared.trackers.read().iter()) == crate::i2p::PeerNet::I2pOnly
        {
            debug!("web seeds are not used by an I2P torrent");
            return;
        }
        drop(session);
        if self.lengths.default_piece_length() > MAX_PIECE {
            debug!("web seeds are not used: the pieces are too large");
            return;
        }
        // `.i2p` web seeds would need I2P HTTP; their names must never reach a DNS server.
        let (web_seeds, http_seeds) = (
            without_i2p_hosts(web_seeds),
            without_i2p_hosts(http_seeds),
        );

        // BoltTorrent: read from the disk, if it was not here.
        let file = match self.shared.spawner.block_in_place(|| self.metadata.torrent_file()) {
            Ok(file) => file,
            Err(e) => return warn!("web seeds are not used: {e:#}"),
        };
        let info = &file.info;
        let multi_file = info.info().files.is_some();
        let name = info.name().map(|n| n.into_owned()).unwrap_or_default();
        let bep19 = web_seeds.iter().map(|base| (base, false));
        let bep17 = http_seeds.iter().map(|base| (base, true));
        for (idx, (base, bep17)) in bep19.chain(bep17).enumerate() {
            let file_urls = if bep17 {
                Vec::new()
            } else {
                info.iter_file_details()
                    .map(|fd| {
                        if fd.attrs().padding {
                            return None;
                        }
                        file_url(base, multi_file, &name, &fd.filename.to_vec())
                    })
                    .collect()
            };
            let ws = Arc::new(WebSeed {
                url: base.clone(),
                addr: SocketAddr::new(
                    IpAddr::V6(Ipv6Addr::new(
                        0x100,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        u16::try_from(idx).unwrap_or(u16::MAX),
                    )),
                    0,
                ),
                file_urls,
                bep17,
                client: client.clone(),
                backoff: Default::default(),
                bad: Default::default(),
            });
            for worker in 0..WORKERS {
                self.spawn(
                    debug_span!(parent: self.shared.span.clone(), "web_seed", url = %host_of(base), worker),
                    format!("[{}]web_seed_{idx}_{worker}", self.shared.id),
                    self.clone().task_web_seed(ws.clone()),
                );
            }
        }
    }

    async fn task_web_seed(self: Arc<Self>, ws: Arc<WebSeed>) -> crate::Result<()> {
        loop {
            if let Some(wait) = ws.wait() {
                tokio::time::sleep(wait).await;
                continue;
            }
            let new_pieces = self.new_pieces_notify.notified();
            let piece = if self.is_finished_and_no_active_streams() {
                None
            } else {
                self.webseed_acquire(&ws)?
            };
            let Some(piece) = piece else {
                let _ = tokio::time::timeout(Duration::from_secs(5), new_pieces).await;
                continue;
            };
            match self.webseed_fetch(&ws, piece).await {
                Ok(()) => {
                    ws.on_success();
                    ws.bad.lock().good(piece);
                }
                // It is in the queue again already.
                Err(e) if e.is::<WrongHash>() => {
                    let host = host_of(&ws.url);
                    if e.downcast_ref::<WrongHash>().is_some_and(|w| w.is_news) {
                        warn!(id = self.shared.id, web_seed = %host, %piece, "web seed: {e:#}. The others are taken first");
                    } else {
                        debug!(id = self.shared.id, web_seed = %host, %piece, "web seed, again: {e:#}");
                    }
                    if ws.bad.lock().in_a_row >= BAD_IN_A_ROW {
                        let delay = ws.on_failure();
                        debug!(id = self.shared.id, web_seed = %host, "nothing but wrong pieces, resting for {delay:?}");
                    }
                }
                Err(e) => {
                    self.give_back(ws.addr, piece);
                    let delay = ws.on_failure();
                    warn!(
                        id = self.shared.id,
                        web_seed = %host_of(&ws.url),
                        %piece,
                        "web seed failed, trying again in {delay:?}: {e:#}"
                    );
                }
            }
        }
    }

    fn webseed_acquire(&self, ws: &WebSeed) -> crate::Result<Option<ValidPieceIndex>> {
        let addr = ws.addr;
        let result = {
            let held = self.unwritable.held();
            let mut g = self.lock_write("webseed_acquire");
            let TorrentStateLocked {
                pieces,
                file_priorities,
                ..
            } = &mut **g;
            let pieces = pieces.as_mut().ok_or(Error::ChunkTrackerEmpty)?;
            let mut acquire = |may: &dyn Fn(&ValidPieceIndex) -> bool| {
                pieces.acquire_piece(AcquireRequest {
                    peer: addr,
                    // Never steals from a peer that sends: a web seed only takes pieces nobody is
                    // fetching, or a peer that chokes us holds.
                    peer_avg_time: None,
                    priority_pieces: self.streams.iter_next_pieces(&self.lengths),
                    file_priorities,
                    file_infos: &self.metadata.file_infos,
                    peer_has_piece: |p| !super::unwritable::is_held(&held, p) && may(&p),
                    can_steal: |p| self.piece_lock(p).try_write().is_some(),
                })
            };
            let bad = ws.bad.lock();
            let now = Instant::now();
            match acquire(&|p| !bad.pieces.contains_key(p)) {
                // Nothing else is left: those that were wrong, when their time has come.
                AcquireResult::NoneAvailable if bad.pieces.values().any(|b| b.again <= now) => {
                    acquire(&|p| bad.pieces.get(p).is_some_and(|b| b.again <= now))
                }
                got => got,
            }
        };
        Ok(match result {
            AcquireResult::Reserved(piece) => Some(piece),
            AcquireResult::Stolen { piece, from_peer } => {
                // With the state lock released (lock order: peers, then state).
                self.peers.on_steal(from_peer, addr, piece);
                Some(piece)
            }
            AcquireResult::NoneAvailable => None,
        })
    }

    async fn webseed_fetch(&self, ws: &WebSeed, piece: ValidPieceIndex) -> anyhow::Result<()> {
        let piece_len = self.lengths.piece_length(piece) as usize;
        let mut data = vec![0u8; piece_len];
        if ws.bep17 {
            fetch_piece_bep17(
                &ws.client,
                &ws.url,
                self.shared.info_hash,
                piece.get(),
                &mut data,
                SILENCE_TIMEOUT,
                Some(self),
            )
            .await?;
            return self
                .shared
                .spawner
                .job(piece_len as u64)
                .write(|| self.webseed_store(ws, piece, &data))
                .await;
        }
        let mut absolute = self.lengths.piece_offset(piece);
        let mut filled = 0usize;
        for (file_idx, fi) in self.metadata.file_infos.iter().enumerate() {
            if filled == piece_len {
                break;
            }
            let file_end = fi.offset_in_torrent + fi.len;
            if absolute >= file_end {
                continue;
            }
            let in_file = absolute - fi.offset_in_torrent;
            let len = usize::try_from((file_end - absolute).min((piece_len - filled) as u64))?;
            if let Some(url) = ws.file_urls.get(file_idx).and_then(|u| u.as_ref()) {
                let started = Instant::now();
                fetch_whole_range(
                    &ws.client,
                    url,
                    in_file,
                    &mut data[filled..filled + len],
                    SILENCE_TIMEOUT,
                    Some(self),
                )
                .await?;
                debug!(file_idx, len, elapsed = ?started.elapsed(), "fetched from web seed");
            }
            filled += len;
            absolute += len as u64;
        }
        if filled != piece_len {
            bail!("the files of the torrent do not cover piece {piece}");
        }

        self.shared
            .spawner
            .job(piece_len as u64)
            .write(|| self.webseed_store(ws, piece, &data))
            .await
    }

    /// So many bytes were read from a web seed: counts them and waits until the download limits have
    /// let them in. Nothing more is read meanwhile, which slows the server down (issue #158).
    async fn webseed_came(&self, bytes: usize) {
        self.add_fetched_bytes(bytes as u64);
        let Some(bytes) = u32::try_from(bytes).ok().and_then(NonZeroU32::new) else { return };
        for limits in self.limits() {
            limits.prepare_for_download(bytes).await;
        }
    }

    /// Writes a fetched piece and checks it like a piece from peers.
    fn webseed_store(
        &self,
        ws: &WebSeed,
        piece: ValidPieceIndex,
        data: &[u8],
    ) -> anyhow::Result<()> {
        let addr = ws.addr;
        // While the per-piece lock is held, nobody can steal the piece.
        let piece_lock = {
            let g = self.lock_read("webseed_check_owner");
            let lock = self.piece_lock(piece).read();
            match g.get_pieces()?.get_inflight(piece) {
                Some(inflight) if inflight.peer == addr => lock,
                // A peer took it over or finished it: nothing to do.
                _ => return Ok(()),
            }
        };

        self.on_piece_write(piece);
        for chunk in self.lengths.iter_chunk_infos(piece) {
            let begin = chunk.offset as usize;
            let block = &data[begin..begin + chunk.size as usize];
            if let Err(e) = self.write_block(
                addr,
                &Piece::from_data(piece.get(), chunk.offset, block),
                &chunk,
            ) {
                drop(piece_lock);
                self.block_not_written(&chunk, e)?;
                self.give_back(addr, piece);
                return Ok(());
            }
            self.block_written(&chunk);
        }

        let download_time = {
            let mut g = self.lock_write("webseed_mark_chunks");
            let pieces = g.get_pieces_mut()?;
            for chunk in self.lengths.iter_chunk_infos(piece) {
                let begin = chunk.offset as usize;
                let block = &data[begin..begin + chunk.size as usize];
                pieces.mark_chunk_downloaded(&Piece::from_data(piece.get(), chunk.offset, block));
            }
            pieces.take_inflight(piece)
        };
        drop(piece_lock);
        let Some(download_time) = download_time else {
            return Ok(());
        };

        if self.check_written_piece(piece)? {
            self.on_piece_verified(piece, download_time)
        } else {
            // Before it is in the queue again, where another worker would take it at once.
            let is_news = ws.bad.lock().note(piece, Instant::now());
            self.lock_write("webseed_hash_failed")
                .get_pieces_mut()?
                .mark_piece_hash_failed(piece);
            self.new_pieces_notify.notify_waiters();
            Err(WrongHash { is_news }.into())
        }
    }
}

/// [`fetch_range`], and the rest is asked for anew when the answer breaks off: under a low limit a piece may
/// take many minutes, and a server that hangs up on a slow reader would have us begin it again and again.
async fn fetch_whole_range(
    client: &reqwest::Client,
    url: &url::Url,
    offset: u64,
    out: &mut [u8],
    silence: Duration,
    torrent: Option<&TorrentStateLive>,
) -> anyhow::Result<()> {
    let mut done = 0;
    loop {
        let before = done;
        let from = offset + done as u64;
        let Err(e) = fetch_range(client, url, from, &mut out[before..], silence, torrent, &mut done).await else {
            return Ok(());
        };
        if done - before < librqbit_core::constants::CHUNK_SIZE as usize {
            return Err(e);
        }
        debug!(done, "the web seed broke off, asking for the rest: {e:#}");
    }
}

/// Fills `out` with the bytes of `url` from `offset` on, no faster than the limits of `torrent`. `done` grows
/// by what has come, also when it fails.
async fn fetch_range(
    client: &reqwest::Client,
    url: &url::Url,
    offset: u64,
    out: &mut [u8],
    silence: Duration,
    torrent: Option<&TorrentStateLive>,
    done: &mut usize,
) -> anyhow::Result<()> {
    if out.is_empty() {
        return Ok(());
    }
    let last = offset + out.len() as u64 - 1;
    let request = client
        .get(url.clone())
        .header(http::header::RANGE, format!("bytes={offset}-{last}"));
    let mut response = not_silent("request failed", silence, request.send()).await?;
    let status = response.status();
    match status {
        http::StatusCode::PARTIAL_CONTENT => {}
        // A server that ignores Range sends the whole file; its start is usable.
        http::StatusCode::OK if offset == 0 => {}
        _ => bail!("the web seed answered {status}"),
    }
    let mut filled = 0;
    while filled < out.len() {
        let Some(chunk) =
            not_silent("error reading the answer", silence, response.chunk()).await?
        else {
            bail!("the web seed sent {filled} of {} bytes", out.len());
        };
        let n = chunk.len().min(out.len() - filled);
        out[filled..filled + n].copy_from_slice(&chunk[..n]);
        filled += n;
        *done += n;
        if let Some(t) = torrent {
            t.webseed_came(n).await;
        }
    }
    Ok(())
}

/// The address of one piece on a BEP 17 HTTP seed: `info_hash` and `piece` are added to the
/// seed's own query.
fn bep17_url(base: &url::Url, info_hash: librqbit_core::hash_id::Id20, piece: u32) -> url::Url {
    let mut url = base.clone();
    let mut query = url.query().map(|q| format!("{q}&")).unwrap_or_default();
    query.push_str("info_hash=");
    query.push_str(&urlencoding::encode_binary(&info_hash.0));
    query.push_str(&format!("&piece={piece}"));
    url.set_query(Some(&query));
    url
}

/// Fills `out` with one whole piece from a BEP 17 HTTP seed. A seed that is busy answers 503
/// with the seconds to wait in the body; that is an error here, so the usual back-off applies.
async fn fetch_piece_bep17(
    client: &reqwest::Client,
    base: &url::Url,
    info_hash: librqbit_core::hash_id::Id20,
    piece: u32,
    out: &mut [u8],
    silence: Duration,
    torrent: Option<&TorrentStateLive>,
) -> anyhow::Result<()> {
    let request = client.get(bep17_url(base, info_hash, piece));
    let mut response = not_silent("request failed", silence, request.send()).await?;
    let status = response.status();
    if status == http::StatusCode::SERVICE_UNAVAILABLE {
        // The seconds to wait are its first few bytes; no more of the answer is read.
        let body = not_silent("error reading the answer", silence, response.chunk())
            .await?
            .unwrap_or_default();
        let wait = String::from_utf8_lossy(&body[..body.len().min(32)]).into_owned();
        bail!("the HTTP seed is busy, it asks to wait {} s", wait.trim());
    }
    if status != http::StatusCode::OK {
        bail!("the HTTP seed answered {status}");
    }
    let mut filled = 0;
    while let Some(chunk) =
        not_silent("error reading the answer", silence, response.chunk()).await?
    {
        if filled + chunk.len() > out.len() {
            bail!("the HTTP seed sent more than the piece");
        }
        out[filled..filled + chunk.len()].copy_from_slice(&chunk);
        filled += chunk.len();
        if let Some(t) = torrent {
            t.webseed_came(chunk.len()).await;
        }
    }
    if filled != out.len() {
        bail!("the HTTP seed sent {filled} of {} bytes", out.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{BadPieces, bep17_url, fetch_range, fetch_whole_range, file_url, without_i2p_hosts};

    #[test]
    fn a_wrong_piece_is_asked_for_seldomer_each_time() {
        let lengths = librqbit_core::lengths::Lengths::new(1 << 20, 1 << 14).unwrap();
        let piece = |i| lengths.validate_piece_index(i).unwrap();
        let (mut bad, now) = (BadPieces::default(), Instant::now());
        assert!(bad.note(piece(3), now));
        assert!(bad.note(piece(9), now));
        let mut waits = vec![(bad.pieces[&piece(3)].again - now).as_secs()];
        for _ in 0..8 {
            assert!(!bad.note(piece(3), now));
            waits.push((bad.pieces[&piece(3)].again - now).as_secs());
        }
        assert_eq!(waits, [30, 60, 120, 240, 480, 960, 1800, 1800, 1800]);
        assert_eq!(bad.in_a_row, 10);
        bad.good(piece(3));
        assert_eq!((bad.in_a_row, bad.pieces.len()), (0, 1));
    }

    /// Serves `parts` of an answer with a pause before each, then keeps the connection open.
    async fn slow_server(parts: Vec<&'static [u8]>, pause: Duration) -> url::Url {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/f", l.local_addr().unwrap());
        tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf).await;
            let len: usize = parts.iter().map(|p| p.len()).sum();
            let head = format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {len}\r\n\r\n");
            s.write_all(head.as_bytes()).await.unwrap();
            for p in parts {
                tokio::time::sleep(pause).await;
                s.write_all(p).await.unwrap();
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        });
        url::Url::parse(&url).unwrap()
    }

    #[tokio::test]
    async fn a_slow_web_seed_is_waited_for_and_a_silent_one_is_not() {
        // Straight to the local server, not through a proxy of the environment.
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let pause = Duration::from_millis(200);
        // Twice as long as the limit in all, but never silent for that long.
        let url = slow_server(vec![b"ab"; 10], pause).await;
        let mut out = [0u8; 20];
        fetch_range(&client, &url, 0, &mut out, Duration::from_secs(1), None, &mut 0)
            .await
            .unwrap();
        assert_eq!(&out[..4], b"abab");

        let url = slow_server(vec![b"ab", b""], pause).await;
        let mut out = [0u8; 20];
        let e = tokio::time::timeout(
            Duration::from_secs(10),
            fetch_range(&client, &url, 0, &mut out, Duration::from_millis(50), None, &mut 0),
        )
        .await
        .unwrap()
        .unwrap_err();
        assert!(format!("{e:#}").contains("nothing came"), "{e:#}");
    }

    /// A server that hangs up after 20 000 bytes, whatever it was asked for.
    #[tokio::test]
    async fn the_rest_is_asked_for_when_a_web_seed_breaks_off() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let file: std::sync::Arc<Vec<u8>> = std::sync::Arc::new((0..50_100u32).map(|i| (i % 251) as u8).collect());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = url::Url::parse(&format!("http://{}/f", l.local_addr().unwrap())).unwrap();
        let sent = file.clone();
        let server = tokio::spawn(async move {
            let mut asked = Vec::new();
            for _ in 0..3 {
                let (mut s, _) = l.accept().await.unwrap();
                let mut buf = [0u8; 2048];
                let n = s.read(&mut buf).await.unwrap();
                let head = String::from_utf8_lossy(&buf[..n]).to_lowercase();
                let range = head.split("bytes=").nth(1).unwrap().split("\r\n").next().unwrap().to_owned();
                let (from, to) = range.split_once('-').unwrap();
                let (from, to): (usize, usize) = (from.parse().unwrap(), to.parse().unwrap());
                let head = format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\n\r\n", to + 1 - from);
                s.write_all(head.as_bytes()).await.unwrap();
                s.write_all(&sent[from..(to + 1).min(from + 20_000)]).await.unwrap();
                s.shutdown().await.unwrap();
                asked.push(from);
            }
            asked
        });
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let mut out = vec![0u8; 50_000];
        fetch_whole_range(&client, &url, 100, &mut out, Duration::from_secs(20), None).await.unwrap();
        assert_eq!(out, file[100..]);
        assert_eq!(server.await.unwrap(), [100, 20_100, 40_100]);
    }

    #[test]
    fn i2p_web_seeds_are_left_out() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        let kept = without_i2p_hosts(vec![
            u("http://seed.i2p/x"),
            u("http://abc.b32.i2p/"),
            u("https://example.org/f"),
        ]);
        assert_eq!(kept, vec![u("https://example.org/f")]);
    }

    #[test]
    fn bep17_piece_urls() {
        let hash = librqbit_core::hash_id::Id20::new([0xab; 20]);
        let u = |s: &str| url::Url::parse(s).unwrap();
        assert_eq!(
            bep17_url(&u("http://h/seed.php"), hash, 7).as_str(),
            format!("http://h/seed.php?info_hash={}&piece=7", "%AB".repeat(20))
        );
        assert_eq!(
            bep17_url(&u("http://h/seed?k=1"), hash, 0).as_str(),
            format!("http://h/seed?k=1&info_hash={}&piece=0", "%AB".repeat(20))
        );
    }

    #[test]
    fn urls_per_bep19() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        let path = vec!["dir a".to_owned(), "f#1.bin".to_owned()];
        assert_eq!(
            file_url(&u("http://h/x/file.iso"), false, "name.iso", &[]).unwrap().as_str(),
            "http://h/x/file.iso"
        );
        assert_eq!(
            file_url(&u("http://h/x/"), false, "name.iso", &[]).unwrap().as_str(),
            "http://h/x/name.iso"
        );
        assert_eq!(
            file_url(&u("http://h/x/"), true, "Rel", &path).unwrap().as_str(),
            "http://h/x/Rel/dir%20a/f%231.bin"
        );
        assert_eq!(
            file_url(&u("https://h/x"), true, "Rel", &path).unwrap().as_str(),
            "https://h/x/Rel/dir%20a/f%231.bin"
        );
    }
}
