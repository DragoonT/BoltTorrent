//! The rows view (`Row`, `Copies`, `Progress` of List.tsx): one card per torrent with its state
//! bar, name, pills, story line, copies or progress, speed and the buttons that show on hover.

use std::collections::HashSet;

use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, Context, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, ParentElement as _, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px, relative,
};

use crate::{
    api::{Kind, StateName, Torrent},
    format::{bytes, percent, ratio, speed},
    i18n::{L, Lang, lang},
    motion,
    present::{Tone, content_glyph, copies, line, state_word, tone},
    theme::{self, Palette, glyph, mix},
};

use super::{
    Frame, ListView,
    sort::{paused_now, share_of},
    ui::{self, icon, icon_button, mix_over, state_pill, svg_icon_button, tag_pill, tip, tone_bar},
};

/// The look of a row or table line from its marks, in the order app.css settles them.
pub(super) struct Marks {
    pub selected: bool,
    pub picked: bool,
    pub hl: bool,
    pub dim: bool,
    pub ring: bool,
}

impl ListView {
    /// Click, double click and the right-click menu of a row or a table line.
    pub(super) fn row_events(
        &self,
        el: Stateful<gpui_kit::Div>,
        hash: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui_kit::Div> {
        let (h1, h2) = (hash.to_owned(), hash.to_owned());
        el.on_click(cx.listener(move |this, ev, window, cx| this.click_row(&h1, ev, window, cx)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    this.kbd = false;
                    this.select(Some(h2.clone()), cx);
                    this.open_row_menu(h2.clone(), ev.position, window, cx);
                }),
            )
    }

    pub(super) fn render_rows(
        &self,
        f: &Frame,
        picked: &HashSet<&str>,
        ring: bool,
        extra: Option<AnyElement>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut list = div()
            .id("list-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .gap(px(6.))
            // Room for the focus ring, taken back from the column (`.rows` padding/margin).
            .p(px(2.))
            .m(px(-2.));
        for t in &f.rows {
            let share = f.shares.as_ref().and_then(|s| s.get(&t.info_hash));
            let marks = Marks {
                selected: f.selected.as_deref() == Some(t.info_hash.as_str()),
                picked: picked.contains(t.info_hash.as_str()),
                hl: f.brush && share.is_some(),
                dim: f.brush && share.is_none(),
                ring: false,
            };
            let marks = Marks {
                ring: ring && marks.selected,
                ..marks
            };
            let amount = share
                .map(|s| if f.mode == Kind::Air { s.up } else { s.down })
                .unwrap_or(0);
            let queue_no = f.queue.get(&t.info_hash).copied();
            list = list.child(self.row(t, f.mode, &marks, amount, queue_no, p, cx));
        }
        list.children(extra).into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        t: &Torrent,
        mode: Kind,
        marks: &Marks,
        amount: u64,
        queue_no: Option<u32>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tn = tone(t);
        let c = tone_bar(p, tn);
        let paused = paused_now(t);
        let downloading = t.kind == Kind::Intake && t.state == StateName::Downloading;
        let sp = if downloading { t.down_bps } else { t.up_bps };
        let story = line(t, queue_no);
        let h = t.info_hash.clone();

        // `.row`, `.row:hover`, `.row.sel`, `.row.hl`, `.row.pk` and their light forms.
        let white = gpui_kit::white();
        let (mut bg, mut border) = (p.raise, p.line);
        if marks.selected {
            bg = if p.dark { p.raise_3 } else { white };
            border = if p.dark { p.line_2 } else { p.k.opacity(0.5) };
        }
        if marks.hl {
            bg = mix_over(p.k, p.raise, 0.10);
            border = p.k.opacity(0.4);
        }
        if marks.picked && (p.dark || !marks.selected) {
            bg = mix_over(p.k, p.raise, 0.12);
        }
        if marks.ring {
            border = p.k;
        }
        let plain = !marks.selected && !marks.picked && !marks.hl;
        let hover_bg = if p.dark { p.raise_2 } else { white };
        let mut shadows = Vec::new();
        if !p.dark {
            shadows.push(soft_shadow(1., 2., 0.05));
        }
        if marks.ring {
            shadows.push(gpui_kit::BoxShadow {
                color: p.k,
                offset: gpui_kit::point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: false,
            });
        }
        let light = !p.dark;

        let mut name_line = div().flex().items_center().gap(px(8.)).min_w_0().child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(t.name.clone()),
        );
        if marks.hl && amount > 0 {
            let what = if mode == Kind::Air {
                L("sent", "ушло")
            } else {
                L("received", "пришло")
            };
            name_line = name_line.child(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .px(px(8.))
                    .py(px(1.))
                    .rounded(px(10.))
                    .text_size(px(11.))
                    .text_color(p.text)
                    .bg(p.k.opacity(0.22))
                    .child(format!("{what} {}", bytes(amount))),
            );
        }
        if t.state != StateName::Seeding && t.state != StateName::Downloading {
            name_line = name_line.child(state_pill(state_word(t), tn, p));
        }
        if t.forced {
            name_line = name_line.child(state_pill(L("forced", "вне очереди"), Tone::Blue, p));
        }
        if let Some(cat) = &t.category {
            name_line = name_line.child(tag_pill(cat, true, p));
        }
        for tag in &t.tags {
            name_line = name_line.child(tag_pill(tag, false, p));
        }

        let story_color = if tn == Tone::Red {
            mix(p.red, p.text, 0.8)
        } else {
            p.text_2
        };
        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(name_line)
            .child(
                div()
                    .id(SharedString::from(format!("row-l-{h}")))
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(story_color)
                    .child(story.clone())
                    .tooltip(tip(story)),
            );

        let meter = if t.kind == Kind::Air && t.state != StateName::Checking {
            copies_meter(t, p)
        } else {
            progress_meter(t, tn, p)
        };

        let speed_el = div()
            .w(px(92.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_end()
            .whitespace_nowrap()
            .map(|s| {
                if sp > 0 {
                    s.font_weight(FontWeight::SEMIBOLD).text_color(p.text)
                } else {
                    s.font_weight(FontWeight::NORMAL).text_color(p.text_3)
                }
            })
            .when(sp > 0, |s| {
                s.child(
                    icon(if downloading { glyph::DOWN } else { glyph::UP }, 10.)
                        .mr(px(4.))
                        .text_color(c),
                )
            })
            .child(speed(sp));

        let show_actions = marks.selected;
        let (hp, hf, hd, hm) = (h.clone(), h.clone(), h.clone(), h.clone());
        let actions = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .px(px(3.))
            .py(px(2.))
            .rounded(px(8.))
            .bg(p.bg_2)
            .border_1()
            .border_color(p.line)
            .flex_shrink_0()
            .map(|s| {
                if show_actions {
                    s.opacity(1.)
                } else {
                    s.opacity(0.).group_hover("row", |s| s.opacity(1.))
                }
            })
            .child(
                icon_button(
                    SharedString::from(format!("row-pause-{h}")),
                    if paused { glyph::PLAY } else { glyph::PAUSE },
                    p,
                )
                .tooltip(tip(if paused {
                    L("Resume", "Продолжить")
                } else {
                    L("Pause", "Пауза")
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.select(Some(hp.clone()), cx);
                    if let Some(t) = this.model.read(cx).torrent(&hp).cloned() {
                        this.toggle_pause(&t, cx);
                    }
                })),
            )
            .child(
                icon_button(
                    SharedString::from(format!("row-folder-{h}")),
                    glyph::FOLDER,
                    p,
                )
                .tooltip(tip(L("Open folder", "Открыть папку")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.select(Some(hf.clone()), cx);
                    if let Some(t) = this.model.read(cx).torrent(&hf).cloned() {
                        this.reveal(&t, cx);
                    }
                })),
            )
            .child(
                svg_icon_button(
                    SharedString::from(format!("row-details-{h}")),
                    "panel-right",
                    p,
                )
                .tooltip(tip(L("Details (Enter)", "Подробнее (Enter)")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.model
                        .update(cx, |m, cx| m.open_details(Some(hd.clone()), None, cx));
                })),
            )
            .child(
                icon_button(SharedString::from(format!("row-more-{h}")), glyph::MORE, p)
                    .tooltip(tip(L("More", "Ещё")))
                    .on_click(
                        cx.listener(move |this, ev: &gpui_kit::ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.select(Some(hm.clone()), cx);
                            let at = ev.position();
                            this.open_row_menu(
                                hm.clone(),
                                gpui_kit::point(at.x, at.y + px(8.)),
                                window,
                                cx,
                            );
                        }),
                    ),
            );

        let kind_badge = div()
            .flex_shrink_0()
            .size(px(34.))
            .rounded(px(9.))
            .bg(c.opacity(if sp > 0 { 0.14 } else { 0.08 }))
            .border_1()
            .border_color(c.opacity(0.22))
            .flex()
            .items_center()
            .justify_center()
            .child(theme::icon(content_glyph(t.content), 15., c));

        let hover_line = p.line_2;
        let el = div()
            .id(SharedString::from(format!("row-{h}")))
            .group("row")
            .relative()
            .flex_shrink_0()
            .min_h(px(58.))
            .flex()
            .items_center()
            .gap(px(12.))
            .pl(px(16.))
            .pr(px(10.))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(bg)
            .border_1()
            .border_color(border)
            .shadow(shadows)
            .when(marks.dim, |s| s.opacity(0.45))
            .when(plain, move |s| {
                s.hover(move |s| {
                    let s = s.bg(hover_bg).border_color(hover_line);
                    if light {
                        s.shadow(vec![soft_shadow(1., 4., 0.1)])
                    } else {
                        s
                    }
                })
            })
            .child(
                div()
                    .absolute()
                    .left(px(4.))
                    .top(px(8.))
                    .bottom(px(8.))
                    .w(px(3.))
                    .rounded_full()
                    .bg(c),
            )
            .when(marks.picked, |s| {
                s.child(icon(glyph::CHECK, 12.).text_color(p.k).mr(px(-4.)))
            })
            .child(kind_badge)
            .child(text)
            .child(meter)
            .child(speed_el)
            .child(actions);
        self.row_events(el, &h, cx).into_any_element()
    }
}

/// `0 y blur rgba(15,23,32,a)`: the light theme's card shadow.
fn soft_shadow(y: f32, blur: f32, a: f32) -> gpui_kit::BoxShadow {
    let ink: Hsla = gpui_kit::rgb(0x0f1720).into();
    gpui_kit::BoxShadow {
        color: ink.opacity(a),
        offset: gpui_kit::point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }
}

/// Five cells, one per copy given away; the number says how many exactly (`Copies`).
fn copies_meter(t: &Torrent, p: &Palette) -> AnyElement {
    let c = copies(t);
    let title = match lang() {
        Lang::En => format!("Sent {}, {} of the size", bytes(t.uploaded_bytes), ratio(c)),
        Lang::Ru => format!(
            "Отдано {} — это {} от размера",
            bytes(t.uploaded_bytes),
            ratio(c)
        ),
    };
    let mut cells = div().flex().gap(px(3.));
    for i in 0..5 {
        let fill = (c - i as f64).clamp(0.0, 1.0) as f32;
        cells = cells.child(
            div()
                .w(px(16.))
                .h(px(8.))
                .rounded(px(2.))
                .bg(p.raise_3)
                .overflow_hidden()
                .child(div().h_full().w(relative(fill)).bg(p.green)),
        );
    }
    div()
        .id(SharedString::from(format!("copies-{}", t.info_hash)))
        .w(px(132.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(cells)
        .child(
            div()
                .text_size(px(12.))
                .map(|s| {
                    if c > 0.0 {
                        s.font_weight(FontWeight::SEMIBOLD).text_color(p.text)
                    } else {
                        s.font_weight(FontWeight::NORMAL).text_color(p.text_3)
                    }
                })
                .child(if c > 0.0 { ratio(c) } else { "0×".to_owned() }),
        )
        .tooltip(tip(title))
        .into_any_element()
}

/// The bar of how much is there, or, once done with a limit, how far to the limit (`Progress`).
fn progress_meter(t: &Torrent, tn: Tone, p: &Palette) -> AnyElement {
    let (share, seed) = share_of(t);
    let limit = t.ratio_limit.unwrap_or(0.0) as f64;
    let title = match seed {
        Some(_) => match lang() {
            Lang::En => format!("Shared {} of {}", ratio(copies(t)), ratio(limit)),
            Lang::Ru => format!("Роздано {} из {}", ratio(copies(t)), ratio(limit)),
        },
        None => percent(share),
    };
    let frac = seed.unwrap_or(share).clamp(0.0, 1.0) as f32;
    let checking = t.state == StateName::Checking;
    let fill = div()
        .relative()
        .h_full()
        .w(relative(frac))
        .rounded(px(3.))
        .bg(ui::tone_bar(p, tn))
        .overflow_hidden()
        .when(t.state == StateName::Downloading && frac > 0.02, |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(px(28.))
                    .rounded(px(3.))
                    .bg(gpui_kit::white().opacity(0.32))
                    .with_animation(
                        SharedString::from(format!("shim-{}", t.info_hash)),
                        Animation::new(motion::SHIMMER).repeat_synced(),
                        |s, delta| s.left(relative(delta * 1.4 - 0.3)),
                    ),
            )
        });
    let readout: AnyElement = if checking {
        div()
            .w(px(48.))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(4.))
            .whitespace_nowrap()
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.blue)
            .child(motion::spinner(
                SharedString::from(format!("chk-spin-{}", t.info_hash)),
                11.,
                p.blue,
            ))
            .child(percent(share))
            .into_any_element()
    } else {
        div()
            .w(px(48.))
            .flex()
            .justify_end()
            .whitespace_nowrap()
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text)
            .child(match seed {
                Some(_) => ratio(copies(t)),
                None => percent(share),
            })
            .into_any_element()
    };
    div()
        .id(SharedString::from(format!("prog-{}", t.info_hash)))
        .w(px(210.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .flex_1()
                .h(px(6.))
                .rounded(px(3.))
                .bg(p.raise_3)
                .overflow_hidden()
                .child(fill),
        )
        .child(readout)
        .tooltip(tip(title))
        .into_any_element()
}
