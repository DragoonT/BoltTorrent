//! Access (the local HTTP API and its port), Log (how much the log keeps, the way to it) and
//! Shortcuts (the keys of the window).

use std::rc::Rc;

use gpui_kit::{
    Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{Key, SettingsView, tr, ui};
use crate::{
    api::AppSettings,
    i18n::L,
    theme::{Palette, glyph},
    views::dialogs::{Btn, OnPick, Size, btn, select},
};

const LEVELS: [&str; 5] = ["error", "warn", "info", "debug", "trace"];

impl SettingsView {
    pub(super) fn access(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let port_line = if app.api_enabled {
            tr(
                format!("Address: http://127.0.0.1:{}/", app.api_port),
                format!("Адрес: http://127.0.0.1:{}/", app.api_port),
            )
        } else {
            L(
                "Turn on the API to get an address.",
                "Включите API, чтобы открыть адрес.",
            )
            .to_owned()
        };
        let (port_box, port_error) = self.input(
            Key::ApiPort,
            Some(app.api_port.to_string()),
            "",
            false,
            Some(96.),
            32.,
            p,
            window,
            cx,
        );
        let web = self.webui_blocks(p, window, cx);
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Local HTTP API", "Локальный HTTP API"), true, p))
            .child(ui::toggle_row(
                ui::check_label(
                    "set-api",
                    app.api_enabled,
                    L("Local HTTP API", "Локальный HTTP API"),
                    Some(
                        L(
                            "For other programs on this computer: the list and stats, adding, pausing, stream links and a playlist for VLC, metrics for Prometheus. Only on 127.0.0.1 — other computers can't reach it.",
                            "Для других программ на этом компьютере: список и статистика, добавление, пауза, потоковые ссылки и плейлист для VLC, метрики для Prometheus. Только на 127.0.0.1 — с других компьютеров недоступен.",
                        )
                        .to_owned()
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.api_enabled = !a.api_enabled)
                })),
                p,
            ))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Port", "Порт"),
                        Some(match port_error {
                            Some(e) => (e.into(), p.red),
                            None => (port_line.into(), p.text_3),
                        }),
                        p,
                    ))
                    .child(port_box),
            )
            .child(web)
    }

    pub(super) fn logs(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // Capitalised like the values of the other lists in Settings.
        let labels = [
            L("Errors only", "Только ошибки"),
            L("Errors and warnings", "Ошибки и предупреждения"),
            L("Normal", "Обычный"),
            L("Detailed", "Подробный"),
            L("Everything", "Всё подряд"),
        ];
        let choices: Vec<String> = labels.iter().map(|s| (*s).to_owned()).collect();
        let chosen = LEVELS.iter().position(|l| *l == app.log_level).unwrap_or(2);
        let pick: OnPick<Self> = Rc::new(|this: &mut Self, i, _, cx| {
            let Some(level) = LEVELS.get(i) else { return };
            this.edit_app(cx, |a| a.log_level = (*level).to_owned());
        });
        let open = self.menus.open == Some("set-log-level");
        let level = select(
            "set-log-level",
            &choices,
            chosen,
            30.,
            p,
            window,
            cx,
            |this: &mut Self| &mut this.menus,
            pick,
            open,
        );
        div()
            .flex()
            .flex_col()
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Log detail", "Подробность журнала"),
                        Some((
                            L(
                                "A detailed log helps sort out a problem with a tracker or a peer, but grows fast.",
                                "Подробный журнал помогает разобраться с трекером или пиром, но быстро растёт.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(level),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("App log", "Журнал программы"),
                        Some((
                            L(
                                "Engine messages as they come: what it is doing right now with trackers, peers and files.",
                                "Сообщения движка по ходу работы: что он прямо сейчас делает с трекерами, пирами и файлами.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(
                        btn(
                            "set-open-log",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::LOGS),
                            L("Open log", "Открыть журнал"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |m, cx| {
                                m.open_settings(false, None, cx);
                                m.open_logs(true, cx);
                            })
                        })),
                    ),
            )
    }
}

/// Grouped visual shortcut cards (`Settings → Shortcuts`).
pub(super) fn keys(p: &Palette) -> Div {
    let groups: [(&str, &[(&str, &str)]); 3] = [
        (
            L("Navigation & Search", "Навигация и поиск"),
            &[
                ("Ctrl+P", L("Command palette", "Палитра команд")),
                (
                    "Ctrl+1 / 2 / 3",
                    L("Tabs, in their order", "Вкладки по порядку"),
                ),
                ("Ctrl+F", L("Filter torrents", "Фильтр по списку")),
                ("Ctrl+K", L("Search Torznab indexers", "Поиск по трекерам")),
                ("Ctrl+R", L("RSS feeds & rules", "RSS-ленты и правила")),
                ("Ctrl+L", L("App log", "Журнал программы")),
                ("Ctrl+Shift+E", L("Event journal", "Журнал событий")),
                ("Ctrl+,", L("Settings", "Настройки")),
                ("Ctrl+Shift+M", L("Mini window", "Мини-окно")),
                ("Ctrl+Alt+L", L("Lock the window", "Заблокировать окно")),
                ("Esc", L("Close panel or dialog", "Закрыть панель или окно")),
            ],
        ),
        (
            L("Torrents & Queue", "Торренты и очередь"),
            &[
                (
                    "Ctrl+O, Ctrl+V",
                    L(
                        "Add .torrent, paste magnet or http link",
                        "Добавить .torrent, вставить magnet/http",
                    ),
                ),
                (
                    "Ctrl+Shift+O",
                    L("Add several links", "Добавить несколько ссылок"),
                ),
                ("Ctrl+Shift+N", L("Create a .torrent", "Создать .torrent")),
                ("↑ ↓, Enter", L("Select, open Details", "Выбор, подробнее")),
                (
                    "Shift+↑ ↓, Ctrl+A",
                    L(
                        "Select several, select all",
                        "Выбрать несколько, выбрать все",
                    ),
                ),
                (
                    "Ctrl+Shift+A",
                    L("Invert the selection", "Обратить выделение"),
                ),
                (
                    L("Space, Del", "Пробел, Del"),
                    L("Pause, remove", "Пауза, убрать"),
                ),
                ("Alt+↑ ↓", L("Queue order", "Порядок очереди")),
                (
                    "Alt+Home, Alt+End",
                    L("Top, bottom of the queue", "В начало, в конец очереди"),
                ),
                (
                    "Ctrl+Shift+F",
                    L("Force start, out of the queue", "Запустить вне очереди"),
                ),
                (
                    "Ctrl+Shift+R, Ctrl+Shift+U",
                    L(
                        "Check files, announce now",
                        "Проверить файлы, обновить трекеры",
                    ),
                ),
                (
                    "Alt+Enter",
                    L("Category, tags, limits", "Категория, метки, пределы"),
                ),
                (
                    "Ctrl+Alt+P, Ctrl+Alt+R",
                    L(
                        "Pause, resume every torrent of the tab",
                        "Остановить, продолжить все раздачи вкладки",
                    ),
                ),
                ("Ctrl+E", L("Open folder", "Открыть папку")),
                (
                    "Ctrl+C, Ctrl+Shift+C",
                    L("Copy name, magnet link", "Скопировать название, magnet"),
                ),
                ("Ctrl+S", L("Save .torrent", "Сохранить .torrent")),
            ],
        ),
        (
            L("View, Speed & Chart", "Вид, скорость и график"),
            &[
                (
                    "Ctrl+H",
                    L(
                        "Compact or expand speed chart",
                        "Свернуть или развернуть график",
                    ),
                ),
                (
                    "Ctrl+J, Ctrl+Shift+J",
                    L(
                        "Classic: show or hide the details pane, below or to the right",
                        "Классика: показать или скрыть подробности, снизу или справа",
                    ),
                ),
                ("Ctrl+Shift+Q", L("Quiet upload mode", "Тихий режим отдачи")),
                (
                    "Ctrl+Shift+T",
                    L("Cycle theme (System / Dark / Light)", "Переключить тему"),
                ),
                (
                    L("Tab, ← →, Shift", "Tab, ← →, Shift"),
                    L(
                        "Focus chart, scrub time, select range",
                        "График, время и выбор интервала",
                    ),
                ),
            ],
        ),
    ];
    let mut out = div().flex().flex_col();
    for (gi, (title, lines)) in groups.into_iter().enumerate() {
        out = out.child(ui::sub(title, gi == 0, p));
        let mut box_ = div()
            .rounded(crate::theme::r(10.))
            .bg(p.raise)
            .border_1()
            .border_color(p.line)
            .overflow_hidden()
            .flex()
            .flex_col();
        for (k, what) in lines {
            box_ = box_.child(ui::key_line(*k, *what, p));
        }
        out = out.child(box_);
    }
    out
}
