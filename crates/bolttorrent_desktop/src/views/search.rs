//! Search (components/Search.tsx): a query to the Torznab indexers (Jackett, Prowlarr), results
//! to add to Intake. The query is `AppModel::search_query` (`--q`). Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{
    i18n::{L, Lang, lang},
    model::AppModel,
    theme,
    views::dialog_stub,
};

pub struct SearchView {
    model: Entity<AppModel>,
}

impl SearchView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for SearchView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        if !m.search_open {
            return div().into_any_element();
        }
        let q = &m.search_query;
        let detail = match lang() {
            Lang::En => format!("Query: \u{201c}{q}\u{201d}"),
            Lang::Ru => format!("Запрос: «{q}»"),
        };
        let p = theme::colors(cx);
        dialog_stub(
            "search",
            L("Search", "Поиск"),
            detail,
            900.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.open_search(false, cx))),
        )
    }
}
