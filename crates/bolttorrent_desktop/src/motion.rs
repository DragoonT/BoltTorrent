//! Shared motion tokens and GPU-accelerated animations (`AnimationExt` — respects
//! `reduce_motion` automatically).

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, ElementId, Hsla, IntoElement, ParentElement as _, Styled,
    Transformation, div, ease_out_quint, percentage, pulsating_between, px,
};

pub const FAST: Duration = Duration::from_millis(150);
pub const MEDIUM: Duration = Duration::from_millis(220);
pub const PANEL: Duration = Duration::from_millis(260);
pub const SMOKE: Duration = Duration::from_millis(180);
pub const PULSE: Duration = Duration::from_millis(2200);
pub const SPIN: Duration = Duration::from_millis(900);


pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1. - t.clamp(0., 1.);
    1. - u * u * u
}

/// Fades in while gliding upward by `offset_px` over `duration`.
pub fn enter_fade_slide_y<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    offset_px: f32,
    duration: Duration,
) -> impl IntoElement {
    el.with_animation(
        id,
        Animation::new(duration).with_easing(ease_out_quint()),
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
    let total = duration + delay;
    let lead = delay.as_secs_f32() / total.as_secs_f32().max(0.001);
    el.with_animation(id, Animation::new(total), move |this, delta| {
        let t = ((delta - lead) / (1. - lead).max(0.001)).clamp(0., 1.);
        let e = ease_out_cubic(t);
        let shift = offset_px * (1. - e);
        this.opacity(e).mt(px(shift)).mb(px(-shift))
    })
}

/// Grows a bar from nothing to its full height (the lime mark of the selected row).
pub fn grow_y<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    full: f32,
) -> impl IntoElement {
    el.with_animation(
        id,
        Animation::new(Duration::from_millis(160)).with_easing(ease_out_quint()),
        move |this, delta| {
            let h = full * delta;
            this.h(px(h)).mt(px((full - h) / 2.))
        },
    )
}

/// Slides a right-docked drawer smoothly in from the right edge.
pub fn enter_drawer<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
    offset_px: f32,
) -> impl IntoElement {
    el.with_animation(
        id,
        Animation::new(PANEL).with_easing(ease_out_quint()),
        move |this, delta| this.opacity(delta).mr(px(-offset_px * (1. - delta))),
    )
}

/// Smoothly fades a dimmed modal backdrop in.
pub fn enter_smoke<E: Styled + IntoElement + 'static>(
    el: E,
    id: impl Into<ElementId>,
) -> impl IntoElement {
    el.with_animation(
        id,
        Animation::new(SMOKE).with_easing(ease_out_cubic),
        |this, delta| this.opacity(delta),
    )
}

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

    let halo = div()
        .absolute()
        .size(px(halo_sz))
        .rounded_full()
        .bg(color)
        .with_animation(
            id,
            Animation::new(PULSE)
                .repeat_synced()
                .with_easing(pulsating_between(0.14, 0.42)),
            |this, alpha| this.opacity(alpha),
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
    gpui_kit::svg()
        .path("icons/loader-circle.svg")
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
        .with_animation(id, Animation::new(SPIN).repeat(), |this, delta| {
            this.with_transformation(Transformation::rotate(percentage(delta)))
        })
}
