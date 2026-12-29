//! The room for a whole file, taken on its drive a portion at a time (issue #176), so that it can be told
//! how far it is and be stopped.
//!
//! * macOS: APFS gives the room at once, and writes zeros over all of a file's length at its first
//!   flush. Every read, write and change of length of the file waits for that: 2.7 s for 5 GB
//!   on a disk image on an SSD, and it grows with the length and with the slowness of the drive. So each portion gets its length and is flushed
//!   before the next one: the same zeros, written where they can be counted.
//! * Linux: `fallocate` marks the room as empty and writes nothing there on most drives, on some it does. The
//!   length comes at the end; what is taken past it stays when it is stopped.
//! * Windows takes the room with the length, at once.
//!
//! In portions the room lies on the drive in as many pieces as taken at once (measured on APFS): a portion
//! is put behind the one before it.

use super::*;

#[cfg(target_os = "macos")]
const PORTION: u64 = 64 << 20;
#[cfg(target_os = "linux")]
const PORTION: u64 = 256 << 20;

/// A slow drive for a test: under this folder a portion is so many bytes and takes so long.
#[cfg(test)]
#[derive(Clone)]
pub(crate) struct SlowDrive {
    pub under: PathBuf,
    pub portion: u64,
    pub takes: Duration,
}

#[cfg(test)]
pub(crate) static SLOW_DRIVES: Mutex<Vec<SlowDrive>> = Mutex::new(Vec::new());

/// The files whose room was to go back.
#[cfg(test)]
pub(crate) static ROOM_BACK: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

#[cfg(test)]
fn slow_drive(path: &Path) -> Option<SlowDrive> {
    SLOW_DRIVES.lock().iter().find(|d| path.starts_with(&d.under)).cloned()
}

/// How much of the file at `path` is taken at once. None: all of it.
pub(super) fn portion_of(path: &Path) -> Option<u64> {
    #[cfg(test)]
    if let Some(drive) = slow_drive(path) {
        return Some(drive.portion);
    }
    let _ = path;
    #[cfg(windows)]
    return None;
    #[cfg(unix)]
    Some(PORTION)
}

/// Takes the room for the next portion of the file at `path`, open as `file`, and says how many bytes from
/// its start have theirs then; `length`: all. `at`: what the last call said, 0 at first. Nobody may write to
/// the file meanwhile: its length is changed.
pub(super) fn next_portion(path: &Path, file: &File, at: u64, length: u64) -> std::io::Result<u64> {
    #[cfg(test)]
    if let Some(drive) = slow_drive(path) {
        std::thread::sleep(drive.takes);
        let to = (file.metadata()?.len().max(at) + drive.portion).min(length);
        file.set_len(to)?;
        return Ok(to);
    }
    let _ = path;
    #[cfg(not(target_os = "linux"))]
    let _ = at;
    #[cfg(windows)]
    {
        set_len_with_room(file, length)?;
        Ok(length)
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::{fd::AsRawFd as _, unix::fs::MetadataExt as _};
        let meta = file.metadata()?;
        let (len, has) = (meta.len(), meta.blocks() * 512);
        // SAFETY: all zeros is a valid statfs, and the File owns the live descriptor.
        let mut drive: libc::statfs = unsafe { std::mem::zeroed() };
        let known = unsafe { libc::fstatfs(file.as_raw_fd(), &raw mut drive) } == 0;
        let free = drive.f_bavail.saturating_mul(u64::from(drive.f_bsize));
        let to = (len + PORTION).min(length);
        let want = if known && length.saturating_sub(has) > free {
            // Too little, as far as is known. The system may clear some for it, and says at once if not.
            length.saturating_sub(has)
        } else if to == length {
            // With what the parts nobody wrote need.
            length.saturating_sub(has)
        } else {
            to.saturating_sub(has.max(len))
        };
        take_room(file, want)?;
        if len < to {
            file.set_len(to)?;
        }
        Ok(to)
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::{fd::AsRawFd as _, unix::fs::MetadataExt as _};
        if at == 0 {
            ensure_room(file, length.saturating_sub(file.metadata()?.blocks() * 512))?;
        }
        let to = (at + PORTION).min(length);
        let big = |n: u64| {
            libc::off_t::try_from(n).map_err(|_| std::io::Error::from(std::io::ErrorKind::FileTooLarge))
        };
        let (from, much) = (big(at)?, big(to - at)?);
        // SAFETY: the File owns the live descriptor.
        while unsafe { libc::fallocate(file.as_raw_fd(), libc::FALLOC_FL_KEEP_SIZE, from, much) } != 0 {
            let e = std::io::Error::last_os_error();
            match e.raw_os_error() {
                Some(libc::EINTR) => {}
                Some(libc::ENOSPC | libc::EDQUOT) => return Err(e),
                // A drive that knows only the other way, or none.
                _ => {
                    set_len_with_room(file, length)?;
                    return Ok(length);
                }
            }
        }
        if to == length {
            file.set_len(length)?;
        }
        Ok(to)
    }
}

/// After a portion: what the system would do later, for all of the file at once, is done now.
pub(super) fn settle_portion(file: &File) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    return send_to_drive(file);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = file;
        Ok(())
    }
}

/// The drive was full before all of it had room, or nobody wants it any more: what was taken for nothing goes back. `length`: what the file
/// had at first. `alone`: nobody has written to it since; else only what lies after its end goes.
pub(super) fn give_back(file: &File, length: u64, alone: bool) {
    let given = || {
        let now = file.metadata()?.len();
        if alone && now > length {
            return file.set_len(length);
        }
        // To the same length some drives do nothing.
        #[cfg(target_os = "linux")]
        file.set_len(now + 1)?;
        #[cfg(unix)]
        file.set_len(now)?;
        std::io::Result::Ok(())
    };
    if let Err(e) = given() {
        tracing::warn!("The room taken for a file could not be given back: {e}");
    }
}
