//! BoltTorrent is installed (the same build, or Settings > Apps «Modify»): repair, change, remove.

use gpui_kit::{Context, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px};

use crate::ui::{
    SetupView,
    kit::{self, Kind, Page, any},
    state::State,
    theme::Palette,
};
use bolttorrent_setup::i18n::L;

pub fn page(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Page {
    let version = s
        .installed
        .as_deref()
        .map(|v| format!("{} {v} · {}", L("Version", "Версия"), s.dir.display()))
        .unwrap_or_else(|| s.dir.display().to_string());
    let can_repair = s.ours.is_some();
    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(kit::heading(L("BoltTorrent is installed", "BoltTorrent установлен"), p))
        .child(kit::small(&version, p))
        .child(div().h(px(6.)))
        .child(
            kit::choice(
                "repair",
                "wrench",
                L("Repair", "Исправить"),
                if can_repair {
                    L(
                        "Puts back the program's files and shortcuts. Your list is not touched.",
                        "Вернёт файлы программы и ярлыки. Список раздач не тронет.",
                    )
                } else {
                    L(
                        "This copy of the setup has no files to repair from.",
                        "В этой копии установщика нет файлов для исправления.",
                    )
                },
                can_repair,
                p,
            )
            .on_click(cx.listener(move |v, _, _, cx| {
                if can_repair {
                    v.repair(cx)
                }
            })),
        )
        .child(
            kit::choice(
                "change",
                "sliders-horizontal",
                L("Change", "Изменить"),
                L(
                    "Desktop shortcut, start with Windows, .torrent files and magnet links.",
                    "Ярлык, запуск вместе с Windows, файлы .torrent и magnet-ссылки.",
                ),
                true,
                p,
            )
            .on_click(cx.listener(|v, _, _, cx| v.open_change(cx))),
        )
        .child(
            kit::choice(
                "uninstall",
                "trash",
                L("Uninstall", "Удалить"),
                L(
                    "Removes the program. You choose whether your list goes too.",
                    "Удалит программу. Список раздач — на ваш выбор.",
                ),
                true,
                p,
            )
            .on_click(cx.listener(|v, _, _, cx| v.ask_uninstall(cx))),
        );
    let close = kit::button("close", L("Close", "Закрыть"), Kind::Secondary, true, p)
        .on_click(cx.listener(|v, _, window, cx| v.close(window, cx)));
    Page {
        body: any(body),
        left: vec![],
        right: vec![any(close)],
    }
}
