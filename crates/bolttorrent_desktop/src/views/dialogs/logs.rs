//! The app log (components/Logs.tsx): the engine's log lines as they come, with a level filter
//! and a search. The lines are in `AppModel::log_lines`. Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{
    i18n::{L, Lang, lang},
    model::AppModel,
    theme,
    views::dialog_stub,
};

pub struct LogsView {
    model: Entity<AppModel>,
}

impl LogsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for LogsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        if !m.logs_open {
            return div().into_any_element();
        }
        let n = m.log_lines.len();
        let last = m
            .log_lines
            .last()
            .map(|l| format!(" · {} {}", l.level.as_str(), l.text))
            .unwrap_or_default();
        let detail = match lang() {
            Lang::En => format!("{n} lines{last}"),
            Lang::Ru => format!("строк: {n}{last}"),
        };
        let p = theme::colors(cx);
        dialog_stub(
            "logs",
            L("Log", "Журнал"),
            detail,
            820.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.open_logs(false, cx))),
        )
    }
}
