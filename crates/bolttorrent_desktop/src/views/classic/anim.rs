//! Classic's names for the shared motion of `crate::motion`: a row's hover, a progress bar, the
//! sidebar's highlight, the sort arrow, content that swaps in place. Each tween eases toward its
//! target between frames, starts a new target from where it is, and jumps with reduced motion.
//!
//! What Classic does not animate, on purpose: the selection of rows (a hundred times a day, and
//! by the keys), the size of the sidebar, the pane and the columns (GPUI would lay the table out
//! again every frame; the content fades in instead), the tabs' highlight.

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, App, ElementId, IntoElement, SharedString, Styled, Window,
};

use crate::motion;

/// Row hover.
pub const FADE: Duration = motion::HOVER;
/// Progress bars catching up with new data.
pub const GLIDE: Duration = motion::GLIDE;
/// The sidebar highlight and other things that move on screen.
pub const SLIDE: Duration = motion::MOVE;

/// The value under `id` this frame, easing out toward `target`: data catching up.
pub fn ease(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    target: f32,
    dur: Duration,
) -> f32 {
    motion::tween(window, cx, id, target, dur)
}

/// Something already on screen moving to `target` (the sidebar's highlight, the sort arrow
/// turning): in and out over `SLIDE`.
pub fn slide(window: &mut Window, cx: &mut App, id: impl Into<ElementId>, target: f32) -> f32 {
    motion::tween_with(window, cx, id, target, SLIDE, motion::ease_in_out)
}

/// 0..1 toward `on`: hover fades.
pub fn fade(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    on: bool,
    dur: Duration,
) -> f32 {
    motion::fade(window, cx, id, on, dur)
}

/// Where a highlight that comes and goes stands: it slides from item to item while it shows,
/// appears where it is wanted (it does not slide in from where it last was), and stays put
/// while it fades out. `at` is the wanted place, `None` when nothing is chosen; `shown` how
/// much of the highlight shows now.
pub fn place(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<SharedString>,
    at: Option<f32>,
    shown: f32,
) -> f32 {
    let id: SharedString = id.into();
    let last = window.use_keyed_state(
        ElementId::Name(format!("{id}-last").into()),
        cx,
        |_, _| None::<f32>,
    );
    let target = match at {
        Some(y) => {
            last.update(cx, |l, _| *l = Some(y));
            y
        }
        None => last.read(cx).unwrap_or(0.),
    };
    // Hidden, it is not anywhere yet: it shows up in place.
    if shown < 0.02 && at.is_some() {
        return motion::tween_unless(window, cx, ElementId::Name(id), target, SLIDE, true);
    }
    slide(window, cx, ElementId::Name(id), target)
}

/// Fades in once, without moving: content that swaps in place (a pane tab, the pane or the
/// sidebar shown again). A new `id` plays it again; reduced motion shows it at once.
pub fn fade_in<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    dur: Duration,
) -> impl IntoElement {
    el.with_animation(
        id,
        Animation::new(motion::d(dur)).with_easing(motion::ease_out),
        |this, v| this.opacity(v),
    )
}
