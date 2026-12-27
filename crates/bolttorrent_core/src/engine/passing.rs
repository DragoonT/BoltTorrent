//! A download that stopped for a reason that passes by itself (issue #121): a program held its file for more than
//! a minute, or its share was away. It is started again every few minutes, as "Resume" does it, until it goes on.
//! What went wrong is told once, not at every try.

use super::*;

const EVERY: Duration = Duration::from_secs(300);

#[derive(Default)]
pub(super) struct Passing(Mutex<HashMap<String, Trouble>>);

struct Trouble {
    next: Instant,
    told: Vec<String>,
}

impl Passing {
    /// `seed` stopped with `error`, told as `text`. Whether the journal is to say so.
    pub(super) fn stopped(&self, seed: &Seed, error: &anyhow::Error, text: &str) -> bool {
        use std::io::ErrorKind as K;
        let mut all = self.0.lock();
        let kind = |e: &(dyn std::error::Error + 'static)| e.downcast_ref::<std::io::Error>().map(std::io::Error::kind);
        let needs_somebody = [K::StorageFull, K::QuotaExceeded, K::PermissionDenied].map(Some);
        if error.chain().any(|e| needs_somebody.contains(&kind(e))) {
            all.remove(&seed.info_hash);
            return true;
        }
        let next = Instant::now() + EVERY;
        if seed.kind == Kind::Intake && librqbit::passes_by_itself(error) {
            all.entry(seed.info_hash.clone()).or_insert_with(|| Trouble { next, told: Vec::new() });
        }
        let Some(trouble) = all.get_mut(&seed.info_hash) else { return true };
        trouble.next = next;
        let text = whichever_piece(text);
        let is_new = !trouble.told.contains(&text);
        if is_new {
            trouble.told.push(text);
        }
        is_new
    }

    /// It downloads again, or somebody took it in hand.
    pub(super) fn over(&self, hash: &str) {
        self.0.lock().remove(hash);
    }

    fn is_on(&self, hash: &str) -> bool {
        self.0.lock().contains_key(hash)
    }

    fn due(&self) -> Vec<String> {
        let now = Instant::now();
        let mut all = self.0.lock();
        let due = all.iter_mut().filter(|(_, t)| t.next <= now);
        due.map(|(hash, trouble)| {
            trouble.next = now + EVERY;
            hash.clone()
        })
        .collect()
    }

    #[cfg(test)]
    fn make_due(&self) {
        for trouble in self.0.lock().values_mut() {
            trouble.next = Instant::now();
        }
    }
}

/// `text` without the number of the piece that was read: the next try stumbles over another one.
fn whichever_piece(text: &str) -> String {
    const PIECE: &str = "piece=";
    let Some(at) = text.find(PIECE).map(|at| at + PIECE.len()) else { return text.to_owned() };
    let rest = text[at..].trim_start_matches(|c: char| c.is_ascii_digit());
    format!("{}{rest}", &text[..at])
}

impl Shared {
    /// Starts those again whose time has come. Whether their drives are there is asked before `op_lock` is
    /// taken: a share that is away answers after half a minute. Each drive is asked once, for all that are on it.
    pub(super) fn try_stopped(self: &Arc<Self>) {
        let due = self.passing.due();
        if due.is_empty() {
            return;
        }
        let mut on_drives: HashMap<PathBuf, Vec<(String, PathBuf)>> = HashMap::new();
        for hash in due {
            match self.seed(&hash) {
                Ok(seed) => {
                    let of_drive = on_drives.entry(crate::disk::volume_root(&seed.folder)).or_default();
                    of_drive.push((hash, seed.folder));
                }
                Err(_) => self.passing.over(&hash),
            }
        }
        for (drive, mut downloads) in on_drives {
            let sh = self.clone();
            tokio::spawn(async move {
                let look = tokio::task::spawn_blocking(move || {
                    let there = crate::disk::volume_is_there(&drive);
                    downloads.retain(|(_, folder)| there && crate::disk::ensure_reachable(&folder.join("file")).is_ok());
                    downloads
                });
                for (hash, _) in look.await.unwrap_or_default() {
                    sh.try_stopped_one(&hash).await;
                }
            });
        }
    }

    async fn try_stopped_one(&self, hash: &str) {
        let _guard = self.my_turn().await;
        let Ok(seed) = self.seed(hash) else { return };
        if self.shutdown.is_cancelled() || !self.passing.is_on(hash) || !self.errored().contains(hash) {
            return;
        }
        if seed.paused {
            self.passing.over(hash);
            return;
        }
        let Some(session) = self.collected(Kind::Intake) else { return };
        if self.ensure_not_moving(hash).is_err() {
            return;
        }
        tracing::info!("\"{}\": trying again by itself", seed.shown_name());
        self.try_again(&session, &seed).await;
        if let Err(e) = self.finish_action(Kind::Intake).await {
            tracing::warn!("{e:#}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::check_queue::tests::{listed_real, noise, session_with_slots, tick};

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_download_stopped_in_passing_is_started_again_by_itself() {
        let dir = tempfile::tempdir().unwrap();
        let engine = offline_in(dir.path());
        let sh = engine.shared.clone();
        let sessions = Sessions {
            air: None,
            intake: Some(session_with_slots(dir.path(), "session-intake", 1).await),
        };
        sh.view.lock().sessions = sessions.clone();
        let made = vec![("a.bin", noise(1, 65536))];
        let seed = listed_real(&engine, dir.path(), "Held", &made, 1).await;
        let held = || anyhow::Error::from(std::io::Error::from(std::io::ErrorKind::TimedOut));
        let events = || engine.events().iter().filter(|e| e.kind == EventKind::TorrentError).count();
        let stands = || sh.seed_errors.lock().contains_key(&seed.info_hash);
        for _ in 0..2 {
            sh.seed_errors.lock().clear();
            sh.record_fault(&seed, held());
        }
        assert_eq!((events(), stands()), (1, true), "told once");
        for piece in [3, 14] {
            let unread = || held().context(format!("error checking piece={piece}"));
            sh.seed_errors.lock().clear();
            sh.record_fault(&seed, unread());
        }
        assert_eq!(events(), 2, "of another piece it is the same trouble");
        sh.try_stopped();
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(stands(), "not before its time");
        sh.passing.make_due();
        sh.try_stopped();
        for _ in 0..500 {
            tokio::time::sleep(Duration::from_millis(10)).await;
            let _guard = sh.op_lock.lock().await;
            tick(&engine, &sessions).await;
            if torrent_handle(sessions.get(Kind::Intake), &seed.info_hash).is_some_and(|h| h.live().is_some()) {
                break;
            }
        }
        assert!(!stands() && torrent_handle(sessions.get(Kind::Intake), &seed.info_hash).unwrap().live().is_some());

        // A full disk waits for somebody.
        sh.passing.over(&seed.info_hash);
        sh.record_fault(&seed, std::io::Error::from(std::io::ErrorKind::StorageFull).into());
        assert!(!sh.passing.is_on(&seed.info_hash));
        sessions.intake.unwrap().stop().await;
    }
}
