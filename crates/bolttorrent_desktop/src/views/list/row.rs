//! The rows view (`Row` of List.tsx, Tablo): one line per torrent in a single panel, with its
//! state icon, name and tags, a story line, a solid strip (the pieces while it downloads, the
//! copies given away in Air), the number, and the speed or the round buttons.

use std::collections::HashSet;

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Kind, StateName, Torrent},
    format::{bytes, percent, ratio, speed},
    i18n::{L, Lang, lang},
    motion,
    present::{Tone, copies, line, tone},
    theme::{Palette, glyph},
    views::tablo::{
        meters::{self, BarStyle},
        state_icon,
    },
};

use super::{
    Frame, ListView,
    sort::{paused_now, share_of},
    ui::{icon_button, mix_over, state_pill, tag_pill, tip},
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_rows(
        &self,
        f: &Frame,
        picked: &HashSet<&str>,
        ring: bool,
        extra: Option<AnyElement>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut list = div()
            .id("list-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col();
        let n = f.rows.len();
        for (i, t) in f.rows.iter().enumerate() {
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
            let edge = (i == 0, i + 1 == n);
            list = list.child(self.row(t, f.mode, &marks, amount, queue_no, edge, p, window, cx));
        }
        // Tablo: one panel for all the rows, a hairline between them.
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .rounded(crate::theme::r(16.))
            .border_1()
            .border_color(p.line)
            .bg(p.bg_2)
            .child(list.children(extra))
            .into_any_element()
    }

    /// The piece cells of a row's strip: the real map while it downloads, full once done.
    fn strip_cells(&self, t: &Torrent, n: usize) -> Vec<f32> {
        if t.finished || (t.kind == Kind::Air && t.state != StateName::Checking) {
            return vec![1.; n];
        }
        if t.state == StateName::Checking {
            return meters::cells_from_left(t.check_fraction.unwrap_or(0.), n);
        }
        match self.haves.get(&t.info_hash) {
            Some(h) if h.pieces > 0 => meters::cells_of(h, n),
            _ => {
                let share = if t.selected_bytes > 0 {
                    t.progress_bytes as f32 / t.selected_bytes as f32
                } else {
                    0.
                };
                meters::cells_from_left(share, n)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        t: &Torrent,
        mode: Kind,
        marks: &Marks,
        amount: u64,
        queue_no: Option<u32>,
        (first, last): (bool, bool),
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tn = tone(t);
        let paused = paused_now(t);
        let downloading = t.kind == Kind::Intake && t.state == StateName::Downloading;
        let sp = if downloading { t.down_bps } else { t.up_bps };
        let story = line(t, queue_no);
        let h = t.info_hash.clone();

        // The selected row is a shade lighter with a lime mark on its left edge.
        let mut bg = gpui_kit::transparent_black();
        if marks.selected {
            bg = p.menu;
        }
        if marks.hl {
            bg = mix_over(p.k, p.bg_2, 0.08);
        }
        if marks.picked {
            bg = mix_over(p.k, p.bg_2, 0.11);
        }
        let plain = !marks.selected && !marks.picked && !marks.hl;
        let hover_bg = p.raise;

        let icon_c = if tn == Tone::Red {
            p.red
        } else if sp > 0 || t.state == StateName::Checking {
            p.text
        } else {
            p.text_3
        };
        let state_mark = div()
            .w(px(18.))
            .flex()
            .justify_center()
            .flex_shrink_0()
            .child(state_icon(t.state, 15., icon_c));

        let mut name_line = div().flex().items_center().gap(px(7.)).min_w_0().child(
            div()
                .min_w_0()
                .truncate()
                .text_size(crate::theme::fs(13.5))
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
                    .px(px(7.))
                    .rounded(crate::theme::r(5.))
                    .text_size(crate::theme::fs(10.5))
                    .line_height(crate::theme::fs(17.))
                    .text_color(p.k_ink)
                    .bg(p.k)
                    .child(format!("{what} {}", bytes(amount))),
            );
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

        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(name_line)
            .child(
                div()
                    .id(SharedString::from(format!("row-l-{h}")))
                    .min_w_0()
                    .truncate()
                    .text_size(crate::theme::fs(12.))
                    .line_height(crate::theme::fs(16.))
                    .text_color(if tn == Tone::Red { p.red } else { p.text_3 })
                    .child(story.clone())
                    .tooltip(tip(story)),
            );

        // The strip: pieces while it downloads, copies given away in Air.
        let miss = p.piece_miss;
        // The strip sits in a box as high as the row's text, centred, so the tooltip has room.
        let meter: AnyElement = if t.kind == Kind::Air && t.state != StateName::Checking {
            div()
                .id(SharedString::from(format!("copies-{h}")))
                .w(px(STRIP_W))
                .py(px(10.))
                .flex_shrink_0()
                .child(meters::copies(copies(t) as f32, 5, 4., STRIP_H, p.text, miss).w_full())
                .tooltip(tip(copies_title(t)))
                .into_any_element()
        } else {
            let cells = self.strip_cells(t, STRIP_CELLS);
            let strip = meters::piece_bar(
                SharedString::from(format!("strip-{h}")),
                cells,
                BarStyle {
                    flash: downloading.then_some(p.k),
                    ..BarStyle::line(STRIP_H, p.text, miss)
                },
                window,
                cx,
            )
            .w_full();
            div()
                .id(SharedString::from(format!("prog-{h}")))
                .w(px(STRIP_W))
                .py(px(10.))
                .flex_shrink_0()
                .when(
                    matches!(t.state, StateName::Paused | StateName::Queued),
                    |d| d.opacity(0.55),
                )
                .child(strip)
                .tooltip(tip(progress_title(t)))
                .into_any_element()
        };

        let (share, seed) = share_of(t);
        let shares_now =
            t.state != StateName::Checking && (t.kind == Kind::Air || t.finished || seed.is_some());
        let pct = if shares_now {
            ratio(copies(t))
        } else {
            percent(share)
        };
        let pct_el = div()
            .w(px(48.))
            .flex_shrink_0()
            .flex()
            .justify_end()
            .whitespace_nowrap()
            .text_size(crate::theme::fs(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.text_2)
            .child(pct);

        let speed_text = if sp > 0 {
            format!("{} {}", if downloading { "↓" } else { "↑" }, speed(sp))
        } else if paused {
            L("paused", "пауза").to_owned()
        } else {
            "—".to_owned()
        };
        let selected = marks.selected;
        let speed_el = div()
            .absolute()
            .right_0()
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .text_size(crate::theme::fs(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if sp > 0 { p.text } else { p.text_3 })
            .map(|s| {
                if selected {
                    s.opacity(0.)
                } else {
                    s.group_hover("row", |s| s.opacity(0.))
                }
            })
            .child(speed_text);

        let (hp, hf, hm) = (h.clone(), h.clone(), h.clone());
        let actions = div()
            .absolute()
            .right_0()
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .gap(px(4.))
            .map(|s| {
                if selected {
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
        let slot = div()
            .relative()
            .w(px(104.))
            .h(px(30.))
            .flex_shrink_0()
            .child(speed_el)
            .child(actions);

        // The height follows the density (theme::row_h); the selection mark stays centred.
        let row_h = crate::theme::row_h(52.);
        let top = (row_h - 28.) / 2.;
        let el = div()
            .id(SharedString::from(format!("row-{h}")))
            .group("row")
            .relative()
            .flex_shrink_0()
            .h(px(row_h))
            .flex()
            .items_center()
            .gap(px(13.))
            .pl(px(14.))
            .pr(px(12.))
            .bg(bg)
            .when(!last, |s| s.border_b_1().border_color(p.line))
            .when(first, |s| s.rounded_t(crate::theme::r(15.)))
            .when(last, |s| s.rounded_b(crate::theme::r(15.)))
            .when(marks.dim, |s| s.opacity(0.45))
            .when(plain, move |s| s.hover(move |s| s.bg(hover_bg)))
            .when(marks.selected || marks.picked, |s| {
                s.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(top))
                        .h(px(28.))
                        .child(motion::grow_y(
                            div()
                                .w(px(3.))
                                .h(px(28.))
                                .rounded_r(crate::theme::r(3.))
                                .bg(p.k),
                            SharedString::from(format!("row-mark-{h}")),
                            28.,
                        )),
                )
            })
            .when(marks.ring, |s| {
                s.child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .bottom(px(2.))
                        .left(px(2.))
                        .right(px(2.))
                        .rounded(crate::theme::r(10.))
                        .border_1()
                        .border_color(p.k),
                )
            })
            .child(state_mark)
            .child(text)
            .child(meter)
            .child(pct_el)
            .child(slot);
        self.row_events(el, &h, cx).into_any_element()
    }
}

/// The strip of a row: its width, height and how many piece cells it shows.
const STRIP_W: f32 = 190.;
const STRIP_H: f32 = 6.;
const STRIP_CELLS: usize = 96;

fn copies_title(t: &Torrent) -> String {
    let c = copies(t);
    match lang() {
        Lang::En => format!("Sent {}, {} of the size", bytes(t.uploaded_bytes), ratio(c)),
        Lang::Ru => format!(
            "Отдано {} — это {} от размера",
            bytes(t.uploaded_bytes),
            ratio(c)
        ),
    }
}

fn progress_title(t: &Torrent) -> String {
    let (share, seed) = share_of(t);
    let limit = t.ratio_limit.unwrap_or(0.0) as f64;
    match seed {
        Some(_) => match lang() {
            Lang::En => format!("Shared {} of {}", ratio(copies(t)), ratio(limit)),
            Lang::Ru => format!("Роздано {} из {}", ratio(copies(t)), ratio(limit)),
        },
        None => match lang() {
            Lang::En => format!("{} of the pieces are here", percent(share)),
            Lang::Ru => format!("Есть {} кусков", percent(share)),
        },
    }
}
