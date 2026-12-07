//! The side column (components/Side.tsx): what the tab has done today, the heatmap of the last
//! weeks and the journal of events. 300 px wide; in the table view it opens on demand. Stub
//! until ported; the heatmap is its own view inside it.

use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, px,
};

use crate::{
    i18n::{L, Lang, lang},
    model::AppModel,
    present::event_for,
    theme::{self, size},
    views::{heatmap::HeatmapView, stub},
};

pub struct SideView {
    model: Entity<AppModel>,
    heatmap: Entity<HeatmapView>,
}

impl SideView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        let heatmap = cx.new(|cx| HeatmapView::new(model.clone(), cx));
        Self { model, heatmap }
    }
}

impl Render for SideView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let events = m
            .events
            .iter()
            .filter(|e| event_for(e, m.mode, |h| m.kind_of(h)))
            .count();
        let detail = match lang() {
            Lang::En => format!("{events} events in this tab's journal"),
            Lang::Ru => format!("событий в журнале вкладки: {events}"),
        };
        div()
            .w(px(size::SIDE))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().h(px(150.)).child(self.heatmap.clone()))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(stub(L("Side", "Боковая колонка"), detail, &p)),
            )
    }
}
