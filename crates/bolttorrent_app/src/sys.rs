//! The few Windows calls the window needs.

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

#[cfg(windows)]
mod imp {
    use std::{os::windows::process::CommandExt, path::Path, process::Command};

    use windows_sys::Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{Power::SetSuspendState, Threading::CreateMutexW},
        UI::WindowsAndMessaging::{
            MB_ICONERROR, MB_OK, MessageBoxW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOSIZE,
            SWP_NOZORDER, SetWindowPos, ShowWindow,
        },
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

    /// Opens Explorer on the folder, or with the file selected.
    pub fn reveal(path: &Path) -> std::io::Result<()> {
        let Some(target) = super::existing(path) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Folder not found",
            ));
        };
        let mut cmd = Command::new("explorer.exe");
        if target.is_file() {
            cmd.raw_arg(format!("/select,\"{}\"", target.display()));
        } else {
            cmd.arg(&target);
        }
        cmd.spawn().map(|_| ())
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

    /// False when another BoltTorrent (old or new window) already uses the same data folder.
    pub fn single_instance(key: &str) -> bool {
        // the same name the first BoltTorrent window uses, so the two never run on one list
        let mut h: u64 = 0xcbf29ce484222325;
        for b in key.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        let name = wide(&format!("Local\\bolttorrent-{h:016x}"));
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            // The handle stays open until the process ends: that is the lock.
            let _ = handle;
            GetLastError() != ERROR_ALREADY_EXISTS
        }
    }

    pub fn fatal(text: &str) {
        let (t, c) = (wide(text), wide("BoltTorrent"));
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                t.as_ptr(),
                c.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }

    /// Moves a window far outside every screen (where Windows parks minimized windows) and
    /// shows it there without making it active: background checks must not appear or take focus.
    pub fn show_offscreen(hwnd: *mut std::ffi::c_void) {
        unsafe {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                -32000,
                -32000,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::Path;
    pub fn free_space(_path: &Path) -> Option<u64> {
        None
    }
    pub fn reveal(_path: &Path) -> std::io::Result<()> {
        Ok(())
    }
    pub fn sleep() -> bool {
        false
    }
    pub fn shell_open(_path: &Path) -> std::io::Result<()> {
        Ok(())
    }
    pub fn shutdown() -> std::io::Result<()> {
        Ok(())
    }
    pub fn single_instance(_key: &str) -> bool {
        true
    }
    pub fn fatal(text: &str) {
        eprintln!("{text}");
    }
    pub fn show_offscreen(_hwnd: *mut std::ffi::c_void) {}
}

pub use imp::*;
