//! The bubble over a stretch picked on the chart: what moved in it and who moved the most.

use super::*;
use crate::theme::Words as _;

/// The bubble's tail: how far it reaches down to the stretch, half its width, and how near it comes
/// to the bubble's round corner.
const TAIL: f32 = 6.;
const TAIL_HALF: f32 = 6.;
const TAIL_EDGE: f32 = 16.;

/// Where a bubble `w` wide over the band `a`–`b` begins, and where its tail stands in it: its middle
/// over the band's; moved aside to stay over its own `tile`, or, wider than that, inside `room`, the
/// window's edges. The tail goes on pointing at the band.
pub(super) fn bubble_x((a, b): (f32, f32), w: f32, tile: (f32, f32), room: (f32, f32)) -> (f32, f32) {
    let middle = (a + b) / 2.;
    let within = if w <= tile.1 - tile.0 { tile } else { room };
    let x = (middle - w / 2.).min(within.1 - w).max(within.0);
    (x, (middle - x).min(w - TAIL_EDGE).max(TAIL_EDGE))
}

/// The tail under the bubble's lower edge, `at` from its left.
fn tail(at: f32, p: &Palette) -> impl IntoElement {
    let (fill, line) = (p.surface, p.line_2);
    canvas(|_, _, _| (), move |b, (), window, _| {
        let (x, y) = (b.center().x, b.top());
        let points = [
            gpui_kit::point(x - px(TAIL_HALF), y),
            gpui_kit::point(x, y + px(TAIL)),
            gpui_kit::point(x + px(TAIL_HALF), y),
        ];
        // The ground covers the bubble's own hairline over it.
        let mut ground = gpui_kit::PathBuilder::fill();
        ground.move_to(points[0] - gpui_kit::point(px(0.), px(1.)));
        points.iter().for_each(|&at| ground.line_to(at));
        ground.line_to(points[2] - gpui_kit::point(px(0.), px(1.)));
        ground.close();
        if let Ok(path) = ground.build() {
            window.paint_path(path, fill);
        }
        let mut edge = gpui_kit::PathBuilder::stroke(px(1.));
        edge.move_to(points[0]);
        points[1..].iter().for_each(|&at| edge.line_to(at));
        if let Ok(path) = edge.build() {
            window.paint_path(path, line);
        }
    })
    .absolute()
    .bottom(px(-TAIL - 1.))
    // Inside the bubble's own hairline.
    .left(px(at - 1. - TAIL_HALF))
    .w(px(2. * TAIL_HALF))
    .h(px(TAIL + 1.))
}

/// `.bubble`: what moved in the brushed stretch and who moved the most; `shown` 0..1 as it
/// rises in. And where its left edge is.
#[allow(clippy::too_many_arguments)]
pub(super) fn bubble(
    brush: Brush,
    span: ChartSpan,
    band: (f32, f32),
    (tile, room): ((f32, f32), (f32, f32)),
    axis: &Axis,
    of: Counted,
    mode: Kind,
    shares: Option<&[WindowShare]>,
    shown: f32,
    window: &mut Window,
    p: &Palette,
) -> (AnyElement, f32) {
    let offset = axis.total.saturating_sub(of.series.len());
    let steps = axis.step_of(brush.from)..=axis.step_of(brush.to);
    let over = |v: &[u64]| -> u64 {
        let at = |i: usize| v.get(i.checked_sub(offset)?).copied();
        steps.clone().filter_map(at).sum()
    };
    let sum = over(of.series);
    let sum_disk = of.disk.map_or(0, over);
    let ran = steps
        .clone()
        .filter_map(|i| of.secs.get(i.checked_sub(offset)?))
        .any(|s| *s > 0);
    let moved = |s: &WindowShare| if mode == Kind::Air { s.up } else { s.down };
    let mine: Vec<&WindowShare> = shares
        .unwrap_or_default()
        .iter()
        .filter(|s| s.air == (mode == Kind::Air) && moved(s) > 0)
        .collect();
    // The steps of the long charts remember the largest torrents alone.
    let cut = mine.iter().map(|s| moved(s)).sum::<u64>() < sum / 100 * 98;

    let bold = |t: String| {
        div()
            .text_color(p.text)
            .font_weight(FontWeight::BOLD)
            .child(t)
    };
    let plain = |t: String| div().child(t);
    // The line wraps only between its facts, and a separator stays at the end of the fact
    // before it: a wrapped line never starts with «·».
    let fact = || div().flex().gap(px(4.));
    // A long chart's stretch ends where its last step does.
    let when = stretch(brush.from, brush.to + u64::from(axis.step > 1), span);
    let mut line = format!("{when} · ");
    let mut first = div()
        .flex()
        .flex_wrap()
        .gap(px(4.))
        .child(fact().child(bold(when)).child(plain("·".to_owned())));
    if mode == Kind::Air {
        line += &Lf!("sent {size}", "ушло {size}", size = bytes(sum));
        first = first.child(
            fact()
                .child(plain(L("sent", "ушло").to_owned()))
                .child(bold(bytes(sum))),
        );
    } else {
        let disk = Lf!("to disk {size}", "на диск {size}", size = bytes(sum_disk));
        line += &Lf!("received {size} · {disk}", "пришло {size} · {disk}", size = bytes(sum));
        first = first
            .child(
                fact()
                    .child(plain(L("received", "пришло").to_owned()))
                    .child(bold(bytes(sum)))
                    .child(plain("·".to_owned())),
            )
            .child(plain(disk));
    }

    // Who, and what of it must stay in sight when a long name does not fit.
    let mut amount = String::new();
    let second = match (shares, mine.first()) {
        (None, _) => L("working out who…", "считаем, кто…").to_owned(),
        (Some(_), Some(top)) => {
            let peers = if mode == Kind::Air && top.peers_max > 0 {
                let n = count(
                    top.peers_max as u64,
                    ["peer", "peers"],
                    ["пира", "пиров", "пиров"],
                );
                Lf!(", up to {n}", ", до {n}")
            } else {
                String::new()
            };
            amount = format!("{}{peers}", bytes(moved(top)));
            let most = if mine.len() > 1 { L("most: ", "больше всех — ") } else { "" };
            format!("{most}{}", top.name)
        }
        // Hours taken from the daily totals at the first start with a long history.
        (Some(_), None) if sum > 0 => L(
            "which torrents those were was not kept",
            "какие это были раздачи, не записано",
        )
        .to_owned(),
        (Some(_), None) if !ran => L(
            "BoltTorrent was not running then",
            "BoltTorrent тогда не работал",
        )
        .to_owned(),
        (Some(_), None) => L(
            "nothing moved in this time",
            "в это время ничего не передавалось",
        )
        .to_owned(),
    };
    let third = (mine.len() > 1).then(|| {
        let n = count(
            (mine.len() - 1) as u64,
            ["more", "more"],
            ["раздача", "раздачи", "раздач"],
        );
        match cut {
            false => Lf!("and {n}, highlighted in the list", "и ещё {n} — подсвечены в списке"),
            true => Lf!(
                "and {n} of the largest, highlighted in the list",
                "и ещё {n} из самых крупных — подсвечены в списке",
            ),
        }
    });

    // As wide as its longest line: a narrow tile does not squeeze it, the window alone does.
    let size = theme::fs(12.);
    // The tile's figures are tabular: a «1» takes the room of any other.
    let wide = |t: &str, w| text_width(window, &t.replace('1', "0"), size, w);
    let head = wide(&line, FontWeight::BOLD) + 8.;
    let who = wide(&second, FontWeight::NORMAL) + 8. + wide(&amount, FontWeight::SEMIBOLD);
    let w = head.max(who).max(third.as_ref().map_or(0., |t| wide(t, FontWeight::NORMAL)));
    // No wider than its tile, which a long name gives way to; the first line needs what it needs.
    let most = (440. * size.as_f32() / 12.).min((tile.1 - tile.0).max(head.ceil() + 27.));
    let w = (w.ceil() + 27.).min(most).min(room.1 - room.0);

    let (x, at) = bubble_x(band, w, tile, room);
    let el = div()
        .named("hero-bubble")
        .absolute()
        .bottom(px(chart_h() + 8.))
        .left(px(x))
        .w(px(w))
        .px(px(12.))
        .py(px(8.))
        .rounded(theme::r(8.))
        .border_1()
        .border_color(p.line_2)
        .bg(p.surface)
        .shadow(p.shadow_sm())
        .text(12., 18.6)
        .text_color(p.text_2)
        .child(first)
        .child(
            div()
                .flex()
                .gap(px(6.))
                .text_color(p.text)
                .child(div().min_w_0().truncate().child(second))
                .when(!amount.is_empty(), |d| {
                    d.child(div().flex_shrink_0().font_weight(FontWeight::SEMIBOLD).child(amount))
                }),
        )
        .children(third.map(|t| div().text_color(p.text_3).child(t)))
        .child(tail(at, p));
    (motion::rise_by(el, shown, 6.).into_any_element(), x)
}
