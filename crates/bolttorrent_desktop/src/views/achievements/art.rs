//! The trophies (round 15): every award is a thing of its own, drawn as a Lottie animation by
//! `tools/trophies` and bundled as `assets/trophies/<key>.tgs`. A family of steps is one idea
//! carried further (candle, torch, bowl of fire, sun), made of its tier's metal.
//!
//! A trophy rests on its poster frame. It plays one loop when there is a reason (an unlock, a
//! pick, the pointer resting on it) and comes to rest again; with reduced motion it never moves.
//! One not earned yet is the same thing without its colours; a secret one stays under a cloth.
//!
//! The resting pictures are drawn off the main thread, once for each size, and kept. A playing
//! trophy is drawn as it is shown: 1 to 4 ms a frame, and only while it plays.

use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{
    App, Bounds, Corners, Div, Global, ParentElement as _, Pixels, RenderImage, Styled as _,
    Window, canvas, div, prelude::FluentBuilder as _, px,
};

use super::lottie::{self, Lottie};
use crate::{
    api::{Award, AwardState, Tier},
    motion,
};

// `TROPHIES`: every bundled trophy, `(key, .tgs)`, sorted by key (written by build.rs from
// `assets/trophies/`).
include!(concat!(env!("OUT_DIR"), "/trophy_assets.rs"));

/// The covered trophy that stands for a secret not found yet.
const COVERED: &str = "hidden";
/// How much of a trophy not earned yet shows.
const UNEARNED: f32 = 0.42;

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

/// Where a playing trophy stands: each place has its own running picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// The big one of the gallery's panel.
    Panel,
    Card(Award),
    Toast(u64),
}

/// How long one loop takes.
pub fn length() -> Duration {
    Duration::from_secs_f32(lottie::FRAMES / lottie::FPS * motion::slow())
}

/// A trophy at rest, `w` px wide and high.
pub fn badge(award: Award, shown: Shown, w: f32) -> Div {
    frame(award, shown, w, None)
}

/// A trophy at frame `tick` of its loop; None: at rest.
pub fn playing(award: Award, shown: Shown, w: f32, place: Place, tick: Option<u32>) -> Div {
    frame(award, shown, w, Some((place, tick)))
}

/// The frame shown at `now` of a loop that began at `since`, counted from the resting one;
/// None: it is over. A loop has 60 frames a second, so on a faster screen the same picture is
/// shown more than once.
pub fn tick(since: Instant, now: Instant) -> Option<u32> {
    let k = now.saturating_duration_since(since).as_secs_f32() / length().as_secs_f32();
    (k < 1.).then_some((k * lottie::FRAMES) as u32)
}

fn frame(award: Award, shown: Shown, w: f32, play: Option<(Place, Option<u32>)>) -> Div {
    let key = key(award, shown);
    let grey = shown != Shown::Earned;
    let picture = canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, cx| {
            paint(key, grey, bounds, play, window, cx);
        },
    )
    .size_full();
    div()
        .flex_shrink_0()
        .size(px(w))
        .when(grey, |d| d.opacity(UNEARNED))
        .child(picture)
}
fn key(award: Award, shown: Shown) -> &'static str {
    match shown {
        Shown::Hidden => COVERED,
        Shown::Earned | Shown::Locked => award.rule().key,
    }
}

/// The colour of a tier on a dark or a light panel, for its words and dots
/// (`achievements::tier_color`); `None`: single and secret awards.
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

// ---- the shelf ------------------------------------------------------------------------------------

/// Something made off the main thread.
enum Made<T> {
    Asked,
    Ready(Arc<T>),
    /// The file could not be read: nothing is drawn (the tests read every bundled one).
    Failed,
}

impl<T> Made<T> {
    fn from(x: Option<T>) -> Self {
        x.map_or(Made::Failed, |x| Made::Ready(Arc::new(x)))
    }

    fn get(&self) -> Option<Arc<T>> {
        match self {
            Made::Ready(x) => Some(x.clone()),
            Made::Asked | Made::Failed => None,
        }
    }
}

/// The trophies read so far, their resting pictures by size, and the running ones.
#[derive(Default)]
struct Shelf {
    read: HashMap<&'static str, Made<Lottie>>,
    stills: HashMap<(&'static str, u32), Made<RenderImage>>,
    /// The picture each place shows now; the next one takes its room in the sprite atlas.
    moving: HashMap<Place, Moving>,
}

/// One frame of a running trophy, kept until the next one is drawn.
struct Moving {
    key: &'static str,
    side: u32,
    tick: u32,
    picture: Arc<RenderImage>,
}

impl Global for Shelf {}
fn find(key: &str) -> Option<&'static [u8]> {
    TROPHIES
        .binary_search_by(|(k, _)| (*k).cmp(key))
        .ok()
        .map(|i| TROPHIES[i].1)
}

fn image(trophy: &Lottie, t: f32, side: u32) -> Option<RenderImage> {
    let buffer = image::RgbaImage::from_raw(side, side, trophy.frame(t, side)?)?;
    Some(RenderImage::new(vec![image::Frame::new(buffer)]))
}

/// The read trophy, or None while it is being read.
fn trophy(key: &'static str, cx: &mut App) -> Option<Arc<Lottie>> {
    if let Some(made) = cx.default_global::<Shelf>().read.get(key) {
        return made.get();
    }
    cx.default_global::<Shelf>().read.insert(key, Made::Asked);
    cx.spawn(async move |cx| {
        let read = cx
            .background_executor()
            .spawn(async move { find(key).and_then(Lottie::read) })
            .await;
        cx.update(|cx| {
            cx.default_global::<Shelf>()
                .read
                .insert(key, Made::from(read));
            cx.refresh_windows();
        });
    })
    .detach();
    None
}

/// The resting picture, or None while it is being drawn.
fn still(key: &'static str, side: u32, cx: &mut App) -> Option<Arc<RenderImage>> {
    if let Some(made) = cx.default_global::<Shelf>().stills.get(&(key, side)) {
        return made.get();
    }
    let trophy = trophy(key, cx)?;
    cx.default_global::<Shelf>()
        .stills
        .insert((key, side), Made::Asked);
    cx.spawn(async move |cx| {
        let drawn = cx
            .background_executor()
            .spawn(async move { image(&trophy, trophy.poster, side) })
            .await;
        cx.update(|cx| {
            cx.default_global::<Shelf>()
                .stills
                .insert((key, side), Made::from(drawn));
            cx.refresh_windows();
        });
    })
    .detach();
    None
}

/// Takes the running picture of a place away, from the sprite atlas too.
fn forget(place: Place, window: Option<&mut Window>, cx: &mut App) {
    if let Some(last) = cx.default_global::<Shelf>().moving.remove(&place) {
        cx.drop_image(last.picture, window);
    }
}

/// The picture a place shows at frame `tick` of its loop (0 is the resting one). It is drawn
/// here and now, unless it is there from the last time.
fn run(
    place: Place,
    key: &'static str,
    side: u32,
    tick: u32,
    window: Option<&mut Window>,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    if let Some(m) = cx.default_global::<Shelf>().moving.get(&place)
        && (m.key, m.side, m.tick) == (key, side, tick)
    {
        return Some(m.picture.clone());
    }
    let trophy = trophy(key, cx)?;
    let picture = Arc::new(image(&trophy, trophy.poster + tick as f32, side)?);
    let now = Moving {
        key,
        side,
        tick,
        picture: picture.clone(),
    };
    if let Some(last) = cx.default_global::<Shelf>().moving.insert(place, now) {
        cx.drop_image(last.picture, window);
    }
    Some(picture)
}

/// What to show now. `play`: the place and the frame of its loop, None at rest.
///
/// A loop ends on the resting picture without a gap: until that one is made (the toast and the
/// panel start playing before they have ever rested) the place draws it itself, as it drew the
/// frames before.
fn picture(
    key: &'static str,
    side: u32,
    play: Option<(Place, Option<u32>)>,
    mut window: Option<&mut Window>,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    match play {
        Some((place, Some(tick))) => run(place, key, side, tick, window, cx)
            .or_else(|| still(key, side, cx)),
        // The panel's is big and there is one at a time: its own picture is its resting one.
        Some((Place::Panel, None)) => run(Place::Panel, key, side, 0, window, cx),
        Some((place, None)) => {
            let rest = still(key, side, cx);
            if rest.is_some() {
                forget(place, window.take(), cx);
                return rest;
            }
            let played = cx
                .default_global::<Shelf>()
                .moving
                .get(&place)
                .is_some_and(|m| (m.key, m.side) == (key, side));
            played.then(|| run(place, key, side, 0, window, cx))?
        }
        None => still(key, side, cx),
    }
}

fn paint(
    key: &'static str,
    grey: bool,
    bounds: Bounds<Pixels>,
    play: Option<(Place, Option<u32>)>,
    window: &mut Window,
    cx: &mut App,
) {
    let side = (f32::from(bounds.size.width) * window.scale_factor()).round() as u32;
    if side == 0 {
        return;
    }
    let play = play.map(|(place, tick)| (place, tick.filter(|_| !cx.reduce_motion())));
    if let Some((_, Some(_))) = play {
        window.request_animation_frame();
    }
    if let Some(picture) = picture(key, side, play, Some(window), cx) {
        let _ = window.paint_image(bounds, bounds, Corners::default(), picture, 0, grey);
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
    fn every_tier_has_its_own_colour() {
        for dark in [true, false] {
            let all: std::collections::HashSet<_> =
                TIERS.iter().map(|t| tier_hex(*t, dark)).collect();
            assert_eq!(all.len(), 5);
        }
    }

    /// Every award has a trophy of its own and there is one for the secrets; nothing else is
    /// bundled. Each is read, and each fills a good part of its square at rest and in the loop.
    #[test]
    fn every_award_has_a_trophy_that_draws() {
        let mut keys: Vec<&str> = Award::all().map(|a| a.rule().key).collect();
        keys.push(COVERED);
        keys.sort_unstable();
        let bundled: Vec<&str> = TROPHIES.iter().map(|(k, _)| *k).collect();
        assert_eq!(bundled, keys);
        const SIDE: u32 = 48;
        for key in keys {
            let t = Lottie::read(find(key).unwrap()).unwrap_or_else(|| panic!("{key}: not read"));
            for at in [t.poster, t.poster + 45., t.poster + 90., t.poster + 135.] {
                let px = t.frame(at, SIDE).unwrap();
                let solid = px.as_chunks::<4>().0.iter().filter(|p| p[3] > 200).count();
                let share = solid as f32 / (SIDE * SIDE) as f32;
                assert!(
                    (0.1..0.9).contains(&share),
                    "{key} at {at}: {share} of the square"
                );
            }
        }
    }

    /// A trophy comes to rest without a jump: the loop as the window plays it, from the resting
    /// frame round to it, ends on the very same picture, and neither its last step nor the seam
    /// of the file is bigger than a step elsewhere (a flash of lightning is a big step anywhere).
    #[test]
    fn every_loop_ends_where_it_rests() {
        const SIDE: u32 = 48;
        let step = |a: &[u8], b: &[u8]| {
            let off: u64 = a
                .iter()
                .zip(b)
                .map(|(a, b)| u64::from(a.abs_diff(*b)))
                .sum();
            off as f32 / a.len() as f32
        };
        let check = |key: &str, tgs: &[u8]| {
            let t = Lottie::read(tgs).unwrap();
            let count = lottie::FRAMES as usize;
            let at = |i: usize| t.frame(t.poster + i as f32, SIDE).unwrap();
            let rest = at(0);
            assert!(at(count) == rest, "{key}: the loop ends on another picture");
            let mut last = rest.clone();
            let steps: Vec<f32> = (1..=count)
                .map(|i| {
                    let now = at(i);
                    step(&std::mem::replace(&mut last, now), &last)
                })
                .collect();
            let seams = [count - 1, count - 1 - t.poster as usize];
            let usual = (0..count)
                .filter(|i| !seams.contains(i))
                .fold(0_f32, |m, i| m.max(steps[i]));
            for seam in seams {
                let seam = steps[seam];
                assert!(
                    seam <= usual * 1.3 + 0.5,
                    "{key}: the seam {seam}, elsewhere {usual}"
                );
            }
        };
        // 180 frames of each: every trophy on a thread of its own.
        std::thread::scope(|s| {
            for (key, tgs) in TROPHIES {
                s.spawn(move || check(key, tgs));
            }
        });
    }

    /// The blink of 2.3.0: the toast and the panel begin to play before they have ever rested,
    /// so when the loop was over nobody had drawn the resting picture yet and the place stood
    /// empty for a frame or two. Now a place that has played is never empty.
    #[gpui_kit::test]
    fn a_loop_ends_without_a_gap(cx: &mut gpui_kit::TestAppContext) {
        const SIDE: u32 = 40;
        let shown = |play: (Place, Option<u32>), key: &'static str, cx: &mut gpui_kit::TestAppContext| {
            cx.update(|cx| picture(key, SIDE, Some(play), None, cx))
                .map(|p| p.as_bytes(0).unwrap().to_vec())
        };
        for (place, key) in [
            (Place::Panel, "phoenix"),
            (Place::Toast(7), "up_1t"),
            (Place::Card(Award::Hush), "hush"),
        ] {
            let trophy = Lottie::read(find(key).unwrap()).unwrap();
            let rest = trophy.frame(trophy.poster, SIDE).unwrap();
            // Nothing to show while the file is read; then frame after frame.
            assert!(shown((place, Some(0)), key, cx).is_none());
            cx.run_until_parked();
            for tick in [0, 1, 90, 179] {
                let now = shown((place, Some(tick)), key, cx);
                assert_eq!(
                    now,
                    trophy.frame(trophy.poster + tick as f32, SIDE),
                    "{place:?} at {tick}"
                );
            }
            // The loop is over: the resting picture at once, and the same one ever after.
            assert!(shown((place, None), key, cx) == Some(rest.clone()), "{place:?}: a gap");
            cx.run_until_parked();
            assert!(shown((place, None), key, cx) == Some(rest), "{place:?}: a jump");
        }
        // Only the panel keeps a picture of its own at rest.
        let left = cx.update(|cx| cx.default_global::<Shelf>().moving.len());
        assert_eq!(left, 1);
    }

    /// A loop is cut into its own 60 frames a second and is over after the last one.
    #[test]
    fn a_tick_is_a_frame_of_the_loop() {
        let since = Instant::now();
        let at = |k: f32| tick(since, since + length().mul_f32(k));
        assert_eq!(at(0.), Some(0));
        assert_eq!(at(0.5), Some(90));
        assert_eq!(at(0.999), Some(179));
        assert_eq!(at(1.), None);
        // Not begun yet: it stands on its first frame.
        assert_eq!(tick(since + Duration::from_secs(1), since), Some(0));
    }
    /// Pictures for `tools/trophies/compare.py`, which holds them against rlottie's:
    /// `BOLTTORRENT_TROPHY_DUMP=<dir> cargo test -p bolttorrent-desktop dump_trophies -- --ignored`.
    #[test]
    #[ignore = "writes pictures for a comparison by hand"]
    fn dump_trophies() {
        let dir = std::path::PathBuf::from(std::env::var("BOLTTORRENT_TROPHY_DUMP").unwrap());
        let mut slowest = (0., "");
        for (key, tgs) in TROPHIES {
            let t = Lottie::read(tgs).unwrap();
            for at in [0, 37, 74, 111, 148] {
                std::fs::write(
                    dir.join(format!("{key}-{at}.bgra")),
                    t.frame(at as f32, 256).unwrap(),
                )
                .unwrap();
            }
            let began = Instant::now();
            for i in 0..36 {
                let _ = t.frame(i as f32 * 5., 168);
            }
            let ms = began.elapsed().as_secs_f32() * 1000. / 36.;
            println!("{key}: {ms:.2} ms a frame at 168 px");
            if ms > slowest.0 {
                slowest = (ms, key);
            }
        }
        println!("slowest: {} {:.2} ms", slowest.1, slowest.0);
    }
}
