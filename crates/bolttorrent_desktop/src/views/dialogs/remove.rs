//! Remove torrents (`RemoveDialog` of components/Overlays.tsx): from the list only, or with the
//! downloaded files (Intake; Air's files are never deleted). Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{
    i18n::{L, count},
    model::AppModel,
    theme,
    views::dialog_stub,
};

pub struct RemoveView {
    model: Entity<AppModel>,
}

impl RemoveView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for RemoveView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        let Some(hashes) = &m.removing else {
            return div().into_any_element();
        };
        let mut detail = count(
            hashes.len() as u64,
            ["torrent", "torrents"],
            ["торрент", "торрента", "торрентов"],
        );
        if let [one] = hashes.as_slice()
            && let Some(t) = m.torrent(one)
        {
            detail = t.name.clone();
        }
        let p = theme::colors(cx);
        dialog_stub(
            "remove",
            L("Remove from the list?", "Убрать из списка?"),
            detail,
            448.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.ask_remove(None, cx))),
        )
    }
}
