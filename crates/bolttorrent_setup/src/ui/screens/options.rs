//! The four choices, on the welcome page and on «Change».

use gpui_kit::{Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px};

use crate::ui::{
    SetupView,
    kit,
    state::{Opt, State},
    theme::Palette,
};
use bolttorrent_setup::i18n::L;

pub fn list(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Div {
    let o = s.options;
    let rows = [
        (
            Opt::Desktop,
            o.desktop_shortcut,
            L("Shortcut on the desktop", "Ярлык на рабочем столе"),
            None,
        ),
        (
            Opt::Autostart,
            o.autostart,
            L("Start with Windows", "Запускать вместе с Windows"),
            Some(L(
                "In the tray, so seeding goes on after a restart",
                "В трее, чтобы раздача шла и после перезагрузки",
            )),
        ),
        (
            Opt::Torrent,
            o.torrent,
            L("Open .torrent files in BoltTorrent", "Открывать файлы .torrent в BoltTorrent"),
            None,
        ),
        (
            Opt::Magnet,
            o.magnet,
            L("Open magnet links in BoltTorrent", "Открывать magnet-ссылки в BoltTorrent"),
            Some(L(
                "Uninstalling gives them back to the program that had them",
                "При удалении вернутся программе, которая открывала их раньше",
            )),
        ),
    ];
    let mut list = div().flex().flex_col().gap(px(2.));
    for (opt, on, label, hint) in rows {
        list = list.child(
            kit::tick_row(format!("opt-{opt:?}"), on, label, hint, p)
                .on_click(cx.listener(move |v, _, _, cx| v.toggle(opt, cx))),
        );
    }
    list
}
