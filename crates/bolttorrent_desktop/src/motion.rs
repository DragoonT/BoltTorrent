//! Motion: how long things take and on which curve, the tweens that ease a value toward its
//! target between frames, the presence of things that come and go (dialogs, menus, toasts)
//! with their exit, and the one-shot entrances.
//!
//! The rules (the `emil-animations` skill, adapted to GPUI, which has no transforms on boxes:
//! movement is a margin offset, never a change of size):
//! - Things that enter or leave ease **out** (`ease_out`): the fast start reads as an answer to
//!   the click. Things already on screen that move or resize ease **in and out**.
//! - Exits run about a third faster than enters, and travel less.
//! - A dialog and its smoke share one duration and one curve: they move as one.
//! - Keyboard moves and things done a hundred times a day do not animate.
//! - Reduced motion (Windows' «Show animations» off, or Settings → «Оформление» → «Анимация»):
//!   tweens and presences jump, one-shots render their end state (`AnimationExt` does it).
//!
//! `--slow <x>` stretches every duration here by `x`, for frame-by-frame pictures
//! (`tools/gpui-film.ps1`).

use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

use gpui_kit::{
    Animation, AnimationExt as _, App, Easing, ElementId, Hsla, IntoElement, ParentElement as _,
    Styled, TimedTransformation, Transformation, Window, div, px,
};

// ---- tokens -------------------------------------------------------------------------------------

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Hover and colour changes.
pub const HOVER: Duration = ms(120);
/// Menus, popovers and tooltips coming in, and going.
pub const POP_IN: Duration = ms(160);
pub const POP_OUT: Duration = ms(110);
/// A dialog and its smoke.
pub const DIALOG_IN: Duration = ms(220);
pub const DIALOG_OUT: Duration = ms(150);
/// A drawer from the window's edge (Tablo's details).
pub const DRAWER_IN: Duration = ms(260);
pub const DRAWER_OUT: Duration = ms(190);
/// A toast from the bottom edge.
pub const TOAST_IN: Duration = ms(240);
pub const TOAST_OUT: Duration = ms(170);
/// Things on screen that move or resize (a highlight sliding to another tab, a panel opening).
pub const MOVE: Duration = ms(220);
/// A section or a page coming in.
pub const PAGE: Duration = ms(260);
/// Bars and figures catching up with new data.
pub const GLIDE: Duration = ms(420);
pub const PULSE: Duration = ms(2200);
pub const SPIN: Duration = ms(900);

/// How far things travel: a dialog rises, a menu drops from its trigger, an exit nudges.
pub const RISE: f32 = 8.;
pub const DROP: f32 = 4.;

// ---- slow motion (pictures) ---------------------------------------------------------------------

static SLOW_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0

/// `--slow <x>`: every duration here is `x` times longer.
pub fn set_slow(x: f32) {
    let x = if x.is_finite() { x.clamp(0.1, 50.) } else { 1. };
    SLOW_BITS.store(x.to_bits(), Ordering::Relaxed);
}

pub fn slow() -> f32 {
    f32::from_bits(SLOW_BITS.load(Ordering::Relaxed))
}

/// A duration as it plays: stretched by `--slow`.
pub fn d(dur: Duration) -> Duration {
    let s = slow();
    if s == 1. { dur } else { dur.mul_f32(s) }
}

// ---- reduced motion -------------------------------------------------------------------------------

/// Settings → «Оформление» → «Анимация»: follow Windows, all of it, or the reduced set.
pub fn sync_reduce(cx: &mut App, pref: crate::appearance::MotionPref) {
    use crate::appearance::MotionPref;
    let reduce = match pref {
        MotionPref::Full => false,
        MotionPref::Reduced => true,
        MotionPref::System => !crate::sys::animations_enabled(),
    };
    if cx.reduce_motion() != reduce {
        cx.set_reduce_motion(reduce);
    }
}

// ---- curves ---------------------------------------------------------------------------------------

/// CSS `cubic-bezier(x1, y1, x2, y2)` at `t` in 0..1.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0. {
        return 0.;
    }
    if t >= 1. {
        return 1.;
    }
    let at = |s: f32, a: f32, b: f32| {
        let u = 1. - s;
        3. * u * u * s * a + 3. * u * s * s * b + s * s * s
    };
    let slope = |s: f32| {
        let u = 1. - s;
        3. * u * u * x1 + 6. * u * s * (x2 - x1) + 3. * s * s * (1. - x2)
    };
    // Newton first; bisection where the slope is flat.
    let mut s = t;
    let mut found = false;
    for _ in 0..8 {
        let err = at(s, x1, x2) - t;
        if err.abs() < 1e-5 {
            found = true;
            break;
        }
        let k = slope(s);
        if k.abs() < 1e-6 {
            break;
        }
        s = (s - err / k).clamp(0., 1.);
    }
    if !found {
        let (mut lo, mut hi) = (0f32, 1f32);
        for _ in 0..32 {
            let mid = (lo + hi) / 2.;
            if at(mid, x1, x2) < t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        s = (lo + hi) / 2.;
    }
    at(s, y1, y2)
}

/// Things entering or leaving: `cubic-bezier(0.32, 0.72, 0, 1)`, a quick start that settles.
pub fn ease_out(t: f32) -> f32 {
    cubic_bezier(0.32, 0.72, 0., 1., t)
}

/// Things on screen moving or resizing: `cubic-bezier(0.645, 0.045, 0.355, 1)` (in-out cubic).
pub fn ease_in_out(t: f32) -> f32 {
    cubic_bezier(0.645, 0.045, 0.355, 1., t)
}

/// Things leaving: `cubic-bezier(0.4, 0, 0.6, 1)`, an even fade that neither cuts nor lingers.
pub fn ease_exit(t: f32) -> f32 {
    cubic_bezier(0.4, 0., 0.6, 1., t)
}

// ---- tweens ---------------------------------------------------------------------------------------

/// A value on its way from `from` to `to`, set off at `at`.
#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    at: Instant,
    dur: Duration,
    curve: fn(f32) -> f32,
}

impl Tween {
    fn rest(v: f32) -> Self {
        Tween {
            from: v,
            to: v,
            at: Instant::now(),
            dur: Duration::ZERO,
            curve: ease_out,
        }
    }

    /// The value now, and whether it still moves.
    fn now(&self) -> (f32, bool) {
        if self.dur.is_zero() {
            return (self.to, false);
        }
        let t = (self.at.elapsed().as_secs_f32() / self.dur.as_secs_f32()).min(1.);
        (self.from + (self.to - self.from) * (self.curve)(t), t < 1.)
    }

    /// Heads for `target` from where it is now, so a change in the middle of a move does not
    /// jump; `still` jumps.
    fn retarget(&mut self, target: f32, dur: Duration, curve: fn(f32) -> f32, still: bool) {
        let (v, _) = self.now();
        self.from = if still { target } else { v };
        self.to = target;
        self.at = Instant::now();
        self.dur = if still { Duration::ZERO } else { d(dur) };
        self.curve = curve;
    }
}

/// The value under `id` this frame, easing out toward `target` over `dur`. Interruptible: a new
/// target starts from where the value is. Frames are asked for only while it moves. With
/// reduced motion the value jumps.
pub fn tween(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
) -> f32 {
    tween_with(window, cx, id, target, dur, ease_out)
}

/// `tween` on another curve (`ease_in_out` for things that move on screen).
pub fn tween_with(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
    curve: fn(f32) -> f32,
) -> f32 {
    tween_inner(window, cx, id.into(), target, dur, curve, false)
}

/// `tween` for a value catching up with new data (a progress bar, a ratio): its frames come
/// at most `DATA_FPS` a second (`data_frame`).
pub fn tween_data(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
) -> f32 {
    tween_inner(window, cx, id.into(), target, dur, ease_out, true)
}

fn tween_inner(
    window: &mut Window,
    cx: &mut App,
    id: ElementId,
    target: f32,
    dur: Duration,
    curve: fn(f32) -> f32,
    data: bool,
) -> f32 {
    let still = cx.reduce_motion();
    let state = window.use_keyed_state(id, cx, |_, _| Tween::rest(target));
    let (v, moving, to) = {
        let s = state.read(cx);
        let (v, moving) = s.now();
        (v, moving, s.to)
    };
    let frame = |window: &mut Window, cx: &mut App| {
        if data {
            data_frame(window, cx);
        } else {
            window.request_animation_frame();
        }
    };
    if (to - target).abs() > f32::EPSILON {
        // Data that hardly moved (a bar a fraction of a pixel longer, as most of them are from
        // one second to the next) steps without a glide: nothing would show but the frames.
        let tiny = data && (target - v).abs() < DATA_STEP * target.abs().max(1.);
        state.update(cx, |s, _| s.retarget(target, dur, curve, still || tiny));
        if still || tiny {
            return target;
        }
        frame(window, cx);
        return v;
    }
    if moving && !still {
        frame(window, cx);
        return v;
    }
    target
}

/// The most frames a second that data catching up asks for. The live numbers change twice a
/// second and their glides last most of that time: at the screen's rate (60, 144 Hz) the
/// window would be drawn again all the time. A bar moving a few pixels looks the same at 30.
pub const DATA_FPS: f32 = 30.;

/// A change of data smaller than this share of its value (of 1 for fractions) does not glide:
/// 0.2 % of a 600 px bar is a pixel.
const DATA_STEP: f32 = 0.002;

thread_local! {
    /// The views that already wait for a data frame.
    static DATA_WAITING: std::cell::RefCell<std::collections::HashSet<gpui_kit::EntityId>> =
        Default::default();
}

/// Asks for a frame of the view being drawn, no sooner than 1/`DATA_FPS` from now: for values
/// catching up with new data. Several asks of one view in a frame make one frame.
pub fn data_frame(window: &mut Window, cx: &mut App) {
    let view = window.current_view();
    if !DATA_WAITING.with(|w| w.borrow_mut().insert(view)) {
        return;
    }
    let wait = Duration::from_secs_f32(1. / DATA_FPS);
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(wait).await;
            DATA_WAITING.with(|w| w.borrow_mut().remove(&view));
            let _ = cx.update(|_, cx| cx.notify(view));
        })
        .detach();
}

/// `tween`, except that while `holding` (a drag owns the value) it follows `target` at once;
/// the next move eases from where it was left.
pub fn tween_unless(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
    holding: bool,
) -> f32 {
    if !holding {
        return tween(window, cx, id, target, dur);
    }
    let state = window.use_keyed_state(id, cx, |_, _| Tween::rest(target));
    state.update(cx, |s, _| *s = Tween::rest(target));
    target
}

/// 0..1 toward `on`: hover and selection fades.
pub fn fade(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    on: bool,
    dur: Duration,
) -> f32 {
    tween(window, cx, id, if on { 1. } else { 0. }, dur)
}

// ---- presence: things that come and go -----------------------------------------------------------

/// Something that comes and goes, held by its view: 0 → 1 over `enter` when it opens, back
/// over `exit` when it closes, `None` once it is gone. Reopening in the middle of the exit
/// turns back from where it is.
///
/// ```ignore
/// let Some(v) = self.shown.tick(open, motion::DIALOG_IN, motion::DIALOG_OUT, window, cx) else {
///     return div().into_any_element();
/// };
/// // draw from the state last seen open while it leaves, with `motion::rise_by(card, v, motion::RISE)`
/// ```
#[derive(Clone, Copy)]
pub struct Presence {
    tween: Tween,
}

impl Default for Presence {
    fn default() -> Self {
        Presence {
            tween: Tween::rest(0.),
        }
    }
}

impl Presence {
    /// Already open, without an entrance (a panel that was there when the window opened).
    pub fn shown() -> Self {
        Presence {
            tween: Tween::rest(1.),
        }
    }

    /// Where it is this frame: `None` once it is gone.
    pub fn tick(
        &mut self,
        open: bool,
        enter: Duration,
        exit: Duration,
        window: &mut Window,
        cx: &App,
    ) -> Option<f32> {
        let target = if open { 1. } else { 0. };
        let still = cx.reduce_motion();
        if (self.tween.to - target).abs() > f32::EPSILON {
            // In: a quick start that settles. Out: a gentler curve, so a short exit reads as a
            // fade rather than a cut (`ease_out` lost three quarters in its first 40 ms of 150).
            let (dur, curve) = if open {
                (enter, ease_out as fn(f32) -> f32)
            } else {
                (exit, ease_exit as fn(f32) -> f32)
            };
            self.tween.retarget(target, dur, curve, still);
        }
        let (v, moving) = self.tween.now();
        if moving && !still {
            window.request_animation_frame();
        }
        let v = if still { target } else { v };
        (open || v > 0.001).then_some(v)
    }

    /// On its way out: still drawn, but it should take no clicks or keys.
    pub fn leaving(&self) -> bool {
        self.tween.to == 0.
    }
}

/// A `Presence` kept in element state under `id`, for things drawn inside a view that stays
/// (a menu of a list, a toast in a stack). Call it every frame, open or not.
pub fn presence(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    open: bool,
    enter: Duration,
    exit: Duration,
) -> Option<f32> {
    let state = window.use_keyed_state(id, cx, |_, _| Presence::default());
    let mut p = *state.read(cx);
    let v = p.tick(open, enter, exit, window, cx);
    state.update(cx, |s, _| *s = p);
    v
}

// ---- styles at a progress `v` (0 hidden … 1 in place) --------------------------------------------

/// Fades in while rising `by` px into place (`RISE` for a dialog card or a section).
pub fn rise_by<E: Styled>(el: E, v: f32, by: f32) -> E {
    let shift = by * (1. - v);
    el.opacity(v).mt(px(shift)).mb(px(-shift))
}

/// Fades in while dropping `DROP` px from its trigger above: a menu or popover that opens
/// downward. `up` for one that opens upward.
pub fn drop<E: Styled>(el: E, v: f32, up: bool) -> E {
    let shift = DROP * (1. - v) * if up { 1. } else { -1. };
    el.opacity(v).mt(px(shift)).mb(px(-shift))
}

/// Fades in while sliding `by` px in from the right edge: a drawer.
pub fn slide_in_right<E: Styled>(el: E, v: f32, by: f32) -> E {
    el.opacity(v).mr(px(-by * (1. - v)))
}

// ---- one-shot entrances -------------------------------------------------------------------------

/// Fades in while gliding upward by `offset_px` over `duration`.
pub fn enter_fade_slide_y<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    offset_px: f32,
    duration: Duration,
) -> impl IntoElement {
    el.with_animation(
        id,
        Animation::new(d(duration)).with_easing(ease_out),
        move |this, delta| {
            let shift = offset_px * (1. - delta);
            this.opacity(delta).mt(px(shift)).mb(px(-shift))
        },
    )
}

/// Fades in while rising `offset_px`, `delay` later than its neighbours (a stagger): the
/// animation runs over `duration + delay` and stays still for the first `delay`.
pub fn enter_staggered<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    offset_px: f32,
    duration: Duration,
    delay: Duration,
) -> impl IntoElement {
    let total = d(duration + delay);
    let lead = delay.as_secs_f32() / (duration + delay).as_secs_f32().max(0.001);
    el.with_animation(id, Animation::new(total), move |this, delta| {
        let t = ((delta - lead) / (1. - lead).max(0.001)).clamp(0., 1.);
        let e = ease_out(t);
        let shift = offset_px * (1. - e);
        this.opacity(e).mt(px(shift)).mb(px(-shift))
    })
}

// ---- loops ---------------------------------------------------------------------------------------
//
// Loops that never end are GPU sprite animations (`Svg::with_timed_transformation`): the window
// paints them once and then only moves them in the scene it already has, at a capped rate. A
// loop through `with_animation` would draw the whole window again on every frame, for as long
// as the dot or the spinner is on screen (it was most of the idle CPU).

/// A filled circle, tinted by the text colour like any icon.
const DOT_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32"><circle cx="16" cy="16" r="16"/></svg>"#;

/// Status dot with an optional soft breathing halo when active.
pub fn pulse_dot(
    id: impl Into<ElementId>,
    size_px: f32,
    color: Hsla,
    active: bool,
) -> impl IntoElement {
    let halo_sz = size_px + 6.;
    let core =
        div()
            .size(px(size_px))
            .rounded_full()
            .bg(if active { color } else { color.opacity(0.45) });

    if !active {
        return div()
            .flex_shrink_0()
            .size(px(size_px))
            .flex()
            .items_center()
            .justify_center()
            .child(core)
            .into_any_element();
    }

    // Breathes between 14 % and 42 % and back once a period; reduced motion keeps it at 14 %.
    let _ = id.into();
    let halo = gpui_kit::svg()
        .data(DOT_SVG)
        .absolute()
        .size(px(halo_sz))
        .text_color(color)
        .with_timed_transformation(
            TimedTransformation::new(d(PULSE))
                .from(Transformation::alpha(0.14))
                .to(Transformation::alpha(0.42))
                .with_alpha_easing(Easing::EaseInOut)
                .alternate()
                .with_max_fps(24.),
        );

    div()
        .relative()
        .flex_shrink_0()
        .size(px(size_px))
        .flex()
        .items_center()
        .justify_center()
        .child(halo)
        .child(core)
        .into_any_element()
}

/// Continuously rotating Lucide `loader-circle` spinner.
pub fn spinner(id: impl Into<ElementId>, size_px: f32, color: Hsla) -> impl IntoElement {
    let _ = id.into();
    gpui_kit::svg()
        .path("icons/loader-circle.svg")
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
        .with_timed_transformation(
            TimedTransformation::rotation(d(SPIN), Transformation::default()).with_max_fps(40.),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_start_at_zero_end_at_one_and_never_turn_back() {
        for f in [ease_out, ease_in_out, ease_exit] {
            assert_eq!(f(0.), 0.);
            assert_eq!(f(1.), 1.);
            let mut last = 0.;
            for i in 1..=100 {
                let v = f(i as f32 / 100.);
                assert!(v + 1e-4 >= last, "{v} after {last}");
                last = v;
            }
        }
    }

    #[test]
    fn ease_out_is_quick_at_first_and_ease_in_out_is_symmetric() {
        assert!(ease_out(0.2) > 0.4, "{}", ease_out(0.2));
        assert!((ease_in_out(0.5) - 0.5).abs() < 0.02);
        assert!(ease_in_out(0.1) < 0.05);
    }

    #[test]
    fn the_bezier_matches_css_ease() {
        // CSS `ease` at half time is about 0.8024.
        let v = cubic_bezier(0.25, 0.1, 0.25, 1., 0.5);
        assert!((v - 0.8024).abs() < 0.005, "{v}");
    }

    #[test]
    fn a_retarget_starts_from_where_the_value_is() {
        let mut t = Tween::rest(0.);
        t.retarget(1., Duration::from_secs(3600), ease_out, false);
        let (v, moving) = t.now();
        assert!(moving && v < 0.01);
        t.retarget(0., Duration::from_secs(1), ease_out, false);
        assert!(t.from < 0.01 && t.to == 0.);
        t.retarget(1., Duration::from_secs(1), ease_out, true);
        assert_eq!(t.now(), (1., false));
    }

    #[test]
    fn slow_motion_stretches_durations() {
        set_slow(4.);
        assert_eq!(d(ms(100)), ms(400));
        set_slow(1.);
        assert_eq!(d(ms(100)), ms(100));
    }
}
