//! Polishing Tablo's list (2026-12-22): one bar, buttons that cover no number, an order that stands
//! still under the pointer, the queue moved by hand, one header.

use std::sync::Arc;

use gpui_kit::{Bounds, Modifiers, MouseButton, Pixels, Point, TestAppContext, point, px};

use super::{Win, open_with, selected};
use crate::{
    api::{BackendEvent, StateName, Torrent, demo::Scenario},
    model::{StartOptions, ViewMode},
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

#[allow(dead_code)]
fn unused(w: &mut Win) {
    let _ = (selected(w), MouseButton::Left, point(px(0.), px(0.)));
}
