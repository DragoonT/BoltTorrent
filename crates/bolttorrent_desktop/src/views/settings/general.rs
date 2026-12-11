//! General: window look, language, ETA display, startup & tray, power (keep awake),
//! confirmations & window lock, torrents behaviour, file associations, and BoltTorrent data folder.

use gpui_kit::{
    AsyncApp, Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _,
    Styled as _, WeakEntity, Window, div, px,
};

use super::{Load, SettingsView, ui};
use crate::{
    api::{AppSettings, Associations, EngineBehaviour, EngineSettings},
    i18n::{L, Lang, lang},
    prefs::Look,
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn, wait},
};

impl SettingsView {
    pub(super) fn general(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let look_now = self.model.read(cx).look();
        let seg_w = px(280. * ui::text_scale());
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

        type AppFlag = fn(&mut AppSettings) -> &mut bool;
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
        let startup_toggles: [(&str, bool, &str, &str, AppFlag); 3] = [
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
        ];

        let b = &app.behaviour;
        let power_toggles: [(&str, bool, &str, &str, AppFlag); 2] = [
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
                "set-awake-seeding",
                b.keep_awake_seeding,
                L(
                    "Keep awake while seeding",
                    "Не усыплять компьютер во время раздачи",
                ),
                L(
                    "Prevents automatic sleep while a torrent uploads. The display can still turn off.",
                    "Не даёт компьютеру уснуть, пока идёт отдача. Экран может выключаться.",
                ),
                |a| &mut a.behaviour.keep_awake_seeding,
            ),
        ];

        let confirm_toggles: [(&str, bool, &str, &str, AppFlag); 4] = [
            (
                "set-confirm-remove",
                b.confirm_remove,
                L("Ask before removing torrents", "Спрашивать перед удалением"),
                L(
                    "Off: Del takes torrents off the list at once and keeps their files.",
                    "Выключено: Del сразу убирает раздачи из списка, файлы остаются.",
                ),
                |a| &mut a.behaviour.confirm_remove,
            ),
            (
                "set-confirm-exit",
                b.confirm_exit,
                L(
                    "Ask before quitting with active torrents",
                    "Спрашивать перед выходом, если раздачи работают",
                ),
                L(
                    "Quit asks first while something downloads or seeds.",
                    "Перед выходом спросит, пока что-то качается или раздаётся.",
                ),
                |a| &mut a.behaviour.confirm_exit,
            ),
            (
                "set-confirm-recheck",
                b.confirm_recheck,
                L("Ask before checking files again", "Спрашивать перед перепроверкой"),
                L(
                    "A recheck reads every piece and stops a download while it runs.",
                    "Перепроверка читает каждый кусок и останавливает загрузку на это время.",
                ),
                |a| &mut a.behaviour.confirm_recheck,
            ),
            (
                "set-speed-title",
                b.speed_in_title,
                L("Speeds in the title bar", "Скорость в заголовке окна"),
                L(
                    "The window's title and taskbar button show the download and upload speed.",
                    "Заголовок окна и кнопка на панели задач показывают скорость приёма и отдачи.",
                ),
                |a| &mut a.behaviour.speed_in_title,
            ),
        ];

        let eb = &s.behaviour;
        type EFlag = fn(&mut EngineBehaviour) -> &mut bool;
        let engine_toggles: [(&str, bool, &str, &str, EFlag); 2] = [
            (
                "set-start-paused",
                eb.start_paused,
                L("Start the session paused", "Запускать сессию на паузе"),
                L(
                    "BoltTorrent starts with every torrent stopped; Edit → Pause the session resumes them.",
                    "BoltTorrent запускается с остановленными раздачами; «Правка → Приостановить сессию» их продолжит.",
                ),
                |b| &mut b.start_paused,
            ),
            (
                "set-motw",
                eb.mark_of_the_web,
                L(
                    "Mark downloaded files as from the internet",
                    "Помечать скачанные файлы как полученные из интернета",
                ),
                L(
                    "Windows' Mark-of-the-Web on finished Intake files, so SmartScreen and Office check them. Air never writes it.",
                    "Отметка Windows «из интернета» на готовых файлах Приёмной, чтобы их проверяли SmartScreen и Office. Эфир её не пишет.",
                ),
                |b| &mut b.mark_of_the_web,
            ),
        ];

        let mut body = div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Interface", "Интерфейс"), true, p))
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
                    .child(ui::label(L("Language", "Язык"), None, p))
                    .child(lang_seg),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "set-eta-seconds",
                    app.eta_seconds,
                    L(
                        "Show seconds in time left",
                        "Показывать секунды в оставшемся времени",
                    ),
                    Some(
                        L(
                            "“1 min 20 s” instead of “1 min” in the lists and details.",
                            "«1 мин 20 с» вместо «1 мин» в списках и подробностях.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.eta_seconds = !a.eta_seconds)
                })),
                p,
            ))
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
            .child(ui::sub(L("Startup & Tray", "Запуск и трей"), false, p));

        for (id, on, title, text, flag) in startup_toggles {
            body = body.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(text.to_owned().into()), p, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_app(cx, |a| {
                            let f = flag(a);
                            *f = !*f;
                        })
                    })),
                p,
            ));
        }

        body = body.child(ui::sub(L("Power", "Питание"), false, p));
        for (id, on, title, text, flag) in power_toggles {
            body = body.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(text.to_owned().into()), p, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_app(cx, |a| {
                            let f = flag(a);
                            *f = !*f;
                        })
                    })),
                p,
            ));
        }

        body = body.child(ui::sub(
            L("Confirmations & Window", "Подтверждения и окно"),
            false,
            p,
        ));
        for (id, on, title, text, flag) in confirm_toggles {
            body = body.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(text.to_owned().into()), p, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_app(cx, |a| {
                            let f = flag(a);
                            *f = !*f;
                        })
                    })),
                p,
            ));
        }
        body = body.child(self.lock_row(app, p, window, cx));

        body = body.child(ui::sub(L("Torrents", "Раздачи"), false, p));
        for (id, on, title, text, flag) in engine_toggles {
            body = body.child(ui::toggle_row(
                ui::check_label(id, on, title, Some(text.to_owned().into()), p, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_engine_behaviour(cx, |b| {
                            let f = flag(b);
                            *f = !*f;
                        })
                    })),
                p,
            ));
        }

        body.child(ui::sub(L("File associations", "Связь с файлами"), false, p))
            .child(self.associations(p, window, cx))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Windows default apps", "Приложения по умолчанию в Windows"),
                        Some((
                            L(
                                "Windows' own page, to make BoltTorrent the app for .torrent files and magnet links.",
                                "Страница Windows, где BoltTorrent назначается программой для .torrent и magnet-ссылок.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(
                        btn(
                            "set-default-apps",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::LINK),
                            L("Open", "Открыть"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(|_, _, _, cx| cx.open_url("ms-settings:defaultapps"))),
                    ),
            )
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
    fn associations(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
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
                ui::check_label(
                    id,
                    on,
                    title,
                    Some(SharedString::from(text.to_owned())),
                    p,
                    window,
                    cx,
                )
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
