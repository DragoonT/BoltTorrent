//! BoltTorrent: choking of the peers of one live torrent, for upload slots
//! ([`crate::peer_rules`]). rqbit unchokes every peer as soon as it connects; with upload slots
//! the session's choker ([`crate::choker`]) decides who gets data.

use std::{net::SocketAddr, sync::atomic::Ordering};

use peer_binary_protocol::Message;
use tracing::trace;

use crate::{peer_connection::WriterRequest, type_aliases::PeerHandle};

use super::TorrentStateLive;

/// A live peer as the choker sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChokeCandidate {
    pub addr: SocketAddr,
    /// It sent "interested" (and no "not interested" since).
    pub interested: bool,
    /// It has every piece: it never needs data from us.
    pub seeder: bool,
    /// We choke it.
    pub choked: bool,
    /// Bytes we sent it and it sent us, since it connected.
    pub uploaded: u64,
    pub fetched: u64,
}

impl TorrentStateLive {
    pub(crate) fn choke_candidates(&self) -> Vec<ChokeCandidate> {
        self.peers
            .states
            .iter()
            .filter_map(|e| {
                let live = e.value().get_live()?;
                let counters = &e.value().stats.counters;
                Some(ChokeCandidate {
                    addr: *e.key(),
                    interested: live.interested_msg,
                    seeder: live.seeder,
                    choked: live.am_choking,
                    uploaded: counters.uploaded_bytes.load(Ordering::Relaxed),
                    fetched: counters.fetched_bytes.load(Ordering::Relaxed),
                })
            })
            .collect()
    }

    /// Chokes or unchokes `addr`; sends the message only when that changes.
    pub(crate) fn set_peer_choked(&self, addr: PeerHandle, choked: bool) {
        let tx = self
            .peers
            .with_live_mut(addr, "set_peer_choked", |live| {
                if live.am_choking == choked {
                    return None;
                }
                live.am_choking = choked;
                Some(live.tx.clone())
            })
            .flatten();
        if let Some(tx) = tx {
            trace!(?addr, choked, "choker");
            let _ = tx.send(WriterRequest::Message(if choked {
                Message::Choke
            } else {
                Message::Unchoke
            }));
        }
    }

    /// We choke `addr`: its requests are not served.
    pub(crate) fn is_peer_choked(&self, addr: PeerHandle) -> bool {
        self.peers
            .with_live(addr, |live| live.am_choking)
            .unwrap_or(false)
    }

    /// A peer said "interested" or "not interested".
    pub(crate) fn on_peer_interest(&self, addr: PeerHandle, interested: bool) {
        let changed = self
            .peers
            .with_live_mut(addr, "on_peer_interest", |live| {
                std::mem::replace(&mut live.interested_msg, interested) != interested
            })
            .unwrap_or(false);
        if changed
            && interested
            && let Some(session) = self.shared.session.upgrade()
            && session.peer_rules.slots_limited()
        {
            session.peer_rules.wake_choker.notify_one();
        }
    }
}
