//! Issue #104: a torrent added paused with no file chosen, from the add dialog to its Files tab.

use gpui_kit::TestAppContext;

use super::{Win, add_names::Temp, open};
use crate::{
    api::{Kind, StateName},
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

/// The button waits for a tick while the torrent is to start, and not when it is added paused. What stands in
/// the list then says so; a start of it leads to its files, and with one chosen it starts.
#[gpui_kit::test]
fn a_paused_torrent_is_added_without_files(cx: &mut TestAppContext) {
    let dir = Temp::new("no-files");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        w.click_at("g-none");
        w.click_at("g-start");
        assert!(w.read(|m| m.adding.gate.is_some()), "{look:?}: it is to start, and has nothing to fetch");
        w.click_at("g-more");
        w.frames(3);
        w.click_at("g-start-now");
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
