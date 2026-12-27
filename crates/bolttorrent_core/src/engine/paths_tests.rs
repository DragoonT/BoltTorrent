//! Issue #100: a drive that does not answer holds up the command that asks it, and nothing else.

use std::sync::atomic::AtomicU64;

use super::*;
use crate::engine::trust::tests::{files_of, listed, listed_as, put};

/// The next question about a path in this folder is answered as late as a hard disk that sleeps does.
static ASLEEP: Mutex<Option<PathBuf>> = Mutex::new(None);
const WAKES_IN: Duration = Duration::from_millis(1500);

pub(super) fn wait_for_the_drive(path: &Path) {
    let is_asked = ASLEEP.lock().take_if(|folder| path.starts_with(folder)).is_some();
    if is_asked {
        std::thread::sleep(WAKES_IN);
    }
}

/// The longest time other tasks stood while `command` ran with the drive of `folder` asleep.
async fn longest_stop<T>(folder: &Path, command: impl Future<Output = T>) -> (Duration, T) {
    let longest = Arc::new(AtomicU64::new(0));
    let ticks = tokio::spawn({
        let longest = longest.clone();
        async move {
            let mut last = Instant::now();
            loop {
                tokio::time::sleep(Duration::from_millis(10)).await;
                let gap = u64::try_from(last.elapsed().as_millis()).unwrap();
                longest.fetch_max(gap, Ordering::SeqCst);
                last = Instant::now();
            }
        }
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    *ASLEEP.lock() = Some(folder.to_owned());
    let done = command.await;
    assert!(ASLEEP.lock().is_none(), "the drive was not asked");
    tokio::time::sleep(Duration::from_millis(50)).await;
    ticks.abort();
    (Duration::from_millis(longest.load(Ordering::SeqCst)), done)
}

/// One thread for all tasks: whatever waits on it stops the rest.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn a_sleeping_drive_stops_only_the_command_that_asks_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let engine = offline(root);
    let first = listed(&engine, root).await;
    let folder = root.join("in");
    let (stop, second) = longest_stop(&folder, listed_as(&engine, root, "Other", 1)).await;
    assert!(stop < WAKES_IN / 2, "an add stopped the others for {stop:?}");

    put(&folder.join("Other"), &files_of(1));
    engine.shared.store.lock().settings.adding.remove_mode = crate::adding::RemoveMode::Delete;
    let (stop, removed) = longest_stop(&folder, async { engine.remove(&second, true).await }).await;
    removed.unwrap();
    assert!(stop < WAKES_IN / 2, "a removal stopped the others for {stop:?}");
    assert!(!folder.join("Other").exists());
    assert!(engine.shared.seed(&first).is_ok());
}
