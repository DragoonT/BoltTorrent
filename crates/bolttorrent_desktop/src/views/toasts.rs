//! Toasts (Tablo): short notes that slide in at the bottom right, over the status bar, with an
//! optional button and a close button. A note that goes away by itself shows its time left as a
//! thin bar running out. They live in the model (`AppModel::toast`), which also removes them
//! when their time is up.

use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    model::{AppModel, ToastTone},
    motion,
    theme::{self, glyph, size},
    views::tablo::meters,
};

pub struct ToastsView {
    model: Entity<AppModel>,
}

impl ToastsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for ToastsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let toasts = self.model.read(cx).toasts.clone();
        let still = cx.reduce_motion();
        let mut ticking = false;
        let mut column = div().flex().flex_col().items_end().gap(px(8.));
        for t in toasts {
            let color = match t.tone {
                ToastTone::Error => p.red,
                ToastTone::Ok => p.k,
                ToastTone::Info => p.text_2,
            };
            let id = t.id;
            let (hover, hover_fg, raise_3) = (p.raise_2, p.text, p.raise_3);
            let left = (t.ttl > 0).then(|| {
                let spent = t.born.elapsed().as_secs_f32() / t.ttl as f32;
                (1. - spent).clamp(0., 1.)
            });
            ticking |= left.is_some_and(|l| l > 0.);
            let action = t.action.as_ref().map(|a| {
                div()
                    .id(SharedString::from(format!("toast-{id}-action")))
                    .flex_shrink_0()
                    .h(px(28.))
                    .px(px(12.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .border_1()
                    .border_color(p.line_2)
                    .hover(move |s| s.bg(raise_3))
                    .active(|s| s.opacity(0.84))
                    .text_size(theme::fs(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child(a.label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.run_toast_action(id, cx));
                    }))
            });
            let mut line = div().flex().items_center().gap(px(10.));
            line = if t.awards.is_empty() {
                line.child(div().flex_shrink_0().size(px(7.)).rounded_full().bg(color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(if t.tone == ToastTone::Error {
                                p.red
                            } else {
                                p.text
                            })
                            .child(t.text.clone()),
                    )
                    .children(action)
            } else {
                // An unlock: its badges, what it is, and its button under the words.
                let action = action.map(IntoElement::into_any_element);
                line.child(crate::views::achievements::toast_line(&t, &p, action))
            };
            line = line.child(
                div()
                    .id(SharedString::from(format!("toast-{id}-close")))
                    .size(px(26.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(p.text_3)
                    .hover(move |s| s.bg(hover).text_color(hover_fg))
                    .active(|s| s.opacity(0.82))
                    .cursor_pointer()
                    .child(theme::icon_inherit(glyph::CANCEL, 12.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.dismiss(id, cx));
                    })),
            );
            let toast = div()
                .id(SharedString::from(format!("toast-{id}")))
                .occlude()
                .w(px(380.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .pl(px(14.))
                .pr(px(8.))
                .py(px(10.))
                .rounded(theme::r(14.))
                .border_1()
                .border_color(p.line_2)
                .bg(p.menu)
                .shadow(p.shadow())
                .text_size(theme::fs(12.5))
                .child(line)
                .when_some(left, |d, l| {
                    d.child(
                        div()
                            .pl(px(17.))
                            .pr(px(34.))
                            .child(meters::meter(l, 3., p.text_3, p.piece_miss).w_full()),
                    )
                });
            column = column.child(motion::enter_drawer(
                toast,
                SharedString::from(format!("toast-anim-{id}")),
                28.,
            ));
        }
        if ticking && !still {
            window.request_animation_frame();
        }
        // Bottom right, just over the status bar, above everything.
        div()
            .absolute()
            .right(px(16.))
            .bottom(px(size::STATUS_BAR + 12.))
            .child(column)
    }
}
