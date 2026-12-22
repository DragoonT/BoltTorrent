//! What a review found where downloads could be lost or come unasked (22 December 2026).

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui_kit::TestAppContext;

use super::{Win, add_names::Temp, open, open_on, open_with};
use crate::{
    api::{
        Kind, ShareAction, Source, ThemePref,
        demo::{DemoBackend, DemoOptions, Scenario},
    },
    model::{DetailsTab, StartOptions},
    prefs::{Look, Prefs},
};

/// Lets the demo answer (some of it takes real time) until `done`, for at most six seconds.
fn until(w: &mut Win, what: &str, mut done: impl FnMut(&mut Win) -> bool) {
    for _ in 0..120 {
        w.cx.executor().advance_clock(Duration::from_millis(400));
        w.frames(1);
        if done(w) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("{what}: never");
}

fn rules(w: &mut Win) -> Vec<crate::api::RssRule> {
    let b = w.read(|m| m.backend());
    futures::executor::block_on(b.rss_rules()).unwrap()
}

/// «Качать такие же» with the box of the name emptied: any series would fit, so nothing does, and
/// the page's button asks for the name.
#[gpui_kit::test]
fn a_rule_without_a_name_is_not_kept(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.open_rss(true, cx));
    until(&mut w, "the articles", |w| w.drawn("rss-it-2"));
    let before = rules(&mut w).len();
    w.keys("ctrl-f");
    w.type_text("paper s02e06");
    w.frames(2);
    let at = w.cx.debug_bounds("rss-it-0").unwrap().center();
    w.cx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::none());
    w.cx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, gpui_kit::Modifiers::none());
    w.frames(3);
    w.click_at("rss-m-like");
    until(&mut w, "what fits", |w| w.drawn("rr-fit-0"));
    w.click_at("rl-name");
    w.keys("ctrl-a backspace");
    until(&mut w, "nothing fits", |w| !w.drawn("rr-fit-0"));
    w.click_at("rr-save");
    w.frames(3);
    assert_eq!(rules(&mut w).len(), before);
    assert!(w.drawn("rr-save") && w.drawn("rl-chip-0"), "the page stays as it is");
    w.type_text("Paper Boats");
    until(&mut w, "it fits again", |w| w.drawn("rr-fit-0"));
    w.click_at("rr-save");
    until(&mut w, "the rule is kept", |w| rules(w).len() == before + 1);
    assert_eq!(rules(&mut w)[before].must_contain, "\"Paper Boats\" 1080p");
}

/// The page of a search result: the words of its articles that fit, newest first.
fn fitting(w: &mut Win) -> usize {
    ["rr-fit-0", "rr-fit-1", "rr-fit-2", "rr-fit-3", "rr-fit-4", "rr-fit-5"].into_iter().filter(|id| w.drawn(id)).count()
}

/// «Качать новые серии» of a search result: what fits is counted over what the new feed has, not
/// over what the search for one episode found, and exactly that is there once the rule is kept.
#[gpui_kit::test]
fn the_page_of_a_search_result_counts_what_its_feed_has(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| {
        m.rss_start = Some("found".into());
        m.open_rss(true, cx);
    });
    until(&mut w, "the page", |w| w.drawn("rr-looking"));
    assert_eq!(fitting(&mut w), 0);
    // Before the source has answered nobody can say what the button does.
    let before = rules(&mut w).len();
    w.click_at("rr-save");
    w.keys("ctrl-enter");
    w.frames(3);
    assert_eq!(rules(&mut w).len(), before);
    until(&mut w, "what the feed has", |w| w.drawn("rr-fit-0"));
    assert!(!w.drawn("rr-looking"));
    assert_eq!(fitting(&mut w), 1, "from this episode on, in this size");
    // «С начала сезона».
    w.click_at("rl-from-sel");
    w.frames(2);
    w.click_at("rl-from-opt-2");
    until(&mut w, "the whole season", |w| fitting(w) == 4);
    w.click_at("rr-save");
    until(&mut w, "the rule is kept", |w| rules(w).len() == before + 1);
    let rule = rules(&mut w).pop().unwrap();
    let b = w.read(|m| m.backend());
    assert_eq!(futures::executor::block_on(b.rss_test_rule(rule)).unwrap().len(), 4);
    // «Отменить» takes the feed along: nothing goes on asking the source.
    let feeds = || futures::executor::block_on(b.rss_feeds()).unwrap().iter().filter(|f| f.url.contains("found")).count();
    assert_eq!(feeds(), 1);
    let undo = w.read(|m| m.toasts.iter().rev().find_map(|t| t.action.clone())).expect("«Отменить»");
    w.update_model(|m, cx| (undo.run)(m, cx));
    until(&mut w, "the rule is gone", |w| rules(w).len() == before);
    until(&mut w, "its feed too", |_| feeds() == 0);
}

/// Its source is silent: that is said, nothing can be kept, and it can be asked again.
#[gpui_kit::test]
fn a_silent_source_makes_no_rule(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| {
        m.rss_start = Some("unanswered".into());
        m.open_rss(true, cx);
    });
    until(&mut w, "it is silent", |w| w.drawn("rr-silent"));
    let before = rules(&mut w).len();
    w.click_at("rr-save");
    w.frames(3);
    assert_eq!(rules(&mut w).len(), before);
    w.click_at("rr-look");
    w.frames(2);
    assert!(w.drawn("rr-looking") && !w.drawn("rr-silent"));
    until(&mut w, "it is silent again", |w| w.drawn("rr-silent"));
}

// ---- the add dialog -----------------------------------------------------------------------------

fn demo() -> Arc<DemoBackend> {
    Arc::new(DemoBackend::without_clock(DemoOptions {
        scenario: Scenario::Normal,
        reach_none: false,
        theme: ThemePref::Dark,
    }))
}

/// A second .torrent opened while the first is being added is asked about next.
#[gpui_kit::test]
fn a_torrent_opened_while_another_is_added_is_not_lost(cx: &mut TestAppContext) {
    let dir = Temp::new("late");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        w.keys("enter");
        let late = Source::File("C:\\nowhere\\The second one.torrent".into());
        let same = late.clone();
        w.update_model(|m, cx| m.receive(vec![late], cx));
        w.frames(2);
        until(&mut w, "the first one is in", |w| {
            w.read(|m| m.snap.as_ref().unwrap().torrents.iter().any(|t| t.original_name == "Film.2026"))
        });
        w.frames(5);
        let asked = w.read(|m| (m.gate.as_ref().and_then(|g| g.source.clone()), m.inbox.len()));
        assert_eq!(asked, (Some(same), 0), "{look:?}");
        until(&mut w, "its files", |w| w.drawn("g-go") || w.drawn("g-file-0"));
        w.keys("escape");
        w.frames(2);
        assert!(w.read(|m| m.gate.is_none()));
    }
}

// ---- what deletes -------------------------------------------------------------------------------

fn asked(w: &mut Win) -> Option<(String, String, bool)> {
    w.read(|m| m.win.confirm.as_ref().map(|c| (c.title.replace('\u{a0}', " "), c.text.replace('\u{a0}', " "), c.danger)))
}

/// «Освободить место» deletes for good: Enter does not press that button, held or not.
#[gpui_kit::test]
fn enter_does_not_delete_for_good(cx: &mut TestAppContext) {
    let mut w = open_with(cx, Look::Tablo, Scenario::Full, Prefs::default(), StartOptions::default());
    let call = w.read(|m| {
        let mut adding = m.engine_now().unwrap().adding;
        adding.remove_mode = crate::api::RemoveMode::Delete;
        m.backend().set_adding(adding)
    });
    w.update_model(|m, cx| m.act("set", call, cx).detach());
    w.frames(2);
    w.update_model(|m, cx| m.open_space(None, cx));
    until(&mut w, "the finished downloads", |w| w.drawn("space-row-0"));
    let count = |w: &mut Win| w.read(|m| m.snap.as_ref().unwrap().torrents.len());
    let before = count(&mut w);
    w.click_at("space-row-0");
    w.click_at("space-go");
    w.frames(2);
    assert!(asked(&mut w).expect("the question").2);
    w.keys("enter");
    for is_held in [true, false] {
        w.cx.simulate_event(gpui_kit::KeyDownEvent {
            keystroke: gpui_kit::Keystroke::parse("enter").unwrap(),
            is_held,
            prefer_character_input: false,
        });
    }
    w.frames(5);
    assert!(asked(&mut w).is_some() && count(&mut w) == before);
    w.click_at("confirm-ok");
    until(&mut w, "it is deleted", |w| count(w) == before - 1);
}

/// A question that can be taken back still takes Enter, but not the one that is held since before.
#[gpui_kit::test]
fn a_held_enter_answers_no_question(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let said = Rc::new(std::cell::Cell::new(0));
    let n = said.clone();
    w.update_model(|m, cx| {
        let run: crate::model::ToastRun = Rc::new(move |_, _| n.set(n.get() + 1));
        let q = crate::views::session_ctl::recheck_question(3, run);
        crate::views::session_ctl::ask(m, q, cx);
    });
    w.frames(2);
    for (is_held, answered) in [(true, 0), (false, 1)] {
        w.cx.simulate_event(gpui_kit::KeyDownEvent {
            keystroke: gpui_kit::Keystroke::parse("enter").unwrap(),
            is_held,
            prefer_character_input: false,
        });
        w.frames(2);
        assert_eq!(said.get(), answered);
    }
}
