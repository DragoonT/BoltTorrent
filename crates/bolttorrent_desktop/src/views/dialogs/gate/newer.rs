//! The torrent of the add dialog looks like a new version of one in the list (issue #196): a line says so and leads to
//! "Update the torrent". It is looked for once, when the files are known, and nothing else changes: the torrent can be
//! added by itself as ever.

use gpui_kit::{
    AsyncApp, Context, Div, InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _, Styled as _,
    WeakEntity, div, px,
};

use super::{
    GateView,
    one::{Id, One},
};
use crate::{
    api::Kind,
    i18n::{L, Lf},
    model::UpdateAsk,
    theme::Palette,
    views::dialogs::{Btn, Size, btn, note, update_torrent},
};

impl GateView {
    /// Asks which download this one is an update of. `req`: the question its files came with.
    pub(super) fn look_for_older(&self, id: Id, req: u64, cx: &mut Context<Self>) {
        let Some(one) = self.ones().find(|one| one.id == id) else { return };
        let Some(p) = one.preview.as_ref().filter(|p| self.kind == Kind::Intake && p.already.is_none() && p.direct.is_none())
        else {
            return;
        };
        let mut folder = self.folder_for(one, cx);
        if let Some(own) = self.root_of(one).or_else(|| self.own_default_of(one)).filter(|_| !folder.is_empty()) {
            folder = std::path::Path::new(&folder).join(own).to_string_lossy().into_owned();
        }
        let call = self.model.read(cx).backend().torrents().likely_update_of(p, folder);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            // Nothing is lost without the hint.
            let Ok(Some(hash)) = call.await else { return };
            let _ = this.update(cx, |this, cx| {
                if let Some(one) = this.one_mut(id).filter(|one| one.is_answer_to(req)) {
                    one.newer_than = Some(hash);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn render_newer(&self, one: &One, p: &Palette, cx: &Context<Self>) -> Option<Div> {
        let hash = one.newer_than.as_ref().filter(|_| one.preview.is_some() && self.kind == Kind::Intake)?;
        let t = self.model.read(cx).torrent(hash).filter(|t| update_torrent::can(t))?;
        let text = Lf!("Looks like an update of “{name}”", "Похоже на обновление раздачи «{name}»", name = t.name);
        let go = btn("g-update", Btn::Ghost, Size::Sm, None, L("Update it…", "Обновить её…"), false, p)
            .on_click(cx.listener(|this, _, _, cx| this.update_older(cx)));
        Some(note(true, text, p).debug_selector(|| "g-newer".into()).child(div().flex_shrink_0().mr(px(-2.)).child(go)))
    }

    /// This torrent leaves the dialog for "Update the torrent". What else was opened with it stays.
    fn update_older(&mut self, cx: &mut Context<Self>) {
        let (Some(hash), Some(source)) = (self.one.newer_than.clone(), self.one.source.clone()) else { return };
        let apart = self.apart;
        self.model.update(cx, |m, cx| {
            m.leave_gate(std::slice::from_ref(&source), cx);
            m.ask_update(Some(UpdateAsk { hash, source: Some(source) }), cx);
            if apart {
                cx.defer(crate::views::mini::show_main);
            }
        });
    }
}
