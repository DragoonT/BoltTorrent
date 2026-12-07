//! The pieces of Settings as app.css and features.css draw them: `.set-row`, `.set-sub`,
//! `.set-block`, `.set-check`, `.seg`, `.chip`, `.lim`, `.set-list` / `.set-item`,
//! `.set-empty`, `.ibtn`, `.btn-tint`, `.keys`.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    Div, Entity, FontWeight, Hsla, InteractiveElement as _, MouseButton, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    theme::{self, Palette, glyph},
    views::dialogs::{glyph_el, tip},
};

/// `.set-sub`: a small mono heading in capitals (`first`: the first child of `.set`).
pub fn sub(text: &str, first: bool, p: &Palette) -> Div {
    div()
        .mt(px(if first { 4. } else { 20. }))
        .mb(px(4.))
        .font_family(theme::font_mono())
        .text_size(px(11.))
        .line_height(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(p.text_3)
        .child(text.to_uppercase())
}

/// `.set-row`: a line of the section, its parts at the two ends, a hairline under it.
pub fn row(p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .py(px(12.))
        .border_b_1()
        .border_color(p.line)
}

/// `<b>` of a settings row.
pub fn title(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::BOLD)
        .text_color(p.text)
        .child(text.into())
}

/// `.set-row small`: the quiet line under a title, in `color` (`.set-err`, `.st-amber`).
pub fn small(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .mt(px(2.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(color)
        .child(text.into())
}

/// `.set-row > div:first-child`: the title and, under it, a line.
pub fn label(
    title_text: impl Into<SharedString>,
    line: Option<(SharedString, Hsla)>,
    p: &Palette,
) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(title(title_text, p))
        .when_some(line, |this, (t, c)| this.child(small(t, c)))
}

/// `.chk-box`: the 18 px tick box.
pub fn check_box(on: bool, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .size(px(18.))
        .rounded(px(4.))
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .map(|this| {
            if on {
                this.bg(p.k).border_color(p.k).text_color(p.k_ink)
            } else {
                this.border_color(p.line_2)
                    .text_color(gpui_kit::transparent_black())
            }
        })
        .child(glyph_el(glyph::CHECK, 10.))
}

/// `.chk` with `.set-check`: the box at the top of a bold title and its explanation (the box
/// sits 2 px down, level with the title's first line). Attach the click.
pub fn check_label(
    id: impl Into<SharedString>,
    on: bool,
    title_text: impl Into<SharedString>,
    text: Option<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    div()
        .id(id.into())
        .min_w_0()
        .flex()
        .items_start()
        .gap(px(10.))
        .cursor_pointer()
        .child(div().mt(px(1.)).child(check_box(on, p)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(title(title_text, p))
                .when_some(text, |this, t| {
                    this.child(
                        div()
                            .mt(px(2.))
                            .text_size(px(12.))
                            .line_height(px(16.8))
                            .text_color(p.text_3)
                            .child(t),
                    )
                }),
        )
}

/// `Toggle` of Settings.tsx: a `.set-row` holding one `.chk` with a title and a line.
pub fn toggle_row(check: Stateful<Div>, p: &Palette) -> Div {
    div()
        .py(px(12.))
        .border_b_1()
        .border_color(p.line)
        .child(check)
}

/// `.seg` (300 px wide in a settings row): the frame of a segmented choice.
pub fn seg(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .w(px(300.))
        .flex()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(8.))
        .bg(p.raise_2)
}

/// `.seg > button`; attach the click.
pub fn seg_item(
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    seg_item_inner(id, None, text, on, p)
}

/// `.seg > button` with a leading Lucide icon.
pub fn seg_item_icon(
    id: impl Into<SharedString>,
    svg: &'static str,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    seg_item_inner(id, Some(svg), text, on, p)
}

fn seg_item_inner(
    id: impl Into<SharedString>,
    svg: Option<&'static str>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let on_bg = if p.dark { p.raise_3 } else { gpui_kit::white() };
    let hover = p.text;
    div()
        .id(id.into())
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .py(px(5.))
        .px(px(8.))
        .rounded(px(6.))
        .whitespace_nowrap()
        .text_size(px(13.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .map(|this| {
            if on {
                this.bg(on_bg)
                    .text_color(p.text)
                    .shadow(vec![gpui_kit::BoxShadow {
                        color: gpui_kit::black().opacity(if p.dark { 0.2 } else { 0.12 }),
                        offset: gpui_kit::point(px(0.), px(1.)),
                        blur_radius: px(2.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
            } else {
                this.text_color(p.text_2)
                    .hover(move |s| s.text_color(hover))
                    .active(|s| s.opacity(0.84))
            }
        })
        .when_some(svg, |this, icon| {
            this.child(crate::theme::svg_icon_inherit(icon, 13.))
        })
        .child(text.into())
}

/// `.input` (`mono`: `.input-m`) of `width` (None: the whole width) around a text box. Clicks
/// inside it stay inside, so the card's click-to-blur does not take the focus back.
pub fn input_box(
    state: &Entity<InputState>,
    focused: bool,
    bad: bool,
    mono: bool,
    width: Option<f32>,
    height: f32,
    p: &Palette,
) -> Div {
    let size = if mono { 12. } else { 13. };
    let mut input = Input::new(state)
        .appearance(false)
        .bordered(false)
        .h(px(height - 2.))
        .px_0()
        .text_size(px(size));
    if mono {
        input = input.font_family(theme::font_mono());
    }
    div()
        .map(|this| match width {
            Some(w) => this.flex_shrink_0().w(px(w)),
            None => this.flex_1().min_w_0(),
        })
        .h(px(height))
        .rounded(px(6.))
        .bg(p.raise_2)
        .border_1()
        .border_color(if bad {
            p.red
        } else if focused {
            p.k
        } else {
            p.line_2
        })
        .px(px(10.))
        .flex()
        .items_center()
        .text_size(px(size))
        .text_color(p.text)
        .when(mono, |this| this.font_family(theme::font_mono()))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(input)
}

/// `.ibtn`: a 30 px glyph button with its label as a tooltip; attach the click.
pub fn icon_btn(
    id: impl Into<SharedString>,
    g: char,
    label: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    div()
        .id(id.into())
        .flex_shrink_0()
        .size(px(30.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .child(glyph_el(g, 13.))
        .tooltip(tip(label.into()))
}

/// `.btn.btn-sm.btn-tint`: the tab colour, quietly; attach the click.
pub fn tint_btn(
    id: impl Into<SharedString>,
    g: Option<char>,
    text: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    let (bg, fg, hover) = if p.dark {
        (p.k.opacity(0.15), p.k, p.k.opacity(0.24))
    } else {
        let white = gpui_kit::white();
        (
            theme::mix(p.k, white, 0.13),
            theme::mix(p.k, gpui_kit::black(), 0.75),
            theme::mix(p.k, white, 0.22),
        )
    };
    div()
        .id(id.into())
        .flex_shrink_0()
        .h(px(28.))
        .px(px(10.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .whitespace_nowrap()
        .text_size(px(12.))
        .line_height(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .when_some(g, |this, g| this.child(glyph_el(g, 13.)))
        .child(text.into())
}

/// `.chip` (`.sch-days .chip`: at least 42 px, centred); attach the click.
pub fn chip(
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    div()
        .id(id.into())
        .flex_shrink_0()
        .h(px(26.))
        .min_w(px(42.))
        .px(px(10.))
        .rounded(px(13.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .text_size(px(12.))
        .line_height(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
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
        .child(text.into())
}

/// `.cs`: a quiet paragraph (`lead`: `.set-lead`, 4 px above and under).
pub fn cs(text: impl Into<SharedString>, lead: bool, p: &Palette) -> Div {
    div()
        .mt(px(if lead { 4. } else { 8. }))
        .when(lead, |this| this.mb(px(4.)))
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `.set-block`: a label, a full-width line of controls and a line of explanation.
pub fn block(p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .py(px(12.))
        .border_b_1()
        .border_color(p.line)
}

/// `.set-block small`.
pub fn block_small(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(color)
        .child(text.into())
}

/// `.set-group`: a block with a list of its own.
pub fn group(p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .py(px(12.))
        .border_b_1()
        .border_color(p.line)
}

/// `.set-list` (`indent`: `.set-group > .set-list`, 28 px in, under a tick box).
pub fn list(indent: bool, p: &Palette) -> Div {
    div()
        .mt(px(10.))
        .when(indent, |this| this.ml(px(28.)))
        .flex()
        .flex_col()
        .border_1()
        .border_color(p.line)
        .rounded(px(8.))
        .overflow_hidden()
}

/// `.set-item`: one line of a list; `last` has no hairline under it.
pub fn item(last: bool, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_h(px(40.))
        .pt(px(4.))
        .pb(px(4.))
        .pr(px(6.))
        .pl(px(12.))
        .when(!last, |this| this.border_b_1().border_color(p.line))
}

/// `.set-item-t`: the bold line (cut with an ellipsis) and an optional quiet one.
pub fn item_text(
    b: impl Into<SharedString>,
    line: Option<SharedString>,
    mono: bool,
    p: &Palette,
) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .truncate()
                .text_size(px(13.))
                .line_height(px(18.))
                .map(|this| {
                    if mono {
                        this.font_family(theme::font_mono())
                    } else {
                        this.font_weight(FontWeight::SEMIBOLD)
                    }
                })
                .text_color(p.text)
                .child(b.into()),
        )
        .when_some(line, |this, s| {
            this.child(
                div()
                    .truncate()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(p.text_3)
                    .child(s),
            )
        })
}

/// `.set-none`: the line of an empty list.
pub fn none(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .px(px(12.))
        .py(px(10.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `.set-empty`: a dashed box with a glyph in the tab colour and a line.
pub fn empty(g: char, text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .mt(px(12.))
        .p(px(14.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_1()
        .border_dashed()
        .border_color(p.line_2)
        .rounded(px(10.))
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(p.text_2)
        .child(theme::icon(g, 13., p.k))
        .child(div().flex_1().min_w_0().child(text.into()))
}

/// `.set-bar`: a line of buttons under a list (`indent`: under a tick box).
pub fn bar(indent: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(12.))
        .when(indent, |this| this.pl(px(28.)))
}

/// `.keys dt` / `.keys dd`: one line of the shortcuts table.
pub fn key_line(keys: impl Into<SharedString>, what: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .flex()
        .gap(px(12.))
        .text_size(px(13.))
        .line_height(px(18.))
        .child(
            div()
                .flex_shrink_0()
                .w(px(200.))
                .font_family(theme::font_mono())
                .text_size(px(12.))
                .text_color(p.text_2)
                .child(keys.into()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(p.text_3)
                .child(what.into()),
        )
}
