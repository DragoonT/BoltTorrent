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

/// A link nobody answers.
fn dead_link() -> Source {
    Source::Magnet(format!("magnet:?xt=urn:btih:{}&dn=nobody", "1".repeat(40)))
}

/// After a link nobody answers there is a way on: it goes back into its box to be put right. A
/// file that is no torrent is changed for another.
#[gpui_kit::test]
fn a_dead_link_is_corrected(cx: &mut TestAppContext) {
    let dir = Temp::new("dead");
    let mut w = open(cx, Look::Tablo);
    w.add_dialog(Kind::Intake, dead_link(), "g-error");
    // The folder and the options stay where they are.
    assert!(w.drawn("g-folder") && w.drawn("g-more"));
    w.click_at("g-edit-link");
    w.frames(2);
    let link = w.box_in_focus().expect("the caret is in the link's box");
    assert_eq!(link.value(&mut w.cx), dead_link().key());
    w.keys("ctrl-a");
    w.type_text(&dead_link().key().replace("nobody", "Good"));
    w.keys("enter");
    w.tick_until("the files are found", |w| w.drawn("g-file-0"));
    w.keys("enter");
    w.wait(|m| m.gate.is_none());

    let broken = dir.0.join("page.torrent");
    std::fs::write(&broken, "<html>404</html>").unwrap();
    w.add_dialog(Kind::Intake, Source::File(broken.display().to_string()), "g-error");
    assert!(w.drawn("g-other-file") && !w.drawn("g-edit-link"));
}

/// How much is missing follows the ticks, and holds nothing back: room can be made later. A drive
/// that is away or a folder nothing can be written to does hold the start.
#[gpui_kit::test]
fn the_folder_says_whether_the_ticked_files_fit(cx: &mut TestAppContext) {
    const GB: u64 = 1 << 30;
    let dir = Temp::new("room");
    let source = dir.torrent("Big", &[("one.mkv", 30 * GB), ("two.mkv", 20 * GB)]);
    let mut w = open(cx, Look::Tablo);
    let start_in = |w: &mut Win, folder: &str| {
        let folder = folder.to_owned();
        w.update_model(|m, cx| {
            m.open_gate(None, cx);
            m.gate_folder = Some(folder);
        });
        w.frames(2);
        w.add_dialog(Kind::Intake, source.clone(), "g-file-0");
    };
    // The demo's C: has 38 GB free.
    start_in(&mut w, "C:\\Users\\you\\Films");
    assert!(w.drawn("g-short"), "50 GB do not fit");
    w.click_on("g-file-1");
    assert!(!w.drawn("g-short"), "30 GB do");
    w.click_on("g-file-1");
    assert!(w.drawn("g-short"));

    for refuses in ["X:\\Films", "C:\\Program Files\\Films"] {
        start_in(&mut w, refuses);
        w.click_at("g-start");
        w.keys("enter");
        w.frames(3);
        assert!(w.read(|m| m.gate.is_some()), "{refuses}: nothing starts there");
    }
    start_in(&mut w, "C:\\Users\\you\\Films");
    w.click_at("g-start");
    w.wait(|m| m.gate.is_none());
    assert!(w.has("Big"));
}
