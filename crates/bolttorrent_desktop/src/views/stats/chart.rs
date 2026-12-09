//! The main chart: a column a day (a month for long periods), what was sent standing on the
//! line and what was received hanging under it, each in Air's and Intake's colour. The column
//! under the pointer shows its numbers in a card beside a crosshair; a new period grows the
//! columns out of the line, one after another.

use std::{cell::Cell, rc::Rc};

use chrono::Datelike as _;
use gpui_kit::{
    Bounds, Context, DispatchPhase, Div, FontWeight, Hsla, MouseMoveEvent, ParentElement as _,
    Pixels, Styled as _, Window, canvas, div, prelude::FluentBuilder as _, px,
};

use crate::{api::Kind, format, i18n::L, motion, views::tablo::meters::Snap};

use super::{
    StatsView,
    data::{Bucket, Period, month_name},
    ui::{Skin, bubble, bubble_line},
};

pub const CHART_H: f32 = 196.;
/// The column of the scale's labels on the left.
const GUTTER: f32 = 52.;
const BUBBLE_W: f32 = 244.;
/// How far behind the first column the last one starts growing, as a share of the growth.
const STAGGER: f32 = 0.45;

/// Air, Intake and the unsplit rest, in the order they stack from the line.
#[derive(Clone, Copy, Debug, Default)]
struct Column {
    up: [f64; 3],
    down: [f64; 3],
}

impl Column {
    fn of(b: &Bucket) -> Self {
        let intake = b.sum.intake();
        Column {
            up: [b.sum.air.up, intake.up, b.sum.unsplit.up].map(|v| v as f64),
            down: [b.sum.air.down, intake.down, b.sum.unsplit.down].map(|v| v as f64),
        }
    }
}

/// How far along the growth of column `i` of `n` is, 0..1, when the whole is at `t`.
pub fn grown(t: f32, i: usize, n: usize) -> f32 {
    let lead = STAGGER * i as f32 / n.max(1) as f32;
    motion::ease_out_cubic(((t * (1. + STAGGER)) - lead).clamp(0., 1.))
}

/// Where the line between sent and received stands, as a share of the height from the top:
/// both halves on one scale, so a small download looks small.
fn split_at(max_up: f64, max_down: f64) -> f32 {
    if max_up + max_down <= 0. {
        0.72
    } else {
        (max_up / (max_up + max_down)) as f32
    }
}

struct Scene {
    cols: Vec<Column>,
    max_up: f64,
    max_down: f64,
    hover: Option<usize>,
    t: f32,
    colors: [Hsla; 3],
    down_colors: [Hsla; 3],
    ghost: Option<Hsla>,
    line: Hsla,
    mid: Hsla,
    cross: Hsla,
    radius: f32,
}

fn paint(s: &Scene, bounds: Bounds<Pixels>, window: &mut Window) {
    let snap = Snap::new(window);
    let n = s.cols.len().max(1);
    let (left, w) = (bounds.origin.x.as_f32(), bounds.size.width.as_f32());
    let (top, h) = (bounds.origin.y.as_f32(), bounds.size.height.as_f32());
    let bottom = top + h;
    let mid = snap.edge(top + h * split_at(s.max_up, s.max_down));
    let total = s.max_up + s.max_down;
    let scale = if total > 0. {
        (h - 2.) as f64 / total
    } else {
        0.
    };
    let slot = w / n as f32;
    let bar = if n > 45 {
        (slot * 0.72).max(1.5)
    } else {
        (slot * 0.62).clamp(3., 42.)
    };
    // The scale's rules: the top and bottom of the busiest column, and the line itself.
    snap.rect(
        window,
        [left, top, left + w, top + snap.one()],
        [0.; 4],
        s.line,
    );
    if s.max_down > 0. {
        snap.rect(
            window,
            [left, bottom - snap.one(), left + w, bottom],
            [0.; 4],
            s.line,
        );
    }
    if let Some(i) = s.hover {
        let x = snap.edge(left + (i as f32 + 0.5) * slot);
        snap.rect(
            window,
            [x0_of(x, slot), top, x1_of(x, slot), bottom],
            [3.; 4],
            s.ghost.unwrap_or(s.line).opacity(0.6),
        );
        snap.rect(window, [x, top, x + snap.one(), bottom], [0.; 4], s.cross);
    }
    for (i, col) in s.cols.iter().enumerate() {
        let cx = left + (i as f32 + 0.5) * slot;
        let (x0, x1) = (snap.edge(cx - bar / 2.), snap.edge(cx + bar / 2.));
        if let Some(ghost) = s.ghost
            && s.hover.is_none()
        {
            snap.rect(window, [x0, top, x1, bottom], [s.radius; 4], ghost);
        }
        let e = grown(s.t, i, n) as f64;
        let dim = s.hover.is_some_and(|h| h != i);
        let tone = |c: Hsla| if dim { c.opacity(c.a * 0.45) } else { c };
        // Sent: from the line upwards, the last part rounded at the top.
        let top_part = col.up.iter().rposition(|v| *v > 0.);
        let mut y = mid - snap.one();
        for (k, v) in col.up.iter().enumerate() {
            if *v <= 0. {
                continue;
            }
            let tall = (*v * scale * e) as f32;
            let r = if Some(k) == top_part { s.radius } else { 0. };
            snap.rect(
                window,
                [x0, y - tall, x1, y],
                [r, r, 0., 0.],
                tone(s.colors[k]),
            );
            y -= tall;
        }
        // Received: from the line downwards, Intake's first.
        let order = [1, 0, 2];
        let last_part = order.iter().rposition(|&k| col.down[k] > 0.);
        let mut y = mid + snap.one();
        for (j, &k) in order.iter().enumerate() {
            let v = col.down[k];
            if v <= 0. {
                continue;
            }
            let tall = (v * scale * e) as f32;
            let r = if Some(j) == last_part { s.radius } else { 0. };
            snap.rect(
                window,
                [x0, y, x1, y + tall],
                [0., 0., r, r],
                tone(s.down_colors[k]),
            );
            y += tall;
        }
    }
    snap.rect(
        window,
        [left, mid, left + w, mid + snap.one()],
        [0.; 4],
        s.mid,
    );
}

fn x0_of(x: f32, slot: f32) -> f32 {
    x - slot / 2. + 1.
}

fn x1_of(x: f32, slot: f32) -> f32 {
    x + slot / 2. - 1.
}

/// The name of a column: "Mon, 7 Dec" or "Nov 2026".
pub fn bucket_name(b: &Bucket, monthly: bool) -> String {
    if monthly {
        format!("{} {}", month_name(b.start), b.start.year())
    } else {
        format::day(b.start)
    }
}

/// The label under column `i`: days by date, months by name (with the year in January and
/// on the first column).
fn tick(b: &Bucket, i: usize, monthly: bool, n: usize) -> String {
    if monthly {
        if i == 0 || b.start.month() == 1 {
            format!("{} '{:02}", month_name(b.start), b.start.year() % 100)
        } else {
            month_name(b.start).to_owned()
        }
    } else if n <= 7 {
        format::day(b.start)
    } else {
        format!("{} {}", b.start.day(), format::month_short(b.start))
    }
}

pub struct ChartArgs<'a> {
    pub buckets: &'a [Bucket],
    pub period: Period,
    pub monthly: bool,
    pub t: f32,
    pub hover: Option<usize>,
    pub bounds: Rc<Cell<Bounds<Pixels>>>,
    pub modal: bool,
}

pub fn chart(a: ChartArgs, skin: &Skin, cx: &mut Context<StatsView>) -> Div {
    let p = &skin.p;
    let n = a.buckets.len();
    let cols: Vec<Column> = a.buckets.iter().map(Column::of).collect();
    let max_up = cols
        .iter()
        .map(|c| c.up.iter().sum::<f64>())
        .fold(0., f64::max);
    let max_down = cols
        .iter()
        .map(|c| c.down.iter().sum::<f64>())
        .fold(0., f64::max);
    let has_unsplit = a
        .buckets
        .iter()
        .any(|b| b.sum.unsplit.up + b.sum.unsplit.down > 0);
    let moved = max_up + max_down > 0.;
    let hover = a.hover.filter(|&i| i < n && !a.modal);

    let scene = Scene {
        cols,
        max_up,
        max_down,
        hover,
        t: a.t,
        colors: [skin.air, skin.intake, skin.unsplit],
        down_colors: [skin.air, skin.intake, skin.unsplit].map(|c| skin.down(c)),
        ghost: (!skin.classic).then_some(p.raise),
        line: p.line,
        mid: p.line_2,
        cross: p.text_3,
        radius: if skin.classic { 2. } else { 3. },
    };
    let cell = a.bounds.clone();
    let weak = cx.entity().downgrade();
    let modal = a.modal;
    let graph = canvas(
        move |bounds, _, _| cell.set(bounds),
        move |bounds, (), window, _| {
            paint(&scene, bounds, window);
            // Only the part the scrolled page shows: not what slid under the title bar.
            let visible = bounds.intersect(&window.content_mask().bounds);
            let weak = weak.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let inside = visible.contains(&e.position) && !modal && n > 0;
                let i = inside.then(|| {
                    let x = (e.position.x - bounds.origin.x).as_f32();
                    ((x / bounds.size.width.as_f32() * n as f32).floor() as usize).min(n - 1)
                });
                let _ = weak.update(cx, |this, cx| this.set_hover(i, cx));
            });
        },
    )
    .flex_1()
    .h_full();

    // The scale: the busiest column's sent at the top, its received at the bottom.
    let split = split_at(max_up, max_down);
    let label = |text: String| {
        div()
            .absolute()
            .left_0()
            .w(px(GUTTER - 8.))
            .text_right()
            .text_size(crate::theme::fs(10.5))
            .text_color(p.text_3)
            .whitespace_nowrap()
            .child(text)
    };
    let gutter = div()
        .relative()
        .w(px(GUTTER))
        .h_full()
        .flex_shrink_0()
        .when(moved, |d| {
            d.child(label(format::bytes(max_up as u64)).top(px(-6.)))
                .child(label("0".into()).top(px(CHART_H * split - 7.)))
                .when(max_down > 0. && (1. - split) * CHART_H > 26., |d| {
                    d.child(label(format::bytes(max_down as u64)).bottom(px(-6.)))
                })
        });

    // The dates under the columns, as many as fit.
    let width = a.bounds.get().size.width.as_f32();
    let width = if width > 1. { width } else { 900. };
    let room = if a.monthly {
        52.
    } else if n <= 7 {
        96.
    } else {
        64.
    };
    let every = ((n as f32 * room / width).ceil() as usize).max(1);
    let ticks = div()
        .flex()
        .h(px(16.))
        .ml(px(GUTTER))
        .children(a.buckets.iter().enumerate().map(|(i, b)| {
            // Count from the last column, so today (this month) always has its label.
            let shown = (n - 1 - i).is_multiple_of(every);
            div().relative().flex_1().h_full().when(shown, |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(-40.))
                        .right(px(-40.))
                        .text_center()
                        .text_size(crate::theme::fs(10.5))
                        .whitespace_nowrap()
                        .text_color(if hover == Some(i) { p.text } else { p.text_3 })
                        .child(tick(b, i, a.monthly, n)),
                )
            })
        }));

    let bubble = hover.and_then(|i| {
        let b = a.buckets.get(i)?;
        let canvas_w = a.bounds.get().size.width.as_f32().max(1.);
        let x = GUTTER + (i as f32 + 0.5) * canvas_w / n as f32;
        let left = if x + 14. + BUBBLE_W < GUTTER + canvas_w {
            x + 14.
        } else {
            x - 14. - BUBBLE_W
        };
        Some(tooltip(b, a.monthly, skin).left(px(left)).top(px(4.)))
    });

    let caption = match a.period {
        Period::All if a.monthly => L("by month", "по месяцам"),
        Period::Year => L("by month", "по месяцам"),
        _ => L("by day", "по дням"),
    };
    let legend = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(skin.key(skin.air, L("Air", "Эфир")))
        .child(skin.key(skin.intake, L("Intake", "Приёмная")))
        .when(has_unsplit, |d| {
            d.child(skin.key(skin.unsplit, L("No split", "Без разбивки")))
        })
        .child(
            div()
                .text_size(crate::theme::fs(11.5))
                .text_color(p.text_3)
                .whitespace_nowrap()
                .child(L(
                    "above the line sent, below received",
                    "над линией отдано, под ней скачано",
                )),
        );

    skin.panel()
        .flex_shrink_0()
        .gap(px(10.))
        .child(skin.head(
            &format!("{} {caption}", L("Traffic", "Трафик")),
            None,
            Some(legend),
        ))
        .child(
            div()
                .relative()
                .h(px(CHART_H))
                .mt(px(4.))
                .flex()
                .child(gutter)
                .child(graph)
                .when(!moved, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(GUTTER))
                            .right_0()
                            .h(px(CHART_H * 0.72))
                            .flex()
                            .child(skin.empty(L(
                                "Nothing has moved yet: the columns come with the first upload or download.",
                                "Пока ничего не передано: столбики появятся с первой раздачей или загрузкой.",
                            ))),
                    )
                })
                .children(bubble),
        )
        .child(ticks)
}

/// The card of a column: its date, what Air and Intake sent, what came in, the ratio, the
/// peak and the peers.
fn tooltip(b: &Bucket, monthly: bool, skin: &Skin) -> Div {
    let p = &skin.p;
    let s = &b.sum;
    let intake = s.intake();
    let mut card = bubble(skin).w(px(BUBBLE_W)).child(
        div()
            .mb(px(2.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text)
            .child(bucket_name(b, monthly)),
    );
    if s.up == 0 && s.down == 0 {
        return card.child(L("Nothing moved", "Ничего не передано"));
    }
    card = card
        .child(bubble_line(
            Some(skin.air),
            L("Air sent", "Эфир отдал"),
            format::bytes(s.air.up),
            skin,
        ))
        .child(bubble_line(
            Some(skin.intake),
            L("Intake sent", "Приёмная отдала"),
            format::bytes(intake.up),
            skin,
        ))
        .when(s.unsplit.up > 0, |d| {
            d.child(bubble_line(
                Some(skin.unsplit),
                L("Sent, no split", "Отдано без разбивки"),
                format::bytes(s.unsplit.up),
                skin,
            ))
        })
        .child(bubble_line(
            Some(skin.down(skin.intake)),
            L("Received", "Скачано"),
            format::bytes(s.down),
            skin,
        ))
        .child(div().my(px(2.)).h(px(1.)).bg(p.line))
        .child(bubble_line(
            None,
            L("Ratio", "Рейтинг"),
            s.ratio().map_or_else(|| "∞".into(), format::ratio),
            skin,
        ));
    if let Some(peak) = s.peak {
        let tab = match peak.kind {
            Kind::Air => L("Air", "Эфир"),
            Kind::Intake => L("Intake", "Приёмная"),
        };
        let when = if monthly {
            let at = format::local(peak.at_unix).date_naive();
            format!("{} {}", at.day(), format::month_short(at))
        } else {
            format::clock(peak.at_unix, false)
        };
        card = card.child(bubble_line(
            None,
            &format!("{} · {tab}, {when}", L("Peak", "Пик")),
            format::speed(peak.bytes_per_sec),
            skin,
        ));
    }
    if s.peers > 0 {
        card = card.child(bubble_line(
            None,
            L("Peers at once", "Пиров сразу"),
            s.peers.to_string(),
            skin,
        ));
    }
    if monthly && b.start != b.end {
        card = card.child(
            div()
                .mt(px(2.))
                .text_size(crate::theme::fs(10.5))
                .text_color(p.text_3)
                .child(format!(
                    "{} {} {}",
                    s.active,
                    L("days with uploads of", "дн. с раздачей из"),
                    (b.end - b.start).num_days() + 1
                )),
        );
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_grow_one_after_another_and_all_finish() {
        assert_eq!(grown(0., 0, 10), 0.);
        assert!(grown(0.3, 0, 10) > grown(0.3, 9, 10));
        for i in 0..10 {
            assert_eq!(grown(1., i, 10), 1.);
        }
    }

    #[test]
    fn the_line_splits_the_height_on_one_scale() {
        assert_eq!(split_at(300., 100.), 0.75);
        assert_eq!(split_at(0., 0.), 0.72);
        assert_eq!(split_at(5., 0.), 1.);
    }
}
