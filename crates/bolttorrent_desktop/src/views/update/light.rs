//! The light of an update (`super::wipe`). It gathers in the button that was pressed: the window leans towards it and goes
//! dark around it. Then it bursts out of the button and goes round through all of the window, from mint through lime and
//! lemon to gold. The window is seen through it as through thick glass, and is another one behind it. GPUI has no shaders of
//! our own, so all this is painted here for each frame, by several threads, into one picture of half the window's size:
//! nothing in it is sharp. What is costly is asked for once: where each point lies, for a size of the window; what hangs on
//! how far a point is from the button or from the front, in tables for each frame; the noise on grids.

/// A picture: rows from the top, blue first.
#[derive(Default)]
pub struct Picture {
    pub px: Vec<u8>,
    pub w: usize,
    pub h: usize,
    /// Where the system draws something of its own over the window, and will draw it again (a Mac's three buttons): left, top,
    /// width and height.
    pub over: Vec<[usize; 4]>,
}

/// A window behind glass: as it is, blurred, and blurred so that no word can be read.
pub struct Glass([Picture; 3]);

type Rgb = [f32; 3];
/// From the front to the tail. On paper it goes out in gold; in the dark thin gold would be mud, and it goes out as it
/// came, in green and in the blue of the sea.
const DAY: [(f32, Rgb); 8] = [
    (0.00, [60., 200., 220.]),
    (0.15, [40., 226., 168.]),
    (0.30, [118., 238., 66.]),
    (0.45, [198., 246., 0.]),
    (0.58, [240., 246., 22.]),
    (0.74, [255., 214., 30.]),
    (0.88, [255., 170., 62.]),
    (1.00, [255., 138., 120.]),
];
const NIGHT: [(f32, Rgb); 8] = [
    (0.00, [0., 104., 196.]),
    (0.14, [0., 176., 176.]),
    (0.29, [52., 226., 96.]),
    (0.43, [178., 244., 0.]),
    (0.56, [242., 250., 40.]),
    (0.70, [196., 244., 0.]),
    (0.85, [40., 214., 104.]),
    (1.00, [0., 140., 186.]),
];

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// Softer at both ends than `smooth`.
fn soft(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * x * (x * (6. * x - 15.) + 10.)
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    smooth((x - a) / (b - a))
}

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn blend(a: Rgb, b: Rgb, k: f32) -> Rgb {
    [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
}

fn byte(v: f32) -> u8 {
    (v + 0.5).clamp(0., 255.) as u8
}

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_215.
}

/// Smooth noise, -1 to 1.
fn noise(x: f32, y: f32) -> f32 {
    noise_round(x, y, i32::MAX)
}

/// The same, and after so many steps of `x` it begins again: round a button it has no seam.
fn noise_round(x: f32, y: f32, steps: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (soft(x - x0), soft(y - y0));
    let (ix, iy) = (x0 as i32, y0 as i32);
    let row = |iy| mix(hash(ix.rem_euclid(steps), iy), hash((ix + 1).rem_euclid(steps), iy), fx);
    mix(row(iy), row(iy + 1), fy) * 2. - 1.
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get()).saturating_sub(2).clamp(1, 8)
}

/// Fills `rows` of `len` things each, by several threads: `fill` is told which row it has.
fn by_rows<T: Send>(rows: &mut [T], len: usize, fill: impl Fn(usize, &mut [T]) + Sync) {
    let many = (rows.len() / len.max(1)).div_ceil(threads()).max(1);
    std::thread::scope(|s| {
        for (n, part) in rows.chunks_mut(many * len).enumerate() {
            let fill = &fill;
            s.spawn(move || {
                for (i, row) in part.chunks_mut(len).enumerate() {
                    fill(n * many + i, row);
                }
            });
        }
    });
}

// On Linux no window is left to take a picture of.
#[cfg_attr(target_os = "linux", allow(dead_code))]
impl Picture {
    /// `w` by `h`, each pixel the middle of those that lie under it.
    pub fn less(&self, w: usize, h: usize) -> Picture {
        let (w, h) = (w.min(self.w).max(1), h.min(self.h).max(1));
        let mut px = vec![0; w * h * 4];
        by_rows(&mut px, w * 4, |y, line| {
            let rows = y * self.h / h..((y + 1) * self.h / h).max(y * self.h / h + 1);
            for (x, to) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let cols = x * self.w / w..((x + 1) * self.w / w).max(x * self.w / w + 1);
                let mut sum = [0_u32; 4];
                for row in rows.clone() {
                    for from in self.px[(row * self.w + cols.start) * 4..(row * self.w + cols.end) * 4].as_chunks::<4>().0 {
                        (0..4).for_each(|n| sum[n] += u32::from(from[n]));
                    }
                }
                let many = (rows.len() * cols.len()) as u32;
                *to = sum.map(|v| (v / many) as u8);
            }
        });
        Picture { px, w, h, ..Picture::default() }
    }

    /// Lying on its side: a row of it is a column of this one.
    fn turned(&self) -> Picture {
        let mut px = vec![0; self.px.len()];
        by_rows(&mut px, self.h * 4, |x, line| {
            for (y, to) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let at = (y * self.w + x) * 4;
                to.copy_from_slice(&self.px[at..at + 4]);
            }
        });
        Picture { px, w: self.h, h: self.w, ..Picture::default() }
    }

    /// Each row blurred: the middle of `2 * by + 1` pixels, three times over, which is as good as round.
    fn smeared(&self, by: usize) -> Picture {
        let mut px = self.px.clone();
        let w = self.w;
        by_rows(&mut px, w * 4, |_, line| {
            let mut was = line.to_vec();
            for _ in 0..3 {
                for n in 0..4 {
                    let at = |i: isize| u32::from(was[i.clamp(0, w as isize - 1) as usize * 4 + n]);
                    let by = by as isize;
                    let mut sum: u32 = (-by..=by).map(at).sum();
                    for x in 0..w as isize {
                        line[x as usize * 4 + n] = (sum / (2 * by as u32 + 1)) as u8;
                        sum = sum + at(x + by + 1) - at(x - by);
                    }
                }
                was.copy_from_slice(line);
            }
        });
        Picture { px, w, h: self.h, ..Picture::default() }
    }

    /// What lies under that which the system draws: the ground as it is to the left of it. Gives back what was there.
    pub fn bare(&mut self) -> Vec<Vec<u8>> {
        let places = self.over.clone();
        places
            .into_iter()
            .map(|[x, y, wide, high]| {
                let mut was = Vec::with_capacity(wide * high * 4);
                for row in (y..y + high).map(|y| y * self.w) {
                    let (at, beside) = ((row + x) * 4, (row + if x > 0 { x - 1 } else { (x + wide).min(self.w - 1) }) * 4);
                    was.extend_from_slice(&self.px[at..at + wide * 4]);
                    let ground: [u8; 4] = std::array::from_fn(|n| self.px[beside + n]);
                    self.px[at..at + wide * 4].as_chunks_mut::<4>().0.fill(ground);
                }
                was
            })
            .collect()
    }

    /// And there it is again.
    pub fn dress(&mut self, was: Vec<Vec<u8>>) {
        for ([x, y, wide, _], was) in self.over.iter().zip(was) {
            for (row, line) in was.chunks_exact(wide * 4).enumerate() {
                let at = ((y + row) * self.w + x) * 4;
                self.px[at..at + wide * 4].copy_from_slice(line);
            }
        }
    }

    fn blurred(&self, by: usize) -> Picture {
        self.smeared(by).turned().smeared(by).turned()
    }

    /// What it shows at a place between its pixels.
    fn seen(&self, x: f32, y: f32) -> Rgb {
        let (x, y) = (x.clamp(0., self.w as f32 - 1.001), y.clamp(0., self.h as f32 - 1.001));
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let i = (iy * self.w + ix) * 4;
        let (up, down) = (&self.px[i..i + 8], &self.px[i + self.w * 4..i + self.w * 4 + 8]);
        let c = |n: usize| {
            let row = |r: &[u8]| mix(f32::from(r[n]), f32::from(r[n + 4]), fx);
            mix(row(up), row(down), fy)
        };
        [c(2), c(1), c(0)]
    }
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
impl Glass {
    /// `of` a window, `w` by `h`: as big as the light will be painted.
    pub fn of(of: &Picture, w: usize, h: usize) -> Option<Self> {
        if of.w < 2 || of.h < 2 || of.px.len() != of.w * of.h * 4 {
            return None;
        }
        let clear = of.less(w.max(2), h.max(2));
        let by = |share: f32| ((clear.h as f32 * share) as usize).max(1);
        let (some, much) = (clear.blurred(by(0.0036)), clear.blurred(by(0.013)));
        Some(Self([clear, some, much]))
    }

    /// `blur`: 0 as it is, 2 the most. The place in parts of its height.
    fn seen(&self, x: f32, y: f32, blur: f32) -> Rgb {
        let (x, y) = (x * self.0[0].h as f32 - 0.5, y * self.0[0].h as f32 - 0.5);
        let blur = blur.clamp(0., 1.999);
        let at = blur as usize;
        blend(self.0[at].seen(x, y), self.0[at + 1].seen(x, y), blur - at as f32)
    }
}

/// Steps round the button, and from it to the farthest corner, in the grid of the light's silk.
const RAYS: usize = 1024;
const RINGS: usize = 96;
/// Points of the grid of its colours, across and down.
const HUES: [usize; 2] = [48, 32];
/// Steps of the tables: from the button outwards, and from the front, `BEFORE` heights of the window ahead of it to
/// `PAST` behind it.
const STEPS: usize = 2048;
const BEFORE: f32 = 0.8;
const PAST: f32 = 1.2;
/// How round the corners of the button are, in points.
const ROUND: f32 = 9.;
/// How uneven the front is, in heights of the window.
const UNEVEN: f32 = 0.16;
/// What is whitest in the light.
const WHITE: Rgb = [255., 255., 214.];

/// Where a point of the picture lies.
#[derive(Clone, Copy, Default)]
struct Spot {
    /// Round the button, in steps of `RAYS`; it begins and ends right above it.
    ray: f32,
    /// To the button's edge, in points of the window; less than 0 on it.
    away: f32,
    /// Which way it lies from the button's middle: as far as one point of the window is in heights of it.
    out: [f32; 2],
}

/// What stands around the light.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    /// The window that goes, as it looked. Without one its bare `ground` goes.
    pub old: Option<&'a Glass>,
    /// The one that comes; without a picture of it it is seen as it is.
    pub new: Option<&'a Glass>,
    pub ground: [u8; 3],
    pub night: bool,
}

/// The light round a button, for one size of the window and of the picture.
pub struct Rays {
    w: usize,
    h: usize,
    /// The window's height in points.
    high: f32,
    spots: Vec<Spot>,
    /// From the button to the farthest corner.
    far: f32,
}

/// All that hangs on how far a point is from the button, while the light gathers.
#[derive(Clone, Copy, Default)]
struct Ring {
    bend: f32,
    blur: f32,
    shade: f32,
    light: f32,
    hue: f32,
}

/// All that hangs on how far a point is behind the front.
#[derive(Clone, Copy, Default)]
struct Slice {
    bend: f32,
    blur: f32,
    /// How far the old window has become the new one.
    turned: f32,
    shade: f32,
    light: f32,
    hue: f32,
    white: f32,
}

/// The front of the burst at one moment: where it is, in points from the button, how much of its strength it has, and
/// how far its light reaches before it and behind it, in heights of the window.
struct Front {
    at: f32,
    big: f32,
    ahead: f32,
    behind: f32,
}

/// A look at a table of `STEPS`, between its steps at the nearest.
fn from<T: Copy>(table: &[T], at: f32) -> T {
    table[(at.clamp(0., 1.) * (table.len() - 1) as f32 + 0.5) as usize]
}

/// Between the points of a grid `wide` points wide.
fn between(grid: &[f32], wide: usize, x: f32, y: f32) -> f32 {
    let (i, j) = ((x as usize).min(wide - 2), (y as usize).min(grid.len() / wide - 2));
    let (fx, fy) = ((x - i as f32).min(1.), (y - j as f32).min(1.));
    let at = j * wide + i;
    mix(mix(grid[at], grid[at + 1], fx), mix(grid[at + wide], grid[at + wide + 1], fx), fy)
}

fn bell(x: f32) -> f32 {
    (-x * x).exp()
}

/// How much of the light the button itself takes: its word is gone before it is brightest.
fn covers(charge: f32) -> f32 {
    step(0.25, 0.9, charge)
}

/// The window through the glass: at `at` from its left upper corner in heights, `bend` points from there outwards. Where it
/// bends much its colours part (`parts`).
fn looked(glass: &Glass, at: [f32; 2], out: [f32; 2], bend: f32, blur: f32, parts: bool) -> Rgb {
    let look = |k: f32| glass.seen(at[0] + out[0] * bend * k, at[1] + out[1] * bend * k, blur);
    if parts && bend.abs() > 6. {
        [look(1.1)[0], look(1.)[1], look(0.9)[2]]
    } else {
        look(1.)
    }
}

/// How much the picture hides of the window itself, which is sharp: where the glass bends it or blurs it, all.
fn hides(bend: f32, blur: f32) -> f32 {
    step(0.4, 2.5, bend.abs()).max(step(0., 0.45, blur))
}

/// One point: over the window itself a shade, over that the window behind the glass, over that the light. Blue first.
fn lay(shade: f32, (page, page_a): (Rgb, f32), (light, light_a): (Rgb, f32), grain: f32) -> [u8; 4] {
    let through = (1. - page_a) * (1. - light_a);
    let all = 1. - (1. - shade) * through;
    if all < 0.002 {
        return [0; 4];
    }
    let c = [0, 1, 2].map(|n| (light[n] * light_a + page[n] * page_a * (1. - light_a)) / all + grain);
    [byte(c[2]), byte(c[1]), byte(c[0]), byte(all * 255.)]
}

/// Less than a shade of grain: a gradient this wide would show its steps.
fn grain(x: usize, y: usize) -> f32 {
    (hash(x as i32, y as i32) - 0.5) * 1.6
}

impl Rays {
    /// For a picture `w` by `h` of a window `room` points wide and high; `button`: left, top, width and height there.
    pub fn new(w: usize, h: usize, room: [f32; 2], button: [f32; 4]) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        let room = room.map(|v| v.max(1.));
        let half = [button[2].max(2.) / 2., button[3].max(2.) / 2.];
        let middle = [button[0] + half[0], button[1] + half[1]];
        let (dx, dy) = (room[0] / w as f32, room[1] / h as f32);
        let round = ROUND.min(half[0]).min(half[1]);
        let away = |v: [f32; 2]| {
            let q = [v[0].abs() - half[0] + round, v[1].abs() - half[1] + round];
            (q[0].max(0.).powi(2) + q[1].max(0.).powi(2)).sqrt() + q[0].max(q[1]).min(0.) - round
        };
        let mut spots = vec![Spot::default(); w * h];
        by_rows(&mut spots, w, |y, line| {
            for (x, s) in line.iter_mut().enumerate() {
                let v = [(x as f32 + 0.5) * dx - middle[0], (y as f32 + 0.5) * dy - middle[1]];
                let r = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1.);
                *s = Spot {
                    ray: (v[0].atan2(v[1]) / std::f32::consts::TAU + 0.5) * RAYS as f32,
                    away: away(v),
                    out: [v[0] / r / room[1], v[1] / r / room[1]],
                };
            }
        });
        let corner = |x: f32, y: f32| away([x - middle[0], y - middle[1]]);
        let far = corner(0., 0.).max(corner(room[0], 0.)).max(corner(0., room[1])).max(corner(room[0], room[1])).max(1.);
        Self { w, h, high: room[1], spots, far }
    }

    /// Each point as `paint` has it: which one it is, where that is in heights of the window, and how it lies.
    fn rows(&self, paint: impl Fn(usize, usize, [f32; 2], Spot) -> [u8; 4] + Sync) -> Vec<u8> {
        let mut out = vec![0; self.w * self.h * 4];
        let (h, wide) = (self.h as f32, self.w as f32);
        let across = self.across();
        by_rows(&mut out, self.w * 4, |y, line| {
            for (x, px) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let at = [(x as f32 + 0.5) / wide * across, (y as f32 + 0.5) / h];
                *px = paint(x, y, at, self.spots[y * self.w + x]);
            }
        });
        out
    }

    /// The window's width in heights of it.
    fn across(&self) -> f32 {
        self.w as f32 / self.h as f32
    }

    /// The light in the button, and the window around it. `charge`: how much of it is there, 0 to 1; `time`: seconds since
    /// it began to come, for its ripples, and it goes on swelling for as long as it has to wait.
    pub fn gathers(&self, charge: f32, time: f32, around: Around) -> Vec<u8> {
        let ramp = ramp(around.night);
        let rings = self.rings(charge, time, around);
        let covers = covers(charge);
        self.rows(|x, y, at, s| {
            let r: Ring = from(&rings, s.away / self.far);
            let glow = (from(&ramp, r.hue), r.light);
            if s.away < 0.8 {
                // The button itself, taken by its own light.
                let on = blend(from(&ramp, 0.54), WHITE, if around.night { 0.5 } else { 0.1 } * charge);
                return lay(r.shade, glow, (on, covers * (1. - step(-0.8, 0.8, s.away))), 0.);
            }
            let page = around.old.filter(|_| hides(r.bend, r.blur) > 0.).map_or(([0.; 3], 0.), |old| {
                let c = looked(old, at, s.out, r.bend, r.blur, true).map(|v| v * (1. - r.shade));
                (c, hides(r.bend, r.blur))
            });
            lay(r.shade, page, glow, grain(x, y))
        })
    }

    fn rings(&self, charge: f32, time: f32, around: Around) -> Vec<Ring> {
        let shade = if around.old.is_none() { 0. } else if around.night { 0.34 } else { 0.10 };
        let swell = 1. + 0.35 * (1. - (-(time - 0.45).max(0.) / 1.6).exp());
        (0..STEPS)
            .map(|i| {
                let d = i as f32 / (STEPS - 1) as f32 * self.far;
                let near = (-d / 300.).exp();
                // They run towards the button.
                let ripple = ((d + time * 460.) / 40.).sin() * (-d / 210.).exp();
                let glow = (-d / ((26. + 90. * charge) * swell)).exp();
                Ring {
                    bend: charge * (30. * near * swell + 5. * ripple),
                    blur: charge * near * 0.5,
                    shade: shade * charge * (1. - 0.75 * (-d / 260.).exp()),
                    light: (glow * charge * (0.80 + 0.12 * ripple)).clamp(0., 1.),
                    hue: 0.30 + 0.24 * (-d / 60.).exp() + 0.03 * ripple,
                }
            })
            .collect()
    }

    fn front(&self, t: f32) -> Front {
        let k = 0.30 * t + 0.70 * (1. - (1. - t).powf(2.2)) * mix(0.62, 1., t);
        let at = mix(-0.066, self.far / self.high + 0.92, k) * self.high;
        let big = step(-0.056, 0.71, at / self.high);
        Front { at, big, ahead: mix(0.10, 0.34, big), behind: mix(0.22, 0.86, big) }
    }

    /// Up to so far from the button, in points, the old window has gone when `t` of the burst has. The light hides both
    /// windows there.
    pub fn gone(&self, t: f32) -> f32 {
        let f = self.front(t);
        f.at + mix(0.02, 0.10, f.big) * self.high
    }

    /// The burst when `t` of its time has gone, 0 to 1; `time`: seconds, for what moves in it. `held`: the light that
    /// gathered is in the picture of the old window, with the shade round it. Else both go out here.
    pub fn bursts(&self, t: f32, time: f32, held: bool, around: Around) -> Vec<u8> {
        let Around { old, new, night, .. } = around;
        let (high, far) = (self.high, self.far);
        let ramp = ramp(night);
        let f = self.front(t);
        let [charge, shades] = if held { [0.; 2] } else { [1. - step(0., 0.10, t), 1. - step(0., 0.5, t)] };
        let (rings, dark) = (self.rings(charge, time, around), self.rings(1., time, around));
        let slices = self.slices(&f, t, night);
        let ground = around.ground.map(f32::from);

        let turn = |i: usize| i as f32 / RAYS as f32;
        // How far the front has come on each ray, in heights of the window.
        let reach: Vec<f32> = (0..RAYS + 2)
            .map(|i| {
                let uneven = noise_round(turn(i) * 13., time * 0.8, 13) * 0.62 + noise_round(turn(i) * 33., time * 1.1 + 9., 33) * 0.25;
                f.at / high + UNEVEN * uneven * f.big
            })
            .collect();
        let mut silk = vec![0.; (RAYS + 2) * (RINGS + 2)];
        by_rows(&mut silk, RAYS + 2, |j, line| {
            let d = j as f32 / RINGS as f32 * far;
            let there = step(0., 260., d);
            for (i, v) in line.iter_mut().enumerate() {
                let wide = noise_round(turn(i) * 88., d * 0.0010 - time * 0.6, 88);
                let fine = noise_round(turn(i) * 327., d * 0.0018 - time * 1.1, 327);
                *v = (wide * 0.6 + fine * 0.4) * there;
            }
        });
        let across = self.across();
        let wide = HUES[0] + 2;
        let hues: Vec<f32> = (0..wide * (HUES[1] + 2))
            .map(|i| {
                let (x, y) = ((i % wide) as f32 / HUES[0] as f32 * across, (i / wide) as f32 / HUES[1] as f32);
                noise(x * 1.1 + 4., y * 1.4 - time * 0.9) * 0.20
            })
            .collect();

        self.rows(|x, y, at, s| {
            let away = s.away.max(0.);
            let i = (s.ray as usize).min(RAYS);
            let behind = mix(reach[i], reach[i + 1], s.ray - i as f32) - away / high;
            let z: Slice = from(&slices, (behind + BEFORE) / (BEFORE + PAST));
            let r: Ring = if charge > 0. { from(&rings, away / far) } else { Ring::default() };
            let shade = if shades > 0. { from(&dark, away / far).shade * shades * z.shade } else { 0. };
            let (bend, blur) = (r.bend - z.bend, z.blur.max(r.blur));
            let hides = hides(bend, blur);
            if hides <= 0. && z.light.max(r.light) < 0.002 && (z.turned >= 1. || old.is_some()) {
                // The window itself: the new one behind the light, the old one before it.
                return [0, 0, 0, byte(shade * 255.)];
            }
            // Under the light at its brightest nothing is seen.
            let page = if z.light > 0.996 {
                ([0.; 3], 1.)
            } else {
                // Where the light hides most of it one look is enough.
                let parts = z.light < 0.75;
                let was = || old.map_or(ground, |g| looked(g, at, s.out, bend, blur, parts).map(|v| v * (1. - shade)));
                match new {
                    Some(new) if z.turned >= 1. => (looked(new, at, s.out, bend * 0.7, blur, parts), hides),
                    Some(new) if z.turned > 0. => (blend(was(), looked(new, at, s.out, bend * 0.7, blur, parts), z.turned), 1.),
                    None if z.turned > 0. => (was(), 1. - z.turned),
                    _ => (was(), if old.is_some() { hides } else { 1. }),
                }
            };
            let silk = between(&silk, RAYS + 2, s.ray, away / far * RINGS as f32);
            let shift = between(&hues, wide, at[0] / across * HUES[0] as f32, at[1] * HUES[1] as f32);
            let c = from(&ramp, z.hue + shift + silk * 0.035).map(|v| v * (1. + silk * 0.055));
            let c = blend(c, WHITE, z.white);
            // What had gathered goes under the burst.
            let (c, light) = if r.light > 0.002 {
                let all = 1. - (1. - z.light) * (1. - r.light);
                (blend(from(&ramp, r.hue), c, z.light / all), all)
            } else {
                (c, z.light)
            };
            let light = if s.away < 0. { light.max(covers(charge)) } else { light };
            lay(shade, page, (c, light), grain(x, y))
        })
    }

    fn slices(&self, f: &Front, t: f32, night: bool) -> Vec<Slice> {
        let ends = 1. - step(0.93, 1., t);
        // The wave in the glass that runs before the light is gone before it reaches the far corners.
        let runs = 1. - step(1.4, 2.1, f.at / self.high);
        (0..STEPS)
            .map(|i| {
                let s = i as f32 / (STEPS - 1) as f32 * (BEFORE + PAST) - BEFORE;
                let near = bell(s / (0.10 + 0.12 * f.big));
                let wave = bell((s + f.ahead * 0.92) / 0.035) * runs;
                let d = if s < 0. { -s / f.ahead } else { s / f.behind };
                let haze = step(-f.ahead * 1.4, -f.ahead * 0.2, s) * step(f.behind * 1.1, f.behind * 0.35, s) * 1.6;
                Slice {
                    bend: near * 95. * f.big + wave * 26.,
                    blur: (near * 2.1).max(haze) * ends,
                    turned: step(-0.03, 0.05, s),
                    shade: 1. - step(-f.ahead * 1.6, -0.03, s),
                    light: ((1. - soft((d - 0.06) / 0.94)) * ends + wave * 0.16).clamp(0., 1.),
                    hue: 0.46 + s * mix(0.56, if night { 0.96 } else { 0.56 }, step(0., 0.3, s)) + (t - 0.5) * 0.08,
                    white: bell(s / 0.10) * 0.38 + wave * 0.25,
                }
            })
            .collect()
    }
}

fn ramp(night: bool) -> Vec<Rgb> {
    let of = if night { &NIGHT } else { &DAY };
    (0..512).map(|i| hue(of, i as f32 / 511.)).collect()
}

fn hue(of: &[(f32, Rgb)], at: f32) -> Rgb {
    let i = of.iter().rposition(|s| s.0 <= at).unwrap_or(0).min(of.len() - 2);
    let ((a, from), (b, to)) = (of[i], of[i + 1]);
    // Mixed in linear light, or the middle between two hues is dull.
    let k = (at - a) / (b - a);
    std::array::from_fn(|n| mix(from[n].powf(2.2), to[n].powf(2.2), k).powf(1. / 2.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 160;
    const H: usize = 100;
    /// A window with its button above, right of the middle.
    const ROOM: [f32; 2] = [1600., 1000.];
    const BUTTON: [f32; 4] = [950., 8., 110., 30.];

    fn rays() -> Rays {
        Rays::new(W, H, ROOM, BUTTON)
    }

    fn plain(of: [u8; 3]) -> Glass {
        let (w, h) = (W * 2, H * 2);
        Glass::of(&Picture { px: [of[0], of[1], of[2], 255].repeat(w * h), w, h, ..Picture::default() }, W, H).unwrap()
    }

    /// Blue, green, red and how much it hides, at a place.
    fn at(px: &[u8], x: usize, y: usize) -> [u8; 4] {
        px[(y * W + x) * 4..][..4].try_into().unwrap()
    }

    fn most(px: &[u8]) -> u8 {
        px.as_chunks::<4>().0.iter().map(|p| p[3]).max().unwrap()
    }

    #[test]
    fn it_begins_with_the_old_window_and_ends_with_the_new_one() {
        let (old, new, rays) = (plain([90, 0, 0]), plain([0, 0, 90]), rays());
        for night in [true, false] {
            let around = Around { old: Some(&old), new: Some(&new), ground: [0; 3], night };
            assert!(most(&rays.gathers(0., 0., around)) < 3, "nothing jumps when it begins");
            assert!(most(&rays.bursts(1., 1.5, true, around)) < 3, "nor when it is over");
            assert!(rays.gone(0.) <= 0. && rays.gone(1.) > rays.far, "from the button to the farthest corner");
            for t in [0.05, 0.2, 0.35, 0.5] {
                let (px, gone) = (rays.bursts(t, t, true, around), rays.gone(t));
                for (i, s) in rays.spots.iter().enumerate() {
                    if (s.away - gone).abs() < 10. {
                        assert!(px[i * 4 + 3] > 250, "no seam where one window ends and the other begins: {t}, {}", px[i * 4 + 3]);
                    }
                }
            }
        }
    }

    /// The light is in the button first, and the rest of the window is hardly touched.
    #[test]
    fn it_gathers_in_the_button() {
        let (old, rays) = (plain([60, 60, 60]), rays());
        let around = Around { old: Some(&old), new: None, ground: [0; 3], night: true };
        let px = rays.gathers(1., 0.5, around);
        let [b, g, r, a] = at(&px, 100, 2);
        assert!(a > 250 && g > 230 && r > 200 && b < 170, "lemon in the button: {r} {g} {b} {a}");
        let [.., far] = at(&px, 3, 96);
        assert!(far > 60 && far < 100, "only its shade is there: {far}");
    }

    /// What has gathered is drawn on where the old window's picture has none of it, and nothing jumps between the two.
    #[test]
    fn the_burst_goes_on_from_what_has_gathered() {
        let (old, rays) = (plain([60, 60, 60]), rays());
        let around = Around { old: Some(&old), new: None, ground: [0; 3], night: true };
        let (was, now) = (rays.gathers(1., 0.45, around), rays.bursts(0., 0.45, false, around));
        let over = |p: &[u8; 4], n: usize| 60. + (f32::from(p[n]) - 60.) * f32::from(p[3]) / 255.;
        for (i, (a, b)) in was.as_chunks::<4>().0.iter().zip(now.as_chunks::<4>().0).enumerate() {
            // The front itself stands at the button's edge by now.
            if rays.spots[i].away > 60. {
                assert!((0..3).all(|n| (over(a, n) - over(b, n)).abs() < 14.), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn without_a_picture_of_the_new_window_it_is_seen_as_it_is() {
        let (rays, around) = (rays(), Around { old: None, new: None, ground: [30, 31, 32], night: true });
        let px = rays.bursts(0.97, 1.5, false, around);
        assert!(at(&px, 100, 20)[3] < 12, "the light has left the button");
        let [b, g, r, a] = at(&rays.bursts(0.12, 0.2, false, around), 3, 96);
        assert_eq!(a, 255);
        assert!(b.abs_diff(32) < 3 && g.abs_diff(31) < 3 && r.abs_diff(30) < 3, "the ground: {r} {g} {b}");
    }

    /// Windows of any shape, with the button anywhere, in a picture of any size.
    #[test]
    fn it_is_painted_for_any_window() {
        for (w, h, room, button) in [
            (1, 1, [2., 2.], [0., 0., 1., 1.]),
            (7, 300, [30., 900.], [-20., 5., 90., 30.]),
            (400, 40, [3000., 200.], [2990., 190., 60., 30.]),
            (120, 80, [1200., 800.], [560., 700., 200., 32.]),
        ] {
            let rays = Rays::new(w, h, room, button);
            for old in [None, Some(plain([1, 2, 3]))] {
                let around = Around { old: old.as_ref(), new: old.as_ref(), ground: [9; 3], night: false };
                assert_eq!(rays.gathers(0.7, 9., around).len(), w * h * 4);
                for t in [0., 0.01, 0.3, 0.99, 1.] {
                    assert_eq!(rays.bursts(t, t, false, around).len(), w * h * 4);
                }
            }
        }
    }

    /// A Mac's buttons stand still over the light: seen through the glass there is only the ground under them.
    #[test]
    fn what_the_system_draws_is_not_in_the_glass() {
        let (ground, button) = ([10, 200, 30, 255], [90, 90, 250, 255]);
        let px: Vec<u8> = (0..40 * 30)
            .flat_map(|i| if (4..12).contains(&(i % 40)) && (3..11).contains(&(i / 40)) { button } else { ground })
            .collect();
        let mut p = Picture { px: px.clone(), w: 40, h: 30, over: vec![[4, 3, 8, 8]] };
        let was = p.bare();
        assert!(p.px.as_chunks::<4>().0.iter().all(|c| *c == ground));
        p.dress(was);
        assert!(p.px == px);
        // At the edge there is nothing to its left.
        let mut edge = Picture { px: [button, button, ground].concat(), w: 3, h: 1, over: vec![[0, 0, 2, 1]] };
        edge.bare();
        assert_eq!(edge.px, [ground; 3].concat());
    }

    #[test]
    fn a_blur_keeps_what_is_even() {
        let p = Picture { px: [10, 200, 30, 255].repeat(40 * 25), w: 40, h: 25, ..Picture::default() };
        assert!(p.blurred(3).px.as_chunks::<4>().0.iter().all(|c| *c == [10, 200, 30, 255]));
        let less = p.less(13, 9);
        assert_eq!((less.w, less.h, less.px.len()), (13, 9, 13 * 9 * 4));
        assert!(less.px.as_chunks::<4>().0.iter().all(|c| *c == [10, 200, 30, 255]));
    }
}
