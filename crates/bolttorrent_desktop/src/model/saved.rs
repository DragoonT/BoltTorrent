//! What the window keeps in its window.json by itself.

use super::*;

impl AppModel {
    pub(super) fn save_prefs(&mut self, cx: &mut Context<Self>) {
        if self.is_demo() {
            return;
        }
        let saved = self.prefs.save_to(self.prefs_path.as_deref());
        self.prefs_saved(saved, cx);
    }

    /// Says that the window's own settings (the look, the theme, the layout) were not saved:
    /// once, until they are saved again.
    pub fn prefs_saved(&mut self, saved: anyhow::Result<()>, cx: &mut Context<Self>) {
        let told = std::mem::replace(&mut self.prefs_unsaved, saved.is_err());
        if let Err(e) = saved
            && !told
        {
            self.failed(
                L(
                    "Couldn't save the window's settings",
                    "Не удалось сохранить настройки окна",
                ),
                &e,
                cx,
            );
        }
    }

    /// The main window's place, for the next start (`sys::place_main`); not in the demo.
    pub fn save_main_place(&self) {
        if self.is_demo() {
            return;
        }
        if let (Some(path), Some(place)) = (&self.prefs_path, &self.prefs.main)
            && let Err(e) = place.save_to(path)
        {
            eprintln!("Could not save the window's place: {e:#}");
        }
    }

    /// The troubles the user hid, for the next start; not in the demo.
    pub(crate) fn write_hidden_fixes(&self) -> anyhow::Result<()> {
        match &self.prefs_path {
            Some(path) if !self.is_demo() => {
                crate::prefs::save_hidden_fixes(path, &self.prefs.hidden_fixes)
            }
            _ => Ok(()),
        }
    }

    /// Whether the window is locked, for the next start; not in the demo.
    pub fn save_locked(&mut self, locked: bool) {
        self.prefs.locked = locked;
        if self.is_demo() {
            return;
        }
        if let Some(path) = &self.prefs_path
            && let Err(e) = crate::prefs::save_locked(path, locked)
        {
            eprintln!("Could not save the window's lock: {e:#}");
        }
    }

    /// Keeps the open tab and the selected torrent for the next start, once the clicks (or a
    /// held arrow key) rest for a moment. Runs at every change of the model: cheap when
    /// neither moved.
    pub(super) fn note_open(&mut self, cx: &mut Context<Self>) {
        // Before the first snapshot the selection is not restored yet.
        if self.start.is_some() {
            return;
        }
        let torrent = self.selected.get(self.mode);
        if self.remembered.is_some() && self.remembered != *torrent {
            self.remembered = None;
        }
        if self.prefs.last.tab == Some(self.mode) && self.prefs.last.torrent == *torrent {
            return;
        }
        self.prefs.last = LastOpen {
            tab: Some(self.mode),
            torrent: torrent.clone(),
        };
        if self.prefs_path.is_none() {
            return;
        }
        self.last_save = Some(
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                cx.background_executor()
                    .timer(Duration::from_millis(400))
                    .await;
                let _ = this.update(cx, |m, _| {
                    m.last_save = None;
                    m.save_last_open();
                });
            }),
        );
    }

    /// The window's own window.json, where it has one.
    pub(crate) fn prefs_path(&self) -> Option<PathBuf> {
        self.prefs_path.clone()
    }

    /// A window.json of a test's own, for what the window saves by itself.
    #[cfg(test)]
    pub fn keep_prefs_in(&mut self, path: PathBuf) {
        self.prefs_path = Some(path);
    }

    pub(super) fn save_last_open(&self) {
        if let Some(path) = &self.prefs_path
            && let Err(e) = self.prefs.last.save_to(path)
        {
            eprintln!("Could not save the open tab: {e:#}");
        }
    }

    /// Selects the torrent that was selected at the last exit, if the open list still has it;
    /// else the choice of a first start stays.
    pub(super) fn restore_selected(&mut self) {
        let Some(hash) = self.prefs.last.torrent.clone() else {
            return;
        };
        let here = self
            .kind_of(&hash)
            .is_some_and(|k| self.merged() || k == self.mode);
        if here {
            self.set_selected(Some(hash.clone()));
            self.remembered = Some(hash);
        }
    }

    pub fn save_mini_prefs(&self) {
        if let Some(path) = &self.prefs_path
            && let Err(e) = self.prefs.mini.save_to(path)
        {
            eprintln!("Could not save the mini window's settings: {e:#}");
        }
    }

    /// Some of window.json could not be read at this start; `copy` is the file as it was.
    pub(super) fn tell_damaged(&mut self, copy: String, cx: &mut Context<Self>) {
        let text = L(
            "Some saved settings could not be read and are back to their defaults. The file as it was is kept.",
            "Часть сохранённых настроек не прочиталась: вместо них стандартные. Прежний файл сохранён",
        );
        let show = ToastAction {
            label: L("Show", "Показать").to_owned(),
            run: Rc::new(move |m: &mut AppModel, cx: &mut Context<AppModel>| {
                let call = m.backend.reveal(&copy);
                let what = L("Couldn't open the folder", "Не удалось открыть папку");
                m.act(what, call, cx).detach();
            }),
        };
        self.toast(text, ToastTone::Error, None, Some(show), cx);
    }

    /// The settings of a file were brought in: the window's own part of them is read from
    /// window.json again. What is of this window alone (its place, the open torrent, the lock, what
    /// was cleared or hidden) stays.
    pub fn settings_imported(&mut self, cx: &mut Context<Self>) {
        self.imported += 1;
        if !self.is_demo() {
            // A change of the layout still waiting for its save is older than what came.
            self.layout_save = None;
            match Prefs::read(self.prefs_path.as_deref()) {
                Ok(came) => self.take_prefs(came, cx),
                Err(e) => eprintln!("Could not read the window's settings again: {e:#}"),
            }
        }
        // The button of «Remote qBittorrent», when its first server came.
        self.remote_saved = !self.backend.remote().servers().0.is_empty();
        self.refresh_app_settings(cx);
        cx.notify();
    }

    pub(crate) fn take_prefs(&mut self, came: Prefs, cx: &mut Context<Self>) {
        let was = self.merged();
        let now = std::mem::take(&mut self.prefs);
        let mut layout = came.layout;
        // Which panels stand in windows of their own, and where.
        layout.windows = now.layout.windows;
        let (lang, look) = (came.lang, came.look.or(now.look));
        self.prefs = Prefs {
            layout,
            look,
            mini: now.mini,
            main: now.main,
            air_worked: now.air_worked,
            qb_declined: now.qb_declined,
            last: now.last,
            last_download: now.last_download.filter(|_| came.remember_download_folder != Some(false)),
            recent_folders: match came.remember_download_folder {
                Some(false) => Vec::new(),
                _ => now.recent_folders,
            },
            create_for_tracker: came.create_for_tracker.or(now.create_for_tracker),
            locked: now.locked,
            hidden_fixes: now.hidden_fixes,
            journal_cleared: now.journal_cleared,
            ..came
        };
        self.view = self.prefs.layout.tablo.view;
        self.pane_tab = self.prefs.layout.classic.pane_tab;
        self.settle_mode();
        self.relist(was);
        self.load_trends(cx);
        self.set_lang(lang, cx);
        if let Some(look) = look {
            self.set_look(look, cx);
        }
    }
}
