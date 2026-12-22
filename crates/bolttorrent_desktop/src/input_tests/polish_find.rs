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

/// Search open in the whole window with the results of `q`, the row `last` among them.
fn searched(cx: &mut TestAppContext, q: &str, last: &'static str) -> Win {
    let mut w = open(cx, Look::Tablo);
    let q = q.to_owned();
    w.update_model(|m, cx| m.search_for(q, cx));
    until_drawn(&mut w, last);
    // All of them: the last source is done.
    for _ in 0..40 {
        w.cx.executor().advance_clock(std::time::Duration::from_millis(400));
        w.frames(1);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    w
}

fn in_box(w: &mut Win) -> bool {
    let b = w.find(&["Name of a release, such as ubuntu 24.04"]);
    b.focused(&mut w.cx)
}

/// From the box into the results and back, Enter downloads, Cancel gives the results back.
#[gpui_kit::test]
fn the_results_are_walked_with_the_keys(cx: &mut TestAppContext) {
    let mut w = searched(cx, "ubuntu", "sx-r-2");
    assert!(in_box(&mut w));
    w.keys("down");
    assert!(!in_box(&mut w), "the results have the keys");
    w.keys("down down up up");
    assert!(!in_box(&mut w));
    w.keys("up");
    assert!(in_box(&mut w), "up from the first row");
    w.keys("down enter");
    assert!(w.read(|m| m.gate.is_some() && m.search_open), "the add dialog opens over the results");
    w.keys("escape");
    w.frames(2);
    assert!(w.read(|m| m.gate.is_none() && m.search_open), "Cancel gives the results back");
    assert!(w.drawn("sx-r-0"));
    // The menu of the row from the keyboard; Esc closes it alone.
    // The second one is in the demo's list, the third is not.
    w.keys("down down");
    assert!(!in_box(&mut w), "the rows have the keys back");
    w.keys("shift-f10");
    w.frames(3);
    assert!(w.drawn("popup"));
    assert!(w.drawn("sx-m-get") && w.drawn("sx-m-now"));
    w.keys("escape");
    w.frames(2);
    assert!(!w.drawn("popup") && w.read(|m| m.search_open));
    // A letter starts the next query; Ctrl+F goes back to it.
    w.keys("d");
    let b = w.find(&["Name of a release, such as ubuntu 24.04"]);
    assert_eq!(b.value(&mut w.cx), "d");
    assert!(in_box(&mut w));
}

/// Without the add dialog (Ctrl+Enter) the results stay, and the row says it is on its way.
#[gpui_kit::test]
fn a_result_taken_at_once_is_in_the_list(cx: &mut TestAppContext) {
    let mut w = searched(cx, "ubuntu", "sx-r-2");
    let before = w.read(|m| m.snap.as_ref().map_or(0, |s| s.torrents.len()));
    w.keys("down ctrl-enter");
    w.tick_until("the torrent is added", |w| {
        w.read(|m| m.snap.as_ref().map_or(0, |s| s.torrents.len()) > before)
    });
    w.frames(2);
    assert!(w.read(|m| m.search_open && m.gate.is_none()));
    assert!(w.read(|m| !m.added_links.is_empty()), "known by its link");
    // Enter on it now shows it in the list instead of adding it again.
    w.keys("enter");
    w.frames(2);
    let (open, picked) = w.read(|m| (m.search_open, m.selected.get(m.mode).clone()));
    assert!(!open, "the window gives way to the list");
    let hash = w.read(|m| m.added_links.values().next().cloned());
    assert_eq!(picked.map(|h| h.to_ascii_lowercase()), hash);
}

/// What is in the list says so, and a press shows it there.
#[gpui_kit::test]
fn a_result_in_the_list_shows_the_torrent(cx: &mut TestAppContext) {
    let mut w = searched(cx, "sintel", "sx-r-1");
    let hash = w.read(|m| {
        let all = &m.snap.as_ref().unwrap().torrents;
        all.iter().find(|t| t.original_name == "Sintel 4K").map(|t| t.info_hash.clone())
    });
    // One of the two is the list's own.
    for i in 0..2 {
        w.click_at(format!("sx-dl-{i}").leak());
        w.frames(2);
        if w.read(|m| !m.search_open) {
            assert_eq!(w.read(|m| m.selected.get(m.mode).clone()), hash);
            return;
        }
        w.keys("escape");
        w.frames(2);
    }
    panic!("no result showed the torrent of the list");
}
