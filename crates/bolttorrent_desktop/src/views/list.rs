//! The list column (components/List.tsx and Menu.tsx): the tab's torrents as rows or a table,
//! search, filters, sort, bulk actions and the row menu. Stub until ported.
//!
//! Ctrl+F arrives as `UiEvent::FocusSearch` from the model: subscribe with
//! `cx.subscribe_in(&model, window, ...)` and focus the search input there.

use gpui_kit::{
    Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
};

use crate::{
    i18n::{L, Lang, count, lang},
    model::{AppModel, ViewMode},
    theme,
    views::stub,
};

pub struct ListView {
    model: Entity<AppModel>,
}

impl ListView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for ListView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let n = m.torrents_of(m.mode).len() as u64;
        let mut detail = count(
            n,
            ["torrent", "torrents"],
            ["торрент", "торрента", "торрентов"],
        );
        detail.push_str(match m.view {
            ViewMode::Rows => L(" · rows", " · строки"),
            ViewMode::Table => L(" · table", " · таблица"),
        });
        if let Some(t) = m.selected_torrent() {
            detail.push_str(" · ");
            detail.push_str(&t.name);
        }
        if !m.picked.is_empty() {
            detail.push_str(&match lang() {
                Lang::En => format!(" · {} picked", m.picked.len()),
                Lang::Ru => format!(" · выбрано {}", m.picked.len()),
            });
        }
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(stub(L("List", "Список"), detail, &p))
    }
}
