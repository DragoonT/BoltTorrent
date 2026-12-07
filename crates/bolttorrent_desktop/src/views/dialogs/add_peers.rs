//! Add peers by address (`AddPeersDialog` of components/Overlays.tsx): "ip:port" per line for
//! one torrent. Stub until ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{i18n::L, model::AppModel, theme, views::dialog_stub};

pub struct AddPeersView {
    model: Entity<AppModel>,
}

impl AddPeersView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for AddPeersView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        let Some(hash) = &m.add_peers_for else {
            return div().into_any_element();
        };
        let detail = m.torrent(hash).map(|t| t.name.clone()).unwrap_or_default();
        let p = theme::colors(cx);
        dialog_stub(
            "add-peers",
            L("Add peers", "Добавить пиров"),
            detail,
            480.,
            &p,
            cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.ask_add_peers(None, cx))),
        )
    }
}
