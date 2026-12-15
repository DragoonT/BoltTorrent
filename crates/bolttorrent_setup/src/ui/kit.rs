//! The placeholder look's building blocks: the title bar, buttons, tick rows, the progress bar.
//! A picked concept replaces these (and the screens' layout) without touching the engine.

use gpui_kit::{
    Div, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    Stateful, Styled as _, WindowControlArea, div,
    prelude::FluentBuilder as _, px, relative, svg,
};

use super::theme::{INTER_DISPLAY, Palette, fs, glyph, icon_font, r};

pub const TITLE_H: f32 = 40.;

/// The app's mark until the new icon set lands: a rounded square with "Sb".
pub fn mark(p: &Palette, size: f32) -> Div {
    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded(r(size * 0.27))
        .bg(p.text)
        .text_color(p.bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(fs(size * 0.42))
        .font_weight(FontWeight::BOLD)
        .child("Sb")
}

fn caption(id: &'static str, g: char, area: WindowControlArea, close: bool, p: &Palette) -> Stateful<Div> {
    let (hover_bg, hover_fg): (Hsla, Hsla) = if close {
        (gpui_kit::rgb(0xc42b1c).into(), gpui_kit::white())
    } else {
        (p.raise_2, p.text)
    };
    div()
        .id(id)
        .w(px(46.))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .window_control_area(area)
        .child(
            div()
                .font_family(icon_font())
                .text_size(px(10.))
                .line_height(px(10.))
                .child(g.to_string()),
        )
}

/// The window has no OS frame: a bar to move it by, minimize and close.
pub fn title_bar(p: &Palette, title: &str) -> Div {
    div()
        .flex_shrink_0()
        .h(px(TITLE_H))
        .flex()
        .items_center()
        .child(
            div()
                .id("drag")
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(16.))
                .window_control_area(WindowControlArea::Drag)
                .child(mark(p, 18.))
                .child(
                    div()
                        .text_size(fs(12.5))
                        .text_color(p.text_2)
                        .child(title.to_owned()),
                ),
        )
        .child(caption("cap-min", glyph::MINIMIZE, WindowControlArea::Min, false, p))
        .child(caption("cap-close", glyph::CLOSE, WindowControlArea::Close, true, p))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Danger,
}

/// A button; the caller adds `.on_click`. A disabled one takes no clicks.
pub fn button(id: impl Into<SharedString>, label: &str, kind: Kind, enabled: bool, p: &Palette) -> Stateful<Div> {
    let (bg, fg, border) = match kind {
        Kind::Primary => (p.accent, p.accent_ink, p.accent),
        Kind::Secondary => (p.raise_2, p.text, p.line_2),
        Kind::Danger => (p.red, gpui_kit::white(), p.red),
    };
    let hover = match kind {
        Kind::Secondary => p.raise_3,
        _ => bg.opacity(0.88),
    };
    div()
        .id(id.into())
        .flex_shrink_0()
        .h(px(36.))
        .px(px(18.))
        .rounded(r(9.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .text_size(fs(13.5))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .when(enabled, |d| d.cursor_pointer().hover(move |s| s.bg(hover)))
        .when(!enabled, |d| d.opacity(0.45))
        .child(label.to_owned())
}

/// Tablo's round tick box.
pub fn tick(on: bool, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .size(px(18.))
        .rounded_full()
        .border(px(1.5))
        .border_color(if on { p.accent } else { p.text_3 })
        .when(on, |d| d.bg(p.accent))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| {
            d.child(
                svg()
                    .path("icons/check.svg")
                    .size(px(12.))
                    .text_color(p.accent_ink),
            )
        })
}

/// A row with a tick box, a label and a line under it; the caller adds `.on_click`.
pub fn tick_row(id: impl Into<SharedString>, on: bool, label: &str, hint: Option<&str>, p: &Palette) -> Stateful<Div> {
    let hover = p.raise;
    div()
        .id(id.into())
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(12.))
        .py(px(9.))
        .rounded(r(9.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(div().pt(px(1.)).child(tick(on, p)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(fs(13.5))
                        .text_color(p.text)
                        .child(label.to_owned()),
                )
                .when_some(hint, |d, h| {
                    d.child(
                        div()
                            .text_size(fs(12.))
                            .text_color(p.text_3)
                            .child(h.to_owned()),
                    )
                }),
        )
}

/// A choice on the maintenance page: a heading and a line, the whole row a button.
pub fn choice(id: &'static str, icon: &str, title: &str, text: &str, enabled: bool, p: &Palette) -> Stateful<Div> {
    let hover = p.raise_2;
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(16.))
        .py(px(12.))
        .rounded(r(11.))
        .border_1()
        .border_color(p.line)
        .bg(p.raise)
        .when(enabled, |d| d.cursor_pointer().hover(move |s| s.bg(hover)))
        .when(!enabled, |d| d.opacity(0.45))
        .child(
            svg()
                .path(format!("icons/{icon}.svg"))
                .size(px(20.))
                .text_color(p.text_2),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(fs(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text)
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_size(fs(12.5))
                        .text_color(p.text_2)
                        .child(text.to_owned()),
                ),
        )
        .child(
            svg()
                .path("icons/chevron-right.svg")
                .size(px(16.))
                .text_color(p.text_3),
        )
}

/// A plain bar, no motion: it moves only when the work does.
pub fn progress_bar(fraction: f32, p: &Palette) -> Div {
    div()
        .w_full()
        .h(px(6.))
        .rounded_full()
        .bg(p.raise_3)
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0., 1.)))
                .rounded_full()
                .bg(p.accent),
        )
}

pub fn heading(text: &str, p: &Palette) -> Div {
    div()
        .font_family(INTER_DISPLAY)
        .text_size(fs(24.))
        .line_height(fs(30.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text)
        .child(text.to_owned())
}

pub fn lead(text: &str, p: &Palette) -> Div {
    div()
        .text_size(fs(13.5))
        .line_height(fs(20.))
        .text_color(p.text_2)
        .child(text.to_owned())
}

/// Small grey text (a path, a version).
pub fn small(text: &str, p: &Palette) -> Div {
    div()
        .text_size(fs(12.))
        .line_height(fs(17.))
        .text_color(p.text_3)
        .child(text.to_owned())
}

/// Things worth knowing after a run (a file left for the next sign-in).
pub fn notes(notes: &[String], p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(notes.iter().map(|n| {
            div()
                .flex()
                .gap(px(8.))
                .child(
                    svg()
                        .path("icons/info.svg")
                        .size(px(14.))
                        .flex_shrink_0()
                        .text_color(p.amber),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(fs(12.))
                        .line_height(fs(17.))
                        .text_color(p.text_2)
                        .child(n.clone()),
                )
        }))
}

/// A screen: what the title bar says, the body and the buttons at the bottom.
pub struct Page {
    pub body: gpui_kit::AnyElement,
    /// Buttons on the left (a toggle, Back) and on the right (the main action last).
    pub left: Vec<gpui_kit::AnyElement>,
    pub right: Vec<gpui_kit::AnyElement>,
}

pub fn frame(page: Page, p: &Palette) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(title_bar(p, "BoltTorrent"))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .px(px(36.))
                .pt(px(14.))
                .pb(px(8.))
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(page.body),
        )
        .child(
            div()
                .flex_shrink_0()
                .h(px(68.))
                .px(px(24.))
                .border_t_1()
                .border_color(p.line)
                .bg(p.bg_2)
                .flex()
                .items_center()
                .gap(px(10.))
                .children(page.left)
                .child(div().flex_1())
                .children(page.right),
        )
}

pub fn any(e: impl IntoElement) -> gpui_kit::AnyElement {
    e.into_any_element()
}
