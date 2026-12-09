//! Appearance («Оформление»): theme presets of each look, accent, fonts, text size, density.
//! The values live in `crate::appearance::Appearance`; changes go through
//! `AppModel::set_appearance`.

use gpui_kit::{Context, Div, ParentElement as _, Styled as _, Window, div};

use super::{SettingsView, ui};
use crate::{api::AppSettings, i18n::L, theme::Palette};

impl SettingsView {
    pub(super) fn appearance(
        &mut self,
        _app: &AppSettings,
        p: &Palette,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Div {
        div().flex().flex_col().child(ui::none(
            L("Nothing to set here yet.", "Здесь пока нечего настраивать."),
            p,
        ))
    }
}
