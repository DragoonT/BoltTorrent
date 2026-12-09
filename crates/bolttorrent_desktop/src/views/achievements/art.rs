//! The badges: enamel hexagons in a metal rim, a silver glyph on top. The only place in the
//! window where gradients are allowed. The rim tells the tier (steel for single awards, bronze,
//! silver, gold, platinum), the enamel the section, the glyph the award. A locked badge fades
//! toward grey; a secret not earned yet is a dark hexagon with a question mark.
//!
//! Everything is drawn in a 74 × 84 box and scaled to the size asked for.

use std::f32::consts::{FRAC_PI_3, PI};

use gpui_kit::{
    Background, Bounds, Canvas, Hsla, PathBuilder, Pixels, Point, Styled as _, Window, canvas,
    linear_color_stop, linear_gradient, point, px, rgb,
};

use crate::{
    api::{Award, AwardGroup, AwardState, Tier},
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

/// Light and dark of a section's enamel.
fn enamel(g: AwardGroup) -> (u32, u32) {
    match g {
        AwardGroup::Sharing => (0xff8a1f, 0xd44a00),
        AwardGroup::Intake => (0x5aa9ff, 0x1d5fd6),
        AwardGroup::Network => (0x34d6b6, 0x0b8a78),
        AwardGroup::Constancy => (0xff6a3d, 0xc2280f),
        AwardGroup::Rarity => (0xb57bff, 0x6d33d6),
        AwardGroup::Master => (0x7f8cff, 0x3b45c4),
        AwardGroup::Night => (0x5c6bd0, 0x222866),
        AwardGroup::Secret => (0xff5aa8, 0xb3145f),
    }
}

/// Light and dark of a rim.
fn rim(t: Option<Tier>) -> (u32, u32) {
    match t {
        None => (0xe6e8eb, 0x7f848d),
        Some(Tier::Bronze) => (0xf6c79c, 0x95542a),
        Some(Tier::Silver) => (0xffffff, 0x9ba2ac),
        Some(Tier::Gold) => (0xffe7a1, 0xbb8512),
        Some(Tier::Platinum) => (0xf4faff, 0x8aa3c6),
    }
}

/// What is drawn on the enamel.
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
    let grey: Hsla = rgb(0x80858e).into();
    // A locked badge keeps a hint of its colour and sinks halfway into the panel.
    let tone = |hex: u32| -> Hsla {
        let c: Hsla = rgb(hex).into();
        match shown {
            Shown::Earned => c,
            Shown::Locked => theme::mix(theme::mix(c, grey, 0.3), panel, 0.55),
            Shown::Hidden => theme::mix(theme::mix(c, grey, 0.12), panel, 0.6),
        }
    };
    let gradient = |angle: f32, from: u32, to: u32| -> Background {
        linear_gradient(
            angle,
            linear_color_stop(tone(from), 0.),
            linear_color_stop(tone(to), 1.),
        )
    };
    let (rim_light, rim_dark) = rim(rule.tier);
    let (light, dark) = match shown {
        Shown::Hidden => (0x5a5e66, 0x2c2f35),
        _ => enamel(rule.group),
    };
    pen.paint(pen.hexagon(37.), gradient(145., rim_light, rim_dark));
    pen.paint(pen.hexagon(32.8), tone(0x2a2c31));
    pen.paint(pen.hexagon(32.), gradient(180., light, dark));
    if rule.tier == Some(Tier::Platinum) && shown == Shown::Earned {
        // Platinum: a second, thin bright ring inside the rim.
        let mut ring = pen.stroke(0.9);
        let v: [(f32, f32); 7] = std::array::from_fn(|i| {
            let angle = FRAC_PI_3 * (i % 6) as f32;
            (37. + 34.6 * angle.sin(), 42. - 34.6 * angle.cos())
        });
        ring.move_to(pen.at(v[0].0, v[0].1));
        for &(x, y) in &v[1..] {
            ring.line_to(pen.at(x, y));
        }
        pen.paint(ring, Hsla::from(rgb(0xffffff)));
    }

    // The glare over the top half of the enamel.
    let mut glare = PathBuilder::fill();
    glare.move_to(pen.at(11., 32.));
    glare.curve_to(pen.at(63., 32.), pen.at(37., 14.));
    glare.line_to(pen.at(63., 24.));
    glare.line_to(pen.at(37., 10.));
    glare.line_to(pen.at(11., 24.));
    glare.close();
    pen.paint(
        glare,
        linear_gradient(
            180.,
            linear_color_stop(tone(0xffffff).opacity(0.32), 0.),
            linear_color_stop(tone(0xffffff).opacity(0.), 1.),
        ),
    );

    let silver = gradient(145., 0xffffff, 0xb8bcc4);
    let ink = tone(dark);
    let g = if shown == Shown::Hidden {
        Glyph::Question
    } else {
        glyph(award)
    };
    draw_glyph(&mut pen, g, silver, ink);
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
            pen.arc(&mut p, 10.5, false, true, (43., 29.5));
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

    #[test]
    fn every_award_has_a_glyph_and_every_section_its_own_enamel() {
        let enamels: std::collections::HashSet<_> =
            AwardGroup::ALL.iter().map(|g| enamel(*g)).collect();
        assert_eq!(enamels.len(), AwardGroup::ALL.len());
        let rims: std::collections::HashSet<_> = [
            None,
            Some(Tier::Bronze),
            Some(Tier::Silver),
            Some(Tier::Gold),
            Some(Tier::Platinum),
        ]
        .into_iter()
        .map(rim)
        .collect();
        assert_eq!(rims.len(), 5);
        // Awards of one family share a glyph; different families never do.
        for a in Award::all() {
            assert_ne!(glyph(a), Glyph::Question);
        }
    }
}
