//! General («Общие»): a link to «Оформление» (the window's look and theme live there only),
//! language, times left, the data folder; startup and the tray; power; confirmations and the
//! window lock; how the session starts; file associations. In the groups and rows of «Группы»,
//! with the changed marks against what a new install has.

use std::sync::LazyLock;

use gpui_kit::{
    AsyncApp, Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _,
    WeakEntity, Window, div,
};

use super::{Load, SettingsView, defaults, ui};
use crate::{
    api::{AppSettings, Associations, EngineBehaviour, EngineSettings},
    i18n::{L, Lang, lang},
    model::SettingsSection,
    theme::Palette,
};

/// The window's settings of a new install, as the services fill them in (they have no
/// `Default`; `defaults.rs` reads them the same way).
fn fresh() -> &'static bolttorrent_services::AppSettings {
    static F: LazyLock<bolttorrent_services::AppSettings> = LazyLock::new(|| {
        serde_json::from_value(serde_json::json!({
            "theme": "",
            "after_done": "nothing",
            "download_dir": "",
            "interface": "",
            "config_path": "",
            "data_dir": "",
        }))
        .expect("the services fill in the rest")
    });
    &F
}

type AppFlag = fn(&mut AppSettings) -> &mut bool;
type EngineFlag = fn(&mut EngineBehaviour) -> &mut bool;

impl SettingsView {
    pub(super) fn general(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let d = fresh();
        let wb = &app.behaviour;
        let wd = &d.behaviour;

        // ---- Interface
        let look = ui::Row::new("set-go-appearance", L("Appearance", "Оформление"))
            .hint(L(
                "Window look, theme, accent, fonts, text size and density",
                "Вид окна, тема, акцент, шрифты, размер текста и плотность",
            ))
            .keywords("theme look tablo classic dark light тема вид табло классика тёмная светлая")
            .control(ui::chevron(p))
            .link()
            .on_click(
                cx.listener(|this, _, window, cx| this.go(SettingsSection::Appearance, window, cx)),
            );
        // Each language is named in itself, so it reads the same in both.
        let langs = [(Lang::En, "English"), (Lang::Ru, "Русский")];
        let language = ui::Row::new("set-lang-row", L("Language", "Язык"))
            .keywords("language english russian язык английский русский")
            .control(ui::choice("set-lang", &langs, lang(), p, |l| {
                Box::new(cx.listener(move |this, _, _, cx| this.pick_lang(l, cx)))
            }));
        let eta = self.app_switch(
            "set-eta-seconds",
            app.eta_seconds,
            d.eta_seconds,
            L(
                "Show seconds in time left",
                "Показывать секунды в оставшемся времени",
            ),
            L(
                "“1 min 20 s” instead of “1 min” in the lists and details.",
                "«1 мин 20 с» вместо «1 мин» в списках и подробностях.",
            ),
            |a| &mut a.eta_seconds,
            p,
            window,
            cx,
        );
        let data_dir = app.data_dir.clone();
        let data = ui::Row::new("set-data-row", L("BoltTorrent data", "Данные BoltTorrent"))
            .hint(format!(
                "{}{}",
                app.data_dir,
                L(
                    " — the list, event log, daily history, copies of .torrent files",
                    " — список, журнал событий, история по дням, копии .torrent",
                )
            ))
            .keywords("folder data папка")
            .control(
                ui::button("set-data-dir", Some("folder-open"), L("Open", "Открыть"), p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        let dir = data_dir.clone();
                        this.call(
                            L("Couldn't open the folder", "Не удалось открыть папку"),
                            cx,
                            move |b| b.reveal(&dir),
                        );
                    }),
                ),
            );
        let interface = ui::Group::new(L("Interface", "Интерфейс"))
            .row(look)
            .row(language)
            .row(eta)
            .row(data);

        // ---- Startup and the tray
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
        let startup = ui::Group::new(L("Startup and tray", "Запуск и трей"))
            .row(self.app_switch(
                "set-tray",
                app.tray,
                d.tray,
                L("Close to the tray", "Закрывать в трей"),
                L(
                    "The close button hides the window and BoltTorrent keeps seeding and downloading. Quit from the tray icon's menu.",
                    "Кнопка закрытия прячет окно, а BoltTorrent продолжает раздавать и качать. Выйти — через меню значка в трее.",
                ),
                |a| &mut a.tray,
                p,
                window,
                cx,
            ))
            .row(self.app_switch(
                "set-autostart",
                app.start_with_windows,
                d.start_with_windows,
                L("Start with Windows", "Запускать вместе с Windows"),
                L(
                    "Air goes back to seeding as soon as the adapter is up.",
                    "Эфир вернётся к раздаче, как только появится адаптер.",
                ),
                |a| &mut a.start_with_windows,
                p,
                window,
                cx,
            ))
            .row(self.app_switch(
                "set-minimized",
                app.start_minimized,
                d.start_minimized,
                L("Start minimized", "Запускать свёрнутым"),
                tray_text,
                |a| &mut a.start_minimized,
                p,
                window,
                cx,
            ));

        // ---- Power
        let power = ui::Group::new(L("Power", "Питание"))
            .row(self.app_switch(
                "set-keep-awake",
                app.keep_awake,
                d.keep_awake,
                L(
                    "Keep awake while downloading",
                    "Не усыплять компьютер во время загрузки",
                ),
                L(
                    "Prevents automatic sleep during Intake downloads. The display can still turn off.",
                    "Не даёт компьютеру уснуть во время загрузок Приёмной. Экран может выключаться.",
                ),
                |a| &mut a.keep_awake,
                p,
                window,
                cx,
            ))
            .row(self.app_switch(
                "set-awake-seeding",
                wb.keep_awake_seeding,
                wd.keep_awake_seeding,
                L(
                    "Keep awake while seeding",
                    "Не усыплять компьютер во время раздачи",
                ),
                L(
                    "Prevents automatic sleep while a torrent uploads. The display can still turn off.",
                    "Не даёт компьютеру уснуть, пока идёт отдача. Экран может выключаться.",
                ),
                |a| &mut a.behaviour.keep_awake_seeding,
                p,
                window,
                cx,
            ));

        // ---- Confirmations and the window
        let confirm = ui::Group::new(L("Confirmations and window", "Подтверждения и окно"))
            .row(self.app_switch(
                "set-confirm-remove",
                wb.confirm_remove,
                wd.confirm_remove,
                L("Ask before removing torrents", "Спрашивать перед удалением"),
                L(
                    "Off: Del takes torrents off the list at once and keeps their files.",
                    "Выключено: Del сразу убирает раздачи из списка, файлы остаются.",
                ),
                |a| &mut a.behaviour.confirm_remove,
                p,
                window,
                cx,
            ))
            .row(self.app_switch(
                "set-confirm-exit",
                wb.confirm_exit,
                wd.confirm_exit,
                L(
                    "Ask before quitting with active torrents",
                    "Спрашивать перед выходом, если раздачи работают",
                ),
                L(
                    "Quit asks first while something downloads or seeds.",
                    "Перед выходом спросит, пока что-то качается или раздаётся.",
                ),
                |a| &mut a.behaviour.confirm_exit,
                p,
                window,
                cx,
            ))
            .row(self.app_switch(
                "set-confirm-recheck",
                wb.confirm_recheck,
                wd.confirm_recheck,
                L(
                    "Ask before checking files again",
                    "Спрашивать перед перепроверкой",
                ),
                L(
                    "A recheck reads every piece and stops a download while it runs.",
                    "Перепроверка читает каждый кусок и останавливает загрузку на это время.",
                ),
                |a| &mut a.behaviour.confirm_recheck,
                p,
                window,
                cx,
            ))
            .row(self.app_switch(
                "set-speed-title",
                wb.speed_in_title,
                wd.speed_in_title,
                L("Speeds in the title bar", "Скорость в заголовке окна"),
                L(
                    "The window's title and taskbar button show the download and upload speed.",
                    "Заголовок окна и кнопка на панели задач показывают скорость приёма и отдачи.",
                ),
                |a| &mut a.behaviour.speed_in_title,
                p,
                window,
                cx,
            ))
            .row(self.lock_row(app, p, window, cx));

        // ---- The session
        let eb = &s.behaviour;
        let ed = &defaults::engine().behaviour;
        let torrents = ui::Group::new(L("Torrents", "Раздачи"))
            .row(self.engine_switch(
                "set-start-paused",
                eb.start_paused,
                ed.start_paused,
                L("Start the session paused", "Запускать сессию на паузе"),
                L(
                    "BoltTorrent starts with every torrent stopped; «Resume the session» in the command palette (Ctrl+P) resumes them, as does unticking Edit → Pause the session in Classic.",
                    "BoltTorrent запускается с остановленными раздачами; продолжить их можно командой «Продолжить сессию» (Ctrl+P) или в Классике снять отметку «Правка → Приостановить сессию».",
                ),
                |b| &mut b.start_paused,
                p,
                window,
                cx,
            ))
            .row(self.engine_switch(
                "set-motw",
                eb.mark_of_the_web,
                ed.mark_of_the_web,
                L(
                    "Mark downloaded files as from the internet",
                    "Помечать скачанные файлы как полученные из интернета",
                ),
                L(
                    "Windows' Mark-of-the-Web on finished Intake files, so SmartScreen and Office check them. Air never writes it.",
                    "Отметка Windows «из интернета» на готовых файлах Приёмной, чтобы их проверяли SmartScreen и Office. Эфир её не пишет.",
                ),
                |b| &mut b.mark_of_the_web,
                p,
                window,
                cx,
            ));

        // ---- File associations
        let default_apps = ui::Row::new(
            "set-default-apps-row",
            L("Windows default apps", "Приложения по умолчанию в Windows"),
        )
        .hint(L(
            "Windows' own page, to make BoltTorrent the app for .torrent files and magnet links.",
            "Страница Windows, где BoltTorrent назначается программой для .torrent и magnet-ссылок.",
        ))
        .control(
            ui::button(
                "set-default-apps",
                Some("external-link"),
                L("Open", "Открыть"),
                p,
            )
            .on_click(cx.listener(|_, _, _, cx| cx.open_url("ms-settings:defaultapps"))),
        );
        let files = ui::Group::new(L("File associations", "Связь с файлами"))
            .rows(self.associations(p, window, cx))
            .row(default_apps);

        div()
            .flex()
            .flex_col()
            .child(interface.build(p))
            .child(startup.build(p))
            .child(power.build(p))
            .child(confirm.build(p))
            .child(torrents.build(p))
            .child(files.build(p))
    }

    /// An on/off setting of the window's settings: the whole row switches it; changed against
    /// `default` (what a new install has).
    #[allow(clippy::too_many_arguments)]
    fn app_switch(
        &mut self,
        id: &'static str,
        on: bool,
        default: bool,
        title: &'static str,
        hint: &'static str,
        flag: AppFlag,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Row {
        ui::switch_row(id, on, title, p, window, cx)
            .hint(hint)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edit_app(cx, |a| {
                    let f = flag(a);
                    *f = !*f;
                })
            }))
            .changed(
                on != default,
                cx.listener(move |this, _, _, cx| this.edit_app(cx, |a| *flag(a) = default)),
            )
    }

    /// An on/off setting of the engine's behaviour, as `app_switch`.
    #[allow(clippy::too_many_arguments)]
    fn engine_switch(
        &mut self,
        id: &'static str,
        on: bool,
        default: bool,
        title: &'static str,
        hint: &'static str,
        flag: EngineFlag,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Row {
        ui::switch_row(id, on, title, p, window, cx)
            .hint(hint)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edit_engine_behaviour(cx, |b| {
                    let f = flag(b);
                    *f = !*f;
                })
            }))
            .changed(
                on != default,
                cx.listener(move |this, _, _, cx| {
                    this.edit_engine_behaviour(cx, |b| *flag(b) = default)
                }),
            )
    }

    /// The window's language; «Отменить» brings the old one back.
    fn pick_lang(&mut self, l: Lang, cx: &mut Context<Self>) {
        let old = lang();
        if l == old {
            return;
        }
        self.model.update(cx, |m, cx| m.set_lang(l, cx));
        self.saved(
            move |this, cx| this.model.update(cx, |m, cx| m.set_lang(old, cx)),
            cx,
        );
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

    /// `FileAssociations`: two switches, shown at once and put back if Windows refuses; while
    /// Windows is asked, or when it would not say, one row that tells so.
    fn associations(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        let title = L(
            "Open .torrent files and magnet links in BoltTorrent",
            "Открывать .torrent и magnet-ссылки в BoltTorrent",
        );
        let a = match &self.assoc {
            Some(Load::Ready(a)) => *a,
            Some(Load::Failed) => {
                return vec![
                    ui::Row::new("set-assoc-failed", title)
                        .error(Some(L(
                            "Couldn't ask Windows which files open in BoltTorrent.",
                            "Не удалось узнать у Windows, какие файлы открывает BoltTorrent.",
                        )))
                        .control(
                            ui::button(
                                "set-assoc-retry",
                                Some("rotate-ccw"),
                                L("Try again", "Повторить"),
                                p,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.load_gen += 1;
                                this.load_associations(cx);
                            })),
                        ),
                ];
            }
            _ => {
                return vec![
                    ui::Row::new("set-assoc-wait", title)
                        .hint(L("Asking Windows…", "Спрашиваем Windows…")),
                ];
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
        rows.into_iter()
            .map(|(id, on, title, text, torrent)| {
                ui::switch_row(id, on, title, p, window, cx)
                    .hint(text)
                    .keywords("association default app ассоциация по умолчанию")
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
                    }))
            })
            .collect()
    }

    /// Asks Windows for `next`; «Отменить» asks it for `prev` again.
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
        self.saved(move |this, cx| this.put_associations(next, prev, cx), cx);
    }
}
