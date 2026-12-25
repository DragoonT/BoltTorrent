//! A tiny render profiler for performance work: `BOLTTORRENT_PROFILE=<file>` makes the views
//! count their renders and the time they take, and every 5 s a line per view is appended to
//! the file (renders per second, milliseconds per second, the longest one). Off, it costs one
//! relaxed load. A view's line is the making of its elements alone, and how long the frames were that
//! it was drawn in; `frame` is a whole frame of a window, from the first render to the last thing
//! painted: layout, text and pictures too.
//!
//! ```ignore
//! let _p = crate::prof::probe("hero");   // at the top of a render
//! ```

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU8, Ordering},
    },
    time::{Duration, Instant},
};

/// 0 not decided yet, 1 off, 2 on.
static STATE: AtomicU8 = AtomicU8::new(0);
static TABLE: OnceLock<Mutex<BTreeMap<&'static str, Seen>>> = OnceLock::new();

/// How often, how long together, and the longest.
#[derive(Default)]
struct Seen {
    n: u64,
    all: Duration,
    most: Duration,
    /// How many frames it was in, and how long those took together.
    frames: u32,
    drawn_in: Duration,
}

thread_local! {
    /// When the frame being drawn began, and who was drawn in it.
    static FRAME: Cell<Option<Instant>> = const { Cell::new(None) };
    static WHO: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn on() -> bool {
    match STATE.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let Some(path) = std::env::var_os("BOLTTORRENT_PROFILE") else {
                STATE.store(1, Ordering::Relaxed);
                return false;
            };
            STATE.store(2, Ordering::Relaxed);
            TABLE.get_or_init(Default::default);
            std::thread::spawn(move || dump(path.into()));
            true
        }
    }
}

fn dump(path: std::path::PathBuf) {
    use std::io::Write as _;
    let every = Duration::from_secs(5);
    loop {
        std::thread::sleep(every);
        let Some(table) = TABLE.get() else { return };
        let taken = std::mem::take(&mut *table.lock().unwrap_or_else(|e| e.into_inner()));
        let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        else {
            continue;
        };
        let secs = every.as_secs_f64();
        let _ = writeln!(f, "--");
        for (name, seen) in taken {
            let ms = |d: Duration| d.as_secs_f64() * 1000.;
            let _ = writeln!(
                f,
                "{name:<14} {:>6.1}/s {:>7.2} ms/s {:>7.2} ms each {:>7.2} at most, in frames of {:>6.2}",
                seen.n as f64 / secs,
                ms(seen.all) / secs,
                ms(seen.all) / seen.n.max(1) as f64,
                ms(seen.most),
                ms(seen.drawn_in) / f64::from(seen.frames.max(1)),
            );
        }
    }
}

pub struct Probe {
    name: &'static str,
    at: Instant,
}

/// Counts one render of `name` and its time, until the probe drops.
pub fn probe(name: &'static str) -> Option<Probe> {
    on().then(|| Probe {
        name,
        at: Instant::now(),
    })
}

impl Drop for Probe {
    fn drop(&mut self) {
        note(self.name, self.at.elapsed());
        WHO.with_borrow_mut(|who| {
            if !who.contains(&self.name) {
                who.push(self.name);
            }
        });
    }
}

/// Something that took so long, under a name of its own.
pub fn note(name: &'static str, took: Duration) {
    if let Some(table) = TABLE.get() {
        let mut t = table.lock().unwrap_or_else(|e| e.into_inner());
        let e = t.entry(name).or_default();
        e.n += 1;
        e.all += took;
        e.most = e.most.max(took);
    }
}

/// The root of a window begins to render.
pub fn frame_begins() {
    if on() {
        FRAME.set(Some(Instant::now()));
        WHO.with_borrow_mut(Vec::clear);
    }
}

/// The last thing of a window is painted.
pub fn frame_ends() {
    if on()
        && let Some(began) = FRAME.take()
    {
        let took = began.elapsed();
        note("frame", took);
        let who = WHO.take();
        if let Some(table) = TABLE.get() {
            let mut t = table.lock().unwrap_or_else(|e| e.into_inner());
            for name in who.into_iter().chain(["frame"]) {
                let e = t.entry(name).or_default();
                e.frames += 1;
                e.drawn_in += took;
            }
        }
    }
}
