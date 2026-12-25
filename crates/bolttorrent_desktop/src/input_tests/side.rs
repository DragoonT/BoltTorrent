//! Round 44: the column beside the list with nothing selected, and the bubble over a stretch of the
//! speed tile's chart, in the real window.

use gpui_kit::{Bounds, Modifiers, Pixels, TestAppContext, point, px, size};

use super::{Win, open_on};
use crate::{
    api::{
        ChartSpan, Kind,
        demo::{DemoBackend, DemoOptions, Scenario},
    },
    layout::Tile,
    model::StartOptions,
    model_chart::ChartAt,
    prefs::{Look, Prefs},
};

/// The window on a scenario's downloads (or on Air), nothing selected.
fn on(cx: &mut TestAppContext, scenario: Scenario, mode: Kind) -> Win {
    let demo = DemoBackend::without_clock(DemoOptions { scenario, ..DemoOptions::default() });
    let mut w = open_on(cx, Look::Tablo, std::sync::Arc::new(demo), Prefs::default(), StartOptions::default());
    w.wait(|m| m.snap.is_some() && !m.events.is_empty());
    w.update_model(|m, cx| {
        m.set_mode(mode, cx);
        m.select(None, cx);
    });
    w.frames(3);
    w
}

impl Win {
    fn sized(&mut self, w: f32, h: f32) {
        self.cx.simulate_resize(size(px(w), px(h)));
        self.frames(5);
    }

    fn place_of(&mut self, id: &'static str) -> Bounds<Pixels> {
        self.cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"))
    }
}

// ---- the bubble over the chart -------------------------------------------------------------------

/// How far the middle of the stretch picked is from the left edge of the chart, by the time it is.
fn band_middle(w: &mut Win) -> f32 {
    let (b, end, span) = w.read(|m| {
        let span = m.chart_span();
        (m.brush.expect("picked"), m.history_of(span).unwrap().end_unix, span)
    });
    let chart = w.place_of("hero-chart");
    let start = (end / span.step() * span.step() + span.step()) as f32 - span.secs() as f32;
    let share = ((b.from + b.to) as f32 / 2. - start) / span.secs() as f32;
    chart.left().as_f32() + chart.size.width.as_f32() * share
}

/// Note 10 of the review of 24 December: the window gets wider and narrower, and the bubble stays over
/// the stretch it speaks of, in the window, off the other tiles and off the label under the pointer.
#[gpui_kit::test]
fn the_bubble_stays_over_its_stretch_at_every_width(cx: &mut TestAppContext) {
    let mut w = on(cx, Scenario::Few, Kind::Air);
    w.update_model(|m, cx| m.set_chart(ChartAt::Tile, Some(ChartSpan::Hours3), cx));
    w.sized(1430., 766.);
    for (from, to) in [(0.05, 0.15), (0.45, 0.6), (0.85, 0.97)] {
        w.drag_chart(from, to);
        for width in [1430., 1900., 1240., 1010., 2400., 1100., 1430.] {
            w.sized(width, 766.);
            let (bubble, tile) = (w.place_of("hero-bubble"), w.place_of("hero-chart"));
            let (l, r, middle) = (bubble.left().as_f32(), bubble.right().as_f32(), band_middle(&mut w));
            assert!(l >= 7. && r <= width - 7., "{width}: {l}..{r} is out of the window");
            assert!((l..=r).contains(&middle), "{width}: {l}..{r} is not over {middle}");
            assert!(bubble.bottom() < tile.top() + px(4.), "{width}: it hides the columns");
            // Over its own tile alone, whose padding is a little more than this.
            let (tl, tr) = (tile.left().as_f32() - 9., tile.right().as_f32() + 9.);
            if tr - tl > 300. {
                assert!(l >= tl && r <= tr, "{width}: {l}..{r} leaves the tile {tl}..{tr}");
            }
            // In the middle, unless an edge is nearer. The columns are whole pixels wide, so the chart
            // ends a little before its tile does.
            let off = (l + r) / 2. - middle;
            assert!(off.abs() < 6. + (tr - tl) * 0.02 || (l - tl).abs() < 3. || (r - tr).abs() < 3. || tr - tl <= 300., "{width}: off by {off}");
        }
        // The label under the pointer is beside the bubble, not under it.
        let chart = w.place_of("hero-chart");
        w.cx.simulate_mouse_move(point(chart.center().x, chart.bottom() - px(8.)), None, Modifiers::none());
        w.frames(2);
        let (label, bubble) = (w.place_of("hero-tip"), w.place_of("hero-bubble"));
        assert!(!label.intersects(&bubble), "{label:?} {bubble:?}");
    }
    // The details beside the list open and close: the tile's width changes, the window's does not.
    let hash = w.read(|m| m.torrents_of(Kind::Air)[0].info_hash.clone());
    for open in [Some(hash), None] {
        w.update_model(|m, cx| m.edit_layout(|l| l.tablo.toggle_tile(Tile::Copies), cx));
        w.update_model(|m, cx| m.select(open, cx));
        w.frames(5);
        let (bubble, middle) = (w.place_of("hero-bubble"), band_middle(&mut w));
        assert!((bubble.left().as_f32()..=bubble.right().as_f32()).contains(&middle));
    }
    // Another span lets the stretch go, and its bubble with it.
    w.update_model(|m, cx| m.set_chart(ChartAt::Tile, Some(ChartSpan::HalfHour), cx));
    w.frames(5);
    assert!(!w.drawn("hero-bubble"));
}

/// Time carries the stretch off the chart: the band goes to the edge and no further, and once it is
/// gone the list is no longer coloured by it.
#[gpui_kit::test]
fn a_stretch_that_left_the_chart_is_let_go(cx: &mut TestAppContext) {
    let demo = std::sync::Arc::new(DemoBackend::without_clock(DemoOptions::default()));
    let mut w = open_on(cx, Look::Tablo, demo.clone(), Prefs::default(), StartOptions::default());
    w.wait(|m| m.history.is_some());
    w.sized(1430., 766.);
    w.drag_chart(0.004, 0.03);
    let b = w.read(|m| m.brush).expect("picked");
    let secs = w.read(|m| m.history.as_ref().unwrap().end_unix) - b.from;
    let left = 1800 - secs + (b.to - b.from);
    for _ in 0..left / 2 {
        demo.tick();
    }
    w.wait(move |m| m.history.as_ref().unwrap().end_unix >= b.from + secs + left / 2);
    w.frames(3);
    if w.read(|m| m.brush.is_some()) {
        let (bubble, chart) = (w.place_of("hero-bubble"), w.place_of("hero-chart"));
        assert!(bubble.left() >= chart.left() - px(10.), "{bubble:?}");
    }
    for _ in 0..left {
        demo.tick();
    }
    w.wait(|m| m.brush.is_none());
    w.frames(3);
    assert!(!w.drawn("hero-bubble") && w.read(|m| m.shares.is_none()));
}

/// An open menu of a tile has a place of its own in the window: it does not stay there when the window
/// changes under it.
#[gpui_kit::test]
fn a_tiles_menu_goes_when_the_window_is_resized(cx: &mut TestAppContext) {
    let mut w = on(cx, Scenario::Few, Kind::Air);
    w.sized(1430., 766.);
    w.click_at("hero-span");
    assert!(w.drawn("hero-menu"));
    w.sized(1100., 766.);
    w.tick_until("the menu is gone", |w| {
        w.frames(1);
        !w.drawn("hero-menu")
    });
    assert_eq!(w.read(|m| m.chart_span()), ChartSpan::HalfHour, "nothing was picked");
}
