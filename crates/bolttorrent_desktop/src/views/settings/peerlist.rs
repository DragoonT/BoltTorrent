//! The peer list's settings under Connections (qBittorrent's "Resolve peer countries" and
//! "Resolve peer host names") and the time left with seconds under General.

use gpui_kit::{
    Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{SettingsView, ui};
use crate::{api::AppSettings, i18n::L, theme::Palette};

type Flag = fn(&mut AppSettings) -> &mut bool;

impl SettingsView {
    fn flag_rows(
        &mut self,
        rows: Vec<(&'static str, bool, &'static str, &'static str, Flag)>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut body = div().flex().flex_col();
        for (id, on, title, text, flag) in rows {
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
        body
    }

    /// Under Connections: what the peer tables show of each peer.
    pub(super) fn peer_list(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows: Vec<(&'static str, bool, &'static str, &'static str, Flag)> = vec![
            (
                "set-peer-countries",
                app.resolve_peer_countries,
                L("Resolve peer countries", "Показывать страны пиров"),
                L(
                    "A Country column in the peer tables. The country database (IP to Country Lite by DB-IP.com, CC BY 4.0) is downloaded once a month over the regular network, never through Air's adapter.",
                    "Колонка «Страна» в таблицах пиров. База стран (IP to Country Lite от DB-IP.com, CC BY 4.0) скачивается раз в месяц по обычной сети, не через адаптер Эфира.",
                ),
                |a| &mut a.resolve_peer_countries,
            ),
            (
                "set-peer-hosts",
                app.resolve_peer_hosts,
                L("Resolve peer host names", "Показывать имена хостов пиров"),
                L(
                    "Only for Intake's peers: the name is asked from the system's DNS, which would go around the adapter for Air's peers.",
                    "Только для пиров Приёмной: имя спрашивается у системного DNS, а для пиров Эфира такой запрос прошёл бы мимо адаптера.",
                ),
                |a| &mut a.resolve_peer_hosts,
            ),
        ];
        div()
            .child(ui::sub(L("Peer list", "Список пиров"), false, p))
            .child(self.flag_rows(rows, p, window, cx))
    }

    /// Under General: how the time left reads.
    pub(super) fn eta_setting(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows: Vec<(&'static str, bool, &'static str, &'static str, Flag)> = vec![(
            "set-eta-seconds",
            app.eta_seconds,
            L(
                "Show seconds in time left",
                "Показывать секунды в оставшемся времени",
            ),
            L(
                "“1 min 20 s” instead of “1 min” in the lists and details.",
                "«1 мин 20 с» вместо «1 мин» в списках и подробностях.",
            ),
            |a| &mut a.eta_seconds,
        )];
        div()
            .child(ui::sub(L("Time left", "Оставшееся время"), false, p))
            .child(self.flag_rows(rows, p, window, cx))
    }
}
