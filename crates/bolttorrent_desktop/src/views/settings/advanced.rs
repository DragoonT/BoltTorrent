//! qBittorrent's Options → Advanced & Logs: log detail, log file rotation, peer timeouts,
//! DHT bootstrap nodes, window refresh interval and shutdown wait.

use gpui_kit::{Context, Div, IntoElement as _, ParentElement as _, Styled as _, Window, div};

use super::{Key, SettingsView, ui};
use crate::{
    api::{AppSettings, EngineSettings},
    i18n::L,
    theme::Palette,
};

/// The keywords of Advanced & Logs, for the settings search.
pub const ADVANCED_KEYWORDS: &str = "advanced log debug trace level file backup rotate delete old timeout connect read write dht bootstrap nodes router refresh interval update shutdown quit exit wait same ip outgoing дополнительно журнал отладка файл копия тайм-аут таймаут соединение чтение запись dht узлы обновление интервал выход ожидание";

impl SettingsView {
    pub(super) fn advanced(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let eb = &s.behaviour;
        let b = &app.behaviour;
        let secs = L("s", "с");
        let mut body = div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Log & Diagnostics", "Журнал и диагностика"), true, p))
            .child(self.logs(app, p, window, cx))
            .child(self.log_file(app, p, window, cx))
            .child(ui::sub(L("Peers", "Пиры"), false, p))
            .child(
                self.number_row(
                    Key::ConnTimeout,
                    L("Peer connect timeout", "Время на соединение с пиром"),
                    L(
                        "How long a new connection may take before the peer is dropped. Empty: Air takes config.toml, Intake the engine's 10 s.",
                        "Сколько ждать нового соединения, прежде чем бросить пира. Пусто: Эфир берёт из config.toml, Приёмная — 10 с движка.",
                    )
                    .into(),
                    super::behaviour::value(Key::ConnTimeout, s, app),
                    secs,
                    L("default", "по умолчанию"),
                    p,
                    window,
                    cx,
                )
                .child(ui::badge_restart(p)),
            )
            .child(
                self.number_row(
                    Key::RwTimeout,
                    L("Peer read and write timeout", "Время на обмен с пиром"),
                    L(
                        "A connected peer that sends or takes nothing this long is dropped. Empty: the engine's 10 s (Air: config.toml).",
                        "Подключённый пир, который столько ничего не шлёт и не берёт, отключается. Пусто: 10 с движка (Эфир — из config.toml).",
                    )
                    .into(),
                    super::behaviour::value(Key::RwTimeout, s, app),
                    secs,
                    L("default", "по умолчанию"),
                    p,
                    window,
                    cx,
                )
                .child(ui::badge_restart(p)),
            );

        let nodes = eb.dht_bootstrap.join(", ");
        body = body.child(ui::sub("DHT", false, p)).child(
            self.text_block(
                Key::DhtNodes,
                L("First DHT nodes", "Первые узлы DHT"),
                L(
                    "host:port, separated by commas. Used when the DHT starts with nothing known; empty: the built-in list.",
                    "Хост:порт через запятую. Нужны, когда DHT начинает с нуля; пусто — встроенный список.",
                )
                .into(),
                Some(nodes),
                "router.bittorrent.com:6881, dht.transmissionbt.com:6881",
                Some(ui::badge_restart(p).into_any_element()),
                p,
                window,
                cx,
            ),
        );

        body.child(ui::sub(L("Window and quitting", "Окно и выход"), false, p))
            .child(self.number_row(
                Key::RefreshMs,
                L("Window refresh interval", "Интервал обновления окна"),
                L(
                    "How often the list and figures are redrawn. The speed graph keeps every half second.",
                    "Как часто перерисовываются список и цифры. График скорости всё равно получает каждые полсекунды.",
                )
                .into(),
                Some(b.refresh_ms),
                L("ms", "мс"),
                "500",
                p,
                window,
                cx,
            ))
            .child(self.number_row(
                Key::ShutdownSecs,
                L("Wait when quitting", "Ждать при выходе"),
                L(
                    "At most this long for trackers to hear the goodbye; the list is saved first. Empty: as long as it takes.",
                    "Не дольше этого трекеры получают прощание; список сохраняется заранее. Пусто — сколько нужно.",
                )
                .into(),
                b.shutdown_timeout_secs,
                secs,
                L("no limit", "без предела"),
                p,
                window,
                cx,
            ))
    }
}
