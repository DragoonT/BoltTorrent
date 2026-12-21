//! A starting Intake session and its list (issues #11, #12): which downloads are not in the
//! session yet. Their rows say "Waiting to load", not "Waiting for network": the network is up,
//! and nothing of them is lost.

use super::*;

/// The downloads of the Intake session that are not in it yet.
#[derive(Default)]
pub(super) struct IntakeLoad {
    /// Changes with each start and stop of the session: what was begun for another session
    /// stops.
    pub(super) generation: u64,
    /// Not in the session yet, by info hash.
    pub(super) pending: HashSet<String>,
}

impl Shared {
    /// The downloads that are not loaded into the Intake session yet.
    pub(super) fn unloaded(&self) -> HashSet<String> {
        let load = self.intake_load.lock();
        if load.pending.is_empty() {
            return HashSet::new();
        }
        load.pending.clone()
    }

    /// It went into the session (or tried to, and has its error), or left the list: it waits
    /// no more.
    pub(super) fn loaded(&self, hash: &str) {
        self.intake_load.lock().pending.remove(hash);
    }

    /// A new Intake session takes these downloads; what a session before it was given is over.
    pub(super) fn begin_load(&self, hashes: HashSet<String>) -> u64 {
        let mut load = self.intake_load.lock();
        load.generation += 1;
        load.pending = hashes;
        load.generation
    }

    /// The Intake session stops: nothing waits for it, and a load of it still under way stops.
    pub(super) fn end_load(&self) {
        let mut load = self.intake_load.lock();
        load.generation += 1;
        load.pending.clear();
    }
}

/// How a download that is not loaded yet shows in the list: held by the user or at its limits as
/// it was, otherwise waiting for its turn (a place in the queue is given after it is loaded).
pub(super) fn unloaded_state(seed: &Seed) -> SeedState {
    match seed.pause_reason {
        Some(PauseReason::Manual | PauseReason::DiskGuard | PauseReason::Session) => {
            SeedState::Paused
        }
        Some(PauseReason::Ratio) => SeedState::Done,
        Some(PauseReason::Queue) | None => SeedState::LoadWaiting,
    }
}
