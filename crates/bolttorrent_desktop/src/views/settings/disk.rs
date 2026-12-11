//! Folders → "Intake · while downloading" (qBittorrent: Options → Downloads): the folder for
//! incomplete downloads, the `.!qB` ending of unfinished files and preallocation. Air never
//! downloads, so none of these touch its files.

use gpui_kit::{
    Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{SettingsView, ui};
use crate::{
    api::EngineSettings,
    i18n::L,
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn},
};

/// What the three options are now, to save one changed with the others kept.
#[derive(Clone)]
struct Disk {
    preallocate: bool,
    folder: Option<String>,
    ext: bool,
}

impl SettingsView {
    pub(super) fn disk_options(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let now = Disk {
            preallocate: s.preallocate,
            folder: s.incomplete_folder.clone(),
            ext: s.incomplete_ext,
        };
        let what = L(
            "Couldn't change the download options",
            "Не удалось сменить настройки загрузки",
        );
        let folder_line = s.incomplete_folder.clone().unwrap_or_else(|| {
            L(
                "Off: a download is written straight into its folder.",
                "Выключено: загрузка пишется сразу в свою папку.",
            )
            .to_owned()
        });
        let pick_now = now.clone();
        let mut acts = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                btn(
                    "set-incomplete-pick",
                    Btn::Ghost,
                    Size::Sm,
                    Some(glyph::FOLDER),
                    L("Choose…", "Выбрать…"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let d = pick_now.clone();
                    this.pick_path(true, cx, move |this, f, cx| {
                        this.call(what, cx, move |b| {
                            b.set_disk_options(d.preallocate, Some(f), d.ext)
                        })
                    });
                })),
            );
        if s.incomplete_folder.is_some() {
            let d = now.clone();
            acts = acts.child(
                ui::icon_btn(
                    "set-incomplete-off",
                    glyph::CANCEL,
                    L(
                        "Write downloads straight into their folders",
                        "Писать загрузки сразу в их папки",
                    ),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let d = d.clone();
                    this.call(what, cx, move |b| {
                        b.set_disk_options(d.preallocate, None, d.ext)
                    })
                })),
            );
        }
        let ext = {
            let d = now.clone();
            ui::check_label(
                "set-incomplete-ext",
                d.ext,
                L(
                    "Add .!qB to unfinished files",
                    "Добавлять .!qB к недокачанным файлам",
                ),
                Some(
                    L(
                        "A file is named “name.!qB” until all of it is here, then gets its own name, as in qBittorrent.",
                        "Файл называется «имя.!qB», пока не скачается целиком, потом получает своё имя — как в qBittorrent.",
                    )
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let d = d.clone();
                this.call(what, cx, move |b| {
                    b.set_disk_options(d.preallocate, d.folder, !d.ext)
                })
            }))
        };
        let prealloc = {
            let d = now;
            ui::check_label(
                "set-preallocate",
                d.preallocate,
                L(
                    "Reserve disk space for whole files",
                    "Сразу занимать место под файлы целиком",
                ),
                Some(
                    L(
                        "Each file you download takes its full size on the disk at once, so the disk can't run out halfway. Skipped files take nothing.",
                        "Каждый скачиваемый файл сразу занимает на диске весь свой размер, и место не кончится на середине. Пропущенные файлы места не занимают.",
                    )
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let d = d.clone();
                this.call(what, cx, move |b| {
                    b.set_disk_options(!d.preallocate, d.folder, d.ext)
                })
            }))
        };
        div()
            .flex()
            .flex_col()
            .child(ui::sub(
                L("Intake · while downloading", "Приёмная · пока качается"),
                false,
                p,
            ))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L(
                            "Keep unfinished downloads in",
                            "Держать недокачанное в",
                        ),
                        Some((folder_line.into(), p.text_3)),
                        p,
                    ))
                    .child(acts),
            )
            // Cards as on every page: 8 px apart, no group rule.
            .child(ui::toggle_row(ext, p))
            .child(ui::toggle_row(prealloc, p))
    }
}
