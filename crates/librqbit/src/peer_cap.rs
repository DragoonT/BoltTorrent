//! BoltTorrent (issue #69): how many peers all torrents of a session may be connected to together.
//!
//! The cap is changed while the session runs. Room above the old one is free at once. When it goes
//! down, the places that are free go at once and those that peers still have are owed: each is
//! struck off when its connection closes, so no new connection is made until the peers fit.

use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// "No cap": more places than there can be connections.
const NO_CAP: usize = Semaphore::MAX_PERMITS;

struct State {
    cap: usize,
    /// Places the cap has no longer, still held by peers.
    owed: usize,
}

pub(crate) struct PeerCap {
    places: Arc<Semaphore>,
    state: Mutex<State>,
}

/// The place of one connected peer.
pub(crate) struct PeerPlace {
    permit: Option<OwnedSemaphorePermit>,
    of: Arc<PeerCap>,
}

impl PeerCap {
    pub fn new(cap: Option<usize>) -> Arc<Self> {
        let cap = cap.unwrap_or(NO_CAP).min(NO_CAP);
        Arc::new(Self {
            places: Arc::new(Semaphore::new(cap)),
            state: Mutex::new(State { cap, owed: 0 }),
        })
    }

    /// The new cap, None for none. Returns how many peers there are too many now.
    pub fn set(&self, cap: Option<usize>) -> usize {
        let cap = cap.unwrap_or(NO_CAP).min(NO_CAP);
        let mut s = self.state.lock();
        if cap >= s.cap {
            let more = cap - s.cap;
            let forgiven = more.min(s.owed);
            s.owed -= forgiven;
            self.places.add_permits(more - forgiven);
        } else {
            let fewer = s.cap - cap;
            s.owed += fewer - self.places.forget_permits(fewer);
        }
        s.cap = cap;
        s.owed
    }

    /// A place, if there is one now.
    pub fn try_take(self: &Arc<Self>) -> Option<PeerPlace> {
        let permit = self.places.clone().try_acquire_owned().ok()?;
        Some(PeerPlace { permit: Some(permit), of: self.clone() })
    }

    /// Waits for a place.
    pub async fn take(self: &Arc<Self>) -> Option<PeerPlace> {
        let permit = self.places.clone().acquire_owned().await.ok()?;
        Some(PeerPlace { permit: Some(permit), of: self.clone() })
    }

    pub fn has_room(&self) -> bool {
        self.places.available_permits() > 0
    }
}

impl Drop for PeerPlace {
    fn drop(&mut self) {
        let Some(permit) = self.permit.take() else { return };
        let mut s = self.of.state.lock();
        if s.owed > 0 {
            s.owed -= 1;
            permit.forget();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cap_goes_up_at_once_and_down_as_peers_leave() {
        let cap = PeerCap::new(Some(3));
        let mut held: Vec<_> = (0..3).map(|_| cap.try_take().unwrap()).collect();
        assert!(cap.try_take().is_none() && !cap.has_room());

        assert_eq!(cap.set(Some(4)), 0);
        held.push(cap.try_take().unwrap());
        assert!(cap.try_take().is_none());

        // Down to 2 with 4 connected: two leave before anybody else gets a place.
        assert_eq!(cap.set(Some(2)), 2);
        held.pop();
        assert!(cap.try_take().is_none());
        held.pop();
        assert!(cap.try_take().is_none(), "the two that stay fill it");
        held.pop();
        assert!(cap.has_room());
        held.push(cap.try_take().unwrap());
        assert!(cap.try_take().is_none());
    }

    #[test]
    fn what_is_owed_is_forgiven_when_the_cap_goes_up_again() {
        let cap = PeerCap::new(None);
        let held: Vec<_> = (0..5).map(|_| cap.try_take().unwrap()).collect();
        assert_eq!(cap.set(Some(1)), 4);
        assert_eq!(cap.set(Some(3)), 2);
        assert!(!cap.has_room());
        assert_eq!(cap.set(None), 0);
        assert!(cap.has_room());
        drop(held);
        assert_eq!(cap.places.available_permits(), NO_CAP);
        assert_eq!(cap.set(Some(7)), 0);
        assert_eq!(cap.places.available_permits(), 7);
    }

    #[tokio::test]
    async fn who_waits_for_a_place_gets_it_when_the_cap_goes_up() {
        let cap = PeerCap::new(Some(1));
        let first = cap.try_take().unwrap();
        let waits = tokio::spawn({
            let cap = cap.clone();
            async move { cap.take().await.is_some() }
        });
        tokio::task::yield_now().await;
        assert!(!waits.is_finished());
        cap.set(Some(2));
        assert!(waits.await.unwrap());
        drop(first);
    }
}
