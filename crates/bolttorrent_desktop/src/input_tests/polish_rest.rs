//! The pages opened now and then: the month's summary and its picture, the journal, the report of
//! the program's log, «Что починить», the page of another computer.

use gpui_kit::{ClipboardEntry, ImageFormat, TestAppContext};

use super::{Win, open_with};
use crate::{
    api::demo::Scenario,
    model::StartOptions,
    prefs::{Flow, Look, Prefs},
};

fn on(cx: &mut TestAppContext, look: Look, scenario: Scenario) -> Win {
    open_with(cx, look, scenario, Prefs::default(), StartOptions::default())
}

// ---- «Итоги месяца» -----------------------------------------------------------------------------

/// The picture that was copied: its format and its size.
fn copied_picture(w: &mut Win) -> Option<(ImageFormat, u32, u32)> {
    let item = w.cx.read_from_clipboard()?;
    item.entries().iter().find_map(|e| match e {
        ClipboardEntry::Image(i) => {
            // IHDR stands first in every PNG: the width and the height, big end first.
            let n = |at: usize| u32::from_be_bytes(i.bytes[at..at + 4].try_into().unwrap());
            Some((i.format, n(16), n(20)))
        }
        _ => None,
    })
}

#[gpui_kit::test]
fn a_month_is_told_and_its_picture_copied(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = on(cx, look, Scenario::Normal);
        w.update_model(|m, cx| m.open_stats(cx));
        w.frames(3);
        for id in ["stats-month-card", "stats-month-picture", "stats-best", "stats-best-0"] {
            assert!(w.drawn(id), "{look:?}: {id}");
        }
        w.scroll_to("stats-month-picture");
        w.click_at("stats-month-picture");
        w.tick_until("the picture is there", |w| w.drawn("month-picture"));
        let month = w.read(|m| m.month_picture).expect("the last month that is over");
        assert!(month < first_of_month());
        // The name is a tick away, and off.
        assert!(w.drawn("month-named"));
        w.click_at("month-copy");
        w.frames(2);
        assert_eq!(copied_picture(&mut w), Some((ImageFormat::Png, 1200, 630)), "{look:?}");
        w.keys("escape");
        w.frames(2);
        assert!(w.read(|m| m.month_picture.is_none() && m.stats_open), "Esc closes the dialog alone");
        // One direction tells of itself only.
        w.update_model(|m, cx| m.edit_stats(|s| s.flow = Flow::Up, cx));
        w.frames(2);
        assert!(!w.drawn("stats-month-card") && w.drawn("stats-pace"));
        w.update_model(|m, cx| m.edit_stats(|s| s.flow = Flow::All, cx));
    }
}

fn first_of_month() -> chrono::NaiveDate {
    chrono::Datelike::with_day(&crate::clock::local().date_naive(), 1).unwrap()
}

/// The months stand in a menu; Esc closes the menu and leaves the page as it was.
#[gpui_kit::test]
fn another_month_is_picked_from_the_menu(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Normal);
    w.update_model(|m, cx| m.open_stats(cx));
    w.frames(3);
    w.scroll_to("stats-month");
    w.click_at("stats-month");
    w.frames(2);
    assert!(w.drawn("stats-months"));
    w.keys("escape");
    w.frames(2);
    assert!(!w.drawn("stats-months") && w.read(|m| m.stats_open));
    w.click_at("stats-month");
    w.frames(2);
    // The newest first: the month that goes on, then the one shown, then the one before.
    w.keys("up");
    w.keys("enter");
    w.frames(2);
    assert!(!w.drawn("stats-months"));
    w.click_at("stats-month-picture");
    w.frames(2);
    assert!(w.read(|m| m.month_picture).is_some());
}

/// A torrent of the list of the best opens in the list; the categories have their own rows.
#[gpui_kit::test]
fn the_best_torrent_opens_from_statistics(cx: &mut TestAppContext) {
    let mut w = on(cx, Look::Tablo, Scenario::Normal);
    w.update_model(|m, cx| m.open_stats(cx));
    w.frames(3);
    w.scroll_to("stats-best-0");
    w.click_at("stats-by-1");
    w.frames(2);
    w.click_at("stats-best-0");
    assert!(w.read(|m| m.stats_open), "a category leads nowhere");
    w.click_at("stats-by-0");
    w.frames(2);
    w.click_at("stats-best-0");
    w.frames(2);
    assert!(w.read(|m| !m.stats_open && m.selected.get(m.mode).is_some()));
}
