//! Classic's names for the shared tweens of `crate::motion`: a row's hover and selection, a
//! progress bar, the sidebar's highlight. Each eases toward its target between frames, starts a
//! new target from where it is, and jumps with reduced motion.

use std::time::Duration;

use gpui_kit::{App, ElementId, Window};

use crate::motion;

/// Row hover and selection.
pub const FADE: Duration = motion::HOVER;
/// Progress bars.
pub const GLIDE: Duration = motion::GLIDE;
/// The sidebar highlight and other things that move on screen.
pub const SLIDE: Duration = motion::MOVE;

/// The value under `id` this frame, on its way to `target`.
pub fn ease(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
) -> f32 {
    motion::tween(window, cx, id, target, dur)
}

/// `ease`, except that while `still` (a drag holds the value) it follows its target at once.
pub fn ease_unless(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
    still: bool,
) -> f32 {
    motion::tween_unless(window, cx, id, target, dur, still)
}

/// 0..1 toward `on`: hover and selection fades.
pub fn fade(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    on: bool,
    dur: Duration,
) -> f32 {
    motion::fade(window, cx, id, on, dur)
}
