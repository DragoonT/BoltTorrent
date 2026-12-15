//! The window's icon set: Phosphor (MIT, `assets/icons/LICENSE.txt`), the owner's pick of round
//! 12. Every icon is drawn in **Bold**; its **Fill** twin marks what is selected or active (the
//! open tab, a filter that is on, a toggle that is on). One set for both looks.
//!
//! The files sit in `assets/icons/` under the key names the code always used (the Lucide names of
//! gpui-kit's catalogue): `icons/<key>.svg` is the Bold, `icons/fill/<key>.svg` the Fill. Keys
//! whose Fill would only be a square or a solid caret around the same sign (check, plus, x, the
//! chevrons, …) have no Fill file: asking for it draws the Bold ([`path`]).
//!
//! [`Assets`] serves these files before gpui-kit's own catalogue, so every `icons/…` path, ours
//! and the ones gpui-kit's controls draw (menus, selects, inputs, the menu check), comes from the
//! set; only a path the set does not hold falls through to Lucide.
//!
//! Sizes snap to 12 / 16 / 20 / 24 px ([`snap`]): only multiples of 4 stay whole pixels at 100,
//! 125, 150, 175 and 200 % (GPUI rounds an icon's box to device pixels edge by edge, so a 13 px
//! icon is 16 px at one place and 17 at the next).
//!
//! Added by hand since (`import_icons.py` keeps such files): the Settings keys of round 12 and,
//! in round 13, `triangle` (Phosphor's triangle, Bold and Fill: the outer edge of its warning
//! sign without the «!»), the Air chart's mark of a lost adapter.
//!
//! The window caption buttons (minimise, maximise, close) are not part of the set: they stay
//! Segoe Fluent glyphs like every Windows 11 window (`theme::caption_icon`).

use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};

// `FILES`: every bundled icon file, `(asset path, SVG)`, sorted by path (written by build.rs
// from `assets/icons/`).
include!(concat!(env!("OUT_DIR"), "/icon_assets.rs"));

/// The icon sizes, px: small (12: status bar, chevrons, tick marks), medium (16: buttons, tabs,
/// rows, menus), large (20: empty states, dialog marks), extra large (24: big marks).
pub const SIZES: [f32; 4] = [S, M, L, XL];
/// Small: the status bar, chevrons, tick marks, the type mark on a 16 px square.
pub const S: f32 = 12.;
/// Medium: buttons, tabs, list rows, menus, the sidebar.
pub const M: f32 = 16.;
/// Large: empty states and the marks of dialogs.
pub const L: f32 = 20.;
/// Extra large: the big marks (a dialog's document, «done»).
pub const XL: f32 = 24.;

/// A requested size snapped to the allowed sizes: up to 12 → 12, below 18 → 16, below 22 → 20,
/// else 24. Old sizes map as the round-12 table says (11 → 12, 13–15 → 16, 18 → 20, 22–26 → 24).
pub fn snap(size: f32) -> f32 {
    if size <= S {
        return S;
    }
    SIZES[1..]
        .iter()
        .copied()
        .find(|s| size < s + 2.)
        .unwrap_or(XL)
}

/// The bundled file at `path` (`icons/check.svg`, `icons/fill/folder.svg`), if the set has it.
pub fn find(path: &str) -> Option<&'static [u8]> {
    FILES
        .binary_search_by(|(p, _)| (*p).cmp(path))
        .ok()
        .map(|i| FILES[i].1)
}

/// Whether the set has a Fill twin for `key`.
pub fn has_fill(key: &str) -> bool {
    find(&format!("icons/fill/{key}.svg")).is_some()
}

/// The asset path of icon `key`: its Fill when `filled` and the set has one, else its Bold.
pub fn path(key: &str, filled: bool) -> SharedString {
    if filled && has_fill(key) {
        return format!("icons/fill/{key}.svg").into();
    }
    format!("icons/{key}.svg").into()
}

/// The window's asset source: the bundled set first, then gpui-kit's full catalogue.
#[derive(Clone, Copy, Debug, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = find(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut all = gpui_kit::assets::AllAssets.list(path)?;
        for (p, _) in FILES {
            if p.starts_with(path) && !all.iter().any(|a| a.as_ref() == *p) {
                all.push((*p).into());
            }
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key the window draws by name (the Lucide names it always used, the glyph map's
    /// targets and the keys the views pass to `theme::svg_icon`): each must be in the set.
    pub(crate) const KEYS: &[&str] = &[
        "activity", "app-window", "archive", "arrow-down", "arrow-down-to-line", "arrow-left-right",
        "arrow-right", "arrow-up", "arrow-up-down", "arrow-up-to-line", "award", "ban", "bell",
        "book-open", "chart-column", "check", "chevron-down", "chevron-right", "chevron-up",
        "chevrons-down", "chevrons-up", "chevrons-up-down", "circle-alert", "circle-check",
        "circle-off", "circle-pause", "circle-play", "circle-plus", "circle-x", "clock", "code",
        "command", "copy", "disc", "download", "ellipsis", "external-link", "eye", "eye-off",
        "fast-forward", "feather", "file", "file-plus", "file-text", "film", "flag", "folder",
        "folder-input", "folder-open", "folder-plus", "funnel", "funnel-x", "gauge", "globe",
        "grip-vertical", "hard-drive", "hash", "image", "info", "keyboard", "languages", "layers",
        "layout-dashboard", "layout-grid", "link", "list", "list-checks", "list-plus",
        "loader-circle", "lock", "magnet", "map-pin", "message-square", "minus", "monitor", "moon",
        "move-horizontal", "music", "palette", "panel-bottom", "panel-left", "panel-right",
        "panel-right-close", "pause", "picture-in-picture-2", "play", "plug-zap", "plus", "power",
        "puzzle", "radio", "radio-tower", "refresh-cw", "rename", "rotate-ccw", "rss", "save",
        "scroll-text", "search", "send", "settings", "settings-2", "shield-check",
        "sliders-horizontal", "square-arrow-out-up-right", "sun", "sun-moon", "table-2", "terminal",
        "trash", "triangle", "triangle-alert", "trophy", "undo-2", "unplug", "upload", "user-plus",
        "users",
        "wrench", "x", "zap",
    ];

    /// The paths gpui-kit's own controls draw (`IconName`s used inside gpui-component: menus,
    /// selects, inputs, dialogs, notifications, tables, the sidebar): none may leak Lucide.
    pub(crate) const KIT_PATHS: &[&str] = &[
        "icons/arrow-down.svg", "icons/arrow-up.svg", "icons/asterisk.svg", "icons/ban.svg",
        "icons/book-open.svg", "icons/calendar.svg", "icons/case-sensitive.svg", "icons/check.svg",
        "icons/chevron-down.svg", "icons/chevron-left.svg", "icons/chevron-right.svg",
        "icons/chevron-up.svg", "icons/chevrons-up-down.svg", "icons/circle-check.svg",
        "icons/circle-x.svg", "icons/close.svg", "icons/copy.svg", "icons/delete.svg",
        "icons/ellipsis.svg", "icons/external-link.svg", "icons/eye.svg", "icons/eye-off.svg",
        "icons/inbox.svg", "icons/info.svg", "icons/loader.svg", "icons/loader-circle.svg",
        "icons/maximize.svg", "icons/minimize.svg", "icons/minus.svg", "icons/panel-bottom.svg",
        "icons/panel-bottom-open.svg", "icons/panel-left.svg", "icons/panel-left-close.svg",
        "icons/panel-left-open.svg", "icons/panel-right.svg", "icons/panel-right-close.svg",
        "icons/panel-right-open.svg", "icons/plus.svg", "icons/refresh-cw.svg",
        "icons/replace.svg", "icons/search.svg", "icons/sort-ascending.svg",
        "icons/sort-descending.svg", "icons/square.svg", "icons/star.svg", "icons/star-fill.svg",
        "icons/triangle-alert.svg", "icons/undo-2.svg", "icons/user.svg",
    ];

    /// A file is an SVG of the set: Phosphor's 256 grid, painted with the text colour, and it
    /// has a shape to paint.
    fn assert_svg(path: &str, bytes: &[u8]) {
        let text = std::str::from_utf8(bytes).unwrap_or_else(|_| panic!("{path} is not UTF-8"));
        assert!(text.starts_with("<svg"), "{path} is not an SVG");
        assert!(text.contains(r#"viewBox="0 0 256 256""#), "{path} is not on Phosphor's grid");
        assert!(text.contains("currentColor"), "{path} does not take the text colour");
        assert!(text.contains(" d=\""), "{path} has no path to draw");
    }

    #[test]
    fn every_key_has_a_bold_and_a_fill_or_falls_back_to_the_bold() {
        for key in KEYS {
            let bold = format!("icons/{key}.svg");
            let bytes = find(&bold).unwrap_or_else(|| panic!("the set has no {bold}"));
            assert_svg(&bold, bytes);
            let filled = path(key, true);
            let bytes = Assets.load(&filled).unwrap().expect("a path the source serves");
            assert_svg(&filled, &bytes);
            assert_eq!(filled.starts_with("icons/fill/"), has_fill(key), "{key}");
            assert_eq!(path(key, false).as_ref(), bold);
        }
    }

    #[test]
    fn the_selected_marks_have_a_fill_twin() {
        // what the views draw filled when it is selected or on
        for key in [
            "arrow-up", "arrow-down", "chart-column", "layers", "pause", "clock", "triangle-alert",
            "circle-check", "globe", "folder", "info", "users", "sliders-horizontal", "scroll-text",
            "feather", "settings", "gauge", "lock", "shield-check", "bell", "palette", "keyboard",
            "terminal", "wrench", "rss", "funnel", "star",
            // the chart's mark of a lost adapter is the solid one (round 13, «Знаки»)
            "triangle",
        ] {
            assert!(has_fill(key), "{key} has no Fill twin");
        }
        // signs whose Fill is only a square around them keep the Bold
        for key in ["check", "plus", "x", "chevron-down", "ellipsis", "link", "minus"] {
            assert!(!has_fill(key), "{key} must keep its Bold when selected");
        }
    }

    #[test]
    fn gpui_kit_controls_draw_the_set() {
        for p in KIT_PATHS {
            let bytes = find(p).unwrap_or_else(|| panic!("gpui-kit draws {p}: the set must have it"));
            assert_svg(p, bytes);
            let served = Assets.load(p).unwrap().expect("served");
            assert_eq!(served.as_ref(), bytes, "{p} must come from the set, not Lucide");
        }
    }

    #[test]
    fn every_bundled_file_is_an_svg_of_the_set_and_sorted() {
        assert!(FILES.len() > 200, "{} files", FILES.len());
        for w in FILES.windows(2) {
            assert!(w[0].0 < w[1].0, "FILES must be sorted for find(): {} {}", w[0].0, w[1].0);
        }
        for (p, bytes) in FILES {
            assert_svg(p, bytes);
            if let Some(key) = p.strip_prefix("icons/fill/") {
                assert!(find(&format!("icons/{key}")).is_some(), "{p} has no Bold beside it");
            }
        }
    }

    #[test]
    fn other_paths_fall_through_to_gpui_kit() {
        // a Lucide icon the set does not replace still loads; an unknown path still errors
        assert!(find("icons/github.svg").is_none());
        assert!(Assets.load("icons/github.svg").unwrap().is_some());
        assert!(Assets.load("icons/no-such-icon.svg").is_err());
        let listed = Assets.list("icons/fill/").unwrap();
        assert!(listed.iter().any(|p| p.as_ref() == "icons/fill/folder.svg"));
    }

    /// The arguments of the call whose `(` is at `open`, split at its top-level commas.
    fn args_of(text: &str, open: usize) -> Option<Vec<&str>> {
        let (mut depth, mut start, mut args, mut in_str) = (0i32, open + 1, Vec::new(), false);
        let bytes = text.as_bytes();
        let mut i = open;
        while i < bytes.len() {
            let c = bytes[i];
            if in_str {
                if c == b'\\' {
                    i += 1;
                } else if c == b'"' {
                    in_str = false;
                }
            } else {
                match c {
                    b'"' => in_str = true,
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => {
                        depth -= 1;
                        if depth == 0 {
                            args.push(&text[start..i]);
                            return Some(args);
                        }
                    }
                    b',' if depth == 1 => {
                        args.push(&text[start..i]);
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        None
    }

    fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                rs_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    /// Every icon size written as a number at a call site is 12, 16, 20 or 24: the helpers snap
    /// anyway, but the code says what is drawn. (`views/settings/` is the Settings work of round
    /// 12, which moves its own sizes; its preview is a scaled copy of the window.)
    #[test]
    fn literal_icon_sizes_at_call_sites_are_allowed() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let call = regex::Regex::new(
            r"(?:^|[^A-Za-z0-9_])(svg_icon|svg_icon_as|svg_icon_inherit|svg_icon_inherit_as|icon|icon_as|icon_inherit|icon_inherit_as|glyph_el|spinner|spinner_in|state_icon)\(",
        )
        .unwrap();
        let plain = regex::Regex::new(r"^\s*(\d+(?:\.\d*)?)\s*$").unwrap();
        let either =
            regex::Regex::new(r"^\s*if\s+[\w.]+\s*\{\s*(\d+(?:\.\d*)?)\s*\}\s*else\s*\{\s*(\d+(?:\.\d*)?)\s*\}\s*$")
                .unwrap();
        let mut files = Vec::new();
        rs_files(&src, &mut files);
        let (mut bad, mut seen) = (Vec::new(), 0);
        for f in files {
            let rel = f.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
            // The window preview of Appearance draws the window at 0.75: its sizes follow the window's.
            if rel == "views/settings/preview.rs" || rel == "icons.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap();
            for m in call.captures_iter(&text) {
                let whole = m.get(0).unwrap();
                let line_start = text[..whole.start()].rfind('\n').map_or(0, |i| i + 1);
                if text[line_start..whole.start() + 1].trim_end().ends_with("fn") {
                    continue;
                }
                let Some(args) = args_of(&text, whole.end() - 1) else { continue };
                let Some(size) = args.get(1) else { continue };
                let nums: Vec<&str> = if let Some(c) = plain.captures(size) {
                    vec![c.get(1).unwrap().as_str()]
                } else if let Some(c) = either.captures(size) {
                    vec![c.get(1).unwrap().as_str(), c.get(2).unwrap().as_str()]
                } else {
                    continue;
                };
                for n in nums {
                    seen += 1;
                    let v: f32 = n.trim_end_matches('.').parse().unwrap();
                    if !SIZES.contains(&v) {
                        let line = text[..whole.start()].matches('\n').count() + 1;
                        bad.push(format!("{rel}:{line}: {} {n}", &m[1]));
                    }
                }
            }
        }
        assert!(seen > 100, "the scan found only {seen} sizes");
        assert!(bad.is_empty(), "icon sizes outside 12/16/20/24:\n{}", bad.join("\n"));
    }

    #[test]
    fn sizes_snap_to_multiples_of_four() {
        for s in SIZES {
            assert_eq!(s % 4., 0., "{s}");
            assert_eq!(snap(s), s);
        }
        for (asked, drawn) in [
            (8., 12.),
            (9., 12.),
            (10., 12.),
            (11., 12.),
            (12., 12.),
            (13., 16.),
            (14., 16.),
            (15., 16.),
            (17., 16.),
            (18., 20.),
            (20., 20.),
            (22., 24.),
            (26., 24.),
        ] {
            assert_eq!(snap(asked), drawn, "{asked}");
        }
        // whole device pixels at the usual display scales
        for s in SIZES {
            for scale in [1., 1.25, 1.5, 1.75, 2.] {
                let device = s * scale;
                assert_eq!(device, device.round(), "{s} px at {scale}");
            }
        }
    }
}
