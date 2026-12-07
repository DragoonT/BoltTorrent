//! Create a .torrent (components/Create.tsx): a folder or file, trackers, private flag, piece
//! size, where to save, and whether to seed it in Air. Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{i18n::L, model::AppModel, theme, views::dialog_stub};

pub struct CreateView {
    model: Entity<AppModel>,
}

impl CreateView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for CreateView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.model.read(cx).create_open {
            return div().into_any_element();
        }
        let p = theme::colors(cx);
        dialog_stub(
            "create",
            L("Create a .torrent", "Создать .torrent"),
            L(
                "A folder or file, trackers, private flag, piece size, where to save.",
                "Папка или файл, трекеры, приватность, размер куска, куда сохранить.",
            ),
            600.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.open_create(false, cx))),
        )
    }
}
