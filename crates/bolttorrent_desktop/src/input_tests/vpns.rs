//! Settings, VPN (issue #75): one press lets the torrents through a VPN of this computer, a file or a
//! proxy; what does not answer changes nothing; what is gone is told of everywhere the downloads are.

use std::path::PathBuf;

use gpui_kit::TestAppContext;

use super::{Win, air_on, open_with};
use crate::{
    api::{Kind, demo::{ON_HOLD, Scenario}},
    i18n::{Lang, own_lang, set_lang},
    model::{SettingsSection, StartOptions},
    prefs::{Look, Prefs},
    theme,
    views::{fixes, title_bar},
};

fn page(cx: &mut TestAppContext, scenario: Scenario, prefs: Prefs) -> Win {
    let mut w = open_with(cx, Look::Tablo, scenario, prefs, StartOptions::default());
    w.section(SettingsSection::Vpn);
    for _ in 0..200 {
        w.frames(1);
        if w.drawn("set-vpn-file-go") && w.drawn("set-vpn-now") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    w
}

fn through(w: &mut Win) -> (Option<String>, Option<String>) {
    w.read(|m| {
        let s = &m.snap.as_ref().unwrap().settings;
        (s.intake_adapter.clone(), s.air_adapter.clone())
    })
}

/// Until the demo has done what was asked, a second at most.
fn until(w: &mut Win, what: &str, is: impl Fn(&mut Win) -> bool) {
    for _ in 0..400 {
        w.frames(1);
        if is(w) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("{what}: not in time");
}

#[gpui_kit::test]
fn one_press_lets_the_torrents_through_and_one_takes_them_back(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::Vpns, Prefs::default());
    assert_eq!(through(&mut w), (None, None));
    assert!(!w.drawn("set-vpn-off") && !w.drawn("set-vpn-kill"));
    w.click_at("set-vpn-use-0");
    until(&mut w, "through Proton", |w| through(w).0.as_deref() == Some("ProtonVPN"));
    assert_eq!(through(&mut w).1, None, "Air is off here, and stays out of it");
    assert!(w.read(|m| !m.air_on()));
    until(&mut w, "the page says so", |w| w.drawn("set-vpn-off") && w.drawn("set-vpn-kill"));
    let words = w.read(title_bar::pill_words);
    assert!(words.iter().any(|x| x.contains("ProtonVPN")), "{words:?}");
    // It asks first: others see the usual address at once.
    w.click_at("set-vpn-off");
    until(&mut w, "the question", |w| w.drawn("confirm-ok"));
    w.keys("escape");
    until(&mut w, "no question", |w| !w.drawn("confirm-ok"));
    assert_eq!(through(&mut w).0.as_deref(), Some("ProtonVPN"));
    w.click_at("set-vpn-off");
    until(&mut w, "the question", |w| w.drawn("confirm-ok"));
    w.click_at("confirm-ok");
    until(&mut w, "straight again", |w| through(w).0.is_none());
    until(&mut w, "the page says so", |w| !w.drawn("set-vpn-kill"));
    // Turned off by mistake.
    until(&mut w, "the toast", |w| w.drawn("set-saved-undo"));
    w.click_at("set-saved-undo");
    until(&mut w, "through it again", |w| through(w).0.as_deref() == Some("ProtonVPN"));
}

/// «Отменить» after a change of the VPN gives back the one before it, not the straight way.
#[gpui_kit::test]
fn undo_gives_back_the_vpn_that_was_there(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::VpnOn, Prefs::default());
    assert_eq!(through(&mut w).0.as_deref(), Some("vpn:nl-ams"));
    until(&mut w, "the others", |w| w.drawn("set-vpn-use-1"));
    ON_HOLD.set(true);
    press(&mut w, "set-vpn-use-1");
    // While it is tried the block on top says so, and offers to stop.
    until(&mut w, "trying", |w| w.drawn("set-vpn-stop"));
    assert!(!w.drawn("set-vpn-off"));
    ON_HOLD.set(false);
    until(&mut w, "the other one", |w| through(w).0.as_deref() == Some("ProtonVPN"));
    until(&mut w, "the toast", |w| w.drawn("set-saved-undo"));
    w.click_at("set-saved-undo");
    until(&mut w, "the first one", |w| through(w).0.as_deref() == Some("vpn:nl-ams"));
}

#[gpui_kit::test]
fn a_try_is_stopped(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::VpnOn, Prefs::default());
    until(&mut w, "the others", |w| w.drawn("set-vpn-use-1"));
    ON_HOLD.set(true);
    press(&mut w, "set-vpn-use-1");
    until(&mut w, "trying", |w| w.drawn("set-vpn-stop"));
    w.scroll_to("set-vpn-stop");
    w.click_at("set-vpn-stop");
    ON_HOLD.set(false);
    until(&mut w, "as it was", |w| w.drawn("set-vpn-off"));
    assert_eq!(through(&mut w).0.as_deref(), Some("vpn:nl-ams"));
    assert!(!w.drawn("set-saved-undo") && !w.drawn("set-vpn-way-1-error"));
}

/// One that is removed goes with its key, and comes back with it.
#[gpui_kit::test]
fn a_removed_vpn_comes_back(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::VpnOn, Prefs::default());
    w.update_model(|m, _| drop(m.backend().add_vpn_file(PathBuf::from("/tmp/spare.conf"))));
    until(&mut w, "the spare one", |w| w.drawn("set-vpn-del-1"));
    press(&mut w, "set-vpn-del-1");
    until(&mut w, "it is gone", |w| !w.drawn("set-vpn-del-1"));
    until(&mut w, "the toast", |w| w.drawn("set-saved-undo"));
    w.click_at("set-saved-undo");
    until(&mut w, "it is back", |w| w.drawn("set-vpn-del-1"));
}

/// What the page says of the address is what is known of it.
#[gpui_kit::test]
fn an_address_that_is_not_hidden_is_told_of(cx: &mut TestAppContext) {
    for (file, says) in [("se-sto", "set-vpn-how-hidden"), ("same", "set-vpn-how-same"), ("mute", "set-vpn-how-unsaid")] {
        let mut w = page(cx, Scenario::Vpns, Prefs::default());
        assert!(w.drawn("set-vpn-how-straight"));
        w.update_model(|m, cx| m.take_vpn_file(PathBuf::from(format!("/tmp/{file}.conf")), cx));
        until(&mut w, says, |w| w.drawn(says));
        assert!(w.drawn("set-vpn-kill"), "it is in use all the same");
    }
    // Peers see the usual one: the page, the title and the list of what to mend tell of it.
    let mut w = page(cx, Scenario::VpnPast, Prefs::default());
    assert!(w.drawn("set-vpn-how-past") && !w.drawn("set-vpn-program"));
    let words = w.read(title_bar::pill_words);
    assert!(words.iter().any(|x| x.contains("lets torrents past")), "{words:?}");
    assert!(w.read(fixes::of).iter().any(|f| f.key == "vpn-past"));
}

/// The VPN that was chosen is in no list any more: no row without a name, and a way out.
#[gpui_kit::test]
fn a_vpn_that_was_removed_is_told_of(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::VpnGone, Prefs::default());
    assert!(w.drawn("set-vpn-how-gone") && w.drawn("set-vpn-off") && !w.drawn("set-vpn-kill"));
    assert!(w.drawn("set-vpn-use-0"), "the first row is one that can be used");
    let words = w.read(title_bar::pill_words);
    assert!(words.iter().any(|x| x.contains("torrents wait")), "{words:?}");
}

/// «Вернуть всё» does not send the torrents straight.
#[gpui_kit::test]
fn a_vpn_is_not_among_the_changes(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::VpnOn, Prefs::default());
    w.section(SettingsSection::Network);
    w.frames(3);
    assert!(w.drawn("set-in-adapter") && !w.drawn("set-in-adapter-reset"));
}

/// Presses what can be below the window's edge.
fn press(w: &mut Win, what: &'static str) {
    w.scroll_to(what);
    w.click_at(what);
}

/// Goes with Tab until the focus is on `what`.
fn walk_to(w: &mut Win, what: &'static str) {
    for _ in 0..120 {
        theme::key_spot_take();
        w.press("tab");
        w.frames(2);
        let at = w.cx.debug_bounds(what);
        if theme::key_spot_take().is_some_and(|spot| at.is_some_and(|b| b.contains(&spot.center()))) {
            return;
        }
    }
    panic!("Tab does not come to {what}");
}

/// The whole of it without a mouse: the VPN is turned on, turned off and brought back.
#[gpui_kit::test]
fn the_page_goes_by_keyboard(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::Vpns, Prefs::default());
    walk_to(&mut w, "set-vpn-use-0");
    w.press("enter");
    until(&mut w, "through Proton", |w| through(w).0.as_deref() == Some("ProtonVPN") && w.drawn("set-vpn-off"));
    walk_to(&mut w, "set-vpn-off");
    w.press("enter");
    until(&mut w, "the question", |w| w.drawn("confirm-ok"));
    walk_to(&mut w, "confirm-ok");
    w.press("enter");
    until(&mut w, "straight again", |w| through(w).0.is_none());
}

/// With Air on, «все торренты» are its torrents too, and «только мои раздачи» are its alone.
#[gpui_kit::test]
fn with_air_on_it_goes_there_too(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::Vpns, air_on());
    w.click_at("set-vpn-use-0");
    let way = Some("ProtonVPN".to_owned());
    until(&mut w, "both", |w| through(w) == (Some("ProtonVPN".into()), Some("ProtonVPN".into())));
    until(&mut w, "the choice", |w| w.drawn("set-vpn-scope-1"));
    w.click_at("set-vpn-scope-1");
    until(&mut w, "the seeds alone", |w| through(w) == (None, Some("ProtonVPN".into())));
    until(&mut w, "the choice", |w| w.drawn("set-vpn-scope-0"));
    w.click_at("set-vpn-scope-0");
    until(&mut w, "both again", |w| through(w) == (way.clone(), way.clone()));
}

#[gpui_kit::test]
fn a_file_is_used_at_once_and_a_wrong_one_is_told_of(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::Vpns, Prefs::default());
    // As dropped on the window, wherever it is.
    w.update_model(|m, cx| m.open_settings(false, None, cx));
    w.update_model(|m, cx| m.take_vpn_file(PathBuf::from("/tmp/wrong.conf"), cx));
    until(&mut w, "what is wrong with it", |w| w.drawn("set-vpn-file-error"));
    assert_eq!(w.read(|m| m.settings_section), SettingsSection::Vpn);
    assert_eq!(through(&mut w), (None, None));
    w.update_model(|m, cx| m.take_vpn_file(PathBuf::from("/tmp/se-sto.conf"), cx));
    until(&mut w, "through it", |w| w.read(|m| m.snap.as_ref().unwrap().through.as_deref() == Some("se-sto")));
    assert!(!w.drawn("set-vpn-file-error"));
    // One in use is not removed; it can get another name.
    until(&mut w, "its row", |w| w.drawn("set-vpn-name-0") && w.drawn("set-vpn-off"));
    assert!(!w.drawn("set-vpn-del-0"));
}

#[gpui_kit::test]
fn a_proxy_is_typed_in(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::Vpns, Prefs::default());
    let b = w.find(&["127.0.0.1:1080"]);
    w.click(&b);
    w.type_text("127.0.0.1:1");
    w.press("enter");
    until(&mut w, "nobody is there", |w| w.drawn("set-vpn-proxy-error"));
    let b = w.find(&["127.0.0.1:1080"]);
    w.click(&b);
    w.keys("ctrl-a");
    w.type_text("127.0.0.1:9050");
    w.press("enter");
    until(&mut w, "through it", |w| through(w).0.is_some());
    assert!(!w.drawn("set-vpn-proxy-error"));
}

/// Downloads bound to Wi-Fi go past the VPN: nothing says that their address is hidden.
#[gpui_kit::test]
fn downloads_over_wifi_are_not_called_hidden(cx: &mut TestAppContext) {
    let mut w = page(cx, Scenario::Vpns, Prefs::default());
    w.update_model(|m, _| drop(m.backend().set_intake_adapter(Some("Wi-Fi".into()))));
    until(&mut w, "bound", |w| through(w).0.as_deref() == Some("Wi-Fi"));
    w.frames(3);
    assert!(!w.drawn("set-vpn-off") && !w.drawn("set-vpn-kill"));
    assert!(w.read(|m| m.snap.as_ref().unwrap().through.is_none()));
    let words = w.read(title_bar::pill_words);
    assert!(!words.iter().any(|x| x.contains("Wi-Fi")), "{words:?}");
}

/// The VPN is gone: the title, the list of what to mend and the page say that the torrents wait for it.
#[gpui_kit::test]
fn a_vpn_that_is_gone_is_told_of_by_name(cx: &mut TestAppContext) {
    let _g = own_lang();
    set_lang(Lang::Ru);
    let mut w = page(cx, Scenario::VpnLost, Prefs::default());
    assert!(w.drawn("set-vpn-off") && !w.drawn("set-vpn-kill"));
    let words = w.read(title_bar::pill_words);
    assert!(words.iter().any(|x| x.contains("nl-ams не подключён")), "{words:?}");
    let list = w.read(fixes::of);
    let f = list.iter().find(|f| f.key == "intake-vpn").expect("in the list");
    assert!(f.net == Kind::Intake && f.title.contains("nl-ams"));
    w.update_model(|m, cx| m.open_settings(false, None, cx));
    w.update_model(|m, cx| m.open_connection(cx));
    assert_eq!(w.read(|m| m.settings_section), SettingsSection::Vpn, "the title leads there");
    set_lang(Lang::En);
}
