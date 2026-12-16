use std::sync::Arc;

use gpui_kit::{Modifiers, MouseButton, Pixels, Point, TestAppContext};

use super::{Win, click_first_row, open, selected};
use crate::{
    api::{BackendEvent, Kind},
    model::{Filter, ViewMode},
    prefs::Look,
};

fn picked(w: &mut Win) -> Vec<String> {
    w.read(|m| m.picked.clone())
}

fn populate(w: &mut Win, count: usize) {
    w.update_model(|m, cx| {
        let mut s = m.snap.as_deref().unwrap().clone();
        let template = s
            .torrents
            .iter()
            .find(|t| t.kind == m.mode)
            .unwrap()
            .clone();
        s.torrents = (0..count)
            .map(|i| {
                let mut t = template.clone();
                t.info_hash = format!("{i:040x}");
                t.name = format!("Archive {i:05} • Копия");
                t
            })
            .collect();
        m.win.snap_at = None;
        m.on_event(BackendEvent::Snapshot(Arc::new(s)), cx);
    });
    w.settle();
}

#[gpui_kit::test]
fn long_lists_scroll_to_both_ends_then_filter_without_stale_spacers(cx: &mut TestAppContext) {
    for (look, view) in [
        (Look::Tablo, ViewMode::Rows),
        (Look::Tablo, ViewMode::Table),
        (Look::Classic, ViewMode::Table),
    ] {
        let mut w = open(cx, look);
        w.update_model(|m, cx| m.set_view(view, cx));
        populate(&mut w, 1200);
        click_first_row(&mut w, look);
        w.keys("home");
        let first = selected(&mut w).unwrap();
        let at = row_center(&mut w, &first);
        w.cx.simulate_event(gpui_kit::ScrollEvent {
            position: at,
            delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(
                gpui_kit::px(0.),
                gpui_kit::px(-2400.),
            )),
            modifiers: Modifiers::none(),
            touch_phase: gpui_kit::TouchPhase::Moved,
            source: gpui_kit::ScrollSource::Pointer,
        });
        w.settle();
        assert!(
            w.cx.debug_bounds(format!("torrent-row-{first}").leak())
                .is_none(),
            "offscreen row was retained {look:?} {view:?}"
        );
        w.keys("end");
        let last = selected(&mut w).unwrap();
        assert_ne!(first, last);
        let y = row_center(&mut w, &last).y.as_f32();
        assert!(
            y > 0. && y < crate::theme::size::WINDOW_DEFAULT.1,
            "last row y={y} {look:?} {view:?}"
        );
        w.clip(&first);
        w.keys("ctrl-f ctrl-v enter");
        assert_eq!(selected(&mut w), Some(first.clone()));
        assert!(row_center(&mut w, &first).y.as_f32() > 0.);
    }
}

#[gpui_kit::test]
#[ignore = "manual headless GPUI benchmark for 5k and 20k rows"]
fn measure_large_windows(cx: &mut TestAppContext) {
    use std::time::Instant;
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        for count in [5000, 20000] {
            populate(&mut w, count);
            click_first_row(&mut w, look);
            let mut samples = Vec::new();
            for key in ["end", "home", "end", "home", "end"] {
                let t = Instant::now();
                w.keys(key);
                samples.push(t.elapsed().as_micros());
            }
            samples.sort();
            w.keys("ctrl-f");
            w.clip("Archive 00042");
            let t = Instant::now();
            w.keys("ctrl-v enter");
            let search = t.elapsed().as_micros();
            assert_eq!(selected(&mut w), Some(format!("{:040x}", 42)));
            println!(
                "{look:?} {count} rows: median jump {} us, paste+find {search} us",
                samples[2]
            );
            w.keys("ctrl-f ctrl-a backspace escape");
        }
    }
}

fn row_center(w: &mut Win, hash: &str) -> Point<Pixels> {
    let selector = format!("torrent-row-{hash}").leak();
    w.cx.debug_bounds(selector).unwrap().center()
}

fn select_all(w: &mut Win, look: Look) -> Vec<String> {
    click_first_row(w, look);
    w.keys("home ctrl-a");
    let rows = picked(w);
    assert!(rows.len() > 4);
    rows
}

fn shrink_to(w: &mut Win, keep: &[String]) {
    w.update_model(|m, cx| {
        let mut s = m.snap.as_deref().unwrap().clone();
        s.torrents.retain(|t| keep.contains(&t.info_hash));
        m.win.snap_at = None;
        m.on_event(BackendEvent::Snapshot(Arc::new(s)), cx);
    });
}

#[gpui_kit::test]
fn filtering_keeps_commands_on_visible_rows_only(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let rows = select_all(&mut w, look);
        let keep = rows.last().unwrap().clone();
        // Paste in one go. A hand-typed hash with fewer than six digits is a name search.
        w.clip(&keep);
        w.keys("ctrl-f ctrl-v");
        assert_eq!(picked(&mut w), rows[rows.len() - 1..], "{look:?}");
        w.keys("alt-enter");
        assert_eq!(w.read(|m| m.editing.clone()), Some(vec![keep.clone()]));
        w.keys("escape");
        w.keys("ctrl-f");
        w.keys("enter");
        assert_eq!(selected(&mut w), Some(keep.clone()));
        w.keys("delete");
        assert_eq!(w.read(|m| m.removing.clone()), Some(vec![keep]));
        w.keys("escape");
        w.keys("ctrl-f");
        w.type_text("no such torrent here");
        assert_eq!(w.read(|m| m.search.clone()), "no such torrent here");
        assert!(picked(&mut w).is_empty());
        assert!(selected(&mut w).is_none());
        w.keys("alt-enter");
        assert!(!w.read(|m| m.modal_open()), "no hidden edit target");
    }
}

#[gpui_kit::test]
fn reversing_shift_shrinks_the_range_and_plain_navigation_ends_it(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let rows = select_all(&mut w, look);
        w.keys("escape home down shift-down shift-down shift-up");
        assert_eq!(picked(&mut w), rows[1..=2], "{look:?}");
        w.keys("shift-up shift-up");
        assert_eq!(picked(&mut w), rows[..=1]);
        w.keys("shift-end");
        assert_eq!(picked(&mut w), rows[1..]);
        w.keys("shift-home");
        assert_eq!(picked(&mut w), rows[..=1]);
        for key in ["down", "end", "home"] {
            w.keys("ctrl-a");
            w.keys(key);
            assert!(picked(&mut w).is_empty(), "{look:?} {key}");
        }
        w.keys("delete");
        assert_eq!(w.read(|m| m.removing.clone()), Some(vec![rows[0].clone()]));
    }
}

#[gpui_kit::test]
fn inverting_everything_leaves_nothing_for_delete(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        select_all(&mut w, look);
        w.keys("ctrl-shift-a delete");
        assert!(w.read(|m| m.removing.is_none()), "{look:?}");
        assert!(picked(&mut w).is_empty());
        assert!(selected(&mut w).is_none());
        w.keys("ctrl-shift-a");
        assert_eq!(picked(&mut w).len(), w.read(|m| m.list_torrents().len()));
    }
}

#[gpui_kit::test]
fn ctrl_click_drops_a_row_and_shift_click_uses_the_same_anchor_as_keys(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let rows = select_all(&mut w, look);
        w.keys("escape home");
        let click = |w: &mut Win, i: usize, control| {
            let at = row_center(w, &rows[i]);
            let mods = Modifiers {
                control,
                shift: !control,
                ..Modifiers::none()
            };
            w.cx.simulate_click(at, mods);
            w.settle();
        };
        click(&mut w, 2, false);
        assert_eq!(selected(&mut w).as_ref(), Some(&rows[2]));
        w.keys("shift-up");
        assert_eq!(picked(&mut w), rows[..=1]);
        click(&mut w, 1, true);
        assert_eq!(selected(&mut w).as_ref(), Some(&rows[0]));
        click(&mut w, 0, true);
        w.keys("delete");
        assert!(w.read(|m| m.removing.is_none()), "{look:?}");
    }
}

#[gpui_kit::test]
fn search_in_a_short_list_selects_the_first_match_on_enter(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let hashes = w.read(|m| {
            m.list_torrents()
                .iter()
                .take(2)
                .map(|t| t.info_hash.clone())
                .collect::<Vec<_>>()
        });
        shrink_to(&mut w, &hashes);
        w.keys("ctrl-f");
        w.type_text("no such torrent");
        w.keys("enter");
        assert_eq!(w.read(|m| m.search.clone()), "no such torrent", "{look:?}");
        w.keys("ctrl-a");
        w.type_text(&hashes[1]);
        w.keys("enter ctrl-c");
        assert_eq!(selected(&mut w).as_ref(), Some(&hashes[1]));
        let name = w.read(|m| m.torrent(&hashes[1]).unwrap().name.clone());
        assert_eq!(w.clipboard(), Some(name));
        w.keys("ctrl-f");
        w.type_text(&hashes[0]);
        assert_eq!(w.read(|m| m.search.clone()), hashes[0]);
    }
}

#[gpui_kit::test]
fn a_dialog_losing_its_last_torrent_releases_the_window(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let rows = select_all(&mut w, Look::Tablo);
    w.keys("escape home shift-down delete");
    assert!(w.read(|m| m.removing.is_some()));
    shrink_to(&mut w, &rows[1..]);
    assert_eq!(w.read(|m| m.removing.clone()), Some(vec![rows[1].clone()]));
    shrink_to(&mut w, &rows[2..]);
    assert!(!w.read(|m| m.modal_open()));
    assert!(picked(&mut w).is_empty());
    w.update_model(|m, cx| m.ask_edit(Some(rows[2..=3].to_vec()), cx));
    let tags = w.find(&["e.g. linux, iso", "например, linux, iso"]);
    w.click(&tags);
    w.type_text("archive");
    shrink_to(&mut w, &rows[3..]);
    assert_eq!(
        tags.value(&mut w.cx),
        "archive",
        "keep the draft for the remaining row"
    );
    shrink_to(&mut w, &rows[4..]);
    assert!(!w.read(|m| m.modal_open()));
    w.update_model(|m, cx| m.ask_add_peers(Some(rows[4].clone()), cx));
    shrink_to(&mut w, &rows[5..]);
    assert!(!w.read(|m| m.modal_open()));
    w.keys("ctrl-f");
    w.type_text("back");
    assert_eq!(w.read(|m| m.search.clone()), "back");
}

#[gpui_kit::test]
fn row_menu_outside_the_range_retargets_delete(cx: &mut TestAppContext) {
    for (look, view) in [
        (Look::Tablo, ViewMode::Rows),
        (Look::Tablo, ViewMode::Table),
        (Look::Classic, ViewMode::Table),
    ] {
        let mut w = open(cx, look);
        let rows = select_all(&mut w, look);
        w.keys("escape home shift-down");
        w.update_model(|m, cx| m.set_view(view, cx));
        assert_eq!(picked(&mut w), rows[..=1], "before menu {look:?} {view:?}");
        for i in [1, 2] {
            let at = row_center(&mut w, &rows[i]);
            w.cx.simulate_mouse_move(at, None, Modifiers::none());
            w.settle();
            w.cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
            w.cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
            w.settle();
            assert_eq!(
                selected(&mut w).as_ref(),
                Some(&rows[i]),
                "menu {look:?} {view:?} {i}"
            );
            if i == 1 {
                assert_eq!(
                    picked(&mut w),
                    rows[..=1],
                    "inside the range {look:?} {view:?}"
                );
            }
            w.keys("escape");
            if i == 1 {
                assert_eq!(picked(&mut w), rows[..=1], "after Esc {look:?} {view:?}");
            }
        }
        assert!(picked(&mut w).is_empty());
        w.keys("delete");
        assert_eq!(
            w.read(|m| m.removing.clone()),
            Some(vec![rows[2].clone()]),
            "{look:?} {view:?}"
        );
    }
}

#[gpui_kit::test]
fn statistics_cannot_act_on_hidden_rows_and_find_returns_to_the_list(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let rows = select_all(&mut w, look);
        w.update_model(|m, cx| m.open_stats(cx));
        w.keys("delete alt-enter");
        assert!(!w.read(|m| m.modal_open()), "{look:?}");
        w.keys("ctrl-f");
        assert!(!w.read(|m| m.stats_open));
        w.clip(&rows[2]);
        w.keys("ctrl-v enter");
        assert_eq!(selected(&mut w).as_ref(), Some(&rows[2]));
    }
}

/// The Menu key in a list scrolled far down: the menu opens at the row, not where the row would
/// be in a list that never scrolled.
#[gpui_kit::test]
fn the_menu_key_opens_the_menu_at_the_row(cx: &mut TestAppContext) {
    for (look, view) in [
        (Look::Tablo, ViewMode::Rows),
        (Look::Tablo, ViewMode::Table),
        (Look::Classic, ViewMode::Table),
    ] {
        let mut w = open(cx, look);
        w.update_model(|m, cx| m.set_view(view, cx));
        populate(&mut w, 1200);
        click_first_row(&mut w, look);
        w.keys("end up up up");
        let hash = selected(&mut w).unwrap();
        let row = w.cx.debug_bounds(format!("torrent-row-{hash}").leak()).unwrap();
        w.keys("shift-f10");
        w.frames(2);
        let menu = w.cx.debug_bounds("row-menu").unwrap();
        // It hangs from the row's start, or stands on it; a tall one is moved up by the edge of
        // the window.
        let near = |y: Pixels| (y - row.bottom()).as_f32().abs() < 24.;
        let edge = w.cx.update(|window, _| window.viewport_size().height);
        let moved = (edge - menu.bottom()).as_f32() < 12. && menu.top() < row.bottom();
        assert!(
            near(menu.top()) || near(menu.bottom()) || moved,
            "{look:?} {view:?}: the menu {menu:?}, the row {row:?}"
        );
        assert!(
            (menu.left() - row.left()).as_f32() < 60.,
            "{look:?} {view:?}: the menu {menu:?}, the row {row:?}"
        );
    }
}

/// «Что починить», the palette and the journal show a torrent: its row is there whatever the
/// list was narrowed to.
#[gpui_kit::test]
fn a_torrent_shown_from_elsewhere_gets_through_the_filters(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let hash = w.read(|m| {
            let t = m.list_torrents().into_iter().find(|t| t.error.is_none()).unwrap();
            t.info_hash.clone()
        });
        w.update_model(|m, cx| m.set_search("no such torrent".into(), cx));
        w.update_model(|m, cx| m.set_filter(Filter::Attention, cx));
        assert!(w.cx.debug_bounds(format!("torrent-row-{hash}").leak()).is_none());
        let h = hash.clone();
        w.update_model(|m, cx| m.open_details(Some(h), None, cx));
        assert_eq!(selected(&mut w).as_ref(), Some(&hash), "{look:?}");
        assert!(w.read(|m| m.search.is_empty() && m.reveal_row.is_none()));
        row_center(&mut w, &hash);
        // A filter that does not hide it stays.
        let name = w.read(|m| m.torrent(&hash).unwrap().name.clone());
        let n = name.clone();
        w.update_model(|m, cx| m.set_search(n, cx));
        let h = hash.clone();
        w.update_model(|m, cx| m.show_in_list(h, cx));
        assert_eq!(w.read(|m| m.search.clone()), name, "{look:?}");
    }
}

/// Twenty thousand downloads: what each snapshot costs the window before anything is drawn.
#[gpui_kit::test]
fn a_snapshot_of_twenty_thousand_downloads_is_taken_at_once(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    w.update_model(|m, cx| m.set_mode(Kind::Intake, cx));
    w.update_model(|m, _| {
        let mut s = m.snap.as_deref().unwrap().clone();
        let t = s.torrents.iter().find(|t| t.kind == Kind::Intake && !t.finished);
        let template = t.unwrap().clone();
        s.torrents = (0..20_000)
            .map(|i| {
                let mut t = template.clone();
                t.info_hash = format!("{i:040x}");
                t
            })
            .collect();
        m.note_received(&s);
        let t = std::time::Instant::now();
        m.note_received(&s);
        let took = t.elapsed();
        println!("note_received of 20000 downloads: {took:?}");
        assert_eq!(m.received.len(), 20_000);
        assert!(took < std::time::Duration::from_secs(2), "{took:?}");
    });
}
