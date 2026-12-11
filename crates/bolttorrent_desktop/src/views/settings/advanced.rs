//! qBittorrent's Options → Advanced, cut to what this engine really honours: the peer
//! timeouts, the DHT's first nodes, how often the window takes the engine's figures, how long
//! quitting waits, the question before a recheck; and the way to the options of the first wave
//! that already have their places. qBittorrent's "outgoing connections per second" and "allow
//! multiple connections from the same IP" are not here: the engine has no such limit, and it
//! already keeps one connection per address and port, so several from one IP are allowed.

use gpui_kit::{
    Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{Key, SettingsView, ui};
use crate::{
    api::{AppSettings, EngineSettings},
    i18n::L,
    model::SettingsSection,
    theme::Palette,
};

/// The keywords of the page, for the settings search.
pub const ADVANCED_KEYWORDS: &str = "advanced timeout connect read write dht bootstrap nodes router refresh interval update shutdown quit exit wait recheck confirm same ip outgoing дополнительно тайм-аут таймаут соединение чтение запись dht узлы обновление интервал выход ожидание проверка подтверждение";

/// The keywords of Behaviour.
pub const BEHAVIOUR_KEYWORDS: &str = "behaviour behavior confirm remove delete exit quit lock password title speed sleep seeding paused session mark of the web zone smartscreen default apps status bar tray поведение подтверждение удаление выход блокировка пароль заголовок скорость сон раздача пауза сессия отметка интернет приложения по умолчанию строка состояния трей";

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
            .child(ui::sub(L("Peers", "Пиры"), true, p))
            .child(self.number_row(
                Key::ConnTimeout,
                L("Peer connect timeout", "Время на соединение с пиром"),
                L(
                    "How long a new connection may take before the peer is dropped. Empty: Air takes the value of config.toml, Intake the engine's 10 s. Takes effect after a restart.",
                    "Сколько ждать нового соединения, прежде чем бросить пира. Пусто: Эфир берёт значение из config.toml, Приёмная — 10 с движка. Действует после перезапуска.",
                )
                .into(),
                super::behaviour::value(Key::ConnTimeout, s, app),
                secs,
                L("default", "по умолчанию"),
                p,
                window,
                cx,
            ))
            .child(self.number_row(
                Key::RwTimeout,
                L("Peer read and write timeout", "Время на обмен с пиром"),
                L(
                    "A connected peer that sends or takes nothing this long is dropped. Empty: the engine's 10 s (Air: config.toml). Takes effect after a restart.",
                    "Подключённый пир, который столько ничего не шлёт и не берёт, отключается. Пусто: 10 с движка (Эфир — из config.toml). Действует после перезапуска.",
                )
                .into(),
                super::behaviour::value(Key::RwTimeout, s, app),
                secs,
                L("default", "по умолчанию"),
                p,
                window,
                cx,
            ));

        let nodes = eb.dht_bootstrap.join(", ");
        body = body.child(ui::sub("DHT", false, p)).child(self.text_block(
            Key::DhtNodes,
            L("First DHT nodes", "Первые узлы DHT"),
            L(
                "host:port, separated by commas. Used when the DHT starts with nothing known; empty: the built-in list. Takes effect after a restart.",
                "Хост:порт через запятую. Нужны, когда DHT начинает с нуля; пусто — встроенный список. Действует после перезапуска.",
            )
            .into(),
            Some(nodes),
            "router.bittorrent.com:6881, dht.transmissionbt.com:6881",
            None,
            p,
            window,
            cx,
        ));

        body = body
            .child(ui::sub(L("Window and quitting", "Окно и выход"), false, p))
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
            .child(ui::toggle_row(
                ui::check_label(
                    "set-confirm-recheck",
                    b.confirm_recheck,
                    L("Ask before checking files again", "Спрашивать перед перепроверкой"),
                    Some(
                        L(
                            "A recheck reads every piece and stops a download while it runs.",
                            "Перепроверка читает каждый кусок и останавливает загрузку на это время.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| {
                        a.behaviour.confirm_recheck = !a.behaviour.confirm_recheck
                    })
                })),
                p,
            ));

        let links: [(&'static str, &str, &str, SettingsSection); 3] = [
            (
                "set-go-peers",
                L("Peer countries and host names", "Страны и имена пиров"),
                L(
                    "Flags, countries and reverse lookups of peers.",
                    "Флаги, страны и обратные имена пиров.",
                ),
                SettingsSection::Connections,
            ),
            (
                "set-go-eta",
                L("Seconds in time left", "Секунды в оставшемся времени"),
                L(
                    "With the other figures of the list.",
                    "Вместе с другими цифрами списка.",
                ),
                SettingsSection::General,
            ),
            (
                "set-go-trackers",
                L("Trackers and announcing", "Трекеры и анонсы"),
                L(
                    "Extra trackers, announce to all, tiers.",
                    "Дополнительные трекеры, анонс всем, уровни.",
                ),
                SettingsSection::Network,
            ),
        ];
        body = body.child(ui::sub(L("Elsewhere", "В других разделах"), false, p));
        for (id, title, text, to) in links {
            body = body.child(self.link_row(id, title, text, to, p, cx));
        }
        body
    }
}
