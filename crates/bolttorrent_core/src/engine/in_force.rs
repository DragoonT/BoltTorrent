//! How a change of the settings or of a limit is saved and given to what runs (issue #195). There are two ways:
//!
//! * **at once** (`settings_at_once`, and what `limits_api.rs` does with the limits of torrents): numbers alone, a speed, a
//!   share limit, a rule for peers. `op_lock` is not waited for, which an add on a busy disk holds for half a minute. When
//!   the command answers, the number is saved, in force and in the snapshot. What follows from it for the queue comes with
//!   the next look (`tick`), a second later at most, or once the lock is free;
//! * **in its turn** (`settings_in_turn`): what files, names, folders or the sessions themselves go by. Whoever holds
//!   `op_lock` reads those more than once and relies on them to stay as they are.
//!
//! Who holds `op_lock` may therefore see any number of the first kind change under its hands: it reads one where it
//! decides by it, under the lock of the list, and decides nothing by a copy from before.
//!
//! What runs gets the value the list has **now**, never the one a command brought (`bring_into_force`): whoever comes last
//! gives the last value, in whatever order the commands got there. A change that could not be saved is taken back the
//! same way (`edit_settings`). A session just put in place, or a torrent just added to one, was made from an older look at
//! the settings: whoever puts it there gives it what holds now once more.

use super::*;

impl Engine {
    /// `Shared::settings_at_once` for a command of the user.
    pub(super) fn settings_at_once<F>(&self, update: F) -> Answer<()>
    where
        F: FnOnce(&mut EngineSettings) -> anyhow::Result<()> + Send + 'static,
    {
        self.run(|sh| async move { sh.settings_at_once(update).await })
    }

    /// `Shared::settings_in_turn` for a command of the user.
    pub(super) fn settings_in_turn<F>(&self, update: F) -> Answer<()>
    where
        F: FnOnce(&mut EngineSettings) -> anyhow::Result<()> + Send + 'static,
    {
        self.run(|sh| async move { sh.settings_in_turn(update).await.map(drop) })
    }
}

impl Shared {
    /// Changes numbers of the settings without waiting for `op_lock`: only what this module's comment calls "at once".
    pub(super) async fn settings_at_once(
        &self,
        update: impl FnOnce(&mut EngineSettings) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let (before, after) = self.change_settings(update).await?;
        self.publish();
        if decide_who_runs(&before) != decide_who_runs(&after) {
            self.settle_if_free(Kind::Intake).await;
        }
        Ok(())
    }

    /// Changes settings when no other command is under way. Returns them as they were.
    pub(super) async fn settings_in_turn(
        &self,
        update: impl FnOnce(&mut EngineSettings) -> anyhow::Result<()>,
    ) -> anyhow::Result<EngineSettings> {
        let _guard = self.op_lock.lock().await;
        let (before, after) = self.change_settings(update).await?;
        if before.behaviour.read_cache() != after.behaviour.read_cache() {
            self.read_cache.configure(after.behaviour.read_cache());
        }
        self.finish_action(Kind::Intake).await?;
        Ok(before)
    }

    async fn change_settings(
        &self,
        update: impl FnOnce(&mut EngineSettings) -> anyhow::Result<()>,
    ) -> anyhow::Result<(EngineSettings, EngineSettings)> {
        let (before, after) = self.edit_settings(update).await?;
        self.bring_into_force();
        if before.share.rotation != after.share.rotation {
            self.rotation_changed();
        }
        Ok((before, after))
    }

    /// The queue goes by the new numbers now when nobody is at work. Else the next look does it (`tick`): what holds
    /// `op_lock` may go on for long. Call without `op_lock`, once the numbers are saved and shown.
    pub(super) async fn settle_if_free(&self, kind: Kind) {
        if let Ok(_guard) = self.op_lock.try_lock()
            && let Err(e) = self.finish_action(kind).await
        {
            // The change itself is on the disk.
            tracing::warn!("{e:#}");
        }
    }

    /// Gives the sessions in place the numbers the settings have now. Whoever changes one of them calls it afterwards, and
    /// whoever puts a session in place.
    pub(super) fn bring_into_force(&self) {
        // From the look at the settings to the last session: the one who looked last gives last.
        let _one = self.in_force.lock();
        let settings = self.store.lock().settings.clone();
        let sessions = self.view.lock().sessions.clone();
        self.upload_limiter.set_upload_bps(options::upload_limit(&self.cfg, &settings));
        for kind in [Kind::Air, Kind::Intake] {
            let Some(session) = sessions.get(kind) else { continue };
            session.set_peer_rules(settings.rules.for_session(kind));
            session.set_max_connected_peers(settings.peer_limit_global.map(|n| n as usize));
        }
        if let Some(session) = &sessions.intake {
            session.ratelimits.set_download_bps(kib_to_bps(crate::speed_rules::download_kib(&settings)));
            session.set_pex(settings.pex());
            // Air's files have rules of their own (`apply_behaviour`).
            session.set_trust_after_sample(settings.behaviour.is_sample_enough());
        }
    }

    /// Gives the torrents of `session` that `which` names the speed limits and the peer limit the list has for them now
    /// (their own, else their category's). Whoever changes one of them calls it afterwards, and whoever adds a torrent to a
    /// session.
    pub(super) fn bring_limits_into_force(&self, session: &Arc<Session>, which: impl Fn(&Seed) -> bool) {
        let _one = self.in_force.lock();
        let limits: Vec<_> = {
            let store = self.store.lock();
            let these = store.seeds.iter().filter(|s| which(s));
            these.map(|s| (s.info_hash.clone(), torrent_limits(s, &store.settings), s.peer_limit)).collect()
        };
        for (hash, speeds, peers) in limits {
            if let Some(handle) = torrent_handle(Some(session), &hash) {
                handle.set_ratelimits(speeds);
                let peers = peers.map(|n| n as usize);
                if handle.peer_limit() != peers {
                    handle.set_peer_limit(peers);
                }
            }
        }
    }
}

/// The numbers that say which finished torrents seed on and how many run at once.
fn decide_who_runs(s: &EngineSettings) -> impl PartialEq + '_ {
    (&s.share, s.default_ratio_limit, s.default_seed_time_mins, s.max_active_downloads, s.max_active_seeds)
}

#[cfg(test)]
#[path = "in_force_tests.rs"]
mod tests;
