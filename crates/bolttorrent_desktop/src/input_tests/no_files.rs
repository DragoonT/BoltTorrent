//! Issue #104: a torrent added paused with no file chosen, from the add dialog to its Files tab. Issue #178: all
//! files of one in the list are left out there.

use gpui_kit::{TestAppContext, px};

use super::{Win, add_names::Temp, delete_files::files_of, open};
use crate::{
    api::{Kind, StateName, Torrent},
    model::{DetailsTab, PaneTab, ToastAction},
    prefs::Look,
    stops::Stop,
    views::list::{actions, menu::RowAct},
};

impl Win {
    fn on_files_tab(&mut self, look: Look) -> bool {
        self.read(|m| match look {
            Look::Tablo => m.panes.panel_tab == DetailsTab::Files,
            Look::Classic => m.panes.pane_tab == PaneTab::Files,
        })
    }

    fn row_act(&mut self, act: RowAct, hash: &str) {
        let (model, hash) = (self.model.clone(), hash.to_owned());
        self.cx.update(|_, cx| {
            let view = gpui_kit::AppContext::new(cx, |_| ());
            view.update(cx, |_: &mut (), cx| actions::run(&model, act, Some(&hash), cx));
        });
        self.settle();
    }
}

/// Without a file ticked the button adds it paused and says so, also while "Start now" is ticked, which stays as it
/// is (issue #197). What stands in the list then says so; a start of it leads to its files, and with one chosen it starts.
#[gpui_kit::test]
fn a_paused_torrent_is_added_without_files(cx: &mut TestAppContext) {
    let dir = Temp::new("no-files");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        // «Download», «Add paused» and «Download» again: told apart by how wide the button is.
        let button = |w: &mut Win| w.cx.debug_bounds("g-start").expect("the button").size.width;
        let download = button(&mut w);
        w.click_at("g-none");
        w.frames(2);
        assert!(button(&mut w) > download, "{look:?}: it says that it stands");
        w.click_at("g-all");
        w.frames(2);
        assert_eq!(button(&mut w), download, "{look:?}: with files it starts at once, as chosen");
        w.click_at("g-none");
        w.click_at("g-start");
        w.wait(|m| m.adding.gate.is_none());
        let hash = w.read(|m| m.list.selected.get(Kind::Intake).clone()).expect("the added one");
        let stands = |w: &mut Win| {
            let t = w.read(|m| m.torrent(&hash).unwrap().clone());
            assert_eq!((t.state, Stop::of(&t), t.finished), (StateName::Paused, Some(Stop::NoFiles), false));
        };
        stands(&mut w);

        w.row_act(RowAct::Resume, &hash);
        w.wait(|m| m.toaster.toasts.iter().any(|t| t.action.is_some()));
        stands(&mut w);
        assert!(!w.on_files_tab(look));
        let said: (String, ToastAction) =
            w.read(|m| m.toaster.toasts.iter().find_map(|t| Some((t.text.clone(), t.action.clone()?)))).unwrap();
        assert!(said.0.contains("no files are chosen"), "{}", said.0);
        w.update_model(|m, cx| (said.1.run)(m, cx));
        assert!(w.on_files_tab(look), "{look:?}");

        let files = w.read(|m| m.backend()).files();
        futures::executor::block_on(files.set_files(&hash, vec![1])).unwrap();
        w.row_act(RowAct::Resume, &hash);
        w.wait(|m| m.torrent(&hash).is_some_and(|t| t.state != StateName::Paused && !t.no_files));
    }
}

/// In a list of several, the line of one without files says whether it goes with the press.
#[gpui_kit::test]
fn a_line_without_files_says_what_becomes_of_it(cx: &mut TestAppContext) {
    let dir = Temp::new("no-files-list");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let had = w.read(|m| m.snap.as_ref().unwrap().torrents.len());
        let both = vec![dir.film(), dir.torrent("Other.2026", &[("a.mkv", 7), ("b.mkv", 9)])];
        w.cx.simulate_resize(gpui_kit::size(px(1200.), px(1100.)));
        w.update_model(|m, cx| m.receive_as(Kind::Intake, both, cx));
        w.tick_until("both are read", |w| w.here("g-one-open-0") && w.here("g-one-open-1"));
        w.click_on("g-one-open-0");
        w.click_at("g-none");
        w.keys("escape");
        w.frames(2);
        assert!(w.drawn("g-one-said-0: no files, to be chosen later"), "{look:?}");
        w.click_on("g-one-said-0: no files, to be chosen later");
        w.frames(2);
        assert!(w.drawn("g-one-said-0: no files ticked"), "{look:?}: it stays out");
        w.click_on("g-one-said-0: no files ticked");
        w.frames(2);
        assert!(w.drawn("g-one-said-0: no files, to be chosen later"), "{look:?}");
        w.click_at("g-start");
        w.wait(|m| m.adding.gate.is_none());
        let empty = w.read(|m| {
            let all = &m.snap.as_ref().unwrap().torrents;
            let stand = |t: &&Torrent| t.no_files && t.state == StateName::Paused;
            (all.len(), all.iter().filter(stand).count())
        });
        assert_eq!(empty, (had + 2, 1), "{look:?}: the other one starts");
    }
}

/// The bar says what becomes of it, Apply does it, and with files ticked again the torrent goes on as it did.
#[gpui_kit::test]
fn all_files_are_left_out_on_the_files_tab(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        for whole in [false, true] {
            let mut w = open(cx, look);
            let several: Vec<String> = w.read(|m| {
                let runs = |t: &&Torrent| {
                    let state = if whole { StateName::Seeding } else { StateName::Downloading };
                    t.kind == Kind::Intake && t.state == state && t.finished == whole && !t.no_files
                };
                m.snap.as_ref().unwrap().torrents.iter().filter(runs).map(|t| t.info_hash.clone()).collect()
            });
            let files = w.read(|m| m.backend());
            let rows = |hash: &str| futures::executor::block_on(files.files().rows(hash)).unwrap();
            let hash = several.into_iter().find(|h| rows(h).len() > 1 && rows(h).iter().all(|f| f.included));
            let hash = hash.expect("a torrent of several files");
            files_of(&mut w, look, |t| t.info_hash == hash);
            let was = w.read(|m| m.torrent(&hash).unwrap().clone());
            w.click_at("ft-all");
            w.frames(2);
            w.click_at("dt-apply");
            w.wait(|m| m.torrent(&hash).is_some_and(|t| t.no_files));
            let t = w.read(|m| m.torrent(&hash).unwrap().clone());
            assert_eq!((t.state, Stop::of(&t), t.finished), (StateName::Paused, Some(Stop::NoFiles), false));
            w.tick_until("the bar goes", |w| !w.drawn("dt-apply"));

            w.click_at("ft-all");
            w.frames(2);
            w.click_at("dt-apply");
            w.wait(|m| m.torrent(&hash).is_some_and(|t| !t.no_files));
            let t = w.read(|m| m.torrent(&hash).unwrap().clone());
            assert_eq!((t.state, t.finished, t.finished_unix), (was.state, whole, was.finished_unix), "{look:?}");
        }
    }
}

/// Ticks made while the last ones are being applied wait for an Apply of their own.
#[gpui_kit::test]
fn ticks_made_while_others_are_applied_stay(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let hash = files_of(&mut w, look, |t| t.name.starts_with("Sintel"));
        // All or none of them.
        w.click_at("ft-all");
        w.frames(2);
        let (answer, later) = futures::channel::oneshot::channel();
        crate::api::demo::ANSWER_LATER.set(Some(later));
        w.click_at("dt-apply");
        let first = w.read(|m| m.torrent(&hash).unwrap().no_files);
        w.click_at("ft-all");
        answer.send(()).unwrap();
        w.settle();
        w.frames(2);
        assert!(w.drawn("dt-apply"), "{look:?}");
        w.click_at("dt-apply");
        w.wait(|m| m.torrent(&hash).is_some_and(|t| t.no_files != first));
        w.tick_until("the bar goes", |w| !w.drawn("dt-apply"));
    }
}
