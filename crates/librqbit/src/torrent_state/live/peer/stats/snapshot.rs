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
    /// The state of the connection behind qBittorrent's flags (all false while not connected).
    pub incoming: bool,
    pub am_interested: bool,
    pub peer_choking: bool,
    pub peer_interested: bool,
    /// We choke the peer: its requests are not served now (the upload slots' choker).
    pub am_choking: bool,
    /// Where we learned of the peer: a mask of `PEER_SOURCE_*`.
    pub sources: u8,
    /// Of the pieces we lack, the share this peer has (qBittorrent's relevance); None while its
    /// pieces are unknown.
    pub relevance: Option<f32>,
    /// The files (indices in the torrent) of the pieces we fetch from the peer now, or else of
    /// the piece it last asked us for.
    pub files: Vec<usize>,
    /// BoltTorrent (issue #51): the peer is gone and will be called back in this many seconds.
    pub reconnect_in: Option<u32>,
}

/// Of the pieces missing from `ours`, the share `theirs` has; 0 when nothing is missing.
pub fn relevance(
    ours: &bitvec::slice::BitSlice<u8, bitvec::order::Msb0>,
    theirs: &bitvec::slice::BitSlice<u8, bitvec::order::Msb0>,
) -> f32 {
    let mut missing = 0u32;
    let mut has = 0u32;
    for (i, have) in ours.iter().by_vals().enumerate() {
        if !have {
            missing += 1;
            if theirs.get(i).is_some_and(|b| *b) {
                has += 1;
            }
        }
    }
    if missing == 0 {
        0.
    } else {
        has as f32 / missing as f32
    }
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
        Self {
            incoming: live.is_some_and(|l| l.incoming),
            am_interested: live.is_some_and(|l| l.am_interested),
            peer_choking: live.is_some_and(|l| l.peer_choking),
            peer_interested: live.is_some_and(|l| l.peer_interested),
            am_choking: live.is_some_and(|l| l.am_choking),
            sources: peer.sources & !super::super::PEER_SOURCE_INCOMING,
            relevance: None,
            files: Vec::new(),
            reconnect_in: None,
            counters: peer.stats.counted().into(),
            state: state.name(),
            conn_kind: live.map(|l| l.connection_kind),
            encrypted: live.is_some_and(|l| l.encrypted),
            client_name: live.and_then(|l| l.client()),
            progress: live.and_then(|l| l.progress(total_pieces)),
        }
    }
}

/// "qBittorrent 4.6.5" from an Azureus-style peer id such as `-qB4650-`, for peers that do not
/// name themselves in the extended handshake.
pub(crate) fn client_from_peer_id(id: librqbit_core::Id20) -> Option<String> {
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
        K::BoltTorrent => "BoltTorrent".to_owned(),
        K::Other(code) => String::from_utf8_lossy(&code).into_owned(),
    };
    clean_client_name(&format!("{name} {version}"))
}

/// BoltTorrent (issue #148): a peer may send any text as its name, or any two bytes in its peer ID.
/// What would break the line it stands in, or turn the text around it, is a space here, and it has
/// an end. None: nothing is left to show.
pub(crate) fn clean_client_name(text: &str) -> Option<String> {
    const LONGEST: usize = 64;
    let unseen = |c: char| {
        c.is_control()
            || matches!(
                c,
                '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
            )
    };
    let mut name = String::new();
    let words = text.split(|c: char| c.is_whitespace() || unseen(c)).filter(|w| !w.is_empty());
    let mut left = LONGEST;
    for word in words {
        if !name.is_empty() {
            if left < 2 {
                break;
            }
            name.push(' ');
            left -= 1;
        }
        for c in word.chars().take(left) {
            name.push(c);
            left -= 1;
        }
    }
    (!name.is_empty()).then_some(name)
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
    fn relevance_counts_what_we_lack() {
        use bitvec::prelude::*;
        let ours = bitvec![u8, Msb0; 1, 0, 0, 0, 1];
        let theirs = bitvec![u8, Msb0; 1, 1, 0, 1, 0];
        // We lack three pieces, the peer has two of them.
        assert!((super::relevance(&ours, &theirs) - 2. / 3.).abs() < 1e-6);
        let all = bitvec![u8, Msb0; 1, 1, 1, 1, 1];
        assert_eq!(super::relevance(&all, &theirs), 0.);
        let none = bitvec![u8, Msb0; 0, 0, 0, 0, 0];
        assert_eq!(super::relevance(&none, &all), 1.);
    }

    #[test]
    fn a_client_name_is_one_line_of_plain_text() {
        let clean = |t: &str| super::clean_client_name(t);
        assert_eq!(clean("Evil\nClient\t\x07XXXXX").as_deref(), Some("Evil Client XXXXX"));
        assert_eq!(clean("a\u{202e}b\u{2066}c\u{200f}").as_deref(), Some("a b c"));
        assert_eq!(clean("  µTorrent  3.5.5 (Привет) ").as_deref(), Some("µTorrent 3.5.5 (Привет)"));
        assert_eq!(clean("\r\n\u{200e} \0"), None);
        // Cut at a character, and not with a space at the end.
        assert_eq!(clean(&"й".repeat(500)), Some("й".repeat(64)));
        assert_eq!(clean(&format!("{} b", "a".repeat(63))), Some("a".repeat(63)));
        assert_eq!(clean(&"ab ".repeat(100)).unwrap().chars().count(), 64);
        let mut id = [b'x'; 20];
        id[..8].copy_from_slice(b"-\n\x071234-");
        assert_eq!(
            super::client_from_peer_id(librqbit_core::Id20::new(id)).as_deref(),
            Some("1.2.3.4")
        );
    }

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
