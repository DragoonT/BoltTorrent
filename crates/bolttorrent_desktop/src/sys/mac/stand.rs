//! The window of the BoltTorrent before this one, and of the one after it, on a Mac (`crate::handover`). It is the way of
//! Windows with two differences: only a program itself may take a picture of its window (macOS would ask the user first), so
//! the one that stands is asked for it (`bolttorrent_services::handover::look_at`); and the three buttons of a window are
//! AppKit's own, which draws them over everything of ours.

use std::{ffi::c_void, time::Duration};

use objc2::{msg_send, rc::Retained, runtime::AnyObject, sel};
use objc2_app_kit::{
    NSFloatingWindowLevel, NSNormalWindowLevel, NSWindow, NSWindowAnimationBehavior, NSWindowButton, NSWindowOrderingMode,
    NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSPoint, NSRect, NSSize, NSString, NSUserDefaults};

use bolttorrent_services::handover;

use super::{WindowTarget, app, main_window, top};
use crate::{
    handover::{How, Stood},
    views::update::light::Picture,
};

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGColorSpaceSRGB: *const c_void;
    fn CGWindowListCopyWindowInfo(option: u32, window: u32) -> *mut NSArray<NSDictionary<NSString, AnyObject>>;
    fn CGColorSpaceCreateWithName(name: *const c_void) -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
    fn CGBitmapContextCreate(px: *mut c_void, w: usize, h: usize, bits: usize, row: usize, space: *mut c_void, info: u32) -> *mut c_void;
    fn CGContextDrawImage(to: *mut c_void, at: NSRect, image: *mut c_void);
    fn CGContextRelease(context: *mut c_void);
    fn CGImageGetWidth(image: *mut c_void) -> usize;
    fn CGImageGetHeight(image: *mut c_void) -> usize;
    fn CGImageRelease(image: *mut c_void);
}

/// `kCGWindowListOptionIncludingWindow`: the window named, and no other.
const THIS_ONE: u32 = 1 << 3;

/// A window of anybody, as macOS knows it: whose it is and where it stands, down from the top of the first screen.
struct Known {
    pid: u32,
    rect: [f64; 4],
    /// It is on a screen now: not minimised, hidden or on another Space.
    seen: bool,
}

fn known(number: u64) -> Option<Known> {
    // SAFETY: the array is ours from here on, and it holds dictionaries whose keys are strings.
    let all = unsafe { Retained::from_raw(CGWindowListCopyWindowInfo(THIS_ONE, u32::try_from(number).ok()?)) }?;
    let of = all.firstObject()?;
    let figure = |of: &NSDictionary<NSString, AnyObject>, key: &str| {
        Some(of.objectForKey(&NSString::from_str(key))?.downcast::<NSNumber>().ok()?.as_f64())
    };
    let bounds = of.objectForKey(&NSString::from_str("kCGWindowBounds"))?;
    // SAFETY: the documented kind of this value.
    let bounds: Retained<NSDictionary<NSString, AnyObject>> = unsafe { Retained::cast_unchecked(bounds) };
    let side = |key| figure(&bounds, key);
    Some(Known {
        pid: figure(&of, "kCGWindowOwnerPID")? as u32,
        rect: [side("X")?, side("Y")?, side("Width")?, side("Height")?],
        seen: figure(&of, "kCGWindowIsOnscreen").is_some_and(|v| v != 0.),
    })
}

/// How a window of `pid` stands now; None when it is gone.
pub fn stands(number: u64, pid: u32) -> Option<Stood> {
    let w = known(number).filter(|w| w.pid == pid)?;
    let [x, y, wide, high] = w.rect;
    let in_front = NSWorkspace::sharedWorkspace().frontmostApplication();
    Some(Stood {
        hwnd: number,
        rect: [x, y, x + wide, y + high].map(|v| v.round() as i32),
        how: if w.seen { How::Normal } else { How::Away },
        front: in_front.is_some_and(|a| u32::try_from(a.processIdentifier()) == Ok(pid)),
    })
}

/// The same of this program's main window. None where nothing of it is to be seen, and where it fills a screen of its own:
/// there no other window can stand in its place.
pub fn main_stands() -> Option<Stood> {
    let window = main_window()?;
    let there = window.isVisible()
        && !window.isMiniaturized()
        && window.isOnActiveSpace()
        && !window.styleMask().contains(NSWindowStyleMask::FullScreen);
    if !there {
        return None;
    }
    stands(u64::try_from(window.windowNumber()).ok()?, std::process::id()).filter(|w| w.how.seen())
}

/// A window of the same size will stand behind the main one: macOS would let it draw nothing, if this one hid it.
pub fn let_the_next_draw() {
    if let Some(window) = main_window() {
        window.setOpaque(false);
    }
}

/// The next BoltTorrent may take the keys from this one, which has them. (Before macOS 14 whoever wants them takes them.)
pub fn let_the_next_in_front() {
    let Some(app) = app() else { return };
    let id = objc2_foundation::NSBundle::mainBundle().bundleIdentifier();
    // SAFETY: every object answers this question.
    let can: bool = unsafe { msg_send![&*app, respondsToSelector: sel!(yieldActivationToApplicationWithBundleIdentifier:)] };
    if let Some(id) = id.filter(|_| can) {
        app.yieldActivationToApplicationWithBundleIdentifier(&id);
    }
}

/// Hides every window, without the way macOS makes them go.
pub fn hide_every_window() {
    for window in app().iter().flat_map(|a| a.windows().to_vec()) {
        window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    }
    super::hide_windows_to_quit();
}

const BUTTONS: [NSWindowButton; 3] = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton];

/// The shadow and the three buttons: a window that stands behind another of the same size shows neither. Nor does it come up the
/// way macOS makes windows come up: it would be larger than the one before it for a moment.
fn dress(window: &NSWindow, seen: bool) {
    if window.hasShadow() == seen {
        return;
    }
    window.setAnimationBehavior(if seen { NSWindowAnimationBehavior::Default } else { NSWindowAnimationBehavior::None });
    window.setHasShadow(seen);
    for button in BUTTONS.into_iter().filter_map(|b| window.standardWindowButton(b)) {
        button.setAlphaValue(if seen { 1. } else { 0. });
    }
    // AppKit puts the buttons where it wants them the next time it lays the frame out: now, so that whoever wants them elsewhere
    // (`chrome::place_lights`) comes after it.
    if seen && let Some(frame) = window.contentView().and_then(|v| unsafe { v.superview() }) {
        frame.layoutSubtreeIfNeeded();
    }
}

/// Where the window `like` stands, to the half point.
fn place_like(window: &NSWindow, like: &Stood) {
    let [x, y, w, h] = known(like.hwnd).map_or_else(
        || {
            let [x, y, right, foot] = like.rect.map(f64::from);
            [x, y, right - x, foot - y]
        },
        |w| w.rect,
    );
    if let Some(top) = top() {
        window.setFrame_display(NSRect::new(NSPoint::new(x, top - y - h), NSSize::new(w, h)), true);
    }
}

/// Shows a window that is still hidden where the one before it stands, as big as it, and right behind it (`behind`: it is
/// there); nobody loses the keys. Without it: over everything if that one had the keys, else behind the program that has them.
pub fn stand_like(target: WindowTarget, like: &Stood, behind: bool) {
    let Some(window) = target.get() else { return };
    place_like(&window, like);
    if behind {
        dress(&window, false);
        window.orderWindow_relativeTo(NSWindowOrderingMode::Below, like.hwnd as isize);
    } else if like.front {
        come_up(&window);
    } else {
        window.orderFront(None);
    }
}

fn come_up(window: &NSWindow) {
    window.makeKeyAndOrderFront(None);
    if let Some(app) = app() {
        #[allow(deprecated)] // the new `activate` is refused more often
        app.activateIgnoringOtherApps(true);
    }
}

/// The new window looks like the old one by now and goes over it. The keys are still that one's.
pub fn stand_over(target: WindowTarget, like: &Stood) {
    let Some(window) = target.get() else { return };
    place_like(&window, like);
    window.orderWindow_relativeTo(NSWindowOrderingMode::Above, like.hwnd as isize);
}

/// Over every usual window, whichever program has the keys.
pub fn stay_above(target: WindowTarget, on: bool) {
    let level = if on { NSFloatingWindowLevel } else { NSNormalWindowLevel };
    // Said again, it would bring the window to the front.
    if let Some(window) = target.get().filter(|w| w.level() != level) {
        window.setLevel(level);
    }
}

pub fn take_keys(target: WindowTarget) {
    if let Some(window) = target.get() {
        come_up(&window);
    }
}

/// The window has the keys: macOS draws its buttons in their colours.
pub fn has_keys(target: WindowTarget) -> bool {
    target.get().is_some_and(|w| w.isKeyWindow()) && app().is_some_and(|a| a.isActive())
}

/// The window stands for itself from now on; `front`: it takes the keys, if it has not got them yet.
pub fn stand_alone(target: WindowTarget, front: bool) {
    let Some(window) = target.get() else { return };
    dress(&window, true);
    if front && !has_keys(target) {
        take_keys(target);
    }
}

/// The user keeps BoltTorrent in the Dock. Of two that run at once the second one gets an icon of its own there, and keeps it.
pub fn kept_in_dock() -> bool {
    let own = objc2_foundation::NSBundle::mainBundle().bundleIdentifier();
    let dock = NSUserDefaults::initWithSuiteName(<NSUserDefaults as objc2::AnyThread>::alloc(), Some(&NSString::from_str("com.apple.dock")));
    let Some((own, dock)) = own.zip(dock) else { return false };
    let Some(all) = dock.arrayForKey(&NSString::from_str("persistent-apps")) else { return false };
    all.to_vec().iter().any(|tile| {
        // SAFETY: a value of a property list answers this path, or nothing; a wrong kind has no such keys.
        let id: Option<Retained<AnyObject>> = tile
            .downcast_ref::<NSDictionary>()
            .and_then(|tile| unsafe { msg_send![tile, valueForKeyPath: &*NSString::from_str("tile-data.bundle-identifier")] });
        id.and_then(|id| id.downcast::<NSString>().ok()).is_some_and(|id| id == own)
    })
}

// ---- pictures ------------------------------------------------------------------------------------

/// Takes a picture when it is called, on any thread.
pub type Look = Box<dyn FnOnce() -> Option<Picture> + Send>;

/// For a picture of a window of this program.
pub fn look_at(target: WindowTarget) -> Option<Look> {
    let window = target.get()?;
    let number = u32::try_from(window.windowNumber()).ok().filter(|n| *n > 0)?;
    let size = window.frame().size;
    let over: Vec<NSRect> = BUTTONS
        .into_iter()
        .filter_map(|b| window.standardWindowButton(b))
        .map(|b| {
            let at = b.convertRect_toView(b.bounds(), None);
            NSRect::new(NSPoint::new(at.origin.x, size.height - at.origin.y - at.size.height), at.size)
        })
        .collect();
    Some(Box::new(move || grab(number, size, &over)))
}

pub fn look_at_main() -> Option<Look> {
    super::main_target().and_then(look_at)
}

/// For a picture of the window that stands before this program's own: it takes it itself.
pub fn look_at_the_last(_: &Stood, pid: u32) -> Look {
    const LONGEST: Duration = Duration::from_millis(500);
    Box::new(move || {
        let handover::Seen { px, w, h, mut over } = handover::look_at(pid, LONGEST)?;
        over.retain(|[x, y, wide, high]| *wide > 0 && x + wide <= w && y + high <= h);
        Some(Picture { px, w, h, over })
    })
}

/// A window of this program as it looks, without its shadow; `over`: its buttons, in points.
fn grab(number: u32, size: NSSize, over: &[NSRect]) -> Option<Picture> {
    /// The window without its shadow (1), in the pixels of the screen (8).
    const HOW: u32 = 1 | 8;
    /// Blue first; how much a pixel hides stands last.
    const BLUE_FIRST: u32 = 2 | (2 << 12);
    type Create = unsafe extern "C" fn(NSRect, u32, u32, u32) -> *mut c_void;
    // Newer SDKs do not name it any more: ScreenCaptureKit is to take its place, which asks the user even for a program's own
    // windows. Where it has gone, the new version simply takes the old one's place.
    // SAFETY: a name that ends with a zero; the function has had this shape since macOS 10.5.
    let create: Create = unsafe {
        let at = libc::dlsym(libc::RTLD_DEFAULT, c"CGWindowListCreateImage".as_ptr());
        if at.is_null() {
            return None;
        }
        std::mem::transmute(at)
    };
    // `CGRectNull`: all of the window.
    let all = NSRect::new(NSPoint::new(f64::INFINITY, f64::INFINITY), NSSize::new(0., 0.));
    // SAFETY: every object is given back once, and the pixels are as many as the context is told.
    let (mut px, w, h) = unsafe {
        let image = create(all, THIS_ONE, number, HOW);
        if image.is_null() {
            return None;
        }
        let (w, h) = (CGImageGetWidth(image), CGImageGetHeight(image));
        let mut px = vec![0_u8; w * h * 4];
        let space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        let to = CGBitmapContextCreate(px.as_mut_ptr().cast(), w, h, 8, w * 4, space, BLUE_FIRST);
        if !to.is_null() {
            CGContextDrawImage(to, NSRect::new(NSPoint::new(0., 0.), NSSize::new(w as f64, h as f64)), image);
            CGContextRelease(to);
        }
        CGColorSpaceRelease(space);
        CGImageRelease(image);
        (px, w, h)
    };
    if w < 2 || h < 2 {
        return None;
    }
    square(&mut px, w);
    // Every pixel they touch, and one more.
    let scale = w as f64 / size.width;
    let over = over.iter().filter_map(|r| {
        let from = |v: f64| ((v * scale).floor() - 1.).max(0.) as usize;
        let to = |v: f64, most: usize| (((v * scale).ceil() + 1.).max(0.) as usize).min(most);
        let (x, y) = (from(r.origin.x), from(r.origin.y));
        let (right, foot) = (to(r.origin.x + r.size.width, w), to(r.origin.y + r.size.height, h));
        (right > x && foot > y).then(|| [x, y, right - x, foot - y])
    });
    Some(Picture { over: over.collect(), px, w, h })
}

/// The round corners become square again: each row goes on to its end as it was where the window is whole.
fn square(px: &mut [u8], w: usize) {
    for row in px.chunks_exact_mut(w * 4) {
        let row = row.as_chunks_mut::<4>().0;
        let whole = |p: &[u8; 4]| p[3] == 255;
        let (Some(first), Some(last)) = (row.iter().position(whole), row.iter().rposition(whole)) else { continue };
        let ends = [row[first], row[last]];
        row[..first].fill(ends[0]);
        row[last + 1..].fill(ends[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_has_no_round_corners() {
        let (a, b, none, half) = ([1, 2, 3, 255], [7, 8, 9, 255], [0; 4], [1, 1, 1, 100]);
        let mut px = [none, half, a, b, half, none, a, a, a, b, b, b].concat();
        square(&mut px, 6);
        assert_eq!(px, [a, a, a, b, b, b, a, a, a, b, b, b].concat());
        let mut clear = [none; 6].concat();
        square(&mut clear, 6);
        assert_eq!(clear, [none; 6].concat());
    }

    /// No such window, and nobody who could be asked.
    #[test]
    fn a_window_that_is_not_there_has_no_picture() {
        assert!(grab(u32::MAX, NSSize::new(10., 10.), &[]).is_none());
        assert!(stands(u64::from(u32::MAX), std::process::id()).is_none() && stands(u64::MAX, 1).is_none());
        let gone = Stood { hwnd: 1, rect: [0; 4], how: How::Normal, front: false };
        assert!(look_at_the_last(&gone, u32::MAX)().is_none());
        assert!(!kept_in_dock(), "the tests have no app");
    }
}
