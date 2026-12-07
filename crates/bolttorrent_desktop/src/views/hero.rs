//! The hero (components/Hero.tsx): the tab's big number, half an hour of traffic as a graph with
//! the engine's events on it, and the brush that picks a stretch of it. 262 px high, full width.
//! Stub until ported.

use gpui_kit::{
    Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    linear_color_stop, linear_gradient, px,
};

use crate::{
    api::Kind,
    format::speed,
    i18n::{L, Lang, lang},
    model::AppModel,
    theme::{self, size},
    views::stub,
};

pub struct HeroView {
    model: Entity<AppModel>,
}

impl HeroView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for HeroView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let rate: u64 = m
            .torrents_of(m.mode)
            .iter()
            .map(|t| {
                if m.mode == Kind::Air {
                    t.up_bps
                } else {
                    t.down_bps
                }
            })
            .sum();
        let secs = m.history.as_ref().map_or(0, |h| h.up.len());
        let detail = match lang() {
            Lang::En => format!(
                "{} {} · {} s of history · {} events",
                if m.mode == Kind::Air {
                    "Sending"
                } else {
                    "Receiving"
                },
                speed(rate),
                secs,
                m.events.len()
            ),
            Lang::Ru => format!(
                "{} {} · история {} с · событий {}",
                if m.mode == Kind::Air {
                    "Отдача"
                } else {
                    "Приём"
                },
                speed(rate),
                secs,
                m.events.len()
            ),
        };
        // `.hero`: a soft glow of the tab's colour in the top left over --bg-2.
        div()
            .h(px(size::HERO))
            .flex_shrink_0()
            .border_t_1()
            .border_b_1()
            .border_color(p.line)
            .bg(p.bg_2)
            .child(
                div()
                    .size_full()
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(p.k.opacity(0.06), 0.),
                        linear_color_stop(p.k.opacity(0.), 0.6),
                    ))
                    .p_4()
                    .child(stub(L("Hero", "Герой"), detail, &p)),
            )
    }
}
