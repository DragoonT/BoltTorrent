//! What the disk is doing (issue #181): a line in the status bar of both looks while it is busy or a job
//! waits for the user, the list a click on it opens, and a torrent's place in the queue for its row.
//!
//! In `disk/`: `now` (the jobs as the window has them, and the asking for them), `words` (the line, the kinds,
//! what stands; no window), `view` (the line's probe and the list). The engine's side is
//! `bolttorrent_core::disk_jobs`.

mod now;
#[cfg(test)]
mod tests;
mod view;
mod words;

pub use now::DiskWatch;
#[cfg(test)]
pub use now::{DiskNow, Job};
pub use view::{DiskView, press_line, probe};
pub use words::{Line, line};
