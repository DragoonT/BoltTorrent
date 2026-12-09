//! The small parts of Classic, drawn as in docs/internal/ui-research/bolttorrent4/torrent.src.html
//! (variant A): its extra tokens, the toolbar buttons, the state of a torrent as colour, icon
//! and word, the progress bar with its figure on it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    AnyView, App, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, TextRun, Window, canvas,
    div, prelude::FluentBuilder as _, px, relative,
};

use crate::{
    api::{Kind, StateName, Torrent},
    i18n::{L, Lang, lang},
    theme::{self, Palette, mix},
};

use super::Probes;

/// The user's text size against the design's: 1 at 100 %, 1.25 at 125 %. Widths made for text
/// (columns, the sidebar, labels) grow with it.
pub fn text_scale() -> f32 {
    theme::fs(16.).as_f32() / 16.
}

/// Records where the element it is put in was drawn, under `key`: a menu hangs from it. Put
/// it in an element that is `relative`.
pub fn probe(probes: Probes, key: &'static str) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            probes.borrow_mut().insert(key, bounds);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// How wide `text` is in the body font at `size` px: whether a name fits its cell.
pub fn text_w(window: &mut Window, text: &str, size: f32) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    let run = TextRun {
        len: text.len(),
        font: gpui_kit::font(theme::font_text()),
        color: gpui_kit::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text.to_owned().into(), px(size), &[run], None)
        .width
        .as_f32()
}

/// The concept's tokens that the palette has no name for.
#[derive(Clone, Copy)]
pub struct Tok {
    /// `--card`: inputs and outlined buttons.
    pub card: Hsla,
    /// `--card2`: the framed highlight of the sidebar and the pane tabs.
    pub card2: Hsla,
    /// `--sel`: a selected row.
    pub sel: Hsla,
    /// `--hov`: a row under the mouse.
    pub hov: Hsla,
    /// `--btn` / `--btntx`: the primary button.
    pub btn: Hsla,
    pub btn_tx: Hsla,
    /// `--track`: the empty part of a bar.
    pub track: Hsla,
}

pub fn tok(p: &Palette) -> Tok {
    // The theme preset holds them (`theme::Tokens::card` …), so every Classic preset has its own.
    Tok {
        card: p.card,
        card2: p.card2,
        sel: p.sel,
        hov: p.hov,
        btn: p.text,
        btn_tx: p.bg,
        track: p.piece_miss,
    }
}

/// A tooltip with one line of text.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    /// `.t-pri`: filled with the text colour.
    Primary,
    /// `.t-out`: a card with a hairline.
    Outline,
    /// `.t-b`: text and icon only.
    Plain,
    /// `.t-ic`: a square with an icon.
    Icon,
}

/// The group a button's hit area and its face share.
const BUTTON: &str = "cl-button";

/// A button's resting, hovered and pressed fills, and its ink. The press is the hover one step
/// further, so the two read as one control.
pub fn button_fills(kind: Btn, p: &Palette) -> (Hsla, Hsla, Hsla, Hsla) {
    let t = tok(p);
    let clear = gpui_kit::transparent_black();
    match kind {
        Btn::Primary => (
            t.btn,
            mix(t.btn, p.bg, 0.86),
            mix(t.btn, p.bg, 0.74),
            t.btn_tx,
        ),
        Btn::Outline => (
            t.card,
            mix(p.text, t.card, 0.07),
            mix(p.text, t.card, 0.13),
            p.text,
        ),
        Btn::Plain => (clear, p.raise_2, p.raise_3, p.text),
        Btn::Icon => (clear, p.raise_2, p.raise_3, p.text_2),
    }
}

/// A toolbar button (`.t-b`), 32 px high. A disabled one keeps its place in `--tx3`.
///
/// What it returns is the button's hit area: 40 px high and 3 px wider on each side than the
/// face, reaching into the toolbar's gaps (the negative margin gives the room back, so nothing
/// moves). The face lights up while the pointer is anywhere in it.
pub fn tool_button(
    id: impl Into<SharedString>,
    kind: Btn,
    icon: &str,
    label: Option<&str>,
    enabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (bg, hover_bg, press_bg, fg) = button_fills(kind, p);
    let fg = if enabled { fg } else { p.text_3 };
    let id: SharedString = id.into();
    let face = div()
        .id(SharedString::from(format!("{id}-face")))
        .flex_shrink_0()
        .h(px(32.))
        .rounded(theme::r(8.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .map(|d| match label {
            Some(_) => d.px(px(11.)),
            None => d.w(px(32.)),
        })
        .whitespace_nowrap()
        .text_size(theme::fs(12.5))
        .font_weight(if kind == Btn::Primary {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .bg(bg)
        .text_color(fg)
        .border_1()
        .border_color(if kind == Btn::Outline {
            p.line_2
        } else {
            gpui_kit::transparent_black()
        })
        .when(enabled, |d| {
            d.group_hover(BUTTON, move |s| s.bg(hover_bg))
                .group_active(BUTTON, move |s| s.bg(press_bg))
        })
        .child(theme::svg_icon_inherit(icon, 15.))
        .when_some(label, |d, l| d.child(l.to_owned()));
    div()
        .id(id)
        .group(BUTTON)
        .flex_shrink_0()
        .flex()
        .items_center()
        .py(px(4.))
        .my(px(-4.))
        .px(px(3.))
        .mx(px(-3.))
        .when(enabled, |d| d.cursor_pointer())
        .child(face)
}

/// `.t-vsep`: the rule between groups of the toolbar.
pub fn vsep(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .w(px(1.))
        .h(px(22.))
        .mx(px(6.))
        .bg(p.line_2)
}

/// `.t-kbd`: a key in a hairline box.
pub fn kbd(text: &str, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .px(px(5.))
        .rounded(theme::r(5.))
        .border_1()
        .border_color(p.line_2)
        .text_size(theme::fs(10.5))
        .line_height(theme::fs(15.))
        .text_color(p.text_3)
        .child(text.to_owned())
}

/// How a torrent's state reads in Classic: its colour, Lucide icon and word.
pub struct Look {
    pub color: Hsla,
    pub icon: &'static str,
    pub word: &'static str,
    /// The bar of a finished, stopped torrent is paler.
    pub dim: bool,
}

pub fn look_of(t: &Torrent, p: &Palette) -> Look {
    let l = |color, icon, word| Look {
        color,
        icon,
        word,
        dim: false,
    };
    match t.state {
        StateName::Downloading => l(p.blue, "arrow-down", L("Downloading", "Качается")),
        StateName::Seeding => l(p.green, "arrow-up", L("Seeding", "Раздаётся")),
        StateName::Done => Look {
            dim: true,
            ..l(p.green, "check", L("Completed", "Завершён"))
        },
        StateName::Paused if t.finished => Look {
            dim: true,
            ..l(p.gray, "pause", L("Paused", "Пауза"))
        },
        StateName::Paused => l(p.gray, "pause", L("Paused", "Пауза")),
        StateName::Queued => l(p.gray, "clock", L("Queued", "В очереди")),
        StateName::Checking => l(p.amber, "refresh-cw", L("Checking", "Проверка")),
        StateName::WaitingAdapter => l(p.gray, "clock", L("No adapter", "Ждёт адаптер")),
        StateName::WaitingNetwork => l(p.gray, "clock", L("No network", "Ждёт сеть")),
        StateName::Error => {
            let missing = t.error.as_deref().is_some_and(|e| {
                let e = e.to_lowercase();
                e.contains("missing") || e.contains("не найден") || e.contains("нет файл")
            });
            l(
                p.red,
                "triangle-alert",
                if missing {
                    L("Files missing", "Нет файлов")
                } else {
                    L("Error", "Ошибка")
                },
            )
        }
    }
}

/// Black or white, whichever reads better on `c`.
pub fn ink_on(c: Hsla) -> Hsla {
    let rgb = c.to_rgb();
    let lum = 0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b;
    if lum > 0.55 {
        gpui_kit::rgb(0x111113).into()
    } else {
        gpui_kit::white()
    }
}

/// `.t-prog`: a 16 px bar with its figure in the middle. The figure is drawn twice, in the
/// text colour over the track and in the ink of the fill over the fill, the way a native
/// progress bar does, so it reads at every value.
pub fn progress(frac: f32, text: String, color: Hsla, width: f32, p: &Palette) -> Div {
    let t = tok(p);
    let frac = frac.clamp(0., 1.);
    let label = |c: Hsla| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(width))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(theme::fs(10.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c)
            .child(text.clone())
    };
    div()
        .relative()
        .w(px(width))
        .h(px(16.))
        .rounded(theme::r(5.))
        .bg(t.track)
        .overflow_hidden()
        .child(label(p.text))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(frac))
                .rounded(theme::r(5.))
                .bg(color)
                .overflow_hidden()
                .child(label(ink_on(color))),
        )
}

/// `s` in the reader's quotation marks: «…» in Russian, “…” in English.
pub fn quoted(s: &str) -> String {
    match lang() {
        Lang::Ru => format!("«{s}»"),
        Lang::En => format!("“{s}”"),
    }
}

/// "Air" or "Intake" in the reader's language.
pub fn net_name(k: Kind) -> &'static str {
    match k {
        Kind::Air => L("Air", "Эфир"),
        Kind::Intake => L("Intake", "Приёмная"),
    }
}

/// A number with its thousands apart: "1 063" / "1,063".
pub fn grouped(n: u64) -> String {
    let s = n.to_string();
    let sep = match lang() {
        Lang::Ru => '\u{a0}',
        Lang::En => ',',
    };
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// Two decimals with the reader's decimal mark: "0,00" / "12.04".
pub fn two(v: f64) -> String {
    if !v.is_finite() {
        return "∞".to_owned();
    }
    let s = format!("{v:.2}");
    match lang() {
        Lang::Ru => s.replace('.', ","),
        Lang::En => s,
    }
}

/// A short time left for a table cell: "2 h 59 m", "25 m", "40 s".
pub fn short_eta(secs: u64) -> String {
    let (h_, m_, s_, d_) = match lang() {
        Lang::En => ("h", "m", "s", "d"),
        Lang::Ru => ("ч", "м", "с", "д"),
    };
    let m = secs / 60;
    let h = m / 60;
    if secs < 60 {
        format!("{secs} {s_}")
    } else if m < 60 {
        format!("{m} {m_}")
    } else if h < 24 {
        format!("{h} {h_} {} {m_}", m % 60)
    } else {
        format!("{} {d_} {} {h_}", h / 24, h % 24)
    }
}

/// The colour of a category's tag, steady for its name.
pub fn cat_color(name: &str, p: &Palette) -> Hsla {
    const DARK: [u32; 6] = [0xa78bfa, 0x60a5fa, 0xf59e0b, 0xf472b6, 0x34d399, 0xfb7185];
    const LIGHT: [u32; 6] = [0x8b5cf6, 0x3b82f6, 0xf59e0b, 0xec4899, 0x10b981, 0xf43f5e];
    let h = name
        .bytes()
        .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let i = (h % 6) as usize;
    gpui_kit::rgb(if p.dark { DARK[i] } else { LIGHT[i] }).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{TEST_LOCK, set_lang};

    #[test]
    fn numbers_read_the_local_way() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::Ru);
        assert_eq!(grouped(1063), "1\u{a0}063");
        assert_eq!(two(0.0), "0,00");
        assert_eq!(short_eta(3 * 3600 - 60), "2 ч 59 м");
        set_lang(Lang::En);
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(grouped(999), "999");
        assert_eq!(two(12.044), "12.04");
        assert_eq!(short_eta(25 * 60), "25 m");
        assert_eq!(short_eta(26 * 3600), "1 d 2 h");
    }

    #[test]
    fn ink_follows_the_fill() {
        assert_eq!(
            ink_on(gpui_kit::white()),
            Hsla::from(gpui_kit::rgb(0x111113))
        );
        assert_eq!(
            ink_on(Hsla::from(gpui_kit::rgb(0x2563eb))),
            gpui_kit::white()
        );
    }
}
