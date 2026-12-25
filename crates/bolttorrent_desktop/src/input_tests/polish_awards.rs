//! The awards in Statistics: the card under the chart, what it says in each state, its way into
//! the gallery, and who plays on it when.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{Entity, Modifiers, TestAppContext};

use super::{Win, open_on};
use crate::{
    api::{
        Award, ThemePref,
        demo::{DemoAwards, DemoBackend, DemoOptions, Scenario},
    },
    app::AppView,
    appearance::MotionPref,
    model::StartOptions,
    prefs::{Look, Prefs},
    views::achievements::{
        art::{self, Place, Shown},
        play::Act,
        stage::Stage,
    },
};

/// The frames of one act: the calm loop begins there.
const ACT: u32 = 180;

fn on(cx: &mut TestAppContext, look: Look, scenario: Scenario, awards: Option<DemoAwards>) -> Win {
    let backend = DemoBackend::without_clock(DemoOptions {
        scenario,
        reach_none: false,
        awards,
        theme: ThemePref::Dark,
        update: None,
    });
    let mut w = open_on(cx, look, Arc::new(backend), Prefs::default(), StartOptions::default());
    w.wait(|m| !m.awards().is_empty());
    w
}

fn stage(w: &mut Win) -> Vec<(Place, u32)> {
    w.cx.update(|window, cx| {
        let root = window.root::<gpui_kit::base::Root>().flatten().unwrap();
        let app = root.read(cx).view().clone().downcast::<AppView>().unwrap();
        let page = app.read(cx).stats_page();
        page.read(cx).on_stage(cx)
    })
}

/// The newest is large, and a press on any of them opens the gallery at it.
#[gpui_kit::test]
fn the_card_leads_into_the_gallery(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = on(cx, look, Scenario::Plain, None);
        w.update_model(|m, cx| m.open_stats(cx));
        w.frames(2);
        for (id, picked) in [
            ("stats-ach-latest", "ach-picked-full_moon"),
            ("stats-ach-friday_13", "ach-picked-friday_13"),
            ("stats-ach-veteran", "ach-picked-veteran"),
            ("stats-ach-all", "ach-picked-full_moon"),
        ] {
            assert!(w.drawn(id), "{look:?}: {id}");
            w.scroll_to(id);
            w.click_at(id);
            assert!(w.read(|m| m.achievements_open), "{look:?}: {id}");
            assert!(w.drawn(picked), "{look:?}: {id} leads to {picked}");
            w.keys("escape");
            w.tick_until("closed", |w| !w.drawn(picked));
        }
    }
}

/// Nothing yet, one, only secrets left, everything: the card says something in each.
#[gpui_kit::test]
fn every_number_of_awards_has_its_card(cx: &mut TestAppContext) {
    for (scenario, awards, there, gone) in [
        // The nearest is the large one, and the next stand beside it.
        (Scenario::Empty, None, "stats-ach-latest", "stats-ach-secrets"),
        (Scenario::Plain, Some(DemoAwards::None), "stats-ach-latest", "stats-ach-secrets"),
        (Scenario::Plain, Some(DemoAwards::One), "stats-ach-veteran", "stats-ach-secrets"),
        (Scenario::Plain, Some(DemoAwards::Secrets), "stats-ach-secrets", "stats-ach-whale"),
        (Scenario::Plain, Some(DemoAwards::All), "stats-ach-latest", "stats-ach-secrets"),
    ] {
        let mut w = on(cx, Look::Tablo, scenario, awards);
        w.update_model(|m, cx| m.open_stats(cx));
        w.frames(2);
        assert!(w.drawn("stats-awards"), "{awards:?}");
        assert!(w.drawn(there), "{awards:?}: {there}");
        assert!(!w.drawn(gone), "{awards:?}: {gone}");
    }
}

/// It comes with its scene once, when it is seen, and is simply there after that. With a dialog
/// over the page nobody plays, and what was not seen is still to come.
#[gpui_kit::test]
fn an_award_arrives_once_when_it_is_seen(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Plain, None);
    let met = |w: &mut Win| w.read(|m| m.prefs.stats.award.clone());
    w.update_model(|m, cx| {
        let mut a = m.prefs.appearance.clone();
        a.motion = MotionPref::Full;
        m.set_appearance(a, cx);
    });
    w.update_model(|m, cx| {
        m.open_settings(true, None, cx);
        m.open_stats(cx);
    });
    w.frames(2);
    assert_eq!((stage(&mut w), met(&mut w)), (Vec::new(), None), "under a dialog");
    let began = Instant::now();
    w.update_model(|m, cx| m.open_settings(false, None, cx));
    w.frames(1);
    // It has begun, from its first frame: it is no further than the time that went by. It plays by the
    // real clock, and a slow computer takes seconds for these pictures.
    let now = stage(&mut w);
    let (stood, took) = (met(&mut w), began.elapsed());
    let most = (took.as_secs_f32() * 60.) as u32 + 1;
    assert!(matches!(now[..], [(Place::Latest(_), t)] if t <= most), "{now:?} after {took:?}");
    if took < Duration::from_millis(1500) {
        assert_eq!(stood, None, "it has not stood up yet");
    }
    std::thread::sleep(Duration::from_millis(2300));
    w.frames(1);
    assert_eq!(met(&mut w).as_deref(), Some("full_moon"));
    // Away and back: it lives, it does not come again.
    w.update_model(|m, cx| m.close_stats(cx));
    w.update_model(|m, cx| m.open_stats(cx));
    w.frames(1);
    std::thread::sleep(Duration::from_millis(1000));
    w.frames(1);
    let now = stage(&mut w);
    assert!(matches!(now[..], [(Place::Latest(_), t)] if t >= ACT), "{now:?}");

    // The pointer rests on another one: that one lives.
    let b = w.cx.debug_bounds("stats-ach-veteran").unwrap();
    w.cx.simulate_mouse_move(b.center(), None, Modifiers::none());
    w.frames(1);
    let passed = stage(&mut w).into_iter().find(|(p, _)| *p == Place::Shelf(Award::Veteran));
    assert!(passed.is_none_or(|(_, t)| t == ACT), "only passed over so far: {passed:?}");
    w.cx.simulate_mouse_move(b.center() - gpui_kit::point(gpui_kit::px(400.), gpui_kit::px(400.)), None, Modifiers::none());
    w.frames(1);
    assert!(!stage(&mut w).iter().any(|(p, _)| *p == Place::Shelf(Award::Veteran)), "it never moved");
    w.cx.simulate_mouse_move(b.center(), None, Modifiers::none());
    w.frames(2);
    w.cx.executor().advance_clock(Duration::from_millis(100));
    w.frames(3);
    assert!(stage(&mut w).iter().any(|(p, _)| *p == Place::Shelf(Award::Veteran)));

    // Out of the page for a while: no picture is left.
    w.update_model(|m, cx| m.close_stats(cx));
    assert!(w.cx.update(|_, cx| art::held(art::Room::Stats, cx)) > 0);
    for _ in 0..2 {
        w.cx.executor().advance_clock(Duration::from_secs(61));
        w.settle();
    }
    assert_eq!(w.cx.update(|_, cx| art::held(art::Room::Stats, cx)), 0);
}

/// With reduced motion nothing plays, and the award counts as seen all the same.
#[gpui_kit::test]
fn reduced_motion_stands_still(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Plain, None);
    w.update_model(|m, cx| m.open_stats(cx));
    w.frames(3);
    assert_eq!(stage(&mut w), Vec::new());
    assert_eq!(w.read(|m| m.prefs.stats.award.clone()).as_deref(), Some("full_moon"));
}

// ---- the window of awards (round 44) ----------------------------------------------------------------

fn full_motion(w: &mut Win) {
    w.update_model(|m, cx| {
        let mut a = m.prefs.appearance.clone();
        a.motion = MotionPref::Full;
        m.set_appearance(a, cx);
    });
}

fn gallery(w: &mut Win) -> (Entity<Stage>, usize) {
    w.cx.update(|window, cx| {
        let root = window.root::<gpui_kit::base::Root>().flatten().unwrap();
        let app = root.read(cx).view().clone().downcast::<AppView>().unwrap();
        let view = app.read(cx).awards();
        let view = view.read(cx);
        (view.stage(), view.made)
    })
}

/// What each trophy of the window does now.
fn acts(w: &mut Win) -> std::collections::HashMap<Place, Act> {
    let (stage, _) = gallery(w);
    w.cx.update(|_, cx| stage.read(cx).acts()).into_iter().collect()
}

/// Real time and the clock of the test together: a play goes by the first, a rest of the pointer
/// by the second.
fn pass(w: &mut Win, ms: u64) {
    for _ in 0..ms.div_ceil(20) {
        std::thread::sleep(Duration::from_millis(20));
        w.cx.executor().advance_clock(Duration::from_millis(20));
        w.frames(1);
    }
}

fn point_at(w: &mut Win, id: &'static str) {
    let b = w.cx.debug_bounds(id).unwrap_or_else(|| panic!("{id}"));
    w.cx.simulate_mouse_move(b.center(), None, Modifiers::none());
    w.frames(1);
}

/// What `place` does first once it moves (a busy computer takes its time to draw it).
fn first_act(w: &mut Win, place: Place) -> Act {
    for _ in 0..300 {
        pass(w, 20);
        if let Some(act) = acts(w).get(&place) {
            return *act;
        }
    }
    panic!("{place:?} never moved");
}

fn rests(w: &mut Win, place: Place) {
    for _ in 0..400 {
        pass(w, 20);
        if !acts(w).contains_key(&place) {
            return;
        }
    }
    panic!("{place:?} never came to rest");
}

/// The act a touch brings: the trophy's own, or its calm while it has none.
fn touched(a: Award) -> Act {
    if art::plays(a, Shown::Earned) { Act::Play } else { Act::Calm }
}

/// The owner's «когда я навожу, там запускается анимация»: a card plays at once when the pointer rests
/// on it, a hand passing over many leaves them still, and the window itself is not made again
/// for any of it.
#[gpui_kit::test]
fn a_card_plays_under_the_pointer(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Few, None);
    full_motion(&mut w);
    w.update_model(|m, cx| m.open_achievements(true, Some(Award::Ratio2), cx));
    pass(&mut w, 400);
    let place = |a| Place::Card(a);
    // Over five of them quickly: nobody begins.
    for id in ["ach-first_copy", "ach-ratio_2", "ach-ratio_5", "ach-ratio_10"] {
        point_at(&mut w, id);
    }
    let now = acts(&mut w);
    assert!(!now.contains_key(&place(Award::FirstCopy)) && !now.contains_key(&place(Award::Ratio2)), "{now:?}");
    assert_eq!(first_act(&mut w, place(Award::Ratio10)), touched(Award::Ratio10));
    let (stage, _) = gallery(&mut w);
    let frame = |w: &mut Win| {
        w.cx.update(|_, cx| stage.update(cx, |_, cx| cx.notify()));
        w.settle();
    };
    // Now and then the engine has news of the awards, and then the window is made again.
    let alone = (0..20).any(|_| {
        let (_, made) = gallery(&mut w);
        frame(&mut w);
        gallery(&mut w).1 == made
    });
    assert!(alone, "a trophy that plays draws itself alone");
    // The pointer goes: it plays to the end, and rests.
    point_at(&mut w, "ach-f-all");
    rests(&mut w, place(Award::Ratio10));
}

/// A press on the big one, and Enter, play it, in the middle of its loop too; a step under it plays
/// under the pointer.
#[gpui_kit::test]
fn the_big_one_plays_when_pressed(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Few, None);
    full_motion(&mut w);
    w.update_model(|m, cx| m.open_achievements(true, Some(Award::Ratio2), cx));
    let until = |w: &mut Win, act: Act| {
        for _ in 0..400 {
            pass(w, 20);
            if acts(w).get(&Place::Panel) == Some(&act) {
                return;
            }
        }
        panic!("the big one: never {act:?}");
    };
    until(&mut w, Act::Calm);
    // Asked right after the press, before the clock has gone on.
    let next = |w: &mut Win| {
        let (stage, _) = gallery(w);
        w.cx.update(|_, cx| stage.read(cx).next_act())
    };
    w.click_at("ach-picked-ratio_2");
    assert_eq!(next(&mut w), Some(touched(Award::Ratio2)), "a press");
    until(&mut w, Act::Calm);
    // The press gave it the keyboard.
    w.press("enter");
    assert_eq!(next(&mut w), Some(touched(Award::Ratio2)), "Enter");
    point_at(&mut w, "ach-step-ratio_5");
    assert_eq!(first_act(&mut w, Place::Step(Award::Ratio5)), touched(Award::Ratio5));
}

/// With reduced motion nothing plays, pointed at or pressed.
#[gpui_kit::test]
fn reduced_motion_keeps_the_window_still(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Few, None);
    w.update_model(|m, cx| m.open_achievements(true, Some(Award::Ratio2), cx));
    point_at(&mut w, "ach-ratio_5");
    pass(&mut w, 200);
    w.click_at("ach-picked-ratio_2");
    pass(&mut w, 100);
    assert_eq!(acts(&mut w), Default::default());
}

/// The three lists have what their names and numbers say, and everything stands somewhere.
#[gpui_kit::test]
fn each_tab_has_its_awards(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = on(cx, look, Scenario::Few, None);
        w.update_model(|m, cx| m.open_achievements(true, None, cx));
        w.frames(2);
        let ids: Vec<(&'static str, bool)> = w.read(|m| {
            let named = |a: Award| -> &'static str { Box::leak(format!("ach-{}", a.rule().key).into_boxed_str()) };
            m.awards().iter().map(|s| (named(s.award), s.earned())).collect()
        });
        for (id, _) in &ids {
            assert!(w.drawn(id), "{look:?}: {id} is in the list of all");
        }
        assert!(w.drawn("ach-near-veteran"), "{look:?}: the nearest stands on top");
        for (tab, earned) in [("ach-f-earned", true), ("ach-f-ahead", false)] {
            w.click_at(tab);
            w.frames(2);
            for (id, got) in &ids {
                assert_eq!(w.drawn(id), *got == earned, "{look:?} {tab}: {id}");
            }
        }
    }
}
