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
    w.click_at("g-space");
    assert!(w.read(|m| m.space_open && m.space_disk.as_deref() == Some("C:") && m.gate.is_some()));
    w.update_model(|m, cx| m.close_space(cx));
    w.frames(2);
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

/// «Недавние папки»: a folder chosen by hand comes first in the menu of the card, once; the
/// category's own files the torrent there too; the list can be cleared and brought back, and goes
/// with «Запоминать папку».
#[gpui_kit::test]
fn the_last_folders_are_offered(cx: &mut TestAppContext) {
    let dir = Temp::new("recent");
    let mut w = open(cx, Look::Tablo);
    let recent = |w: &mut Win| w.read(|m| m.prefs.recent_folders.clone());
    let place = |w: &mut Win, name: &str| {
        w.read(|m| {
            let all = &m.snap.as_ref().unwrap().torrents;
            let t = all.iter().find(|t| t.original_name == name).expect("it was added");
            (t.folder.clone(), t.category.clone())
        })
    };
    // The demo's own: two on E:, one on D:, and one on a stick that is not plugged in.
    let before = recent(&mut w);
    assert_eq!(before.len(), 4);
    w.add_dialog(Kind::Intake, dir.torrent("One", &[("a.bin", 5)]), "g-ren-0");
    w.click_at("g-folder");
    for folder in &before {
        assert!(w.here(&format!("fm-{folder}")), "{folder}");
    }
    // The stick's line takes no press.
    w.click_on(&format!("fm-{}", before[3]));
    assert!(w.drawn("g-folders"));
    // Esc closes the menu and leaves the dialog.
    w.keys("escape");
    w.frames(2);
    assert!(w.read(|m| m.gate.is_some()));
    w.click_at("g-folder");
    w.click_on(&format!("fm-{}", before[1]));
    w.click_at("g-start");
    w.wait(|m| m.gate.is_none());
    assert!(place(&mut w, "One").0.starts_with(&before[1]));
    let now = recent(&mut w);
    assert_eq!(now.len(), 4, "once each: {now:?}");
    assert_eq!((&now[0], &now[1]), (&before[1], &before[0]));

    // With the keys, and a category's folder: it is filed there.
    w.add_dialog(Kind::Intake, dir.torrent("Two", &[("b.bin", 5)]), "g-ren-0");
    w.click_at("g-folder");
    w.click_on("fm-D:\\Downloads\\Linux");
    w.click_at("g-start");
    w.wait(|m| m.gate.is_none());
    let (folder, category) = place(&mut w, "Two");
    assert!(folder.starts_with("D:\\Downloads\\Linux"), "{folder}");
    assert_eq!(category.as_deref(), Some("Linux"));
    assert_eq!(recent(&mut w), now, "a category's is no folder chosen by hand");

    w.add_dialog(Kind::Intake, dir.torrent("Three", &[("c.bin", 5)]), "g-ren-0");
    w.click_at("g-folder");
    w.click_at("fm-clear");
    assert!(recent(&mut w).is_empty());
    let undo = w.read(|m| m.toasts.iter().rev().find_map(|t| t.action.clone())).expect("a way back");
    w.update_model(|m, cx| (undo.run)(m, cx));
    assert_eq!(recent(&mut w), now);
    w.click_at("g-folder");
    w.click_at("fm-remember");
    assert!(recent(&mut w).is_empty() && w.read(|m| !m.prefs.remembers_download_folder()));
}

/// A series: the seasons are closed and ticked one by one; what is found shows wherever it lies,
/// and «Все» and «Ничего» are then for what is found.
#[gpui_kit::test]
fn seasons_are_ticked_and_episodes_found(cx: &mut TestAppContext) {
    let dir = Temp::new("series");
    let names: Vec<String> =
        (1..4).flat_map(|s| (1..9).map(move |e| format!("Season {s}/Show.S0{s}E0{e}.mkv"))).collect();
    let files: Vec<(&str, u64)> = names.iter().map(|n| (n.as_str(), 5)).collect();
    let mut w = open(cx, Look::Classic);
    w.add_dialog(Kind::Intake, dir.torrent("Show", &files), "g-dir-Season 1");
    assert!(!w.here("g-file-0"), "closed");
    w.click_on("g-dir-Season 1");
    w.click_at("g-find");
    w.type_text("e03");
    assert!(w.here("g-file-2") && w.here("g-file-10") && !w.here("g-file-3"));
    w.click_at("g-none");
    let mask = w.find(&["part of a name, *.mkv or /regex/", "часть имени, *.mkv или /regex/"]);
    w.click(&mask);
    w.type_text("+");
    w.frames(2);
    assert!(w.drawn("g-found-none"));
    w.click_at("g-find");
    w.frames(2);
    assert!(w.here("g-dir-Season 3") && !w.here("g-file-2"), "closed again");
    w.click_at("g-start");
    w.wait(|m| m.gate.is_none());
    let hash = w.read(|m| m.selected.get(Kind::Intake).clone()).expect("the added one");
    let files = futures::executor::block_on(w.read(|m| m.backend()).files(&hash)).unwrap();
    let taken = files.iter().filter(|f| f.included).count();
    assert_eq!(taken, 14, "two seasons without their third episodes");
}

/// One that is in the list already: said with how far along it is, and the button leads to it.
/// Its trackers can be given to the one that is there, and are asked for only when they are new.
#[gpui_kit::test]
fn a_torrent_of_the_list_is_shown_there(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let hash = w.download("Arch");
        let name = w.read(|m| m.torrent(&hash).unwrap().original_name.clone());
        w.update_model(|m, cx| m.select(None, cx));
        let magnet = |tr: &str| {
            let name = name.replace(' ', "+");
            Source::Magnet(format!("magnet:?xt=urn:btih:{}&dn={name}{tr}", "3".repeat(40)))
        };
        let count = w.names().len();
        w.add_dialog(Kind::Intake, magnet(""), "g-twin");
        assert!(!w.drawn("g-folder") && !w.drawn("g-dir-root"), "{look:?}: nothing to choose");
        w.click_at("g-trackers");
        w.wait(|m| m.gate.is_none());
        assert_eq!(w.names().len(), count, "{look:?}");
        assert!(w.read(|m| m.toasts.iter().any(|t| t.action.is_some())), "{look:?}");
        // The demo's one is known now: only the way to it is left, and Enter takes it.
        w.add_dialog(Kind::Intake, magnet("&dn=x"), "g-twin");
        assert!(!w.drawn("g-trackers"), "{look:?}");
        w.keys("enter");
        w.wait(|m| m.gate.is_none());
        assert_eq!(w.read(|m| m.selected.get(Kind::Intake).clone()), Some(hash), "{look:?}");
    }
}
