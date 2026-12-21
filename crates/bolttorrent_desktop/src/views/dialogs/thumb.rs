//! The scrollbar of every list that scrolls (`dialogs::scroll_thumb`), issue #31. The thumb stays
//! the thin line it was, and the mouse can take it: a strip of `HIT` px along the list's right
//! edge, wider than the line, answers the left button. Pressed on the thumb, it holds it, and the
//! list follows the pointer wherever it goes in the window, over the rows or out of the list,
//! until the button is let go; pressed above or below the thumb, the list goes a page that way.
//! The wheel goes through the strip to the list, and the rows keep their clicks everywhere left
//! of it. However long the list, the thumb is at least `MIN_LEN` px.
//!
//! The strip is drawn anew with every frame, so what is held lives here, in `DRAG`: the list,
//! the view that draws it (told to draw again as the list moves) and where in the thumb it was
//! taken. One pointer holds one thumb at a time.

use std::cell::RefCell;

use gpui_kit::{
    App, Bounds, CursorStyle, DispatchPhase, Div, EntityId, Hitbox, HitboxBehavior, Hsla,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels,
    ScrollHandle, Styled as _, Window, WindowId, canvas, div, fill, point, px, size,
};

/// The width of the strip that takes the mouse, at the list's right edge.
pub const HIT: f32 = 12.;
// The issue asks for 10 to 12 px: wide enough to hit, narrow enough to leave the rows theirs.
const _: () = assert!(HIT >= 10. && HIT <= 12.);
/// The shortest thumb, however long the list.
pub const MIN_LEN: f32 = 24.;
/// The thumb as drawn: at rest, and under the pointer or held.
const THIN: f32 = 3.;
const THICK: f32 = 6.;
/// From the thumb to the list's right edge.
const EDGE: f32 = 3.;

/// The track of a list: `view` px of it in sight, `max` px more to scroll. Its length is the
/// height of what is in sight, from the top of the box the list fills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub view: f32,
    pub max: f32,
}

/// Where on the track a press fell (`y` from the track's top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Above,
    /// On the thumb, `grab` px below its top.
    Thumb { grab: f32 },
    Below,
}

impl Track {
    /// None when the list fits: no thumb then.
    pub fn new(view: f32, max: f32) -> Option<Self> {
        (max > 1. && view > 0.).then_some(Self { view, max })
    }

    pub fn of(handle: &ScrollHandle) -> Option<Self> {
        Self::new(handle.bounds().size.height.as_f32(), handle.max_offset().y.as_f32())
    }

    /// The thumb: as long as the part in sight is of the whole, never shorter than `MIN_LEN`.
    pub fn len(self) -> f32 {
        (self.view * self.view / (self.view + self.max)).max(MIN_LEN).min(self.view)
    }

    /// The top of the thumb with the list `scrolled` px down.
    pub fn top(self, scrolled: f32) -> f32 {
        (scrolled / self.max).clamp(0., 1.) * (self.view - self.len())
    }

    pub fn hit(self, scrolled: f32, y: f32) -> Hit {
        let top = self.top(scrolled);
        if y < top {
            Hit::Above
        } else if y > top + self.len() {
            Hit::Below
        } else {
            Hit::Thumb { grab: y - top }
        }
    }

    /// How far down the list is with the thumb's top at `top` (anywhere: it stops at the ends).
    pub fn scrolled_at(self, top: f32) -> f32 {
        let room = self.view - self.len();
        if room <= 0. {
            return 0.;
        }
        (top / room).clamp(0., 1.) * self.max
    }

    /// A press beside the thumb: a page, the height in sight, up or down.
    pub fn page(self, scrolled: f32, down: bool) -> f32 {
        let to = if down { scrolled + self.view } else { scrolled - self.view };
        to.clamp(0., self.max)
    }
}

/// The thumb held by the pointer.
struct Drag {
    window: WindowId,
    handle: ScrollHandle,
    /// The view that draws the list.
    view: EntityId,
    /// The strip it was taken in: its top is the track's, and it says which thumb to draw held.
    strip: Bounds<Pixels>,
    grab: f32,
}

thread_local! {
    static DRAG: RefCell<Option<Drag>> = const { RefCell::new(None) };
}

fn scrolled(handle: &ScrollHandle) -> f32 {
    -handle.offset().y.as_f32()
}

/// Moves the list `to` px down; false when it is there already.
fn scroll_to(handle: &ScrollHandle, to: f32) -> bool {
    let mut at = handle.offset();
    let y = px(-to);
    if at.y == y {
        return false;
    }
    at.y = y;
    handle.set_offset(at);
    true
}

/// The strip with the thumb, for `dialogs::scroll_thumb`: absolute, at the right edge of the
/// relative box the list fills. None when the list fits.
pub fn thumb(handle: &ScrollHandle, color: Hsla) -> Option<Div> {
    Track::of(handle)?;
    let handle = handle.clone();
    Some(
        div().absolute().top_0().bottom_0().right_0().w(px(HIT)).child(
            canvas(
                // The rows under the strip are not hovered or pressed through it; the wheel is
                // still the list's.
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll),
                move |bounds, hitbox, window, cx| paint(&handle, color, bounds, hitbox, window, cx),
            )
            .size_full(),
        ),
    )
}

fn paint(
    handle: &ScrollHandle,
    color: Hsla,
    bounds: Bounds<Pixels>,
    hitbox: Hitbox,
    window: &mut Window,
    _cx: &mut App,
) {
    let Some(track) = Track::of(handle) else { return };
    let win = window.window_handle().window_id();
    let view = window.current_view();
    let held = DRAG.with_borrow(|d| d.as_ref().is_some_and(|d| d.window == win && d.strip == bounds));
    let over = hitbox.is_hovered(window);
    if over || held {
        window.set_cursor_style(CursorStyle::Arrow, &hitbox);
    }
    let w = if over || held { THICK } else { THIN };
    let thumb = Bounds::new(
        point(bounds.right() - px(EDGE + w), bounds.top() + px(track.top(scrolled(handle)))),
        size(px(w), px(track.len())),
    );
    window.paint_quad(fill(thumb, color).corner_radii(px(w / 2.)));
    #[cfg(test)]
    seen(Painted {
        list: handle.bounds(),
        strip: bounds,
        seen: window.content_mask().bounds.intersect(&bounds),
        thumb,
        scrolled: scrolled(handle),
        max: track.max,
    });

    // A press in the strip: the thumb held, or a page up or down.
    {
        let (handle, hitbox) = (handle.clone(), hitbox.clone());
        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || e.button != MouseButton::Left
                || !hitbox.is_hovered(window)
            {
                return;
            }
            // Neither the row under the strip nor the list round it takes the press.
            cx.stop_propagation();
            window.prevent_default();
            let Some(track) = Track::of(&handle) else { return };
            let now = scrolled(&handle);
            match track.hit(now, (e.position.y - bounds.top()).as_f32()) {
                Hit::Thumb { grab } => DRAG.set(Some(Drag {
                    window: win,
                    handle: handle.clone(),
                    view,
                    strip: bounds,
                    grab,
                })),
                Hit::Above => {
                    scroll_to(&handle, track.page(now, false));
                }
                Hit::Below => {
                    scroll_to(&handle, track.page(now, true));
                }
            }
            cx.notify(view);
        });
    }
    // The pointer onto or off the strip: the thumb drawn wider or thinner.
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
        if phase == DispatchPhase::Bubble && hitbox.is_hovered(window) != over {
            cx.notify(view);
        }
    });
    // While the thumb is held the list follows the pointer, wherever it is. Taken in the capture
    // phase: the rows it passes over neither light up nor start a drag of their own, and the
    // first strip of the window that hears it is the only one.
    window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture {
            return;
        }
        let Some((handle, view, to)) = DRAG.with_borrow(|d| {
            let d = d.as_ref().filter(|d| d.window == win)?;
            let track = Track::of(&d.handle)?;
            let top = (e.position.y - d.strip.top()).as_f32() - d.grab;
            Some((d.handle.clone(), d.view, track.scrolled_at(top)))
        }) else {
            return;
        };
        cx.stop_propagation();
        // The button was let go where the window did not hear it (outside it): nothing held.
        if e.pressed_button != Some(MouseButton::Left) {
            DRAG.set(None);
            cx.notify(view);
            return;
        }
        if scroll_to(&handle, to) {
            cx.notify(view);
        }
    });
    window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture || e.button != MouseButton::Left {
            return;
        }
        let Some(view) = DRAG.with_borrow(|d| d.as_ref().filter(|d| d.window == win).map(|d| d.view))
        else {
            return;
        };
        DRAG.set(None);
        // The release ends the hold and nothing else: no click lands where the pointer is.
        cx.stop_propagation();
        cx.notify(view);
    });
}

/// A thumb as it was last drawn (tests): the list's box, the strip and the part of it not cut
/// off by a box round it, the thumb, how far down the list is and how far it can go.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct Painted {
    pub list: Bounds<Pixels>,
    pub strip: Bounds<Pixels>,
    pub seen: Bounds<Pixels>,
    pub thumb: Bounds<Pixels>,
    pub scrolled: f32,
    pub max: f32,
}

#[cfg(test)]
thread_local! {
    static PAINTED: RefCell<Vec<Painted>> = const { RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn seen(p: Painted) {
    PAINTED.with_borrow_mut(|v| {
        v.retain(|q| q.strip != p.strip);
        v.push(p);
    });
}

/// The thumbs drawn since `forget` (tests).
#[cfg(test)]
pub fn painted() -> Vec<Painted> {
    PAINTED.with_borrow(Clone::clone)
}

#[cfg(test)]
pub fn forget() {
    PAINTED.with_borrow_mut(Vec::clear);
}

/// Whether a thumb is held in this thread (tests).
#[cfg(test)]
pub fn held() -> bool {
    DRAG.with_borrow(Option::is_some)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The issue's list: 3164 torrents of 28 px in a window of 600 px.
    fn long() -> Track {
        Track::new(600., 3164. * 28. - 600.).unwrap()
    }

    #[test]
    fn scroll_thumb_of_a_list_that_fits_is_none() {
        assert_eq!(Track::new(600., 0.), None);
        assert_eq!(Track::new(600., 1.), None);
        assert_eq!(Track::new(0., 500.), None);
        assert!(Track::new(600., 2.).is_some());
    }

    #[test]
    fn scroll_thumb_of_thousands_of_rows_keeps_a_length_to_take() {
        let t = long();
        assert_eq!(t.len(), MIN_LEN);
        // A short list: as long as the part in sight is of the whole.
        let short = Track::new(600., 600.).unwrap();
        assert!((short.len() - 300.).abs() < 0.01);
        // A window lower than the minimum: the whole track.
        assert_eq!(Track::new(20., 5000.).unwrap().len(), 20.);
    }

    #[test]
    fn scroll_thumb_goes_from_the_top_to_the_end_of_its_track() {
        let t = long();
        assert_eq!(t.top(0.), 0.);
        assert_eq!(t.top(t.max), t.view - t.len());
        assert_eq!(t.top(t.max * 3.), t.view - t.len());
        assert_eq!(t.top(-50.), 0.);
    }

    #[test]
    fn scroll_thumb_pressed_on_or_beside_it() {
        let t = long();
        let at = t.max / 2.;
        let top = t.top(at);
        assert_eq!(t.hit(at, top - 1.), Hit::Above);
        assert_eq!(t.hit(at, top), Hit::Thumb { grab: 0. });
        assert_eq!(t.hit(at, top + 10.), Hit::Thumb { grab: 10. });
        assert_eq!(t.hit(at, top + t.len()), Hit::Thumb { grab: t.len() });
        assert_eq!(t.hit(at, top + t.len() + 1.), Hit::Below);
    }

    #[test]
    fn scroll_thumb_dragged_moves_the_list_and_stops_at_the_ends() {
        let t = long();
        // Where the thumb is drawn is where the list is: back and forth gives the same place.
        for at in [0., 1000., t.max / 3., t.max] {
            assert!((t.scrolled_at(t.top(at)) - at).abs() < 1., "{at}");
        }
        // Past either end of the track (the pointer out of the list): the end.
        assert_eq!(t.scrolled_at(-400.), 0.);
        assert_eq!(t.scrolled_at(t.view * 5.), t.max);
        // Every pixel of the track is a place in the list: a drag reaches every part of it.
        let step = t.scrolled_at(1.);
        assert!(step > 0. && step < t.max / 500., "{step}");
    }

    #[test]
    fn scroll_thumb_pressed_beside_it_goes_a_page() {
        let t = long();
        assert_eq!(t.page(0., true), 600.);
        assert_eq!(t.page(1000., false), 400.);
        assert_eq!(t.page(300., false), 0.);
        assert_eq!(t.page(t.max - 10., true), t.max);
    }
}
