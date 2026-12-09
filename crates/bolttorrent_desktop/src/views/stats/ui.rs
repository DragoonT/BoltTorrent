//! What the Statistics screen is built of, in either look: Tablo's tiles with big figures and
//! the one lime accent, or Classic's calm panels with Air green and Intake blue.

use gpui_kit::{
    Context, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _,
    px,
};

use crate::{
    prefs::Look,
    theme::{self, Palette, mix},
    views::hero,
};

use super::StatsView;

/// The colours and measures of one look.
#[derive(Clone, Copy)]
pub struct Skin {
    pub p: Palette,
    pub classic: bool,
    /// Air's colour and Intake's, in charts and legends.
    pub air: Hsla,
    pub intake: Hsla,
    /// Traffic of days that kept no split.
    pub unsplit: Hsla,
    /// What grew, what is best.
    pub accent: Hsla,
    /// The size of the big figures.
    pub fig: f32,
}

impl Skin {
    pub fn new(p: &Palette) -> Self {
        let classic = p.look == Look::Classic;
        // Paper's lime is black: the year grid's olive keeps it a colour on light Tablo.
        let lime = if p.dark {
            p.green
        } else {
            mix(gpui_kit::rgba(theme::DARK.green).into(), p.green, 0.52)
        };
        let (air, intake) = if classic {
            (p.green, p.blue)
        } else if p.dark {
            (lime, p.blue.opacity(0.62))
        } else {
            (lime, p.text.opacity(0.55))
        };
        Self {
            p: *p,
            classic,
            air,
            intake,
            unsplit: p.text_3.opacity(0.7),
            accent: if classic { p.green } else { lime },
            fig: if classic { 28. } else { 38. },
        }
    }

    /// A tile (Tablo) or a panel (Classic).
    pub fn panel(&self) -> Div {
        if self.classic {
            let p = &self.p;
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(6.))
                .px(px(14.))
                .py(px(12.))
                .rounded(theme::r(8.))
                .bg(if p.dark { p.bg_2 } else { p.surface })
                .border_1()
                .border_color(if p.dark { p.line } else { p.line_2 })
        } else {
            hero::tile(&self.p)
        }
    }

    /// A panel's title, a caption beside it and controls on the right.
    pub fn head(&self, title: &str, caption: Option<String>, right: Option<Div>) -> Div {
        let p = &self.p;
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .min_h(px(22.))
            .child(
                div()
                    .text_size(theme::fs(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .whitespace_nowrap()
                    .child(title.to_owned()),
            )
            .children(caption.map(|c| {
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(theme::fs(11.5))
                    .text_color(p.text_3)
                    .child(c)
            }))
            .child(div().flex_1())
            .children(right)
    }

    /// A line of quiet text where there is nothing to show yet.
    pub fn empty(&self, text: &str) -> Div {
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .text_center()
            .px(px(16.))
            .py(px(10.))
            .text_size(theme::fs(12.))
            .line_height(theme::fs(17.))
            .text_color(self.p.text_2)
            .child(text.to_owned())
    }

    /// A square of colour and a word: a legend.
    pub fn key(&self, color: Hsla, label: &str) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .text_size(theme::fs(11.5))
            .text_color(self.p.text_2)
            .whitespace_nowrap()
            .child(
                div()
                    .size(px(8.))
                    .rounded(theme::r(if self.classic { 2. } else { 2.5 }))
                    .bg(color),
            )
            .child(label.to_owned())
    }

    /// Text in tabular figures.
    pub fn tnum(&self) -> Div {
        div().font_features(theme::tnum())
    }

    /// A tab's colour for what it received: the same hue, lighter, so the part under the line
    /// reads as the other direction.
    pub fn down(&self, c: Hsla) -> Hsla {
        c.opacity(c.a * if self.classic { 0.62 } else { 0.78 })
    }
}

/// Choices side by side, one of them on: the period switch and the tabs of the panels.
/// `small` is the size inside a panel's title.
pub fn segmented(
    id: &'static str,
    labels: Vec<&'static str>,
    on: usize,
    small: bool,
    skin: &Skin,
    cx: &mut Context<StatsView>,
    pick: impl Fn(&mut StatsView, usize, &mut Context<StatsView>) + Clone + 'static,
) -> Div {
    let p = &skin.p;
    let (h, size, pad) = if small {
        (22., 11.5, 8.)
    } else {
        (28., 12.5, 12.)
    };
    let radius = if skin.classic { 6. } else { 9. };
    div()
        .flex()
        .flex_shrink_0()
        .gap(px(2.))
        .p(px(2.))
        .rounded(theme::r(radius + 2.))
        .map(|d| {
            if skin.classic {
                d.border_1().border_color(p.line_2)
            } else {
                d.bg(if small { p.raise_2 } else { p.bg_2 })
                    .when(!small, |d| d.border_1().border_color(p.line))
            }
        })
        .children(labels.into_iter().enumerate().map(|(i, label)| {
            let selected = i == on;
            let pick = pick.clone();
            let hover = p.text;
            div()
                .id(SharedString::from(format!("{id}-{i}")))
                .h(px(h))
                .px(px(pad))
                .flex()
                .items_center()
                .rounded(theme::r(radius))
                .text_size(theme::fs(size))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .text_color(if selected { p.text } else { p.text_2 })
                .when(selected, |d| {
                    if skin.classic {
                        d.bg(p.raise_3)
                    } else {
                        d.bg(p.menu).shadow(vec![gpui_kit::BoxShadow {
                            color: gpui_kit::black().opacity(if p.dark { 0.3 } else { 0.08 }),
                            offset: gpui_kit::point(px(0.), px(1.)),
                            blur_radius: px(3.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                    }
                })
                .when(!selected, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.text_color(hover))
                        .on_click(cx.listener(move |this, _, _, cx| pick(this, i, cx)))
                })
                .child(label)
                .into_any_element()
        }))
}

/// A row of a list inside a panel: a label, a value and a note under or beside it.
pub fn stat_row(label: &str, value: String, note: String, skin: &Skin) -> Div {
    let p = &skin.p;
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .min_h(px(26.))
        .text_size(theme::fs(12.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .text_color(p.text_2)
                .child(label.to_owned()),
        )
        .child(
            skin.tnum()
                .flex_shrink_0()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .whitespace_nowrap()
                .child(value),
        )
        .child(
            skin.tnum()
                .flex_shrink_0()
                .w(px(150.))
                .text_right()
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .text_size(theme::fs(11.5))
                .text_color(p.text_3)
                .child(note),
        )
}

/// A small floating card over a chart: the hover's tooltip.
pub fn bubble(skin: &Skin) -> Div {
    let p = &skin.p;
    div()
        .absolute()
        .flex()
        .flex_col()
        .gap(px(3.))
        .px(px(10.))
        .py(px(8.))
        .rounded(theme::r(if skin.classic { 6. } else { 10. }))
        .bg(p.menu)
        .border_1()
        .border_color(p.line_2)
        .shadow(p.shadow_sm())
        .text_size(theme::fs(11.5))
        .text_color(p.text_2)
        .whitespace_nowrap()
}

/// A line of a tooltip: a swatch (or none), a word and a value.
pub fn bubble_line(color: Option<Hsla>, label: &str, value: String, skin: &Skin) -> Div {
    let p = &skin.p;
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .size(px(7.))
                .rounded(theme::r(2.))
                .when_some(color, |d, c| d.bg(c)),
        )
        .child(div().flex_1().child(label.to_owned()))
        .child(
            skin.tnum()
                .ml(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(value),
        )
}
