//! The window that stands while the program behind it changes, and the one that takes its place (`crate::handover`), on
//! Linux. On Wayland a program knows nothing of where a window is and cannot put its own behind another's. So the next one
//! comes last: it gets everything ready without a window, asks the one that stands what it looks like, and opens over it
//! with that picture in its first frame. How it gets to the same place depends on the desktop:
//!
//! * GNOME, KDE and others where windows lie free put a window that belongs to another right in its middle (`xdg-foreign`),
//!   and give it the keys. They let it grow or fade in, so for that time there is nothing to see in it. It belongs to the old
//!   one only until it is there. The old program may not end meanwhile without taking its name back: GNOME 46 ends with it, and
//!   with it the whole session (`belongs::Named`).
//! * A window that fills the screen comes to the same place by itself.
//! * A desktop that tiles its windows gives the place to one of them: the old one goes right before the first frame of the new.
//! * On X11 a window goes where it is told.

use std::{
    sync::{Mutex, MutexGuard, mpsc::Receiver},
    time::Duration,
};

use bolttorrent_services::handover;
use gpui_kit::{App, Decorations, Window};
use gpui_renderer_wgpu::shown;
use raw_window_handle::{HasDisplayHandle as _, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

use crate::{
    handover::{How, Stood},
    views::update::light::Picture,
};

#[path = "belongs.rs"]
mod belongs;
#[path = "x11.rs"]
mod x11;

/// The main window as it was drawn last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Main {
    /// What the renderer knows it by; on X11 it is the window's number for everybody.
    number: u64,
    x11: bool,
    /// How big it is with its shadow, in points, and what of that is the shadow: left, top, right, bottom.
    size: [f32; 2],
    around: [f32; 4],
    scale: f32,
    full: bool,
    maximized: bool,
    tiled: bool,
    front: bool,
}

static MAIN: Mutex<Option<Main>> = Mutex::new(None);

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(|e| e.into_inner())
}

fn number_of(window: &Window) -> Option<(u64, bool)> {
    let raw = HasWindowHandle::window_handle(window).ok()?.as_raw();
    let number = shown::number(raw);
    (number != 0).then_some((number, matches!(raw, RawWindowHandle::Xcb(_) | RawWindowHandle::Xlib(_))))
}

/// Each time the main window is drawn.
pub fn note_main(window: &Window, around: [f32; 4]) {
    let size = window.viewport_size();
    let main = number_of(window).map(|(number, x11)| {
        let tiled = match window.window_decorations() {
            Decorations::Client { tiling: t } => t.top && t.left && t.right && t.bottom,
            // Who draws the frame of a window that would draw its own is a desktop that tiles.
            Decorations::Server => !x11 || x11::tiles(),
        };
        let maximized = window.is_maximized();
        Main {
            number,
            x11,
            size: [size.width.as_f32(), size.height.as_f32()],
            around,
            scale: window.scale_factor(),
            full: window.is_fullscreen(),
            maximized,
            tiled: tiled && !maximized,
            front: window.is_window_active(),
        }
    });
    *lock(&MAIN) = main;
}

/// How the main window stands. None where there is none, and where it fills a screen of its own.
pub fn main_stands() -> Option<Stood> {
    let main = (*lock(&MAIN)).filter(|m| !m.full)?;
    let how = match main {
        Main { maximized: true, .. } => How::Maximized,
        Main { tiled: true, .. } => How::Tiled,
        _ => How::Normal,
    };
    let [w, h] = main.size.map(|v| v.round() as i32);
    let (hwnd, [x, y]) = if main.x11 { (main.number, x11::place(main.number)?) } else { (0, [0, 0]) };
    Some(Stood { hwnd, rect: [x, y, x + w, y + h], how, front: main.front })
}

// ---- the picture ---------------------------------------------------------------------------------

/// Takes a picture when it is called, on any thread but the window's: that one has to draw a frame meanwhile.
pub type Look = Box<dyn FnOnce() -> Option<Picture> + Send>;

/// For a picture of the main window, without its shadow: of the next frame it draws from now on, which has to be asked for.
pub fn look_at_main() -> Option<Look> {
    let main = (*lock(&MAIN))?;
    let frame = shown::next_frame(main.number);
    Some(Box::new(move || main.of(&frame)))
}

/// The same, of the first frame after the look was called.
pub fn look_at_main_then() -> Option<Look> {
    let main = (*lock(&MAIN))?;
    Some(Box::new(move || main.of(&shown::next_frame(main.number))))
}

impl Main {
    fn of(&self, frame: &Receiver<shown::Picture>) -> Option<Picture> {
        const LONGEST: Duration = Duration::from_millis(400);
        within(&frame.recv_timeout(LONGEST).ok()?, self.around.map(|v| (v * self.scale).round() as usize))
    }
}

/// `all` without so much at its left, top, right and bottom. In its round corners each row goes on in the colour it has where
/// the window is whole: how much they hide stays as it was, and their colours do not hold it any more.
fn within(all: &shown::Picture, [left, top, right, bottom]: [usize; 4]) -> Option<Picture> {
    let (wide, high) = (all.w as usize, all.h as usize);
    let (w, h) = (wide.checked_sub(left + right)?, high.checked_sub(top + bottom)?);
    if w < 2 || h < 2 || all.px.len() < wide * high * 4 {
        return None;
    }
    let mut px = Vec::with_capacity(w * h * 4);
    for row in top..top + h {
        px.extend_from_slice(&all.px[(row * wide + left) * 4..][..w * 4]);
    }
    for row in px.chunks_exact_mut(w * 4) {
        let row = row.as_chunks_mut::<4>().0;
        let whole = |p: &[u8; 4]| p[3] == 255;
        let (Some(first), Some(last)) = (row.iter().position(whole), row.iter().rposition(whole)) else { continue };
        let ends = [row[first], row[last]];
        let paint = |p: &mut [u8; 4], of: [u8; 4]| p[..3].copy_from_slice(&of[..3]);
        row[..first].iter_mut().for_each(|p| paint(p, ends[0]));
        row[last + 1..].iter_mut().for_each(|p| paint(p, ends[1]));
    }
    Some(Picture { px, w, h, ..Picture::default() })
}

/// For a picture of the window that stands before this program's own: it takes it itself.
pub fn look_at_the_last(_: &Stood, pid: u32) -> Look {
    const LONGEST: Duration = Duration::from_millis(900);
    Box::new(move || {
        let handover::Seen { px, w, h, over } = handover::look_at(pid, LONGEST)?;
        Some(Picture { px, w, h, over })
    })
}

// ---- the one that stands ---------------------------------------------------------------------------

static NAMED: Mutex<Option<belongs::Named>> = Mutex::new(None);

/// What the desktop calls this window, for the next one to belong to it. Until `takes_name_back` this program must not end.
pub fn name_itself(window: &Window) -> Option<String> {
    let (named, name) = belongs::name(window)?;
    *lock(&NAMED) = Some(named);
    Some(name)
}

/// Before anything of the window goes.
pub fn takes_name_back() {
    lock(&NAMED).take();
}

/// The windows go, and whoever waits for that hears of it.
pub fn remove_every_window(cx: &mut App) {
    takes_name_back();
    let mut desktop = None;
    for window in cx.windows() {
        let _ = window.update(cx, |_, window, _| {
            desktop = desktop.take().or_else(|| belongs::Desktop::of(window));
            window.remove_window();
        });
    }
    // Until it has done that.
    if let Some(mut desktop) = desktop {
        desktop.done();
    }
    handover::hidden();
}

// ---- the one that comes ----------------------------------------------------------------------------

/// The window whose place the next main window of this program takes, and the process it belongs to.
static COMES_OVER: Mutex<Option<(Stood, u32)>> = Mutex::new(None);
static BELONGS: Mutex<Option<belongs::Belongs>> = Mutex::new(None);

pub fn comes_over(like: Stood, pid: u32) {
    *lock(&COMES_OVER) = Some((like, pid));
}

/// The main window was made a moment ago, and nothing of it is on the screen yet.
pub fn before_it_is_seen(window: &Window) {
    const NAME: Duration = Duration::from_millis(300);
    /// The desktop answers in a frame or two that the old one is off the screen.
    const GOES: Duration = Duration::from_millis(250);
    let Some((like, pid)) = lock(&COMES_OVER).take() else { return };
    let Some((number, x11)) = number_of(window) else { return };
    // On X11 only a desktop that lets windows be seen through leaves them their own frame.
    if like.how != How::Tiled && (!x11 || matches!(window.window_decorations(), Decorations::Client { .. })) {
        shown::hold_back(number);
    }
    match like.how {
        How::Tiled => shown::before_next_frame(number, move || {
            handover::taken_over(pid);
            handover::wait_hidden(pid, GOES);
        }),
        How::Normal if x11 => x11::goes_to(number, &like),
        How::Normal => {
            if let Some(name) = handover::name_of(pid, NAME) {
                *lock(&BELONGS) = belongs::to(window, &name);
            }
        }
        _ => {}
    }
}

/// The window is where it is to be: with its next frame there is something to see in it.
pub fn lets_be_seen(window: &mut Window) {
    if let Some((number, _)) = number_of(window) {
        shown::lets_be_seen(number);
    }
    window.refresh();
}

/// It belongs to nobody any more.
pub fn on_its_own() {
    lock(&BELONGS).take();
}

/// Whether a window manager has put the window elsewhere, or a frame around it moved it: then it is told again.
pub fn is_there(window: &Window, like: &Stood) -> bool {
    match number_of(window) {
        Some((number, true)) if like.how == How::Normal => x11::is_there(number, like),
        _ => true,
    }
}

fn wayland(window: &Window) -> Option<(*mut std::ffi::c_void, *mut std::ffi::c_void)> {
    let RawDisplayHandle::Wayland(display) = window.display_handle().ok()?.as_raw() else { return None };
    let RawWindowHandle::Wayland(surface) = HasWindowHandle::window_handle(window).ok()?.as_raw() else { return None };
    Some((display.display.as_ptr(), surface.surface.as_ptr()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_the_window_without_its_shadow() {
        // Four pixels wide, three high, a shadow of one on the left and above; then a clear corner, a half clear pixel, two whole.
        let (shadow, clear, half, whole) = ([9, 9, 9, 40], [0, 0, 0, 0], [50, 100, 0, 128], [7, 8, 9, 255]);
        let rows = [[shadow; 5], [shadow, clear, half, whole, whole], [shadow, whole, whole, whole, whole]];
        let all = shown::Picture { px: rows.as_flattened().concat(), w: 5, h: 3 };
        let p = within(&all, [1, 1, 0, 0]).unwrap();
        assert_eq!((p.w, p.h), (4, 2));
        assert_eq!(p.px, [[7, 8, 9, 0], [7, 8, 9, 128], whole, whole, whole, whole, whole, whole].concat());
        assert!(within(&all, [2, 0, 2, 0]).is_none(), "nothing is left of it");
        assert!(within(&shown::Picture { px: Vec::new(), w: 3, h: 3 }, [0; 4]).is_none());
    }
}
