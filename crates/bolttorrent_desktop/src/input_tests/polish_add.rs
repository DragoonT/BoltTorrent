//! The polish of 22 December, theme «add»: every way a torrent gets into the app.

use gpui_kit::TestAppContext;

use super::{Win, add_names::Temp, open};
use crate::{
    api::{Kind, Source},
    prefs::Look,
};

impl Win {
    /// The names of the torrents in the list, as their files have them.
    fn names(&mut self) -> Vec<String> {
        self.read(|m| {
            let all = &m.snap.as_ref().expect("a snapshot").torrents;
            all.iter().map(|t| t.original_name.clone()).collect()
        })
    }

    fn has(&mut self, name: &str) -> bool {
        self.names().iter().any(|n| n == name)
    }
}

/// Opened and Enter: that is the whole way, also after a tick was changed with the mouse. A box
/// keeps its Enter, and who walks with Tab presses what the walk stands on.
#[gpui_kit::test]
fn enter_downloads(cx: &mut TestAppContext) {
    let dir = Temp::new("enter");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        w.keys("enter");
        w.wait(|m| m.gate.is_none());
        assert!(w.has("Film.2026"), "{look:?}");

        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        // The name's box: its Enter is not the dialog's.
        w.click_on("g-ren-1");
        w.keys("enter");
        assert!(w.read(|m| m.gate.is_some()), "{look:?}");
        // The tick has the focus after the click, and Enter does not press it again.
        w.click_on("g-file-2");
        w.keys("enter");
        w.wait(|m| m.gate.is_none());
        let hash = w.read(|m| m.selected.get(Kind::Intake).clone()).expect("the added one");
        let files = futures::executor::block_on(w.read(|m| m.backend()).files(&hash)).unwrap();
        let taken: Vec<u32> = files.iter().filter(|f| f.included).map(|f| f.index).collect();
        assert_eq!(taken, [0, 1], "{look:?}");

        // With Tab: Enter is for the control the walk stands on.
        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        w.keys("tab enter");
        w.frames(2);
        assert!(w.read(|m| m.gate.is_some()) && !w.has("Film.2026"), "{look:?}");
    }
}

/// A key still held since it opened the dialog starts nothing.
#[gpui_kit::test]
fn a_held_enter_starts_nothing(cx: &mut TestAppContext) {
    let dir = Temp::new("held");
    let mut w = open(cx, Look::Tablo);
    w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
    let keystroke = gpui_kit::Keystroke::parse("enter").unwrap();
    w.cx.simulate_event(gpui_kit::KeyDownEvent {
        keystroke,
        is_held: true,
        prefer_character_input: false,
    });
    w.frames(3);
    assert!(w.read(|m| m.gate.is_some()));
}
