//! The badges, «Контур» (round 13): a thin hexagon outline in the tier's colour (bronze,
//! silver, gold, platinum; grey for single and secret awards) with the award's sign inside in
//! the same colour, over a faint flat tint of it. No volume, bevel, shine or gradient, the same
//! in both looks. An award not earned yet is a dashed outline in a faint grey with its sign
//! faint too; a secret not earned yet shows a question mark instead of its sign.
//!
//! Everything is drawn in a 74 × 84 box and scaled to the size asked for; the outline keeps to
//! about two pixels at every size, so the small badges of a toast stay crisp and the big one of
//! the gallery stays light.

use std::f32::consts::{FRAC_PI_3, PI};

use gpui_kit::{
    Background, Bounds, Canvas, Hsla, PathBuilder, Pixels, Point, Styled as _, Window, canvas,
    point, px, rgb,
};

use crate::{
    api::{Award, AwardState, Tier},
    theme,
};

/// The badge's box, in design units.
const W: f32 = 74.;
const H: f32 = 84.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Earned,
    Locked,
    /// A secret not earned yet.
    Hidden,
}

impl Shown {
    pub fn of(s: &AwardState) -> Shown {
        if s.earned() {
            Shown::Earned
        } else if s.secret() {
            Shown::Hidden
        } else {
            Shown::Locked
        }
    }
}

/// A badge `w` px wide; `panel` is the colour under it (a locked badge fades into it).
pub fn badge(award: Award, shown: Shown, w: f32, panel: Hsla) -> Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| paint(award, shown, bounds, panel, window),
    )
    .flex_shrink_0()
    .w(px(w))
    .h(px((w * H / W).round()))
}

/// The colour of a tier on a dark or a light panel; `None`: single and secret awards. The same
/// colours mark the tiers in words and dots (`achievements::tier_color`).
pub fn tier_hex(t: Option<Tier>, dark: bool) -> u32 {
    match (t, dark) {
        (None, true) => 0x8b8b93,
        (None, false) => 0x75736c,
        (Some(Tier::Bronze), true) => 0xd99a66,
        (Some(Tier::Bronze), false) => 0xa0602f,
        (Some(Tier::Silver), true) => 0xc9ced6,
        (Some(Tier::Silver), false) => 0x7c838d,
        (Some(Tier::Gold), true) => 0xf2c44f,
        (Some(Tier::Gold), false) => 0xa87708,
        (Some(Tier::Platinum), true) => 0xb9d3f2,
        (Some(Tier::Platinum), false) => 0x5c7ea8,
    }
}

/// The outline's width in pixels for a badge drawn at `scale` (px per design unit): three
/// design units, kept between 1.25 and 2.75 px.
fn outline_px(scale: f32) -> f32 {
    (3. * scale).clamp(1.25, 2.75)
}

/// How a badge is coloured: its outline and sign, the tint inside, and whether the outline is
/// dashed (not earned yet).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Colors {
    line: Hsla,
    sign: Hsla,
    fill: Option<Hsla>,
    dashed: bool,
}

fn colors(tier: Option<Tier>, shown: Shown, panel: Hsla) -> Colors {
    let dark = panel.l < 0.5;
    let tc: Hsla = rgb(tier_hex(tier, dark)).into();
    match shown {
        Shown::Earned => Colors {
            line: tc,
            sign: tc,
            fill: Some(theme::mix(tc, Hsla { a: 1., ..panel }, 0.14)),
            dashed: false,
        },
        Shown::Locked | Shown::Hidden => {
            let grey: Hsla = rgb(tier_hex(None, dark)).into();
            let panel = Hsla { a: 1., ..panel };
            Colors {
                line: theme::mix(grey, panel, 0.5),
                sign: theme::mix(grey, panel, 0.58),
                fill: None,
                dashed: true,
            }
        }
    }
}

/// The sign inside the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Up,
    Down,
    UpUp,
    DownDown,
    Times,
    Cylinder,
    Tray,
    Target,
    Waves,
    People,
    Flame,
    Star,
    Sparkle,
    Sprout,
    Rss,
    Lens,
    Pencil,
    Clock,
    Tag,
    Moon,
    Return,
    Sun,
    Feather,
    Bolt,
    Snow,
    Question,
}

fn glyph(a: Award) -> Glyph {
    match a {
        Award::FirstCopy => Glyph::Up,
        Award::Copies10 | Award::Copies100 | Award::Copies1000 => Glyph::UpUp,
        Award::Ratio2 | Award::Ratio5 | Award::Ratio10 => Glyph::Times,
        Award::Up100G | Award::Up1T | Award::Up10T => Glyph::Cylinder,
        Award::FirstDownload => Glyph::Down,
        Award::Downloads10 | Award::Downloads100 => Glyph::DownDown,
        Award::Down100G | Award::Down1T => Glyph::Tray,
        Award::FirstIncoming => Glyph::Target,
        Award::AirDay | Award::AirWeek | Award::AirMonth => Glyph::Waves,
        Award::Crowd25 | Award::Crowd100 => Glyph::People,
        Award::Streak7 | Award::Streak30 | Award::Streak100 | Award::Streak365 => Glyph::Flame,
        Award::Veteran => Glyph::Star,
        Award::Rescuer => Glyph::Sparkle,
        Award::LastSeed => Glyph::Sprout,
        Award::Feeds => Glyph::Rss,
        Award::Seeker => Glyph::Lens,
        Award::Author => Glyph::Pencil,
        Award::Timetable => Glyph::Clock,
        Award::Order => Glyph::Tag,
        Award::NightShift | Award::NightOwl => Glyph::Moon,
        Award::Phoenix => Glyph::Return,
        Award::SuperSeed => Glyph::Sun,
        Award::Hush => Glyph::Feather,
        Award::Lightspeed => Glyph::Bolt,
        Award::NewYear => Glyph::Snow,
    }
}

/// Draws in design units: (x, y) of the 74 × 84 box.
struct Pen<'a> {
    window: &'a mut Window,
    origin: Point<Pixels>,
    scale: f32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(
            self.origin.x + px(x * self.scale),
            self.origin.y + px(y * self.scale),
        )
    }

    fn stroke(&self, width: f32) -> PathBuilder {
        PathBuilder::stroke(px(width * self.scale))
    }

    fn paint(&mut self, path: PathBuilder, color: impl Into<Background>) {
        if let Ok(path) = path.build() {
            self.window.paint_path(path, color);
        }
    }

    fn polygon(&self, vertices: &[(f32, f32)]) -> PathBuilder {
        let mut path = PathBuilder::fill();
        let (x, y) = vertices[0];
        path.move_to(self.at(x, y));
        for &(x, y) in &vertices[1..] {
            path.line_to(self.at(x, y));
        }
        path.close();
        path
    }

    fn polyline(&self, width: f32, vertices: &[(f32, f32)]) -> PathBuilder {
        let mut path = self.stroke(width);
        let (x, y) = vertices[0];
        path.move_to(self.at(x, y));
        for &(x, y) in &vertices[1..] {
            path.line_to(self.at(x, y));
        }
        path
    }

    fn hexagon(&self, radius: f32) -> PathBuilder {
        let v: [(f32, f32); 6] = std::array::from_fn(|i| {
            let angle = FRAC_PI_3 * i as f32;
            (37. + radius * angle.sin(), 42. - radius * angle.cos())
        });
        self.polygon(&v)
    }

    /// A circle as two half arcs.
    fn circle_in(&self, path: &mut PathBuilder, cx: f32, cy: f32, r: f32) {
        let radii = point(px(r * self.scale), px(r * self.scale));
        path.move_to(self.at(cx + r, cy));
        path.arc_to(radii, px(0.), false, true, self.at(cx - r, cy));
        path.arc_to(radii, px(0.), false, true, self.at(cx + r, cy));
        path.close();
    }

    fn disc(&self, cx: f32, cy: f32, r: f32) -> PathBuilder {
        let mut path = PathBuilder::fill();
        self.circle_in(&mut path, cx, cy, r);
        path
    }

    fn ring(&self, width: f32, cx: f32, cy: f32, r: f32) -> PathBuilder {
        let mut path = self.stroke(width);
        self.circle_in(&mut path, cx, cy, r);
        path
    }

    fn arc(&self, path: &mut PathBuilder, r: f32, large: bool, sweep: bool, to: (f32, f32)) {
        let radii = point(px(r * self.scale), px(r * self.scale));
        path.arc_to(radii, px(0.), large, sweep, self.at(to.0, to.1));
    }
}

fn paint(award: Award, shown: Shown, bounds: Bounds<Pixels>, panel: Hsla, window: &mut Window) {
    let rule = award.rule();
    let mut pen = Pen {
        window,
        origin: bounds.origin,
        scale: f32::from(bounds.size.width) / W,
    };
    let c = colors(rule.tier, shown, panel);
    // The outline's middle sits half its width inside the box, so the whole line shows.
    let line_px = outline_px(pen.scale);
    let radius = 37. - line_px / pen.scale / 2. - 0.5;
    if let Some(fill) = c.fill {
        pen.paint(pen.hexagon(radius), fill);
    }
    let mut outline = pen.stroke(line_px / pen.scale);
    if c.dashed {
        let (on, off) = (5. * pen.scale, 4. * pen.scale);
        outline = outline.dash_array(&[px(on.max(2.)), px(off.max(1.5))]);
    }
    let v: [(f32, f32); 6] = std::array::from_fn(|i| {
        let angle = FRAC_PI_3 * i as f32;
        (37. + radius * angle.sin(), 42. - radius * angle.cos())
    });
    outline.move_to(pen.at(v[0].0, v[0].1));
    for &(x, y) in &v[1..] {
        outline.line_to(pen.at(x, y));
    }
    outline.close();
    pen.paint(outline, c.line);

    // The cut-outs of a sign (the flame's heart, the tag's hole) take the colour inside.
    let ink = c.fill.unwrap_or(Hsla { a: 1., ..panel });
    let g = if shown == Shown::Hidden {
        Glyph::Question
    } else {
        glyph(award)
    };
    draw_glyph(&mut pen, g, c.sign.into(), ink);
}

fn draw_glyph(pen: &mut Pen, g: Glyph, silver: Background, ink: Hsla) {
    match g {
        Glyph::Up => {
            let p = pen.polygon(&[
                (37., 27.),
                (47., 40.),
                (41., 40.),
                (41., 55.),
                (33., 55.),
                (33., 40.),
                (27., 40.),
            ]);
            pen.paint(p, silver);
        }
        Glyph::Down => {
            let p = pen.polygon(&[
                (37., 57.),
                (47., 44.),
                (41., 44.),
                (41., 29.),
                (33., 29.),
                (33., 44.),
                (27., 44.),
            ]);
            pen.paint(p, silver);
        }
        Glyph::UpUp | Glyph::DownDown => {
            let up = g == Glyph::UpUp;
            for y in [31.5, 42.5] {
                let (tip, ends) = if up { (y, y + 10.) } else { (y + 10., y) };
                let p = pen.polyline(4., &[(26.5, ends), (37., tip), (47.5, ends)]);
                pen.paint(p, silver);
            }
        }
        Glyph::Times => {
            let mut p = pen.stroke(4.4);
            p.move_to(pen.at(28.5, 33.5));
            p.line_to(pen.at(45.5, 50.5));
            p.move_to(pen.at(45.5, 33.5));
            p.line_to(pen.at(28.5, 50.5));
            pen.paint(p, silver);
        }
        Glyph::Cylinder => {
            let mut p = pen.stroke(2.8);
            // The top ellipse, then the sides and two bottoms.
            let radii = point(px(11. * pen.scale), px(4. * pen.scale));
            p.move_to(pen.at(26., 32.));
            p.arc_to(radii, px(0.), false, true, pen.at(48., 32.));
            p.arc_to(radii, px(0.), false, true, pen.at(26., 32.));
            p.move_to(pen.at(26., 32.));
            p.line_to(pen.at(26., 52.));
            p.arc_to(radii, px(0.), false, false, pen.at(48., 52.));
            p.line_to(pen.at(48., 32.));
            p.move_to(pen.at(26., 42.));
            p.arc_to(radii, px(0.), false, false, pen.at(48., 42.));
            pen.paint(p, silver);
        }
        Glyph::Tray => {
            let p = pen.polyline(3., &[(25., 44.), (25., 54.), (49., 54.), (49., 44.)]);
            pen.paint(p, silver);
            let mut a = pen.stroke(3.4);
            a.move_to(pen.at(37., 28.));
            a.line_to(pen.at(37., 45.));
            a.move_to(pen.at(30.5, 38.5));
            a.line_to(pen.at(37., 45.));
            a.line_to(pen.at(43.5, 38.5));
            pen.paint(a, silver);
        }
        Glyph::Target => {
            let r = pen.ring(3., 37., 42., 12.);
            pen.paint(r, silver);
            let d = pen.disc(37., 42., 4.6);
            pen.paint(d, silver);
        }
        Glyph::Waves => {
            let d = pen.disc(37., 42., 3.8);
            pen.paint(d, silver);
            let mut p = pen.stroke(3.);
            for (r, o) in [(8.5_f32, 6.), (15., 10.6)] {
                p.move_to(pen.at(37. + o, 42. - o));
                pen.arc(&mut p, r, false, true, (37. + o, 42. + o));
                p.move_to(pen.at(37. - o, 42. - o));
                pen.arc(&mut p, r, false, false, (37. - o, 42. + o));
            }
            pen.paint(p, silver);
        }
        Glyph::People => {
            for (cx, cy, r, base, half) in [(45., 35., 4.2, 53., 7.5), (30., 36., 5., 55., 9.)] {
                let head = pen.disc(cx, cy, r);
                pen.paint(head, silver);
                let mut body = PathBuilder::fill();
                body.move_to(pen.at(cx - half, base));
                body.cubic_bezier_to(
                    pen.at(cx + half, base),
                    pen.at(cx - half, base - 12.),
                    pen.at(cx + half, base - 12.),
                );
                body.close();
                pen.paint(body, silver);
            }
            // The front one stands apart from the one behind.
            let mut gap = pen.stroke(1.6);
            gap.move_to(pen.at(39.6, 55.));
            gap.cubic_bezier_to(pen.at(39.6, 44.6), pen.at(39.9, 49.), pen.at(37.6, 45.2));
            pen.paint(gap, ink);
        }
        Glyph::Flame => {
            let mut outer = PathBuilder::fill();
            outer.move_to(pen.at(37., 26.));
            outer.cubic_bezier_to(pen.at(49., 45.), pen.at(41., 32.), pen.at(49., 36.));
            outer.cubic_bezier_to(pen.at(37., 57.), pen.at(49., 52.), pen.at(43.6, 57.));
            outer.cubic_bezier_to(pen.at(25., 45.), pen.at(30.4, 57.), pen.at(25., 52.));
            outer.cubic_bezier_to(pen.at(31., 33.), pen.at(25., 40.), pen.at(28., 37.));
            outer.cubic_bezier_to(pen.at(35., 40.), pen.at(31., 37.), pen.at(33., 40.));
            outer.cubic_bezier_to(pen.at(37., 26.), pen.at(34., 35.), pen.at(35., 30.));
            outer.close();
            pen.paint(outer, silver);
            let mut inner = PathBuilder::fill();
            inner.move_to(pen.at(37., 42.));
            inner.cubic_bezier_to(pen.at(43., 50.5), pen.at(39., 45.), pen.at(43., 47.));
            inner.cubic_bezier_to(pen.at(37., 56.), pen.at(43., 53.5), pen.at(40.3, 56.));
            inner.cubic_bezier_to(pen.at(31., 50.5), pen.at(33.7, 56.), pen.at(31., 53.5));
            inner.cubic_bezier_to(pen.at(37., 42.), pen.at(31., 47.), pen.at(35., 45.));
            inner.close();
            pen.paint(inner, ink);
        }
        Glyph::Star => {
            let v: [(f32, f32); 10] = std::array::from_fn(|i| {
                let r = if i % 2 == 0 { 14.5 } else { 6.2 };
                let angle = -PI / 2. + PI / 5. * i as f32;
                (37. + r * angle.cos(), 43.5 + r * angle.sin())
            });
            let p = pen.polygon(&v);
            pen.paint(p, silver);
        }
        Glyph::Sparkle => {
            let mut star = PathBuilder::fill();
            star.move_to(pen.at(37., 25.));
            star.cubic_bezier_to(pen.at(52., 42.), pen.at(39., 37.), pen.at(41., 40.));
            star.cubic_bezier_to(pen.at(37., 59.), pen.at(41., 44.), pen.at(39., 47.));
            star.cubic_bezier_to(pen.at(22., 42.), pen.at(35., 47.), pen.at(33., 44.));
            star.cubic_bezier_to(pen.at(37., 25.), pen.at(33., 40.), pen.at(35., 37.));
            star.close();
            pen.paint(star, silver);
        }
        Glyph::Sprout => {
            let mut stem = pen.stroke(3.);
            stem.move_to(pen.at(37., 56.));
            stem.line_to(pen.at(37., 40.));
            stem.move_to(pen.at(28., 56.));
            stem.line_to(pen.at(46., 56.));
            pen.paint(stem, silver);
            let mut left = PathBuilder::fill();
            left.move_to(pen.at(37., 46.));
            left.cubic_bezier_to(pen.at(24., 34.), pen.at(32., 46.), pen.at(25., 42.));
            left.cubic_bezier_to(pen.at(37., 46.), pen.at(32., 33.), pen.at(37., 38.));
            left.close();
            pen.paint(left, silver);
            let mut right = PathBuilder::fill();
            right.move_to(pen.at(37., 41.));
            right.cubic_bezier_to(pen.at(50., 28.), pen.at(41., 40.), pen.at(49., 37.));
            right.cubic_bezier_to(pen.at(37., 41.), pen.at(42., 27.), pen.at(37., 32.));
            right.close();
            pen.paint(right, silver);
        }
        Glyph::Rss => {
            let d = pen.disc(29.5, 51.5, 3.6);
            pen.paint(d, silver);
            let mut p = pen.stroke(3.6);
            p.move_to(pen.at(28., 41.));
            pen.arc(&mut p, 12., false, true, (40., 53.));
            p.move_to(pen.at(28., 31.));
            pen.arc(&mut p, 22., false, true, (50., 53.));
            pen.paint(p, silver);
        }
        Glyph::Lens => {
            let r = pen.ring(3.4, 34.5, 39.5, 9.);
            pen.paint(r, silver);
            let mut h = pen.stroke(5.);
            h.move_to(pen.at(41.5, 46.5));
            h.line_to(pen.at(49., 54.));
            pen.paint(h, silver);
        }
        Glyph::Pencil => {
            let p = pen.polygon(&[
                (24.5, 55.5),
                (27.5, 45.5),
                (42.5, 30.5),
                (47.5, 35.5),
                (32.5, 50.5),
            ]);
            pen.paint(p, silver);
            let mut band = pen.stroke(1.6);
            band.move_to(pen.at(38.8, 34.2));
            band.line_to(pen.at(43.8, 39.2));
            pen.paint(band, ink);
        }
        Glyph::Clock => {
            let r = pen.ring(3., 37., 42., 13.);
            pen.paint(r, silver);
            let p = pen.polyline(3., &[(37., 33.), (37., 42.), (43.5, 46.)]);
            pen.paint(p, silver);
        }
        Glyph::Tag => {
            let p = pen.polygon(&[
                (25., 30.),
                (37.5, 30.),
                (51., 43.5),
                (38.5, 56.),
                (25., 42.5),
            ]);
            pen.paint(p, silver);
            let hole = pen.disc(31., 36., 2.7);
            pen.paint(hole, ink);
        }
        Glyph::Moon => {
            let mut p = PathBuilder::fill();
            p.move_to(pen.at(43., 29.5));
            pen.arc(&mut p, 13.2, true, false, (49.5, 47.));
            pen.arc(&mut p, 9.6, false, true, (43., 29.5));
            p.close();
            pen.paint(p, silver);
            let star = pen.disc(28., 31., 1.6);
            pen.paint(star, silver);
        }
        Glyph::Return => {
            let mut p = pen.stroke(3.4);
            p.move_to(pen.at(42.5, 33.5));
            pen.arc(&mut p, 11., true, true, (26.7, 39.2));
            pen.paint(p, silver);
            let head = pen.polygon(&[(30., 31.), (32., 42.), (21.5, 38.5)]);
            pen.paint(head, silver);
        }
        Glyph::Sun => {
            let d = pen.disc(37., 42., 6.5);
            pen.paint(d, silver);
            let mut rays = pen.stroke(2.8);
            for i in 0..8 {
                let angle = PI / 4. * i as f32;
                let (c, s) = (angle.cos(), angle.sin());
                rays.move_to(pen.at(37. + 10. * c, 42. + 10. * s));
                rays.line_to(pen.at(37. + 14.5 * c, 42. + 14.5 * s));
            }
            pen.paint(rays, silver);
        }
        Glyph::Feather => {
            let mut leaf = PathBuilder::fill();
            leaf.move_to(pen.at(29., 56.));
            leaf.cubic_bezier_to(pen.at(49., 27.), pen.at(29., 42.), pen.at(37., 30.));
            leaf.cubic_bezier_to(pen.at(29., 56.), pen.at(50., 40.), pen.at(42., 52.));
            leaf.close();
            pen.paint(leaf, silver);
            let mut quill = pen.stroke(1.5);
            quill.move_to(pen.at(29.5, 55.));
            quill.line_to(pen.at(44., 34.));
            pen.paint(quill, ink);
        }
        Glyph::Bolt => {
            let p = pen.polygon(&[
                (41.5, 26.),
                (27., 46.),
                (36., 46.),
                (32., 58.),
                (47., 37.),
                (38., 37.),
            ]);
            pen.paint(p, silver);
        }
        Glyph::Snow => {
            let mut p = pen.stroke(2.6);
            for i in 0..6 {
                let angle = PI / 3. * i as f32 - PI / 2.;
                let (c, s) = (angle.cos(), angle.sin());
                p.move_to(pen.at(37., 42.));
                p.line_to(pen.at(37. + 15. * c, 42. + 15. * s));
                // A small V on each arm.
                let (bx, by) = (37. + 9. * c, 42. + 9. * s);
                for side in [-1., 1.] {
                    let a2 = angle + side * PI / 4.;
                    p.move_to(pen.at(bx, by));
                    p.line_to(pen.at(bx + 5. * a2.cos(), by + 5. * a2.sin()));
                }
            }
            pen.paint(p, silver);
        }
        Glyph::Question => {
            let mut p = pen.stroke(4.);
            p.move_to(pen.at(30.5, 36.));
            p.cubic_bezier_to(pen.at(43.5, 36.), pen.at(30.5, 28.), pen.at(43.5, 28.));
            p.cubic_bezier_to(pen.at(37., 47.), pen.at(43.5, 42.), pen.at(37., 41.));
            pen.paint(p, silver);
            let d = pen.disc(37., 54., 2.6);
            pen.paint(d, silver);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIERS: [Option<Tier>; 5] = [
        None,
        Some(Tier::Bronze),
        Some(Tier::Silver),
        Some(Tier::Gold),
        Some(Tier::Platinum),
    ];

    #[test]
    fn every_award_has_a_glyph_and_every_tier_its_own_colour() {
        for dark in [true, false] {
            let all: std::collections::HashSet<_> =
                TIERS.iter().map(|t| tier_hex(*t, dark)).collect();
            assert_eq!(all.len(), 5);
        }
        for a in Award::all() {
            assert_ne!(glyph(a), Glyph::Question);
        }
    }

    /// «Контур»: an earned badge is its tier's colour, outline and sign alike, over a tint of
    /// it; one not earned yet is a faint dashed outline with no fill, the same for every tier.
    #[test]
    fn earned_badges_wear_their_tier_and_the_others_a_faint_dashed_outline() {
        let night: Hsla = rgb(0x141414).into();
        let paper: Hsla = rgb(0xf4f2ec).into();
        for panel in [night, paper] {
            let dark = panel.l < 0.5;
            for t in TIERS {
                let c = colors(t, Shown::Earned, panel);
                let tc: Hsla = rgb(tier_hex(t, dark)).into();
                assert_eq!((c.line, c.sign, c.dashed), (tc, tc, false));
                let fill = c.fill.expect("an earned badge is tinted");
                // The tint is the panel with a little of the tier in it: the sign reads on it.
                assert!(theme::contrast(tc, fill) > theme::contrast(tc, panel) * 0.7);
                for shown in [Shown::Locked, Shown::Hidden] {
                    let l = colors(t, shown, panel);
                    assert!(l.dashed && l.fill.is_none());
                    assert_eq!(l, colors(None, shown, panel), "no tier shows before it is earned");
                    assert_ne!(l.line, tc);
                }
            }
        }
        // The outline stays thin: about two pixels from the toast's badge to the gallery's.
        for w in [32., 36., 40., 52., 56., 104.] {
            let px = outline_px(w / W);
            assert!((1.25..=2.75).contains(&px), "{w}: {px}");
        }
    }
}
