//! Settings (components/Settings.tsx): the sections down the left (`SettingsSection`), one
//! module per section in this folder when ported. The open section is
//! `AppModel::settings_section`; `open_settings(true, Some(section), cx)` opens it at one.
//! Language and theme are `AppModel::set_lang` / `set_theme` (saved in window.json). Stub until
//! ported.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, div};

use crate::{
    i18n::{L, Lang, lang},
    model::AppModel,
    theme,
    views::dialog_stub,
};

pub struct SettingsView {
    model: Entity<AppModel>,
}

impl SettingsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        if !m.settings_open {
            return div().into_any_element();
        }
        let section = m.settings_section.label();
        let detail = match lang() {
            Lang::En => format!("Section: {section}"),
            Lang::Ru => format!("Раздел: {section}"),
        };
        let p = theme::colors(cx);
        dialog_stub(
            "settings",
            L("Settings", "Настройки"),
            detail,
            860.,
            &p,
            cx.listener(|this, _, _, cx| {
                this.model
                    .update(cx, |m, cx| m.open_settings(false, None, cx))
            }),
        )
    }
}
