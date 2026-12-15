//! A run in progress: the step and a bar. No buttons: a run takes seconds and cannot be left
//! half done (a failure is put back by itself).

use gpui_kit::{Context, ParentElement as _, Styled as _, div, px};

use crate::ui::{
    SetupView,
    kit::{self, Page, any},
    state::State,
    theme::Palette,
};
use bolttorrent_setup::{Action, i18n::L};

pub fn page(s: &State, p: &Palette, _cx: &mut Context<SetupView>) -> Page {
    let title = match s.action {
        Action::Install if s.installed.is_some() => L("Updating BoltTorrent", "Обновляем BoltTorrent"),
        Action::Install => L("Installing BoltTorrent", "Устанавливаем BoltTorrent"),
        Action::Repair => L("Repairing BoltTorrent", "Исправляем BoltTorrent"),
        Action::Modify => L("Changing options", "Меняем параметры"),
        Action::Uninstall => L("Removing BoltTorrent", "Удаляем BoltTorrent"),
    };
    let pct = format!("{} %", (s.progress.fraction * 100.).round() as u32);
    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(kit::mark(p, 44.))
        .child(div().h(px(4.)))
        .child(kit::heading(title, p))
        .child(div().h(px(18.)))
        .child(
            div()
                .flex()
                .justify_between()
                .child(kit::lead(&s.progress.label, p))
                .child(kit::lead(&pct, p)),
        )
        .child(kit::progress_bar(s.progress.fraction, p))
        .child(div().h(px(8.)))
        .child(kit::notes(&s.notes, p));
    Page {
        body: any(body),
        left: vec![any(kit::small(L("Please wait…", "Подождите…"), p))],
        right: vec![],
    }
}
