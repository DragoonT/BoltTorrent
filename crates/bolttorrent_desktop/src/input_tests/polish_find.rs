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

/// `views::have`: an offer is known by its hash, by the link it was added from, or by its name and
/// its size together; never by the name alone, and never against a hash that says otherwise.
#[gpui_kit::test]
fn an_offer_that_is_in_the_list_is_known(cx: &mut TestAppContext) {
    use crate::{
        api::Source,
        views::have::{self, Have, Offer},
    };
    let mut w = open(cx, Look::Tablo);
    let (hash, name, size) = w.read(|m| {
        let t = m.snap.as_ref().and_then(|s| s.torrents.first()).expect("the demo has torrents");
        (t.info_hash.clone(), t.original_name.clone(), t.total_bytes)
    });
    let found = |w: &mut Win, o: Offer| {
        w.read(|m| {
            let mut h = Have::default();
            h.follow(m);
            h.find(o, m).map(|t| t.info_hash.clone())
        })
    };
    let me = Some(hash.clone());
    let upper = hash.to_uppercase();
    let magnet = format!("magnet:?dn=x&xt=urn:btih:{upper}");
    assert_eq!(found(&mut w, Offer { hash: Some(&upper), ..Default::default() }), me);
    assert_eq!(found(&mut w, Offer { link: &magnet, title: "Another name", ..Default::default() }), me);
    // Its name as a site writes it, and a size rounded by the feed.
    let dotted = format!("{}.torrent", name.replace(' ', "."));
    let near = Some(size + size / 100);
    let url = "https://example.org/dl/7.torrent";
    assert_eq!(found(&mut w, Offer { link: url, title: &dotted, size: near, ..Default::default() }), me);
    for (title, size) in [
        (dotted.as_str(), None),
        (dotted.as_str(), Some(size * 2)),
        ("Something else", Some(size)),
    ] {
        let o = Offer { link: url, title, size, ..Default::default() };
        assert_eq!(found(&mut w, o), None, "{title}, {size:?}");
    }
    let other = format!("magnet:?xt=urn:btih:{}", "ab".repeat(20));
    let o = Offer { link: &other, title: &name, size: Some(size), ..Default::default() };
    assert_eq!(found(&mut w, o), None, "the hash says it is another torrent");
    // Added from the link in this run: known by it.
    let h = hash.clone();
    w.update_model(move |m, _| have::added(m, &Source::Url(format!(" {url} ")), &h));
    assert_eq!(found(&mut w, Offer { link: url, title: "Something else", ..Default::default() }), me);
}
