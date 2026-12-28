//! What the program does with the disk now and what waits for it (issue #181), for the window and the
//! Web API. `engine/disk_jobs.rs` makes the list, out of what the engine works by; nothing is kept for it.

use std::{path::PathBuf, time::Instant};

/// One thing the program does, or is to do, with the disk.
#[derive(Debug, Clone, PartialEq)]
pub struct DiskJob {
    /// The same for as long as the job is there, waiting and running; no two have the same.
    pub id: String,
    pub kind: JobKind,
    pub state: JobState,
    /// The torrent. None while a .torrent is being made: there is none yet.
    pub info_hash: Option<String>,
    /// As the list shows it, or showed it. None when it is not known any more: an original that a
    /// torrent removed in an earlier run has left behind.
    pub name: Option<String>,
    /// The torrent is in the list. One that was removed has its files deleted after that.
    pub listed: bool,
    /// Where the files are (or the file or folder a .torrent is made of).
    pub folder: Option<PathBuf>,
    /// Where they go: of a move, of parts into their folder, of a .torrent that is being made.
    pub to: Option<PathBuf>,
    /// The file under way, by its path in the folder; None when it is not known.
    pub file: Option<PathBuf>,
    /// How many of the torrent's files it is about. None: all of them.
    pub files: Option<u32>,
    pub unit: JobUnit,
    /// How far it is. `total` is 0 while that is not known, or cannot be.
    pub done: u64,
    pub total: u64,
    /// Since when it runs or, of one that waits, since when it waits. None: nobody noted that.
    pub since: Option<Instant>,
    /// When something of it was last done. None: nothing yet.
    pub moved: Option<Instant>,
    /// The system does the present step in one piece and says nothing until it is over: a long time
    /// without a `moved` says nothing either.
    pub at_once: bool,
    /// The reason in words, where the engine has one (English, as all its messages).
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JobKind {
    /// Room for whole files is taken on the drive.
    Reserving,
    /// Files go to another folder.
    Moving,
    /// A move that was cut off is taken back, or brought to its end.
    MovingBack,
    /// The files of a torrent that was removed.
    Deleting,
    /// Chosen files of a torrent that stays.
    DeletingFiles,
    /// Originals of files that were copied to another drive by a move.
    DeletingOriginals,
    /// The torrent's own check, all of it or what was left of it.
    Checking,
    /// Files somebody chose.
    CheckingFiles,
    /// A folder the torrent was pointed at by hand.
    CheckingFolder,
    Renaming,
    /// Parts of files left out go into the folder for them.
    MovingParts,
    /// A .torrent is made.
    Creating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobUnit {
    Bytes,
    Files,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JobState {
    Running,
    /// Its turn comes: so many are to begin before it in the same line, itself counted (1 is the
    /// next). Checks have one line, moves of finished downloads one, a removal of many torrents one.
    Queued { place: u32 },
    /// Its turn does not come before something else happens.
    Waiting(WaitsFor),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaitsFor {
    /// A drive that is not connected.
    Drive,
    /// What the user decides about an interrupted move.
    User,
    /// Another job with the same torrent.
    OtherJob,
    /// The list is still being opened from its drive, and it would hold that up.
    ListOpening,
    /// It did not work, and is tried again by itself, at this moment when that is known. What stood in
    /// the way is most often another program that has the file open.
    NextTry(Option<Instant>),
}

/// How many there are, for a place that shows no list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JobCounts {
    pub running: u32,
    pub queued: u32,
    pub waiting: u32,
    /// Of `waiting`, those that go on only when the user does something.
    pub needs_user: u32,
}

impl JobState {
    pub fn needs_user(self) -> bool {
        matches!(self, Self::Waiting(WaitsFor::Drive | WaitsFor::User))
    }
}

impl JobCounts {
    pub fn of(states: impl Iterator<Item = JobState>) -> Self {
        let mut n = Self::default();
        for state in states {
            match state {
                JobState::Running => n.running += 1,
                JobState::Queued { .. } => n.queued += 1,
                JobState::Waiting(_) => n.waiting += 1,
            }
            n.needs_user += u32::from(state.needs_user());
        }
        n
    }
}
