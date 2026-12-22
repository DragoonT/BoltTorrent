//! The updates made anew (22 December 2026): the window of a version's news with its pictures, and the
//! answers of «Проверить обновления».

use std::sync::Arc;

use gpui_kit::TestAppContext;

use super::{Win, open_on};
use crate::{
    api::{
        BackendEvent, UpdateFault, UpdateMode, UpdatePhase, UpdateView,
        demo::{DemoBackend, DemoOptions},
    },
    model::StartOptions,
    prefs::{Look, Prefs},
    views::update::news::NewsOf,
};

/// A window whose demo stands so with a new version (`--update`).
fn open_at(cx: &mut TestAppContext, look: Look, state: &'static str, open: &str) -> Win {
    let demo = DemoBackend::without_clock(DemoOptions { update: Some(state), ..Default::default() });
    let start = StartOptions {
        open: (!open.is_empty()).then(|| open.to_owned()),
        ..StartOptions::default()
    };
    let mut w = open_on(cx, look, Arc::new(demo), Prefs::default(), start);
    w.frames(3);
    w
}

impl Win {
    fn on_screen(&mut self, what: &'static str) -> bool {
        self.frames(2);
        self.cx.debug_bounds(what).is_some()
    }

    /// Draws until `what` is there: pictures come from the disk.
    fn comes(&mut self, what: &'static str) {
        for _ in 0..600 {
            if self.on_screen(what) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("{what} never came");
    }

    fn update_says(&mut self, edit: impl FnOnce(&mut UpdateView)) {
        let mut v = self.read(|m| m.update.clone());
        edit(&mut v);
        self.update_model(|m, cx| m.on_event(BackendEvent::Update(Box::new(v)), cx));
    }
}

/// No newer version, nothing wrong.
fn fresh(v: &mut UpdateView) {
    (v.phase, v.found, v.fault) = (UpdatePhase::Fresh, None, None);
}

/// «Скачать», then «Обновить и перезапустить», with one button in one place; and afterwards the news
/// of the version that runs, from the note.
#[gpui_kit::test]
fn one_button_of_the_news_leads_to_the_new_version(cx: &mut TestAppContext) {
    let mut w = open_at(cx, Look::Tablo, "plain", "");
    w.update_says(|v| v.phase = UpdatePhase::Found);
    w.update_model(|m, cx| {
        m.save_app_settings("", |a| a.behaviour.updates = UpdateMode::Ask, cx);
    });
    w.update_model(|m, cx| m.open_news(cx));
    let place = |w: &mut Win| {
        w.frames(2);
        w.cx.debug_bounds("news-go").expect("the button")
    };
    let before = place(&mut w);
    w.click_at("news-go");
    w.wait(|m| matches!(m.update.phase, UpdatePhase::Downloading { .. }));
    assert!(w.on_screen("news-filling"), "it shows how far it is");
    w.wait(|m| m.update.phase == UpdatePhase::Ready);
    let after = place(&mut w);
    assert_eq!(before.right(), after.right());
    let new = w.read(|m| m.update.found.as_ref().unwrap().version.clone());
    w.click_at("news-go");
    w.wait(|m| m.update.updated_from.is_some());
    assert_eq!(w.read(|m| (m.news, m.update.current.clone())), (None, new.clone()));
    let said = w.toasts_said();
    assert!(said.len() == 1 && said[0].contains(&new), "{said:?}");
    let id = w.read(|m| m.toasts[0].id);
    w.update_model(|m, cx| m.run_toast_action(id, cx));
    assert_eq!(w.read(|m| m.news), Some(NewsOf::Current), "«Что нового» of the note");
    assert!(w.on_screen("news-page-scroll") && !w.on_screen("news-line"), "nothing is left to do there");
}

/// The pictures come, open larger, and Esc closes the picture first and the news after it.
#[gpui_kit::test]
fn a_picture_opens_and_escape_closes_one_thing_at_a_time(cx: &mut TestAppContext) {
    let mut w = open_at(cx, Look::Tablo, "ready", "news");
    w.comes("news-cover");
    w.comes("news-shot-0");
    // It takes a press once it is here.
    for _ in 0..600 {
        w.click_at("news-shot-0");
        if w.on_screen("news-large") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let small = w.cx.debug_bounds("news-shot-0").unwrap();
    let large = w.cx.debug_bounds("news-large").expect("it opened");
    assert!(large.size.width > small.size.width);
    w.keys("right");
    assert!(w.on_screen("news-large"));
    w.keys("escape");
    assert!(!w.on_screen("news-large"));
    assert_eq!(w.read(|m| m.news), Some(NewsOf::Update), "the news are still there");
    w.keys("escape");
    assert_eq!(w.read(|m| m.news), None);
    assert!(!w.on_screen("news-page-scroll"));
}

/// The keys go down the page at once, and Enter on the window does not restart BoltTorrent.
#[gpui_kit::test]
fn the_news_are_walked_with_the_keys(cx: &mut TestAppContext) {
    let mut w = open_at(cx, Look::Classic, "plain", "news");
    w.comes("news-drawn-cover");
    let top = |w: &mut Win| {
        w.frames(2);
        w.cx.debug_bounds("news-drawn-cover").unwrap().top()
    };
    let at = top(&mut w);
    w.keys("down");
    let down = top(&mut w);
    assert!(down < at);
    w.keys("pagedown");
    assert!(top(&mut w) < down);
    w.keys("home");
    assert_eq!(top(&mut w), at);
    w.keys("end space");
    w.keys("enter");
    assert_eq!(w.read(|m| m.update.phase.clone()), UpdatePhase::Ready);
    assert_eq!(w.read(|m| m.news), Some(NewsOf::Update));
}

/// «Проверить обновления» answers where one is: Settings do not open.
#[gpui_kit::test]
fn a_check_answers_where_one_is(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        // The demo finds a newer version: its news open, they were asked for.
        let mut w = open_at(cx, look, "plain", "");
        w.update_says(fresh);
        w.update_model(|m, cx| m.look_for_updates(cx));
        assert_eq!(w.toasts_said().len(), 1, "it is looking");
        w.wait(|m| m.news.is_some());
        assert!(w.toasts_said().is_empty() && !w.read(|m| m.settings_open));

        // Nothing newer.
        let mut w = open_at(cx, look, "fresh", "");
        w.update_model(|m, cx| m.look_for_updates(cx));
        w.update_says(|v| v.phase = UpdatePhase::Fresh);
        let said = w.toasts_said();
        assert!(said.len() == 1 && said[0].contains("latest"), "{said:?}");
        assert!(w.read(|m| m.news.is_none()));

        // No connection: why, and another try.
        let mut w = open_at(cx, look, "fresh", "");
        w.update_model(|m, cx| m.look_for_updates(cx));
        w.update_says(|v| {
            v.phase = UpdatePhase::Fresh;
            v.fault = Some(UpdateFault::Offline("no route".into()));
        });
        assert!(w.read(|m| m.toasts.len() == 1 && m.toasts[0].action.is_some()));
    }
}

/// «Что нового» is there at any time: for this version, also in a build that has none to tell.
#[gpui_kit::test]
fn what_is_new_opens_at_any_time(cx: &mut TestAppContext) {
    for state in ["fresh", "unknown", "ready"] {
        let mut w = open_at(cx, Look::Classic, state, "");
        w.update_model(|m, cx| m.open_whats_new(cx));
        assert!(w.on_screen("news-page-scroll") && w.on_screen("news-github"), "{state}");
        assert!(!w.on_screen("news-line"), "{state}: nothing is asked of the person");
        w.update_model(|m, cx| m.close_news(cx));
        assert!(!w.on_screen("news-page-scroll"));
    }
}

impl Win {
    fn toasts_said(&mut self) -> Vec<String> {
        self.read(|m| m.toasts.iter().map(|t| t.text.clone()).collect())
    }
}
