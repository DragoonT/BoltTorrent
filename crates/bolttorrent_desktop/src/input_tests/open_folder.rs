//! "Open folder": what the file manager is asked for, and what is said when it is not there. Nothing is opened: the
//! demo writes down what it was asked (`demo::REVEALED`).

use gpui_kit::{AppContext as _, TestAppContext};

use super::{Win, open};
use crate::{
    api::{
        Torrent,
        demo::{FOLDERS_GONE, REVEALED},
    },
    prefs::Look,
    views::list::{actions, menu::RowAct},
};

fn first(w: &mut Win, fits: impl Fn(&Torrent) -> bool) -> Torrent {
    w.read(|m| m.snap.as_ref().unwrap().torrents.iter().find(|t| fits(t)).cloned()).expect("the demo has one")
}

fn open_folder(w: &mut Win, t: &Torrent) -> Vec<String> {
    REVEALED.take();
    let (model, hash) = (w.model.clone(), t.info_hash.clone());
    w.cx.update(|_, cx| {
        let view = cx.new(|_| ());
        view.update(cx, |_: &mut (), cx| actions::run(&model, RowAct::OpenFolder, Some(&hash), cx));
    });
    w.frames(3);
    REVEALED.take()
}

fn said(w: &mut Win) -> Vec<String> {
    w.read(|m| m.toaster.toasts.iter().map(|t| t.text.to_string()).collect())
}

/// Issue #162: the folder above opens in the place of one that is gone, and it is said.
#[gpui_kit::test]
fn a_folder_that_is_gone_is_told_of(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let whole = first(&mut w, |t| t.finished && t.direct.is_none());
        let before = said(&mut w).len();
        // The torrent is named, so the one file of a single one can be selected (issue #163).
        assert_eq!(open_folder(&mut w, &whole), [format!("{} {}", whole.info_hash, whole.folder)]);
        assert_eq!(said(&mut w).len(), before, "{look:?}: it is there, there is nothing to say");
        FOLDERS_GONE.set(true);
        open_folder(&mut w, &whole);
        let told = said(&mut w);
        assert!(told.iter().any(|t| t.contains(&whole.folder)), "{look:?}: {told:?}");
        // A download that has made nothing yet is in no trouble.
        let new = first(&mut w, |t| !t.finished && t.progress_bytes == 0);
        open_folder(&mut w, &new);
        let told = said(&mut w);
        assert!(told.iter().any(|t| t.contains("not made its folder") || t.contains("ещё не создала")), "{look:?}: {told:?}");
        FOLDERS_GONE.set(false);
    }
}
