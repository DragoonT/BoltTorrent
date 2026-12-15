//! A first install (and an update): one main button; «Options» opens the choices.

use gpui_kit::{
    Context, InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, div, px,
};

use super::options;
use crate::ui::{
    SetupView,
    kit::{self, Kind, Page, any},
    state::{Screen, State},
    theme::Palette,
};
use bolttorrent_setup::i18n::{L, size};

pub fn page(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Page {
    let update = s.screen == Screen::Update;
    let (title, text) = if update {
        (
            L("Update BoltTorrent", "Обновление BoltTorrent"),
            L(
                "Your list of torrents and settings stay as they are. BoltTorrent closes for the update; its list is saved first.",
                "Список раздач и настройки останутся как есть. На время обновления BoltTorrent закроется, список сохранится.",
            ),
        )
    } else {
        (
            L("Install BoltTorrent", "Установка BoltTorrent"),
            L(
                "A torrent client that seeds through your VPN and downloads on the regular network.",
                "Торрент-клиент: раздаёт через VPN, качает по обычной сети.",
            ),
        )
    };
    let version = match (update, &s.installed, &s.ours) {
        (true, Some(old), Some(new)) => format!("{old} → {new}"),
        (_, _, Some(new)) => format!("{} {new} · {}", L("Version", "Версия"), size(s.size)),
        _ => String::new(),
    };
    let mut body = div().flex().flex_col().gap(px(10.));
    if !s.show_options {
        // the choices need the room
        body = body.child(kit::mark(p, 44.)).child(div().h(px(4.)));
    }
    body = body
        .child(kit::heading(title, p))
        .child(kit::lead(text, p))
        .child(kit::small(&version, p));
    if s.show_options {
        body = body.child(div().h(px(4.))).child(options::list(s, p, cx));
        if !update {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .child(kit::small(
                        &format!("{} {}", L("Folder:", "Папка:"), s.dir.display()),
                        p,
                    ))
                    .child(
                        div()
                            .id("pick-dir")
                            .text_size(crate::ui::theme::fs(12.))
                            .text_color(p.text_2)
                            .cursor_pointer()
                            .hover(|s| s.underline())
                            .child(L("Change…", "Изменить…"))
                            .on_click(cx.listener(|v, _, window, cx| v.pick_dir(window, cx))),
                    ),
            );
        }
    } else {
        body = body.child(kit::small(
            L(
                "For you only, no administrator rights needed.",
                "Только для вас, права администратора не нужны.",
            ),
            p,
        ));
    }
    let options = kit::button(
        "options",
        if s.show_options {
            L("Hide options", "Скрыть параметры")
        } else {
            L("Options", "Параметры")
        },
        Kind::Secondary,
        true,
        p,
    )
    .on_click(cx.listener(|v, _, _, cx| v.toggle_options(cx)));
    let main = kit::button(
        "install",
        if update {
            L("Update", "Обновить")
        } else {
            L("Install", "Установить")
        },
        Kind::Primary,
        true,
        p,
    )
    .on_click(cx.listener(|v, _, _, cx| v.install(cx)));
    Page {
        body: any(body),
        left: vec![any(options)],
        right: vec![any(main)],
    }
}
