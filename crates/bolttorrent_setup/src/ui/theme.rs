//! The setup window's look: the app's «Табло» tokens (dark) and «Бумага» (light), Inter, sizes.
//!
//! Copied, not shared: the app's theme.rs is large, tied to its appearance settings, looks and
//! tabs, and is being reworked by the round-12 look and icon work; the installer needs a dozen
//! colours and three font weights, and its look will be replaced by the concept the owner picks.
//! The font files themselves are the app's (crates/bolttorrent_desktop/assets/fonts), included from
//! there, not copied.

use std::{borrow::Cow, path::PathBuf, sync::OnceLock};

use gpui_kit::{App, Hsla, Pixels, px, rgba};

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Hsla,
    pub bg_2: Hsla,
    pub raise: Hsla,
    pub raise_2: Hsla,
    pub raise_3: Hsla,
    pub line: Hsla,
    pub line_2: Hsla,
    pub text: Hsla,
    pub text_2: Hsla,
    pub text_3: Hsla,
    /// Tablo's one accent (lime in dark, a black pill with lime ink on paper) and its ink.
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub red: Hsla,
    pub amber: Hsla,
}

fn c(v: u32) -> Hsla {
    rgba(v).into()
}

impl Palette {
    /// crates/bolttorrent_desktop/src/theme.rs `DARK` and `LIGHT`.
    pub fn new(dark: bool) -> Palette {
        if dark {
            Palette {
                bg: c(0x0a0a0bff),
                bg_2: c(0x131315ff),
                raise: c(0xffffff08),
                raise_2: c(0xffffff10),
                raise_3: c(0xffffff1c),
                line: c(0xffffff12),
                line_2: c(0xffffff1f),
                text: c(0xf2f2f3ff),
                text_2: c(0x9a9aa1ff),
                text_3: c(0x6c6c74ff),
                accent: c(0xe4f21aff),
                accent_ink: c(0x151600ff),
                red: c(0xff6159ff),
                amber: c(0xffb224ff),
            }
        } else {
            Palette {
                bg: c(0xeeede8ff),
                bg_2: c(0xf7f6f2ff),
                raise: c(0xfbfaf7ff),
                raise_2: c(0x1a170f0d),
                raise_3: c(0x1a170f17),
                line: c(0x1a170f17),
                line_2: c(0x1a170f2b),
                text: c(0x141414ff),
                text_2: c(0x5e5d58ff),
                text_3: c(0x86847cff),
                accent: c(0x141414ff),
                accent_ink: c(0xe8f53aff),
                red: c(0xc8372dff),
                amber: c(0x9a5300ff),
            }
        }
    }
}

const FONTS: [&[u8]; 4] = [
    include_bytes!("../../../bolttorrent_desktop/assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../../bolttorrent_desktop/assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../../bolttorrent_desktop/assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../../bolttorrent_desktop/assets/fonts/InterDisplay-SemiBold.ttf"),
];

pub fn load_fonts(cx: &App) {
    let fonts = FONTS.iter().map(|f| Cow::Borrowed(*f)).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("Could not load the bundled fonts: {e:#}");
    }
}

pub const INTER: &str = "Inter";
pub const INTER_DISPLAY: &str = "Inter Display";

/// A text size of the design. The app scales these with its text-size setting; the setup has
/// none, so they stay as designed (Windows' own text scaling still applies through the DPI).
pub fn fs(size: f32) -> Pixels {
    px(size)
}

/// A corner radius of the design.
pub fn r(radius: f32) -> Pixels {
    px(radius)
}

/// Segoe Fluent Icons (Windows 11), Segoe MDL2 Assets on Windows 10: the caption buttons.
pub fn icon_font() -> &'static str {
    static F: OnceLock<&str> = OnceLock::new();
    F.get_or_init(|| {
        let dir = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("C:\\Windows"))
            .join("Fonts");
        if dir.join("SegoeIcons.ttf").exists() {
            "Segoe Fluent Icons"
        } else {
            "Segoe MDL2 Assets"
        }
    })
}

pub mod glyph {
    pub const MINIMIZE: char = '\u{E921}';
    pub const CLOSE: char = '\u{E8BB}';
}
