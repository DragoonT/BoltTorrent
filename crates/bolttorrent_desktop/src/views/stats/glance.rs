//! The small picture beside a big figure: how it came about, at a glance, with no scale and no
//! words. A total has its growth over the period and the period before behind it, so "29 % more" is
//! seen before it is read; a best has its rivals around it, and is the lit one among them.

use gpui_kit::{
    Bounds, Div, Hsla, ParentElement as _, PathBuilder, Pixels, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::{theme, views::tablo::meters::Snap};

use super::{
    data::Pace,
    ui::Skin,
};

/// The width of the picture at most, and the room beside the figure under which there is none.
const WIDE: f32 = 190.;
const LEAST: f32 = 72.;

/// (0 to 1 along the period, the value)
type Curve = Vec<(f64, f64)>;

pub enum Glance {
    Lines {
        now: Curve,
        /// The period before; empty: there is none.
        before: Curve,
        /// The lowest value drawn: a sum starts from nothing, a ratio near its lowest.
        from: f64,
        ink: Hsla,
    },
    Bars {
        values: Vec<f64>,
        /// The lit one.
        best: Option<usize>,
        /// A rule across: the average.
        level: Option<f64>,
        ink: Hsla,
    },
}

impl Glance {
    /// A total that grows, over the total of the period before.
    pub fn pace(pace: Pace, ink: Hsla) -> Option<Glance> {
        let from = pace.now.first().map_or(0., |(_, v)| *v);
        let grew = pace.now.last().is_some_and(|(_, v)| *v > from);
        (grew && pace.now.len() > 2).then_some(Glance::Lines {
            now: pace.now,
            before: pace.before,
            from,
            ink,
        })
    }

    /// The ratio of the period by each of its days, so the line ends at the figure. The first days
    /// say little yet and jump: they are left out.
    pub fn ratio(up: &Pace, down: &Pace, ink: Hsla) -> Option<Glance> {
        let of = |up: &Curve, down: &Curve| -> Curve {
            (up.iter().zip(down).skip(up.len().div_ceil(8)))
                .filter(|(_, (_, down))| *down > 0.)
                .map(|((x, up), (_, down))| (*x, up / down))
                .collect()
        };
        let (now, before) = (of(&up.now, &down.now), of(&up.before, &down.before));
        let (lo, hi) = ends(now.iter().chain(&before).map(|(_, v)| *v));
        // A ratio that stood still is a line through the middle.
        let from = lo - ((hi - lo) * 0.15).max(hi * 0.02);
        (now.len() > 2).then_some(Glance::Lines {
            now,
            before,
            from,
            ink,
        })
    }

    /// The columns of a period with the highest of them lit.
    pub fn best(values: Vec<f64>, ink: Hsla) -> Option<Glance> {
        let best = (0..values.len()).max_by(|a, b| values[*a].total_cmp(&values[*b]).then(b.cmp(a)));
        Glance::bars(values, best, None, ink)
    }

    /// The columns with their average across.
    pub fn average(values: Vec<f64>, level: f64, ink: Hsla) -> Option<Glance> {
        Glance::bars(values, None, Some(level), ink)
    }

    fn bars(values: Vec<f64>, best: Option<usize>, level: Option<f64>, ink: Hsla) -> Option<Glance> {
        let moved = values.iter().filter(|v| **v > 0.).count();
        (moved > 1).then_some(Glance::Bars { values, best, level, ink })
    }

    /// The picture in what is left of a tile beside a figure `figure` px wide; `room`: the width
    /// inside the tile.
    pub fn beside(self, room: f32, figure: f32, skin: &Skin) -> Option<Div> {
        let left = room - figure - 20.;
        if left < LEAST {
            return None;
        }
        let (h, skin) = (skin.fig, *skin);
        let picture = canvas(|_, _, _| {}, move |at, (), window, _| self.paint(at, &skin, window)).size_full();
        Some(div().flex_shrink_0().w(px(left.min(WIDE))).h(px(h)).child(picture))
    }

    fn paint(&self, at: Bounds<Pixels>, skin: &Skin, window: &mut Window) {
        let snap = Snap::new(window);
        let (left, w) = (at.origin.x.as_f32(), at.size.width.as_f32());
        let (top, h) = (at.origin.y.as_f32(), at.size.height.as_f32());
        let past = skin.past();
        match self {
            Glance::Lines { now, before, from, ink } => {
                // The dot at the end stays inside.
                const DOT: f32 = 2.75;
                let (_, hi) = ends(now.iter().chain(before).map(|(_, v)| *v));
                let k = f64::from(h - 2. * DOT) / (hi - from).max(f64::MIN_POSITIVE);
                let place = |(x, v): &(f64, f64)| {
                    let x = left + *x as f32 * (w - 2. * DOT);
                    (x, top + h - DOT - ((v - from) * k) as f32)
                };
                for (curve, color, width) in [(before, past, 1.25), (now, *ink, 1.75)] {
                    let mut stroke = PathBuilder::stroke(px(width));
                    for (i, p) in curve.iter().map(place).enumerate() {
                        let p = point(px(p.0), px(p.1));
                        if i == 0 { stroke.move_to(p) } else { stroke.line_to(p) }
                    }
                    if curve.len() > 1
                        && let Ok(path) = stroke.build()
                    {
                        window.paint_path(path, color);
                    }
                }
                if let Some((x, y)) = now.last().map(place) {
                    snap.rect(window, [x - DOT, y - DOT, x + DOT, y + DOT], [DOT; 4], *ink);
                }
            }
            Glance::Bars { values, best, level, ink } => {
                let tall = heights(values);
                let slot = w / values.len() as f32;
                let bar = (slot * 0.62).clamp(1.5, 10.);
                let bottom = top + h;
                for (i, v) in values.iter().enumerate() {
                    let x = left + (i as f32 + 0.5) * slot;
                    let tall = (tall(*v) * h).max(1.);
                    let color = if *best == Some(i) { *ink } else { past };
                    let r = (bar / 4.).min(2.);
                    let at = [snap.edge(x - bar / 2.), bottom - tall, snap.edge(x + bar / 2.), bottom];
                    snap.rect(window, at, [r, r, 0., 0.], color);
                }
                if let Some(level) = level {
                    let y = snap.edge(bottom - tall(*level) * h);
                    snap.rect(window, [left, y, left + w, y + snap.one()], [0.; 4], *ink);
                }
            }
        }
    }
}

/// How high a bar stands, 0 to 1. One that is far above all the others only stands over them: it
/// would leave nothing of them to see.
fn heights(values: &[f64]) -> impl Fn(f64) -> f32 + use<> {
    const FAR: f64 = 2.5;
    let (_, hi) = ends(values.iter().copied());
    let (_, next) = ends(values.iter().copied().filter(|v| *v < hi));
    let common = if next > 0. && hi > next * FAR { next / 0.62 } else { hi };
    move |v| (v / common.max(f64::MIN_POSITIVE)).min(1.) as f32
}

fn ends(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, 0_f64), |(lo, hi), v| (lo.min(v), hi.max(v)))
}

/// About how wide a figure of `text` and its unit are at `size`: enough to know what is left.
pub fn figure_w((number, unit): &(String, String), size: f32) -> f32 {
    let wide = |s: &str, em: f32| s.chars().map(|c| if c.is_ascii_punctuation() { 0.3 } else { em }).sum::<f32>();
    let number = wide(number, 0.64) * size;
    number + if unit.is_empty() { 0. } else { wide(unit, 0.72) * theme::fs(13.).as_f32() + 6. }
}

/// The figure, and the picture at the end of its line. As high without one: the figures of a row
/// stand level.
pub fn line(figure: Div, picture: Option<Div>, skin: &Skin) -> Div {
    div()
        .flex()
        .min_h(px(skin.fig + 3.))
        .items_end()
        .justify_between()
        .child(figure)
        .when_some(picture, |d, p| d.child(p.mb(px(3.))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ink() -> Hsla {
        gpui_kit::white()
    }

    #[test]
    fn a_picture_needs_something_to_show() {
        let grows = |now: &[f64]| Pace {
            now: now.iter().enumerate().map(|(i, v)| (i as f64, *v)).collect(),
            before: Vec::new(),
        };
        assert!(Glance::pace(grows(&[0., 2., 5.]), ink()).is_some());
        assert!(Glance::pace(grows(&[0., 0., 0.]), ink()).is_none(), "nothing moved");
        assert!(Glance::pace(grows(&[0., 5.]), ink()).is_none(), "one step is no line");
        assert!(Glance::best(vec![0., 4., 0.], ink()).is_none(), "one column has no rival");
        let (up, down) = (grows(&[0., 2., 4., 8., 10.]), grows(&[0., 0., 2., 4., 5.]));
        let Some(Glance::Lines { from, now, .. }) = Glance::ratio(&up, &down, ink()) else {
            panic!("a ratio that stands still is a line too");
        };
        assert_eq!(now.iter().map(|(_, v)| *v).collect::<Vec<_>>(), [2., 2., 2.]);
        assert!(from < 2.);
    }

    /// A day ten times the others stands over them, and they are still to be seen.
    #[test]
    fn one_day_does_not_flatten_the_others() {
        let tall = heights(&[12., 3., 155., 8.]);
        assert_eq!(tall(155.), 1.);
        assert!((tall(12.) - 0.62).abs() < 1e-4 && tall(3.) > 0.1);
        let even = heights(&[4., 8., 6.]);
        assert_eq!((even(8.), even(4.)), (1., 0.5));
    }

    #[test]
    fn the_first_of_equal_bests_is_lit() {
        let Some(Glance::Bars { best, .. }) = Glance::best(vec![1., 7., 3., 7.], ink()) else {
            panic!();
        };
        assert_eq!(best, Some(1));
    }
}
