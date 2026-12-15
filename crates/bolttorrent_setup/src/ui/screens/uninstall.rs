//! «Uninstall BoltTorrent?»: the list stays unless the box is ticked.

use gpui_kit::{Context, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px};

use crate::ui::{
    SetupView,
    kit::{self, Kind, Page, any},
    state::{Screen, State},
    theme::Palette,
};
use bolttorrent_setup::i18n::L;

pub fn page(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Page {
    let hint = format!(
        "{} {}. {}",
        L("Moves", "Папка"),
        s.data_dir.display(),
        L(
            "to the Recycle Bin. Downloaded files are never touched.",
            "уйдёт в Корзину. Скачанные файлы не трогаются никогда.",
        )
    );
    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(kit::heading(L("Uninstall BoltTorrent?", "Удалить BoltTorrent?"), p))
        .child(kit::lead(
            L(
                "The program, its shortcuts and its entry in Settings › Apps go. .torrent files and magnet links go back to the program that opened them before.",
                "Удалятся программа, её ярлыки и запись в «Параметрах». Файлы .torrent и magnet-ссылки вернутся программе, которая открывала их раньше.",
            ),
            p,
        ))
        .child(div().h(px(6.)))
        .child(
            kit::tick_row(
                "delete-data",
                s.delete_data,
                L(
                    "Also delete my list of torrents and settings",
                    "Удалить также мой список раздач и настройки",
                ),
                Some(&hint),
                p,
            )
            .on_click(cx.listener(|v, _, _, cx| v.toggle_delete_data(cx))),
        );
    // opened from Settings > Apps «Uninstall», Cancel closes; from the maintenance page, it goes back
    let cancel = if s.back == Screen::ConfirmUninstall {
        kit::button("cancel", L("Cancel", "Отмена"), Kind::Secondary, true, p)
            .on_click(cx.listener(|v, _, window, cx| v.close(window, cx)))
    } else {
        kit::button("back", L("Back", "Назад"), Kind::Secondary, true, p)
            .on_click(cx.listener(|v, _, _, cx| v.back(cx)))
    };
    let remove = kit::button("remove", L("Uninstall", "Удалить"), Kind::Danger, true, p)
        .on_click(cx.listener(|v, _, _, cx| v.uninstall(cx)));
    Page {
        body: any(body),
        left: vec![any(cancel)],
        right: vec![any(remove)],
    }
}
