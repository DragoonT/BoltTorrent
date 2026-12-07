//! The data added with rqbit's features: full peers, session stats, created torrents.

use bolttorrent_core::{Created, PeerDetail};
pub use bolttorrent_services::wire::{SessionStatsDto, stats};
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
