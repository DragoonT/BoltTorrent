//! What all windows share (polish of 22 December 2026): tooltips, toasts, bringing removed
//! torrents back, the questions, the palette, the keys at hand.

use super::*;
use crate::model::Filter;

/// A filter that hides the selected torrent leaves the side column in its place at once: the
/// list lets go of the torrent while it is drawn, and what is told then is lost.
#[gpui_kit::test]
fn a_filter_that_hides_the_torrent_leaves_no_empty_column(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let hash = w.read(|m| {
        let list = &m.snap.as_ref().unwrap().torrents;
        list.iter()
            .find(|t| t.state == crate::api::StateName::Downloading)
            .map(|t| t.info_hash.clone())
            .unwrap()
    });
    w.update_model(|m, cx| m.open_details(Some(hash), None, cx));
    assert!(w.drawn("panel-tab-Overview") && !w.drawn("side-column"));
    w.update_model(|m, cx| m.set_filter(Filter::Done, cx));
    assert!(w.read(|m| m.selected_torrent().is_none()));
    assert!(w.drawn("side-column"), "without a word from the engine");
}

/// The first tooltip waits, the next one answers at once, and a pressed button says nothing
/// until the pointer has left it.
#[gpui_kit::test]
fn tooltips_wait_once_and_not_after_a_press(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let at = |w: &mut Win, s: &'static str| w.cx.debug_bounds(s).unwrap().center();
    let none = Modifiers::none();
    let (one, other) = (at(&mut w, "tab-All"), at(&mut w, "tab-Stats"));
    let ms = |w: &mut Win, n: u64| {
        w.cx.executor().advance_clock(Duration::from_millis(n));
        w.settle();
    };
    let seen = |w: &mut Win| w.cx.debug_bounds("tip").is_some();
    w.cx.simulate_mouse_move(one, None, none);
    ms(&mut w, 300);
    assert!(!seen(&mut w), "not on the way past");
    ms(&mut w, 300);
    assert!(seen(&mut w));
    w.cx.simulate_mouse_move(other, None, none);
    ms(&mut w, 1);
    assert!(seen(&mut w), "the next one is there at once");
    w.cx.simulate_click(other, none);
    w.cx.simulate_mouse_move(other + gpui_kit::point(px(3.), px(0.)), None, none);
    ms(&mut w, 900);
    assert!(!seen(&mut w), "a press said it already");
}
