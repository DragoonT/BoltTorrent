//! The controls of the drawer, drawn the way ui.tsx and app.css draw them: `.btn` in its
//! variants, `.ibtn`, `.chk`, `.seg`, `.select`, `.input`, the `h4` headings and the `.dt-kv`
//! list. (The list column has its own copies of a few of these; they are private to it.)

use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    AnyElement, AnyView, App, Div, Entity, FontWeight, Hsla, InteractiveElement as _,
    ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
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
    Ghost,
    Quiet,
}

/// `.btn` (`sm`: `.btn-sm`) with an optional icon before the label; `disabled` dims it and
/// drops the hover (the caller adds no click then).
pub fn button(
    id: impl Into<SharedString>,
    variant: Variant,
    sm: bool,
    g: Option<char>,
    label: impl Into<SharedString>,
    disabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let white = gpui_kit::white();
    let (bg, fg, hover_bg, hover_fg): (Hsla, Hsla, Hsla, Hsla) = match variant {
        Variant::Primary => (p.k, p.k_ink, mix(p.k, white, 0.88), p.k_ink),
        Variant::Ghost => (p.raise_2, p.text, p.raise_3, p.text),
        Variant::Quiet => (gpui_kit::transparent_black(), p.text_2, p.raise_2, p.text),
    };
    div()
        .id(id.into())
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
        .map(|this| {
            if disabled {
                this.opacity(0.45)
            } else {
                this.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            }
        })
        .when_some(g, |this, g| this.child(icon(g, 13.)))
        .child(label.into())
}

/// A glyph that takes the colour of the text around it.
pub fn icon(g: char, size: f32) -> Div {
    div()
        .flex_shrink_0()
        .font_family(theme::icon_font())
        .text_size(px(size))
        .line_height(px(size))
        .font_weight(FontWeight::NORMAL)
        .child(g.to_string())
}

/// `.ibtn`: a square button with a glyph (30 px; 26 px with an 11 px glyph in a file row).
pub fn icon_button(
    id: impl Into<SharedString>,
    g: char,
    small: bool,
    label: &str,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    div()
        .id(id.into())
        .flex_shrink_0()
        .size(px(if small { 26. } else { 30. }))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .child(icon(g, if small { 11. } else { 13. }))
        .tooltip(tip(label.to_owned()))
}

/// `.chk-box`: 18 px, the tab colour with a tick when on, a dash when partly on.
pub fn check_box(on: bool, mixed: bool, p: &Palette) -> Div {
    let filled = on || mixed;
    div()
        .flex_shrink_0()
        .size(px(18.))
        .rounded(px(4.))
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .map(|this| {
            if filled {
                this.bg(p.k).border_color(p.k).text_color(p.k_ink)
            } else {
                this.border_color(p.line_2)
                    .text_color(gpui_kit::transparent_black())
            }
        })
        .child(icon(
            if mixed && !on {
                glyph::MINIMIZE
            } else {
                glyph::CHECK
            },
            10.,
        ))
}

/// `.dt-body h4` (and `.to h4`): a small mono heading in capitals.
pub fn h4(text: &str, top: f32, p: &Palette) -> Div {
    div()
        .mt(px(top))
        .mb(px(8.))
        .font_family(theme::font_mono())
        .text_size(px(11.))
        .line_height(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(p.text_3)
        .child(text.to_uppercase())
}

/// `.cs`: a quiet note under a control.
pub fn note(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .mt(px(8.))
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `dl.dt-kv`: rows of a 120 px label and its value, a line under each.
pub fn kv_list(rows: Vec<(String, AnyElement)>, p: &Palette) -> Div {
    let mut dl = div().mt(px(14.)).flex().flex_col().gap(px(2.));
    for (k, v) in rows {
        dl = dl.child(
            div()
                .flex()
                .gap(px(12.))
                .py(px(5.))
                .border_b_1()
                .border_color(p.line)
                .text_size(px(13.))
                .line_height(px(18.6))
                .child(
                    div()
                        .w(px(120.))
                        .flex_shrink_0()
                        .text_color(p.text_3)
                        .child(k),
                )
                .child(div().flex_1().min_w_0().text_color(p.text).child(v)),
        );
    }
    dl
}

/// One button of `.seg`.
pub fn seg_button(
    id: impl Into<SharedString>,
    label: &str,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let hover_fg = p.text;
    div()
        .id(id.into())
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .px(px(8.))
        .py(px(5.))
        .rounded(px(6.))
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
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
        .child(label.to_owned())
}

/// `.seg`: the frame around its buttons.
pub fn seg(p: &Palette) -> Div {
    div()
        .flex()
        .p(px(3.))
        .gap(px(2.))
        .rounded(px(8.))
        .bg(p.raise_2)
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

/// A native `<select>` look: the chosen label and a chevron. `.select` (30 px, 13 px) or
/// `.ft-prio` (`small`: 24 px, 12 px, in the tab colour when `hi`).
pub fn select_box(
    id: impl Into<SharedString>,
    label: &str,
    small: bool,
    hi: bool,
    open: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (border, fg) = if open {
        (p.k, p.text)
    } else if hi {
        (
            super::ui::mix_over(p.k, gpui_kit::transparent_black(), 0.4),
            p.k,
        )
    } else if small {
        (p.line_2, p.text_2)
    } else {
        (p.line, p.text)
    };
    div()
        .id(id.into())
        .flex_shrink_0()
        .h(px(if small { 24. } else { 30. }))
        .pl(px(if small { 6. } else { 10. }))
        .pr(px(if small { 4. } else { 8. }))
        .rounded(px(6.))
        .border_1()
        .border_color(border)
        .bg(if small { p.raise } else { p.raise_2 })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .text_size(px(if small { 12. } else { 13. }))
        .font_weight(if small {
            FontWeight::NORMAL
        } else {
            FontWeight::SEMIBOLD
        })
        .text_color(fg)
        .cursor_pointer()
        .child(div().min_w_0().truncate().child(label.to_owned()))
        .child(icon(glyph::CHEVRON_DOWN, if small { 8. } else { 10. }).text_color(fg))
}

/// A popup list of choices under a select (`option`s), the current one ticked.
pub fn popup_card(id: impl Into<SharedString>, min_w: f32, p: &Palette) -> Stateful<Div> {
    div()
        .id(id.into())
        .occlude()
        .min_w(px(min_w))
        .flex()
        .flex_col()
        .p(px(4.))
        .bg(p.menu)
        .border_1()
        .border_color(p.line_2)
        .rounded(px(8.))
        .shadow(p.shadow_sm())
        .text_size(px(13.))
        .font_weight(FontWeight::NORMAL)
}

/// One choice of `popup_card`.
pub fn popup_item(
    id: impl Into<SharedString>,
    label: &str,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let hover = p.raise_2;
    div()
        .id(id.into())
        .w_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(5.))
        .text_color(p.text)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(
            div()
                .w(px(14.))
                .flex_shrink_0()
                .when(on, |s| s.child(icon(glyph::CHECK, 11.).text_color(p.k))),
        )
        .child(div().flex_1().whitespace_nowrap().child(label.to_owned()))
}

/// `.input`: a text box, the tab colour around it while it has the focus.
pub fn input(state: &Entity<InputState>, focused: bool, p: &Palette) -> Div {
    div()
        .w_full()
        .h(px(32.))
        .rounded(px(6.))
        .bg(p.raise_2)
        .border_1()
        .border_color(if focused { p.k } else { p.line_2 })
        .px(px(10.))
        .flex()
        .items_center()
        .text_size(px(13.))
        .text_color(p.text)
        .child(
            Input::new(state)
                .appearance(false)
                .bordered(false)
                .h(px(30.))
                .px_0()
                .text_size(px(13.)),
        )
}

/// `.input.to-ta`: the box to paste tracker addresses into. It is as high as a text box
/// and scrolls: app.css's `.input` comes after `.to-ta` and wins its height and font.
pub fn textarea(state: &Entity<TextareaState>, focused: bool, p: &Palette) -> Div {
    div()
        .w_full()
        .h(px(32.))
        .rounded(px(6.))
        .bg(p.raise_2)
        .border_1()
        .border_color(if focused { p.k } else { p.line_2 })
        .px(px(10.))
        .flex()
        .items_center()
        .text_size(px(13.))
        .text_color(p.text)
        .child(
            Textarea::new(state)
                .appearance(false)
                .bordered(false)
                .h(px(30.))
                .w_full(),
        )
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

/// The colour of a tone's bar (`--c` of `.row-*`).
pub fn tone_bar(p: &Palette, t: Tone) -> Hsla {
    match t {
        Tone::Green => p.green,
        Tone::Blue => p.blue,
        Tone::Gray => p.gray,
        Tone::Red => p.red,
    }
}

/// `color-mix(in srgb, a p, b)` the way CSS does it, with premultiplied alpha.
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
