//! The heatmap of daily totals (components/Heatmap.tsx), inside the side column: one cell a day
//! for the last 17 weeks. Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window};

use crate::{
    format::bytes,
    i18n::{L, Lang, lang},
    model::AppModel,
    theme,
    views::stub,
};

pub struct HeatmapView {
    model: Entity<AppModel>,
}

impl HeatmapView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for HeatmapView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let today = m.daily.last().map(|d| bytes(d.up)).unwrap_or_default();
        let detail = match lang() {
            Lang::En => format!("{} days · {today} sent today", m.daily.len()),
            Lang::Ru => format!("дней: {} · сегодня отдано {today}", m.daily.len()),
        };
        stub(L("Heatmap", "Тепловая карта"), detail, &p)
    }
}
