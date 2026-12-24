//! Settings, VPN (issue #75): one press lets the torrents through a VPN of this computer, a file or a
//! proxy; what does not answer changes nothing; what is gone is told of everywhere the downloads are.

use std::path::PathBuf;

use gpui_kit::TestAppContext;

use super::{Win, air_on, open_with};
use crate::{
    api::{Kind, demo::Scenario},
    i18n::{Lang, own_lang, set_lang},
    model::{SettingsSection, StartOptions},
    prefs::{Look, Prefs},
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
    w.click_at("set-vpn-off");
    until(&mut w, "straight again", |w| through(w).0.is_none());
    until(&mut w, "the page says so", |w| !w.drawn("set-vpn-kill"));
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
    w.keys("enter");
    until(&mut w, "nobody is there", |w| w.drawn("set-vpn-proxy-error"));
    let b = w.find(&["127.0.0.1:1080"]);
    w.click(&b);
    w.keys("ctrl-a");
    w.type_text("127.0.0.1:9050");
    w.keys("enter");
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
