//! Issue #92: the peers of the details picked by hand and by keys, in both looks, and what is done to several.

use std::sync::Arc;

use gpui_kit::{Modifiers, MouseButton, TestAppContext};

use super::{Win, open_on};
use crate::{
    api::{
        Kind,
        demo::{DemoBackend, DemoOptions},
    },
    model::{DetailsTab, StartOptions},
    prefs::{Look, Prefs},
};

/// The window on the peers of a download that has twelve of them.
fn on_peers(cx: &mut TestAppContext, look: Look) -> Win {
    let b = Arc::new(DemoBackend::without_clock(DemoOptions::default()));
    let hash = b.big_torrent(3, 12);
    let mut w = open_on(cx, look, b, Prefs::default(), StartOptions::default());
    w.update_model(|m, cx| {
        m.set_mode(Kind::Intake, cx);
        m.open_details(Some(hash), Some(DetailsTab::Peers), cx);
    });
    w.frames(4);
    w
}

/// The lines as they are drawn, from the top down: what they are known by in this look.
fn rows(w: &mut Win, look: Look) -> Vec<&'static str> {
    if look == Look::Tablo {
        let all = (0..40).map(|i| -> &'static str { format!("panel-peer-{i}").leak() });
        return all.filter(|s| w.cx.debug_bounds(s).is_some()).collect();
    }
    let hash = w.read(|m| m.list.selected.get(m.mode).as_deref().unwrap().to_owned());
    let call = w.read(|m| m.backend().swarm().peers(&hash));
    let of = futures::executor::block_on(call).unwrap().into_iter();
    let mut at: Vec<_> = of
        .map(|x| -> &'static str { format!("pane-peer-{}", x.addr).leak() })
        .filter_map(|s| Some((w.cx.debug_bounds(s)?.top(), s)))
        .collect();
    at.sort_by_key(|x| x.0);
    at.into_iter().map(|x| x.1).collect()
}

fn click(w: &mut Win, on: &'static str, keys: Modifiers) {
    let at = w.cx.debug_bounds(on).unwrap_or_else(|| panic!("{on} is not drawn")).center();
    w.cx.simulate_click(at, keys);
    w.frames(2);
}

fn right_click(w: &mut Win, on: &'static str) {
    let at = w.cx.debug_bounds(on).unwrap_or_else(|| panic!("{on} is not drawn")).center();
    w.cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    w.cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    w.frames(2);
}

/// How many addresses Ctrl+C takes; 0 where it takes nothing.
fn copied(w: &mut Win) -> usize {
    w.clip("");
    w.keys("ctrl-c");
    w.clipboard().unwrap_or_default().lines().count()
}

fn picks(cx: &mut TestAppContext, look: Look) {
    let mut w = on_peers(cx, look);
    let of = rows(&mut w, look);
    assert!(of.len() >= 5, "{of:?}");
    let torrent = w.read(|m| m.list.selected.get(m.mode).clone());
    let ctrl = w.cx.update(|_, cx| Modifiers::secondary_key(cx));

    click(&mut w, of[1], Modifiers::none());
    assert_eq!(copied(&mut w), 1);
    let one = w.clipboard().unwrap();
    click(&mut w, of[3], Modifiers::shift());
    assert_eq!(copied(&mut w), 3);
    assert!(w.clipboard().unwrap().starts_with(&one), "in the order of the list");
    click(&mut w, of[2], ctrl);
    assert_eq!(copied(&mut w), 2);
    // The arrows go on from the last one touched.
    w.keys("down");
    assert_eq!(copied(&mut w), 1);
    w.keys("shift-down");
    assert_eq!(copied(&mut w), 2);
    // All of them, and none of the torrents.
    w.keys("ctrl-a");
    assert!(copied(&mut w) >= of.len());
    assert!(w.read(|m| m.list.picked.is_empty()));
    // Delete is not about the torrent while the peers have the keys.
    w.keys("delete");
    assert!(w.read(|m| m.dialogs.removing.is_none()));
    w.keys("escape");
    assert_eq!(copied(&mut w), 0, "Esc lets go of them");
    assert!(w.drawn(of[0]), "and leaves the details open");
    assert_eq!(w.read(|m| m.list.selected.get(m.mode).clone()), torrent);

    // The menu of one of several is about all of them, of another about that one.
    click(&mut w, of[0], Modifiers::none());
    click(&mut w, of[1], ctrl);
    right_click(&mut w, of[1]);
    w.click_at("peer-menu-copy");
    assert_eq!(w.clipboard().unwrap().lines().count(), 2);
    right_click(&mut w, of[3]);
    assert!(w.drawn("peer-menu-log"));
    w.keys("escape");
    assert_eq!(copied(&mut w), 1, "it is the picked one now");

    let banned = |w: &mut Win| w.read(|m| m.snap.as_ref().unwrap().settings.banned.len());
    let before = banned(&mut w);
    click(&mut w, of[0], Modifiers::none());
    click(&mut w, of[2], Modifiers::shift());
    right_click(&mut w, of[1]);
    w.click_at("peer-menu-ban");
    w.tick_until("three are banned", |w| banned(w) == before + 3);
}

#[gpui_kit::test]
fn peers_are_picked_in_classic(cx: &mut TestAppContext) {
    picks(cx, Look::Classic);
}

#[gpui_kit::test]
fn peers_are_picked_in_tablo(cx: &mut TestAppContext) {
    picks(cx, Look::Tablo);
}

/// Issue #175: a peer is found by a word, the order and what is picked among those in sight stay, and
/// another torrent begins with an empty box.
fn finds(cx: &mut TestAppContext, look: Look) {
    let _lang = crate::i18n::own_lang();
    crate::i18n::set_lang(crate::i18n::Lang::En);
    let mut w = on_peers(cx, look);
    let (hash, call) = w.read(|m| {
        let hash = m.list.selected.get(m.mode).as_deref().unwrap().to_owned();
        let call = m.backend().swarm().peers(&hash);
        (hash, call)
    });
    let all = futures::executor::block_on(call).unwrap();
    let client = all[0].client.clone().expect("the demo's peers have names");
    let word = client.split(' ').next().unwrap().to_owned();
    let of_it = all.iter().filter(|x| x.client.as_ref().is_some_and(|c| c.contains(&word))).count();
    assert!((1..all.len()).contains(&of_it), "{word}: {of_it} of {}", all.len());

    let drawn = rows(&mut w, look);
    let before = drawn.len();
    click(&mut w, drawn[0], Modifiers::none());
    w.keys("ctrl-a");
    assert_eq!(copied(&mut w), before);
    w.click_at("peers-find");
    w.type_text(&word);
    w.frames(3);
    let left = rows(&mut w, look);
    assert!(!left.is_empty() && left.len() < before, "{left:?}");
    // The keys go back to the list: what went out of sight is not picked any more.
    let ctrl = w.cx.update(|_, cx| Modifiers::secondary_key(cx));
    click(&mut w, left[0], ctrl);
    click(&mut w, left[0], ctrl);
    assert_eq!(copied(&mut w), left.len());
    w.click_at("peers-find");
    w.keys("escape");
    w.frames(3);
    assert_eq!(rows(&mut w, look).len(), before, "Esc empties the box");
    click(&mut w, left[0], ctrl);
    click(&mut w, left[0], ctrl);
    assert_eq!(copied(&mut w), left.len(), "and does not pick the others again");

    w.click_at("peers-find");
    w.type_text("nobody has this");
    w.frames(3);
    assert!(rows(&mut w, look).is_empty() && w.drawn("peers-nobody"));
    let other = w.read(|m| {
        let mut all = m.snap.as_ref().unwrap().torrents.iter();
        all.find(|t| t.kind == Kind::Intake && t.info_hash != hash).unwrap().info_hash.clone()
    });
    for h in [other, hash] {
        w.update_model(|m, cx| m.open_details(Some(h), Some(DetailsTab::Peers), cx));
        w.frames(4);
        assert!(!w.drawn("peers-nobody"));
    }
    assert_eq!(rows(&mut w, look).len(), before);
}

#[gpui_kit::test]
fn a_peer_is_found_in_classic(cx: &mut TestAppContext) {
    finds(cx, Look::Classic);
}

#[gpui_kit::test]
fn a_peer_is_found_in_tablo(cx: &mut TestAppContext) {
    finds(cx, Look::Tablo);
}

/// The menu says to the end what it was opened for: a picked peer that comes back into the list meanwhile makes no other
/// menu of it under the pointer.
#[gpui_kit::test]
fn an_open_menu_stays_what_it_was(cx: &mut TestAppContext) {
    let b = Arc::new(DemoBackend::without_clock(DemoOptions::default()));
    let hash = b.big_torrent(3, 12);
    let live = || {
        let all = futures::executor::block_on(crate::api::Backend::swarm(&*b).peers(&hash)).unwrap();
        all.into_iter().filter(|x| x.state == "live").map(|x| x.addr).collect::<Vec<_>>()
    };
    let all = live();
    let mut w = open_on(cx, Look::Classic, b.clone(), Prefs::default(), StartOptions::default());
    w.update_model(|m, cx| {
        m.set_mode(Kind::Intake, cx);
        m.open_details(Some(hash.clone()), Some(DetailsTab::Peers), cx);
    });
    w.frames(4);
    b.change(&hash, |t| t.peers_connected = 11);
    let left = live();
    b.change(&hash, |t| t.peers_connected = 12);
    let line = |a: &String| -> &'static str { format!("pane-peer-{a}").leak() };
    let stays = line(all.iter().find(|a| left.contains(a)).unwrap());
    let goes = line(all.iter().find(|a| !left.contains(a)).unwrap());
    let ctrl = w.cx.update(|_, cx| Modifiers::secondary_key(cx));
    click(&mut w, stays, Modifiers::none());
    click(&mut w, goes, ctrl);
    b.change(&hash, |t| t.peers_connected = 11);
    w.tick_until("one goes", |w| !w.drawn(goes));
    right_click(&mut w, stays);
    assert!(w.drawn("peer-menu-log"));
    b.change(&hash, |t| t.peers_connected = 12);
    w.tick_until("it is back", |w| w.drawn(goes));
    assert!(w.drawn("peer-menu-log"), "it is about the one still");
    w.keys("escape");
    right_click(&mut w, stays);
    assert!(!w.drawn("peer-menu-log"), "and the next one about both");
}
