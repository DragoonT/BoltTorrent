//! After a run: installed, updated, repaired, changed («Start BoltTorrent»), or removed.

use gpui_kit::{Context, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px};

use crate::ui::{
    SetupView,
    kit::{self, Kind, Page, any},
    state::{Screen, State},
    theme::Palette,
};
use bolttorrent_setup::{Action, i18n::L};

pub fn page(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Page {
    let removed = s.screen == Screen::Removed;
    let mut path = None;
    let (title, text) = if removed {
        let text = if s.delete_data {
            L(
                "Your list of torrents and settings are in the Recycle Bin.",
                "Список раздач и настройки — в Корзине.",
            )
            .to_owned()
        } else {
            path = Some(s.data_dir.display().to_string());
            L(
                "Your list of torrents and settings stay where they were: install BoltTorrent again and it picks them up.",
                "Список раздач и настройки остались на месте: поставите BoltTorrent снова — он их подхватит.",
            )
            .to_owned()
        };
        (L("BoltTorrent is removed", "BoltTorrent удалён"), text)
    } else {
        let title = match s.action {
            Action::Install if s.installed.is_some() => L("BoltTorrent is updated", "BoltTorrent обновлён"),
            Action::Install => L("BoltTorrent is installed", "BoltTorrent установлен"),
            Action::Repair => L("BoltTorrent is repaired", "BoltTorrent исправлен"),
            Action::Modify | Action::Uninstall => L("Options changed", "Параметры изменены"),
        };
        (
            title,
            L(
                "You will find it in the Start menu.",
                "Он в меню «Пуск».",
            )
            .to_owned(),
        )
    };
    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            gpui_kit::svg()
                .path("icons/circle-check.svg")
                .size(px(44.))
                .text_color(p.text),
        )
        .child(div().h(px(4.)))
        .child(kit::heading(title, p))
        .child(kit::lead(&text, p))
        .children(path.map(|d| kit::small(&d, p)))
        .child(div().h(px(6.)))
        .child(kit::notes(&s.notes, p));
    let close = kit::button("close", L("Close", "Закрыть"), Kind::Secondary, true, p)
        .on_click(cx.listener(|v, _, window, cx| v.close(window, cx)));
    let mut right = vec![any(close)];
    if !removed && s.app.is_some() {
        right.push(any(
            kit::button("launch", L("Start BoltTorrent", "Запустить BoltTorrent"), Kind::Primary, true, p)
                .on_click(cx.listener(|v, _, window, cx| v.launch(window, cx))),
        ));
    }
    Page {
        body: any(body),
        left: vec![],
        right,
    }
}
