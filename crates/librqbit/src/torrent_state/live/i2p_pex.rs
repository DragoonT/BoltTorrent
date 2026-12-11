//! BoltTorrent: I2P peer exchange (`i2p_pex`, libtorrent 2.1, the I2P BitTorrent spec): ut_pex
//! with 32-byte destination hashes in `added` / `dropped`, sent only over I2P connections and
//! listing only I2P peers. Like libtorrent: a full list 10 s after the handshake, then a
//! difference every minute, at most 50 peers per message; `dropped` and the flags of incoming
//! messages are ignored.

use super::*;
use crate::i2p::{I2P_PEX_MAX_PEERS, PeerNet, i2p_pex_added, i2p_pex_message, is_i2p_addr};

/// Most peers taken from one incoming message.
const MAX_TAKEN: usize = 200;

impl TorrentStateLive {
    /// Live I2P peers of the torrent but `except`.
    fn live_i2p_peers(&self, except: SocketAddr) -> HashSet<SocketAddr> {
        self.peers
            .states
            .iter()
            .filter(|e| {
                *e.key() != except
                    && is_i2p_addr(e.key())
                    && matches!(e.value().get_state(), PeerState::Live(_))
            })
            .map(|e| *e.key())
            .collect()
    }

    pub(super) async fn task_send_i2p_pex_to_peer(
        self: Arc<Self>,
        this_peer: SocketAddr,
        tx: PeerTx,
        msg_id: u8,
    ) -> anyhow::Result<()> {
        tokio::time::sleep(Duration::from_secs(10)).await;
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        let mut told: HashSet<SocketAddr> = HashSet::new();
        loop {
            interval.tick().await;
            if tx.is_closed() {
                return Ok(());
            }
            let live = self.live_i2p_peers(this_peer);
            let hash_of = |a: &SocketAddr| i2p_sam::addr::lookup(a).map(|k| (*a, k.hash));
            let added: Vec<(SocketAddr, [u8; 32])> = live
                .difference(&told)
                .filter_map(hash_of)
                .take(I2P_PEX_MAX_PEERS)
                .collect();
            let dropped: Vec<(SocketAddr, [u8; 32])> = told
                .difference(&live)
                .filter_map(hash_of)
                .take(I2P_PEX_MAX_PEERS)
                .collect();
            if added.is_empty() && dropped.is_empty() {
                continue;
            }
            let body = i2p_pex_message(
                &added.iter().map(|(_, h)| *h).collect::<Vec<_>>(),
                &dropped.iter().map(|(_, h)| *h).collect::<Vec<_>>(),
            );
            if tx.send(WriterRequest::ExtendedRaw(msg_id, body)).is_err() {
                return Ok(());
            }
            for (a, _) in &dropped {
                told.remove(a);
            }
            told.extend(added.iter().map(|(a, _)| *a));
        }
    }
}

impl PeerHandler {
    /// Which peers the torrent takes, and whether I2P PEX is on in the session.
    fn torrent_net(&self) -> (PeerNet, bool) {
        match self.state.shared.session.upgrade() {
            Some(s) => (
                s.peer_net_for(self.state.shared.trackers.read().iter()),
                s.i2p_pex(),
            ),
            None => (PeerNet::Ip, false),
        }
    }

    /// I2P PEX with this peer: an I2P connection of a public torrent that takes I2P peers.
    pub(super) fn i2p_pex_on(&self) -> bool {
        if !is_i2p_addr(&self.addr) || self.state.metadata.info.info().private {
            return false;
        }
        let (net, pex) = self.torrent_net();
        pex && net.i2p()
    }

    /// ut_pex (IP peers): not for an I2P torrent without mixed mode.
    pub(super) fn ut_pex_on(&self) -> bool {
        self.torrent_net().0.ip()
    }

    pub(super) fn on_i2p_pex(&self, msg: &bencode::BencodeValue<ByteBuf<'_>>) {
        for hash in i2p_pex_added(msg).into_iter().take(MAX_TAKEN) {
            let addr = i2p_sam::addr::remember_hash(hash);
            if addr == self.addr {
                continue;
            }
            if let Err(e) = self.state.add_peer_if_not_seen(addr) {
                debug!("I2P PEX: cannot add a peer: {e:#}");
                return;
            }
            self.state.peers.with_peer_mut(addr, "pex_source", |p| {
                p.sources |= peer::PEER_SOURCE_PEX;
            });
        }
    }
}
