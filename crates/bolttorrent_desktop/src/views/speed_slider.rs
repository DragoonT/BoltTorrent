//! A speed limit as a slider: the ready-made speeds are its notches, «no limit» the last one, and
//! the speed there is now is drawn on the same scale, so one sees what a limit would hold back.
//!
//! The speed menu has two of them (`views::speed_panel`); it is a control of its own. Whoever shows
//! it gives it what there is ([`SpeedSlider::set`]) and hears of the hand ([`Slid`]): the notch
//! under it at every step, the limit once it is let go. The wheel and the keys are let go of a
//! moment after their last step.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui_kit::{
    BorderStyle, Bounds, Context, CursorStyle, DispatchPhase, EventEmitter, FontWeight, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Render,
    ScrollDelta, ScrollEvent, Styled as _, Task, Window, canvas, div, fill, point, prelude::FluentBuilder as _,
    px, quad, size,
};

use crate::{
    motion,
    theme::{self, Words as _},
    views::{speed_menu::kib, tablo::text_width},
};

/// The wheel and the keys take effect once they rest for this long.
pub const LETS_GO: Duration = Duration::from_millis(450);
/// A touchpad goes this far for a notch.
const NOTCH_PX: f32 = 28.;

const TRACK_H: f32 = 6.;
const KNOB: f32 = 20.;
const GAP: f32 = 2.;

/// Where the speeds lie on the line, 0 to 1: the notches at equal distances, from nothing at its
/// beginning to «no limit» at its end.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Scale {
    steps: Vec<u32>,
}

impl Scale {
    /// The user's speeds; a limit that is none of them has a notch of its own while it holds.
    pub fn new(steps: &[u32], now: Option<u32>) -> Self {
        let mut steps = steps.to_vec();
        steps.extend(now);
        steps.sort_unstable();
        steps.dedup();
        Scale { steps }
    }

    /// The last notch: no limit.
    pub fn end(&self) -> usize {
        self.steps.len()
    }

    /// The limit at a notch; none: no limit.
    pub fn limit(&self, notch: usize) -> Option<u32> {
        self.steps.get(notch).copied()
    }

    pub fn notch(&self, limit: Option<u32>) -> usize {
        limit.map_or(self.end(), |k| self.steps.partition_point(|s| *s < k))
    }

    pub fn place(&self, notch: usize) -> f32 {
        (notch.min(self.end()) + 1) as f32 / (self.end() + 1) as f32
    }

    /// The notch nearest to a place.
    pub fn near(&self, x: f32) -> usize {
        let n = (self.end() + 1) as f32;
        ((x * n).round() as i32 - 1).clamp(0, self.end() as i32) as usize
    }

    /// Where a speed is; one over the last notch comes ever nearer to the end.
    pub fn speed(&self, bps: u64) -> f32 {
        let k = bps as f32 / 1024.;
        let part = 1. / (self.end() + 1) as f32;
        let (mut from, mut at) = (0., 0.);
        for s in self.steps.iter().map(|s| *s as f32) {
            if k <= s {
                return at + part * (k - from) / (s - from).max(1.);
            }
            (from, at) = (s, at + part);
        }
        let over = from.max(1024.);
        at + part * (1. - over / (k - from + over))
    }
}

/// The words under the notches and where each begins, in pixels of a line `width` long:
/// with units where all of them have room, else a unit where it changes; what still finds no room
/// is left out, never the end or the notch `at`.
fn labels(scale: &Scale, at: usize, width: f32, wide: impl Fn(&str) -> f32) -> Vec<(usize, f32, String)> {
    const AIR: f32 = 7.;
    let whole = |i: usize| scale.limit(i).map_or_else(|| "∞".to_owned(), kib);
    // «5 MB/s» without its unit: the number before the space.
    let bare = |s: &str| s.split('\u{a0}').next().unwrap_or(s).to_owned();
    let unit = |i: usize| whole(i).split_once('\u{a0}').map(|(_, u)| u.to_owned());
    let all: Vec<usize> = (0..=scale.end()).collect();
    let spot = |i: usize, text: String| {
        let w = wide(&text);
        // The words of the last notch end with the line.
        let x = (scale.place(i) * width).min(width - w / 2.).max(w / 2.);
        (i, x, w, text)
    };
    let clear = |a: &(usize, f32, f32, String), b: &(usize, f32, f32, String)| (a.1 - b.1).abs() >= (a.2 + b.2) / 2. + AIR;
    let full: Vec<_> = all.iter().map(|i| spot(*i, whole(*i))).collect();
    let short: Vec<_> = (all.iter())
        .map(|i| spot(*i, if *i > 0 && unit(*i) == unit(*i - 1) { bare(&whole(*i)) } else { whole(*i) }))
        .collect();
    let fits = |v: &[(usize, f32, f32, String)]| v.windows(2).all(|w| clear(&w[0], &w[1]));
    let mut out = if fits(&full) {
        full
    } else if fits(&short) {
        short
    } else {
        let mut kept: Vec<(usize, f32, f32, String)> = Vec::new();
        for i in [scale.end(), at.min(scale.end())].into_iter().chain(all) {
            let s = &full[i];
            if kept.iter().all(|k| k.0 != s.0 && clear(k, s)) {
                kept.push(s.clone());
            }
        }
        kept
    };
    out.sort_by_key(|l| l.0);
    out.into_iter().map(|(i, x, w, text)| (i, x - w / 2., text)).collect()
}

/// What the hand does with the slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slid {
    /// It is on another notch, not let go yet.
    Moves,
    /// Let go: the limit, or none.
    Set(Option<u32>),
}

struct Hand {
    notch: usize,
    /// The button is down; else the wheel or the keys, until they rest.
    drags: bool,
    _rests: Option<Task<()>>,
}

pub struct SpeedSlider {
    name: &'static str,
    width: f32,
    steps: Vec<u32>,
    now: Option<u32>,
    /// Something else than the user's own limit holds the speed.
    held: bool,
    live: u64,
    /// The keys are on it.
    lit: bool,
    hand: Option<Hand>,
    wheel: f32,
    line: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<Slid> for SpeedSlider {}

impl SpeedSlider {
    /// Its line begins and ends this far inside of it: half the knob.
    pub const AIR: f32 = KNOB / 2.;

    /// `name`: what the tests find it by; `width`: of its line, in pixels.
    pub fn new(name: &'static str, width: f32) -> Self {
        SpeedSlider {
            name,
            width,
            steps: Vec::new(),
            now: None,
            held: false,
            live: 0,
            lit: false,
            hand: None,
            wheel: 0.,
            line: Rc::default(),
        }
    }

    /// The user's speeds, the limit that holds now, whether it is `held` by something else than
    /// their own choice, and the speed there is.
    pub fn set(&mut self, steps: &[u32], now: Option<u32>, held: bool, live: u64, cx: &mut Context<Self>) {
        if self.steps == steps && (self.now, self.held, self.live) == (now, held, live) {
            return;
        }
        if self.steps != steps {
            self.steps = steps.to_vec();
            self.hand = None;
        }
        (self.now, self.held, self.live) = (now, held, live);
        cx.notify();
    }

    /// The text's size has changed, and the line with it.
    pub fn set_width(&mut self, width: f32, cx: &mut Context<Self>) {
        if self.width != width {
            self.width = width;
            cx.notify();
        }
    }

    pub fn light(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.lit != on {
            self.lit = on;
            cx.notify();
        }
    }

    /// A hand on it keeps the notches it began with, though the limit it left had one of its own.
    fn scale(&self) -> Scale {
        Scale::new(&self.steps, self.now)
    }

    fn notch(&self) -> usize {
        self.hand.as_ref().map_or_else(|| self.scale().notch(self.now), |h| h.notch)
    }

    /// The limit under the hand, or the one that holds.
    pub fn limit(&self) -> Option<u32> {
        self.scale().limit(self.notch())
    }

    /// The hand is on it, and what it chose does not hold yet.
    pub fn moves(&self) -> bool {
        self.hand.as_ref().is_some_and(|h| h.notch != self.scale().notch(self.now))
    }

    fn to(&mut self, notch: usize, drags: bool, cx: &mut Context<Self>) {
        let was = self.notch();
        let _rests = (!drags).then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LETS_GO).await;
                let _ = this.update(cx, |this, cx| this.let_go(cx));
            })
        });
        self.hand = Some(Hand { notch, drags, _rests });
        if was != notch {
            cx.emit(Slid::Moves);
        }
        cx.notify();
    }

    /// So many notches on, or back; it holds a moment later.
    pub fn step(&mut self, by: i32, cx: &mut Context<Self>) {
        let to = (self.notch() as i32 + by).clamp(0, self.scale().end() as i32) as usize;
        if to != self.notch() {
            self.to(to, false, cx);
        }
    }

    /// What the hand chose holds from now on.
    pub fn let_go(&mut self, cx: &mut Context<Self>) {
        let Some(h) = self.hand.take() else { return };
        let scale = self.scale();
        let limit = scale.limit(h.notch);
        if h.notch != scale.notch(self.now) {
            cx.emit(Slid::Set(limit));
        }
        cx.notify();
    }

    /// Back to the limit that holds; false when no hand was on it.
    pub fn forget(&mut self, cx: &mut Context<Self>) -> bool {
        let had = self.hand.take().is_some();
        if had {
            cx.emit(Slid::Moves);
            cx.notify();
        }
        had
    }

    fn drag(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let line = self.line.get();
        let at = (x - line.left()).as_f32() / line.size.width.as_f32().max(1.);
        let notch = self.scale().near(at);
        if self.hand.as_ref().is_none_or(|h| !h.drags || h.notch != notch) {
            self.to(notch, true, cx);
        }
    }

    fn wheel(&mut self, e: &ScrollEvent, cx: &mut Context<Self>) {
        let notches = match e.delta {
            // A notch of the wheel is a notch here, however many lines it stands for.
            ScrollDelta::Lines(d) if d.y != 0. => d.y.signum() as i32,
            ScrollDelta::Lines(_) => 0,
            ScrollDelta::Pixels(d) => {
                self.wheel += d.y.as_f32();
                let n = (self.wheel / NOTCH_PX).trunc();
                self.wheel -= n * NOTCH_PX;
                n as i32
            }
        };
        self.step(notches, cx);
    }
}

impl Render for SpeedSlider {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let scale = self.scale();
        let notch = self.notch();
        let width = self.width;
        // It glides from notch to notch under a pointer; the keys are there at once.
        let keys = self.lit && self.hand.as_ref().is_none_or(|h| !h.drags);
        let knob = motion::tween_unless(window, cx, self.name, scale.place(notch), motion::HOVER, keys);
        let live = scale.speed(self.live);
        let dragged = self.hand.as_ref().is_some_and(|h| h.drags);
        let free = notch == scale.end();
        let size_12 = theme::fs(11.);
        let words = labels(&scale, notch, width, |s| text_width(window, s, size_12, FontWeight::MEDIUM));

        let cuts: Vec<f32> = (0..scale.end()).map(|i| scale.place(i)).collect();
        let (lit, held) = (self.lit, self.held && !self.moves());
        let line = self.line.clone();
        let this = cx.entity().downgrade();
        let track = canvas(
            move |b, _, _| line.set(b),
            move |b, (), window, _| {
                let y = b.center().y - px(TRACK_H / 2.);
                let at = |x: f32| b.left() + b.size.width * x;
                // From `a` to `z` of the line, with a gap at each notch.
                let mut bar = |a: f32, z: f32, color| {
                    let ends = cuts.iter().copied().filter(|c| *c > a && *c < z).chain([z]);
                    let mut from = a;
                    for to in ends {
                        let left = at(from) + if cuts.contains(&from) { px(GAP / 2.) } else { px(0.) };
                        let right = at(to) - if cuts.contains(&to) { px(GAP / 2.) } else { px(0.) };
                        if right > left {
                            let piece = Bounds { origin: point(left, y), size: size(right - left, px(TRACK_H)) };
                            window.paint_quad(fill(piece, color).corner_radii(px(1.5)));
                        }
                        from = to;
                    }
                };
                // What is over the limit is out of reach: paler.
                bar(0., knob, p.raise_3);
                bar(knob, 1., p.raise_3.opacity(0.45));
                bar(0., live.min(knob), p.text_2);
                if live > knob {
                    bar(knob, live, p.amber);
                }
                let r = KNOB / 2. + if dragged { 1. } else { 0. };
                let middle = point(at(knob), b.center().y);
                let round = |r: f32| Bounds { origin: middle - point(px(r), px(r)), size: size(px(2. * r), px(2. * r)) };
                if lit {
                    let ring = round(r + 3.);
                    window.paint_quad(quad(ring, px(r + 3.), gpui_kit::transparent_black(), px(2.), p.text_3, BorderStyle::Solid));
                }
                // A limit is amber, as it is on the button in the title.
                let face = if free { p.text } else { p.amber };
                let face = if held { theme::mix(face, p.menu, 0.5) } else { face };
                window.paint_quad(quad(round(r), px(r), face, px(3.), p.menu, BorderStyle::Solid));
                // The rest of a drag goes on wherever the pointer is.
                if dragged {
                    let (moves, ups) = (this.clone(), this);
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture {
                            let _ = moves.update(cx, |s, cx| match e.pressed_button {
                                Some(MouseButton::Left) => s.drag(e.position.x, cx),
                                // It was let go where nobody saw it.
                                _ => s.let_go(cx),
                            });
                        }
                    });
                    window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                            let _ = ups.update(cx, |s, cx| s.let_go(cx));
                        }
                    });
                }
            },
        )
        .size_full();

        let high = theme::fs(14.);
        div()
            .named(self.name)
            .w(px(width + KNOB))
            .px(px(Self::AIR))
            .py(px(3.))
            .cursor(CursorStyle::PointingHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.drag(e.position.x, cx);
                }),
            )
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                cx.stop_propagation();
                this.wheel(e, cx);
            }))
            .child(div().h(px(KNOB + 2.)).w(px(width)).child(track))
            .child(div().relative().w(px(width)).h(high).mt(px(1.)).children(words.into_iter().map(|(i, x, text)| {
                div()
                    .absolute()
                    .left(px(x))
                    .text_size(size_12)
                    .line_height(high)
                    .whitespace_nowrap()
                    .text_color(if i == notch { p.text } else { p.text_3 })
                    .when(i == notch, |d| d.font_weight(FontWeight::MEDIUM))
                    .child(text)
            })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, own_lang, set_lang};

    const MB: u32 = 1024;

    #[test]
    fn the_notches_lie_at_equal_distances_and_no_limit_at_the_end() {
        let s = Scale::new(&[MB, 2 * MB, 5 * MB], None);
        assert_eq!((s.end(), s.place(0), s.place(1), s.place(3)), (3, 0.25, 0.5, 1.));
        assert_eq!((s.limit(1), s.limit(3)), (Some(2 * MB), None));
        for i in 0..=s.end() {
            assert_eq!(s.near(s.place(i)), i);
            assert_eq!(s.notch(s.limit(i)), i);
        }
        // Between two of them the nearer one; before the first and past the end these.
        assert_eq!((s.near(0.36), s.near(0.4), s.near(-1.), s.near(3.)), (0, 1, 0, 3));
        // A limit of one's own stands among them.
        let s = Scale::new(&[MB, 5 * MB], Some(700));
        assert_eq!((s.end(), s.notch(Some(700)), s.limit(0)), (3, 0, Some(700)));
        assert_eq!(Scale::new(&[MB], Some(MB)).end(), 1);
    }

    #[test]
    fn a_speed_lies_between_its_notches_and_never_past_the_end() {
        let s = Scale::new(&[MB, 2 * MB, 5 * MB], None);
        let at = |kib: u32| s.speed(u64::from(kib) * 1024);
        assert_eq!((at(0), at(512), at(MB), at(2 * MB)), (0., 0.125, 0.25, 0.5));
        assert!((at(5 * MB) - 0.75).abs() < 1e-4);
        let mut last: f32 = 0.;
        for mb in [6, 8, 20, 100, 1000] {
            let now = at(mb * MB);
            assert!(now > last.max(0.75) && now < 1., "{mb}: {now}");
            last = now;
        }
        // No speeds at all: only «no limit».
        let none = Scale::new(&[], None);
        assert_eq!((none.end(), none.speed(0)), (0, 0.));
        assert!(none.speed(1 << 30) < 1.);
    }

    #[test]
    fn the_words_have_units_where_there_is_room_and_never_touch() {
        let _g = own_lang();
        set_lang(Lang::En);
        let wide = |s: &str| s.chars().count() as f32 * 6.;
        let said = |steps: &[u32], at: usize, width: f32| {
            let scale = Scale::new(steps, None);
            let all = labels(&scale, at, width, wide);
            for w in all.windows(2) {
                let room = w[1].1 - w[0].1 - wide(&w[0].2);
                assert!(room > 0., "{all:?}");
            }
            all.into_iter().map(|(_, _, s)| s.replace('\u{a0}', " ")).collect::<Vec<_>>()
        };
        let down = [MB, 2 * MB, 5 * MB, 10 * MB, 20 * MB];
        assert_eq!(said(&down, 0, 400.), ["1 MB/s", "2 MB/s", "5 MB/s", "10 MB/s", "20 MB/s", "∞"]);
        assert_eq!(said(&down, 0, 240.), ["1 MB/s", "2", "5", "10", "20", "∞"]);
        let up = [256, 512, MB, 2 * MB, 5 * MB];
        assert_eq!(said(&up, 0, 300.), ["256 KB/s", "512", "1 MB/s", "2", "5", "∞"]);
        // Too many for the line: the notch in use and the end are among those that are left.
        let many: Vec<u32> = (1..=14).map(|i| i * 10 * MB).collect();
        let left = said(&many, 7, 300.);
        assert!(left.len() < 15 && left.contains(&"80 MB/s".to_owned()) && left.last().unwrap() == "∞", "{left:?}");
    }
}
