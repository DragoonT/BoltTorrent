//! Tablo's own parts, shared by its views: the numbers ([`figure`]), the solid bars and columns
//! ([`meters`]), the motion its views share ([`anim`]) and the state icons.

pub mod anim;
pub mod figure;
pub mod meters;

use gpui_kit::Hsla;

use crate::{api::StateName, theme};

/// The Lucide icon of a torrent's state (the rows, the drawer's header).
pub fn state_svg(state: StateName) -> &'static str {
    match state {
        StateName::Error => "triangle-alert",
        StateName::Checking => "refresh-cw",
        StateName::Paused => "pause",
        StateName::Queued | StateName::WaitingAdapter | StateName::WaitingNetwork => "clock",
        StateName::Downloading => "arrow-down",
        StateName::Seeding => "arrow-up",
        StateName::Done => "check",
    }
}

/// A torrent's state icon, `size` px, in `color`.
pub fn state_icon(state: StateName, size: f32, color: Hsla) -> gpui_kit::Div {
    theme::svg_icon(state_svg(state), size, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_icon_is_bundled() {
        use StateName::*;
        for s in [
            Error,
            Checking,
            Paused,
            Queued,
            WaitingAdapter,
            WaitingNetwork,
            Downloading,
            Seeding,
            Done,
        ] {
            let path = format!("icons/{}.svg", state_svg(s));
            let bytes = gpui_kit::AssetSource::load(&gpui_kit::assets::AllAssets, &path)
                .expect("AllAssets load error")
                .unwrap_or_else(|| panic!("missing AllAssets entry for {path}"));
            assert!(!bytes.is_empty(), "empty svg asset for {path}");
        }
    }
}
