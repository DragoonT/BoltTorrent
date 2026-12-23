//! BoltTorrent (issue #51): a torrent calls back the peers that were useful to it (`peer_book`):
//! those of last time as soon as it starts, and one that drops off after a pause, whoever had
//! connected to whom and also while seeding. rqbit called back only a peer it had connected to
//! itself, only after an error and only while downloading.
//!
//! These calls go before addresses never tried and through the same door as every other
//! connection ([`TorrentStateLive::may_dial`]): the caps on peers, the bans, the lists of
//! addresses, the networks of the torrent, "seeding outgoing connections".

use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use tracing::debug;

use crate::{
    Error, Session,
    journal::PeerEnd,
    peer_book::UsefulPeer,
    peer_rules::is_lan,
};

use super::{
    TorrentStateLive,
    peer::{PEER_SOURCE_INCOMING, PEER_SOURCE_TRACKER, Peer, PeerState},
};

/// A connection that lasted this long starts the pauses anew.
const STAYED: Duration = Duration::from_millis(if cfg!(test) { 500 } else { 60_000 });

/// What becomes of a peer whose connection ended.
pub(super) enum AfterLoss {
    /// It is called back at this address.
    CalledAt(SocketAddr),
    /// It was called back often enough.
    GivenUp,
    /// It is no peer of the list: what rqbit does with every other one.
    AsOthers,
}

/// How long the connection lasted that has just ended; `None` when none was made.
pub(super) fn stay(state: &PeerState) -> Option<Duration> {
    match state {
        PeerState::Live(live) => Some(live.since.elapsed()),
        _ => None,
    }
}

impl TorrentStateLive {
    /// Where to call this peer: where we reached it, or the port it says it listens on, at the
    /// address it came from (never at another one it names: that may be anybody's).
    fn call_address(&self, session: &Session, peer: &Peer) -> Option<SocketAddr> {
        let ours = || peer.outgoing_address == Some(peer.addr) && !peer.came_by_itself();
        if peer.reached() || crate::i2p::is_i2p_addr(&peer.addr) || ours() {
            return Some(peer.addr);
        }
        let at = peer.outgoing_address.filter(|a| a.ip() == peer.addr.ip() && a.port() != 0)?;
        // Behind an adapter of its own (a VPN) the one who comes in from a local address is the
        // tunnel's end or a proxy, not the peer.
        (!session.bound_to_device() || !is_lan(at.ip())).then_some(at)
    }

    /// Whether a peer known from there may be kept. A private torrent keeps those its own
    /// trackers named and those that came by themselves, and nobody it cannot tell that of.
    fn may_keep(&self, from: u8) -> bool {
        !self.metadata.info.info().private
            || from & (PEER_SOURCE_TRACKER | PEER_SOURCE_INCOMING) != 0
    }

    /// The peer as the list keeps it, if it is one to keep.
    fn as_useful(&self, session: &Session, peer: &Peer, seed: bool) -> Option<UsefulPeer> {
        let addr = self.call_address(session, peer)?;
        let mut from = peer.sources | session.peer_sources_of(self.shared.info_hash, peer.addr);
        if peer.came_by_itself() {
            from |= PEER_SOURCE_INCOMING;
        }
        let keep = peer.moved() > 0
            && self.may_keep(from)
            && !session.is_blocked(addr.ip())
            && !self.useful.is_spoiled(addr.ip());
        let seen = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        keep.then_some(UsefulPeer { addr, seen, seed, from })
    }

    /// Writes the connected peers that were useful into the list: before a pause, and when the
    /// list is to be saved.
    pub(crate) fn note_useful_peers(&self) {
        let Some(session) = self.shared.session.upgrade() else {
            return;
        };
        let limit = session.peer_rules.remembered_peers();
        if limit == 0 {
            return;
        }
        let finished = self.is_finished_and_no_active_streams();
        let connected = self.peers.states.iter().filter_map(|e| {
            let peer = e.value();
            // Two seeds have nothing for each other.
            let live = peer.get_live().filter(|live| !(finished && live.seeder))?;
            Some((peer.moved(), self.as_useful(&session, peer, live.seeder)?))
        });
        let mut connected: Vec<(u64, UsefulPeer)> = connected.collect();
        // Those that gave and took most come last: they stay when there is no room for all.
        connected.sort_by_key(|(moved, _)| *moved);
        for (_, peer) in connected {
            self.useful.note(peer, limit);
        }
    }

    /// The torrent has just started: everyone it remembers is called now.
    pub(super) fn call_remembered(&self, session: &Session) {
        let finished = self.is_finished_and_no_active_streams();
        for peer in self.useful.begin(session.peer_rules.remembered_peers()) {
            if (finished && peer.seed)
                || !self.may_keep(peer.from)
                || session.is_blocked(peer.addr.ip())
                || !self.net_allows(session, peer.addr)
            {
                continue;
            }
            if self.peers.add_if_not_seen(peer.addr).is_some() {
                self.peers.with_peer_mut(peer.addr, "remembered", |p| p.sources |= peer.from);
                let _ = self.called_tx.send(peer.addr);
            }
        }
    }

    fn net_allows(&self, session: &Session, addr: SocketAddr) -> bool {
        !(session.ipv4_only && addr.is_ipv6())
            && session.peer_net_for(self.shared.trackers.read().iter()).allows(&addr)
    }

    /// "Seeding outgoing connections" is off and the torrent is finished: calls wait until one of
    /// the two changes.
    pub(super) fn calls_put_off(&self) -> bool {
        let session = self.shared.session.upgrade();
        session.is_none_or(|s| !s.peer_rules.seeding_outgoing())
            && self.is_finished_and_no_active_streams()
    }

    /// The addresses that will be called back, and in how long: the ones a person is told of.
    pub(super) fn waiting_for_a_call(&self) -> HashMap<SocketAddr, Duration> {
        if self.calls_put_off() {
            return HashMap::new();
        }
        let mut waiting = self.useful.waiting();
        if !waiting.is_empty() && self.is_finished_and_no_active_streams() {
            // A seed that dropped off before we had everything ourselves.
            waiting.retain(|addr, _| !self.peers.with_peer(*addr, |p| p.was_seed()).unwrap_or(false));
        }
        waiting
    }

    /// The connection to `peer` broke, or could not be made (`stayed` is `None`). Plans the next
    /// one if it is a useful peer. Called with the peer's entry held.
    pub(super) fn useful_peer_lost(
        &self,
        peer: &Peer,
        stayed: Option<Duration>,
        error: &Error,
    ) -> AfterLoss {
        let Some(session) = self.shared.session.upgrade() else {
            return AfterLoss::AsOthers;
        };
        let limit = session.peer_rules.remembered_peers();
        if limit == 0 || cfg!(feature = "_disable_reconnect_test") {
            return AfterLoss::AsOthers;
        }
        let Some(addr) = self.call_address(&session, peer) else {
            return AfterLoss::AsOthers;
        };
        match PeerEnd::of(Some(error), &|| session.is_blocked(addr.ip())) {
            // Another call would end the same way.
            PeerEnd::Banned
            | PeerEnd::BadData
            | PeerEnd::Protocol
            | PeerEnd::OtherTorrent
            | PeerEnd::Ourselves => {
                self.useful.forget(addr);
                return AfterLoss::AsOthers;
            }
            PeerEnd::NothingToShare | PeerEnd::Stopped => return AfterLoss::AsOthers,
            _ => {}
        }
        if peer.was_seed() && self.is_finished_and_no_active_streams() {
            return AfterLoss::AsOthers;
        }
        if stayed.is_some()
            && let Some(useful) = self.as_useful(&session, peer, peer.was_seed())
        {
            self.useful.note(useful, limit);
        }
        if !self.useful.knows(addr)
            || session.is_blocked(addr.ip())
            || !self.net_allows(&session, addr)
        {
            return AfterLoss::AsOthers;
        }
        if self.useful.plan(addr, stayed.is_some_and(|t| t >= STAYED)) {
            AfterLoss::CalledAt(addr)
        } else {
            debug!(%addr, "a useful peer did not come back, giving it up");
            AfterLoss::GivenUp
        }
    }

    /// The peer that came to us from `from` is known from now on by the address it is called at.
    /// Called with no entry of the table held.
    pub(super) fn known_by_call_address(&self, from: SocketAddr, at: SocketAddr) {
        use dashmap::mapref::entry::Entry;
        let Some(gone) = self.peers.drop_peer(from) else {
            return;
        };
        match self.peers.states.entry(at) {
            Entry::Occupied(mut known) => known.get_mut().take_over(gone, &self.peers),
            Entry::Vacant(free) => {
                let peer = gone.waiting_at(at);
                self.peers.stats.inc(peer.get_state());
                self.peers.session_stats.inc(peer.get_state());
                free.insert(peer);
            }
        }
    }

    /// More peers are wanted (issue #53): the useful ones that wait for their call are called
    /// now, and up to `most` others that are known and not connected are tried again, those we
    /// have been connected to first. One that did not answer is left alone for two minutes, then
    /// for longer each time ([`Peer::call_again`]), and for good after a day's worth of that.
    pub(crate) fn try_known_peers(&self, most: usize) {
        self.useful.call_out_of_turn(false);
        let finished = self.is_finished_and_no_active_streams();
        let mut idle: Vec<_> = self
            .peers
            .states
            .iter()
            .filter(|e| {
                let p = e.value();
                p.outgoing_address == Some(*e.key()) && p.may_yet_answer() && !self.useful.knows(*e.key())
            })
            .filter_map(|e| Some((e.value().worth()?, *e.key())))
            .collect();
        idle.sort_unstable_by_key(|(worth, _)| std::cmp::Reverse(*worth));
        let mut left = most;
        for (_, addr) in idle {
            if left == 0 {
                break;
            }
            let call = self.peers.with_peer_mut(addr, "try_known_peers", |p| {
                p.call_again(&self.peers, || finished)
            });
            if call.unwrap_or(false) {
                left -= 1;
                let _ = self.peer_queue_tx.send(addr);
            }
        }
    }

    /// Whether it may have more peers than it has now, by its own cap and the session's.
    pub(crate) fn has_room_for_peers(&self) -> bool {
        let session = self.shared.session.upgrade();
        self.peer_semaphore.available_permits() > 0
            && session.is_some_and(|s| {
                s.peer_semaphore.as_ref().is_none_or(|all| all.available_permits() > 0)
            })
    }

    /// A peer we would have called at `at` is connected again.
    pub(super) fn useful_peer_is_back(&self, at: SocketAddr) {
        if self.useful.unplan(at) {
            self.peers.with_peer_mut(at, "useful_peer_is_back", |p| {
                if p.is_idle() {
                    p.set_not_needed(&self.peers);
                }
            });
        }
    }

    /// Makes the calls whose time has come.
    fn call_due(&self) {
        let due = self.useful.take_due();
        if due.is_empty() {
            return;
        }
        let finished = self.is_finished_and_no_active_streams();
        // Who is here by a connection of its own making, and on which entry of the table: a peer
        // that does not say where it listens is told by its peer ID.
        let mut here = HashMap::new();
        for e in self.peers.states.iter() {
            if let Some(live) = e.value().get_live() {
                here.insert(live.peer_id, *e.key());
            }
        }
        for addr in due {
            let last_id = self.peers.with_peer(addr, |p| p.last_id()).flatten();
            let by_itself = last_id.and_then(|id| here.get(&id));
            let call = self.peers.with_peer_mut(addr, "call_due", |p| {
                if !p.is_idle() {
                    return false;
                }
                if by_itself.is_some() || (p.was_seed() && finished) {
                    p.set_not_needed(&self.peers);
                    return false;
                }
                p.set_state(PeerState::Queued, &self.peers);
                true
            });
            if let Some(entry) = by_itself {
                // It is called here the next time too.
                self.peers.with_peer_mut(*entry, "listens_at", |p| {
                    p.outgoing_address.get_or_insert(addr);
                });
            }
            // Forgotten meanwhile, to make room in the table.
            let call = call.unwrap_or_else(|| self.peers.add_if_not_seen(addr).is_some());
            if call {
                debug!(%addr, "calling back a useful peer");
                let _ = self.called_tx.send(addr);
            }
        }
    }

    pub(super) async fn task_call_back(self: Arc<Self>) -> crate::Result<()> {
        loop {
            let changed = self.useful.changed.notified();
            let next = self.useful.next_call().filter(|_| !self.calls_put_off());
            let time_comes = async {
                match next {
                    Some(at) => tokio::time::sleep_until(at.into()).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                () = time_comes => self.call_due(),
                () = changed => {}
            }
        }
    }
}
