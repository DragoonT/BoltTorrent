//! BoltTorrent (issue #110): a file's data to the disk, in any folder a Mac can write to.
//!
//! On a Mac `File::sync_all` and `sync_data` are both `fcntl(F_FULLFSYNC)`, which also orders the drive to empty its
//! cache. The file systems of a drive know that order, and so does NFS. A share of another computer may not: Apple's
//! SMB answers ENOTSUP when the server does not offer it, its WebDAV ENOTTY. Nothing was flushed then, and Rust's
//! standard library leaves it at the error. The `fsync` that such a folder does know sends the data to the server,
//! and more cannot be asked of it. Everywhere else these are the standard library's calls and nothing more.

use std::{fs::File, io};

pub fn sync_all(file: &File) -> io::Result<()> {
    let done = file.sync_all();
    #[cfg(target_os = "macos")]
    if is_unknown_there(&done) {
        return plain_fsync(file);
    }
    done
}

pub fn sync_data(file: &File) -> io::Result<()> {
    let done = file.sync_data();
    #[cfg(target_os = "macos")]
    if is_unknown_there(&done) {
        return plain_fsync(file);
    }
    done
}

pub async fn sync_all_async(file: &tokio::fs::File) -> io::Result<()> {
    let done = file.sync_all().await;
    #[cfg(target_os = "macos")]
    if is_unknown_there(&done) {
        return plain_fsync_async(file).await;
    }
    done
}

pub async fn sync_data_async(file: &tokio::fs::File) -> io::Result<()> {
    let done = file.sync_data().await;
    #[cfg(target_os = "macos")]
    if is_unknown_there(&done) {
        return plain_fsync_async(file).await;
    }
    done
}

/// Whether the file system does not know `F_FULLFSYNC`. The numbers are the Mac's.
///
/// Go takes ENOTSUP (golang/go#64215), SQLite and libuv any error. Not any here: a full disk or a lost server must stay
/// an error, and `fsync` need not tell of it a second time. Not EINVAL either: Apple's SMB says that of a file the
/// server has taken away.
#[cfg(any(target_os = "macos", test))]
fn is_unknown_there(done: &io::Result<()>) -> bool {
    const ENOTTY: i32 = 25;
    const ENOTSUP: i32 = 45;
    const EOPNOTSUPP: i32 = 102;
    let error = done.as_ref().err().and_then(io::Error::raw_os_error);
    matches!(error, Some(ENOTTY | ENOTSUP | EOPNOTSUPP))
}

#[cfg(target_os = "macos")]
fn plain_fsync(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd as _;
    loop {
        // SAFETY: the File owns the live descriptor.
        if unsafe { libc::fsync(file.as_raw_fd()) } == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

#[cfg(target_os = "macos")]
async fn plain_fsync_async(file: &tokio::fs::File) -> io::Result<()> {
    let file = file.try_clone().await?.into_std().await;
    tokio::task::spawn_blocking(move || plain_fsync(&file)).await?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_file_system_that_does_not_know_the_order_gets_the_plain_one() {
        for unknown in [25, 45, 102] {
            assert!(is_unknown_there(&Err(io::Error::from_raw_os_error(unknown))), "{unknown}");
        }
        // Interrupted, input/output error, bad descriptor, invalid, no space, read only, timed out, stale.
        for real in [4, 5, 9, 22, 28, 30, 60, 70] {
            assert!(!is_unknown_there(&Err(io::Error::from_raw_os_error(real))), "{real}");
        }
        assert!(!is_unknown_there(&Err(io::Error::other("no number"))));
        assert!(!is_unknown_there(&Ok(())));
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn a_file_on_a_mac_goes_through_either_way() {
        assert_eq!((libc::ENOTTY, libc::ENOTSUP, libc::EOPNOTSUPP), (25, 45, 102));
        let path = std::env::temp_dir().join(format!("bolttorrent-sync-{}", std::process::id()));
        std::fs::write(&path, b"data").unwrap();
        let file = File::options().write(true).open(&path).unwrap();
        sync_all(&file).unwrap();
        sync_data(&file).unwrap();
        plain_fsync(&file).unwrap();
        let file = tokio::fs::File::from_std(file);
        sync_all_async(&file).await.unwrap();
        sync_data_async(&file).await.unwrap();
        plain_fsync_async(&file).await.unwrap();
        std::fs::remove_file(&path).unwrap();
        // No file system stands behind a pipe: the error of the plain order comes through.
        let (_read, write) = std::io::pipe().unwrap();
        let pipe = File::from(std::os::fd::OwnedFd::from(write));
        assert!(plain_fsync(&pipe).is_err());
    }
}
