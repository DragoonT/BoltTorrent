//! The signs on a Mac: Darwin notifications (`notify(3)`), whose names keep a number for as long as anybody has them open, as
//! the named events of Windows do. The names carry the user's id, and macOS lets nobody else use those. One sign more than on
//! Windows: only a program itself may take a picture of its window without asking the user, so the next one asks the one that
//! stands for it, and gets it in a piece of shared memory.

use std::{
    ffi::{CString, c_char, c_int},
    sync::OnceLock,
    time::{Duration, Instant},
};

use super::Seen;

unsafe extern "C" {
    fn notify_register_check(name: *const c_char, token: *mut c_int) -> u32;
    fn notify_register_file_descriptor(name: *const c_char, fd: *mut c_int, flags: c_int, token: *mut c_int) -> u32;
    fn notify_set_state(token: c_int, state: u64) -> u32;
    fn notify_get_state(token: c_int, state: *mut u64) -> u32;
    fn notify_post(name: *const c_char) -> u32;
    fn notify_cancel(token: c_int) -> u32;
}

#[derive(Clone, Copy)]
enum Sign {
    MakeWay,
    LetGo,
    TakenOver,
    /// The next one asks for a picture of the window.
    Look,
    /// The picture is there, or there is none.
    Looked,
}

/// What a name keeps. 0: nobody knows it.
const THERE: u64 = 1;
const SET: u64 = 2;
const NONE: u64 = 3;
/// How often a sign is looked at by one who waits for it.
const STEP: Duration = Duration::from_millis(4);

fn name(sign: Sign, pid: u32) -> CString {
    let what = match sign {
        Sign::MakeWay => "make-way",
        Sign::LetGo => "let-go",
        Sign::TakenOver => "taken-over",
        Sign::Look => "look",
        Sign::Looked => "looked",
    };
    // SAFETY: it only answers.
    let user = unsafe { libc::getuid() };
    CString::new(format!("user.uid.{user}.dev.bolttorrent.{what}.{pid}")).expect("no zero in it")
}

/// A name that is open, until it is dropped.
struct Named(c_int, CString);

impl Drop for Named {
    fn drop(&mut self) {
        // SAFETY: a token of this process, given back once.
        unsafe { notify_cancel(self.0) };
    }
}

impl Named {
    fn new(sign: Sign, pid: u32) -> Option<Self> {
        let (name, mut token) = (name(sign, pid), 0);
        // SAFETY: a name that ends with a zero, and a place for the token.
        (unsafe { notify_register_check(name.as_ptr(), &mut token) } == 0).then_some(Named(token, name))
    }

    /// One of this process: others see by it that it knows how.
    fn own(sign: Sign) -> Option<Self> {
        let named = Self::new(sign, std::process::id())?;
        named.keep(THERE).then_some(named)
    }

    /// One of the BoltTorrent `pid`; None when that one runs no more, or has no such sign.
    fn of(sign: Sign, pid: u32) -> Option<Self> {
        Self::new(sign, pid).filter(|n| runs(pid) && n.kept() != 0)
    }

    fn keep(&self, what: u64) -> bool {
        // SAFETY: a token that is open.
        unsafe { notify_set_state(self.0, what) == 0 && notify_post(self.1.as_ptr()) == 0 }
    }

    fn kept(&self) -> u64 {
        let mut what = 0;
        // SAFETY: a token that is open, and a place for the number.
        if unsafe { notify_get_state(self.0, &mut what) } == 0 { what } else { 0 }
    }
}

fn runs(pid: u32) -> bool {
    // SAFETY: signal 0 only asks.
    i32::try_from(pid).is_ok_and(|pid| pid > 0 && unsafe { libc::kill(pid, 0) } == 0)
}

fn wait(limit: Duration, is: impl Fn() -> bool) -> bool {
    let until = Instant::now() + limit;
    while !is() {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(STEP);
    }
    true
}

struct Own {
    let_go: Named,
    taken_over: Named,
    look: Named,
    looked: Named,
}

static OWN: OnceLock<Option<Own>> = OnceLock::new();

fn own() -> Option<&'static Own> {
    OWN.get_or_init(|| {
        Some(Own {
            let_go: Named::own(Sign::LetGo)?,
            taken_over: Named::own(Sign::TakenOver)?,
            look: Named::own(Sign::Look)?,
            looked: Named::own(Sign::Looked)?,
        })
    })
    .as_ref()
}

pub fn listen(make_way: impl FnOnce() + Send + 'static) -> bool {
    // The others first: whoever finds the sign to ask with finds them too.
    if own().is_none() {
        return false;
    }
    let Some(asked) = Named::own(Sign::MakeWay) else { return false };
    let (mut fd, mut token) = (0, 0);
    // SAFETY: a name that ends with a zero, and places for both answers. The descriptor stays open as long as the program runs.
    if unsafe { notify_register_file_descriptor(asked.1.as_ptr(), &mut fd, 0, &mut token) } != 0 {
        return false;
    }
    std::thread::Builder::new()
        .name("bolttorrent-make-way".into())
        .spawn(move || {
            let mut told = [0_u8; 4];
            while asked.kept() != SET {
                // Sleeps until somebody posts the name. SAFETY: four bytes are asked for, and there is room for them.
                if unsafe { libc::read(fd, told.as_mut_ptr().cast(), 4) } <= 0 {
                    return;
                }
            }
            make_way();
        })
        .is_ok()
}

pub fn ask(pid: u32) -> bool {
    Named::of(Sign::MakeWay, pid).is_some_and(|n| n.keep(SET))
}

pub fn let_go() -> bool {
    own().is_some_and(|own| own.let_go.keep(SET))
}

pub fn has_let_go(pid: u32) -> bool {
    Named::of(Sign::LetGo, pid).is_some_and(|n| n.kept() == SET)
}

pub fn wait_left(pid: u32, limit: Duration) -> bool {
    let let_go = Named::of(Sign::LetGo, pid);
    wait(limit, || !runs(pid) || let_go.as_ref().is_some_and(|n| n.kept() == SET))
}

pub fn wait_taken_over(limit: Duration) -> bool {
    own().is_some_and(|own| wait(limit, || own.taken_over.kept() == SET))
}

pub fn taken_over(pid: u32) -> bool {
    Named::of(Sign::TakenOver, pid).is_some_and(|n| n.keep(SET))
}

// ---- the picture ---------------------------------------------------------------------------------

/// A piece of shared memory with the picture of the BoltTorrent `pid`.
fn memory(pid: u32) -> CString {
    CString::new(format!("/bolttorrent-look-{pid}")).expect("no zero in it")
}

/// How wide and high, and how many places the system draws over.
const HEAD: usize = 3;

/// Shared memory in this process's own.
struct Mapped(*mut libc::c_void, usize);

impl Drop for Mapped {
    fn drop(&mut self) {
        // SAFETY: what `mmap` gave, once.
        unsafe { libc::munmap(self.0, self.1) };
    }
}

impl Mapped {
    fn of(fd: c_int, size: usize, how: c_int) -> Option<Self> {
        // SAFETY: a new piece wherever there is room; the answer is looked at.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), size, how, libc::MAP_SHARED, fd, 0) };
        (at != libc::MAP_FAILED).then_some(Mapped(at, size))
    }
}

fn put(seen: &Seen) -> bool {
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

fn take(pid: u32) -> Option<Seen> {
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

pub fn when_asked(limit: Duration, look: impl FnOnce() -> Option<Seen>) {
    let Some(own) = own() else { return };
    if wait(limit, || own.look.kept() == SET || own.taken_over.kept() == SET) && own.look.kept() == SET {
        let there = look().is_some_and(|seen| put(&seen));
        own.looked.keep(if there { SET } else { NONE });
    }
}

pub fn look_at(pid: u32, limit: Duration) -> Option<Seen> {
    let (look, looked) = (Named::of(Sign::Look, pid)?, Named::of(Sign::Looked, pid)?);
    look.keep(SET);
    (wait(limit, || looked.kept() >= SET || !runs(pid)) && looked.kept() == SET).then(|| take(pid)).flatten()
}
