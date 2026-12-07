//! The add dialog (components/Gate.tsx): a .torrent, magnet or link → preview → where and what
//! → add, for the tab it was opened on (green Air, blue Intake). Files dropped on the window,
//! Ctrl+O, Ctrl+V with a link and a second launch open it (`AppModel::receive`). Stub until
//! ported; pick files with `cx.prompt_for_paths`.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{
    api::{Kind, Source},
    i18n::{L, Lang, lang},
    model::AppModel,
    theme,
    views::dialog_stub,
};

pub struct GateView {
    model: Entity<AppModel>,
}

impl GateView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for GateView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let Some(gate) = m.gate.clone() else {
            return div().into_any_element();
        };
        let tab = match gate.kind {
            Kind::Air => L("Air", "Эфир"),
            Kind::Intake => L("Intake", "Приёмная"),
        };
        let what = match &gate.source {
            None => L("no file yet", "файл ещё не выбран").to_owned(),
            Some(Source::File(f)) => f.clone(),
            Some(Source::Magnet(_)) => L("a magnet link", "magnet-ссылка").to_owned(),
            Some(Source::Url(u)) => u.clone(),
        };
        let waiting = m.inbox.len();
        let detail = match lang() {
            Lang::En => format!("Add to {tab}: {what} · {waiting} waiting"),
            Lang::Ru => format!("Добавить в «{tab}»: {what} · ждут {waiting}"),
        };
        dialog_stub(
            "gate",
            L("Add a torrent", "Добавить торрент"),
            detail,
            640.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.open_gate(None, cx))),
        )
    }
}
