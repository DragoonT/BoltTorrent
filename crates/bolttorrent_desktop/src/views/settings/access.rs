//! Access (the local HTTP API and its port), Log (how much the log keeps, the way to it) and
//! Shortcuts (the keys of the window).

use std::rc::Rc;

use gpui_kit::{
    Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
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
        let (port_box, _) = self.input(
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
        div()
            .flex()
            .flex_col()
            .child(ui::toggle_row(
                ui::check_label(
                    "set-api",
                    app.api_enabled,
                    L("Local HTTP API", "Локальный HTTP API"),
                    Some(
                        L(
                            "Like rqbit's: the list and stats, adding, pausing, stream links and a playlist for VLC, metrics for Prometheus. Only on 127.0.0.1 — other computers can't reach it.",
                            "Как у rqbit: список и статистика, добавление, пауза, потоковые ссылки и плейлист для VLC, метрики для Prometheus. Только на 127.0.0.1 — с других компьютеров недоступен.",
                        )
                        .to_owned()
                        .into(),
                    ),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.api_enabled = !a.api_enabled)
                })),
                p,
            ))
            .child(
                ui::row(p)
                    .child(ui::label(L("Port", "Порт"), Some((port_line.into(), p.text_3)), p))
                    .child(port_box),
            )
    }

    pub(super) fn logs(&mut self, app: &AppSettings, p: &Palette, cx: &mut Context<Self>) -> Div {
        let labels = [
            L("errors only", "только ошибки"),
            L("errors and warnings", "ошибки и предупреждения"),
            L("normal", "обычный"),
            L("detailed", "подробный"),
            L("everything", "всё подряд"),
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
                                "A live stream of engine messages, like “Logs” in rqbit.",
                                "Живой поток сообщений движка, как «Logs» в rqbit.",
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

/// `dl.keys`: the shortcuts of the window.
pub(super) fn keys(p: &Palette) -> Div {
    let lines: [(&str, &str); 14] = [
        ("Ctrl+1 / Ctrl+2", L("Air / Intake", "Эфир / Приёмная")),
        (
            "Ctrl+O, Ctrl+V",
            L(
                "add a .torrent, paste a magnet or http link",
                "добавить .torrent, вставить magnet- или http-ссылку",
            ),
        ),
        ("Ctrl+Shift+N", L("create a .torrent", "создать .torrent")),
        ("Ctrl+K", L("search trackers", "поиск по трекерам")),
        ("Ctrl+R", L("RSS feeds", "RSS-ленты")),
        (
            "Ctrl+Shift+Q",
            L(
                "quiet mode (reduced speeds)",
                "тихий режим (снизить скорости)",
            ),
        ),
        (
            "Ctrl+Shift+T",
            L(
                "cycle theme (System / Dark / Light)",
                "переключить тему (Система / Тёмная / Светлая)",
            ),
        ),
        ("↑ ↓, Enter", L("select, details", "выбор, подробнее")),
        (
            "Shift+↑ ↓, Ctrl+A",
            L(
                "select several, select all",
                "выбрать несколько, выбрать все",
            ),
        ),
        (
            L("Space, Del", "Пробел, Del"),
            L("pause, remove", "пауза, убрать"),
        ),
        ("Alt+↑ ↓", L("queue order", "порядок очереди")),
        ("Ctrl+F, Esc", L("search, close", "поиск, закрыть")),
        ("Ctrl+L", L("app log", "журнал программы")),
        (
            L("Tab to the chart, ← →, Shift", "Tab на график, ← →, Shift"),
            L(
                "time on the chart, select a range",
                "время на графике, выделить промежуток",
            ),
        ),
    ];
    let mut out = div().pt(px(8.)).flex().flex_col().gap(px(6.));
    for (k, what) in lines {
        out = out.child(ui::key_line(k, what, p));
    }
    out
}
