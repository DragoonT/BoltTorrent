//! General (theme, language, download folder, data folder) and Windows (tray, start, notices,
//! a program after each download, file associations).

use gpui_kit::{
    AsyncApp, Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _,
    Styled as _, WeakEntity, Window, div, px,
};

use super::{Key, Load, SettingsView, ui};
use crate::{
    api::{AppSettings, Associations, ThemePref},
    i18n::{L, Lang, lang},
    prefs::Look,
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn, wait},
};

impl SettingsView {
    pub(super) fn general(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let look_now = self.model.read(cx).look();
        // The three choices of the page share one width, the one the theme's three words need,
        // so they start at one line; it grows with the text size.
        let seg_w = px(330. * ui::text_scale());
        let mut look_seg = ui::seg(p).w(seg_w);
        for (l, svg, label) in [
            (Look::Tablo, "layout-grid", L("Tablo", "Табло")),
            (Look::Classic, "table-2", L("Classic", "Классика")),
        ] {
            look_seg = look_seg.child(
                ui::seg_item_icon(
                    format!("set-look-{}", l.as_str()),
                    svg,
                    label,
                    l == look_now,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.set_look(l, cx));
                })),
            );
        }
        let theme_now = self.model.read(cx).prefs.theme;
        let themes = [
            (
                ThemePref::System,
                "monitor",
                L("Match Windows", "Как в Windows"),
            ),
            (ThemePref::Dark, "moon", L("Dark", "Тёмная")),
            (ThemePref::Light, "sun", L("Light", "Светлая")),
        ];
        let mut theme_seg = ui::seg(p).w(seg_w);
        for (t, svg, label) in themes {
            theme_seg = theme_seg.child(
                ui::seg_item_icon(
                    format!("set-theme-{}", t.as_str()),
                    svg,
                    label,
                    t == theme_now,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.set_theme(t, cx));
                    this.edit_app(cx, |a| a.theme = t);
                })),
            );
        }
        // Each language is named in itself, so it reads the same in both.
        let mut lang_seg = ui::seg(p).w(seg_w);
        for (l, label) in [(Lang::En, "English"), (Lang::Ru, "Русский")] {
            lang_seg = lang_seg.child(
                ui::seg_item(format!("set-lang-{}", l.as_str()), label, l == lang(), p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if l != lang() {
                            this.model.update(cx, |m, cx| m.set_lang(l, cx));
                        }
                    }),
                ),
            );
        }
        let data = format!(
            "{}{}",
            app.data_dir,
            L(
                " — the list, event log, daily history, copies of .torrent files",
                " — список, журнал событий, история по дням, копии .torrent",
            )
        );
        let data_dir = app.data_dir.clone();
        div()
            .flex()
            .flex_col()
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Window look", "Вид окна"),
                        Some((
                            L(
                                "Tablo: big figures and tiles over the list. Classic: a table of torrents with filters and details below.",
                                "Табло: крупные цифры и плитки над списком. Классика: таблица раздач, фильтры слева, подробности снизу.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(look_seg),
            )
            .child(
                ui::row(p)
                    .child(ui::label(L("Theme", "Тема"), None, p))
                    .child(theme_seg),
            )
            .child(
                ui::row(p)
                    .child(ui::label(L("Language", "Язык"), None, p))
                    .child(lang_seg),
            )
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
                        L("BoltTorrent data", "Данные BoltTorrent"),
                        Some((data.into(), p.text_3)),
                        p,
                    ))
                    .child(
                        ui::icon_btn(
                            "set-data-dir",
                            glyph::FOLDER,
                            L("Open data folder", "Открыть папку данных"),
                            p,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let dir = data_dir.clone();
                            this.call(
                                L("Couldn't open the folder", "Не удалось открыть папку"),
                                cx,
                                move |b| b.reveal(&dir),
                            );
                        })),
                    ),
            )
    }

    pub(super) fn windows(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        type Flag = fn(&mut AppSettings) -> &mut bool;
        let tray_text = if app.tray {
            L(
                "Only the tray icon shows; click it to open the window.",
                "Виден только значок в трее; щелчок по нему открывает окно.",
            )
        } else {
            L(
                "The window starts minimized to the taskbar.",
                "Окно открывается свёрнутым на панель задач.",
            )
        };
        let toggles: [(&str, bool, &str, &str, Flag); 7] = [
            (
                "set-tray",
                app.tray,
                L("Close to the tray", "Закрывать в трей"),
                L(
                    "The close button hides the window and BoltTorrent keeps seeding and downloading. Quit from the tray icon's menu.",
                    "Кнопка закрытия прячет окно, а BoltTorrent продолжает раздавать и качать. Выйти — через меню значка в трее.",
                ),
                |a| &mut a.tray,
            ),
            (
                "set-autostart",
                app.start_with_windows,
                L("Start with Windows", "Запускать вместе с Windows"),
                L(
                    "Air goes back to seeding as soon as the adapter is up.",
                    "Эфир вернётся к раздаче, как только появится адаптер.",
                ),
                |a| &mut a.start_with_windows,
            ),
            (
                "set-minimized",
                app.start_minimized,
                L("Start minimized", "Запускать свёрнутым"),
                tray_text,
                |a| &mut a.start_minimized,
            ),
            (
                "set-notify-adapter",
                app.notify_adapter,
                L("Notify when Air stops", "Сообщать, когда Эфир встал"),
                L(
                    "A Windows notification when the adapter disappears and Air stops seeding.",
                    "Уведомление Windows, когда адаптер пропал и Эфир перестал раздавать.",
                ),
                |a| &mut a.notify_adapter,
            ),
            (
                "set-notify-done",
                app.notify_done,
                L(
                    "Notify when a download finishes",
                    "Сообщать о готовой загрузке",
                ),
                L(
                    "A Windows notification for each finished Intake download.",
                    "Уведомление Windows о каждой готовой загрузке Приёмной.",
                ),
                |a| &mut a.notify_done,
            ),
            (
                "set-keep-awake",
                app.keep_awake,
                L(
                    "Keep awake while downloading",
                    "Не усыплять компьютер во время загрузки",
                ),
                L(
                    "Prevents automatic sleep during Intake downloads. The display can still turn off.",
                    "Не даёт компьютеру уснуть во время загрузок Приёмной. Экран может выключаться.",
                ),
                |a| &mut a.keep_awake,
            ),
            (
                "set-disk-guard",
                app.disk_guard,
                L("Low disk space guard", "Защита от нехватки места"),
                L(
                    "Pauses downloads on a drive when its free space falls below the minimum.",
                    "Приостанавливает загрузки на диске, когда свободного места меньше минимума.",
                ),
                |a| &mut a.disk_guard,
            ),
        ];
        let mut body = div().flex().flex_col();
        for (id, on, title, text, flag) in toggles {
            body = body.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(text.to_owned().into()), p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.edit_app(cx, |a| {
                            let f = flag(a);
                            *f = !*f;
                        })
                    }),
                ),
                p,
            ));
        }
        if app.disk_guard {
            body = body.child(self.number_row(
                Key::DiskGuardMinGb,
                L("Minimum free space", "Минимум свободного места"),
                L(
                    "Downloads resume once free space exceeds this minimum by 1 GB.",
                    "Загрузки продолжатся, когда свободного места станет больше минимума на 1 ГБ.",
                ).into(),
                Some(app.disk_guard_min_gb),
                L("GB", "ГБ"),
                "2",
                p,
                window,
                cx,
            ));
        }
        body = body.child(self.text_block(
            Key::RunOnDone,
            L(
                "Run a program when a download finishes",
                "Запускать программу после загрузки",
            ),
            L(
                "%N is the torrent's name, %F its folder, %H its info hash. Put quotes around each, since names have spaces. Empty means off.",
                "%N — название раздачи, %F — её папка, %H — инфо-хеш. Берите каждый в кавычки: в названиях бывают пробелы. Пусто — выключено.",
            )
            .to_owned()
            .into(),
            app.run_on_done.clone(),
            "\"C:\\Tools\\done.cmd\" \"%N\" \"%F\"",
            None,
            p,
            window,
            cx,
        ));
        body.child(ui::sub(L("File associations", "Связь с файлами"), false, p))
            .child(self.associations(p, cx))
    }

    pub(super) fn load_associations(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.assoc, Some(Load::Ready(_))) {
            self.assoc = Some(Load::Loading);
        }
        let gen_ = self.load_gen;
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().associations();
            m.act(
                L(
                    "Couldn't read the file associations",
                    "Не удалось прочитать связи с файлами",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.load_gen != gen_ {
                    return;
                }
                this.assoc = Some(match got {
                    Some(a) => Load::Ready(a),
                    None => Load::Failed,
                });
                cx.notify();
            });
        })
        .detach();
    }

    /// `FileAssociations`: two switches, shown at once and put back if Windows refuses.
    fn associations(&mut self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let a = match &self.assoc {
            Some(Load::Ready(a)) => *a,
            Some(Load::Failed) => {
                return ui::empty(
                    glyph::WARNING,
                    L(
                        "Couldn't ask Windows which files open in BoltTorrent.",
                        "Не удалось узнать у Windows, какие файлы открывает BoltTorrent.",
                    ),
                    p,
                )
                .child(
                    btn(
                        "set-assoc-retry",
                        Btn::Ghost,
                        Size::Sm,
                        Some(glyph::REFRESH),
                        L("Try again", "Повторить"),
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.load_gen += 1;
                        this.load_associations(cx);
                    })),
                );
            }
            _ => {
                return wait(
                    "set-assoc-wait",
                    L("Asking Windows…", "Спрашиваем Windows…"),
                    p,
                );
            }
        };
        let rows: [(&str, bool, &str, &str, bool); 2] = [
            (
                "set-assoc-torrent",
                a.torrent,
                L(
                    "Open .torrent files in BoltTorrent",
                    "Открывать .torrent в BoltTorrent",
                ),
                L(
                    "A double click on a .torrent file opens the add window.",
                    "Двойной щелчок по .torrent-файлу открывает окно добавления.",
                ),
                true,
            ),
            (
                "set-assoc-magnet",
                a.magnet,
                L(
                    "Open magnet links in BoltTorrent",
                    "Открывать magnet-ссылки в BoltTorrent",
                ),
                L(
                    "A magnet link clicked in the browser opens the add window.",
                    "Magnet-ссылка, нажатая в браузере, открывает окно добавления.",
                ),
                false,
            ),
        ];
        let mut out = div().flex().flex_col();
        for (id, on, title, text, torrent) in rows {
            out = out.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(SharedString::from(text.to_owned())), p)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let next = if torrent {
                            Associations {
                                torrent: !a.torrent,
                                ..a
                            }
                        } else {
                            Associations {
                                magnet: !a.magnet,
                                ..a
                            }
                        };
                        this.put_associations(a, next, cx);
                    })),
                p,
            ));
        }
        out
    }

    fn put_associations(&mut self, prev: Associations, next: Associations, cx: &mut Context<Self>) {
        self.assoc = Some(Load::Ready(next));
        cx.notify();
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_associations(next);
            m.act(
                L(
                    "Couldn't change the file associations",
                    "Не удалось изменить связи с файлами",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if task.await.is_none() {
                let _ = this.update(cx, |this, cx| {
                    this.assoc = Some(Load::Ready(prev));
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
