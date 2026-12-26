//! The new version takes the place of the old one, and all of it begins at the button that was pressed (`light` paints
//! it). While the files change, the light gathers in that button; then it bursts out of it, and behind it is the new
//! window. The same comes after a new build (`tools\deploy.ps1`).
//!
//! The old window still stands when the new one is ready (`crate::handover`), and the light has gathered in
//! it. The new one takes a picture of it, puts that over itself and lets the old one go, which nobody sees; then it goes on
//! with the burst. Where there is no old window any more (a start in the tray, a full screen), or an older version that knew
//! nothing of this, the new one lets the light gather itself: over the bare ground, which stands there until the window
//! has something to show, or until somebody opens it.

use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{
    Bounds, Context, Corners, Entity, Hsla, IntoElement, ParentElement as _, Pixels, Render, RenderImage, Rgba, Size,
    Styled as _, Task, Window, canvas, div, fill, point, px, size,
};

use crate::{model::AppModel, motion, theme};

use super::light::{Around, Glass, Picture, Rays};

/// Until all of the light is in the button; it is not let out sooner.
pub const GATHERS: Duration = Duration::from_millis(430);
/// From the first ray to the last.
const BURSTS: Duration = Duration::from_millis(1500);
/// It goes out again: the version would not go in, or has to wait.
const EBBS: Duration = Duration::from_millis(320);
/// How long a new window may take until it has something to show.
const LATEST: Duration = Duration::from_millis(1500);
/// The most pixels the light is painted in: it is soft, the video card draws it larger.
const SOFT: f32 = 520_000.;
/// The fewest, on a computer that is slow at it, and how long a picture may take there.
const LEAST: f32 = 90_000.;
const SLOW: Duration = Duration::from_millis(12);
/// While it gathers, a new picture so often: the processor has the new version to start meanwhile.
const CALM: Duration = Duration::from_millis(15);

/// How big the light is painted for a window of this size, in `most` pixels.
fn soft(w: f32, h: f32, most: f32) -> (usize, usize) {
    let less = (w * h / most).sqrt().max(2.);
    ((w / less) as usize, (h / less) as usize)
}

/// Left, top, width and height, in points of the window.
pub type Rect = [f32; 4];

/// What the light may come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The pill in the title bar.
    Pill,
    /// The button of the news.
    News,
    /// The program's own sign, where nobody pressed anything.
    Sign,
}

/// Where these stand, as they were drawn last.
#[derive(Clone, Default)]
pub struct Places(Rc<Cell<[Option<Rect>; 3]>>);

impl Places {
    pub fn get(&self, place: Place) -> Option<Rect> {
        self.0.get()[place as usize]
    }

    /// Lies in the button, which is `relative`, and notes where it stands.
    pub fn mark(&self, place: Place) -> impl IntoElement + use<> {
        let places = self.0.clone();
        canvas(
            move |b: Bounds<Pixels>, window, _| {
                let at = crate::chrome::inside(b.origin, window);
                let mut all = places.get();
                all[place as usize] = Some([at.x, at.y, b.size.width, b.size.height].map(Pixels::as_f32));
                places.set(all);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }
}

#[derive(Default)]
pub enum Wipe {
    /// Nothing of it is there.
    #[default]
    Over,
    /// The new version is on its way in, and the light gathers.
    Gathers {
        /// The button, where that is known.
        from: Option<Rect>,
        /// The window as it was: it leans towards the light.
        old: Option<Arc<Shot>>,
        /// None until the picture is there.
        since: Option<Instant>,
        ebbs: Option<Instant>,
    },
    /// The old window's picture, or the bare ground, stands over the new one.
    Covers {
        old: Option<Arc<Shot>>,
        new: Option<Arc<Shot>>,
        /// The button round which the light has gathered in that picture.
        held: Option<Rect>,
        /// It goes on by itself, as soon as the window is seen and has something to show.
        alone: bool,
    },
    Bursts { old: Option<Arc<Shot>>, new: Option<Arc<Shot>>, held: Option<Rect>, since: Instant },
}

/// A window as it looked, and as it looks through the light.
pub struct Shot {
    whole: Arc<RenderImage>,
    glass: Glass,
}

fn image(px: Vec<u8>, w: usize, h: usize) -> Option<Arc<RenderImage>> {
    let picture = image::RgbaImage::from_raw(w as u32, h as u32, px)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(picture)])))
}

impl Shot {
    /// Takes a few hundredths of a second: not for the window's thread.
    pub fn of(mut p: Picture) -> Option<Self> {
        let (w, h) = soft(p.w as f32, p.h as f32, SOFT);
        let over = p.bare();
        let glass = Glass::of(&p, w, h)?;
        p.dress(over);
        Some(Self { glass, whole: image(p.px, p.w, p.h)? })
    }
}

impl AppModel {
    /// Where the light of a window nobody pressed anything in comes from: the pill, else the program's sign.
    fn light_place(&self) -> Place {
        let pill = self.pill_say() != super::say::Say::Nothing && self.updates.places.get(Place::Pill).is_some();
        if pill { Place::Pill } else { Place::Sign }
    }

    /// A new version is about to go in: the light begins to gather in the button at `from`.
    pub(crate) fn light_gathers(&mut self, from: Option<Place>, cx: &mut Context<Self>) {
        if !self.shown || motion::reduced() || !matches!(self.win.wipe, Wipe::Over) {
            return;
        }
        let from = self.updates.places.get(from.unwrap_or_else(|| self.light_place()));
        self.win.wipe = Wipe::Gathers { from, old: None, since: None, ebbs: None };
        cx.notify();
        let look = crate::sys::look_at_main();
        cx.spawn(async move |this, cx| {
            /// The window's own thread has to answer, and it has nothing else to do.
            const LONGEST: Duration = Duration::from_millis(150);
            let shot = cx.background_executor().spawn(async move { look.and_then(|look| look()).and_then(Shot::of) });
            let late = cx.background_executor().timer(LONGEST);
            let shot = match futures::future::select(shot, Box::pin(late)).await {
                futures::future::Either::Left((shot, _)) => shot,
                futures::future::Either::Right(_) => None,
            };
            let _ = this.update(cx, |m: &mut AppModel, cx| {
                if let Wipe::Gathers { old, since, .. } = &mut m.win.wipe {
                    (*old, *since) = (shot.map(Arc::new), Some(Instant::now()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Nothing comes of it, or not yet: the light goes out again.
    pub(crate) fn light_ebbs(&mut self, cx: &mut Context<Self>) {
        if let Wipe::Gathers { ebbs, .. } = &mut self.win.wipe {
            ebbs.get_or_insert_with(Instant::now);
            cx.notify();
        }
    }

    /// The button round which the light gathers now, for the next BoltTorrent.
    pub(crate) fn light_held(&self) -> Option<Rect> {
        match &self.win.wipe {
            Wipe::Gathers { from, ebbs: None, .. } => *from,
            _ => None,
        }
    }

    /// How long until all of the light is in its button.
    pub(crate) fn light_needs(&self) -> Duration {
        match &self.win.wipe {
            Wipe::Gathers { since, ebbs: None, .. } => {
                motion::d(GATHERS).saturating_sub(since.map_or(Duration::ZERO, |s| s.elapsed()))
            }
            _ => Duration::ZERO,
        }
    }

    /// The old window stands over this one from now on; `wipe_bursts` lets the light go through. `held`: the button round
    /// which it has gathered in the picture.
    pub fn wipe_covers(&mut self, old: Shot, new: Option<Shot>, held: Option<Rect>, cx: &mut Context<Self>) {
        self.win.wipe = Wipe::Covers { old: Some(Arc::new(old)), new: new.map(Arc::new), held, alone: false };
        cx.notify();
    }

    /// There is no old window: the ground covers the new one, and the light comes when that is seen.
    pub fn wipe_alone(&mut self) {
        self.win.wipe = Wipe::Covers { old: None, new: None, held: None, alone: true };
    }

    pub fn wipe_bursts(&mut self, cx: &mut Context<Self>) {
        if let Wipe::Covers { old, new, held, .. } = std::mem::take(&mut self.win.wipe) {
            self.win.wipe = Wipe::Bursts { old, new, held, since: Instant::now() };
            cx.notify();
        }
    }

    /// The demo has put its version in without a restart: the light goes on in the same window.
    pub(crate) fn wipe_in_place(&mut self, cx: &mut Context<Self>) {
        if let Some((held, look)) = self.light_held().zip(crate::sys::look_at_main()) {
            let shot = cx.background_executor().spawn(async move { look().and_then(Shot::of) });
            cx.spawn(async move |this, cx| {
                let shot = shot.await;
                let _ = this.update(cx, |m: &mut AppModel, cx| match shot {
                    Some(old) => {
                        m.wipe_covers(old, None, Some(held), cx);
                        m.wipe_bursts(cx);
                    }
                    None => m.light_ebbs(cx),
                });
            })
            .detach();
            return;
        }
        self.light_ebbs(cx);
    }
}

/// Where the light is at this moment.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Nothing of it is seen yet.
    Waits,
    Gathers { charge: f32, time: f32 },
    Bursts { t: f32, time: f32 },
    Over,
}

/// `gone`: since the light began to gather, or, where that was in the window before this one (`held`), to burst.
fn stage(gone: Duration, held: bool) -> Stage {
    let (gathers, bursts) = (motion::d(GATHERS), motion::d(BURSTS));
    let time = gone.as_secs_f32() / motion::slow();
    let burst = if held { gone } else { gone.saturating_sub(gathers) };
    if !held && gone < gathers {
        return Stage::Gathers { charge: gathered(gone), time };
    }
    let t = burst.as_secs_f32() / bursts.as_secs_f32();
    if t < 1. { Stage::Bursts { t, time } } else { Stage::Over }
}

/// How much of the light is in the button.
fn gathered(gone: Duration) -> f32 {
    1. - (1. - (gone.as_secs_f32() / motion::d(GATHERS).as_secs_f32()).min(1.)).powi(3)
}

/// What of a window lies farther than `gone` from the button: rows of it, each `step` high where the edge is round.
fn beyond(gone: f32, button: Rect, room: [f32; 2], step: f32) -> Vec<Rect> {
    let [w, h] = room;
    let half = [button[2] / 2., button[3] / 2.];
    let middle = [button[0] + half[0], button[1] + half[1]];
    if gone <= 0. {
        return vec![[0., 0., w, h]];
    }
    // The rows it touches, in whole steps.
    let top = (((middle[1] - half[1] - gone) / step).floor() * step).clamp(0., h);
    let foot = (((middle[1] + half[1] + gone) / step).ceil() * step).clamp(top, h);
    let mut all = vec![[0., 0., w, top], [0., foot, w, h - foot]];
    let mut y = top;
    while y < foot - 0.01 {
        let high = step.min(foot - y);
        let down = ((y + high / 2. - middle[1]).abs() - half[1]).max(0.);
        let reach = half[0] + (gone * gone - down * down).max(0.).sqrt();
        let (left, right) = if down > gone { (w, w) } else { ((middle[0] - reach).clamp(0., w), (middle[0] + reach).clamp(0., w)) };
        all.extend([[0., y, left, high], [right, y, w - right, high]]);
        y += high;
    }
    all.retain(|r| r[2] > 0. && r[3] > 0.);
    all
}

/// `rows` of a window whose corners are round (`round`: from the upper left one, clockwise): there they are lines, each
/// `line` high and as long as the corner leaves it.
fn rounded(rows: Vec<Rect>, round: [f32; 4], room: [f32; 2], line: f32) -> Vec<Rect> {
    let [upper_left, upper_right, lower_right, lower_left] = round;
    let ([w, h], top, foot) = (room, upper_left.max(upper_right), lower_left.max(lower_right));
    if top + foot <= 0. {
        return rows;
    }
    // How much a corner of this radius takes of a line that far from its edge.
    let takes = |radius: f32, far: f32| {
        let up = (radius - far).max(0.);
        radius - (radius * radius - up * up).max(0.).sqrt()
    };
    let mut all = Vec::with_capacity(rows.len() + 32);
    for [x, from, wide, high] in rows {
        let (mut y, end) = (from, from + high);
        while y < end - 0.001 {
            let whole = y >= top - 0.001 && y < h - foot - 0.001;
            let next = if whole { end.min(h - foot) } else { end.min(y + line) };
            let (above, below) = ((y + next) / 2., h - (y + next) / 2.);
            let left = x.max(takes(upper_left, above)).max(takes(lower_left, below));
            let right = (x + wide).min(w - takes(upper_right, above).max(takes(lower_right, below)));
            if right > left {
                all.push([left, y, right - left, next - y]);
            }
            y = next;
        }
    }
    all
}

pub struct WipeView {
    model: Entity<AppModel>,
    /// What was drawn last, and when: the video card holds it until it is told.
    last: Option<(Arc<RenderImage>, Instant)>,
    /// How it lies round its button, for this size of the picture.
    rays: Option<(Rays, [usize; 2], [f32; 2], Rect)>,
    /// The most pixels this computer paints in time.
    most: f32,
    /// Waits for the window to have something to show.
    waits: Option<Task<()>>,
}

impl WipeView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |this, model, cx| {
            if this.last.is_some() || !matches!(model.read(cx).win.wipe, Wipe::Over) {
                cx.notify();
            }
        })
        .detach();
        Self { model, last: None, rays: None, most: SOFT, waits: None }
    }

    fn wait(&mut self, cx: &mut Context<Self>) {
        const LOOK: Duration = Duration::from_millis(15);
        if self.waits.is_some() {
            return;
        }
        let model = self.model.clone();
        self.waits = Some(cx.spawn(async move |_, cx: &mut gpui_kit::AsyncApp| {
            let mut waited = Duration::ZERO;
            // Two frames at the least, so that what is behind the ground has been laid out.
            while waited < LOOK * 3 || (waited < LATEST && cx.update(|cx| model.read(cx).still_empty())) {
                cx.background_executor().timer(LOOK).await;
                waited += LOOK;
            }
            model.update(cx, |m, cx| m.wipe_bursts(cx));
        }));
    }

    /// The light at this moment, and how far from its button the old window has gone.
    fn paint(&mut self, stage: Stage, held: bool, button: Rect, room: Size<Pixels>, around: Around) -> Option<(Arc<RenderImage>, f32)> {
        let room = [room.width.as_f32().max(1.), room.height.as_f32().max(1.)];
        let (w, h) = soft(room[0], room[1], self.most);
        let (w, h) = (w.max(1), h.max(1));
        let begun = Instant::now();
        if self.rays.as_ref().is_none_or(|(_, size, of, from)| (*size, *of, *from) != ([w, h], room, button)) {
            self.rays = Some((Rays::new(w, h, room, button), [w, h], room, button));
        }
        let rays = &self.rays.as_ref()?.0;
        let (px, gone) = match stage {
            Stage::Gathers { charge, time } => (rays.gathers(charge, time, around), 0.),
            Stage::Bursts { t, time } => (rays.bursts(t, time, held, around), rays.gone(t)),
            Stage::Waits | Stage::Over => return None,
        };
        // One that cannot keep up paints it smaller from the next frame on: it is only a little softer.
        if begun.elapsed() > SLOW {
            self.most = (self.most * 0.75).max(LEAST);
        }
        Some((image(px, w, h)?, gone))
    }

    fn forget(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((last, _)) = self.last.take() {
            cx.drop_image(last, Some(window));
        }
    }

    /// It is over: its pictures go with it.
    fn ends(&mut self, shots: [Option<Arc<Shot>>; 2], window: &mut Window, cx: &mut Context<Self>) {
        self.forget(window, cx);
        self.rays = None;
        for shot in shots.into_iter().flatten() {
            cx.drop_image(shot.whole.clone(), Some(window));
        }
        let model = self.model.clone();
        cx.defer(move |cx| {
            model.update(cx, |m, cx| {
                m.win.wipe = Wipe::Over;
                cx.notify();
            });
        });
    }
}

impl Render for WipeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        let (p, room) = (theme::colors(cx), crate::chrome::room(window));
        let mut waits = false;
        // Whether something of the old window, or the ground, stands over what is there.
        let (old, new, held, from, stands, stage) = match &m.win.wipe {
            Wipe::Over => {
                self.waits = None;
                self.rays = None;
                self.forget(window, cx);
                return div();
            }
            Wipe::Gathers { from, old, since, ebbs } => {
                let ebbed = ebbs.map_or(0., |e| e.elapsed().as_secs_f32() / motion::d(EBBS).as_secs_f32());
                let stage = match since.map(|s| s.elapsed()) {
                    _ if ebbed >= 1. => Stage::Over,
                    None => Stage::Waits,
                    Some(gone) => Stage::Gathers {
                        charge: gathered(gone) * (1. - motion::ease_in_out(ebbed)),
                        time: gone.as_secs_f32() / motion::slow(),
                    },
                };
                (old.clone(), None, false, *from, false, stage)
            }
            Wipe::Covers { old, new, held, alone } => {
                waits = *alone && m.shown;
                (old.clone(), new.clone(), held.is_some(), None, true, Stage::Waits)
            }
            Wipe::Bursts { old, new, held, since } => {
                let from = held.or_else(|| m.updates.places.get(m.light_place()));
                (old.clone(), new.clone(), held.is_some(), from, true, stage(since.elapsed(), held.is_some()))
            }
        };
        if waits {
            self.wait(cx);
        }
        if stage == Stage::Over || motion::reduced() {
            self.ends([old, new], window, cx);
            return div();
        }
        let high = room.height.as_f32();
        // Nothing is known of a place: where the pill stands as a rule.
        let button = from.unwrap_or([room.width.as_f32() * 0.62, 8., 100., 30.]);
        let mut gone = 0.;
        // The next one has a picture of this window: it stays as it is there.
        let still = self.last.is_some() && crate::handover::still();
        if stage != Stage::Waits && !still {
            window.request_animation_frame();
            let calm = matches!(stage, Stage::Gathers { .. })
                && self.last.as_ref().is_some_and(|(_, at)| at.elapsed() < CALM);
            if !calm {
                let c = Rgba::from(p.bg);
                let around = Around {
                    old: old.as_deref().map(|s| &s.glass),
                    new: new.as_deref().map(|s| &s.glass),
                    ground: [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8),
                    night: p.dark,
                };
                let now = Instant::now();
                let painted = self.paint(stage, held, button, room, around);
                self.forget(window, cx);
                if let Some((light, far)) = painted {
                    self.last = Some((light, now));
                    gone = far;
                }
            }
        }
        let light = self.last.as_ref().map(|(light, _)| light.clone());
        let whole = old.as_ref().filter(|_| stands).map(|s| s.whole.clone());
        // In whole pixels of the screen, or the rows would show.
        let scale = window.scale_factor();
        let step = (high * scale / 160.).ceil().max(4.) / scale;
        let ground: Option<Hsla> = (stands && whole.is_none()).then_some(p.bg);
        // The picture of the old window has its own.
        let corners = crate::chrome::round(window);
        div().absolute().inset_0().overflow_hidden().child(
            canvas(
                |_, _, _| (),
                move |all: Bounds<Pixels>, _, window, _| {
                    let (w, h) = (all.size.width, all.size.height);
                    let mut lay = |seen: Bounds<Pixels>, whole: Bounds<Pixels>, picture: Arc<RenderImage>| {
                        if let Err(e) = window.paint_image(seen, whole, Corners::default(), picture, 0, false) {
                            tracing::debug!("The light could not be drawn: {e:#}");
                        }
                    };
                    let room = [w.as_f32(), h.as_f32()];
                    let mut rows = if stands { beyond(gone, button, room, step) } else { Vec::new() };
                    if ground.is_some() {
                        let Corners { top_left, top_right, bottom_right, bottom_left } = corners;
                        rows = rounded(rows, [top_left, top_right, bottom_right, bottom_left].map(Pixels::as_f32), room, 1. / scale);
                    }
                    let rows = rows.into_iter().map(|[x, y, wide, high]| Bounds {
                        origin: point(all.origin.x + px(x), all.origin.y + px(y)),
                        size: size(px(wide), px(high)),
                    });
                    match (whole, ground) {
                        (Some(whole), _) => rows.for_each(|row| lay(row, all, whole.clone())),
                        (None, Some(ground)) => rows.for_each(|row| window.paint_quad(fill(row, ground))),
                        (None, None) => {}
                    }
                    if let Some(light) = light {
                        // A point more on each side: at its edge a picture is mixed with what lies beside it.
                        let of = light.size(0);
                        let (dx, dy) = (w / of.width.0 as f32, h / of.height.0 as f32);
                        let wide = Bounds {
                            origin: point(all.origin.x - dx, all.origin.y - dy),
                            size: size(w + dx * 2., h + dy * 2.),
                        };
                        if let Err(e) = window.paint_image(all, wide, corners, light, 0, false) {
                            tracing::debug!("The light could not be drawn: {e:#}");
                        }
                    }
                },
            )
            .absolute()
            .size_full(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_of_any_size_is_painted_in_half_a_million_points() {
        assert_eq!(soft(1000., 600., SOFT), (500, 300), "never more than half of it");
        for most in [SOFT, LEAST] {
            for (w, h) in [(2560., 1400.), (3840., 2160.), (900., 2400.)] {
                let (x, y) = soft(w, h, most);
                assert!((x * y) as f32 <= most && (x * y) as f32 > most * 0.9, "{x} {y}");
                assert!((x as f32 / y as f32 - w / h).abs() < 0.01);
            }
        }
    }

    #[test]
    fn a_picture_that_is_none_is_not_taken() {
        assert!(Shot::of(Picture::default()).is_none());
        let shot = Shot::of(Picture { px: vec![7; 40 * 30 * 4], w: 40, h: 30, over: vec![[2, 2, 9, 9]] }).unwrap();
        assert_eq!(shot.whole.size(0), size(gpui_kit::DevicePixels(40), gpui_kit::DevicePixels(30)));
    }

    /// The burst goes on from what the window before this one gathered, or gathers it first.
    #[test]
    fn one_stage_follows_the_other() {
        let ms = Duration::from_millis;
        assert_eq!(stage(ms(0), true), Stage::Bursts { t: 0., time: 0. });
        assert_eq!(stage(BURSTS, true), Stage::Over);
        assert_eq!(stage(ms(0), false), Stage::Gathers { charge: 0., time: 0. });
        assert!(matches!(stage(GATHERS, false), Stage::Bursts { t, .. } if t < 0.001));
        assert!(matches!(stage(BURSTS, false), Stage::Bursts { t, .. } if t < 1.));
        assert_eq!(stage(GATHERS + BURSTS, false), Stage::Over);
        assert_eq!(gathered(ms(60_000)), 1., "it waits as long as it takes");
    }

    #[test]
    fn the_ground_has_the_corners_of_the_window() {
        let (room, round) = ([300., 200.], [11., 0., 11., 6.]);
        let area = |rows: &[Rect]| rows.iter().map(|r| r[2] * r[3]).sum::<f32>();
        let all = rounded(vec![[0., 0., 300., 200.]], round, room, 0.5);
        let cut: f32 = round.iter().map(|r| r * r * (1. - std::f32::consts::FRAC_PI_4)).sum();
        assert!((area(&all) + cut - 60_000.).abs() < 1.5, "{}", area(&all));
        assert!(all.len() < 80, "lines only where it is round");
        assert!(!all.iter().any(|r| r[0] < 5. && r[1] < 1.) && all.iter().any(|r| r[1] < 1. && r[0] + r[2] == 300.));
        // A row that ends before the corner, and one that begins in it.
        let some = vec![[0., 0., 100., 4.], [298., 190., 2., 10.]];
        assert!(rounded(some.clone(), round, room, 1.).iter().all(|r| r[0] + r[2] <= 100. || r[1] < 200. - 2.));
        assert_eq!(rounded(some.clone(), [0.; 4], room, 1.), some);
    }

    /// The rows of the old window and the round place without it make up the whole window, wherever the button is.
    #[test]
    fn what_is_left_of_the_old_window_is_all_that_is_farther_from_the_button() {
        let room = [1000., 600.];
        for button in [[620., 8., 100., 30.], [-30., 580., 50., 40.], [400., 300., 200., 32.]] {
            assert_eq!(beyond(0., button, room, 4.), [[0., 0., 1000., 600.]]);
            assert!(beyond(3000., button, room, 4.).is_empty());
            for gone in [3., 90., 420.] {
                let rows = beyond(gone, button, room, 4.);
                for (x, y) in (0..50).flat_map(|i| (0..30).map(move |j| (i as f32 * 20. + 7., j as f32 * 20. + 7.))) {
                    let out = |v: f32, from: f32, long: f32| (from - v).max(v - from - long).max(0.);
                    let away = out(x, button[0], button[2]).hypot(out(y, button[1], button[3]));
                    let in_rows = rows.iter().filter(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]).count();
                    // Within a row's height of the edge it is as the row has it.
                    if (away - gone).abs() > 24. {
                        assert_eq!(in_rows, usize::from(away > gone), "{x} {y} {away} {gone}");
                    }
                    assert!(in_rows <= 1);
                }
            }
        }
    }
}
