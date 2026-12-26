//! The picture of a window in a piece of memory that two programs share (macOS and Linux). It is named by the process that
//! gives it, only its user can open it, and nothing of it reaches the disk.

use std::ffi::{CString, c_int};

use super::Seen;

/// A piece of shared memory with the picture of the BoltTorrent `pid`.
fn memory(pid: u32) -> CString {
    CString::new(format!("/bolttorrent-look-{pid}")).expect("no zero in it")
}

/// How wide and high, and how many places the system draws over.
const HEAD: usize = 3;

/// Shared memory in this process's own.
pub struct Mapped(pub *mut libc::c_void, usize);

impl Drop for Mapped {
    fn drop(&mut self) {
        // SAFETY: what `mmap` gave, once.
        unsafe { libc::munmap(self.0, self.1) };
    }
}

impl Mapped {
    pub fn of(fd: c_int, size: usize, how: c_int) -> Option<Self> {
        // SAFETY: a new piece wherever there is room; the answer is looked at.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), size, how, libc::MAP_SHARED, fd, 0) };
        (at != libc::MAP_FAILED).then_some(Mapped(at, size))
    }
}

pub fn put(seen: &Seen) -> bool {
    let name = memory(std::process::id());
    let head: Vec<u32> = [seen.w as u32, seen.h as u32, seen.over.len() as u32]
        .into_iter()
        .chain(seen.over.iter().flatten().map(|v| *v as u32))
        .collect();
    let size = head.len() * 4 + seen.px.len();
    // SAFETY: the names end with zeros, the piece is as big as what is copied into it, and only this process has it until then.
    unsafe {
        libc::shm_unlink(name.as_ptr());
        let fd = libc::shm_open(name.as_ptr(), libc::O_CREAT | libc::O_EXCL | libc::O_RDWR, 0o600);
        if fd < 0 {
            return false;
        }
        let there = libc::ftruncate(fd, size as libc::off_t) == 0;
        let to = there.then(|| Mapped::of(fd, size, libc::PROT_READ | libc::PROT_WRITE)).flatten();
        libc::close(fd);
        let Some(to) = to else {
            forget();
            return false;
        };
        std::ptr::copy_nonoverlapping(head.as_ptr().cast::<u8>(), to.0.cast(), head.len() * 4);
        std::ptr::copy_nonoverlapping(seen.px.as_ptr(), to.0.cast::<u8>().add(head.len() * 4), seen.px.len());
    }
    true
}

/// Nobody takes the picture any more.
pub fn forget() {
    // SAFETY: a name that ends with a zero.
    unsafe { libc::shm_unlink(memory(std::process::id()).as_ptr()) };
}

pub fn take(pid: u32) -> Option<Seen> {
    let name = memory(pid);
    // SAFETY: the piece is read no farther than the system says it is long, and copied before it is given back.
    let all = unsafe {
        let fd = libc::shm_open(name.as_ptr(), libc::O_RDONLY, 0);
        if fd < 0 {
            return None;
        }
        libc::shm_unlink(name.as_ptr());
        let mut of: libc::stat = std::mem::zeroed();
        let size = if libc::fstat(fd, &mut of) == 0 { of.st_size as usize } else { 0 };
        let from = (size > 0).then(|| Mapped::of(fd, size, libc::PROT_READ)).flatten();
        libc::close(fd);
        let from = from?;
        std::slice::from_raw_parts(from.0.cast::<u8>(), size).to_vec()
    };
    let number = |i: usize| Some(u32::from_ne_bytes(all.get(i * 4..i * 4 + 4)?.try_into().ok()?) as usize);
    let (w, h, over) = (number(0)?, number(1)?, number(2)?.min(16));
    let places: Option<Vec<usize>> = (0..over * 4).map(|i| number(HEAD + i)).collect();
    let from = (HEAD + over * 4) * 4;
    // The system gives whole pages: more than was written.
    let px = all.get(from..from.checked_add(w.checked_mul(h)?.checked_mul(4)?)?)?.to_vec();
    Some(Seen { px, w, h, over: places?.as_chunks::<4>().0.to_vec() })
}
