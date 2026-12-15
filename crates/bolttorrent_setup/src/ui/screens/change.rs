//! «Change»: the four choices, applied without touching the program's files.

use gpui_kit::{Context, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px};

use super::options;
use crate::ui::{
    SetupView,
    kit::{self, Kind, Page, any},
    state::State,
    theme::Palette,
};
use bolttorrent_setup::i18n::L;

pub fn page(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Page {
    let changed = s.options != s.current;
    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(kit::heading(L("Change BoltTorrent", "Изменить BoltTorrent"), p))
        .child(kit::lead(
            L(
                "The program and your list stay as they are.",
                "Программа и список раздач останутся как есть.",
            ),
            p,
        ))
        .child(div().h(px(4.)))
        .child(options::list(s, p, cx));
    let back = kit::button("back", L("Back", "Назад"), Kind::Secondary, true, p)
        .on_click(cx.listener(|v, _, _, cx| v.back(cx)));
    let apply = kit::button("apply", L("Apply", "Применить"), Kind::Primary, changed, p)
        .on_click(cx.listener(move |v, _, _, cx| {
            if changed {
                v.apply_change(cx)
            }
        }));
    Page {
        body: any(body),
        left: vec![any(back)],
        right: vec![any(apply)],
    }
}
