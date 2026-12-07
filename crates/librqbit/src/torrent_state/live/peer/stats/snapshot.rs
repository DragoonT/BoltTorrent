use std::{collections::HashMap, sync::atomic::Ordering};

use serde::{Deserialize, Serialize};

use crate::{
    stream_connect::ConnectionKind,
    torrent_state::live::peer::{Peer, PeerState},
};

#[derive(Serialize, Deserialize)]
pub struct PeerCounters {
    pub incoming_connections: u32,
    pub fetched_bytes: u64,
    pub uploaded_bytes: u64,
    pub total_time_connecting_ms: u64,
    pub connection_attempts: u32,
    pub connections: u32,
    pub errors: u32,
    pub fetched_chunks: u32,
    pub downloaded_and_checked_pieces: u32,
    pub total_piece_download_ms: u64,
    pub times_stolen_from_me: u32,
    pub times_i_stole: u32,
    /// Connections whose payload was RC4-encrypted (MSE).
    #[serde(default)]
    pub encrypted_connections: u32,
}

#[derive(Serialize)]
pub struct PeerStats {
    pub counters: PeerCounters,
    pub state: &'static str,
    pub conn_kind: Option<ConnectionKind>,
    /// The live connection is RC4-encrypted (MSE).
    pub encrypted: bool,
    pub client_name: Option<String>,
    /// Share of all pieces held by this peer, when known.
    pub progress: Option<f32>,
}

impl From<&super::atomic::PeerCountersAtomic> for PeerCounters {
    fn from(counters: &super::atomic::PeerCountersAtomic) -> Self {
        Self {
            incoming_connections: counters.incoming_connections.load(Ordering::Relaxed),
            fetched_bytes: counters.fetched_bytes.load(Ordering::Relaxed),
            uploaded_bytes: counters.uploaded_bytes.load(Ordering::Relaxed),
            total_time_connecting_ms: counters.total_time_connecting_ms.load(Ordering::Relaxed),
            connection_attempts: counters
                .outgoing_connection_attempts
                .load(Ordering::Relaxed),
            connections: counters.outgoing_connections.load(Ordering::Relaxed),
            errors: counters.errors.load(Ordering::Relaxed),
            fetched_chunks: counters.fetched_chunks.load(Ordering::Relaxed),
            downloaded_and_checked_pieces: counters
                .downloaded_and_checked_pieces
                .load(Ordering::Relaxed),
            total_piece_download_ms: counters.total_piece_download_ms.load(Ordering::Relaxed),
            times_i_stole: counters.times_i_stole.load(Ordering::Relaxed),
            times_stolen_from_me: counters.times_stolen_from_me.load(Ordering::Relaxed),
            encrypted_connections: counters.encrypted_connections.load(Ordering::Relaxed),
        }
    }
}

impl PeerStats {
    pub(crate) fn from_peer(peer: &Peer, total_pieces: usize) -> Self {
        let state = peer.get_state();
        let live = peer.get_live();
        let progress = if total_pieces == 0 {
            None
        } else {
            live.and_then(|l| l.pieces_have(total_pieces))
                .map(|pieces_have| pieces_have as f32 / total_pieces as f32)
        };
        Self {
            counters: peer.stats.counters.as_ref().into(),
            state: state.name(),
            conn_kind: live.map(|l| l.connection_kind),
            encrypted: live.is_some_and(|l| l.encrypted),
            client_name: live.and_then(|l| {
                l.client_name
                    .clone()
                    .or_else(|| client_from_peer_id(l.peer_id))
            }),
            progress,
        }
    }
}

/// "qBittorrent 4.6.5" from an Azureus-style peer id such as `-qB4650-`, for peers that do not
/// name themselves in the extended handshake.
fn client_from_peer_id(id: librqbit_core::Id20) -> Option<String> {
    use librqbit_core::peer_id::{AzureusStyleKind as K, PeerId, try_decode_peer_id};
    let PeerId::AzureusStyle(style) = try_decode_peer_id(id)?;
    let [a, b, c, d] = style.version;
    let version = if d == 0 {
        format!("{a}.{b}.{c}")
    } else {
        format!("{a}.{b}.{c}.{d}")
    };
    let name = match style.kind {
        K::Deluge => "Deluge".to_owned(),
        K::LibTorrent => "libtorrent".to_owned(),
        K::Transmission => "Transmission".to_owned(),
        K::QBittorrent => "qBittorrent".to_owned(),
        K::UTorrent => "µTorrent".to_owned(),
        K::RQBit => "rqbit".to_owned(),
        K::Other(code) => String::from_utf8_lossy(&code).into_owned(),
    };
    Some(format!("{name} {version}"))
}

#[derive(Serialize)]
pub struct PeerStatsSnapshot {
    pub peers: HashMap<String, PeerStats>,
}

#[derive(Clone, Copy, Default, Deserialize)]
pub enum PeerStatsFilterState {
    #[serde(rename = "all")]
    All,
    #[default]
    #[serde(rename = "live")]
    Live,
}

impl PeerStatsFilterState {
    pub(crate) fn matches(&self, s: &PeerState) -> bool {
        matches!((self, s), (Self::All, _) | (Self::Live, PeerState::Live(_)))
    }
}

#[derive(Default, Deserialize)]
pub struct PeerStatsFilter {
    #[serde(default)]
    pub state: PeerStatsFilterState,
}

#[cfg(test)]
mod tests {
    #[test]
    fn client_name_from_azureus_peer_id() {
        let mut id = [b'x'; 20];
        id[..8].copy_from_slice(b"-qB4650-");
        assert_eq!(
            super::client_from_peer_id(librqbit_core::Id20::new(id)).as_deref(),
            Some("qBittorrent 4.6.5")
        );
        assert_eq!(
            super::client_from_peer_id(librqbit_core::Id20::new([b'x'; 20])),
            None
        );
    }
}
