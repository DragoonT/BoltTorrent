//! What a review found where downloads could be lost or come unasked (22 December 2026).

use std::time::Duration;

use gpui_kit::TestAppContext;

use super::{Win, open};
use crate::prefs::Look;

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
