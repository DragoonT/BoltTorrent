//! Issue #67: torrents from qBittorrent follow their category and Settings: the tick that takes its
//! share limits over, the way back for the ones with limits of their own, and the action in "Category,
//! tags, limits".

use super::*;
use crate::{
    api::{GlobalLimits, ShareAction},
    model::SettingsSection,
};

fn globals(w: &mut Win) -> GlobalLimits {
    w.read(|m| m.engine_now().unwrap().share_globals())
}

/// Brings the demo's 87 torrents over; `press`: the tick is pressed first.
fn bring_over(w: &mut Win, press: bool) {
    w.update_model(|m, cx| m.open_settings(true, Some(SettingsSection::General), cx));
    w.settle();
    w.scroll_to("set-qb-limits");
    if press {
        w.click_at("set-qb-limits");
        w.frames(2);
    }
    w.scroll_to("set-qb-go");
    w.click_at("set-qb-go");
    let said = |m: &AppModel| m.toasts.iter().any(|t| t.text.contains("Brought over: 86"));
    w.tick_until("they are here", |w| w.read(said));
}

/// Settings nobody changed take qBittorrent's limits unless the tick is taken off; what was chosen
/// here stays unless it is put on.
#[gpui_kit::test]
fn the_limits_of_qbittorrent_come_over_by_a_tick(cx: &mut TestAppContext) {
    let installed = GlobalLimits::of(&bolttorrent_core::EngineSettings::default());
    let theirs = GlobalLimits { action: ShareAction::SuperSeed, ..GlobalLimits::default() };
    for (press, after) in [(false, theirs), (true, installed)] {
        let mut w = open(cx, Look::Tablo);
        assert_eq!(globals(&mut w), installed);
        bring_over(&mut w, press);
        assert_eq!(globals(&mut w), after, "pressed: {press}");
    }
    let chosen = GlobalLimits { ratio: Some(3.), ..installed };
    for (press, after) in [(false, chosen), (true, theirs)] {
        let mut w = open(cx, Look::Classic);
        w.update_model(|m, _| drop(m.backend().set_default_ratio(Some(3.))));
        w.tick_until("a ratio of our own", |w| globals(w) == chosen);
        bring_over(&mut w, press);
        assert_eq!(globals(&mut w), after, "pressed: {press}");
    }
}
