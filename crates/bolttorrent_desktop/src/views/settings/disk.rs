//! Downloads → «Пока качается» (↓ Intake; qBittorrent: Options → Downloads): the folder for
//! incomplete downloads with moving finished files out of it one by one, the ending of
//! unfinished files and preallocation. Air never downloads, so none of these touch its files.

use std::{path::PathBuf, rc::Rc};

use gpui_kit::{Context, Focusable, Window};

use super::{Key, SettingsView, defaults, help::Term, ui};
use crate::{
    api::{EngineSettings, PartsIn},
    i18n::{L, Lf},
    theme::Palette,
};

/// What the options are now, to save one changed with the others kept.
#[derive(Clone, PartialEq)]
pub(super) struct Disk {
    pub(super) preallocate: bool,
    folder: Option<String>,
    pub(super) ext: bool,
    /// Each finished file leaves the folder for unfinished downloads at once.
    pub(super) one_by_one: bool,
}

impl Disk {
    fn of(s: &EngineSettings) -> Self {
        Disk {
            preallocate: s.preallocate,
            folder: s.incomplete_folder.clone(),
            ext: s.incomplete_ext,
            one_by_one: s.move_completed_files,
        }
    }
}

impl SettingsView {
    /// The disk options as they are now, with some changed («Отменить» puts the ones that
    /// changed back).
    pub(super) fn save_disk(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Disk)) {
        let Some(s) = self.engine(cx) else { return };
        let old = Disk::of(&s);
        let mut new = old.clone();
        edit(&mut new);
        if new != old {
            self.send_disk(old, new, cx);
        }
    }

    pub(super) fn send_disk(&mut self, old: Disk, new: Disk, cx: &mut Context<Self>) {
        let (n, shown) = (new.clone(), new.clone());
        self.change_engine(
            L(
                "Couldn't change the download options",
                "Не удалось сменить настройки загрузки",
            ),
            cx,
            move |s| {
                s.preallocate = shown.preallocate;
                s.incomplete_folder = shown.folder.clone();
                s.incomplete_ext = shown.ext;
                s.move_completed_files = shown.one_by_one;
            },
            move |b| b.settings().set_disk_options(n.preallocate, n.folder, n.ext, n.one_by_one),
            move |this, cx| {
                this.save_disk(cx, move |d| {
                    if new.preallocate != old.preallocate {
                        d.preallocate = old.preallocate;
                    }
                    if new.folder != old.folder {
                        d.folder = old.folder;
                    }
                    if new.ext != old.ext {
                        d.ext = old.ext;
                    }
                    if new.one_by_one != old.one_by_one {
                        d.one_by_one = old.one_by_one;
                    }
                })
            },
        );
    }

    /// The rows of «Пока качается».
    pub(super) fn disk_rows(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        let d = defaults::engine();
        let folder = self.folder_row(
            "set-incomplete",
            L("Folder for unfinished downloads", "Папка для недокачанного"),
            s.incomplete_folder.clone(),
            L(
                "Files stay here while they download; a finished one moves to its folder.",
                "Пока файл качается, он лежит здесь; готовый переезжает в\u{a0}папку загрузок",
            ),
            Some(L(
                "Off: a download is written straight into its folder.",
                "Выключено: загрузка пишется сразу в\u{a0}свою папку",
            )),
            Rc::new(|this, f, cx| this.save_disk(cx, move |d| d.folder = f)),
            p,
            cx,
        );
        let one_default = d.move_completed_files;
        let one_by_one = ui::switch_row(
            "set-move-completed-files",
            s.move_completed_files,
            L(
                "Move finished files to their folder one by one",
                "Переносить готовые файлы в\u{a0}папку загрузки по\u{a0}одному",
            ),
            p,
            window,
            cx,
        )
        .hint(L(
            "Each file moves from the folder for unfinished downloads as soon as it's complete and checked; the rest keeps downloading there.",
            "Каждый файл переезжает из папки для недокачанного, как только он скачан и проверен, а остальное докачивается там",
        ))
        .flips(s.move_completed_files, one_default, cx, |this, cx, to| this.save_disk(cx, |d| to(&mut d.one_by_one)));
        let (parts, parts_folder) = self.parts_rows(s, p, cx);
        let ext_default = d.incomplete_ext;
        let ext = ui::switch_row(
            "set-incomplete-ext",
            s.incomplete_ext,
            L("An ending on unfinished files", "Окончание у\u{a0}недокачанных файлов"),
            p,
            window,
            cx,
        )
        .hint(Lf!(
            "Until it's complete a file is named “name{incomplete_suffix}”, so nothing opens it by mistake.",
            "Пока файл не докачан, он называется «имя{incomplete_suffix}», и его не откроют по ошибке",
            incomplete_suffix = s.incomplete_suffix,
        ))
        .help(Term::QbExt)
        .flips(s.incomplete_ext, ext_default, cx, |this, cx, to| this.save_disk(cx, |d| to(&mut d.ext)));
        let suffix = self.suffix_row(s, p, window, cx);
        let pre_default = d.preallocate;
        let prealloc = ui::switch_row(
            "set-preallocate",
            s.preallocate,
            L("Reserve disk space for whole files", "Сразу занимать место под файлы целиком"),
            p,
            window,
            cx,
        )
        .hint(L(
            "Each file you download takes its full size on the disk at once, so the disk can't run out halfway. Skipped files take nothing.",
            "Каждый файл сразу занимает на диске весь свой размер, и место не кончится на середине. Пропущенные файлы места не занимают",
        ))
        .help(Term::Prealloc)
        .flips(s.preallocate, pre_default, cx, |this, cx, to| this.save_disk(cx, |d| to(&mut d.preallocate)));
        let mut rows = vec![folder, one_by_one, ext, suffix, parts];
        rows.extend(parts_folder);
        rows.push(prealloc);
        rows
    }

    /// Where the parts of files that are not chosen go (issues #55, #180), and under it the folder when they have
    /// one of their own.
    fn parts_rows(&mut self, s: &EngineSettings, p: &Palette, cx: &mut Context<Self>) -> (ui::Row, Option<ui::Row>) {
        #[derive(Clone, Copy, PartialEq)]
        enum Place {
            Beside,
            Folder,
            Among,
        }
        let place = s.parts_in.clone().unwrap_or_default();
        let (now, hint) = match &place {
            PartsIn::Beside => (Place::Beside, L(
                "Where a file you chose meets one you didn't, both are downloaded a little. The part you don't need lies in a hidden folder beside the download, on the same drive, and the torrent's folder has only your files.",
                "На стыке выбранного и\u{a0}невыбранного файла качается немного от обоих. Лишнее лежит в\u{a0}скрытой папке рядом с\u{a0}загрузкой, на том же диске, а\u{a0}в папке раздачи только ваши файлы",
            )),
            PartsIn::Folder(_) => (Place::Folder, L(
                "Where a file you chose meets one you didn't, both are downloaded a little. The part you don't need lies in one folder for all downloads, and the torrent's folder has only your files.",
                "На стыке выбранного и\u{a0}невыбранного файла качается немного от обоих. Лишнее лежит в\u{a0}одной папке для всех загрузок, а\u{a0}в папке раздачи только ваши файлы",
            )),
            PartsIn::Among => (Place::Among, L(
                "Where a file you chose meets one you didn't, both are downloaded a little. The one you didn't choose appears in the torrent's folder too, nearly empty.",
                "На стыке выбранного и\u{a0}невыбранного файла качается немного от обоих. Невыбранный тоже появляется в\u{a0}папке раздачи, почти пустой",
            )),
        };
        let items = [
            (Place::Beside, L("Beside the download", "Рядом с\u{a0}загрузкой")),
            (Place::Folder, L("In a folder", "В\u{a0}папке")),
            (Place::Among, L("Among the torrent's files", "Среди файлов раздачи")),
        ];
        let control = ui::choice("set-parts-place", &items, now, p, |place| {
            Box::new(cx.listener(move |this, _, _, cx| match place {
                Place::Beside => this.save_parts(Some(PartsIn::Beside), cx),
                Place::Among => this.save_parts(Some(PartsIn::Among), cx),
                // Nothing changes until there is a folder.
                Place::Folder => this.pick_path(true, cx, |this, f, cx| {
                    this.save_parts(Some(PartsIn::Folder(f.into())), cx);
                }),
            }))
        });
        let row = ui::Row::new("set-parts-folder", L("Parts of unchosen files", "Части невыбранных файлов"))
            .hint(hint)
            .control(control)
            // Back to what nobody chose: the downloads of the list stay as they are.
            .changed(now != Place::Beside, cx.listener(|this, _, _, cx| this.save_parts(None, cx)));
        let PartsIn::Folder(folder) = &place else { return (row, None) };
        let folder = self.folder_row(
            "set-parts-own",
            L("Folder for parts of unchosen files", "Папка для частей невыбранных файлов"),
            Some(folder.display().to_string()),
            L("One for all downloads. When you change it, the parts move there.", "Одна на все загрузки. Если её сменить, части переедут"),
            None,
            Rc::new(|this, f: Option<String>, cx| {
                if let Some(f) = f {
                    this.save_parts(Some(PartsIn::Folder(PathBuf::from(f))), cx);
                }
            }),
            p,
            cx,
        );
        (row, Some(folder.sub(true)))
    }

    /// None: as if nobody had chosen, which is what Undo and the mark of the row bring back.
    pub(super) fn save_parts(&mut self, place: Option<PartsIn>, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let old = s.parts_in.clone();
        if old == place {
            return;
        }
        let (shown, sent) = (place.clone(), place);
        self.change_engine(
            L(
                "Couldn't change where parts of files are kept",
                "Не удалось сменить место для частей файлов",
            ),
            cx,
            move |s| s.parts_in.clone_from(&shown),
            move |b| b.settings().set_parts_in(sent),
            move |this, cx| this.save_parts(old, cx),
        );
    }

    /// The ending itself (issue #37), under the switch: a box saved when left or on Enter. The
    /// unfinished files there are now take it too (`bolttorrent_core`'s `engine/endings.rs`).
    fn suffix_row(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Row {
        let title = L("Ending to add", "Какое окончание добавлять");
        let state = self.field(
            Key::IncompleteSuffix,
            Some(s.incomplete_suffix.clone()),
            bolttorrent_core::disk::INCOMPLETE_EXT,
            window,
            cx,
        );
        self.titles.insert(Key::IncompleteSuffix, title.into());
        let focus = state.read(cx).focus_handle(cx);
        let error = self
            .fields
            .get(&Key::IncompleteSuffix)
            .and_then(|f| f.error.clone());
        let default = defaults::engine().incomplete_suffix.clone();
        let back = default.clone();
        ui::Row::new("set-incomplete-suffix", title)
            .hint(L(
                "For example .part or .!bt. Files you are downloading now are renamed too. If a file with the new name is already there, the download keeps its old ending.",
                "Например, .part или .!bt. Файлы, которые качаются сейчас, тоже переименуются. Если файл с\u{a0}новым именем там уже есть, у\u{a0}загрузки останется прежнее окончание",
            ))
            .keywords("incomplete suffix extension part !qb !bt окончание расширение недокачанные")
            .error(error.clone())
            .focus_on_label(focus.clone())
            .sub(s.incomplete_ext)
            .control(ui::text_box_inert(
                &state,
                focus.clone(),
                focus.is_focused(window),
                error.is_some(),
                Some(120.),
                !s.incomplete_ext,
                p,
            ))
            .changed(
                s.incomplete_suffix != default,
                cx.listener(move |this, _, _, cx| this.save_suffix(back.clone(), cx)),
            )
    }

    /// The box was left or Enter pressed: the ending is checked as the engine checks it, and
    /// saved when it changed.
    pub(super) fn commit_suffix(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let typed = self.text_of(Key::IncompleteSuffix, cx);
        let typed = typed.trim();
        if let Err(e) = bolttorrent_core::disk::validate_incomplete_suffix(typed) {
            let why = crate::present::engine_text(&format!("{e:#}"));
            self.set_error(Key::IncompleteSuffix, Some(why), cx);
            return;
        }
        self.set_error(Key::IncompleteSuffix, None, cx);
        if typed != s.incomplete_suffix {
            self.save_suffix(typed.to_owned(), cx);
        }
    }

    pub(super) fn save_suffix(&mut self, suffix: String, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let old = s.incomplete_suffix.clone();
        let (shown, sent) = (suffix.clone(), suffix);
        self.change_engine(
            L(
                "Couldn't change the ending of unfinished files",
                "Не удалось сменить окончание недокачанных файлов",
            ),
            cx,
            move |s| s.incomplete_suffix.clone_from(&shown),
            move |b| b.settings().set_incomplete_suffix(sent),
            move |this, cx| this.save_suffix(old, cx),
        );
    }
}
