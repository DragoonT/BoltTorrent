//! Polishing Tablo's list (2026-12-22): one bar, buttons that cover no number, an order that stands
//! still under the pointer, the queue moved by hand, one header.

use std::sync::Arc;

use gpui_kit::{Bounds, Modifiers, MouseButton, Pixels, Point, TestAppContext, point, px};

use super::{Win, open_with, selected};
use crate::{
    api::{BackendEvent, StateName, Torrent, demo::Scenario},
    model::{Filter, SortKey, StartOptions, ViewMode},
    prefs::{Look, Prefs},
};

fn list(cx: &mut TestAppContext, scenario: Scenario, view: ViewMode) -> Win {
    let mut w = open_with(cx, Look::Tablo, scenario, Prefs::default(), StartOptions::default());
    w.update_model(|m, cx| m.set_view(view, cx));
    w.frames(2);
    w
}

impl Win {
    fn at(&mut self, selector: String) -> Option<Bounds<Pixels>> {
        self.settle();
        self.cx.debug_bounds(selector.leak())
    }

    /// The hash of the torrent whose name begins so.
    fn named(&mut self, name: &str) -> String {
        self.read(|m| {
            let all = &m.snap.as_deref().unwrap().torrents;
            all.iter().find(|t| t.name.starts_with(name)).unwrap_or_else(|| panic!("no {name}")).info_hash.clone()
        })
    }

    fn row(&mut self, name: &str) -> Bounds<Pixels> {
        let h = self.named(name);
        self.at(format!("torrent-row-{h}")).unwrap_or_else(|| panic!("{name} is not drawn"))
    }

    fn point_at(&mut self, at: Point<Pixels>) {
        self.cx.simulate_mouse_move(at, None, Modifiers::none());
        self.frames(2);
    }

    /// The names drawn in the list from top to bottom.
    fn names(&mut self) -> Vec<String> {
        let all = self.read(|m| {
            let s = m.snap.as_deref().unwrap();
            s.torrents.iter().map(|t| (t.info_hash.clone(), t.name.clone())).collect::<Vec<_>>()
        });
        let mut seen: Vec<(f32, String)> = Vec::new();
        for (h, name) in all {
            if let Some(b) = self.at(format!("torrent-row-{h}")) {
                seen.push((b.top().as_f32(), name));
            }
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.into_iter().map(|x| x.1).collect()
    }

    /// The engine sends the list again with these changes in it.
    fn engine_says(&mut self, change: impl Fn(&mut Vec<Torrent>)) {
        self.update_model(|m, cx| {
            let mut s = m.snap.as_deref().unwrap().clone();
            change(&mut s.torrents);
            m.win.snap_at = None;
            m.on_event(BackendEvent::Snapshot(Arc::new(s)), cx);
        });
        self.frames(1);
    }
}

fn apart(a: &Bounds<Pixels>, b: &Bounds<Pixels>) -> bool {
    a.right() <= b.left() || b.right() <= a.left()
}

/// Pause, play, the folder and the menu come where the bar was: the percent and the speed stay.
#[gpui_kit::test]
fn a_rows_buttons_cover_no_number(cx: &mut TestAppContext) {
    let mut w = list(cx, Scenario::Plain, ViewMode::Rows);
    let h = w.named("Kdenlive");
    let row = w.row("Kdenlive");
    assert!(w.at(format!("row-pause-{h}")).is_none());
    let bar = w.at(format!("row-bar-{h}")).unwrap();
    w.point_at(row.center());
    assert_eq!(w.row("Kdenlive"), row, "the row does not jump");
    let (figure, speed) = (
        w.at(format!("row-figure-{h}")).unwrap(),
        w.at(format!("row-speed-{h}")).unwrap(),
    );
    for what in ["pause", "play", "folder", "more"] {
        let b = w.at(format!("row-{what}-{h}")).unwrap_or_else(|| panic!("{what}"));
        assert!(b.left() >= bar.left() && b.right() <= bar.right(), "{what}: {b:?}, {bar:?}");
        assert!(apart(&b, &figure) && apart(&b, &speed), "{what}");
    }
    w.click_at(format!("row-pause-{h}").leak());
    w.wait(|m| m.torrent(&h).unwrap().state == StateName::Paused);
    // A picture of a system has nothing to play.
    let h = w.named("Fedora");
    let at = w.row("Fedora").center();
    w.point_at(at);
    assert!(w.at(format!("row-play-{h}")).is_none() && w.at(format!("row-folder-{h}")).is_some());
}

/// An error has the bar's room for its sentence, and a button that opens what mends it.
#[gpui_kit::test]
fn an_error_says_all_of_it_and_leads_to_the_fix(cx: &mut TestAppContext) {
    let mut w = list(cx, Scenario::Troubles, ViewMode::Rows);
    let (bad, good) = (w.named("Kdenlive"), w.named("Arch"));
    assert!(w.at(format!("row-bar-{bad}")).is_none() && w.at(format!("row-bar-{good}")).is_some());
    w.click_at(format!("row-fix-{bad}").leak());
    assert!(w.read(|m| m.fixes_open));
}

/// The clock of the window, so many seconds after noon: the order by speed is worked out every five.
fn noon_and(secs: u32) {
    let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    crate::clock::stop(day.and_hms_opt(12, secs / 60, secs % 60).unwrap());
}

fn speeds(w: &mut Win, fast: &str) {
    let fast = fast.to_owned();
    w.engine_says(move |all| {
        for t in all.iter_mut().filter(|t| t.state == StateName::Downloading) {
            t.down_bps = if t.name.starts_with(&fast) { 9_000_000 } else { 1_000_000 };
        }
    });
}

/// Sorted by speed, the rows keep their places while the pointer is over them, and settle when it
/// goes.
#[gpui_kit::test]
fn rows_do_not_swap_under_the_pointer(cx: &mut TestAppContext) {
    noon_and(0);
    let mut w = list(cx, Scenario::Plain, ViewMode::Rows);
    speeds(&mut w, "Arch");
    w.update_model(|m, cx| m.set_sort(SortKey::Speed, cx));
    w.frames(1);
    let before = w.names();
    assert!(before[0].starts_with("Arch"), "{before:?}");
    let at = w.row("OpenStreetMap").center();
    w.point_at(at);
    noon_and(10);
    speeds(&mut w, "Kdenlive");
    assert_eq!(w.names(), before, "somebody aims at a row");
    // A menu open on a row holds them too, wherever the pointer is.
    w.cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    w.cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    w.point_at(point(px(20.), px(20.)));
    noon_and(20);
    speeds(&mut w, "Kdenlive");
    assert_eq!(w.names(), before);
    w.keys("escape");
    w.frames(1);
    assert!(w.names()[0].starts_with("Kdenlive"), "{:?}", w.names());
    // Another order asked for comes at once.
    let at = w.row("OpenStreetMap").center();
    w.point_at(at);
    w.update_model(|m, cx| m.set_sort(SortKey::Name, cx));
    w.frames(1);
    assert!(w.names().is_sorted(), "{:?}", w.names());
}

/// The table's own button pauses a row: it stays under the pointer until that leaves, so a double
/// click does not pause the next one too.
#[gpui_kit::test]
fn a_row_paused_by_its_button_stays_until_the_pointer_goes(cx: &mut TestAppContext) {
    let mut w = list(cx, Scenario::Plain, ViewMode::Table);
    let before = w.names();
    let h = w.named("Arch");
    let at = w.row("Arch").center();
    w.point_at(at);
    w.click_at(format!("tt-pause-{h}").leak());
    w.wait(|m| m.torrent(&h).unwrap().state == StateName::Paused);
    w.frames(1);
    assert_eq!(w.names(), before);
    w.point_at(point(px(20.), px(20.)));
    assert_ne!(w.names(), before, "it went to the paused ones");
    // The same where a filter shows only what runs.
    let mut w = list(cx, Scenario::Plain, ViewMode::Rows);
    w.update_model(|m, cx| m.set_filter(Filter::Active, cx));
    w.frames(1);
    let before = w.names();
    let at = w.row("Arch").center();
    w.point_at(at);
    w.click_at(format!("row-pause-{h}").leak());
    w.wait(|m| m.torrent(&h).unwrap().state == StateName::Paused);
    w.frames(1);
    assert_eq!(w.names(), before);
    w.point_at(point(px(20.), px(20.)));
    assert!(!w.names().iter().any(|n| n.starts_with("Arch")));
}

/// A place in the queue is asked for: it shows at once, also under the pointer.
#[gpui_kit::test]
fn a_move_in_the_queue_shows_at_once(cx: &mut TestAppContext) {
    let mut w = list(cx, Scenario::Plain, ViewMode::Rows);
    let at = w.row("Fedora").center();
    w.cx.simulate_click(at, Modifiers::none());
    w.point_at(at);
    w.keys("alt-home");
    w.frames(1);
    assert!(w.names()[0].starts_with("Fedora"), "{:?}", w.names());
}

/// Who moves by the keys keeps the row in sight when the order settles.
#[gpui_kit::test]
fn the_keyboards_row_stays_in_sight(cx: &mut TestAppContext) {
    noon_and(0);
    let mut w = list(cx, Scenario::Plain, ViewMode::Rows);
    let of = |i: usize, t: &Torrent, fast: u64| {
        let mut t = t.clone();
        (t.info_hash, t.name) = (format!("{i:040x}"), format!("Archive {i:03}"));
        t.down_bps = if i == 0 { fast } else { 1000 + i as u64 };
        t
    };
    let many = move |fast: u64| {
        move |all: &mut Vec<Torrent>| {
            let t = all.iter().find(|t| t.state == StateName::Downloading).unwrap().clone();
            *all = (0..200).map(|i| of(i, &t, fast)).collect();
        }
    };
    w.engine_says(many(9_000_000));
    w.update_model(|m, cx| m.set_sort(SortKey::Speed, cx));
    w.frames(1);
    let at = w.row("Archive 000").center();
    w.cx.simulate_click(at, Modifiers::none());
    w.point_at(point(px(20.), px(20.)));
    w.keys("down home");
    noon_and(10);
    w.engine_says(many(10));
    assert_eq!(selected(&mut w), Some(format!("{:040x}", 0)));
    let list = w.at("list-scroll".into()).unwrap();
    let row = w.row("Archive 000");
    assert!(row.top() >= list.top() && row.bottom() <= list.bottom() + px(1.), "{row:?} in {list:?}");
}

/// Del goes on down the list: the row that took the removed one's place is selected.
#[gpui_kit::test]
fn the_next_row_is_selected_after_a_removal(cx: &mut TestAppContext) {
    let mut w = list(cx, Scenario::Plain, ViewMode::Rows);
    let names = w.names();
    let at = w.row(&names[1]).center();
    w.cx.simulate_click(at, Modifiers::none());
    let gone = selected(&mut w).unwrap();
    w.engine_says(move |all| all.retain(|t| t.info_hash != gone));
    let next = w.named(&names[2]);
    assert_eq!(selected(&mut w), Some(next));
    // The last one: the one above it.
    w.keys("end");
    let gone = selected(&mut w).unwrap();
    w.engine_says(move |all| all.retain(|t| t.info_hash != gone));
    let last = w.names().pop().unwrap();
    let last = w.named(&last);
    assert_eq!(selected(&mut w), Some(last));
}
