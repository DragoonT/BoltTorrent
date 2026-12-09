//! The table view (`Table` and `columns` of List.tsx): one dense line per torrent, the columns of
//! the tab, a header that sorts by its column (always descending, as there).

use std::collections::HashSet;

use gpui_kit::{
    AnyElement, Context, DefiniteLength, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, relative,
};

use crate::{
    api::{Kind, StateName, Torrent},
    format::{bytes, duration, percent, ratio, speed, when},
    i18n::{L, Lang, lang},
    model::SortKey,
    present::{content_glyph, copies, state_word, tone},
    theme::{self, Palette, glyph},
    views::tablo::anim,
};

use super::{
    Frame, ListView,
    sort::share_of,
    ui::{icon, mix_over, text_width, tip, tone_bar, tone_text},
};

/// What a column shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    State,
    Size,
    Sent,
    Copies,
    Upload,
    Peers,
    Added,
    Done,
    Download,
    Left,
    Shared,
}

struct Col {
    key: Key,
    label: &'static str,
    sort: Option<SortKey>,
    /// `.tt-wide`: a little wider than the plain ones.
    wide: bool,
}

const NAME_W: f32 = 0.27;
const STATE_W: f32 = 0.14;
const WIDE_W: f32 = 0.10;

fn col(key: Key, label: &'static str, sort: Option<SortKey>) -> Col {
    Col {
        key,
        label,
        sort,
        wide: false,
    }
}

fn columns(kind: Kind) -> Vec<Col> {
    match kind {
        Kind::Air => vec![
            col(Key::State, L("State", "Состояние"), Some(SortKey::State)),
            col(Key::Size, L("Size", "Размер"), Some(SortKey::Size)),
            col(Key::Sent, L("Sent", "Отдано"), None),
            col(Key::Copies, L("Copies", "Копии"), Some(SortKey::Ratio)),
            col(Key::Upload, L("Upload", "Отдача"), Some(SortKey::Speed)),
            col(Key::Peers, L("Peers", "Пиры"), None),
            col(Key::Added, L("Added", "Добавлено"), Some(SortKey::Added)),
        ],
        Kind::Intake => vec![
            col(Key::State, L("State", "Состояние"), Some(SortKey::State)),
            col(Key::Size, L("Size", "Размер"), Some(SortKey::Size)),
            col(Key::Done, L("Done", "Готово"), Some(SortKey::Progress)),
            col(Key::Download, L("Download", "Приём"), Some(SortKey::Speed)),
            col(Key::Upload, L("Upload", "Отдача"), None),
            col(Key::Left, L("Left", "Осталось"), None),
            col(Key::Peers, L("Peers", "Пиры"), None),
            Col {
                wide: true,
                ..col(Key::Shared, L("Shared", "Роздано"), Some(SortKey::Ratio))
            },
            col(Key::Added, L("Added", "Добавлено"), Some(SortKey::Added)),
        ],
    }
}

/// The widths of `table-layout: fixed`: the name, state and wide columns have theirs, the
/// others share what is left.
fn widths(cols: &[Col]) -> Vec<f32> {
    let fixed: f32 = cols
        .iter()
        .map(|c| match (c.key, c.wide) {
            (Key::State, _) => STATE_W,
            (_, true) => WIDE_W,
            _ => 0.0,
        })
        .sum();
    let plain = cols
        .iter()
        .filter(|c| c.key != Key::State && !c.wide)
        .count()
        .max(1) as f32;
    let rest = (1.0 - NAME_W - fixed) / plain;
    cols.iter()
        .map(|c| match (c.key, c.wide) {
            (Key::State, _) => STATE_W,
            (_, true) => WIDE_W,
            _ => rest,
        })
        .collect()
}

fn dash_or(n: u32) -> String {
    if n > 0 {
        n.to_string()
    } else {
        "—".to_owned()
    }
}

fn cell_text(key: Key, t: &Torrent, q: Option<u32>, now: u64) -> String {
    match key {
        Key::State => match q {
            Some(q) if t.state == StateName::Queued && q > 0 => match lang() {
                Lang::En => format!("queued #{q}"),
                Lang::Ru => format!("в очереди, {q}-я"),
            },
            _ => state_word(t).to_owned(),
        },
        Key::Size => bytes(if t.kind == Kind::Intake {
            t.selected_bytes
        } else {
            t.total_bytes
        }),
        Key::Sent => bytes(t.uploaded_bytes),
        Key::Copies => ratio(copies(t)),
        Key::Upload => speed(t.up_bps),
        Key::Peers => dash_or(t.peers_connected),
        Key::Added => when(t.added_unix, now),
        Key::Done => percent(share_of(t).0),
        Key::Download => speed(t.down_bps),
        Key::Left => match t.eta_secs {
            Some(s) if t.down_bps > 0 => duration(s),
            _ => "—".to_owned(),
        },
        Key::Shared => {
            if t.finished {
                let mut s = ratio(copies(t));
                if let Some(l) = t.ratio_limit {
                    s.push_str(" / ");
                    s.push_str(&ratio(l as f64));
                }
                s
            } else {
                "—".to_owned()
            }
        }
    }
}

impl ListView {
    #[allow(clippy::too_many_arguments)]
    fn head_cell(
        &self,
        label: &'static str,
        key: Option<SortKey>,
        current: SortKey,
        width: DefiniteLength,
        right: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = key == Some(current);
        let (hover, press) = (p.text, p.raise_2);
        let inner = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(8.))
            .py(px(6.))
            .when(right, |s| s.justify_end())
            .text_size(theme::fs(12.))
            .line_height(theme::fs(15.6))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .text_color(if on { p.text } else { p.text_3 })
            .child(label)
            .when(on, |s| s.child(icon(glyph::CHEVRON_DOWN, 9.)));
        let cell = div().w(width).flex_shrink_0().overflow_hidden();
        match key {
            Some(k) => cell
                .child(
                    inner
                        .id(SharedString::from(format!("th-{k:?}")))
                        .cursor_pointer()
                        .hover(move |s| s.text_color(hover))
                        .active(move |s| s.text_color(hover).bg(press))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |m, cx| m.set_sort(k, cx))
                        })),
                )
                .into_any_element(),
            None => cell.child(inner).into_any_element(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_table(
        &self,
        f: &Frame,
        picked: &HashSet<&str>,
        ring: bool,
        extra: Option<AnyElement>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let cols = columns(f.mode);
        let ws = widths(&cols);

        let mut head = div()
            .flex()
            .flex_shrink_0()
            .bg(p.bg_2)
            .border_b_1()
            .border_color(p.line_2)
            .child(self.head_cell(
                L("Name", "Название"),
                Some(SortKey::Name),
                f.sort,
                relative(NAME_W),
                false,
                p,
                cx,
            ));
        for (c, w) in cols.iter().zip(&ws) {
            head = head.child(self.head_cell(
                c.label,
                c.sort,
                f.sort,
                relative(*w),
                c.key != Key::State,
                p,
                cx,
            ));
        }

        let mut body = div()
            .id("list-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col();
        // The name column's room for the text: its share of the table less the padding, the
        // tone bar's air and the type icon (a picked line's tick takes a little more).
        let table_w = self.scroll.bounds().size.width.as_f32();
        let name_room = table_w * NAME_W - 14. - 8. - 13. - 8.;
        for t in &f.rows {
            let h = t.info_hash.clone();
            let key = |what: &str| SharedString::from(format!("tt-{what}-{h}"));
            let selected = f.selected.as_deref() == Some(h.as_str());
            let pk = picked.contains(h.as_str());
            let tn = tone(t);
            let q = f.queue.get(&h).copied();
            // Shades fade as the rows' do; a keyboard move lands at once.
            let hov = anim::fade(
                window,
                cx,
                key("hov"),
                self.hovered.as_ref() == Some(&h),
                false,
            );
            let sel = anim::fade(window, cx, key("sel"), selected, self.kbd);
            let pkv = anim::fade(window, cx, key("pk"), pk, self.kbd);
            let shades = [
                (p.raise, hov * (1. - sel.max(pkv))),
                (p.raise_3, sel * (1. - pkv)),
                (mix_over(p.k, p.raise, 0.12), pkv),
            ];
            let room = name_room - if pk { 17. } else { 0. };
            // No hint while a menu is open: it opens on the line, under the pointer.
            let cut = table_w > 0.
                && self.popup.is_none()
                && text_width(window, &t.name, theme::fs(13.), FontWeight::SEMIBOLD) > room;
            let mut line = div()
                .id(SharedString::from(format!("tt-{h}")))
                .relative()
                .flex()
                .flex_shrink_0()
                .h(px(34.))
                .text_size(theme::fs(13.))
                .border_b_1()
                .border_color(p.line)
                .children(
                    shades
                        .into_iter()
                        .filter(|(_, v)| *v > 0.001)
                        .map(|(c, v)| {
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .bg(c.opacity(v))
                        }),
                )
                .when(ring && selected, |s| {
                    s.child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(2.))
                            .bg(p.k),
                    )
                })
                .child(
                    div()
                        .relative()
                        .w(relative(NAME_W))
                        .flex_shrink_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .pl(px(14.))
                        .pr(px(8.))
                        .overflow_hidden()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .top(px(7.))
                                .bottom(px(7.))
                                .w(px(3.))
                                .rounded(theme::r(2.))
                                .bg(tone_bar(p, tn)),
                        )
                        .when(pk, |s| {
                            s.child(icon(glyph::CHECK, 11.).text_color(p.k).mr(px(6.)))
                        })
                        .child(
                            theme::icon(content_glyph(t.content), 13., tone_bar(p, tn)).mr(px(8.)),
                        )
                        .child(
                            div()
                                .id(key("name"))
                                .min_w_0()
                                .truncate()
                                .child(t.name.clone())
                                .when(cut, |d| d.tooltip(tip(t.name.clone()))),
                        ),
                );
            for (c, w) in cols.iter().zip(&ws) {
                let state = c.key == Key::State;
                let done = c.key == Key::Done;
                let txt = cell_text(c.key, t, q, f.now);
                let cell_body: AnyElement = if state {
                    let st_c = tone_text(p, tn);
                    div()
                        .max_w_full()
                        .truncate()
                        .px(px(7.))
                        .py(px(2.))
                        .rounded_full()
                        .bg(st_c.opacity(0.13))
                        .border_1()
                        .border_color(st_c.opacity(0.24))
                        .text_size(theme::fs(11.5))
                        .line_height(theme::fs(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(st_c)
                        .child(txt)
                        .into_any_element()
                } else if done {
                    // The bar glides to the latest share instead of jumping at every update.
                    let frac = anim::glide(
                        window,
                        cx,
                        key("done-v"),
                        share_of(t).0.clamp(0.0, 1.0) as f32,
                    );
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .w(px(36.))
                                .h(px(5.))
                                .rounded_full()
                                .bg(p.raise_3)
                                .overflow_hidden()
                                .child(div().h_full().rounded_full().bg(p.k).w(relative(frac))),
                        )
                        .child(
                            div()
                                .text_size(theme::fs(12.))
                                .text_color(p.text)
                                .child(txt),
                        )
                        .into_any_element()
                } else {
                    div().min_w_0().truncate().child(txt).into_any_element()
                };
                line = line.child(
                    div()
                        .w(relative(*w))
                        .flex_shrink_0()
                        .h_full()
                        .flex()
                        .items_center()
                        .px(px(8.))
                        .overflow_hidden()
                        .when(!state, |s| s.justify_end())
                        .text_color(if state { tone_text(p, tn) } else { p.text })
                        .child(cell_body),
                );
            }
            body = body.child(self.row_events(line, &h, cx));
        }

        // Tablo: the same panel as the rows view.
        div()
            .flex_1()
            .min_h_0()
            .rounded(theme::r(16.))
            .bg(p.bg_2)
            .border_1()
            .border_color(p.line)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(head)
            .child(body.children(extra))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_fill_the_table() {
        for kind in [Kind::Air, Kind::Intake] {
            let cols = columns(kind);
            let total: f32 = NAME_W + widths(&cols).iter().sum::<f32>();
            assert!((total - 1.0).abs() < 1e-4, "{kind:?}: {total}");
        }
        assert_eq!(columns(Kind::Air).len(), 7);
        assert_eq!(columns(Kind::Intake).len(), 9);
    }
}
