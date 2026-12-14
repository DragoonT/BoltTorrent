//! The pieces of Settings as app.css and features.css draw them: `.set-row`, `.set-sub`,
//! `.set-block`, `.set-check`, `.seg`, `.chip`, `.lim`, `.set-list` / `.set-item`,
//! `.set-empty`, `.ibtn`, `.btn-tint`, `.keys`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    App, Bounds, Div, Entity, FontWeight, Hsla, InteractiveElement as _, MouseButton,
    ParentElement as _, Pixels, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, prelude::FluentBuilder as _, px,
};

use crate::{
    motion,
    theme::{self, Palette},
    views::dialogs::{glyph_el, tip},
};

/// `.set-sub`: sleek uppercase group label with a subtle accent dot.
pub fn sub(text: &str, first: bool, p: &Palette) -> Div {
    div()
        .mt(px(if first { 2. } else { 20. }))
        .mb(px(8.))
        .flex()
        .items_center()
        .gap(px(7.))
        .child(div().size(px(6.)).rounded_full().bg(p.k.opacity(0.8)))
        .child(
            div()
                .font_family(theme::font_mono())
                .text_size(theme::fs(11.))
                .line_height(theme::fs(12.))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_3)
                .child(text.to_uppercase()),
        )
}

fn card_surface(d: Div, p: &Palette) -> Div {
    let d = d
        .rounded(theme::r(12.))
        .bg(p.raise)
        .border_1()
        .border_color(p.line);
    if p.dark {
        d
    } else {
        d.shadow(vec![gpui_kit::BoxShadow {
            color: gpui_kit::black().opacity(0.035),
            offset: gpui_kit::point(px(0.), px(1.)),
            blur_radius: px(3.),
            spread_radius: px(0.),
            inset: false,
        }])
    }
}

/// Subtle pill badge indicating a setting takes effect after restart.
pub fn badge_restart(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .px(px(7.))
        .py(px(2.))
        .rounded(theme::r(5.))
        .bg(p.amber.opacity(if p.dark { 0.14 } else { 0.12 }))
        .border_1()
        .border_color(p.amber.opacity(0.30))
        .text_size(theme::fs(10.5))
        .line_height(theme::fs(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.amber)
        .whitespace_nowrap()
        .child(crate::i18n::L("Restart", "Перезапуск"))
}

/// `.set-row`: an elevated rounded setting card (`p.raise` + hairline border).
pub fn row(p: &Palette) -> Div {
    card_surface(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .px(px(16.))
            .py(px(13.))
            .mb(px(8.)),
        p,
    )
}

/// While a page of Settings is built: what the settings search asks for (lowercase), whether
/// a title has answered it yet, and where the first one was drawn.
struct Find {
    q: String,
    hit: bool,
    at: Rc<Cell<Option<Bounds<Pixels>>>>,
}

thread_local! {
    static FIND: RefCell<Option<Find>> = const { RefCell::new(None) };
}

/// The page about to be built marks the titles that hold `q` (lowercase; empty: none) and
/// tells `at` where the first of them was laid out.
pub fn find_begin(q: &str, at: Rc<Cell<Option<Bounds<Pixels>>>>) {
    FIND.with(|f| {
        *f.borrow_mut() = (!q.is_empty()).then(|| Find {
            q: q.to_owned(),
            hit: false,
            at,
        })
    });
}

/// The page is built: whether one of its titles held the search.
pub fn find_end() -> bool {
    FIND.with(|f| f.borrow_mut().take().is_some_and(|f| f.hit))
}

/// `<b>` of a settings row. A title that holds the settings search is in the tab colour, and
/// the first such title reports where it is (the page scrolls it into view).
pub fn title(text: impl Into<SharedString>, p: &Palette) -> Div {
    let text: SharedString = text.into();
    let mark = FIND.with(|f| {
        let mut f = f.borrow_mut();
        let f = f.as_mut()?;
        if !text.to_lowercase().contains(&f.q) {
            return None;
        }
        let first = !f.hit;
        f.hit = true;
        Some(first.then(|| f.at.clone()))
    });
    div()
        .relative()
        .text_size(theme::fs(13.5))
        .line_height(theme::fs(19.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if mark.is_some() { p.k } else { p.text })
        .child(text)
        .when_some(mark.flatten(), |this, at| {
            this.child(
                canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
        })
}

/// `.set-row small`: the quiet line under a title, in `color` (`.set-err`, `.st-amber`).
pub fn small(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .mt(px(2.))
        .text_size(theme::fs(12.))
        .line_height(theme::fs(16.))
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
    theme::check_box(on, false, p)
}

/// Animated 38×22 pill toggle switch keyed by `id`: slides smoothly over `motion::TOGGLE`
/// (160ms ease-out) and jumps under reduced motion.
pub fn switch_at(
    id: impl Into<SharedString>,
    on: bool,
    p: &Palette,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let key = SharedString::from(format!("sw-{}", id.into()));
    let t = motion::tween(window, cx, key, if on { 1. } else { 0. }, motion::TOGGLE);
    switch_with_t(t, p)
}

fn switch_with_t(t: f32, p: &Palette) -> Div {
    let t = t.clamp(0., 1.);
    let off_knob = if p.dark { p.text_2 } else { gpui_kit::white() };
    let off_track = if p.dark { p.raise_3 } else { p.line_2 };
    let knob = theme::mix(p.k_ink, off_knob, t);
    let track = theme::mix(p.k, off_track, t);
    let border = theme::mix(p.k, p.line_2, t);
    div()
        .flex_shrink_0()
        .w(px(38.))
        .h(px(22.))
        .p(px(3.))
        .rounded_full()
        .bg(track)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .child(
            div()
                .ml(px(t * 16.))
                .size(px(14.))
                .rounded_full()
                .bg(knob)
                .shadow(vec![gpui_kit::BoxShadow {
                    color: gpui_kit::black().opacity(0.28),
                    offset: gpui_kit::point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }]),
        )
}

/// Full-width clickable switch row label: title & explanation on the left, animated pill switch on right.
pub fn check_label(
    id: impl Into<SharedString>,
    on: bool,
    title_text: impl Into<SharedString>,
    text: Option<SharedString>,
    p: &Palette,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    // Hover and press darken the border a step each.
    let (hover, press) = (p.line_2, p.text_3);
    div()
        .id(id.clone())
        .min_w_0()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .px(px(16.))
        .py(px(13.))
        .rounded(theme::r(12.))
        .bg(p.raise)
        .border_1()
        .border_color(p.line)
        .when(!p.dark, |d| {
            d.shadow(vec![gpui_kit::BoxShadow {
                color: gpui_kit::black().opacity(0.035),
                offset: gpui_kit::point(px(0.), px(1.)),
                blur_radius: px(3.),
                spread_radius: px(0.),
                inset: false,
            }])
        })
        .cursor_pointer()
        .hover(move |s| s.border_color(hover))
        .active(move |s| s.border_color(press))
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
                            .text_size(theme::fs(12.))
                            .line_height(theme::fs(16.8))
                            .text_color(p.text_3)
                            .child(t),
                    )
                }),
        )
        .child(switch_at(id, on, p, window, cx))
}

/// `Toggle` of Settings.tsx: spacing wrapper around the elevated interactive switch card.
pub fn toggle_row(check: Stateful<Div>, _p: &Palette) -> Div {
    div().mb(px(8.)).child(check)
}

/// How much the user's text size enlarges body text: 1 at 100 %, 1.25 at 125 %.
pub fn text_scale() -> f32 {
    f32::from(theme::fs(13.)) / 13.
}

/// `.seg` (300 px wide in a settings row): the frame of a segmented choice.
pub fn seg(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .min_w(px(300.))
        .flex()
        .gap(px(2.))
        .p(px(3.))
        .rounded(theme::r(8.))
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
    // A press shows a hint of the picked segment's panel.
    let press = on_bg.opacity(0.5);
    div()
        .id(id.into())
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .py(px(5.))
        .px(px(8.))
        .rounded(theme::r(5.))
        .whitespace_nowrap()
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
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
                    .active(move |s| s.text_color(hover).bg(press))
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
        .text_size(theme::fs(size));
    if mono {
        input = input.font_family(theme::font_mono());
    }
    div()
        .map(|this| match width {
            Some(w) => this.flex_shrink_0().w(px(w)),
            None => this.flex_1().min_w_0(),
        })
        .h(px(height))
        .rounded(theme::r(7.))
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
        .text_size(theme::fs(size))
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
        .rounded(theme::r(6.))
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
    tint_btn_if(id, g, text, true, p)
}

/// `tint_btn`, quiet (half seen, no pointer, no hover) when there is nothing to do; attach the
/// click only when `enabled`.
pub fn tint_btn_if(
    id: impl Into<SharedString>,
    g: Option<char>,
    text: impl Into<SharedString>,
    enabled: bool,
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
        .rounded(theme::r(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .whitespace_nowrap()
        .text_size(theme::fs(12.))
        .line_height(theme::fs(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(bg)
        .text_color(fg)
        .map(|this| {
            if enabled {
                this.cursor_pointer().hover(move |s| s.bg(hover))
            } else {
                this.opacity(0.5)
            }
        })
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
        .rounded(theme::r(13.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .text_size(theme::fs(12.))
        .line_height(theme::fs(12.))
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
        .text_size(theme::fs(12.))
        .line_height(theme::fs(17.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `.set-block`: an elevated card containing a label, controls, and explanation.
pub fn block(p: &Palette) -> Div {
    card_surface(
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(16.))
            .py(px(13.))
            .mb(px(8.)),
        p,
    )
}

/// `.set-block small`.
pub fn block_small(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(theme::fs(12.))
        .line_height(theme::fs(16.))
        .text_color(color)
        .child(text.into())
}

/// `.set-group`: an elevated card holding a list of its own.
pub fn group(p: &Palette) -> Div {
    card_surface(
        div()
            .flex()
            .flex_col()
            .px(px(16.))
            .py(px(13.))
            .mb(px(8.)),
        p,
    )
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
        .rounded(theme::r(8.))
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
                .text_size(theme::fs(13.))
                .line_height(theme::fs(18.))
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
                    .text_size(theme::fs(12.))
                    .line_height(theme::fs(16.))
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
        .text_size(theme::fs(12.))
        .line_height(theme::fs(16.))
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
        .rounded(theme::r(10.))
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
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

/// Tactile keyboard chord rendered as discrete rounded `<kbd>` keycaps.
pub fn kbd_chord(keys: &str, p: &Palette) -> Div {
    let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
    for (gi, group) in keys.split(',').enumerate() {
        if gi > 0 {
            row = row.child(
                div()
                    .text_size(theme::fs(11.))
                    .text_color(p.text_3)
                    .child(","),
            );
        }
        let mut g_div = div().flex().items_center().gap(px(4.));
        for (ai, alt) in group.split('/').enumerate() {
            if ai > 0 {
                g_div = g_div.child(
                    div()
                        .text_size(theme::fs(11.))
                        .text_color(p.text_3)
                        .child("/"),
                );
            }
            let mut chord = div().flex().items_center().gap(px(3.));
            for (ki, key) in alt.trim().split('+').enumerate() {
                if ki > 0 {
                    chord = chord.child(
                        div()
                            .text_size(theme::fs(10.))
                            .text_color(p.text_3)
                            .child("+"),
                    );
                }
                chord = chord.child(
                    div()
                        .px(px(7.))
                        .py(px(3.))
                        .rounded(theme::r(6.))
                        .bg(p.raise_2)
                        .border_1()
                        .border_color(p.line_2)
                        .shadow(vec![gpui_kit::BoxShadow {
                            color: gpui_kit::black().opacity(if p.dark { 0.35 } else { 0.10 }),
                            offset: gpui_kit::point(px(0.), px(1.)),
                            blur_radius: px(0.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                        .font_family(theme::font_mono())
                        .text_size(theme::fs(11.))
                        .line_height(theme::fs(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(key.trim().to_owned()),
                );
            }
            g_div = g_div.child(chord);
        }
        row = row.child(g_div);
    }
    row
}

/// `.keys dt` / `.keys dd`: one shortcut card row with description + visual keycaps.
pub fn key_line(keys: impl Into<SharedString>, what: impl Into<SharedString>, p: &Palette) -> Div {
    let keys_str: SharedString = keys.into();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .px(px(14.))
        .py(px(9.))
        .border_b_1()
        .border_color(p.line)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(theme::fs(13.))
                .text_color(p.text_2)
                .child(what.into()),
        )
        .child(kbd_chord(keys_str.as_ref(), p))
}
