//! Round 25: the size of Settings, the line its controls end on, its folds and Appearance's
//! preview.

use super::*;
use crate::model::SettingsSection;

impl Win {
    fn section(&mut self, s: SettingsSection) {
        self.update_model(|m, cx| m.open_settings(true, Some(s), cx));
        self.frames(2);
    }

    fn spot_of(&mut self, selector: &'static str) -> gpui_kit::Bounds<Pixels> {
        self.settle();
        self.cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("nothing drawn as {selector}"))
    }
}

/// The card takes nearly the whole window, with one margin round it, and stops growing on a big
/// screen; the window resized under it keeps it inside.
#[gpui_kit::test]
fn settings_take_the_window_up_to_a_size(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.section(SettingsSection::Downloads);
    for (vw, vh) in [(1300., 820.), (960., 640.), (1920., 1080.), (1300., 820.)] {
        w.cx.simulate_resize(gpui_kit::size(px(vw), px(vh)));
        w.frames(2);
        let b = w.spot_of("set-card");
        let (left, right) = (b.left().as_f32(), vw - b.right().as_f32());
        assert!((left - right).abs() < 1., "in the middle at {vw}: {left} and {right}");
        assert!(
            b.top().as_f32() >= crate::theme::size::title_bar() && b.bottom().as_f32() < vh,
            "inside the window at {vw}×{vh}: {b:?}"
        );
        if vw < 1800. {
            assert!(left < 12., "a narrow margin at {vw}: {left}");
            assert!(vh - b.bottom().as_f32() < 12., "and under it: {b:?}");
        } else {
            assert!(b.size.width.as_f32() <= 1300., "{b:?}");
            assert!(b.size.height.as_f32() <= 900., "{b:?}");
        }
    }
}

/// Point 14: no room is kept for a button that is not there. «Обзор…» ends where every control
/// ends, with a folder that can be cleared and without one; the × is inside the field.
#[gpui_kit::test]
fn the_folder_controls_end_on_the_line_of_the_others(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.section(SettingsSection::Downloads);
    for vw in [1300., 960.] {
        w.cx.simulate_resize(gpui_kit::size(px(vw), px(820.)));
        w.frames(2);
        let room = |w: &mut Win, row, control| {
            (w.spot_of(row).right() - w.spot_of(control).right()).as_f32()
        };
        let there = room(&mut w, "set-dl-dir", "set-dl-dir-pick");
        assert!((there - 16.).abs() < 1., "«Обзор…» of the download folder: {there}");
        let mut at = Vec::new();
        for dir in [None, Some("D:\\Ready".to_owned())] {
            let some = dir.is_some();
            w.update_model(|m, cx| {
                let _ = m.save_engine_options("dir", |o| o.move_completed_to = dir, cx);
            });
            w.tick_until("the folder is saved", |w| w.drawn("set-move-clear") == some);
            at.push(room(&mut w, "set-move", "set-move-pick"));
        }
        assert!(at.iter().all(|r| (r - 16.).abs() < 1.), "without a folder and with one: {at:?}");
        let (x, pick) = (w.spot_of("set-move-clear"), w.spot_of("set-move-pick"));
        assert!(x.right() < pick.left(), "the × is inside the field: {x:?} and {pick:?}");
    }
}

/// The rare rows of a group wait behind its fold: a press shows and hides them, and Settings
/// opened anew is folded again.
#[gpui_kit::test]
fn a_fold_hides_the_rare_rows_until_it_is_pressed(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.section(SettingsSection::Downloads);
    assert!(!w.drawn("set-dl-merge"));
    w.scroll_to("set-more-adding");
    let at = w.spot_of("set-more-adding");
    w.click_at("set-more-adding");
    assert!(w.drawn("set-dl-merge"));
    assert_eq!(w.spot_of("set-more-adding").top(), at.top(), "the line stays under the pointer");
    w.click_at("set-more-adding");
    assert!(!w.drawn("set-dl-merge"));
    w.click_at("set-more-adding");
    assert!(w.drawn("set-dl-merge"));
    w.update_model(|m, cx| m.open_settings(false, None, cx));
    w.frames(2);
    w.section(SettingsSection::Downloads);
    assert!(!w.drawn("set-dl-merge"), "folded when Settings opens anew");
}

/// What is behind a fold is never lost: the search shows it and leads to it, a link brings it
/// into sight, and «Изменено вами» lists it.
#[gpui_kit::test]
fn folded_rows_are_found_linked_to_and_listed(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.section(SettingsSection::General);
    let find = w.find(&["Find a setting", "Найти настройку"]);
    w.click(&find);
    w.type_text("repack");
    assert!(w.drawn("set-rss-repack"), "the search shows it");
    w.keys("enter");
    w.frames(3);
    assert_eq!(w.read(|m| m.settings_section), SettingsSection::Rss);
    assert!(w.drawn("set-rss-repack"), "its fold opens on the page the search leads to");

    // A link (a fix elsewhere in the window, «Часто нужно»).
    w.update_model(|m, _| m.settings_start = Some("jump:set-dl-merge".into()));
    w.section(SettingsSection::Downloads);
    w.frames(4);
    let vp = w.cx.update(|window, _| window.viewport_size());
    let b = w.spot_of("set-dl-merge");
    assert!(b.top() > px(60.) && b.bottom() < vp.height, "in sight: {b:?}");

    // Changed, and folded again.
    w.click_at("set-dl-merge");
    w.scroll_to("set-more-adding");
    w.click_at("set-more-adding");
    assert!(!w.drawn("set-dl-merge"));
    w.click_at("set-nav-changed");
    assert!(w.drawn("set-dl-merge-reset"), "«Изменено вами» knows no folds");
}

/// Appearance: with room enough the preview stands beside the groups and stays in sight while
/// they scroll; in a narrow window there is none, and what was under it ends the page.
#[gpui_kit::test]
fn the_preview_stands_beside_the_page_when_there_is_room(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.section(SettingsSection::Appearance);
    let was = w.spot_of("set-look-aside");
    assert!(w.spot_of("set-look-row").right() < was.left(), "beside the groups");
    assert!(w.drawn("set-look-export"));
    w.scroll_to("set-motion-row");
    assert_eq!(w.spot_of("set-look-aside"), was, "it does not scroll with them");
    w.cx.simulate_resize(gpui_kit::size(px(960.), px(640.)));
    w.frames(2);
    assert!(!w.drawn("set-look-aside"));
    let (foot, motion) = (w.spot_of("set-look-export"), w.spot_of("set-motion-row"));
    assert!(foot.top() > motion.bottom(), "the buttons end the page");
}
