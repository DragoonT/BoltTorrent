//! Search and RSS as they are used: from the keyboard, with a result that is in the list already,
//! with a source that answers late or not at all.

use gpui_kit::TestAppContext;

use super::{Win, open};
use crate::prefs::Look;

/// Lets the demo's sources answer (they take up to two seconds of real time) until `id` is drawn.
fn until_drawn(w: &mut Win, id: &'static str) {
    use std::time::Duration;
    for _ in 0..120 {
        // The window asks a running search again on the test's clock, the demo answers on the real one.
        w.cx.executor().advance_clock(Duration::from_millis(400));
        w.frames(1);
        if w.drawn(id) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("{id} never came");
}

/// «Искать … в интернете» of the list: Search opens with the words and looks for them at once,
/// the first time it is opened and when it is open already.
#[gpui_kit::test]
fn words_from_elsewhere_are_searched_at_once(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.search_for("  ubuntu ".into(), cx));
    // The demo has one result kept from last time: more than that is this search's.
    until_drawn(&mut w, "sx-r-4");
    let b = w.find(&["Name of a release, such as ubuntu 24.04"]);
    assert_eq!(b.value(&mut w.cx), "ubuntu");
    assert!(w.read(|m| m.search_open && m.search_words.is_none()));
    w.update_model(|m, cx| m.search_for("netinst".into(), cx));
    w.frames(2);
    assert_eq!(b.value(&mut w.cx), "netinst");
    until_drawn(&mut w, "sx-r-1");
    // Nothing named: it only opens.
    w.update_model(|m, cx| m.open_search(false, cx));
    w.update_model(|m, cx| m.search_for(" ".into(), cx));
    assert!(w.read(|m| m.search_open && m.search_words.is_none()));
}
