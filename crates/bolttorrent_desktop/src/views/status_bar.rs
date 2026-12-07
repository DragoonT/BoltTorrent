//! The status bar (components/StatusBar.tsx): speeds, peers, connections, session totals,
//! limits and the Log button, 30 px high. Stub until ported (`session_stats()` every 2 s).

use gpui_kit::{
    Context, Entity, FontWeight, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    px,
};

use crate::{
    format::speed,
    i18n::L,
    model::AppModel,
    theme::{self, glyph, size},
};

pub struct StatusBarView {
    model: Entity<AppModel>,
}

impl StatusBarView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for StatusBarView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let (down, up) = m.snap.as_deref().map_or((0, 0), |s| (s.down_bps, s.up_bps));
        div()
            .h(px(size::STATUS_BAR))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_4()
            .pl(px(24.))
            .pr_4()
            .border_t_1()
            .border_color(p.line)
            .bg(p.bg_2)
            .text_size(px(12.))
            .text_color(p.text_2)
            .whitespace_nowrap()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(theme::icon(glyph::DOWN, 10., p.text_2))
                    .child(speed(down)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(theme::icon(glyph::UP, 10., p.text_2))
                    .child(speed(up)),
            )
            .child(div().flex_1())
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_3)
                    .child(L("Status bar", "Строка состояния")),
            )
    }
}
