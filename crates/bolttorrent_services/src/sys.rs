//! Shell, power and data-folder locking helpers of the system.

use std::path::{Path, PathBuf};

/// The nearest folder of `path` that exists (the path itself when it does).
pub fn existing(path: &Path) -> Option<PathBuf> {
    let mut p = Some(path);
    while let Some(cur) = p {
        if cur.exists() {
            return Some(cur.to_path_buf());
        }
        p = cur.parent();
    }
    None
}

/// What `reveal` opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// What it was asked for.
    Itself,
    /// That is not there: this, the nearest above it that is.
    Above(PathBuf),
}

/// Opens the file manager on the folder, or with the file selected. Waits for the drive.
pub fn reveal(path: &Path) -> std::io::Result<Shown> {
    let (target, shown) = target_of(path)?;
    show(&target)?;
    Ok(shown)
}

/// What there is to open for `path`: itself, or the nearest above it (issue #162).
fn target_of(path: &Path) -> std::io::Result<(PathBuf, Shown)> {
    let Some(target) = existing(path) else {
        return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "Folder not found"));
    };
    let shown = if target == path { Shown::Itself } else { Shown::Above(target.clone()) };
    Ok((target, shown))
}

/// The drive a folder is on (or would be): its size and what is left. Waits for the drive.
pub fn disk_room(path: &Path) -> Option<bolttorrent_core::disk::DiskRoom> {
    bolttorrent_core::disk::disk_room(&existing(path)?)
}

#[cfg(windows)]
mod imp {
    use std::{os::windows::process::CommandExt, path::Path, process::Command};

    use windows_sys::Win32::{
        Foundation::{
            CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE,
        },
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{Power::SetSuspendState, Threading::CreateMutexW},
    };

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn free_space(path: &Path) -> Option<u64> {
        let dir = super::existing(path)?;
        let w = wide(&dir.to_string_lossy());
        let mut free: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                w.as_ptr(),
                &mut free,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        (ok != 0).then_some(free)
    }

    /// A way to show something in a file manager.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Way {
        /// The folder, in the file manager the user has for folders.
        Folder,
        /// The file, selected in its folder.
        Select,
        /// Either of them, in Explorer.
        Explorer,
    }

    /// Opens the user's file manager on the folder, or with the file selected (issue #164).
    pub(super) fn show(target: &Path) -> std::io::Result<()> {
        show_by(target, |way| match way {
            Way::Folder => open_folder(target),
            Way::Select => select(target),
            Way::Explorer => explorer(target),
        })
    }

    /// Only a folder is ever opened: opened, a file would start.
    fn show_by(target: &Path, mut go: impl FnMut(Way) -> std::io::Result<()>) -> std::io::Result<()> {
        go(if target.is_dir() { Way::Folder } else { Way::Select }).or_else(|e| {
            tracing::info!("{} goes to Explorer: {e}", target.display());
            go(Way::Explorer)
        })
    }

    /// The folder as the shell is told of it: with a `\` at its end, or "D:\One" could be taken for
    /// a "D:\One.exe" beside it.
    fn as_folder(folder: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt as _;
        let mut name: Vec<u16> = folder.as_os_str().encode_wide().collect();
        if !matches!(name.last(), Some(&c) if c == u16::from(b'\\') || c == u16::from(b'/')) {
            name.push(b'\\'.into());
        }
        name.push(0);
        name
    }

    /// COM on this thread for as long as it lives: what the shell calls may need it.
    struct Com(bool);

    impl Com {
        fn start() -> Self {
            use windows_sys::Win32::System::Com::{
                COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx,
            };
            let flags = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
            Self(unsafe { CoInitializeEx(std::ptr::null(), flags) } >= 0)
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            if self.0 {
                unsafe { windows_sys::Win32::System::Com::CoUninitialize() };
            }
        }
    }

    /// With the verb the user's file manager has made the first for folders, not always "open".
    fn open_folder(folder: &Path) -> std::io::Result<()> {
        use windows_sys::Win32::UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        };
        let _com = Com::start();
        let file = as_folder(folder);
        let mut what = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            // The thread may end at once, and Explorer is asked before anybody is told of a failure.
            fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpFile: file.as_ptr(),
            nShow: SW_SHOWNORMAL,
            ..Default::default()
        };
        if unsafe { ShellExecuteExW(&mut what) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    fn select(file: &Path) -> std::io::Result<()> {
        use std::os::windows::ffi::OsStrExt as _;
        use windows_sys::Win32::UI::Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems};
        let _com = Com::start();
        let name: Vec<u16> = file.as_os_str().encode_wide().chain([0]).collect();
        unsafe {
            let item = ILCreateFromPathW(name.as_ptr());
            if item.is_null() {
                return Err(std::io::Error::other("Windows does not find it"));
            }
            let r = SHOpenFolderAndSelectItems(item, 0, std::ptr::null(), 0);
            ILFree(item);
            if r < 0 { Err(std::io::Error::from_raw_os_error(r)) } else { Ok(()) }
        }
    }

    fn explorer(target: &Path) -> std::io::Result<()> {
        let mut cmd = Command::new("explorer.exe");
        if target.is_dir() {
            cmd.arg(target);
        } else {
            cmd.raw_arg(format!("/select,\"{}\"", target.display()));
        }
        cmd.spawn().map(|_| ())
    }

    /// Opens the Recycle Bin.
    pub fn open_bin() -> std::io::Result<()> {
        Command::new("explorer.exe").arg("shell:RecycleBinFolder").spawn().map(|_| ())
    }

    /// Opens a file with the program Windows associates with it (a playlist in the user's player).
    pub fn shell_open(path: &Path) -> std::io::Result<()> {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let (verb, file) = (wide("open"), wide(&path.to_string_lossy()));
        let r = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        // per the docs, a value above 32 means success
        if r as isize > 32 {
            Ok(())
        } else {
            Err(std::io::Error::other(format!("Error code {}", r as isize)))
        }
    }

    /// Sleep, not hibernate: the first argument is "hibernate".
    pub fn sleep() -> bool {
        unsafe { SetSuspendState(false, false, false) }
    }

    pub fn shutdown() -> std::io::Result<()> {
        Command::new("shutdown.exe")
            .args(["/s", "/t", "0"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
    }

    /// Windows is signing out, restarting or shutting down: nothing new should be started.
    pub fn windows_is_closing() -> bool {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};
        unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
    }

    pub struct InstanceLock(HANDLE);
    // SAFETY: the lock is that the handle is there; nobody waits on it, and any thread may close it.
    unsafe impl Send for InstanceLock {}

    impl Drop for InstanceLock {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    pub fn instance_key(prefix: &str, key: &str) -> String {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in key.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        format!("{prefix}-{h:016x}")
    }

    /// Acquires a named Windows local mutex (`Local\<name>`). Returns `None` if already held, also
    /// by a BoltTorrent that runs as administrator and does not let this one open its lock.
    pub fn claim_lock(name: &str) -> anyhow::Result<Option<InstanceLock>> {
        let wide_name = wide(&format!("Local\\{name}"));
        let (handle, status) = unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, wide_name.as_ptr());
            (handle, GetLastError())
        };
        if handle.is_null() && status == ERROR_ACCESS_DENIED {
            return Ok(None);
        }
        if handle.is_null() {
            return Err(std::io::Error::from_raw_os_error(status as i32).into());
        }
        let lock = InstanceLock(handle);
        Ok((status != ERROR_ALREADY_EXISTS).then_some(lock))
    }

    /// The file `path` for this process alone; None: another one has it. It goes away with the
    /// handle, also when the process is killed.
    pub fn lock_file(path: &Path) -> std::io::Result<Option<std::fs::File>> {
        use std::os::windows::fs::OpenOptionsExt as _;
        use windows_sys::Win32::{
            Foundation::{ERROR_SHARING_VIOLATION, GENERIC_WRITE},
            Storage::FileSystem::{DELETE, FILE_FLAG_DELETE_ON_CLOSE},
        };
        let file = std::fs::File::options()
            .access_mode(GENERIC_WRITE | DELETE)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
            .open(path);
        match file {
            Ok(f) => Ok(Some(f)),
            Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// The choice alone: nothing is opened here.
    #[cfg(test)]
    mod show_tests {
        use super::*;

        fn ways(target: &Path, works: bool) -> Vec<Way> {
            let mut asked = Vec::new();
            let done = show_by(target, |way| {
                asked.push(way);
                if works { Ok(()) } else { Err(std::io::Error::other("no")) }
            });
            assert_eq!(done.is_ok(), works);
            asked
        }

        #[test]
        fn a_folder_goes_to_the_users_file_manager_and_a_file_is_only_selected() {
            let dir = tempfile::tempdir().unwrap();
            // A folder may be named like a program, and a program is a file like any other.
            let folder = dir.path().join("Game.exe");
            let program = dir.path().join("setup.exe");
            std::fs::create_dir(&folder).unwrap();
            std::fs::write(&program, b"MZ").unwrap();
            assert_eq!(ways(&folder, true), [Way::Folder]);
            assert_eq!(ways(&program, true), [Way::Select]);
            assert_eq!(ways(&dir.path().join("gone.exe"), true), [Way::Select]);
            assert_eq!(ways(&folder, false), [Way::Folder, Way::Explorer]);
            assert_eq!(ways(&program, false), [Way::Select, Way::Explorer]);
        }

        #[test]
        fn a_folder_is_never_taken_for_the_program_beside_it() {
            let told = |p: &str| String::from_utf16(&as_folder(p.as_ref())).unwrap();
            assert_eq!(told(r"D:\One"), "D:\\One\\\0");
            assert_eq!(told(r"D:\"), "D:\\\0");
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::{
        fs::File,
        io,
        os::{fd::AsRawFd as _, unix::fs::MetadataExt as _},
        path::{Path, PathBuf},
    };
    #[cfg(target_os = "macos")]
    use std::process::{Command, Stdio};

    #[cfg(target_os = "linux")]
    use crate::linux;
    #[cfg(target_os = "linux")]
    pub use linux::{open::open_bin, session::is_ending as windows_is_closing};

    pub fn free_space(path: &Path) -> Option<u64> {
        bolttorrent_core::disk::free_room(&super::existing(path)?)
    }

    /// Runs one of the system's small tools and waits for it: it only hands a request over.
    #[cfg(target_os = "macos")]
    fn tell(tool: &str, args: &[&std::ffi::OsStr]) -> io::Result<()> {
        let out = Command::new(tool).args(args).stdin(Stdio::null()).output()?;
        if out.status.success() {
            return Ok(());
        }
        let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(io::Error::other(why))
    }

    /// Opens Finder on the folder, or with the file selected.
    #[cfg(target_os = "macos")]
    pub(super) fn show(target: &Path) -> io::Result<()> {
        if target.is_dir() && target.extension().is_none_or(|e| e != "app") {
            tell("/usr/bin/open", &[target.as_os_str()])
        } else {
            tell("/usr/bin/open", &["-R".as_ref(), target.as_os_str()])
        }
    }

    /// Opens the Trash.
    #[cfg(target_os = "macos")]
    pub fn open_bin() -> io::Result<()> {
        let home = std::env::home_dir()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Folder not found"))?;
        tell("/usr/bin/open", &[home.join(".Trash").as_os_str()])
    }

    #[cfg(target_os = "linux")]
    pub(super) use linux::open::reveal as show;

    /// Opens a file with the app macOS associates with it (a playlist in the user's player).
    #[cfg(target_os = "macos")]
    pub fn shell_open(path: &Path) -> io::Result<()> {
        tell("/usr/bin/open", &[path.as_os_str()])
    }

    /// Opens a file with the program the desktop associates with it.
    #[cfg(target_os = "linux")]
    pub fn shell_open(path: &Path) -> io::Result<()> {
        linux::open::open(path.as_os_str())
    }

    #[cfg(target_os = "macos")]
    pub fn sleep() -> bool {
        tell("/usr/bin/pmset", &["sleepnow".as_ref()]).is_ok()
    }

    #[cfg(target_os = "linux")]
    pub fn sleep() -> bool {
        linux::power::sleep().inspect_err(|e| tracing::warn!("{e:#}")).is_ok()
    }

    /// macOS asks the user once whether BoltTorrent may control System Events.
    #[cfg(target_os = "macos")]
    pub fn shutdown() -> io::Result<()> {
        let script = "tell application \"System Events\" to shut down";
        tell("/usr/bin/osascript", &["-e".as_ref(), script.as_ref()])
    }

    #[cfg(target_os = "linux")]
    pub fn shutdown() -> io::Result<()> {
        linux::power::shut_down().map_err(|e| io::Error::other(format!("{e:#}")))
    }

    /// macOS quits the programs first, and says nothing of why.
    #[cfg(target_os = "macos")]
    pub fn windows_is_closing() -> bool {
        false
    }

    /// Set once, before anything is locked (`run_dir_or`).
    static RUN_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

    /// The locks and sockets of this process go into `dir` when their usual folder is not there and
    /// cannot be made: the user of a service or a container often has no home.
    pub fn run_dir_or(dir: &Path) {
        if RUN_DIR.get().is_none() && !is_writable(&run_dir()) {
            let _ = RUN_DIR.set(dir.join("run"));
        }
    }

    /// Made if it is not there yet.
    fn is_writable(dir: &Path) -> bool {
        use std::os::unix::ffi::OsStrExt as _;
        let Ok(path) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else {
            return false;
        };
        // SAFETY: the path ends with a 0.
        dir.is_absolute()
            && std::fs::create_dir_all(dir).is_ok()
            && unsafe { libc::access(path.as_ptr(), libc::W_OK | libc::X_OK) } == 0
    }

    /// The folder for locks and sockets of running copies.
    /// On Linux, prefers an absolute `$XDG_RUNTIME_DIR/bolttorrent` when available.
    pub fn run_dir() -> PathBuf {
        if let Some(own) = RUN_DIR.get() {
            return own.clone();
        }
        #[cfg(target_os = "linux")]
        if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            // In Flatpak each start has a folder of its own there; this one they share.
            return match bolttorrent_core::flatpak::id() {
                Some(id) => runtime.join("app").join(id),
                None => runtime.join("bolttorrent"),
            };
        }
        bolttorrent_core::Config::default_dir().join("run")
    }

    /// `dir` is a folder, no link to one, and this user's.
    pub fn own_folder(dir: &Path) -> bool {
        use std::os::unix::fs::MetadataExt as _;
        // SAFETY: asks for a number and cannot fail.
        let me = unsafe { libc::geteuid() };
        dir.symlink_metadata().is_ok_and(|m| m.is_dir() && m.uid() == me)
    }

    /// A file locked for as long as this lives; the system lets go of it when the process ends.
    pub struct InstanceLock {
        file: File,
        path: PathBuf,
    }

    impl Drop for InstanceLock {
        fn drop(&mut self) {
            // While it is still locked: whoever takes the lock next looks whether the file is
            // still the one at this path (`claim_lock`).
            if same_file(&self.file, &self.path) {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }

    fn same_file(file: &File, path: &Path) -> bool {
        let (Ok(a), Ok(b)) = (file.metadata(), std::fs::metadata(path)) else {
            return false;
        };
        (a.dev(), a.ino()) == (b.dev(), b.ino())
    }

    pub fn instance_key(prefix: &str, key: &str) -> String {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in key.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        format!("{prefix}-{h:016x}")
    }

    /// Takes the lock of this name. None: another process (or another part of this one) has it.
    pub fn claim_lock(name: &str) -> anyhow::Result<Option<InstanceLock>> {
        let dir = run_dir();
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{name}.lock"));
        loop {
            let file = File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&path)?;
            // SAFETY: the File owns the live descriptor.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                let e = io::Error::last_os_error();
                if e.kind() == io::ErrorKind::WouldBlock {
                    return Ok(None);
                }
                return Err(e.into());
            }
            // The one before may have removed the file between our two steps.
            if same_file(&file, &path) {
                return Ok(Some(InstanceLock { file, path }));
            }
        }
    }

    /// The file `path` for this process alone; None: another one has it. The file stays, the
    /// system lets go of the lock when the process ends.
    pub fn lock_file(path: &Path) -> io::Result<Option<File>> {
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        // SAFETY: the File owns the live descriptor.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(file));
        }
        let e = io::Error::last_os_error();
        if e.kind() == io::ErrorKind::WouldBlock {
            return Ok(None);
        }
        Err(e)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn a_lock_is_held_by_one_and_leaves_nothing() {
            let name = super::instance_key("test", &format!("lock-{}", std::process::id()));
            let file = super::run_dir().join(format!("{name}.lock"));
            let held = super::claim_lock(&name).unwrap().expect("free");
            assert!(super::claim_lock(&name).unwrap().is_none());
            assert!(file.exists());
            drop(held);
            assert!(!file.exists());
            assert!(super::claim_lock(&name).unwrap().is_some(), "free again");
        }

        #[test]
        fn a_folder_nobody_can_make_is_not_for_locks() {
            let dir = tempfile::tempdir().unwrap();
            assert!(super::is_writable(&dir.path().join("made/now")));
            // What a user without a home gets, and what lies on a disk that cannot be written.
            assert!(!super::is_writable("bolttorrent-data/run".as_ref()));
            assert!(!super::is_writable("/proc/run".as_ref()));
        }

        #[test]
        fn there_is_room_to_tell_of() {
            let free = super::free_space(&std::env::temp_dir().join("not/there")).unwrap();
            assert!(free > 1 << 20);
        }
    }
}

use imp::show;
pub use imp::*;

/// A data folder taken by this process (`take_folder`), until this is dropped.
pub struct FolderLock {
    _name: InstanceLock,
    _file: Option<std::fs::File>,
}

/// The data folder for this process alone, or None when another BoltTorrent still has it after
/// `wait` (one that has just closed lets go of it a moment later). Two locks: the name every
/// window has used since the first one, which only the user's own session sees, and a file in the
/// folder, which also holds against a server started before anybody signed in, by another user or
/// in a container that has the folder as a volume.
pub fn take_folder(dir: &Path, wait: std::time::Duration) -> Option<FolderLock> {
    let until = std::time::Instant::now() + wait;
    let name = instance_key("bolttorrent", &dir.to_string_lossy());
    let file = dir.join("bolttorrent.lock");
    let (mut named, mut filed) = (None, None);
    loop {
        if named.is_none() {
            named = claim_lock(&name).ok().flatten();
        }
        if named.is_some() && filed.is_none() {
            filed = match lock_file(&file) {
                Ok(f) => f.map(Some),
                Err(e) => {
                    // A disk without such locks must not keep BoltTorrent from starting.
                    tracing::warn!("Could not lock {}: {e}", file.display());
                    Some(None)
                }
            };
        }
        if let (Some(_), Some(_)) = (&named, &filed) {
            break;
        }
        if std::time::Instant::now() >= until {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Some(FolderLock {
        _name: named?,
        _file: filed?,
    })
}

#[cfg(test)]
mod folder_tests {
    use std::time::Duration;

    use super::*;

    /// Issue #162: what is not there is told of, never passed over in silence. Nothing is opened here.
    #[test]
    fn a_folder_that_is_gone_is_told_from_one_that_is_there() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.mkv");
        std::fs::write(&file, b"x").unwrap();
        for there in [dir.path(), &file] {
            assert_eq!(target_of(there).unwrap(), (there.to_path_buf(), Shown::Itself));
        }
        let above = dir.path().to_path_buf();
        for gone in ["one", "one/two"] {
            let got = target_of(&dir.path().join(gone)).unwrap();
            assert_eq!(got, (above.clone(), Shown::Above(above.clone())));
        }
        assert!(target_of("not there at all".as_ref()).is_err());
    }

    #[test]
    fn a_data_folder_belongs_to_one_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let held = take_folder(dir.path(), Duration::ZERO).expect("free");
        assert!(take_folder(dir.path(), Duration::ZERO).is_none(), "taken");
        // the file alone holds too, as against another session, where the name is not seen
        let file = dir.path().join("bolttorrent.lock");
        assert!(lock_file(&file).unwrap().is_none(), "the file is taken");
        drop(held);
        let other = lock_file(&file).unwrap().expect("free again");
        assert!(take_folder(dir.path(), Duration::ZERO).is_none(), "the file is another's");
        drop(other);
        assert!(take_folder(dir.path(), Duration::from_secs(5)).is_some());
    }

    /// A list on a disk that is gone or read-only is told of by the engine, not here.
    #[test]
    fn a_folder_that_cannot_be_locked_does_not_stop_the_start() {
        let dir = tempfile::tempdir().unwrap();
        assert!(take_folder(&dir.path().join("not/there"), Duration::ZERO).is_some());
    }
}

#[cfg(all(test, windows))]
mod tests {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        Security::{
            ACL, ACL_REVISION, InitializeAcl, InitializeSecurityDescriptor, SECURITY_ATTRIBUTES,
            SECURITY_DESCRIPTOR, SetSecurityDescriptorDacl,
        },
        System::Threading::CreateMutexW,
    };

    /// A BoltTorrent that runs as administrator holds a lock this one may not even open.
    #[test]
    fn a_lock_that_may_not_be_opened_is_held_by_another() {
        let key = format!("denied-{}", std::process::id());
        let name = super::instance_key("bolttorrent", &key);
        let wide: Vec<u16> = format!("Local\\{name}\0").encode_utf16().collect();
        unsafe {
            let mut acl: ACL = std::mem::zeroed();
            let mut sd: SECURITY_DESCRIPTOR = std::mem::zeroed();
            let sd_ptr = (&raw mut sd).cast();
            // an access list with nobody on it
            assert_ne!(InitializeAcl(&mut acl, size_of::<ACL>() as u32, ACL_REVISION), 0);
            assert_ne!(InitializeSecurityDescriptor(sd_ptr, 1), 0);
            assert_ne!(SetSecurityDescriptorDacl(sd_ptr, 1, &acl, 0), 0);
            let attributes = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd_ptr,
                bInheritHandle: 0,
            };
            let held = CreateMutexW(&attributes, 0, wide.as_ptr());
            assert!(!held.is_null());
            assert!(matches!(super::claim_lock(&name), Ok(None)));
            CloseHandle(held);
        }
        assert!(super::claim_lock(&name).unwrap().is_some(), "free again");
    }
}
