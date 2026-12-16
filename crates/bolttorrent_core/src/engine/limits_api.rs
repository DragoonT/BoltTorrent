//! The engine's calls for share limits, queue extras, rate-limit rules and the Quiet mode's
//! own limits (`crate::share`, `crate::speed_rules`).

use std::{future::Future, sync::Arc};

use anyhow::ensure;

use super::{Engine, Shared, seed_limit_reached, validate_ratio};
use crate::{
    share::{LimitChoice, SeedLimits, ShareAction, ShareSettings},
    speed_rules::{AltSpeed, PeerRules},
    store::{Kind, PauseReason},
};

impl Engine {
    /// The share limit action, inactive seeding time, "match all", the overall queue cap and
    /// the slow-torrent exemption.
    pub fn set_share_settings(
        &self,
        share: ShareSettings,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        self.update_settings(move |settings| {
            settings.share = share.validated()?;
            Ok(())
        })
    }

    /// Rate-limit rules, upload slots, outgoing connections of finished downloads and the
    /// request cap. The running sessions take them at once.
    pub fn set_peer_rules(
        &self,
        rules: PeerRules,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        self.update_settings(move |settings| {
            settings.rules = rules.validated()?;
            Ok(())
        })
    }

    /// The Quiet mode's upload and download limits, KiB/s; None (or 0) = as before (upload:
    /// `quiet_upload_kib` of config.toml; download: the Full mode's limit).
    pub fn set_alt_limits(
        &self,
        up_kib: Option<u32>,
        down_kib: Option<u32>,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        self.update_settings(move |settings| {
            settings.alt = AltSpeed {
                up_kib: up_kib.filter(|&k| k > 0),
                down_kib: down_kib.filter(|&k| k > 0),
            };
            Ok(())
        })
    }

    /// A torrent's share limits: each the global one, none or its own, and its action.
    /// Air takes no global limit and never a removing action.
    pub fn set_share_limits(
        &self,
        hash: &str,
        limits: SeedLimits,
    ) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
        let sh = self.shared.clone();
        let hash = hash.to_owned();
        self.on_rt(async move { sh.set_share_limits(&hash, limits).await })
    }
}

impl Shared {
    async fn set_share_limits(&self, hash: &str, limits: SeedLimits) -> anyhow::Result<()> {
        if let LimitChoice::Own(r) = limits.ratio {
            validate_ratio(Some(r))?;
        }
        let _guard = self.op_lock.lock().await;
        let metadata = self.metainfo(hash)?;
        let settings = self.store.lock().settings.clone();
        let seed = self.edit_seed(hash, |seed| {
            ensure!(
                seed.kind == Kind::Intake
                    || !matches!(
                        limits.action,
                        Some(ShareAction::Remove | ShareAction::RemoveWithFiles)
                    ),
                "Air never removes your releases. Choose to stop seeding or super seeding"
            );
            seed.set_share_limits(limits);
            if seed.pause_reason == Some(PauseReason::Ratio)
                && !seed_limit_reached(
                    seed,
                    metadata.selected_bytes(seed.only_files.as_deref()),
                    &settings,
                )
            {
                seed.set_pause_reason(None);
            }
            Ok(())
        })?;
        self.finish_action(seed.kind, self.session(seed.kind).as_ref())
            .await
    }

    /// Gives the running sessions the rules from `settings`.
    pub(super) fn apply_peer_rules(&self, settings: &crate::store::EngineSettings) {
        for kind in [Kind::Air, Kind::Intake] {
            if let Some(session) = self.session(kind) {
                session.set_peer_rules(settings.rules.for_session(kind));
            }
        }
    }

    /// The rules a new session of `kind` starts with.
    pub(super) fn session_rules(&self, kind: Kind) -> librqbit::PeerRulesConfig {
        self.store.lock().settings.rules.for_session(kind)
    }

    /// Removes the torrents whose share limit action says so, one after another, each only if
    /// it still waits stopped at its limits. One that cannot be removed now (its files are
    /// being moved, an error) stays stopped at its limits and is tried again a minute later
    /// (`share::retry_removal`), after a restart too.
    pub(super) fn start_share_removals(self: &Arc<Self>) {
        let removals = std::mem::take(&mut self.share_watch.lock().removals);
        if removals.is_empty() {
            return;
        }
        let sh = self.clone();
        tokio::spawn(async move {
            for (hash, files) in removals {
                let failed = match sh.remove_at_limit(&hash, files).await {
                    Ok(()) => false,
                    Err(e) => {
                        // Out of the list already, only its files could not go: not again.
                        let listed = sh.seed(&hash).is_ok();
                        tracing::warn!(
                            "Share limit: could not remove {hash}: {e:#}{}",
                            if listed {
                                ". Trying again in a minute"
                            } else {
                                ""
                            }
                        );
                        listed
                    }
                };
                sh.share_watch
                    .lock()
                    .removal_over(&hash, failed, std::time::Instant::now());
            }
        });
    }

    /// Settings, selection and pause ownership can change while a removal waits its turn.
    /// Revalidate under the same lock as deletion, including the exact action requested.
    pub(super) async fn remove_at_limit(&self, hash: &str, files: bool) -> anyhow::Result<()> {
        let _in_flight = self.moves_in_flight.read().await;
        let guard = self.op_lock.lock().await;
        if self.shutdown.is_cancelled() {
            return Ok(());
        }
        if let Some(session) = self.session(Kind::Intake) {
            self.collect(Kind::Intake, &session);
        }
        let Ok(seed) = self.seed(hash) else {
            return Ok(());
        };
        let limits = crate::share::resolve(&seed, &self.store.lock().settings);
        let requested = if files {
            ShareAction::RemoveWithFiles
        } else {
            ShareAction::Remove
        };
        let bytes = super::selected_seed_bytes(&seed, &self.metadata.lock());
        if seed.kind == Kind::Intake
            && seed.pause_reason == Some(PauseReason::Ratio)
            && seed.finished_unix.is_some()
            && limits.action == requested
            && crate::share::reached(&seed, bytes, &limits).is_some()
        {
            let deletion = self.remove_locked(hash, files, false).await?;
            drop(guard);
            self.delete_content(deletion).await?;
        }
        Ok(())
    }
}
