//! The details polished (December 2026): several picked torrents have one panel, «Почему
//! медленно?» with its button, Options that save by themselves.

use gpui_kit::TestAppContext;

use super::{Win, open_with};
use crate::{
    api::{Kind, StateName, demo::Scenario},
    model::{DetailsTab, StartOptions},
    prefs::{Look, Prefs},
    views::details::many::panel_speaks_of_many,
};

fn plain(cx: &mut TestAppContext, look: Look) -> Win {
    open_with(cx, look, Scenario::Plain, Prefs::default(), StartOptions::default())
}

/// The first `n` downloads of the list that run.
fn running(w: &mut Win, n: usize) -> Vec<String> {
    w.read(|m| {
        let run = |t: &&crate::api::Torrent| {
            t.kind == Kind::Intake && t.state == StateName::Downloading
        };
        m.list_torrents().into_iter().filter(run).take(n).map(|t| t.info_hash.clone()).collect()
    })
}

/// Round 25, finding 15: with three picked the panel spoke of one, and its «Pause» stopped that
/// one alone.
#[gpui_kit::test]
fn the_panel_speaks_of_all_the_picked_and_acts_on_them(cx: &mut TestAppContext) {
    let mut w = plain(cx, Look::Tablo);
    let three = running(&mut w, 3);
    let one = three[0].clone();
    w.update_model(|m, cx| m.select(Some(one.clone()), cx));
    w.frames(2);
    assert!(!w.drawn("panel-many"));
    let pick = three.clone();
    w.update_model(|m, cx| m.set_picked(pick, cx));
    w.frames(2);
    assert!(w.read(panel_speaks_of_many) && w.drawn("panel-many"));
    assert!(!w.drawn("panel-tab-Peers"), "one torrent's tabs");
    assert!(!w.drawn("many-resume"), "none of them stands");
    w.click_at("many-main");
    let all = three.clone();
    w.tick_until("all three are paused", |w| {
        w.read(|m| all.iter().all(|h| m.torrent(h).unwrap().state == StateName::Paused))
    });
    // One goes on: the wide button pauses again, and there is one for those that stand.
    w.click_at("many-main");
    let all = three.clone();
    w.tick_until("all three go on", |w| {
        w.read(|m| all.iter().all(|h| m.torrent(h).unwrap().state != StateName::Paused))
    });
    // A press of a name leaves that one alone.
    w.click_at(format!("many-{}", three[1]).leak());
    assert_eq!(w.read(|m| (m.picked.len(), m.selected_torrent().map(|t| t.info_hash.clone()))),
        (0, Some(three[1].clone())));
    w.frames(1);
    assert!(!w.drawn("panel-many") && w.drawn("panel-tab-Peers"));
}

#[gpui_kit::test]
fn a_mixed_pick_offers_both_and_its_cross_lets_go(cx: &mut TestAppContext) {
    let mut w = plain(cx, Look::Tablo);
    let mut pick = running(&mut w, 2);
    pick.push(w.read(|m| {
        let paused = |t: &&crate::api::Torrent| t.state == StateName::Paused;
        m.list_torrents().into_iter().find(paused).unwrap().info_hash.clone()
    }));
    let p = pick.clone();
    w.update_model(|m, cx| m.set_picked(p, cx));
    w.frames(2);
    assert!(w.drawn("many-resume") && w.drawn("many-main"));
    w.click_at("many-resume");
    let stood = pick[2].clone();
    w.tick_until("the paused one goes on", |w| {
        w.read(|m| m.torrent(&stood).unwrap().state != StateName::Paused)
    });
    // Taking them off asks first, about all of them.
    w.click_at("many-remove");
    assert_eq!(w.read(|m| m.removing.as_ref().map(Vec::len)), Some(3));
    w.update_model(|m, cx| m.ask_remove(None, cx));
    w.frames(1);
    w.click_at("many-clear");
    assert!(w.read(|m| m.picked.is_empty()));
}

fn slow(cx: &mut TestAppContext, look: Look) -> Win {
    open_with(cx, look, Scenario::Slow, Prefs::default(), StartOptions::default())
}

/// Shows the overview of the torrent whose name begins so.
fn overview(w: &mut Win, name: &str) -> String {
    let hash = w.read(|m| {
        let s = m.snap.as_ref().unwrap();
        s.torrents.iter().find(|t| t.name.starts_with(name)).unwrap().info_hash.clone()
    });
    let h = hash.clone();
    w.update_model(|m, cx| {
        m.open_details(Some(h), Some(DetailsTab::Overview), cx);
    });
    w.frames(2);
    hash
}

/// «Почему медленно?» stands over the overview in both looks, and its button does what it says.
#[gpui_kit::test]
fn the_reason_of_a_slow_download_has_the_button_that_helps(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = slow(cx, look);
        overview(&mut w, "Arch");
        assert!(!w.drawn("why-plate"), "{look:?}: it is well");
        // It waits in the queue: «Start now» takes it past the others.
        let hash = overview(&mut w, "Fedora");
        assert!(w.drawn("why-plate"), "{look:?}");
        w.click_at("why-act");
        w.tick_until("it starts", |w| {
            w.read(|m| m.torrent(&hash).is_some_and(|t| t.forced && t.state != StateName::Queued))
        });
        // Its own limit: Options open with the caret in the box of that limit.
        overview(&mut w, "OpenStreetMap");
        w.click_at("why-act");
        w.frames(2);
        let b = w.box_in_focus().expect("the caret is in a box");
        assert_eq!(b.value(&mut w.cx), "500", "{look:?}");
        // Nobody has all of it: Search opens with its name.
        overview(&mut w, "Internet films");
        w.click_at("why-act");
        assert!(w.read(|m| m.search_open), "{look:?}");
        w.update_model(|m, cx| m.open_search(false, cx));
        // A cause without a cure has no button.
        overview(&mut w, "LibreOffice");
        assert!(w.drawn("why-plate") && !w.drawn("why-act"), "{look:?}");
    }
}

/// The chart of a download has the time before the click: the engine counts it, not the window.
#[gpui_kit::test]
fn a_downloads_chart_is_there_at_the_first_look(cx: &mut TestAppContext) {
    let mut w = plain(cx, Look::Tablo);
    overview(&mut w, "OpenStreetMap");
    w.tick_until("the chart is drawn", |w| w.drawn("panel-bar-0"));
    // Its other spans are there as well.
    for (id, last) in [("panel-span-week", "panel-bar-27"), ("panel-span-day", "panel-bar-23")] {
        w.click_at(id);
        w.frames(1);
        assert!(w.drawn(last), "{id}");
    }
    // One that waits in the queue has received nothing: no box with nothing in it.
    overview(&mut w, "Fedora");
    w.frames(2);
    assert!(!w.drawn("panel-chart-says") && !w.drawn("panel-bar-0"));
}
