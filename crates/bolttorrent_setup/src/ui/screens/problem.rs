//! Something stopped the run (nothing was left half done): what happened and what can be done.

use gpui_kit::{Context, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px};

use crate::ui::{
    SetupView,
    kit::{self, Kind, Page, any},
    state::{ProblemKind, State},
    theme::Palette,
};
use bolttorrent_setup::i18n::L;

pub fn page(s: &State, p: &Palette, cx: &mut Context<SetupView>) -> Page {
    let Some(problem) = s.problem.clone() else {
        return Page {
            body: any(div()),
            left: vec![],
            right: vec![],
        };
    };
    let tint = match problem.kind {
        ProblemKind::Running | ProblemKind::Newer | ProblemKind::NotInstalled => p.amber,
        ProblemKind::Damaged | ProblemKind::Other => p.red,
    };
    let body = div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            gpui_kit::svg()
                .path("icons/triangle-alert.svg")
                .size(px(40.))
                .text_color(tint),
        )
        .child(div().h(px(4.)))
        .child(kit::heading(&problem.title, p))
        .child(kit::lead(&problem.message, p))
        .child(div().h(px(6.)))
        .child(kit::notes(&s.notes, p));
    let close = |label| {
        kit::button("close", label, Kind::Secondary, true, p)
            .on_click(cx.listener(|v, _, window, cx| v.close(window, cx)))
    };
    let (left, right) = match problem.kind {
        ProblemKind::Running => (
            vec![any(close(L("Cancel", "Отмена")))],
            vec![
                any(
                    kit::button("force", L("Close it by force", "Закрыть принудительно"), Kind::Secondary, true, p)
                        .on_click(cx.listener(|v, _, _, cx| v.force_close(cx))),
                ),
                any(
                    kit::button("retry", L("Try again", "Повторить"), Kind::Primary, true, p)
                        .on_click(cx.listener(|v, _, _, cx| v.retry(cx))),
                ),
            ],
        ),
        ProblemKind::Newer => (
            vec![any(
                kit::button("anyway", L("Install anyway", "Всё равно установить"), Kind::Secondary, true, p)
                    .on_click(cx.listener(|v, _, _, cx| v.install_anyway(cx))),
            )],
            vec![any(
                kit::button("close", L("Close", "Закрыть"), Kind::Primary, true, p)
                    .on_click(cx.listener(|v, _, window, cx| v.close(window, cx))),
            )],
        ),
        ProblemKind::Damaged | ProblemKind::NotInstalled => {
            (vec![], vec![any(close(L("Close", "Закрыть")))])
        }
        ProblemKind::Other => (
            vec![any(close(L("Close", "Закрыть")))],
            vec![any(
                kit::button("retry", L("Try again", "Повторить"), Kind::Primary, true, p)
                    .on_click(cx.listener(|v, _, _, cx| v.retry(cx))),
            )],
        ),
    };
    Page { body: any(body), left, right }
}
