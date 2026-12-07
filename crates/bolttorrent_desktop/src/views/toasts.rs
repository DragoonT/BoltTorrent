//! Toasts (`Toasts` of components/Overlays.tsx): short notes at the bottom centre, with an
//! optional button and a close button. They live in the model (`AppModel::toast`), which also
//! removes them when their time is up.

use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::{
    model::{AppModel, ToastTone},
    motion,
    theme::{self, glyph},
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let toasts = self.model.read(cx).toasts.clone();
        let mut column = div().flex().flex_col().items_center().gap_2();
        for t in toasts {
            let (svg, color) = match t.tone {
                ToastTone::Error => ("circle-x", p.red),
                ToastTone::Ok => ("circle-check", p.green),
                ToastTone::Info => ("info", p.blue),
            };
            let id = t.id;
            let (hover, hover_fg, raise_3) = (p.raise_2, p.text, p.raise_3);
            let mut toast = div()
                .id(SharedString::from(format!("toast-{id}")))
                .occlude()
                .max_w(px(640.))
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(10.))
                .pr(px(6.))
                .py(px(6.))
                .rounded(px(10.))
                .border_1()
                .border_color(p.line_2)
                .border_l_2()
                .bg(p.menu)
                .shadow(p.shadow_sm())
                .text_size(px(13.))
                .text_color(p.text)
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(24.))
                        .rounded_full()
                        .bg(color.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(theme::svg_icon(svg, 14., color)),
                )
                .child(div().flex_1().min_w_0().child(t.text.clone()));
            if let Some(a) = &t.action {
                toast = toast.child(
                    div()
                        .id(SharedString::from(format!("toast-{id}-action")))
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .bg(p.raise_2)
                        .hover(move |s| s.bg(raise_3))
                        .active(|s| s.opacity(0.84))
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .child(a.label.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |m, cx| m.run_toast_action(id, cx));
                        })),
                );
            }
            toast = toast.child(
                div()
                    .id(SharedString::from(format!("toast-{id}-close")))
                    .size(px(30.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(p.text_2)
                    .hover(move |s| s.bg(hover).text_color(hover_fg))
                    .active(|s| s.opacity(0.82))
                    .cursor_pointer()
                    .child(theme::icon_inherit(glyph::CANCEL, 13.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.dismiss(id, cx));
                    })),
            );
            column = column.child(motion::enter_fade_slide_y(
                toast,
                SharedString::from(format!("toast-anim-{id}")),
                10.,
                motion::MEDIUM,
            ));
        }
        // `.toasts`: centred, 18 px over the bottom edge, above everything.
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(18.))
            .flex()
            .justify_center()
            .child(column)
    }
}
