//! What the window writes down by itself, for the next start: the torrent picked, its own place, the mini window's. A new
//! window.json is flushed to the disk before it takes the place of the old one (`bolttorrent_core::store::write_atomic`),
//! and a hard disk, or any that is busy, takes tens of milliseconds for that. The window stood still for so long after
//! each click on a torrent; now a thread of its own writes, in the order asked for.
//!
//! Only for what nobody else writes: each of these reads the file as it is by then and changes its own keys alone
//! (`bolttorrent_services::update_window_json`). What a person changes in Settings is written on the spot, and a failure told.

use std::{
    sync::{
        OnceLock,
        mpsc::{Sender, channel},
    },
    time::Duration,
};

type Job = Box<dyn FnOnce() + Send>;

/// How long the program waits at its end for what is still to be written.
pub const AT_THE_END: Duration = Duration::from_secs(3);

struct Queue(Sender<Job>);

impl Queue {
    fn start() -> Queue {
        let (to, jobs) = channel::<Job>();
        let run = move || jobs.into_iter().for_each(|job| job());
        if let Err(e) = std::thread::Builder::new().name("window-json".into()).spawn(run) {
            tracing::warn!("window.json has no thread of its own: {e}");
        }
        Queue(to)
    }

    fn add(&self, job: Job) {
        // Without the thread it is done here.
        if let Err(back) = self.0.send(job) {
            (back.0)();
        }
    }

    /// Whether all that was asked for by now is done, waiting for it.
    fn finish(&self, within: Duration) -> bool {
        let (done, wait) = channel();
        self.add(Box::new(move || {
            let _ = done.send(());
        }));
        wait.recv_timeout(within).is_ok()
    }
}

static QUEUE: OnceLock<Queue> = OnceLock::new();

/// Does `job` in the thread that writes, after those asked for before.
pub fn later(job: impl FnOnce() + Send + 'static) {
    if cfg!(test) {
        // A test looks at the file at once.
        return job();
    }
    QUEUE.get_or_init(Queue::start).add(Box::new(job));
}

/// Before the program ends: waits until everything is written.
pub fn finish() {
    if let Some(queue) = QUEUE.get()
        && !queue.finish(AT_THE_END)
    {
        tracing::warn!("window.json is not written yet, and the program ends");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn what_is_asked_for_is_done_in_its_order_and_waited_for() {
        let queue = Queue::start();
        let done = Arc::new(Mutex::new(Vec::new()));
        for n in 0..20 {
            let done = done.clone();
            queue.add(Box::new(move || {
                std::thread::sleep(Duration::from_millis(20 - n));
                done.lock().unwrap().push(n);
            }));
        }
        assert!(done.lock().unwrap().len() < 20, "nobody waits for it");
        assert!(queue.finish(Duration::from_secs(20)));
        assert_eq!(*done.lock().unwrap(), (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn a_disk_that_hangs_does_not_hold_the_end_for_ever() {
        let queue = Queue::start();
        let (go, wait) = channel::<()>();
        queue.add(Box::new(move || {
            let _ = wait.recv();
        }));
        assert!(!queue.finish(Duration::from_millis(50)));
        drop(go);
        assert!(queue.finish(Duration::from_secs(20)));
    }

    #[test]
    fn without_its_thread_the_job_is_done_on_the_spot() {
        let queue = Queue(channel().0);
        let done = Arc::new(Mutex::new(false));
        let d = done.clone();
        queue.add(Box::new(move || *d.lock().unwrap() = true));
        assert!(*done.lock().unwrap());
        assert!(queue.finish(Duration::ZERO));
    }
}
