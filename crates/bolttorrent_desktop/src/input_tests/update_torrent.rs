//! Issue #196: "Update the torrent", from the menu to the list, and the hint in the add dialog.

use gpui_kit::TestAppContext;

use super::{Win, open_with};
use crate::{
    api::{Kind, Source, demo::Scenario},
    model::{StartOptions, UpdateAsk},
    prefs::{Look, Prefs},
    views::list::actions::UpdateThisTorrent,
};

const LINK: &str = "magnet:?xt=urn:btih:00000000000000000000000000000000000000aa&dn=Harbour+2";

fn season(cx: &mut TestAppContext, look: Look) -> Win {
    let mut w = open_with(cx, look, Scenario::Season, Prefs::default(), StartOptions::default());
    w.cx.update(|window, _| window.activate_window());
    w.frames(2);
    w
}

impl Win {
    fn updating(&mut self) -> Option<UpdateAsk> {
        self.read(|m| m.dialogs.updating.clone())
    }

    fn paste_link(&mut self, link: &str) {
        self.cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(link.to_owned()));
        self.keys("ctrl-v");
    }

    fn list(&mut self) -> Vec<String> {
        self.read(|m| m.torrents_of(Kind::Intake).iter().map(|t| t.info_hash.clone()).collect())
    }
}

/// From the menu of a torrent: the link is pasted, the lines say what comes of it, and Enter does it. The new one stands in
/// the place of the old one and is the one looked at.
#[gpui_kit::test]
fn a_link_updates_a_torrent(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = season(cx, look);
        let hash = w.download("Harbour");
        w.update_model(|m, cx| m.select(Some(hash.clone()), cx));
        w.frames(2);
        let before = w.list();
        if look == Look::Tablo {
            w.right_click_on(&format!("torrent-row-{hash}"));
            w.click_on("menu-MoreMenu");
            w.click_on("menu-UpdateTorrent");
        } else {
            // Classic's menu bar.
            w.cx.dispatch_action(UpdateThisTorrent);
            w.frames(2);
        }
        assert_eq!(w.updating(), Some(UpdateAsk { hash: hash.clone(), source: None }), "{look:?}");
        assert!(w.drawn("ut-choose") && !w.drawn("ut-stays"));
        // No link yet: Enter says so, and nothing is done.
        w.keys("enter");
        assert!(w.updating().is_some() && !w.drawn("ut-stays"));
        w.paste_link(LINK);
        w.tick_until("the lines are there", |w| w.drawn("ut-stays"));
        assert!(w.drawn("ut-new") && w.drawn("ut-read") && !w.drawn("ut-gone") && !w.drawn("ut-choose"));
        assert_eq!(w.list(), before, "a look changes nothing");
        w.frames(2);
        w.keys("enter");
        w.wait(|m| m.dialogs.updating.is_none());
        w.tick_until("the list has the new one", |w| w.list() != before);
        let after = w.list();
        assert_eq!(after.len(), before.len());
        assert!(!after.contains(&hash), "{look:?}");
        let new = after.into_iter().find(|h| !before.contains(h)).expect("the new one");
        assert_eq!(w.read(|m| m.list.selected.get(Kind::Intake).clone()), Some(new), "{look:?}");
        assert!(w.read(|m| m.toaster.toasts.iter().any(|t| t.text.contains("is updated: 1 file to download"))));
    }
}

/// What is no update says why and leads back; Esc closes, whatever is on the page.
#[gpui_kit::test]
fn a_refusal_says_why_and_leads_back(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Classic);
    let hash = w.download("Tide");
    let source = Some(Source::File("C:\\t\\refused.torrent".into()));
    w.update_model(|m, cx| m.ask_update(Some(UpdateAsk { hash: hash.clone(), source }), cx));
    w.tick_until("it is refused", |w| w.drawn("ut-refused"));
    w.keys("enter");
    assert!(w.updating().is_some() && w.list().contains(&hash));
    w.click_at("ut-other");
    assert!(w.drawn("ut-choose") && !w.drawn("ut-refused"));
    w.paste_link(LINK);
    w.tick_until("the lines are there", |w| w.drawn("ut-stays"));
    w.keys("escape");
    assert!(w.updating().is_none());
    assert!(w.list().contains(&hash));
}

/// One of its own cannot be updated in Air, and several not at once.
#[gpui_kit::test]
fn it_is_for_one_download(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Tablo);
    let (a, b) = (w.download("Harbour"), w.download("Tide"));
    w.update_model(|m, cx| {
        m.list.picked = [a.clone(), b].into();
        cx.notify();
    });
    w.frames(2);
    w.right_click_on(&format!("torrent-row-{a}"));
    w.click_on("menu-MoreMenu");
    assert!(w.here("menu-Announce") && !w.here("menu-UpdateTorrent"));
}

/// A new version of a torrent in the list is told as one in the add dialog, and the button brings it into the dialog of the
/// update. The same files from another tracker are not: that is another swarm, and it is added as ever.
#[gpui_kit::test]
fn the_add_dialog_knows_an_update(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = season(cx, look);
        let hash = w.download("Harbour");
        let file = |tail: &str| Source::File(format!("C:\\t\\Harbour sounds ({tail}).torrent"));
        w.update_model(|m, cx| m.ask_about(Kind::Intake, vec![file("another tracker")], cx));
        w.tick_until("its files are known", |w| w.drawn("g-start") && !w.drawn("g-wait"));
        w.settle();
        w.frames(3);
        assert!(!w.drawn("g-newer"), "{look:?}: the same files");
        w.keys("escape");
        assert!(w.read(|m| m.adding.gate.is_none()));

        w.update_model(|m, cx| m.ask_about(Kind::Intake, vec![file("new version")], cx));
        w.tick_until("the hint", |w| w.drawn("g-newer"));
        assert!(w.drawn("g-start"), "it can be added by itself");
        w.click_at("g-update");
        assert!(w.read(|m| m.adding.gate.is_none()), "{look:?}");
        assert_eq!(w.updating(), Some(UpdateAsk { hash, source: Some(file("new version")) }));
        w.tick_until("the lines are there", |w| w.drawn("ut-stays"));
    }
}
