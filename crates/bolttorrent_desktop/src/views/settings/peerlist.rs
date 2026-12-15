//! The peer list's settings under Connections (qBittorrent's "Resolve peer countries" and
//! "Resolve peer host names").

use gpui_kit::{Context, Window};

use super::{SettingsView, defaults, ui};
use crate::{api::AppSettings, i18n::L, theme::Palette};

type Flag = fn(&mut AppSettings) -> &mut bool;

impl SettingsView {
    /// The rows of «Список пиров»: what the peer tables show of each peer.
    pub(super) fn peer_list(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        type Words = &'static str;
        let rows: [(&'static str, bool, bool, &'static str, &'static str, Flag, Words); 2] = [
            (
                "set-peer-countries",
                app.resolve_peer_countries,
                defaults::PEER_COUNTRIES,
                L("Resolve peer countries", "Показывать страны пиров"),
                L(
                    "A Country column in the peer tables. The country database (IP to Country Lite by DB-IP.com, CC BY 4.0) is downloaded once a month over the regular network, never through Air's adapter.",
                    "Колонка «Страна» в таблицах пиров. База стран (IP to Country Lite от DB-IP.com, CC BY 4.0) скачивается раз в месяц по обычной сети, не через адаптер Эфира.",
                ),
                |a| &mut a.resolve_peer_countries,
                "geoip geo country countries flag страна страны флаг",
            ),
            (
                "set-peer-hosts",
                app.resolve_peer_hosts,
                defaults::PEER_HOSTS,
                L("Resolve peer host names", "Показывать имена хостов пиров"),
                L(
                    "Only for Intake's peers: the name is asked from the system's DNS, which would go around the adapter for Air's peers.",
                    "Только для пиров Приёмной: имя спрашивается у системного DNS, а для пиров Эфира такой запрос прошёл бы мимо адаптера.",
                ),
                |a| &mut a.resolve_peer_hosts,
                "dns host hostname resolve хост имя",
            ),
        ];
        rows.into_iter()
            .map(|(id, on, default, title, hint, flag, words)| {
                ui::switch_row(id, on, title, p, window, cx)
                    .hint(hint)
                    .keywords(words)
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
            })
            .collect()
    }
}
