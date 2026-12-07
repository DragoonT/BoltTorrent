//! The data added with rqbit's features: full peers, session stats, created torrents.

use bolttorrent_core::{Created, PeerDetail, SessionStats};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct PeerDetailDto {
    addr: String,
    client: Option<String>,
    conn_kind: Option<String>,
    /// RC4-encrypted (MSE) while connected.
    encrypted: bool,
    state: String,
    progress: Option<f32>,
    downloaded_bytes: u64,
    uploaded_bytes: u64,
    down_bps: u64,
    up_bps: u64,
}

impl From<PeerDetail> for PeerDetailDto {
    fn from(p: PeerDetail) -> Self {
        Self {
            addr: p.addr,
            client: p.client,
            conn_kind: p.conn_kind,
            encrypted: p.encrypted,
            state: p.state,
            progress: p.progress,
            downloaded_bytes: p.downloaded_bytes,
            uploaded_bytes: p.uploaded_bytes,
            down_bps: p.down_bps,
            up_bps: p.up_bps,
        }
    }
}

#[derive(Serialize)]
pub struct ConnStatDto {
    attempts: u64,
    successes: u64,
    errors: u64,
}

#[derive(Serialize)]
pub struct DhtDto {
    nodes: u32,
    outstanding_requests: u32,
    port: u16,
}

#[derive(Serialize)]
pub struct SessionStatsDto {
    uptime_secs: u64,
    downloaded_bytes: u64,
    uploaded_bytes: u64,
    peers_live: u32,
    peers_connecting: u32,
    peers_queued: u32,
    peers_seen: u32,
    peers_dead: u32,
    peers_not_needed: u32,
    tcp: ConnStatDto,
    utp: ConnStatDto,
    blocked_incoming: u64,
    blocked_outgoing: u64,
    dht: Option<DhtDto>,
}

pub fn stats(s: &SessionStats) -> SessionStatsDto {
    let conn = |c: &bolttorrent_core::ConnStat| ConnStatDto {
        attempts: c.attempts,
        successes: c.successes,
        errors: c.errors,
    };
    SessionStatsDto {
        uptime_secs: s.uptime_secs,
        downloaded_bytes: s.downloaded_bytes,
        uploaded_bytes: s.uploaded_bytes,
        peers_live: s.peers_live,
        peers_connecting: s.peers_connecting,
        peers_queued: s.peers_queued,
        peers_seen: s.peers_seen,
        peers_dead: s.peers_dead,
        peers_not_needed: s.peers_not_needed,
        tcp: conn(&s.tcp),
        utp: conn(&s.utp),
        blocked_incoming: s.blocked_incoming,
        blocked_outgoing: s.blocked_outgoing,
        dht: s.dht.as_ref().map(|d| DhtDto {
            nodes: d.nodes,
            outstanding_requests: d.outstanding_requests,
            port: d.port,
        }),
    }
}

#[derive(Deserialize)]
pub struct CreateDto {
    pub path: String,
    pub name: Option<String>,
    pub trackers: Vec<String>,
    pub private: bool,
    pub piece_length: Option<u32>,
    pub comment: Option<String>,
    pub output: String,
    pub seed: bool,
}

#[derive(Serialize)]
pub struct CreatedDto {
    info_hash: String,
    name: String,
    total_bytes: u64,
    piece_length: u32,
    pieces: u32,
    file: String,
}

impl From<Created> for CreatedDto {
    fn from(c: Created) -> Self {
        Self {
            info_hash: c.info_hash,
            name: c.name,
            total_bytes: c.total_bytes,
            piece_length: c.piece_length,
            pieces: c.pieces,
            file: c.file.display().to_string(),
        }
    }
}
