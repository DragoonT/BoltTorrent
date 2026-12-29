//! "Open folder": what the file manager is asked for, and what is said when it is not there. Nothing is opened: the
//! demo writes down what it was asked (`demo::REVEALED`).

use gpui_kit::{AppContext as _, Modifiers, MouseButton, TestAppContext};

use super::{Win, delete_files::files_of, details::bounds, open};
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

fn right_click(w: &mut Win, selector: &str) {
    let at = bounds(w, selector.to_owned()).expect("the line is drawn").center();
    w.cx.simulate_mouse_move(at, None, Modifiers::none());
    w.cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    w.cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    w.frames(2);
}

/// Issue #189: the menu of a file shows that file, the menu of a folder opens it, several picked have neither; and what
/// is not there is told of.
#[gpui_kit::test]
fn a_file_and_a_folder_of_a_torrent_are_shown(cx: &mut TestAppContext) {
    for look in [Look::Classic, Look::Tablo] {
        let mut w = open(cx, look);
        let hash = files_of(&mut w, look, |t| t.name.starts_with("Freesound"));
        REVEALED.take();
        right_click(&mut w, "ft-dname-root.0.0");
        w.click_at("file-menu-show");
        w.frames(3);
        let shown = REVEALED.take();
        assert!(matches!(&shown[..], [one] if one.contains("CD1") && !one.contains(&hash)), "{look:?}: {shown:?}");
        assert!(!w.drawn("file-menu-show"), "{look:?}: the menu is closed");

        let hash = files_of(&mut w, look, |t| t.name.starts_with("Sintel"));
        right_click(&mut w, "ft-line-1");
        w.click_at("file-menu-show");
        w.frames(3);
        assert_eq!(REVEALED.take(), [format!("{hash} #1")], "{look:?}");
        let before = said(&mut w).len();
        FOLDERS_GONE.set(true);
        right_click(&mut w, "ft-line-1");
        w.click_at("file-menu-show");
        w.frames(3);
        FOLDERS_GONE.set(false);
        let told = said(&mut w);
        assert!(told.len() > before && told.iter().any(|t| t.contains("part 2.mkv")), "{look:?}: {told:?}");

        let ctrl = w.cx.update(|_, cx| Modifiers::secondary_key(cx));
        for file in [1, 2] {
            let line = bounds(&mut w, format!("ft-line-{file}")).unwrap();
            w.cx.simulate_click(gpui_kit::point(line.left() + gpui_kit::px(90.), line.center().y), ctrl);
            w.frames(2);
        }
        right_click(&mut w, "ft-line-2");
        assert!(w.drawn("file-menu-check") && !w.drawn("file-menu-show") && !w.drawn("file-menu-copy"), "{look:?}");
        w.keys("escape");
    }
}
