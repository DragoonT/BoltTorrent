//! Round 25, simpler ways in: the row menu with its lists, the palette's settings, the speed
//! menu, adding and making a torrent, the journal's button.

use gpui_kit::{Modifiers, MouseButton, TestAppContext};

use super::{Win, click_first_row, open};
use crate::{
    api::Kind,
    i18n::L,
    layout::PaneDock,
    model::{DetailsTab, PaneTab, SettingsSection},
    prefs::Look,
};

/// A right click in the middle of the row of `hash`.
fn right_click(w: &mut Win, hash: &str) {
    let row = format!("torrent-row-{hash}");
    let at = w.cx.debug_bounds(row.leak()).expect("the row is drawn").center();
    w.cx.simulate_mouse_move(at, None, Modifiers::none());
    w.cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    w.cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    w.frames(2);
}

#[gpui_kit::test]
fn the_row_menus_lists_open_in_its_place_and_lead_back(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.set_mode(Kind::Intake, cx));
    let hash = w.download("Kdenlive");
    right_click(&mut w, &hash);
    for shown in ["menu-Pause", "menu-OpenFolder", "menu-QueueMenu", "menu-MoreMenu"] {
        assert!(w.drawn(shown), "{shown}");
    }
    for gone in ["menu-QueueUp", "menu-Announce", "menu-SaveTorrent"] {
        assert!(!w.drawn(gone), "{gone} waits in its list");
    }
    // The way back lies where the line that was pressed lay, under the pointer.
    let menu = w.cx.debug_bounds("row-menu").unwrap();
    let line = w.cx.debug_bounds("menu-CopyMenu").unwrap();
    w.click_at("menu-CopyMenu");
    w.frames(1);
    let back = w.cx.debug_bounds("menu-back").unwrap();
    assert!((back.top() - line.top()).as_f32().abs() < 1., "{back:?}, {line:?}");
    assert_eq!(w.cx.debug_bounds("row-menu").unwrap().size.width, menu.size.width);
    assert!(w.drawn("menu-CopyMagnet") && !w.drawn("menu-Pause"));
    w.click_at("menu-back");
    w.frames(1);
    assert!(w.drawn("menu-Pause") && !w.drawn("menu-back"));
    // The keys: → into a list, ← and Esc out of it, Esc once more out of the menu.
    w.keys("right");
    w.frames(1);
    assert!(w.drawn("menu-CopyMagnet"), "the line it came back to is lit");
    w.keys("left");
    w.frames(1);
    assert!(w.drawn("menu-Pause"));
    w.keys("down right");
    w.frames(1);
    assert!(w.drawn("menu-Announce"));
    w.keys("escape");
    w.frames(1);
    assert!(w.drawn("menu-Pause"));
    // A command from a list does its work and the menu goes.
    w.keys("up enter enter");
    w.frames(2);
    let name = w.read(|m| m.torrent(&hash).unwrap().name.clone());
    assert_eq!(w.clipboard(), Some(name));
    assert!(!w.drawn("row-menu"));
}

#[gpui_kit::test]
fn the_palette_finds_the_rows_of_settings(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let mut go = |typed: &str| {
            w.keys("ctrl-p");
            w.type_text(typed);
            w.frames(2);
            w.keys("enter");
            w.frames(8);
            let at = w.read(|m| m.settings_open.then_some(m.settings_section));
            let lit: Vec<bool> = ["set-in-port-row", "set-num-ShutdownSecs"]
                .into_iter()
                .map(|id| {
                    let vh = w.cx.update(|window, _| window.viewport_size().height);
                    w.cx.debug_bounds(id)
                        .is_some_and(|b| b.top() > gpui_kit::px(0.) && b.bottom() < vh)
                })
                .collect();
            let rss = w.read(|m| m.rss_open);
            w.update_model(|m, cx| {
                m.open_settings(false, None, cx);
                m.open_rss(false, cx);
            });
            (at, lit, rss)
        };
        // «порт» inside «экспорт» is not it: the setting called so comes first.
        let (at, lit, _) = go(L("port", "порт"));
        assert_eq!(at, Some(SettingsSection::Network), "{look:?}");
        assert!(lit[0], "{look:?}: its row is in sight");
        // Each word may start its own; the row lies far down its page.
        let (at, lit, _) = go(L("wait quit", "ждать выход"));
        assert_eq!(at, Some(SettingsSection::Advanced), "{look:?}");
        assert!(lit[1], "{look:?}: the page is brought to it");
        // A command is still a command.
        let (at, _, rss) = go("rss");
        assert!(at.is_none() && rss, "{look:?}");
    }
}

#[gpui_kit::test]
fn category_and_limits_of_one_are_its_options(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        w.update_model(|m, cx| m.edit_layout(|l| l.classic.pane = PaneDock::Hidden, cx));
        click_first_row(&mut w, look);
        w.keys("alt-enter");
        assert!(w.read(|m| m.editing.is_none()), "{look:?}: no dialog for one");
        if look == Look::Tablo {
            assert_eq!(w.read(|m| m.panel_tab), DetailsTab::Options);
            // Asked for again they are there already: the panel answers.
            assert_eq!(w.read(|m| m.details_called), 0);
            w.keys("alt-enter");
            assert_eq!(w.read(|m| m.details_called), 1);
        } else {
            assert_eq!(w.read(|m| m.pane_tab), PaneTab::of(DetailsTab::Options));
            assert_eq!(w.read(|m| m.prefs.layout.classic.pane), PaneDock::Bottom);
        }
        // Several at once have the dialog.
        w.keys("ctrl-a alt-enter");
        let n = w.read(|m| m.editing.as_ref().map_or(0, Vec::len));
        assert!(n > 1, "{look:?}: {n}");
    }
}
