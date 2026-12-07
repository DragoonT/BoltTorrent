//! The regions of the window, one module each, in the places of the React components (see
//! docs/internal/gpui-port.md). Every region is a GPUI view entity made the same way:
//!
//! ```ignore
//! pub struct HeroView { model: Entity<AppModel> }
//!
//! impl HeroView {
//!     pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
//!         // Draw again whenever the model changes.
//!         cx.observe(&model, |_, _, cx| cx.notify()).detach();
//!         Self { model }
//!     }
//! }
//!
//! impl Render for HeroView {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         let p = theme::colors(cx);          // the tokens of app.css
//!         let m = self.model.read(cx);         // the state of store.ts
//!         // read what you need from `m` into locals, then build elements; an action:
//!         // .on_click(cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| {
//!         //     let call = m.backend().set_paused(&hash, true);
//!         //     m.act(L("Couldn't pause", "Не удалось поставить на паузу"), call, cx).detach();
//!         // })))
//!     }
//! }
//! ```
//!
//! Until a region is ported it draws `stub`: its name over its box.

pub mod details;
pub mod dialogs;
pub mod heatmap;
pub mod hero;
pub mod list;
pub mod rss;
pub mod search;
pub mod settings;
pub mod side;
pub mod status_bar;
pub mod title_bar;
pub mod toasts;

use gpui_kit::{
    AnyElement, App, ClickEvent, Div, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    px,
};

use crate::{
    i18n::L,
    theme::{self, Palette, glyph},
};

/// The placeholder of a region still to be ported: its name, one line of live data from the
/// model (to show the wiring works), on a quiet box that fills the region.
pub fn stub(name: &str, detail: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(px(8.))
        .border_1()
        .border_color(p.line_2)
        .bg(p.raise)
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_2)
                .child(name.to_owned()),
        )
        .child(
            div()
                .px_4()
                .text_size(px(12.))
                .text_color(p.text_3)
                .text_center()
                .child(detail.into()),
        )
}

/// The layer under a dialog (`.smoke` of app.css): it dims the whole window and takes every
/// click outside the dialog, except on the window buttons, which keep working (they are
/// Windows' own caption buttons, and a dialog should not make the window impossible to close).
/// Put the dialog over it, in a full-size box that centres it.
pub fn smoke(id: &'static str, p: &Palette) -> Div {
    let caps = 3. * theme::size::CAPTION_BUTTON;
    let top = theme::size::TITLE_BAR;
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(p.smoke)
        .child(
            div()
                .id(SharedString::from(format!("{id}-smoke-bar")))
                .occlude()
                .absolute()
                .top_0()
                .left_0()
                .right(px(caps))
                .h(px(top)),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id}-smoke")))
                .occlude()
                .absolute()
                .top(px(top))
                .left_0()
                .right_0()
                .bottom_0(),
        )
}

/// A dialog still to be ported: the smoke over the window and a card in its middle with the
/// dialog's name, one line of live data and a close button (`.dlg-wrap` / `.dlg` of app.css).
pub fn dialog_stub(
    id: &'static str,
    name: &str,
    detail: impl Into<SharedString>,
    width: f32,
    p: &Palette,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(smoke(id, p))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p_6()
                .child(dialog_card(id, name, detail, width, p, on_close)),
        )
        .into_any_element()
}

fn dialog_card(
    id: &'static str,
    name: &str,
    detail: impl Into<SharedString>,
    width: f32,
    p: &Palette,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let hover = p.raise_2;
    div()
        .w(px(width))
        .max_w_full()
        .flex()
        .flex_col()
        .bg(p.surface)
        .border_1()
        .border_color(p.line_2)
        .rounded(px(12.))
        .shadow(p.shadow())
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .pt(px(20.))
                .pr(px(20.))
                .pb_1()
                .pl(px(24.))
                .child(
                    div()
                        .font_family(theme::font_display())
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(name.to_owned()),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id}-close")))
                        .size(px(30.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .child(theme::icon(glyph::CLOSE, 13., p.text_2))
                        .on_click(on_close),
                ),
        )
        .child(
            div()
                .px(px(24.))
                .pt_2()
                .pb(px(24.))
                .text_size(px(13.))
                .text_color(p.text_2)
                .child(detail.into())
                .child(div().pt_3().text_color(p.text_3).child(L(
                    "Coming in the next step of the port.",
                    "Появится на следующем шаге переноса.",
                ))),
        )
}
