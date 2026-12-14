//! «Загрузки» (Downloads): qBittorrent's options for adding torrents and placing their files —
//! the add dialog and "add stopped", the stop condition, the queue place, merging trackers,
//! the content layout, excluded file names, automatic torrent management, the check and the
//! .torrent copies on completion, and how "remove with files" removes them. The engine keeps
//! them (`AddingSettings`); each change sends the whole set.

use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::{
    AppContext as _, Context, Div, Entity, Focusable as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};

use super::{Key, SettingsView, ui};
use crate::{
    api::{
        AddingSettings, AppSettings, ContentLayout, EngineSettings, RemoveMode, StopCondition,
        TmmChange,
    },
    i18n::L,
    theme::{self, Palette, glyph},
    views::dialogs::{Btn, Size, btn, input_frame},
};

/// What the settings search finds this section by.
pub(super) const DOWNLOADS_KEYWORDS: &str = "add dialog paused stopped stop condition queue top duplicate merge trackers content layout subfolder excluded names extension automatic torrent management tmm category relocate recheck completion copy torrent recycle bin trash delete remove folder folders watch categories move incomplete unfinished .!qb preallocate disk space добавление окно пауза остановить очередь первой повторное трекеры объединить раскладка подпапка исключённые имена расширение автоуправление категория перенос проверка завершение копия корзина удаление папка автопапки категории недокачанные незавершённые место диск";

/// The box of excluded names, made the first time the section is drawn.
#[derive(Default)]
pub struct Page {
    masks: Option<Entity<TextareaState>>,
    /// The saved list the box last showed.
    synced: Option<String>,
    _sub: Option<Subscription>,
}

impl Page {
    /// The section opens again: the box shows the saved list again.
    pub(super) fn forget(&mut self) {
        self.synced = None;
    }
}

/// The seg of a choice: one item per value, the chosen one lit; a pick saves.
fn seg<T: Copy + PartialEq + 'static>(
    id: &str,
    items: &[(T, &'static str)],
    now: T,
    p: &Palette,
    cx: &mut Context<SettingsView>,
    set: fn(&mut AddingSettings, T),
) -> Div {
    let mut s = ui::seg(p);
    for (i, (v, label)) in items.iter().enumerate() {
        let v = *v;
        s = s.child(
            ui::seg_item(format!("{id}-{i}"), *label, v == now, p).on_click(cx.listener(
                move |this, _, _, cx| {
                    if v != now {
                        this.save_adding(cx, move |a| set(a, v));
                    }
                },
            )),
        );
    }
    s
}

/// A setting with a choice under its title: the title, its line, then the seg the whole width.
fn choice(title: &str, line: &str, seg: Div, p: &Palette) -> Div {
    ui::block(p)
        .gap(px(8.))
        .child(ui::label(
            title.to_owned(),
            Some((line.to_owned().into(), p.text_3)),
            p,
        ))
        .child(seg)
}

impl SettingsView {
    /// Changes the adding options and sends them all.
    pub(super) fn save_adding(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut AddingSettings),
    ) {
        let Some(s) = self.engine(cx) else { return };
        let mut next = s.adding.clone();
        edit(&mut next);
        if next == s.adding {
            return;
        }
        self.call(
            L(
                "Couldn't save the download settings",
                "Не удалось сохранить настройки загрузок",
            ),
            cx,
            move |b| b.set_adding(next),
        );
    }

    fn masks_box(
        &mut self,
        now: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        let t = match &self.dl_page.masks {
            Some(t) => t.clone(),
            None => {
                let t = cx.new(|cx| {
                    TextareaState::new(window, cx)
                        .rows(4)
                        .soft_wrap(false)
                        .placeholder("*.txt\n*.nfo\nsample*")
                });
                self.dl_page._sub = Some(cx.subscribe(&t, |this, t, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Blur) {
                        let text = t.read(cx).value().to_string();
                        let masks = bolttorrent_core::adding::parse_masks(&text);
                        this.save_adding(cx, move |a| a.excluded_names = masks);
                    }
                }));
                self.dl_page.masks = Some(t.clone());
                t
            }
        };
        // Not while it is being typed in: the saved list would undo the typing.
        let focused = t.focus_handle(cx).contains_focused(window, cx);
        if !focused && self.dl_page.synced.as_deref() != Some(now) {
            let v = now.to_owned();
            t.update(cx, |s, cx| s.set_value(v, window, cx));
            self.dl_page.synced = Some(now.to_owned());
        }
        t
    }

    /// A folder row: the folder (or what None means), Choose… and a cross to turn it off.
    #[allow(clippy::too_many_arguments)]
    fn folder_row(
        &mut self,
        id: &'static str,
        title: &str,
        off: &str,
        now: Option<&std::path::Path>,
        set: fn(&mut AddingSettings, Option<std::path::PathBuf>),
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let line: SharedString = now
            .map(|f| f.display().to_string())
            .unwrap_or_else(|| off.to_owned())
            .into();
        let mut acts = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                btn(
                    id,
                    Btn::Ghost,
                    Size::Sm,
                    Some(glyph::FOLDER),
                    L("Choose…", "Выбрать…"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick_path(true, cx, move |this, f, cx| {
                        this.save_adding(cx, move |a| set(a, Some(f.into())))
                    });
                })),
            );
        if now.is_some() {
            acts = acts.child(
                ui::icon_btn(
                    SharedString::from(format!("{id}-off")),
                    glyph::CANCEL,
                    L("Turn off", "Выключить"),
                    p,
                )
                .on_click(
                    cx.listener(move |this, _, _, cx| this.save_adding(cx, move |a| set(a, None))),
                ),
            );
        }
        ui::row(p)
            .child(ui::label(title.to_owned(), Some((line, p.text_3)), p))
            .child(acts)
    }

    pub(super) fn downloads(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let a = s.adding.clone();
        type Flag = fn(&mut AddingSettings) -> &mut bool;

        let move_line = s.move_completed_to.clone().unwrap_or_else(|| {
            L(
                "Off: files stay where they were downloaded. Air's files are never moved.",
                "Выключено: файлы остаются там, куда скачались. Файлы Эфира не переносятся никогда.",
            )
            .to_owned()
        });
        let move_what = L(
            "Couldn't change where finished downloads go",
            "Не удалось сменить папку готовых загрузок",
        );
        let mut move_acts = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                btn(
                    "set-move-pick",
                    Btn::Ghost,
                    Size::Sm,
                    Some(glyph::FOLDER),
                    L("Choose…", "Выбрать…"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick_path(true, cx, move |this, f, cx| {
                        this.save_engine(move_what, cx, |o| o.move_completed_to = Some(f))
                    });
                })),
            );
        if s.move_completed_to.is_some() {
            move_acts = move_acts.child(
                ui::icon_btn(
                    "set-move-off",
                    glyph::CANCEL,
                    L(
                        "Don't move finished downloads",
                        "Не переносить готовые загрузки",
                    ),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.save_engine(move_what, cx, |o| o.move_completed_to = None)
                })),
            );
        }

        let mut body = div()
            .flex()
            .flex_col()
            // ---- folders & storage -----------------------------------------------------------
            .child(ui::sub(
                L("Folders & Storage", "Папки и хранение"),
                true,
                p,
            ))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Download folder", "Папка загрузок"),
                        Some((app.download_dir.clone().into(), p.text_3)),
                        p,
                    ))
                    .child(
                        btn(
                            "set-dl-dir",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::FOLDER),
                            L("Change…", "Изменить…"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.pick_path(true, cx, |this, f, cx| {
                                this.edit_app(cx, |a| a.download_dir = f)
                            });
                        })),
                    ),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L(
                            "Move finished downloads to",
                            "Переносить готовые загрузки в",
                        ),
                        Some((move_line.into(), p.text_3)),
                        p,
                    ))
                    .child(move_acts),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "set-disk-guard",
                    app.disk_guard,
                    L("Low disk space guard", "Защита от нехватки места"),
                    Some(
                        L(
                            "Pauses downloads on a drive when its free space falls below the minimum.",
                            "Приостанавливает загрузки на диске, когда свободного места меньше минимума.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.disk_guard = !a.disk_guard)
                })),
                p,
            ));

        if app.disk_guard {
            body = body.child(self.number_row(
                Key::DiskGuardMinGb,
                L("Minimum free space", "Минимум свободного места"),
                L(
                    "Downloads resume once free space exceeds this minimum by 1 GB.",
                    "Загрузки продолжатся, когда свободного места станет больше минимума на 1 ГБ.",
                )
                .into(),
                Some(app.disk_guard_min_gb),
                L("GB", "ГБ"),
                "2",
                p,
                window,
                cx,
            ));
        }

        body = body.child(self.disk_options(s, p, window, cx));

        // ---- adding ----------------------------------------------------------------------
        body = body.child(ui::sub(L("When adding", "При добавлении"), false, p));
        let toggles: [(&'static str, bool, &str, &str, Flag); 3] = [
            (
                "set-dl-dialog",
                a.show_dialog,
                L("Show the add dialog", "Показывать окно добавления"),
                L(
                    "Off: a .torrent you open or drop goes straight to Intake with the settings on this page. Air always asks where your files are.",
                    "Выключено: открытый или перетащенный .torrent сразу уходит в Приёмную с настройками этой страницы. Эфир всегда спрашивает, где лежат файлы.",
                ),
                |a| &mut a.show_dialog,
            ),
            (
                "set-dl-paused",
                a.start_paused,
                L(
                    "Don't start downloads automatically",
                    "Не начинать загрузку сразу",
                ),
                L(
                    "New downloads are added paused. Also for watch folders, links and the local API.",
                    "Новые загрузки добавляются на паузе. Также для папок слежения, ссылок и локального API.",
                ),
                |a| &mut a.start_paused,
            ),
            (
                "set-dl-top",
                a.add_to_top,
                L("Add to the top of the queue", "Ставить первыми в очереди"),
                L(
                    "A new download goes ahead of the ones waiting, not after them.",
                    "Новая загрузка встаёт перед ожидающими, а не после них.",
                ),
                |a| &mut a.add_to_top,
            ),
        ];
        for (id, on, title, text, flag) in toggles {
            body = body.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(text.to_owned().into()), p, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.save_adding(cx, |a| {
                            let f = flag(a);
                            *f = !*f;
                        })
                    }),
                ),
                p,
            ));
        }
        body = body.child(choice(
            L("Stop condition", "Когда остановить"),
            L(
                "A download that starts stops by itself: once a magnet link's file list has come, or once the files on disk were checked.",
                "Загрузка, которая начала работать, сама встанет на паузу: когда пришёл список файлов magnet-ссылки или когда проверены файлы на диске.",
            ),
            seg(
                "set-dl-stop",
                &[
                    (StopCondition::None, L("Never", "Никогда")),
                    (
                        StopCondition::MetadataReceived,
                        L("Metadata received", "Получены метаданные"),
                    ),
                    (StopCondition::FilesChecked, L("Files checked", "Файлы проверены")),
                ],
                a.stop_condition,
                p,
                cx,
                |a, v| a.stop_condition = v,
            ),
            p,
        ));
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-dl-merge",
                a.merge_trackers,
                L(
                    "Adding a torrent that is already here merges its trackers",
                    "Повторное добавление объединяет трекеры",
                ),
                Some(
                    L(
                        "Its new trackers join the ones the torrent has. Off: it is refused as already in the list. Never for private torrents.",
                        "Новые трекеры добавятся к тем, что у раздачи есть. Выключено — откажем: уже в списке. Для закрытых раздач никогда.",
                    )
                    .to_owned()
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_adding(cx, |a| a.merge_trackers = !a.merge_trackers)
            })),
            p,
        ));

        // ---- where the files go -----------------------------------------------------------
        body = body.child(ui::sub(
            L("Where the files go", "Куда ложатся файлы"),
            false,
            p,
        ));
        body = body.child(choice(
            L("Torrent content layout", "Раскладка файлов"),
            L(
                "Original: a torrent of several files gets a folder of its name. Create subfolder: a single file too. Don't create: the files go straight into the download folder.",
                "Как в торренте: раздача из нескольких файлов ляжет в папку со своим именем. Создать подпапку: и одиночный файл тоже. Без подпапки: файлы лягут прямо в папку загрузок.",
            ),
            seg(
                "set-dl-layout",
                &[
                    (ContentLayout::Original, L("Original", "Как в торренте")),
                    (ContentLayout::Subfolder, L("Create subfolder", "Создать подпапку")),
                    (ContentLayout::NoSubfolder, L("Don't create", "Без подпапки")),
                ],
                a.content_layout,
                p,
                cx,
                |a, v| a.content_layout = v,
            ),
            p,
        ));
        let masks = self.masks_box(&a.excluded_names.join("\n"), window, cx);
        let focused = masks.focus_handle(cx).contains_focused(window, cx);
        body = body.child(
            ui::block(p)
                .child(ui::title(L("Excluded file names", "Исключённые имена файлов"), p))
                .child(
                    // The press stays here, as in `ui::input`: the card would take the focus
                    // back from the box on its way up.
                    gpui_kit::InteractiveElement::on_mouse_down(
                        input_frame(focused, false, p).font_family(theme::font_mono()),
                        gpui_kit::MouseButton::Left,
                        |_, _, cx| cx.stop_propagation(),
                    )
                    .child(
                        Textarea::new(&masks)
                            .appearance(false)
                            .bordered(false)
                            .font_family(theme::font_mono())
                            .text_size(theme::fs(12.5))
                            .line_height(theme::fs(19.))
                            .h(px(4. * 19. + 16.)),
                    ),
                )
                .child(ui::block_small(
                    L(
                        "One mask a line: * any text, ? one character, [a-z] a range. A file whose name or folder matches is not downloaded; the add dialog shows it unticked. Saved when you leave the box.",
                        "По маске в строке: * — любой текст, ? — один символ, [a-z] — диапазон. Файл, чьё имя или папка подходит, не скачивается; в окне добавления он без галочки. Сохраняется, когда уходите из поля.",
                    ),
                    p.text_3,
                )),
        );
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-dl-noext",
                a.exclude_no_extension,
                L(
                    "Exclude files without an extension",
                    "Исключать файлы без расширения",
                ),
                Some(
                    L(
                        "Such as README or LICENSE.",
                        "Например, README или LICENSE.",
                    )
                    .to_owned()
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_adding(cx, |a| a.exclude_no_extension = !a.exclude_no_extension)
            })),
            p,
        ));

        // ---- automatic torrent management ------------------------------------------------
        body = body.child(ui::sub(
            L("Torrent management", "Управление раздачами"),
            false,
            p,
        ));
        let relocate = [
            (TmmChange::Relocate, L("Move the files", "Переносить файлы")),
            (
                TmmChange::Manual,
                L("Switch to manual", "Переводить в ручной"),
            ),
        ];
        body = body.child(choice(
            L("Default management mode", "Режим по умолчанию"),
            L(
                "Automatic: a download's folder follows its category (the category's folder, else the download folder) and moves with it. Manual: the files stay where they were put. Air's files never move.",
                "Автоматический: папка загрузки следует за категорией (папка категории, иначе папка загрузок) и переезжает вместе с ней. Ручной: файлы остаются, где лежат. Файлы Эфира не переносятся никогда.",
            ),
            seg(
                "set-dl-tmm",
                &[
                    (false, L("Manual", "Ручной")),
                    (true, L("Automatic", "Автоматический")),
                ],
                a.auto_tmm,
                p,
                cx,
                |a, v| a.auto_tmm = v,
            ),
            p,
        ));
        body = body.child(choice(
            L(
                "When a download's category changes",
                "Когда у загрузки сменилась категория",
            ),
            L(
                "For downloads in automatic mode.",
                "Для загрузок в автоматическом режиме.",
            ),
            seg(
                "set-dl-catchg",
                &relocate,
                a.on_category_change,
                p,
                cx,
                |a, v| a.on_category_change = v,
            ),
            p,
        ));
        body = body.child(choice(
            L(
                "When a category's folder changes",
                "Когда сменилась папка категории",
            ),
            L(
                "For the downloads of that category in automatic mode.",
                "Для загрузок этой категории в автоматическом режиме.",
            ),
            seg(
                "set-dl-catdir",
                &relocate,
                a.on_category_folder_change,
                p,
                cx,
                |a, v| a.on_category_folder_change = v,
            ),
            p,
        ));
        body = body.child(choice(
            L(
                "When the download folder changes",
                "Когда сменилась папка загрузок",
            ),
            L(
                "For downloads in automatic mode without a category folder.",
                "Для загрузок в автоматическом режиме без папки категории.",
            ),
            seg(
                "set-dl-savedir",
                &relocate,
                a.on_save_path_change,
                p,
                cx,
                |a, v| a.on_save_path_change = v,
            ),
            p,
        ));

        // ---- categories & watch folders --------------------------------------------------
        body = body
            .child(ui::sub(
                L("Categories & Watch folders", "Категории и папки слежения"),
                false,
                p,
            ))
            .child(self.categories(&s.categories, p, window, cx))
            .child(self.watch_folders(app, s, p, window, cx));

        // ---- completion --------------------------------------------------------------------
        body = body.child(ui::sub(
            L("Copies and checks", "Копии и проверки"),
            false,
            p,
        ));
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-dl-recheck",
                a.recheck_on_completion,
                L(
                    "Check every download again when it completes",
                    "Перепроверять загрузку после завершения",
                ),
                Some(
                    L(
                        "Reads the files once more and compares every piece.",
                        "Ещё раз читает файлы и сверяет каждый кусок.",
                    )
                    .to_owned()
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_adding(cx, |a| a.recheck_on_completion = !a.recheck_on_completion)
            })),
            p,
        ));
        body = body.child(self.folder_row(
            "set-dl-copy",
            L(
                "Copy .torrent files of added torrents to",
                "Копировать .torrent добавленных раздач в",
            ),
            L(
                "Off. Copies are named after the torrent and never replace a file.",
                "Выключено. Копии называются по раздаче и не заменяют файлы.",
            ),
            a.copy_torrents_to.as_deref(),
            |a, v| a.copy_torrents_to = v,
            p,
            cx,
        ));
        body = body.child(self.folder_row(
            "set-dl-copydone",
            L(
                "Copy .torrent files of finished downloads to",
                "Копировать .torrent готовых загрузок в",
            ),
            L("Off.", "Выключено."),
            a.copy_finished_to.as_deref(),
            |a, v| a.copy_finished_to = v,
            p,
            cx,
        ));

        // ---- removing ------------------------------------------------------------------------
        body = body.child(ui::sub(L("Removing", "Удаление"), false, p));
        body = body.child(choice(
            L(
                "“Remove with files” deletes them",
                "«Удалить с файлами» удаляет их",
            ),
            L(
                "Permanently: the files are gone at once. To the Recycle Bin: Explorer can put them back. Only a download's own files go; Air's files are never deleted.",
                "Насовсем: файлы удаляются сразу. В корзину: Проводник сможет вернуть их. Уходят только файлы самой загрузки; файлы Эфира не удаляются никогда.",
            ),
            seg(
                "set-dl-remove",
                &[
                    (RemoveMode::Delete, L("Permanently", "Насовсем")),
                    (RemoveMode::RecycleBin, L("To the Recycle Bin", "В корзину")),
                ],
                a.remove_mode,
                p,
                cx,
                |a, v| a.remove_mode = v,
            ),
            p,
        ));

        body
    }
}
