//! Issue #170: "Rename files", on the season of `--scenario season`.

use futures::executor::block_on;
use gpui_kit::{Modifiers, TestAppContext, px};

use super::{Win, details, open_with};
use crate::{
    api::{Kind, demo::Scenario},
    model::{DetailsTab, PaneTab, StartOptions},
    prefs::{Look, Prefs},
    views::list::{actions::RenameTorrentFiles, menu::RowAct},
};

const SHOW: &str = "Keeper of the North Spit";

fn season(cx: &mut TestAppContext, look: Look) -> Win {
    let mut w = open_with(cx, look, Scenario::Season, Prefs::default(), StartOptions::default());
    // Room for all the questions at once; a box tells of a press elsewhere only in the window in front.
    w.cx.simulate_resize(gpui_kit::size(px(1200.), px(1500.)));
    w.cx.update(|window, _| window.activate_window());
    w.frames(2);
    w
}

/// "Rename files" of the season, open.
fn renaming(cx: &mut TestAppContext, look: Look) -> Win {
    let mut w = season(cx, look);
    ask(&mut w, "Keeper");
    w
}

fn ask(w: &mut Win, name: &str) {
    let hash = w.download(name);
    w.update_model(|m, cx| m.ask_rename_files(hash, Vec::new(), cx));
    w.tick_until("the names are read", |w| w.drawn("rf-example"));
}

impl Win {
    fn season_names(&mut self) -> Vec<String> {
        self.files_of(SHOW)
    }

    /// The place of the first file with this in its path.
    fn file(&mut self, part: &str) -> usize {
        let names = self.season_names();
        names.iter().position(|n| n.contains(part)).unwrap_or_else(|| panic!("no {part} in {names:#?}"))
    }

    fn renaming_open(&mut self) -> bool {
        self.read(|m| m.dialogs.rename_files.is_some())
    }

    /// Presses `selector`, brought into sight with the wheel first when it lies in the page.
    fn press_there(&mut self, selector: &str) {
        let area = details::bounds(self, "rf-scroll".into());
        for _ in 0..200 {
            let (Some(area), Some(at)) = (area, details::bounds(self, selector.to_owned())) else { break };
            let foot = ["rf-go", "rf-cancel"].contains(&selector);
            let y = at.center().y;
            if foot || y > area.top() && y < area.bottom() || at.right() < area.left() {
                break;
            }
            self.roll(if y > area.top() { -40. } else { 40. });
        }
        self.click_on(selector);
    }

    /// Turns the wheel over the page.
    fn roll(&mut self, by: f32) {
        let at = details::bounds(self, "rf-scroll".into()).expect("the page").center();
        self.cx.simulate_event(gpui_kit::ScrollEvent {
            position: at,
            delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(by))),
            modifiers: Modifiers::none(),
            touch_phase: gpui_kit::TouchPhase::Moved,
            source: gpui_kit::ScrollSource::Pointer,
        });
        self.frames(2);
    }

    /// Writes `text` into the box `selector` in place of what is there.
    fn write(&mut self, selector: &str, text: &str) {
        self.press_there(selector);
        self.keys("ctrl-a");
        self.type_text(text);
        self.frames(2);
    }

    fn boxed(&mut self, selector: &str) -> String {
        self.press_there(selector);
        let b = self.box_in_focus().unwrap_or_else(|| panic!("no caret in {selector}"));
        b.value(&mut self.cx)
    }

    /// Answers the three questions of the season with what is ready.
    fn answer_all(&mut self) {
        let (finale, first, long) = (self.file("finale"), self.file("episode 12"), self.file("How the keeper"));
        self.press_there(&format!("rf-ready-{finale}"));
        self.press_there(&format!("rf-two-{first}"));
        // Under a shorter kind of name it is not too long.
        if self.here(&format!("rf-cut-{long}")) {
            self.press_there(&format!("rf-cut-{long}"));
        }
    }

    fn toast(&mut self) -> String {
        self.read(|m| m.toaster.toasts.last().map(|t| t.text.clone()).unwrap_or_default())
    }

    fn asks_to_leave(&mut self) -> bool {
        self.read(|m| m.win.confirm.is_some())
    }
}

#[gpui_kit::test]
fn it_opens_from_every_place_that_speaks_of_files(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Tablo);
    let hash = w.download("Keeper");
    // The torrent's menu, in the list and in the tray of its details.
    w.right_click_on(&format!("torrent-row-{hash}"));
    w.click_on("menu-MoreMenu");
    assert!(!w.here("menu-FormerNames"), "there is nothing to put back");
    w.click_on("menu-RenameFiles");
    assert!(w.renaming_open());
    w.press_there("rf-cancel");
    assert!(!w.renaming_open());
    // Two torrents have no season in common.
    let other = w.download("Harbour");
    w.update_model(|m, _| m.list.picked = [hash.clone(), other].into());
    w.right_click_on(&format!("torrent-row-{hash}"));
    w.click_on("menu-MoreMenu");
    assert!(w.here("menu-SaveTorrent") && !w.here("menu-RenameFiles"));
    w.keys("escape");
    w.keys("escape");
    w.update_model(|m, _| m.list.picked.clear());
    // The button on the Files tab, and the menu of a folder.
    details::column(&mut w, DetailsTab::Files, |t| t.name == SHOW);
    w.tick_until("the files", |w| w.drawn("dt-rename-files"));
    w.click_on("dt-rename-files");
    assert!(w.renaming_open());
    w.tick_until("the names are read", |w| w.drawn("rf-rest"));
    w.press_there("rf-cancel");
    w.right_click_on("ft-dname-root.0");
    w.click_on("file-menu-rename-files");
    assert_eq!(w.read(|m| m.dialogs.rename_files.as_ref().unwrap().folder.clone()), ["Season 1"]);
    w.tick_until("the names are read", |w| w.drawn("rf-example"));
    assert!(!w.here("rf-rest"), "the sample lies in no folder");
    w.press_there("rf-cancel");
    // A file has its pencil.
    w.right_click_on("ft-line-0");
    assert!(w.here("file-menu-rename") && !w.here("file-menu-rename-files"));
    w.keys("escape");

    let mut w = season(cx, Look::Classic);
    details::pane(&mut w, PaneTab::Files, |t| t.name == SHOW);
    w.tick_until("the files", |w| w.drawn("dt-rename-files"));
    w.click_on("dt-rename-files");
    assert!(w.renaming_open());
    w.press_there("rf-cancel");
    // The command of the menu bar and of the palette.
    w.cx.dispatch_action(RenameTorrentFiles);
    w.settle();
    assert!(w.renaming_open());
    w.press_there("rf-cancel");
    let offers = |w: &mut Win, many: bool| {
        w.read(|m| {
            let t = m.torrents_of(Kind::Intake).into_iter().find(|t| t.name == SHOW).unwrap().clone();
            let all = crate::views::palette::selection_commands(&t, many, false);
            all.iter().any(|c| c.4 == RowAct::RenameFiles)
        })
    };
    assert!(offers(&mut w, false) && !offers(&mut w, true), "of one torrent only");
}

#[gpui_kit::test]
fn a_corrected_example_changes_the_others(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S01E01 - 2024-03-01 - First fire"));
    w.write("rf-example", "Keeper 1x01 First fire");
    w.answer_all();
    // The next example has a name like it.
    w.press_there("rf-ex-next");
    assert_eq!(w.boxed("rf-example"), "Keeper 1x02 A guest from the mainland");
    w.press_there("rf-ex-back");
    assert_eq!(w.boxed("rf-example"), "Keeper 1x01 First fire");
    // One name does not tell: only this file gets it.
    w.write("rf-example", "The pilot");
    w.press_there("rf-ex-next");
    assert_eq!(w.boxed("rf-example"), "Keeper 1x02 A guest from the mainland");
    w.press_there("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
    let names = w.season_names();
    for name in [
        "Season 1/The pilot.mkv",
        "Season 1/The pilot.ru.srt",
        "Season 1/The pilot.mka",
        "Season 1/Keeper 1x02 A guest from the mainland.mkv",
        "Season 1/Keeper 1x07-08 High water.mkv",
        "Season 1/Keeper 1x40 finale.mkv",
        "Specials/Keeper 0x01 How the lighthouse was built.mkv",
        "sample.mkv",
    ] {
        assert!(names.iter().any(|n| n == name), "{name} is not in {names:#?}");
    }
}

/// "Old name" and "Suggest", and the kinds that are ready.
#[gpui_kit::test]
fn the_example_goes_back_and_forth(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Classic);
    w.press_there("rf-former");
    assert_eq!(w.boxed("rf-example"), "episode 1 - 2024-03-01 - First fire");
    w.press_there("rf-suggest");
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S01E01 - 2024-03-01 - First fire"));
    w.press_there("rf-short");
    assert_eq!(w.boxed("rf-example"), "S01E01 - First fire");
    w.press_there("rf-media");
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S01E01 - 2024-03-01 - First fire"));
}

#[gpui_kit::test]
fn each_question_is_answered_in_its_own_box_or_left(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    let (finale, first, second, long) =
        (w.file("finale"), w.file("episode 12"), w.file("ep 12"), w.file("How the keeper"));
    let card = |at: usize| format!("rf-card-{at}");
    assert!(w.here(&card(finale)) && w.here(&card(first)) && w.here(&card(long)));
    // "Rename" waits for the two that cannot be, not for the one without a number.
    w.press_there("rf-go");
    assert!(w.renaming_open());

    // A number another file has is a question of its own, once it is written to the end.
    let fourth = w.file("episode 4 ");
    w.write(&format!("rf-number-{finale}"), "4");
    assert!(w.here(&card(finale)) && !w.here(&card(fourth)));
    w.keys("enter");
    w.frames(2);
    assert!(w.here(&card(fourth)) && w.here(&format!("rf-again-{finale}")));
    w.press_there(&format!("rf-again-{finale}"));
    assert!(w.here(&card(finale)) && !w.here(&card(fourth)));

    // The question stays while it is being answered, and folds with Enter.
    w.write(&format!("rf-number-{finale}"), "41");
    assert!(w.here(&card(finale)));
    w.keys("enter");
    w.frames(2);
    assert!(!w.here(&card(finale)) && w.here(&format!("rf-again-{finale}")));
    w.press_there(&format!("rf-again-{finale}"));
    assert!(w.here(&card(finale)) && !w.here(&format!("rf-again-{finale}")));

    w.write(&format!("rf-name-{second}"), "Another letter");
    assert!(w.here(&card(first)), "one that is typed into stays");
    w.keys("enter");
    w.frames(2);
    assert!(!w.here(&card(first)));
    w.press_there(&format!("rf-again-{first}"));
    w.press_there(&format!("rf-leave-{second}"));
    assert!(!w.here(&card(first)));

    w.press_there(&format!("rf-leave-{long}"));
    assert!(!w.here(&card(long)));
    w.press_there("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
    let names = w.season_names();
    // Left as they were: the one without a number, the second twelfth, the long one.
    for (at, begins) in [(finale, "Season 1/finale"), (second, "Season 1/ep 12"), (long, "Season 1/episode 23")] {
        assert!(names[at].starts_with(begins), "{}", names[at]);
    }
    assert!(names[first].starts_with(&format!("Season 1/{SHOW} - S01E12")));
}

#[gpui_kit::test]
fn a_name_that_cannot_be_is_asked_about(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Classic);
    w.answer_all();
    let third = w.file("episode 3 ");
    w.press_there("rf-ready");
    w.press_there(&format!("rf-new-{third}"));
    w.write("rf-row-box", "What?");
    // While it is typed the row says why; then it is a question.
    assert!(w.here("rf-row-box") && !w.here(&format!("rf-card-{third}")));
    w.keys("enter");
    w.frames(2);
    assert!(!w.here("rf-row-box") && w.here(&format!("rf-card-{third}")));
    w.press_there("rf-go");
    assert!(w.renaming_open());
    w.press_there(&format!("rf-undo-{third}"));
    assert!(!w.here(&format!("rf-card-{third}")));
    // Esc in the row drops what was typed there and nothing else.
    w.press_there(&format!("rf-new-{third}"));
    w.write("rf-row-box", "Something");
    w.keys("escape");
    w.frames(2);
    assert!(!w.here("rf-row-box") && w.renaming_open() && !w.asks_to_leave());
    w.press_there("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
    assert!(w.season_names()[third].starts_with(&format!("Season 1/{SHOW} - S01E03")));
}

#[gpui_kit::test]
fn folders_that_begin_with_one_number_can_go_on(cx: &mut TestAppContext) {
    let discs = |w: &mut Win| w.files_of("Harbour sounds");
    let mut w = season(cx, Look::Tablo);
    ask(&mut w, "Harbour");
    assert!(w.here("rf-card-4"));
    // From a number of one's own, or on from the last.
    w.write("rf-first-4", "11");
    w.keys("enter");
    w.frames(2);
    assert!(!w.here("rf-card-4"));
    w.press_there("rf-again-4");
    w.press_there("rf-alike");
    assert!(!w.here("rf-card-4"));
    w.press_there("rf-again-4");
    w.press_there("rf-count-on");
    w.press_there("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
    assert_eq!(discs(&mut w)[3..5], ["Disc 1/Harbour sounds - S01E04.mkv", "Disc 2/Harbour sounds - S01E05.mkv"]);
}

#[gpui_kit::test]
fn names_are_put_back_from_the_note_and_from_the_menu(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = renaming(cx, look);
        let before = w.season_names();
        w.answer_all();
        w.press_there("rf-go");
        w.wait(|m| m.dialogs.rename_files.is_none());
        assert_eq!(w.toast(), "Renamed: 52 files", "{look:?}");
        assert!(w.season_names().iter().filter(|n| n.contains(" - S0")).count() == 52);
        let hash = w.download("Keeper");
        let run = w.read(|m| m.toaster.toasts.last().unwrap().action.as_ref().unwrap().run.clone());
        w.update_model(|m, cx| run(m, cx));
        w.wait(|m| m.toaster.toasts.iter().any(|t| t.text == "The former names are back"));
        assert_eq!(w.season_names(), before, "{look:?}");
        assert!(w.read(|m| !m.has_other_names(&hash)));
    }
    // One name changed by the pencil is enough for the menu.
    let mut w = season(cx, Look::Tablo);
    let before = w.season_names();
    let hash = w.download("Keeper");
    let files = w.read(|m| m.backend()).files();
    block_on(files.rename_path(&hash, vec!["sample.mkv".into()], "piece.mkv".into())).unwrap();
    w.right_click_on(&format!("torrent-row-{hash}"));
    w.click_on("menu-MoreMenu");
    w.click_on("menu-FormerNames");
    w.wait(|m| m.toaster.toasts.iter().any(|t| t.text == "The torrent's own names are back"));
    assert_eq!(w.season_names(), before);
    w.right_click_on(&format!("torrent-row-{hash}"));
    w.click_on("menu-MoreMenu");
    assert!(w.here("menu-RenameFiles") && !w.here("menu-FormerNames"));
}

#[gpui_kit::test]
fn the_torrent_may_change_or_go_meanwhile(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    w.answer_all();
    let hash = w.download("Keeper");
    let files = w.read(|m| m.backend()).files();
    block_on(files.rename_path(&hash, vec!["Season 1".into()], "Season 3".into())).unwrap();
    w.press_there("rf-go");
    w.tick_until("the names are made anew", |w| w.drawn("rf-example"));
    assert!(w.renaming_open());
    assert!(w.season_names().iter().any(|n| n.starts_with("Season 3/episode 1 ")), "nothing was renamed");
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S03E01 - 2024-03-01 - First fire"));

    let torrents = w.read(|m| m.backend()).torrents();
    let gone = hash.clone();
    drop(block_on(torrents.remove_many(vec![gone], false)));
    w.wait(|m| m.dialogs.rename_files.is_none());
    assert_eq!(w.toast(), "The torrent whose files you were renaming was removed");
}

/// What the engine refuses stays in the window, with every name as it was typed.
#[gpui_kit::test]
fn a_refusal_is_told_in_the_window(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    w.write("rf-example", "Keeper 1x01 First fire");
    w.answer_all();
    let before = w.season_names();
    crate::api::demo::REFUSE_RENAMES.set(true);
    w.press_there("rf-go");
    w.settle();
    crate::api::demo::REFUSE_RENAMES.set(false);
    assert!(w.renaming_open() && w.season_names() == before);
    assert_eq!(w.boxed("rf-example"), "Keeper 1x01 First fire");
    w.press_there("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
}

#[gpui_kit::test]
fn a_rule_is_written_by_hand(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Classic);
    w.answer_all();
    w.press_there("rf-by-hand");
    assert_eq!(w.boxed("rf-now"), "episode {episode} - {date} - {title}");
    assert_eq!(w.boxed("rf-becomes"), "{show} - S{season:2}E{episode:2} - {rest}");
    w.write("rf-becomes", "{season}x");
    w.press_there("rf-part-episode");
    w.type_text(" {title}");
    w.frames(2);
    assert_eq!(w.boxed("rf-example"), "1x1 First fire");
    w.write("rf-becomes", "{season");
    w.press_there("rf-go");
    assert!(w.renaming_open(), "a mistake stops it");
    w.press_there("rf-back");
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S01E01 - 2024-03-01 - First fire"));
    w.press_there("rf-expression");
    assert_eq!(w.boxed("rf-example"), "episode 1 - 2024-03-01 - First fire", "with one ending");
    w.write("rf-now", r"episode (\d+) - \S+ - (.+)\.mkv");
    w.write("rf-becomes", "{1:3} {2}");
    assert_eq!(w.boxed("rf-example"), "001 First fire");
    // Off again the names are those from before it, and a rule that was written there stands in its boxes.
    w.press_there("rf-expression");
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S01E01 - 2024-03-01 - First fire"));
    w.write("rf-becomes", "{season}x{episode} {title}");
    w.press_there("rf-expression");
    w.press_there("rf-expression");
    assert_eq!((w.boxed("rf-becomes"), w.boxed("rf-example")), ("{season}x{episode} {title}".into(), "1x1 First fire".into()));
}

#[gpui_kit::test]
fn the_keyboard_alone_is_enough(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    let (finale, first, long) = (w.file("finale"), w.file("episode 12"), w.file("How the keeper"));
    // Enter waits as the button does.
    w.keys("enter");
    assert!(w.renaming_open());
    for (answer, at) in [("ready", finale), ("two", first), ("cut", long)] {
        w.tab_to(format!("rf-{answer}-{at}").leak());
        w.press("enter");
        w.frames(2);
        assert!(!w.here(&format!("rf-card-{at}")), "{answer}");
    }
    w.tab_to("rf-example");
    w.keys("ctrl-a");
    w.type_text("Keeper 1x01 First fire");
    // Enter ends the name, the next one renames.
    w.keys("enter");
    w.frames(2);
    assert!(w.renaming_open());
    w.keys("enter");
    w.wait(|m| m.dialogs.rename_files.is_none());
    assert!(w.season_names().contains(&"Season 1/Keeper 1x01 First fire.mkv".to_owned()));
}

#[gpui_kit::test]
fn what_was_typed_is_not_lost_without_a_question(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    let beside = |w: &mut Win| {
        w.cx.simulate_click(gpui_kit::point(px(20.), px(700.)), Modifiers::none());
        w.frames(2);
    };
    beside(&mut w);
    assert!(!w.renaming_open(), "nothing was typed");
    ask(&mut w, "Keeper");
    w.write("rf-example", "Keeper 1x01 First fire");
    for leave in ["beside", "escape", "rename-files-close"] {
        match leave {
            "beside" => beside(&mut w),
            "escape" => w.keys("escape"),
            cross => w.click_on(cross),
        }
        w.frames(2);
        assert!(w.renaming_open() && w.asks_to_leave(), "{leave}");
        w.press_there("confirm-cancel");
        assert!(w.renaming_open() && !w.asks_to_leave(), "{leave}");
    }
    assert_eq!(w.boxed("rf-example"), "Keeper 1x01 First fire");
    beside(&mut w);
    w.press_there("confirm-ok");
    assert!(!w.renaming_open());
    // The next time it begins anew.
    ask(&mut w, "Keeper");
    assert_eq!(w.boxed("rf-example"), format!("{SHOW} - S01E01 - 2024-03-01 - First fire"));
}

/// "Undo" takes back its own rename: not what was there before it, nor what came after.
#[gpui_kit::test]
fn undo_leaves_what_others_have_named(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Tablo);
    let hash = w.download("Keeper");
    let files = w.read(|m| m.backend()).files();
    let name = |w: &mut Win, at: usize, to: &str| {
        let path = w.season_names()[at].split('/').map(str::to_owned).collect();
        block_on(files.rename_path(&hash, path, to.into())).unwrap();
    };
    let (second, third) = (w.file("episode 2 "), w.file("episode 3 "));
    name(&mut w, second, "episode 2 - My own title.mkv");
    block_on(files.rename_path(&hash, vec!["Season 1".into()], "Season 2".into())).unwrap();
    let before = w.season_names();
    let rename = |w: &mut Win| {
        ask(w, "Keeper");
        w.answer_all();
        w.press_there("rf-go");
        w.wait(|m| m.dialogs.rename_files.is_none());
        w.read(|m| m.toaster.toasts.last().unwrap().action.as_ref().unwrap().run.clone())
    };
    let undo = rename(&mut w);
    w.update_model(|m, cx| undo(m, cx));
    w.wait(|m| m.toaster.toasts.iter().any(|t| t.text == "The former names are back"));
    assert_eq!(w.season_names(), before);

    let undo = rename(&mut w);
    name(&mut w, third, "mine.mkv");
    w.update_model(|m, cx| undo(m, cx));
    w.wait(|m| m.toaster.toasts.iter().any(|t| t.text.starts_with("Put back: 51 files. The others")));
    let names = w.season_names();
    assert!((0..names.len()).all(|at| names[at] == if at == third { "Season 2/mine.mkv" } else { before[at].as_str() }));
    // Once more there is nothing of it left.
    w.update_model(|m, cx| undo(m, cx));
    w.wait(|m| m.toaster.toasts.iter().any(|t| t.text.starts_with("Nothing was put back")));
    assert_eq!(w.season_names(), names);
}

/// Only the rows in sight are drawn, however many there are, and the last one can be scrolled to.
#[gpui_kit::test]
fn a_long_table_draws_what_is_in_sight(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    w.cx.simulate_resize(gpui_kit::size(px(1200.), px(640.)));
    w.frames(2);
    let drawn = |w: &mut Win| (0..54).filter(|i| w.here(&format!("rf-new-{i}"))).count();
    w.press_there("rf-ready");
    assert!(drawn(&mut w) < 30, "{} of 38 rows", drawn(&mut w));
    w.roll(-20_000.);
    w.frames(2);
    let last = w.file("Takes that failed");
    assert!(w.here(&format!("rf-new-{last}")));
}

/// In a low window Tab brings what it comes to into sight.
#[gpui_kit::test]
fn tab_brings_the_questions_into_sight(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Classic);
    w.cx.simulate_resize(gpui_kit::size(px(911.), px(480.)));
    ask(&mut w, "Keeper");
    let finale = w.file("finale");
    let id: &'static str = format!("rf-ready-{finale}").leak();
    w.tab_to(id);
    w.frames(3);
    let area = details::bounds(&mut w, "rf-scroll".into()).unwrap();
    let at = details::bounds(&mut w, id.into()).unwrap();
    assert!(at.top() >= area.top() && at.bottom() <= area.bottom());
}

/// An album: it is said that there are no episodes, nobody asks for numbers, and the first name teaches the others.
#[gpui_kit::test]
fn an_album_is_told_so_and_learns_from_its_first_name(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = season(cx, look);
        ask(&mut w, "Low Tide");
        assert!(w.here("rf-own-rule") && !w.here("rf-questions"), "{look:?}");
        assert_eq!(w.boxed("rf-example"), "01 - Casting off");
        w.press_there("rf-own-rule");
        assert!(w.here("rf-becomes"));
        w.press_there("rf-by-hand");
        w.write("rf-example", "Low Tide - 01 - Casting off");
        assert!(!w.here("rf-own-rule"));
        w.press_there("rf-ex-next");
        assert_eq!(w.boxed("rf-example"), "Low Tide - 02 - Harbour lights");
        w.press_there("rf-go");
        w.wait(|m| m.dialogs.rename_files.is_none());
        assert_eq!(w.toast(), "Renamed: 8 files");
        let names = w.files_of("Low Tide - Night Crossing (2019)");
        assert_eq!(names[7..], ["Low Tide - 08 - Morning, other side.flac", "cover.jpg", "rip.log"]);
    }
}

/// An image of a disc: its name can be corrected, and a kind of name that is chosen afterwards leaves the rest alone.
#[gpui_kit::test]
fn a_file_that_is_no_episode_gets_the_name_typed_for_it(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Classic);
    let hash = w.download("Arch Linux");
    ask(&mut w, "Arch Linux");
    assert!(w.here("rf-own-rule") && w.here("rf-rest"));
    w.press_there("rf-go");
    assert!(w.renaming_open(), "there is nothing to rename");
    w.write("rf-example", "arch");
    w.press_there("rf-short");
    assert_eq!(w.boxed("rf-example"), "arch");
    w.press_there("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
    let rows = block_on(w.read(|m| m.backend()).files().rows(&hash)).unwrap();
    assert!(rows.iter().any(|f| f.path.last().unwrap() == "arch.iso"));
}

/// Opened for one folder that is called otherwise by now, it has nothing to show any more.
#[gpui_kit::test]
fn it_closes_when_its_folder_is_gone(cx: &mut TestAppContext) {
    let mut w = season(cx, Look::Tablo);
    let hash = w.download("Harbour");
    let of = hash.clone();
    w.update_model(|m, cx| m.ask_rename_files(of, vec!["Disc 1".into()], cx));
    w.tick_until("the names are read", |w| w.drawn("rf-example"));
    let files = w.read(|m| m.backend()).files();
    block_on(files.rename_path(&hash, vec!["Disc 1".into()], "Side A".into())).unwrap();
    w.press_there("rf-go");
    w.settle();
    assert!(!w.renaming_open());
    assert_eq!(w.toast(), "The folder whose files you were renaming is gone");
}

/// A name that is too long has a box of several lines. What is pasted there is taken as one, and Enter is no part of it.
#[gpui_kit::test]
fn a_pasted_line_break_is_a_space(cx: &mut TestAppContext) {
    for (text, name) in [("Other\r\nname\n", "Other name.mkv"), ("One line", "One line.mkv")] {
        let mut w = renaming(cx, Look::Tablo);
        let (finale, first, long) = (w.file("finale"), w.file("episode 12"), w.file("How the keeper"));
        w.press_there(&format!("rf-ready-{finale}"));
        w.press_there(&format!("rf-two-{first}"));
        w.press_there(&format!("rf-name-{long}"));
        w.keys("ctrl-a");
        w.clip(text);
        w.keys("ctrl-v");
        w.frames(2);
        w.keys("enter");
        w.frames(2);
        w.press_there("rf-go");
        w.settle();
        assert!(!w.renaming_open(), "{text:?}");
        assert_eq!(w.season_names()[long], format!("Season 1/{name}"));
    }
}

/// Closed while it asks for the names, it says all the same that nothing came of it.
#[gpui_kit::test]
fn what_was_not_renamed_is_told_after_it_was_closed(cx: &mut TestAppContext) {
    let mut w = renaming(cx, Look::Tablo);
    w.answer_all();
    let hash = w.download("Keeper");
    let files = w.read(|m| m.backend()).files();
    block_on(files.rename_path(&hash, vec!["Season 1".into()], "Season 3".into())).unwrap();
    let before = w.season_names();
    let (answer, later) = futures::channel::oneshot::channel();
    crate::api::demo::ANSWER_LATER.set(Some(later));
    w.press_there("rf-go");
    w.press_there("rf-cancel");
    assert!(!w.renaming_open());
    answer.send(()).unwrap();
    w.settle();
    assert_eq!(w.toast(), "The files were not renamed: their names had changed meanwhile");
    assert_eq!(w.season_names(), before);
}
