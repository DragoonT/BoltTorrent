//! «Соединения» (Connections): peers and upload slots, Intake's download queue, how finished
//! Intake downloads seed, and what the peer list shows. Its rows are in `limits.rs`
//! (`slot_rows`, `queue_extras`, `share_rows`) and `peerlist.rs`; the page is built here.

use gpui_kit::{
    Context, Div, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{Key, Num, SettingsView, defaults, ui};
use crate::{
    api::{AppSettings, EngineSettings},
    i18n::L,
    theme::Palette,
};

/// The ratios of «Раздавать до»; None never stops.
const RATIOS: [Option<f32>; 5] = [Some(1.0), Some(1.5), Some(2.0), Some(3.0), None];

/// Which of `RATIOS` a limit is (a limit set elsewhere to another value is none of them).
fn ratio_index(limit: Option<f32>) -> Option<usize> {
    RATIOS.iter().position(|r| match (r, limit) {
        (Some(a), Some(b)) => (a - b).abs() < 0.01,
        (None, None) => true,
        _ => false,
    })
}

impl SettingsView {
    pub(super) fn connections(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let d = defaults::engine();

        let peers = ui::Group::new(L("Peers and slots", "Пиры и слоты"))
            .row(self.num_row(
                Num::new(
                    Key::PeersGlobal,
                    L("Peers at once, all torrents", "Пиров одновременно на все раздачи"),
                    s.peer_limit_global,
                )
                .hint(L(
                    "Connections to peers across every torrent. Empty means no limit.",
                    "Соединений с пирами на все раздачи вместе. Пусто — без предела.",
                ))
                .default(d.peer_limit_global),
                p,
                window,
                cx,
            ))
            .row(self.num_row(
                Num::new(
                    Key::PeersDefault,
                    L("Peers per torrent", "Пиров на раздачу"),
                    s.peer_limit_default,
                )
                .hint(L(
                    "For torrents without a limit of their own; set one in a torrent's details. Empty means no limit.",
                    "Для раздач без своего предела — его задают в подробностях раздачи. Пусто — без предела.",
                ))
                .default(d.peer_limit_default),
                p,
                window,
                cx,
            ))
            .rows(self.slot_rows(s, p, window, cx));

        let queue = ui::Group::new(L("Download queue", "Очередь загрузок"))
            .intake()
            .row(self.num_row(
                Num::new(
                    Key::Downloads,
                    L("Downloads at once", "Качать одновременно"),
                    Some(s.max_active_downloads),
                )
                .hint(L(
                    "The rest wait in the queue. A forced torrent does not count.",
                    "Остальные ждут в очереди. Запущенные вне очереди не считаются.",
                ))
                .empty("3")
                .default(Some(d.max_active_downloads)),
                p,
                window,
                cx,
            ))
            .rows(self.queue_extras(s, p, window, cx));

        let seeds = self.num_row(
            Num::new(
                Key::Seeds,
                L("Seeding at once", "Раздаются одновременно"),
                s.max_active_seeds,
            )
            .hint(L(
                "Finished downloads that seed at the same time; the rest wait their turn. Air always seeds everything. Empty means no limit.",
                "Сколько готовых загрузок раздаются одновременно, остальные ждут. Эфир раздаёт всё. Пусто — без предела.",
            ))
            .default(d.max_active_seeds),
            p,
            window,
            cx,
        );
        let ratio = self.ratio_row(s.default_ratio_limit, p, cx);
        let seed_time = self.num_row(
            Num::new(
                Key::SeedTime,
                L("Stop seeding after", "Остановить раздачу через"),
                s.default_seed_time_mins,
            )
            .hint(L(
                "Minutes of seeding, or the ratio limit, whichever comes first. A torrent's own limit wins. Empty means off.",
                "Минут раздачи или предел рейтинга — что наступит раньше. Свой предел раздачи важнее. Пусто — выключено.",
            ))
            .unit(L("min", "мин"))
            .empty(L("off", "выключено"))
            .default(d.default_seed_time_mins),
            p,
            window,
            cx,
        );
        let seeding = ui::Group::new(L("Seeding after download", "Раздача после загрузки"))
            .intake()
            .row(seeds)
            .row(ratio)
            .row(seed_time)
            .rows(self.share_rows(s, p, window, cx));

        let peer_list =
            ui::Group::new(L("Peer list", "Список пиров")).rows(self.peer_list(app, p, window, cx));

        div()
            .flex()
            .flex_col()
            .child(peers.build(p))
            .child(queue.build(p))
            .child(seeding.build(p))
            .child(peer_list.build(p))
    }

    /// «Раздавать до»: the ratio new downloads seed to (Tablo's side panel sets the same).
    fn ratio_row(&mut self, limit: Option<f32>, p: &Palette, cx: &mut Context<Self>) -> ui::Row {
        let labels = [
            L("1.0×", "1,0×"),
            L("1.5×", "1,5×"),
            L("2.0×", "2,0×"),
            L("3.0×", "3,0×"),
            "∞",
        ];
        let now = ratio_index(limit);
        // A limit set elsewhere (the Web UI, the API: 1.2×) is none of the five: it shows as a
        // chosen segment of its own, in its place by size, so the row says what is set.
        let mut own = limit.filter(|_| now.is_none());
        let mut control = ui::segmented(p);
        for (i, label) in labels.into_iter().enumerate() {
            if let Some(r) = own
                && RATIOS[i].is_none_or(|v| r < v)
            {
                control = control.child(
                    ui::segment("set-ratio-own", crate::format::ratio(f64::from(r)), true, p)
                        .debug_selector(|| "set-ratio-own".into()),
                );
                own = None;
            }
            let on = now == Some(i);
            let item = ui::segment(SharedString::from(format!("set-ratio-{i}")), label, on, p);
            control = control.child(if on {
                item
            } else {
                item.on_click(cx.listener(move |this, _, _, cx| this.set_ratio(RATIOS[i], cx)))
            });
        }
        let d = defaults::engine().default_ratio_limit;
        ui::Row::new("set-ratio-row", L("Seed up to", "Раздавать до"))
            .keywords("ratio share limit seeding рейтинг ратио предел раздача")
            .hint(L(
                "How much a new download sends before it stops; ∞ never stops. A torrent's own limit is in its details.",
                "Сколько новая загрузка отдаст, прежде чем остановиться; ∞ — без остановки. Свой предел — в подробностях раздачи.",
            ))
            .control(control)
            .changed(
                ratio_index(limit) != ratio_index(d),
                cx.listener(move |this, _, _, cx| this.set_ratio(d, cx)),
            )
    }

    /// Sets the ratio new downloads seed to («Отменить» puts the old one back).
    fn set_ratio(&mut self, r: Option<f32>, cx: &mut Context<Self>) {
        let Some(old) = self.engine(cx).map(|s| s.default_ratio_limit) else {
            return;
        };
        let what = L(
            "Couldn't change the ratio limit",
            "Не удалось сменить предел раздачи",
        );
        self.call(what, cx, move |b| b.set_default_ratio(r));
        self.saved(move |this, cx| this.set_ratio(old, cx), cx);
    }
}
