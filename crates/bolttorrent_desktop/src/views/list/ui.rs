//! The small controls of the list column, drawn the way ui.tsx and app.css draw them: `.btn`
//! in its variants, `.ibtn`, `.chip`, `.seg`, `.select`, the state and tag pills.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    AnyView, App, Div, FontWeight, Hsla, InteractiveElement as _, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    present::Tone,
    theme::{self, Palette, glyph, mix},
};

/// A tooltip with one line of text (the `title` of the React buttons).
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Tint,
    Ghost,
    Quiet,
}

/// `.btn` (`sm`: `.btn-sm`), with an optional icon before the label.
pub fn button(
    id: impl Into<SharedString>,
    variant: Variant,
    sm: bool,
    g: Option<char>,
    label: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    let white = gpui_kit::white();
    let black = gpui_kit::black();
    let (bg, fg, hover_bg, hover_fg): (Hsla, Hsla, Hsla, Hsla) = match variant {
        Variant::Primary => (p.k, p.k_ink, mix(p.k, white, 0.88), p.k_ink),
        Variant::Tint if p.dark => (p.k.opacity(0.15), p.k, p.k.opacity(0.24), p.k),
        Variant::Tint => {
            let fg = mix(p.k, black, 0.75);
            (mix(p.k, white, 0.13), fg, mix(p.k, white, 0.22), fg)
        }
        Variant::Ghost => (p.raise_2, p.text, p.raise_3, p.text),
        Variant::Quiet => (gpui_kit::transparent_black(), p.text_2, p.raise_2, p.text),
    };
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex_shrink_0()
        .h(px(if sm { 28. } else { 32. }))
        .px(px(if sm { 10. } else { 14. }))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .whitespace_nowrap()
        .text_size(px(if sm { 12. } else { 13. }))
        .line_height(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .when(variant == Variant::Ghost, |this| {
            this.border_1().border_color(p.line)
        })
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(|s| s.opacity(0.82))
        .when_some(g, |this, g| this.child(icon(g, 13.)))
        .child(label.into())
}

/// A vector glyph that takes the colour of the text around it.
pub fn icon(g: char, size: f32) -> Div {
    theme::icon_inherit(g, size)
}

/// `.ibtn`: a 30 px square button with a glyph.
pub fn icon_button(id: impl Into<SharedString>, g: char, p: &Palette) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex_shrink_0()
        .size(px(30.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(|s| s.opacity(0.82))
        .child(icon(g, 13.))
}

/// `.ibtn`: a 30 px square button with a named Lucide SVG icon.
pub fn svg_icon_button(
    id: impl Into<SharedString>,
    name: &'static str,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex_shrink_0()
        .size(px(30.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(|s| s.opacity(0.82))
        .child(theme::svg_icon_inherit(name, 13.))
}

/// `.chip`: a filter with its count.
pub fn chip(
    id: impl Into<SharedString>,
    label: &str,
    n: usize,
    on: bool,
    bad: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    let num = if bad {
        p.red
    } else if on {
        p.text_2
    } else {
        p.text_3
    };
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex_shrink_0()
        .h(px(26.))
        .px(px(10.))
        .rounded(px(13.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .border_1()
        .cursor_pointer()
        .active(|s| s.opacity(0.84))
        .map(|this| {
            if on {
                this.bg(p.raise_3)
                    .text_color(p.text)
                    .border_color(gpui_kit::transparent_black())
            } else {
                this.text_color(p.text_2)
                    .border_color(p.line_2)
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            }
        })
        .child(label.to_owned())
        .child(div().text_color(num).child(n.to_string()))
}

/// One button of `.seg.seg-sm`.
pub fn seg_button(
    id: impl Into<SharedString>,
    g: char,
    label: &str,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let hover_fg = p.text;
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .px(px(10.))
        .py(px(3.))
        .rounded(px(6.))
        .text_size(px(12.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .active(|s| s.opacity(0.84))
        .map(|this| {
            if on {
                let this = this.text_color(p.text);
                if p.dark {
                    this.bg(p.raise_3).shadow(vec![small_shadow(0.2)])
                } else {
                    this.bg(gpui_kit::white()).shadow(vec![small_shadow(0.12)])
                }
            } else {
                this.text_color(p.text_2)
                    .hover(move |s| s.text_color(hover_fg))
            }
        })
        .child(icon(g, 12.))
        .child(label.to_owned())
}

/// `0 1px 2px rgba(0,0,0,a)`.
pub fn small_shadow(a: f32) -> gpui_kit::BoxShadow {
    gpui_kit::BoxShadow {
        color: gpui_kit::black().opacity(a),
        offset: gpui_kit::point(px(0.), px(1.)),
        blur_radius: px(2.),
        spread_radius: px(0.),
        inset: false,
    }
}

/// `.select` inside `.sortsel`: the chosen label and a chevron; `width` fits the longest
/// choice, as a native select does.
pub fn select_box(
    id: impl Into<SharedString>,
    label: &str,
    width: f32,
    open: bool,
    p: &Palette,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    div()
        .id(id)
        .flex_shrink_0()
        .w(px(width))
        .h(px(28.))
        .pl(px(8.))
        .pr(px(6.))
        .rounded(px(6.))
        .border_1()
        .border_color(if open { p.k } else { p.line })
        .bg(p.raise_2)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text)
        .cursor_pointer()
        .child(div().min_w_0().truncate().child(label.to_owned()))
        .child(icon(glyph::CHEVRON_DOWN, 9.).text_color(p.text_2))
}

/// The text colour of a tone (`.st-*`).
pub fn tone_text(p: &Palette, t: Tone) -> Hsla {
    match t {
        Tone::Green => p.green,
        Tone::Blue => p.blue,
        Tone::Gray => p.text_2,
        Tone::Red => p.red,
    }
}

/// The colour of a tone's bar (`--c` of `.row-*`, `.pb-*`).
pub fn tone_bar(p: &Palette, t: Tone) -> Hsla {
    match t {
        Tone::Green => p.green,
        Tone::Blue => p.blue,
        Tone::Gray => p.gray,
        Tone::Red => p.red,
    }
}

/// `.row-st`: the state word as a small pill.
pub fn state_pill(text: &str, t: Tone, p: &Palette) -> Div {
    let bg = match t {
        Tone::Red => p.red.opacity(0.14),
        Tone::Blue => p.blue.opacity(0.14),
        _ => p.raise_2,
    };
    pill(text, bg, tone_text(p, t))
        .font_weight(FontWeight::SEMIBOLD)
        .px(px(7.))
}

/// `.row-tag` (`cat`: `.row-cat`, in the tab's colour).
pub fn tag_pill(text: &str, cat: bool, p: &Palette) -> Div {
    if cat {
        pill(text, p.k.opacity(0.12), p.k).px(px(6.))
    } else {
        pill(text, p.raise_2, p.text_2).px(px(6.))
    }
}

fn pill(text: &str, bg: Hsla, fg: Hsla) -> Div {
    div()
        .flex_shrink_0()
        .h(px(18.))
        .rounded(px(9.))
        .flex()
        .items_center()
        .whitespace_nowrap()
        .text_size(px(11.))
        .line_height(px(18.))
        .bg(bg)
        .text_color(fg)
        .child(text.to_owned())
}

/// `color-mix(in srgb, a p, b)` the way CSS does it, with premultiplied alpha: a tab colour
/// over a see-through `--raise` stays a tint of that colour.
pub fn mix_over(a: Hsla, b: Hsla, p: f32) -> Hsla {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    let q = 1.0 - p;
    let alpha = a.a * p + b.a * q;
    if alpha <= 0.0 {
        return gpui_kit::transparent_black();
    }
    let ch = |x: f32, y: f32| (x * a.a * p + y * b.a * q) / alpha;
    Hsla::from(gpui_kit::Rgba {
        r: ch(a.r, b.r),
        g: ch(a.g, b.g),
        b: ch(a.b, b.b),
        a: alpha,
    })
}
