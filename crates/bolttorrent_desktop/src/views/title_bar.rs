//! The title bar (components/TitleBar.tsx): the window has no OS frame, so this 48 px bar is its
//! caption. The mark and name, the Air/Intake switch, the network pill, Settings and the window
//! buttons. Empty parts of the bar drag the window; the window buttons are Windows' own caption
//! buttons (snap layouts included) through GPUI's window control areas.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    App, Context, Entity, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    WindowControlArea, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{IntakeLink, Kind, Link, SpeedMode, ThemePref},
    i18n::{L, Lang, lang},
    model::{AppModel, SettingsSection},
    motion,
    theme::{self, Palette, glyph, size},
};

pub struct TitleBarView {
    model: Entity<AppModel>,
}

impl TitleBarView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

/// What the pill says about the network of the open tab: colours (text, background, border),
/// glyph, label, tooltip.
struct Pill {
    color: Hsla,
    bg: Hsla,
    border: Hsla,
    spin: bool,
    glyph: char,
    label: String,
    tip: String,
}

fn pill(p: &Palette, m: &AppModel) -> Pill {
    let snap = m.snap.as_deref();
    let tinted = |c: Hsla, bg: f32, border: f32, glyph, label: String, tip: String| Pill {
        color: c,
        bg: c.opacity(bg),
        border: c.opacity(border),
        spin: false,
        glyph,
        label,
        tip,
    };
    let wait = |label: &str, tip: String| Pill {
        color: p.text_2,
        bg: p.raise_2,
        border: p.line,
        spin: true,
        glyph: glyph::CLOCK,
        label: label.to_owned(),
        tip,
    };
    let port = |n: Option<u16>| match (n, lang()) {
        (Some(n), Lang::En) => format!(", port {n}"),
        (Some(n), Lang::Ru) => format!(", порт {n}"),
        (None, _) => String::new(),
    };
    if m.mode == Kind::Intake {
        return match snap.map(|s| &s.intake_link) {
            None | Some(IntakeLink::Starting { .. }) => {
                let reason = match snap.map(|s| &s.intake_link) {
                    Some(IntakeLink::Starting { reason }) => reason.clone(),
                    _ => String::new(),
                };
                wait(L("Starting downloads…", "Запускаем загрузки…"), reason)
            }
            Some(IntakeLink::Error { reason }) => tinted(
                p.red,
                0.14,
                0.40,
                glyph::WARNING,
                L(
                    "Downloads stopped · see the log",
                    "Загрузки остановлены · см. журнал",
                )
                .to_owned(),
                reason.clone(),
            ),
            Some(IntakeLink::Up { listen_port }) => {
                let s = &snap.expect("an up link has a snapshot").settings;
                let extras: Vec<&str> = [
                    (s.intake_dht, "DHT"),
                    (s.intake_upnp, "UPnP"),
                    (s.intake_lsd, "LSD"),
                ]
                .into_iter()
                .filter_map(|(on, name)| on.then_some(name))
                .collect();
                let mut label = L("Regular network", "Обычная сеть").to_owned();
                for e in extras {
                    label.push_str(" · ");
                    label.push_str(e);
                }
                let port = port(*listen_port);
                let tip = match lang() {
                    Lang::En => format!(
                        "Downloads use your regular internet connection, not the VPN{port}. They keep going when the adapter is gone."
                    ),
                    Lang::Ru => format!(
                        "Загрузки идут через обычный интернет, а не через VPN{port}. Без адаптера они не останавливаются."
                    ),
                };
                tinted(p.blue, 0.11, 0.32, glyph::GLOBE, label, tip)
            }
        };
    }
    match snap.map(|s| &s.link) {
        None | Some(Link::Starting { .. }) => wait(
            L("Checking TorrentVPN…", "Проверяем TorrentVPN…"),
            L(
                "BoltTorrent is looking for the adapter",
                "BoltTorrent ищет адаптер",
            )
            .to_owned(),
        ),
        Some(Link::Waiting { reason }) => tinted(
            p.red,
            0.14,
            0.40,
            glyph::WARNING,
            L(
                "No adapter · traffic stopped",
                "Нет адаптера · обмен остановлен",
            )
            .to_owned(),
            reason.clone(),
        ),
        Some(Link::Up {
            adapter,
            address,
            listen_port,
        }) => {
            let where_ = format!("{address}{}", port(*listen_port));
            let (label, tip) = match lang() {
                Lang::En => (
                    format!("Only {adapter} · kill switch"),
                    format!(
                        "Air goes only through {adapter} ({where_}). If the adapter disappears, Air stops at once; downloads in Intake keep going."
                    ),
                ),
                Lang::Ru => (
                    format!("Только {adapter} · killswitch"),
                    format!(
                        "Эфир идёт только через {adapter} ({where_}). Если адаптер пропадёт, Эфир сразу остановится, а загрузки в Приёмной продолжатся."
                    ),
                ),
            };
            // The light theme tints the pill a little less (`:root.light .pill-ok`).
            tinted(
                p.green,
                if p.dark { 0.11 } else { 0.07 },
                0.32,
                glyph::LOCK,
                label,
                tip,
            )
        }
    }
}

impl Render for TitleBarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let mode = m.mode;
        let demo = m.is_demo();
        let busy = [m.busy_count(Kind::Air), m.busy_count(Kind::Intake)];
        let quiet_on = m
            .snap
            .as_deref()
            .is_some_and(|s| s.settings.speed_mode == SpeedMode::Quiet);
        let theme_pref = m.prefs.theme;
        let settings_open = m.settings_open;
        let pill = pill(&p, m);
        let maximized = window.is_maximized();

        let brand = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .size(px(23.))
                    .rounded(px(6.))
                    .bg(p.k)
                    .border_1()
                    .border_color(gpui_kit::white().opacity(if p.dark { 0.22 } else { 0.14 }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(theme::svg_icon(
                        if mode == Kind::Air {
                            "radio"
                        } else {
                            "download"
                        },
                        13.,
                        p.k_ink,
                    )),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_2)
                    .child("BoltTorrent"),
            )
            .when(demo, |this| {
                this.child(
                    div()
                        .id("tb-demo")
                        .occlude()
                        .font_family(theme::font_mono())
                        .text_size(px(10.))
                        .line_height(px(10.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.amber)
                        .border_1()
                        .border_color(p.amber.opacity(0.45))
                        .rounded(px(4.))
                        .px(px(5.))
                        .py(px(3.))
                        .child(L("DEMO", "ДЕМО"))
                        .tooltip(tip(L(
                            "The window runs on demo data",
                            "Окно работает на демонстрационных данных",
                        ))),
                )
            });

        let mode_button = |kind: Kind, count: usize, cx: &mut Context<Self>| {
            let on = mode == kind;
            let (k, _) = p.accent(kind);
            let (label, hint) = match kind {
                Kind::Air => (
                    L("Air", "Эфир"),
                    L(
                        "Seed your own files (Ctrl+1)",
                        "Раздача своих файлов (Ctrl+1)",
                    ),
                ),
                Kind::Intake => (
                    L("Intake", "Приёмная"),
                    L("Downloads (Ctrl+2)", "Загрузки (Ctrl+2)"),
                ),
            };
            let color = if on { k } else { p.text_3 };
            let (hover, hover_bg) = (p.text_2, p.raise_2);
            let dot_id = match kind {
                Kind::Air => "mode-dot-air",
                Kind::Intake => "mode-dot-intake",
            };
            div()
                .id(match kind {
                    Kind::Air => "mode-air",
                    Kind::Intake => "mode-intake",
                })
                .occlude()
                .flex()
                .items_center()
                .gap_2()
                .px(px(16.))
                .py(px(5.))
                .rounded(px(8.))
                .border_1()
                .border_color(if on {
                    k.opacity(0.28)
                } else {
                    gpui_kit::transparent_black()
                })
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .cursor_pointer()
                .when(on, |this| {
                    if p.dark {
                        this.bg(k.opacity(0.16))
                    } else {
                        this.bg(gpui_kit::white()).shadow(p.shadow_sm())
                    }
                })
                .when(!on, |this| {
                    this.hover(move |s| s.text_color(hover).bg(hover_bg))
                })
                .active(|s| s.opacity(0.84))
                .child(if on && count > 0 {
                    motion::pulse_dot(dot_id, 7., color, true).into_any_element()
                } else {
                    div()
                        .size(px(8.))
                        .rounded_full()
                        .border_2()
                        .border_color(color)
                        .when(on, |this| this.bg(color))
                        .into_any_element()
                })
                .child(label)
                .when(count > 0, |this| {
                    this.child(
                        div()
                            .min_w(px(18.))
                            .h(px(16.))
                            .px(px(5.))
                            .rounded(px(8.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .line_height(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .bg(if on { color.opacity(0.22) } else { p.raise_3 })
                            .text_color(if on { color } else { p.text_2 })
                            .child(count.to_string()),
                    )
                })
                .tooltip(tip(hint))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.set_mode(kind, cx));
                }))
        };

        let switch = div()
            .ml(px(20.))
            .flex()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(10.))
            .bg(p.raise_2)
            .child(mode_button(Kind::Air, busy[0], cx))
            .child(mode_button(Kind::Intake, busy[1], cx));

        let pill_hover_border = pill.color.opacity(0.55);
        let net = div()
            .id("tb-pill")
            .occlude()
            .h(px(28.))
            .px(px(12.))
            .rounded(px(14.))
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(pill.color)
            .bg(pill.bg)
            .border_1()
            .border_color(pill.border)
            .cursor_pointer()
            .hover(move |s| s.border_color(pill_hover_border))
            .active(|s| s.opacity(0.84))
            .child(if pill.spin {
                motion::spinner("tb-pill-spin", 12., pill.color).into_any_element()
            } else {
                theme::icon(pill.glyph, 12., pill.color).into_any_element()
            })
            .child(pill.label)
            .when(!pill.tip.is_empty(), |this| this.tooltip(tip(pill.tip)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_settings(true, Some(SettingsSection::Network), cx)
                });
            }));

        let (tool_hover_bg, tool_hover_fg) = (p.raise_2, p.text);
        let palette_btn = div()
            .id("tb-palette")
            .occlude()
            .flex_shrink_0()
            .h(px(28.))
            .px(px(10.))
            .rounded(px(7.))
            .bg(p.raise_2)
            .border_1()
            .border_color(p.line)
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(12.))
            .text_color(p.text_2)
            .cursor_pointer()
            .hover(move |s| {
                s.bg(p.raise_3)
                    .text_color(tool_hover_fg)
                    .border_color(p.line_2)
            })
            .active(|s| s.opacity(0.84))
            .child(theme::svg_icon_inherit("search", 12.))
            .child(L("Commands", "Команды"))
            .child(
                div()
                    .px(px(5.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .bg(p.raise_3)
                    .font_family(theme::font_mono())
                    .text_size(px(10.))
                    .line_height(px(12.))
                    .text_color(p.text_3)
                    .child("Ctrl+P"),
            )
            .tooltip(tip(L(
                "Command palette — search actions, torrents & settings (Ctrl+P)",
                "Палитра команд — быстрый поиск действий, торрентов и настроек (Ctrl+P)",
            )))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| m.toggle_palette(cx));
            }));

        let (quiet_bg, quiet_hover_bg, quiet_fg) = if quiet_on {
            (p.amber.opacity(0.16), p.amber.opacity(0.24), p.amber)
        } else {
            (gpui_kit::transparent_black(), tool_hover_bg, p.text_2)
        };
        let quiet_btn = div()
            .id("tb-quiet")
            .occlude()
            .flex_shrink_0()
            .when(quiet_on, |d| {
                d.h(px(28.))
                    .px(px(9.))
                    .rounded(px(7.))
                    .border_1()
                    .border_color(p.amber.opacity(0.38))
                    .gap(px(5.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!quiet_on, |d| d.w(px(34.)).h(px(32.)).rounded(px(6.)))
            .flex()
            .items_center()
            .justify_center()
            .bg(quiet_bg)
            .text_color(quiet_fg)
            .cursor_pointer()
            .hover(move |s| {
                s.bg(quiet_hover_bg)
                    .text_color(if quiet_on { quiet_fg } else { tool_hover_fg })
            })
            .active(|s| s.opacity(0.82))
            .child(theme::svg_icon_inherit(
                if quiet_on { "feather" } else { "zap" },
                14.,
            ))
            .when(quiet_on, |d| d.child(L("Quiet", "Тихо")))
            .tooltip(tip(if quiet_on {
                L(
                    "Quiet upload mode is on (Ctrl+Shift+Q)",
                    "Тихий режим отдачи включён (Ctrl+Shift+Q)",
                )
            } else {
                L(
                    "Full upload speed — click for Quiet mode (Ctrl+Shift+Q)",
                    "Полная скорость отдачи — нажмите для «Тихо» (Ctrl+Shift+Q)",
                )
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| m.toggle_quiet(cx));
            }));

        let (theme_icon, theme_tip) = match theme_pref {
            ThemePref::Dark => (
                "moon",
                L(
                    "Theme: Dark — click to switch (Ctrl+Shift+T)",
                    "Тема: тёмная — переключить (Ctrl+Shift+T)",
                ),
            ),
            ThemePref::Light => (
                "sun",
                L(
                    "Theme: Light — click to switch (Ctrl+Shift+T)",
                    "Тема: светлая — переключить (Ctrl+Shift+T)",
                ),
            ),
            ThemePref::System => (
                "monitor",
                L(
                    "Theme: Match Windows — click to switch (Ctrl+Shift+T)",
                    "Тема: как в Windows — переключить (Ctrl+Shift+T)",
                ),
            ),
        };
        let theme_btn = div()
            .id("tb-theme")
            .occlude()
            .flex_shrink_0()
            .w(px(34.))
            .h(px(32.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(p.text_2)
            .cursor_pointer()
            .hover(move |s| s.bg(tool_hover_bg).text_color(tool_hover_fg))
            .active(|s| s.opacity(0.82))
            .child(theme::svg_icon_inherit(theme_icon, 14.))
            .tooltip(tip(theme_tip))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| m.cycle_theme(cx));
            }));

        let settings = div()
            .id("tb-settings")
            .occlude()
            .flex_shrink_0()
            .w(px(34.))
            .h(px(32.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .when(settings_open, |this| this.bg(tool_hover_bg))
            .text_color(if settings_open { p.text } else { p.text_2 })
            .cursor_pointer()
            .hover(move |s| s.bg(tool_hover_bg).text_color(tool_hover_fg))
            .active(|s| s.opacity(0.82))
            .child(theme::svg_icon_inherit("settings", 15.))
            .tooltip(tip(L("Settings (Ctrl+,)", "Настройки (Ctrl+,)")))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model
                    .update(cx, |m, cx| m.open_settings(true, None, cx));
            }));

        let cap = |id: &'static str, g: char, area: WindowControlArea, close: bool| {
            let (hover_bg, hover_fg): (Hsla, Hsla) = if close {
                // Windows' own red of the close button (`.cap-x:hover`).
                (gpui_kit::rgb(0xc42b1c).into(), gpui_kit::white())
            } else {
                (p.raise_2, p.text)
            };
            div()
                .id(id)
                .w(px(size::CAPTION_BUTTON))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.text_2)
                .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                .window_control_area(area)
                .child(theme::caption_icon(g, 10.))
        };
        let caps = div()
            .flex()
            .flex_shrink_0()
            .h_full()
            .child(cap(
                "cap-min",
                glyph::MINIMIZE,
                WindowControlArea::Min,
                false,
            ))
            .child(cap(
                "cap-max",
                if maximized {
                    glyph::RESTORE
                } else {
                    glyph::MAXIMIZE
                },
                WindowControlArea::Max,
                false,
            ))
            .child(cap(
                "cap-close",
                glyph::CLOSE,
                WindowControlArea::Close,
                true,
            ));

        div()
            .id("title-bar")
            .h(px(size::TITLE_BAR))
            .flex_shrink_0()
            .border_b_1()
            .border_color(p.line)
            .flex()
            .items_center()
            .gap_3()
            // No background of its own: the window's (`--bg`, or Mica through it) shows.
            .child(
                // Everything but the window buttons; its empty parts move the window.
                div()
                    .id("tb-drag")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap_3()
                    .pl_4()
                    .window_control_area(WindowControlArea::Drag)
                    .child(brand)
                    .child(switch)
                    .child(div().flex_1().min_w(px(8.)))
                    .child(net)
                    .child(palette_btn)
                    .child(quiet_btn)
                    .child(theme_btn)
                    .child(settings),
            )
            .child(caps)
    }
}
