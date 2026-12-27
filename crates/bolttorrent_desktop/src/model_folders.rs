//! «Недавние папки»: where downloads were last sent to by hand, for the folder menu of the add
//! dialog (`views::dialogs::gate::folder`). Kept in window.json while «Запоминать папку» is on.
//! Beside them, the folders the downloads of the list were saved to (`folders_in_use`).

use std::collections::HashMap;

use gpui_kit::Context;

use crate::{
    api::{Kind, Torrent},
    i18n::L,
    model::{AppModel, ToastAction, ToastTone},
    views::classic::groups::place,
};

/// No more than this many are kept.
pub const RECENT: usize = 10;

/// Two ways to write one folder: the case of the letters and a separator at the end say nothing
/// where the disk does not mind them.
pub fn same_folder(a: &str, b: &str) -> bool {
    plain(a) == plain(b)
}

/// The one way of all to write a folder, to compare it by.
fn plain(s: &str) -> String {
    let s = s.trim();
    let s = if cfg!(windows) { s.replace('/', "\\") } else { s.to_owned() };
    let cut = s.trim_end_matches(std::path::MAIN_SEPARATOR);
    // The root of a disk keeps its own: "E:" is another place than "E:\".
    let s = if cut.is_empty() || cut.ends_with(':') { &s } else { cut };
    if cfg!(any(windows, target_os = "macos")) { s.to_lowercase() } else { s.to_owned() }
}

/// The folders the downloads of the list were saved to, the most used first, without those of
/// `but`. It goes through the whole list: ask once, not at every drawing.
pub fn folders_in_use<'a>(torrents: &[Torrent], but: impl Iterator<Item = &'a str>) -> Vec<String> {
    most_used(torrents.iter().filter_map(|t| Some((saved_to(t)?, t.added_unix))), but)
}

/// The folder a download was put into, without the one of its own inside it; the one it goes to,
/// while it is in the folder for incomplete downloads. None for files that lie where they were
/// found: Air's, and a download pointed at its folder by hand.
fn saved_to(t: &Torrent) -> Option<&str> {
    if t.kind == Kind::Air || t.folder_by_hand {
        return None;
    }
    match (&t.final_folder, &t.root) {
        (Some(to), _) => Some(to),
        (None, Some(_)) => Some(place(t)),
        (None, None) => Some(&t.folder),
    }
}

/// Each folder once, by how many were put there, then by the last of them. Twice as many as the
/// menu shows at most, for those that turn out to be among the recent ones.
fn most_used<'a, 'b>(
    all: impl Iterator<Item = (&'a str, u64)>,
    but: impl Iterator<Item = &'b str>,
) -> Vec<String> {
    let mut seen: HashMap<String, (usize, u64, &str)> = HashMap::new();
    for (folder, added) in all.filter(|(f, _)| !f.trim().is_empty()) {
        let one = seen.entry(plain(folder)).or_insert((0, 0, folder));
        (one.0, one.1) = (one.0 + 1, one.1.max(added));
    }
    for folder in but {
        seen.remove(&plain(folder));
    }
    let mut list: Vec<_> = seen.into_values().collect();
    list.sort_unstable_by(|a, b| (b.0, b.1, a.2).cmp(&(a.0, a.1, b.2)));
    list.into_iter().take(2 * RECENT).map(|(.., folder)| folder.to_owned()).collect()
}

/// `folder` comes first; it stands in the list once.
pub fn with_folder(list: &[String], folder: &str) -> Vec<String> {
    let others = list.iter().filter(|f| !same_folder(f, folder)).cloned();
    std::iter::once(folder.to_owned()).chain(others).take(RECENT).collect()
}

impl AppModel {
    /// Something was put into `folder`, chosen by hand.
    pub fn note_folder(&mut self, folder: &str, cx: &mut Context<Self>) {
        if self.prefs.remembers_download_folder() && !folder.trim().is_empty() {
            self.set_recent_folders(with_folder(&self.prefs.recent_folders, folder), cx);
        }
    }

    pub fn set_recent_folders(&mut self, list: Vec<String>, cx: &mut Context<Self>) {
        if self.prefs.recent_folders == list {
            return;
        }
        self.keep(|path| crate::prefs::save_recent_folders(path, &list), cx);
        self.prefs.recent_folders = list;
        cx.notify();
    }

    /// Which way «Создать .torrent» opens the next time.
    pub fn set_create_for_tracker(&mut self, on: bool, cx: &mut Context<Self>) {
        self.keep(|path| crate::prefs::save_create_way(path, on), cx);
        self.prefs.create_for_tracker = Some(on);
    }

    /// «Очистить недавние», with the way back in the toast.
    pub fn clear_recent_folders(&mut self, cx: &mut Context<Self>) {
        let before = self.prefs.recent_folders.clone();
        self.set_recent_folders(Vec::new(), cx);
        let undo = ToastAction::new(L("Undo", "Вернуть"), move |m, cx| {
            m.set_recent_folders(before.clone(), cx);
        });
        let text = L("Recent folders cleared", "Недавние папки очищены");
        self.toast(text, ToastTone::Info, None, Some(undo), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_stands_once_and_the_last_comes_first() {
        let all: Vec<String> = (0..12).map(|n| format!("D:\\{n}")).collect();
        let list = all.iter().fold(Vec::new(), |list, f| with_folder(&list, f));
        assert_eq!(list.len(), RECENT);
        assert_eq!((list[0].as_str(), list[9].as_str()), ("D:\\11", "D:\\2"));
        let again = with_folder(&list, "D:\\5");
        assert_eq!((again.len(), again[0].as_str()), (RECENT, "D:\\5"));
        assert!(!same_folder("D:\\Films", "D:\\Films 2"));
    }

    #[test]
    fn the_folder_with_the_most_downloads_comes_first() {
        let all = [("/a", 9), ("/b", 1), ("/c", 5), ("/b/", 2), ("", 9), ("/d", 7), ("/d", 1), ("/d", 1)];
        assert_eq!(most_used(all.into_iter(), ["/c/"].into_iter()), ["/d", "/b", "/a"]);
        // Of two with as many, the one something was put into last.
        assert_eq!(most_used([("/x", 1), ("/y", 2)].into_iter(), std::iter::empty()), ["/y", "/x"]);
        let many: Vec<String> = (0..3000).map(|n| format!("/{n}")).collect();
        let many = many.iter().map(|f| (f.as_str(), 1));
        assert_eq!(most_used(many, std::iter::empty()).len(), 2 * RECENT);
    }

    #[cfg(windows)]
    #[test]
    fn one_folder_written_in_two_ways() {
        assert!(same_folder("E:\\Video\\", "e:/video"));
        assert!(same_folder("E:\\", "e:/") && !same_folder("E:\\", "E:"));
        let list = with_folder(&["e:\\video".to_owned()], "E:\\Video\\");
        assert_eq!(list, ["E:\\Video\\"]);
    }
}
