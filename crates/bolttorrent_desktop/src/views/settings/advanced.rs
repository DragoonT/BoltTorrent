//! qBittorrent's Options → Advanced & Logs: log detail, the log file and its rotation, peer
//! timeouts, DHT bootstrap nodes, window refresh interval and shutdown wait. Groups of rows
//! (`ui`); the log rows are in `access.rs` (`logs`) and `behaviour.rs` (`log_file`).

use gpui_kit::{Context, Div, Focusable as _, ParentElement as _, Styled as _, Window, div};

use super::{Key, Num, SettingsView, behaviour, defaults, ui};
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
        let de = &defaults::engine().behaviour;
        let dw = &defaults::window().behaviour;
        let secs = L("s", "с");
        let timeout = |v: Option<u64>| v.map(|v| v.min(u64::from(u32::MAX)) as u32);

        let log = ui::Group::new(L("Log", "Журнал")).rows(self.logs(app, p, window, cx));
        let file =
            ui::Group::new(L("Log file", "Файл журнала")).rows(self.log_file(app, p, window, cx));

        let connect = self.num_row(
            Num::new(
                Key::ConnTimeout,
                L("Peer connect timeout", "Время на соединение с пиром"),
                behaviour::value(Key::ConnTimeout, s, app),
            )
            .hint(L(
                "How long a new connection may take before the peer is dropped. Empty: Air takes config.toml, Intake the engine's 10 s. Takes effect after a restart.",
                "Сколько ждать нового соединения, прежде чем бросить пира. Пусто: Эфир берёт из config.toml, Приёмная — 10 с движка. Действует после перезапуска.",
            ))
            .unit(secs)
            .empty(L("default", "по умолчанию"))
            .default(timeout(de.peer_connect_timeout_secs)),
            p,
            window,
            cx,
        );
        let exchange = self.num_row(
            Num::new(
                Key::RwTimeout,
                L("Peer read and write timeout", "Время на обмен с пиром"),
                behaviour::value(Key::RwTimeout, s, app),
            )
            .hint(L(
                "A connected peer that sends or takes nothing this long is dropped. Empty: the engine's 10 s (Air: config.toml). Takes effect after a restart.",
                "Подключённый пир, который столько ничего не шлёт и не берёт, отключается. Пусто: 10 с движка (Эфир — из config.toml). Действует после перезапуска.",
            ))
            .unit(secs)
            .empty(L("default", "по умолчанию"))
            .default(timeout(de.peer_read_write_timeout_secs)),
            p,
            window,
            cx,
        );
        let peers = ui::Group::new(L("Peers", "Пиры")).row(connect).row(exchange);

        let dht = ui::Group::new("DHT").row(self.dht_row(s, p, window, cx));

        let refresh = self.num_row(
            Num::new(
                Key::RefreshMs,
                L("Window refresh interval", "Интервал обновления окна"),
                Some(app.behaviour.refresh_ms),
            )
            .hint(L(
                "How often the list and figures are redrawn. The speed graph still gets every half second.",
                "Как часто перерисовываются список и цифры. График скорости всё равно получает каждые полсекунды.",
            ))
            .unit(L("ms", "мс"))
            .empty("500")
            .default(Some(dw.refresh_ms)),
            p,
            window,
            cx,
        );
        let shutdown = self.num_row(
            Num::new(
                Key::ShutdownSecs,
                L("Wait when quitting", "Ждать при выходе"),
                app.behaviour.shutdown_timeout_secs,
            )
            .hint(L(
                "At most this long for trackers to hear the goodbye; the list is saved first. Empty: as long as it takes.",
                "Не дольше этого трекеры получают прощание; список сохраняется заранее. Пусто — сколько нужно.",
            ))
            .unit(secs)
            .empty(L("as long as it takes", "сколько нужно"))
            .default(dw.shutdown_timeout_secs),
            p,
            window,
            cx,
        );
        let quitting = ui::Group::new(L("Window and quitting", "Окно и выход"))
            .row(refresh)
            .row(shutdown);

        div()
            .flex()
            .flex_col()
            .child(log.build(p))
            .child(file.build(p))
            .child(peers.build(p))
            .child(dht.build(p))
            .child(quitting.build(p))
    }

    /// «Первые узлы DHT»: `host:port`, separated by commas, the whole width; saved when the box
    /// is left (`commit_dht_nodes`).
    fn dht_row(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Row {
        let title = L("First DHT nodes", "Первые узлы DHT");
        let state = self.field(
            Key::DhtNodes,
            Some(s.behaviour.dht_bootstrap.join(", ")),
            "router.bittorrent.com:6881, dht.transmissionbt.com:6881",
            window,
            cx,
        );
        self.titles.insert(Key::DhtNodes, title.into());
        let focus = state.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let error = self.fields.get(&Key::DhtNodes).and_then(|f| f.error.clone());
        let boxed = ui::text_box(&state, focus.clone(), focused, error.is_some(), None, p);
        ui::Row::new("set-dht-nodes", title)
            .hint(L(
                "host:port, separated by commas. Used when the DHT starts with nothing known; empty: the built-in list. Takes effect after a restart.",
                "Хост:порт через запятую. Нужны, когда DHT начинает с нуля; пусто — встроенный список. Действует после перезапуска.",
            ))
            .error(error)
            .keywords("bootstrap router")
            .wide()
            .focus_on_label(focus)
            .control(boxed)
            .changed(
                !s.behaviour.dht_bootstrap.is_empty(),
                cx.listener(|this, _, _, cx| {
                    this.edit_engine_behaviour(cx, |b| b.dht_bootstrap.clear())
                }),
            )
    }
}
