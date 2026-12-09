//! Values that ease toward their target between frames: a row's hover and selection, a
//! progress bar, the sidebar's highlight. Each keeps where it set off from and when, in
//! keyed element state, and asks for frames only while it moves. With reduced motion the
//! value jumps.

use std::time::{Duration, Instant};

use gpui_kit::{App, ElementId, Window};

use crate::motion::ease_out_cubic;

/// Row hover and selection.
pub const FADE: Duration = Duration::from_millis(120);
/// Progress bars and the sidebar highlight.
pub const GLIDE: Duration = Duration::from_millis(420);
pub const SLIDE: Duration = Duration::from_millis(220);

struct Tween {
    from: f32,
    to: f32,
    at: Instant,
    dur: Duration,
}

impl Tween {
    fn now(&self) -> (f32, bool) {
        let t = (self.at.elapsed().as_secs_f32() / self.dur.as_secs_f32().max(0.001)).min(1.);
        (
            self.from + (self.to - self.from) * ease_out_cubic(t),
            t < 1.,
        )
    }
}

/// The value under `id` this frame, on its way to `target`. A new target starts from where
/// the value is now, so a change in the middle of a move does not jump.
pub fn ease(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
) -> f32 {
    let still = cx.reduce_motion();
    let state = window.use_keyed_state(id, cx, |_, _| Tween {
        from: target,
        to: target,
        at: Instant::now() - dur,
        dur,
    });
    let (v, moving, to) = {
        let s = state.read(cx);
        let (v, moving) = s.now();
        (v, moving, s.to)
    };
    if (to - target).abs() > f32::EPSILON {
        let from = if still { target } else { v };
        state.update(cx, |s, _| {
            s.from = from;
            s.to = target;
            s.at = Instant::now();
            s.dur = dur;
        });
        if still {
            return target;
        }
        window.request_animation_frame();
        return v;
    }
    if still {
        return target;
    }
    if moving {
        window.request_animation_frame();
    }
    v
}

/// `ease` while `still` is false; while it is true (a drag holds the value) the value follows
/// its target at once, and the next move eases from where it was left.
pub fn ease_unless(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
    still: bool,
) -> f32 {
    if !still {
        return ease(window, cx, id, target, dur);
    }
    let state = window.use_keyed_state(id, cx, |_, _| Tween {
        from: target,
        to: target,
        at: Instant::now() - dur,
        dur,
    });
    state.update(cx, |s, _| {
        s.from = target;
        s.to = target;
        s.at = Instant::now() - dur;
    });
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
    ease(window, cx, id, if on { 1. } else { 0. }, dur)
}
