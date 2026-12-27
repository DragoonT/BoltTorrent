//! Issue #112: the order of the pieces, chosen in the add dialog and by default in Settings.

use gpui_kit::{TestAppContext, px};

use super::{Win, add_names::Temp, open};
use crate::{
    api::{AddingSettings, Kind},
    prefs::Look,
};

impl Win {
    fn piece_order_by_default(&mut self, sequential: bool, first_last_pieces: bool) {
        let call = self.read(|m| {
            let now = m.snap.as_ref().unwrap().settings.adding.clone();
            m.backend().settings().set_adding(AddingSettings { sequential, first_last_pieces, ..now })
        });
        futures::executor::block_on(call).unwrap();
        self.wait(|m| {
            let a = &m.snap.as_ref().unwrap().settings.adding;
            (a.sequential, a.first_last_pieces) == (sequential, first_last_pieces)
        });
    }

    fn orders(&mut self, names: &[&str]) -> Vec<(bool, bool)> {
        self.read(|m| {
            let all = &m.snap.as_ref().unwrap().torrents;
            let one = |n: &&str| all.iter().rfind(|t| t.name == **n).expect("it was added");
            names.iter().map(one).map(|t| (t.sequential, t.first_last_pieces)).collect()
        })
    }
}

/// The two ticks begin as Settings say, and the torrent gets what they say in the end.
#[gpui_kit::test]
fn the_add_dialog_chooses_the_piece_order(cx: &mut TestAppContext) {
    let dir = Temp::new("piece-order");
    for look in [Look::Tablo, Look::Classic] {
        for (default, press, end) in [
            ((false, false), None, (false, false)),
            ((false, false), Some("g-order"), (true, false)),
            ((true, true), None, (true, true)),
            ((true, true), Some("g-ends"), (true, false)),
        ] {
            let mut w = open(cx, look);
            w.piece_order_by_default(default.0, default.1);
            let before = w.read(|m| m.snap.as_ref().unwrap().torrents.len());
            w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
            w.click_at("g-more");
            w.frames(3);
            if let Some(tick) = press {
                w.click_at(tick);
            }
            w.click_at("g-start");
            w.wait(|m| m.adding.gate.is_none() && m.snap.as_ref().unwrap().torrents.len() > before);
            let got = w.read(|m| {
                let hash = m.list.selected.get(Kind::Intake).clone().expect("the added one");
                let t = m.torrent(&hash).unwrap();
                (t.sequential, t.first_last_pieces)
            });
            assert_eq!(got, end, "{look:?}: {default:?}, {press:?}");
        }
    }
}

/// Of several torrents in one dialog, every one gets it.
#[gpui_kit::test]
fn several_torrents_get_the_same_piece_order(cx: &mut TestAppContext) {
    let dir = Temp::new("piece-order-several");
    let mut w = open(cx, Look::Tablo);
    w.cx.simulate_resize(gpui_kit::size(px(1200.), px(1100.)));
    let both = vec![dir.torrent("One.2026", &[("a.mkv", 7)]), dir.torrent("Two.2026", &[("b.mkv", 9)])];
    w.update_model(|m, cx| m.receive_as(Kind::Intake, both, cx));
    w.tick_until("both are read", |w| w.here("g-one-open-0") && w.here("g-one-open-1"));
    w.click_at("g-more");
    w.frames(3);
    w.click_at("g-order");
    w.click_at("g-start");
    w.wait(|m| m.adding.gate.is_none());
    assert_eq!(w.orders(&["One.2026", "Two.2026"]), [(true, false); 2]);
}
