//! Layout («Раскладка»): which panels show and where they dock, the table's columns, Tablo's
//! tiles, and a reset to the defaults. The values live in `crate::layout::Layout`; changes go
//! through `AppModel::set_layout`.

use gpui_kit::{Context, Div, ParentElement as _, Styled as _, Window, div};

use super::{SettingsView, ui};
use crate::{api::AppSettings, i18n::L, theme::Palette};

impl SettingsView {
    pub(super) fn layout(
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
