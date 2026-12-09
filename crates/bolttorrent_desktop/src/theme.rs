//! The look of ui/src/app/app.css: its dark (`:root`) and light (`:root.light`) tokens, the tab
//! colour (`--k`: green for Air, blue for Intake), fonts and Segoe Fluent icons.
//!
//! The tokens go two ways: into gpui-component's `Theme` (so its buttons, inputs, menus,
//! dialogs and scrollbars match), and into `Palette`, a GPUI global the views read for their
//! own drawing: `theme::colors(cx)`.

use std::{
    borrow::Cow,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, BoxShadow, FontFeatures, Global, Hsla, Rgba, point, px, rgba};

use crate::{api::Kind, appearance::Appearance, prefs::Look};

// ---- tokens, as in app.css (0xRRGGBBAA) ---------------------------------------------------

/// One theme's tokens, named after the CSS variables.
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub bg: u32,
    pub bg_2: u32,
    pub raise: u32,
    pub raise_2: u32,
    pub raise_3: u32,
    pub line: u32,
    pub line_2: u32,
    pub text: u32,
    pub text_2: u32,
    pub text_3: u32,
    pub green: u32,
    pub green_ink: u32,
    pub blue: u32,
    pub blue_ink: u32,
    pub red: u32,
    pub amber: u32,
    pub gray: u32,
    pub surface: u32,
    pub menu: u32,
    pub piece_miss: u32,
    /// The dim layer under dialogs (`.smoke`).
    pub smoke: u32,
    /// `--shadow`: colour, y offset, blur.
    pub shadow: (u32, f32, f32),
    /// `--shadow-sm`.
    pub shadow_sm: (u32, f32, f32),
}

/// «Табло» (docs/internal/ui-research/bolttorrent3/tablo.html), dark: near-black panels, white
/// dots and one lime accent for both tabs. `green` is the lime, `blue` a cool white: the tabs
/// differ by the switch in the title bar, not by colour.
pub const DARK: Tokens = Tokens {
    bg: 0x0a0a0bff,
    bg_2: 0x131315ff,
    raise: 0xffffff08,
    raise_2: 0xffffff10,
    raise_3: 0xffffff1c,
    line: 0xffffff12,
    line_2: 0xffffff1f,
    text: 0xf2f2f3ff,
    text_2: 0x9a9aa1ff,
    text_3: 0x6c6c74ff,
    green: 0xe4f21aff,
    green_ink: 0x151600ff,
    blue: 0xdcdde2ff,
    blue_ink: 0x0a0a0bff,
    red: 0xff6159ff,
    amber: 0xffb224ff,
    gray: 0x8b8b93ff,
    surface: 0x131315ff,
    menu: 0x18181bff,
    piece_miss: 0x26262bff,
    smoke: 0x0000008c,
    shadow: (0x000000a6, 30.0, 80.0),
    shadow_sm: (0x00000073, 8.0, 20.0),
};

/// «Бумага»: the light Tablo. Black dots, a black pill with lime text.
pub const LIGHT: Tokens = Tokens {
    bg: 0xeeede8ff,
    bg_2: 0xf7f6f2ff,
    raise: 0xfbfaf7ff,
    raise_2: 0x1a170f0d,
    raise_3: 0x1a170f17,
    line: 0x1a170f17,
    line_2: 0x1a170f2b,
    text: 0x141414ff,
    text_2: 0x5e5d58ff,
    text_3: 0x86847cff,
    green: 0x141414ff,
    green_ink: 0xe8f53aff,
    blue: 0x3a3a3dff,
    blue_ink: 0xffffffff,
    red: 0xc8372dff,
    amber: 0x9a5300ff,
    gray: 0x75736cff,
    surface: 0xf7f6f2ff,
    menu: 0xffffffff,
    piece_miss: 0xdcdad2ff,
    smoke: 0x1a170f38,
    shadow: (0x1a170f2e, 24.0, 64.0),
    shadow_sm: (0x1a170f1a, 6.0, 16.0),
};

/// «Классика» (docs/internal/ui-research/bolttorrent4/torrent.html, variant A), dark: neutral
/// near-black, blue for downloading (Intake), green for seeding (Air).
pub const CLASSIC_DARK: Tokens = Tokens {
    bg: 0x111113ff,
    bg_2: 0x161618ff,
    raise: 0xffffff07,
    raise_2: 0xffffff0e,
    raise_3: 0xffffff1a,
    line: 0xffffff10,
    line_2: 0xffffff1c,
    text: 0xf2f2f3ff,
    text_2: 0xa1a1aaff,
    text_3: 0x6b6b74ff,
    green: 0x3ecf8eff,
    green_ink: 0x04140cff,
    blue: 0x4d8dffff,
    blue_ink: 0xffffffff,
    red: 0xf87171ff,
    amber: 0xfbbf24ff,
    gray: 0x8b8b94ff,
    surface: 0x1b1b1eff,
    menu: 0x1c1c1fff,
    piece_miss: 0x26262bff,
    smoke: 0x0000008c,
    shadow: (0x000000a6, 30.0, 80.0),
    shadow_sm: (0x00000073, 8.0, 20.0),
};

/// «Классика», light: white, light grey side panels.
pub const CLASSIC_LIGHT: Tokens = Tokens {
    bg: 0xffffffff,
    bg_2: 0xf6f6f7ff,
    raise: 0xf7f7f8ff,
    raise_2: 0x18181b0d,
    raise_3: 0x18181b17,
    line: 0x18181b14,
    line_2: 0x18181b24,
    text: 0x18181bff,
    text_2: 0x52525bff,
    text_3: 0x8e8e97ff,
    green: 0x16a34aff,
    green_ink: 0xffffffff,
    blue: 0x2563ebff,
    blue_ink: 0xffffffff,
    red: 0xdc2626ff,
    amber: 0xd97706ff,
    gray: 0xa1a1aaff,
    surface: 0xffffffff,
    menu: 0xffffffff,
    piece_miss: 0xe7e7eaff,
    smoke: 0x18181b38,
    shadow: (0x18181b24, 24.0, 64.0),
    shadow_sm: (0x18181b14, 6.0, 16.0),
};

/// Layout measures of the Tablo window, in px.
pub mod size {
    pub const TITLE_BAR: f32 = 44.;
    /// The row of tiles that replaced the hero.
    pub const HERO: f32 = 158.;
    pub const STATUS_BAR: f32 = 28.;
    /// The inspector on the right.
    pub const SIDE: f32 = 300.;
    pub const DRAWER: f32 = 520.;
    /// Window buttons of the title bar.
    pub const CAPTION_BUTTON: f32 = 46.;
    pub const WINDOW_MIN: (f32, f32) = (960., 640.);
    pub const WINDOW_DEFAULT: (f32, f32) = (1200., 820.);
}

/// With the Mica backdrop the window's background lets this much of the token through: the same
/// colour, with a touch of the wallpaper's tint (none when Mica is not there).
pub const MICA_BG_ALPHA: f32 = 0.94;

// ---- colours for drawing ------------------------------------------------------------------

fn hsla(v: u32) -> Hsla {
    rgba(v).into()
}

/// `color-mix(in srgb, a p, b)`.
pub fn mix(a: Hsla, b: Hsla, p: f32) -> Hsla {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    let q = 1.0 - p;
    Hsla::from(Rgba {
        r: a.r * p + b.r * q,
        g: a.g * p + b.g * q,
        b: a.b * p + b.b * q,
        a: a.a * p + b.a * q,
    })
}

/// The tokens of the current theme as colours, and the open tab's colour. A GPUI global:
/// `theme::colors(cx)`.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    /// The window's look: Tablo and Classic have their own tokens and tab colours.
    pub look: Look,
    /// The window is on the Mica backdrop: its background is painted translucent.
    pub mica: bool,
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
    pub green: Hsla,
    pub green_ink: Hsla,
    pub blue: Hsla,
    pub blue_ink: Hsla,
    pub red: Hsla,
    pub amber: Hsla,
    pub gray: Hsla,
    pub surface: Hsla,
    pub menu: Hsla,
    pub piece_miss: Hsla,
    pub smoke: Hsla,
    /// `--k`: the open tab's colour (green Air, blue Intake) and the ink on it.
    pub k: Hsla,
    pub k_ink: Hsla,
    shadow: (u32, f32, f32),
    shadow_sm: (u32, f32, f32),
}

impl Global for Palette {}

impl Palette {
    pub fn new(dark: bool, kind: Kind, mica: bool, look: Look) -> Self {
        let t = match (look, dark) {
            (Look::Tablo, true) => DARK,
            (Look::Tablo, false) => LIGHT,
            (Look::Classic, true) => CLASSIC_DARK,
            (Look::Classic, false) => CLASSIC_LIGHT,
        };
        let mut p = Palette {
            dark,
            look,
            mica,
            bg: hsla(t.bg),
            bg_2: hsla(t.bg_2),
            raise: hsla(t.raise),
            raise_2: hsla(t.raise_2),
            raise_3: hsla(t.raise_3),
            line: hsla(t.line),
            line_2: hsla(t.line_2),
            text: hsla(t.text),
            text_2: hsla(t.text_2),
            text_3: hsla(t.text_3),
            green: hsla(t.green),
            green_ink: hsla(t.green_ink),
            blue: hsla(t.blue),
            blue_ink: hsla(t.blue_ink),
            red: hsla(t.red),
            amber: hsla(t.amber),
            gray: hsla(t.gray),
            surface: hsla(t.surface),
            menu: hsla(t.menu),
            piece_miss: hsla(t.piece_miss),
            smoke: hsla(t.smoke),
            k: Hsla::default(),
            k_ink: Hsla::default(),
            shadow: t.shadow,
            shadow_sm: t.shadow_sm,
        };
        (p.k, p.k_ink) = p.accent(kind);
        p
    }

    /// A tab's colour and its ink. Tablo gives both tabs the one lime (black on paper);
    /// Classic paints Air green and Intake blue, like the state of a torrent.
    pub fn accent(&self, kind: Kind) -> (Hsla, Hsla) {
        match (self.look, kind) {
            (Look::Classic, Kind::Intake) => (self.blue, self.blue_ink),
            _ => (self.green, self.green_ink),
        }
    }

    /// The window background: `--bg`, see-through on Mica.
    pub fn window_bg(&self) -> Hsla {
        if self.mica {
            self.bg.opacity(MICA_BG_ALPHA)
        } else {
            self.bg
        }
    }

    pub fn shadow(&self) -> Vec<BoxShadow> {
        let tight = if self.dark { 0x00000055 } else { 0x0f17201a };
        vec![shadow_of((tight, 2., 8.)), shadow_of(self.shadow)]
    }

    pub fn shadow_sm(&self) -> Vec<BoxShadow> {
        let tight = if self.dark { 0x00000044 } else { 0x0f172012 };
        vec![shadow_of((tight, 1., 3.)), shadow_of(self.shadow_sm)]
    }
}

fn shadow_of((color, y, blur): (u32, f32, f32)) -> BoxShadow {
    BoxShadow {
        color: hsla(color),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }
}

/// The current palette.
pub fn colors(cx: &App) -> Palette {
    *cx.global::<Palette>()
}

// ---- fonts and icons -------------------------------------------------------------------------

fn fonts_dir() -> PathBuf {
    std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\Windows"))
        .join("Fonts")
}

/// The first family whose font file Windows has, else the last one.
fn first_installed(choices: &[(&'static str, &str)]) -> &'static str {
    let dir = fonts_dir();
    choices
        .iter()
        .find(|(_, file)| dir.join(file).exists())
        .or(choices.last())
        .map(|(family, _)| *family)
        .unwrap_or("Segoe UI")
}

/// Inter (SIL OFL 1.1, assets/fonts/OFL.txt), cut into static weights from Inter 4.001's
/// variable font: the text cut (opsz 14) and the display cut (opsz 32) for big numbers.
/// Bundled, so the window looks the same on every PC.
const FONTS: [&[u8]; 7] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/InterDisplay-Medium.ttf"),
    include_bytes!("../assets/fonts/InterDisplay-SemiBold.ttf"),
    include_bytes!("../assets/fonts/InterDisplay-Bold.ttf"),
];

/// Registers the bundled fonts; call once before the first window.
pub fn load_fonts(cx: &App) {
    let fonts = FONTS.iter().map(|f| Cow::Borrowed(*f)).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        eprintln!("Could not load the bundled fonts: {e:#}");
    }
}

/// `--font`: Inter, the text cut.
pub fn font_text() -> &'static str {
    "Inter"
}

/// `--font-d`: big numbers and headings, Inter's display cut (Medium, SemiBold, Bold).
pub fn font_display() -> &'static str {
    "Inter Display"
}

/// Tabular figures: live numbers keep their width while they change.
pub fn tnum() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// `--mono`: hashes, addresses, the log.
pub fn font_mono() -> &'static str {
    static F: OnceLock<&str> = OnceLock::new();
    F.get_or_init(|| {
        first_installed(&[
            ("Cascadia Mono", "CascadiaMono.ttf"),
            ("Consolas", "consola.ttf"),
        ])
    })
}

/// Segoe Fluent Icons (Windows 11); Segoe MDL2 Assets on Windows 10 has the same code points.
pub fn icon_font() -> &'static str {
    static F: OnceLock<&str> = OnceLock::new();
    F.get_or_init(|| {
        first_installed(&[
            ("Segoe Fluent Icons", "SegoeIcons.ttf"),
            ("Segoe MDL2 Assets", "segmdl2.ttf"),
        ])
    })
}

/// Segoe Fluent Icons code points: the `G` map of ui/src/app/components/ui.tsx.
pub mod glyph {
    pub const ADD: char = '\u{E710}';
    pub const CANCEL: char = '\u{E711}';
    pub const MORE: char = '\u{E712}';
    pub const SETTINGS: char = '\u{E713}';
    pub const VIDEO: char = '\u{E714}';
    pub const PEOPLE: char = '\u{E716}';
    pub const LINK: char = '\u{E71B}';
    pub const SEARCH: char = '\u{E721}';
    pub const REFRESH: char = '\u{E72C}';
    pub const LOCK: char = '\u{E72E}';
    pub const CHECK: char = '\u{E73E}';
    pub const UP: char = '\u{E74A}';
    pub const DOWN: char = '\u{E74B}';
    pub const DELETE: char = '\u{E74D}';
    pub const PLAY: char = '\u{E768}';
    pub const PAUSE: char = '\u{E769}';
    pub const CHEVRON_DOWN: char = '\u{E70D}';
    pub const CHEVRON_UP: char = '\u{E70E}';
    pub const CHEVRON_RIGHT: char = '\u{E76C}';
    pub const MOON: char = '\u{E708}';
    pub const GLOBE: char = '\u{E774}';
    pub const WARNING: char = '\u{E7BA}';
    pub const PAGE: char = '\u{E7C3}';
    pub const POWER: char = '\u{E7E8}';
    pub const CLOCK: char = '\u{E823}';
    pub const FOLDER: char = '\u{E838}';
    pub const DOWNLOAD: char = '\u{E896}';
    pub const UPLOAD: char = '\u{E898}';
    pub const DOCUMENT: char = '\u{E8A5}';
    pub const COPY: char = '\u{E8C8}';
    pub const CLOSE: char = '\u{E8BB}';
    pub const MINIMIZE: char = '\u{E921}';
    pub const MAXIMIZE: char = '\u{E922}';
    pub const RESTORE: char = '\u{E923}';
    pub const CODE: char = '\u{E943}';
    pub const INFO: char = '\u{E946}';
    pub const ERROR: char = '\u{EA39}';
    pub const PHOTO: char = '\u{EB9F}';
    pub const MUSIC: char = '\u{EC4F}';
    pub const DRIVE: char = '\u{EDA2}';
    pub const ZIP: char = '\u{F012}';
    pub const SPEED_HIGH: char = '\u{EC4A}';
    pub const SPEED_LOW: char = '\u{EC48}';
    pub const LIST: char = '\u{EA37}';
    pub const TABLE: char = '\u{E8A9}';
    pub const FILTER: char = '\u{E71C}';
    pub const SORT: char = '\u{E8CB}';
    pub const SAVE: char = '\u{E74E}';
    pub const LOGS: char = '\u{E9F9}';
    pub const STATS: char = '\u{E9D9}';
    pub const OPEN: char = '\u{E8A7}';
    pub const CREATE: char = '\u{E8F4}';
}

/// Maps BoltTorrent glyph constants to crisp bundled Lucide SVG paths in `gpui-kit-assets`.
/// Window caption glyphs (`MINIMIZE`, `MAXIMIZE`, `RESTORE`) stay native Segoe Fluent symbols.
pub fn svg_for_glyph(g: char) -> Option<&'static str> {
    Some(match g {
        glyph::ADD => "icons/plus.svg",
        glyph::CANCEL | glyph::CLOSE => "icons/x.svg",
        glyph::MORE => "icons/ellipsis.svg",
        glyph::SETTINGS => "icons/settings.svg",
        glyph::VIDEO => "icons/film.svg",
        glyph::PEOPLE => "icons/users.svg",
        glyph::LINK => "icons/link.svg",
        glyph::SEARCH => "icons/search.svg",
        glyph::REFRESH => "icons/refresh-cw.svg",
        glyph::LOCK => "icons/shield-check.svg",
        glyph::CHECK => "icons/check.svg",
        glyph::UP => "icons/arrow-up.svg",
        glyph::DOWN => "icons/arrow-down.svg",
        glyph::DELETE => "icons/trash.svg",
        glyph::PLAY => "icons/play.svg",
        glyph::PAUSE => "icons/pause.svg",
        glyph::CHEVRON_DOWN => "icons/chevron-down.svg",
        glyph::CHEVRON_UP => "icons/chevron-up.svg",
        glyph::CHEVRON_RIGHT => "icons/chevron-right.svg",
        glyph::MOON => "icons/moon.svg",
        glyph::GLOBE => "icons/globe.svg",
        glyph::WARNING => "icons/triangle-alert.svg",
        glyph::PAGE => "icons/file-text.svg",
        glyph::POWER => "icons/power.svg",
        glyph::CLOCK => "icons/clock.svg",
        glyph::FOLDER => "icons/folder.svg",
        glyph::DOWNLOAD => "icons/download.svg",
        glyph::UPLOAD => "icons/upload.svg",
        glyph::DOCUMENT => "icons/file.svg",
        glyph::COPY => "icons/copy.svg",
        glyph::CODE => "icons/code.svg",
        glyph::INFO => "icons/info.svg",
        glyph::ERROR => "icons/circle-x.svg",
        glyph::PHOTO => "icons/image.svg",
        glyph::MUSIC => "icons/music.svg",
        glyph::DRIVE => "icons/hard-drive.svg",
        glyph::ZIP => "icons/archive.svg",
        glyph::SPEED_HIGH => "icons/zap.svg",
        glyph::SPEED_LOW => "icons/feather.svg",
        glyph::LIST => "icons/list.svg",
        glyph::TABLE => "icons/table-2.svg",
        glyph::FILTER => "icons/funnel.svg",
        glyph::SORT => "icons/arrow-up-down.svg",
        glyph::SAVE => "icons/save.svg",
        glyph::LOGS => "icons/scroll-text.svg",
        glyph::STATS => "icons/chart-column.svg",
        glyph::OPEN => "icons/external-link.svg",
        glyph::CREATE => "icons/file-plus.svg",
        _ => return None,
    })
}

/// Renders a Lucide vector SVG icon by its asset name (e.g. `"shield-check"`) in a fixed color.
pub fn svg_icon(name: &str, size: f32, color: Hsla) -> gpui_kit::Div {
    use gpui_kit::{ParentElement as _, Styled as _};
    let s = size.max(11.);
    gpui_kit::div()
        .flex_shrink_0()
        .size(px(s))
        .flex()
        .items_center()
        .justify_center()
        .child(
            gpui_kit::svg()
                .path(format!("icons/{name}.svg"))
                .size(px(s))
                .flex_shrink_0()
                .text_color(color),
        )
}

/// Renders a Lucide vector SVG icon by its asset name, inheriting the parent's `text_color`
/// (including hover and active state overrides).
pub fn svg_icon_inherit(name: &str, size: f32) -> gpui_kit::Div {
    use gpui_kit::{ParentElement as _, Styled as _};
    let s = size.max(11.);
    gpui_kit::div()
        .flex_shrink_0()
        .size(px(s))
        .flex()
        .items_center()
        .justify_center()
        .child(
            gpui_kit::component::Icon::empty()
                .path(format!("icons/{name}.svg"))
                .size(px(s)),
        )
}

/// A crisp vector icon (Lucide SVG for mapped BoltTorrent glyphs, Segoe Fluent fallback otherwise).
pub fn icon(g: char, size: f32, color: Hsla) -> gpui_kit::Div {
    use gpui_kit::{ParentElement as _, Styled as _};
    if let Some(path) = svg_for_glyph(g) {
        let s = size.max(11.);
        return gpui_kit::div()
            .flex_shrink_0()
            .size(px(s))
            .flex()
            .items_center()
            .justify_center()
            .child(
                gpui_kit::svg()
                    .path(path)
                    .size(px(s))
                    .flex_shrink_0()
                    .text_color(color),
            );
    }
    gpui_kit::div()
        .flex_shrink_0()
        .font_family(icon_font())
        .text_size(px(size))
        .line_height(px(size))
        .text_color(color)
        .child(g.to_string())
}

/// A vector icon that inherits the surrounding element's `text_color` (hover/active included).
pub fn icon_inherit(g: char, size: f32) -> gpui_kit::Div {
    use gpui_kit::{ParentElement as _, Styled as _};
    if let Some(path) = svg_for_glyph(g) {
        let s = size.max(11.);
        return gpui_kit::div()
            .flex_shrink_0()
            .size(px(s))
            .flex()
            .items_center()
            .justify_center()
            .child(gpui_kit::component::Icon::empty().path(path).size(px(s)));
    }
    caption_icon(g, size)
}

/// Native Windows 11 Segoe Fluent caption glyph (`MINIMIZE`, `MAXIMIZE`, `RESTORE`, `CLOSE`).
pub fn caption_icon(g: char, size: f32) -> gpui_kit::Div {
    use gpui_kit::{ParentElement as _, Styled as _};
    gpui_kit::div()
        .flex_shrink_0()
        .font_family(icon_font())
        .text_size(px(size))
        .line_height(px(size))
        .child(g.to_string())
}

// ---- gpui-component's theme -----------------------------------------------------------------

/// Puts the tokens of `dark`/`kind` into gpui-component's theme and the `Palette` global, and
/// refreshes the windows. Called at start, when the tab changes and when light/dark changes.
/// `_appearance`: the user's presets, accent, fonts and sizes (`crate::appearance`).
pub fn apply(
    cx: &mut App,
    dark: bool,
    kind: Kind,
    mica: bool,
    look: Look,
    _appearance: &Appearance,
) {
    let p = Palette::new(dark, kind, mica, look);
    cx.set_global(p);
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    let white = gpui_kit::white();
    let clear = gpui_kit::transparent_black();
    Theme::update(cx, |t| {
        t.font_family = font_text().into();
        t.font_size = px(14.);
        t.mono_font_family = font_mono().into();
        t.mono_font_size = px(13.);
        t.radius = px(8.);
        t.radius_lg = px(16.);
        t.shadow = true;

        let c = &mut t.colors;
        c.background = p.window_bg();
        c.foreground = p.text;
        c.border = p.line;
        c.input = p.line_2;
        c.ring = p.k;
        c.caret = p.text;
        c.selection = p.k.opacity(0.35);
        c.overlay = p.smoke;
        c.window_border = clear;

        c.accent = p.raise_2;
        c.accent_foreground = p.text;
        c.muted = p.raise_2;
        c.muted_foreground = p.text_3;
        c.popover = p.menu;
        c.popover_foreground = p.text;
        c.skeleton = p.raise_2;

        c.primary = p.k;
        c.primary_hover = mix(p.k, white, 0.88);
        c.primary_active = mix(p.k, gpui_kit::black(), 0.9);
        c.primary_foreground = p.k_ink;
        c.button_primary = c.primary;
        c.button_primary_hover = c.primary_hover;
        c.button_primary_active = c.primary_active;
        c.button_primary_foreground = c.primary_foreground;

        c.secondary = p.raise_2;
        c.secondary_hover = p.raise_3;
        c.secondary_active = p.raise_2;
        c.secondary_foreground = p.text;
        c.button = p.raise_2;
        c.button_hover = p.raise_3;
        c.button_active = p.raise_2;
        c.button_foreground = p.text;
        c.button_secondary = c.secondary;
        c.button_secondary_hover = c.secondary_hover;
        c.button_secondary_active = c.secondary_active;
        c.button_secondary_foreground = c.secondary_foreground;

        c.danger = p.red;
        c.danger_hover = mix(p.red, gpui_kit::black(), 0.85);
        c.danger_active = mix(p.red, gpui_kit::black(), 0.8);
        c.danger_foreground = white;
        c.button_danger = c.danger;
        c.button_danger_hover = c.danger_hover;
        c.button_danger_active = c.danger_active;
        c.button_danger_foreground = c.danger_foreground;

        c.success = p.green;
        c.success_hover = mix(p.green, white, 0.88);
        c.success_active = mix(p.green, gpui_kit::black(), 0.9);
        c.success_foreground = p.green_ink;
        c.button_success = c.success;
        c.button_success_hover = c.success_hover;
        c.button_success_active = c.success_active;
        c.button_success_foreground = c.success_foreground;

        c.info = p.blue;
        c.info_hover = mix(p.blue, white, 0.88);
        c.info_active = mix(p.blue, gpui_kit::black(), 0.9);
        c.info_foreground = p.blue_ink;
        c.button_info = c.info;
        c.button_info_hover = c.info_hover;
        c.button_info_active = c.info_active;
        c.button_info_foreground = c.info_foreground;

        c.warning = p.amber;
        c.warning_hover = mix(p.amber, white, 0.88);
        c.warning_active = mix(p.amber, gpui_kit::black(), 0.9);
        c.warning_foreground = if dark { DARK_INK } else { white };
        c.button_warning = c.warning;
        c.button_warning_hover = c.warning_hover;
        c.button_warning_active = c.warning_active;
        c.button_warning_foreground = c.warning_foreground;

        c.link = p.k;
        c.link_hover = p.k.opacity(0.8);
        c.link_active = p.k.opacity(0.64);

        c.list = clear;
        c.list_hover = p.raise_2;
        c.list_active = p.k.opacity(0.12);
        c.list_active_border = p.k;
        c.list_even = clear;
        c.list_head = clear;
        c.list_highlight_foreground = p.k;
        c.table = clear;
        c.table_hover = p.raise_2;
        c.table_active = p.k.opacity(0.12);
        c.table_active_border = p.k;
        c.table_even = clear;
        c.table_head = clear;
        c.table_head_foreground = p.text_3;
        c.table_foot = clear;
        c.table_foot_foreground = p.text_2;
        c.table_row_border = p.line;

        c.tab = clear;
        c.tab_active = p.raise_3;
        c.tab_active_foreground = p.text;
        c.tab_bar = clear;
        c.tab_bar_segmented = p.raise_2;
        c.tab_foreground = p.text_2;

        c.title_bar = p.window_bg();
        c.title_bar_border = clear;
        c.status_bar = p.bg_2;
        c.status_bar_border = p.line;
        c.sidebar = clear;
        c.sidebar_foreground = p.text;
        c.sidebar_border = p.line;
        c.sidebar_accent = p.raise_2;
        c.sidebar_accent_foreground = p.text;
        c.sidebar_primary = p.k;
        c.sidebar_primary_foreground = p.k_ink;

        c.scrollbar = clear;
        c.scrollbar_thumb = p.raise_3;
        c.scrollbar_thumb_hover = p.line_2;

        c.progress_bar = p.k;
        c.slider_bar = p.k;
        c.slider_thumb = white;
        c.switch = p.raise_3;
        c.switch_thumb = white;
        c.drag_border = p.k;
        c.drop_target = p.k.opacity(0.1);
        c.accordion = p.raise;
        c.group_box = p.raise;
        c.group_box_foreground = p.text;
        c.description_list_label = p.raise;
        c.description_list_label_foreground = p.text_2;

        c.red = p.red;
        c.red_light = p.red.opacity(0.15);
        c.green = p.green;
        c.green_light = p.green.opacity(0.15);
        c.blue = p.blue;
        c.blue_light = p.blue.opacity(0.15);
        c.yellow = p.amber;
        c.yellow_light = p.amber.opacity(0.15);
        c.chart_1 = p.k;
        c.chart_2 = p.blue;
        c.chart_3 = p.amber;
        c.chart_4 = p.red;
        c.chart_5 = p.gray;
        c.chart_grid = p.line;
        c.chart_bullish = p.green;
        c.chart_bearish = p.red;
    });
}

/// Dark text on the amber of the dark theme.
const DARK_INK: Hsla = Hsla {
    h: 0.,
    s: 0.,
    l: 0.07,
    a: 1.,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tab_colour_follows_the_tab() {
        let air = Palette::new(true, Kind::Air, false, Look::Tablo);
        let intake = Palette::new(true, Kind::Intake, false, Look::Tablo);
        assert_eq!(air.k, air.green);
        assert_eq!(intake.k, air.k, "Tablo: one lime for both tabs");
        assert_eq!(air.accent(Kind::Intake), (intake.green, intake.green_ink));
        let light = Palette::new(false, Kind::Air, false, Look::Tablo);
        assert_ne!(light.bg, air.bg);
        assert_eq!(air.window_bg(), air.bg);
        assert!(
            Palette::new(true, Kind::Air, true, Look::Tablo)
                .window_bg()
                .a
                < 1.0
        );
    }

    #[test]
    fn classic_paints_each_tab_like_its_torrents() {
        let air = Palette::new(true, Kind::Air, false, Look::Classic);
        let intake = Palette::new(true, Kind::Intake, false, Look::Classic);
        assert_eq!(air.k, air.green);
        assert_eq!(intake.k, intake.blue);
        assert_ne!(air.bg, Palette::new(true, Kind::Air, false, Look::Tablo).bg);
    }

    #[test]
    fn the_bundled_fonts_are_whole() {
        for f in FONTS {
            assert!(f.len() > 100_000 && f[..4] == [0, 1, 0, 0]);
        }
    }

    #[test]
    fn mixing_is_linear_in_srgb() {
        let m = mix(gpui_kit::white(), gpui_kit::black(), 0.5).to_rgb();
        assert!((m.r - 0.5).abs() < 0.01 && (m.a - 1.0).abs() < 0.01);
    }

    #[test]
    fn every_non_caption_glyph_has_an_svg() {
        for g in [
            glyph::ADD,
            glyph::CANCEL,
            glyph::MORE,
            glyph::SETTINGS,
            glyph::VIDEO,
            glyph::PEOPLE,
            glyph::LINK,
            glyph::SEARCH,
            glyph::REFRESH,
            glyph::LOCK,
            glyph::CHECK,
            glyph::UP,
            glyph::DOWN,
            glyph::DELETE,
            glyph::PLAY,
            glyph::PAUSE,
            glyph::CHEVRON_DOWN,
            glyph::CHEVRON_UP,
            glyph::CHEVRON_RIGHT,
            glyph::MOON,
            glyph::GLOBE,
            glyph::WARNING,
            glyph::PAGE,
            glyph::POWER,
            glyph::CLOCK,
            glyph::FOLDER,
            glyph::DOWNLOAD,
            glyph::UPLOAD,
            glyph::DOCUMENT,
            glyph::COPY,
            glyph::CODE,
            glyph::INFO,
            glyph::ERROR,
            glyph::PHOTO,
            glyph::MUSIC,
            glyph::DRIVE,
            glyph::ZIP,
            glyph::SPEED_HIGH,
            glyph::SPEED_LOW,
            glyph::LIST,
            glyph::TABLE,
            glyph::FILTER,
            glyph::SORT,
            glyph::SAVE,
            glyph::LOGS,
            glyph::STATS,
            glyph::OPEN,
            glyph::CREATE,
        ] {
            let path = svg_for_glyph(g).unwrap_or_else(|| panic!("missing svg mapping for {g:?}"));
            let bytes = gpui_kit::AssetSource::load(&gpui_kit::assets::AllAssets, path)
                .expect("AllAssets load error")
                .unwrap_or_else(|| panic!("missing AllAssets entry for {path}"));
            assert!(!bytes.is_empty(), "empty svg asset for {path}");
        }
    }

    #[test]
    fn all_direct_svg_icons_exist_in_all_assets() {
        for name in [
            "loader-circle",
            "panel-right",
            "info",
            "folder",
            "folder-open",
            "users",
            "radio",
            "sliders-horizontal",
            "film",
            "music",
            "file",
            "monitor",
            "moon",
            "sun",
            "gauge",
            "clock",
            "shield-check",
            "lock",
            "search",
            "terminal",
            "scroll-text",
            "keyboard",
            "activity",
            "power",
            "layers",
            "circle-check",
            "minus",
            "plus",
            "triangle-alert",
            "gamepad-2",
            "flame",
            "archive",
            "camera",
            "leaf",
            "feather",
            "zap",
            "rss",
            "command",
            "chevrons-up",
            "chevrons-down",
            "arrow-right",
            "sparkles",
            "layout-grid",
            "tag",
            "hard-drive",
            "wifi",
            "shield",
            "languages",
            "eye",
            "palette",
        ] {
            let path = format!("icons/{name}.svg");
            let bytes = gpui_kit::AssetSource::load(&gpui_kit::assets::AllAssets, &path)
                .expect("AllAssets load error")
                .unwrap_or_else(|| panic!("missing AllAssets entry for {path}"));
            assert!(!bytes.is_empty(), "empty svg asset for {path}");
        }
    }
}
