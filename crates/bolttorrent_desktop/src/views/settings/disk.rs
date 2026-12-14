//! Downloads → «Пока качается» (↓ Intake; qBittorrent: Options → Downloads): the folder for
//! incomplete downloads, the `.!qB` ending of unfinished files and preallocation. Air never
//! downloads, so none of these touch its files.

use std::rc::Rc;

use gpui_kit::{Context, Window};

use super::{SettingsView, defaults, ui};
use crate::{api::EngineSettings, i18n::L, theme::Palette};

/// What the three options are now, to save one changed with the others kept.
#[derive(Clone, PartialEq)]
struct Disk {
    preallocate: bool,
    folder: Option<String>,
    ext: bool,
}

impl Disk {
    fn of(s: &EngineSettings) -> Self {
        Disk {
            preallocate: s.preallocate,
            folder: s.incomplete_folder.clone(),
            ext: s.incomplete_ext,
        }
    }
}

impl SettingsView {
    /// The disk options as they are now, with some changed («Отменить» puts the ones that
    /// changed back).
    fn save_disk(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Disk)) {
        let Some(s) = self.engine(cx) else { return };
        let old = Disk::of(&s);
        let mut new = old.clone();
        edit(&mut new);
        if new != old {
            self.send_disk(old, new, cx);
        }
    }

    fn send_disk(&mut self, old: Disk, new: Disk, cx: &mut Context<Self>) {
        let n = new.clone();
        self.call(
            L(
                "Couldn't change the download options",
                "Не удалось сменить настройки загрузки",
            ),
            cx,
            move |b| b.set_disk_options(n.preallocate, n.folder, n.ext),
        );
        self.saved(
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
                })
            },
            cx,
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
            L("Keep unfinished downloads in", "Держать недокачанное в"),
            s.incomplete_folder.clone(),
            L(
                "Unfinished files stay here; a finished download moves to its folder.",
                "Недокачанное лежит здесь, готовое переезжает в папку загрузок.",
            ),
            Some(L(
                "Off: a download is written straight into its folder.",
                "Выключено: загрузка пишется сразу в свою папку.",
            )),
            Rc::new(|this, f, cx| this.save_disk(cx, move |d| d.folder = f)),
            p,
            cx,
        );
        let ext_default = d.incomplete_ext;
        let ext = ui::switch_row(
            "set-incomplete-ext",
            s.incomplete_ext,
            L("Add .!qB to unfinished files", "Добавлять .!qB к недокачанным файлам"),
            p,
            window,
            cx,
        )
        .hint(L(
            "A file is named “name.!qB” until all of it is here, then gets its own name, as in qBittorrent.",
            "Файл называется «имя.!qB», пока не скачается целиком, потом получает своё имя — как в qBittorrent.",
        ))
        .on_click(cx.listener(|this, _, _, cx| this.save_disk(cx, |d| d.ext = !d.ext)))
        .changed(
            s.incomplete_ext != ext_default,
            cx.listener(move |this, _, _, cx| this.save_disk(cx, move |d| d.ext = ext_default)),
        );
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
            "Каждый файл сразу занимает на диске весь свой размер, и место не кончится на середине. Пропущенные файлы места не занимают.",
        ))
        .on_click(cx.listener(|this, _, _, cx| {
            this.save_disk(cx, |d| d.preallocate = !d.preallocate)
        }))
        .changed(
            s.preallocate != pre_default,
            cx.listener(move |this, _, _, cx| {
                this.save_disk(cx, move |d| d.preallocate = pre_default)
            }),
        );
        vec![folder, ext, prealloc]
    }
}
