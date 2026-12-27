//! Issue #94: the trackers of the details picked by hand and by keys, in Classic's table and in the narrow list.

use gpui_kit::{Modifiers, MouseButton, TestAppContext};

use super::{Win, open_with};
use crate::{
    api::demo::Scenario,
    model::{DetailsTab, StartOptions},
    prefs::{Look, Prefs},
};

/// The window on the trackers of a torrent that has five of them, and the name of a line in this look.
fn on_trackers(cx: &mut TestAppContext, look: Look) -> (Win, fn(usize) -> &'static str) {
    let mut w = open_with(cx, look, Scenario::Trackers, Prefs::default(), StartOptions::default());
    let hash = w.read(|m| {
        let s = m.snap.as_ref().unwrap();
        s.torrents.iter().find(|t| t.trackers.len() == 5).map(|t| t.info_hash.clone()).unwrap()
    });
    w.update_model(|m, cx| m.open_details(Some(hash), Some(DetailsTab::Trackers), cx));
    w.frames(4);
    let row: fn(usize) -> &'static str = match look {
        Look::Classic => |i| format!("dt-tr-row-{i}").leak(),
        Look::Tablo => |i| format!("dt-tr-line-{i}").leak(),
    };
    assert!(w.drawn(row(4)));
    (w, row)
}

fn press(w: &mut Win, on: &'static str, button: MouseButton, keys: Modifiers) {
    let at = w.cx.debug_bounds(on).unwrap_or_else(|| panic!("{on} is not drawn")).center();
    w.cx.simulate_mouse_down(at, button, keys);
    w.cx.simulate_mouse_up(at, button, keys);
    w.frames(2);
}

/// What Ctrl+C takes; nothing where nothing is picked.
fn copied(w: &mut Win) -> Vec<String> {
    w.clip("");
    w.keys("ctrl-c");
    w.clipboard().unwrap_or_default().lines().map(str::to_owned).collect()
}

fn picks(cx: &mut TestAppContext, look: Look) {
    let (mut w, row) = on_trackers(cx, look);
    let ctrl = w.cx.update(|_, cx| Modifiers::secondary_key(cx));
    let (none, left) = (Modifiers::none(), MouseButton::Left);
    let urls: Vec<String> = w.read(|m| {
        let hash = m.list.selected.get(m.mode).as_deref().unwrap().to_owned();
        let rows = futures::executor::block_on(m.backend().swarm().trackers(&hash)).unwrap();
        rows.into_iter().map(|r| r.url).collect()
    });

    press(&mut w, row(1), left, none);
    assert_eq!(copied(&mut w), urls[1..2]);
    press(&mut w, row(3), left, Modifiers::shift());
    assert_eq!(copied(&mut w), urls[1..4]);
    press(&mut w, row(2), left, ctrl);
    assert_eq!(copied(&mut w), [&*urls[1], &*urls[3]]);
    // The list is read again each second.
    w.update_model(|_, cx| cx.notify());
    w.frames(3);
    assert_eq!(copied(&mut w).len(), 2);
    w.keys("down");
    assert_eq!(copied(&mut w), urls[3..4], "the arrows go on from the last one touched");
    w.keys("shift-down");
    assert_eq!(copied(&mut w), urls[3..5]);
    w.keys("ctrl-a");
    assert_eq!(copied(&mut w), urls);
    assert!(w.read(|m| m.list.picked.is_empty()), "none of the torrents");
    w.keys("delete");
    assert!(w.read(|m| m.dialogs.removing.is_none()));
    if look == Look::Classic {
        // Another order: the same lines, copied as they stand now.
        press(&mut w, row(0), left, none);
        press(&mut w, row(3), left, ctrl);
        w.click_at("dt-tr-th-Seeds");
        w.frames(2);
        press(&mut w, row(4), left, ctrl);
        assert_eq!(copied(&mut w), [&*urls[3], &*urls[4], &*urls[0]]);
        w.keys("ctrl-a");
    }
    w.keys("escape");
    assert!(copied(&mut w).is_empty(), "Esc lets go of them");
    assert!(w.drawn(row(0)), "and leaves the details open");

    // The menu of one of several is about all of them, of another about that one.
    press(&mut w, row(0), left, none);
    press(&mut w, row(1), left, ctrl);
    press(&mut w, row(1), MouseButton::Right, none);
    w.clip("");
    w.click_at("r-copy-urls");
    assert_eq!(w.clipboard().unwrap().lines().count(), 2);
    press(&mut w, row(3), MouseButton::Right, none);
    assert!(w.drawn("r-copy-url") && !w.drawn("r-copy-urls"));
    w.keys("escape");
    w.frames(2);
    assert_eq!(copied(&mut w), urls[3..4], "it is the picked one now");

    // The bin of a line is not a click on it.
    press(&mut w, "dt-url-rm-0", left, none);
    w.tick_until("a tracker went", |w| !w.drawn(row(4)));
    let kept = w.read(|m| {
        let of = m.toaster.toasts.iter().filter(|t| t.action.is_some()).count();
        assert_eq!(of, 1, "and is offered back");
        m.list.selected.get(m.mode).clone()
    });
    // Another torrent and back: nothing is picked.
    let other = w.read(|m| {
        let all = &m.snap.as_ref().unwrap().torrents;
        all.iter().find(|t| Some(&t.info_hash) != kept.as_ref() && t.kind == m.mode).unwrap().info_hash.clone()
    });
    for hash in [Some(other), kept] {
        w.update_model(|m, cx| m.open_details(hash, Some(DetailsTab::Trackers), cx));
        w.frames(3);
    }
    press(&mut w, row(0), left, ctrl);
    assert_eq!(copied(&mut w), urls[1..2], "the one picked before is let go");
}

#[gpui_kit::test]
fn trackers_are_picked_in_classics_table(cx: &mut TestAppContext) {
    picks(cx, Look::Classic);
}

#[gpui_kit::test]
fn trackers_are_picked_in_the_narrow_list(cx: &mut TestAppContext) {
    picks(cx, Look::Tablo);
}

/// The key of a private tracker is not copied, and that is said; asked for before the addresses are read, they are
/// read first.
#[gpui_kit::test]
fn a_copied_address_says_that_its_key_is_left_out(cx: &mut TestAppContext) {
    let mut w = super::open(cx, Look::Classic);
    let private = |t: &crate::api::Torrent| t.trackers.iter().any(|x| x.host.ends_with("example.org"));
    let hash = w.read(|m| m.snap.as_ref().unwrap().torrents.iter().find(|t| private(t)).unwrap().info_hash.clone());
    w.update_model(|m, cx| m.open_details(Some(hash), Some(DetailsTab::Trackers), cx));
    w.frames(4);
    press(&mut w, "dt-tr-row-0", MouseButton::Left, Modifiers::none());
    assert!(copied(&mut w)[0].contains("/ann?pk="));
    let said = |w: &mut Win, what: &str| w.read(|m| m.toaster.toasts.iter().any(|t| t.text.contains(what)));
    assert!(said(&mut w, "without the personal key"));
    press(&mut w, "dt-tr-row-0", MouseButton::Right, Modifiers::none());
    w.click_at("r-copy-url");
    assert!(said(&mut w, "The address is copied, without the personal key"));
}
