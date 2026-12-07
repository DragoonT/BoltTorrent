//! RSS (components/Rss.tsx): feeds, their items and the rules that add matching items to
//! Intake. Reload feeds and items when `AppModel::rss_rev` changes. Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{
    i18n::{L, Lang, lang},
    model::AppModel,
    theme,
    views::dialog_stub,
};

pub struct RssView {
    model: Entity<AppModel>,
}

impl RssView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for RssView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        if !m.rss_open {
            return div().into_any_element();
        }
        let detail = match lang() {
            Lang::En => format!("Feeds, items and rules · revision {}", m.rss_rev),
            Lang::Ru => format!("Ленты, записи и правила · ревизия {}", m.rss_rev),
        };
        let p = theme::colors(cx);
        dialog_stub(
            "rss",
            L("RSS", "RSS"),
            detail,
            900.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.open_rss(false, cx))),
        )
    }
}
