//! The title bar (components/TitleBar.tsx): the window has no OS frame, so this 48 px bar is its
//! caption. The mark and name, the screen switch, the network pill, Settings and the window
//! buttons. Empty parts of the bar drag the window; the window buttons are Windows' own caption
//! buttons (snap layouts included) through GPUI's window control areas.

use std::{cell::Cell, rc::Rc};

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    App, Bounds, Context, Entity, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, WindowControlArea, canvas, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{IntakeLink, Kind, Link, SpeedMode, ThemePref},
    i18n::{L, Lang, lang},
    model::{AppModel, SettingsSection},
    motion,
    theme::{self, Palette, glyph, size},
    views::tablo::anim::{hit_area, pressed},
};

/// The mark: a 3×3 grid of dots, the middle one lime (Tablo's `.t-logo`).
pub(super) fn logo(p: &Palette) -> gpui_kit::Div {
    const ON: [u8; 9] = [1, 0, 1, 0, 2, 0, 1, 0, 1];
    let mut grid = div().flex().flex_col().gap(px(2.));
    for row in ON.chunks(3) {
        let mut line = div().flex().gap(px(2.));
        for &c in row {
            let color = match c {
                2 => p.k,
                1 => p.text,
                _ => p.text.opacity(0.16),
            };
            line = line.child(div().size(px(4.)).rounded_full().bg(color));
        }
        grid = grid.child(line);
    }
    grid
}

pub struct TitleBarView {
    model: Entity<AppModel>,
    /// Where the screen switch and its three tabs were laid out last frame, in window pixels:
    /// the highlight slides between them.
    switch_at: Rc<Cell<Bounds<Pixels>>>,
    tabs_at: Rc<[Cell<Bounds<Pixels>>; 3]>,
    /// The tab the highlight was last drawn under.
    shown_tab: Option<usize>,
    /// A click asked for another tab: the highlight slides to it. Anything else that moves it
    /// (Ctrl+1/2/3, the palette, the model) moves it at once.
    slide: bool,
    /// The tabs have been measured: the highlight is drawn on its own from then on.
    placed: bool,
}

impl TitleBarView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            switch_at: Rc::default(),
            tabs_at: Rc::default(),
            shown_tab: None,
            slide: false,
            placed: false,
        }
    }
}

/// A tool of the bar: `face` looks and lays out as it is drawn, while clicks land on a box
/// 4 px taller above and below and 3 px wider each side (40 px high for the 32 px squares).
/// Hover lights the face; a press takes it one shade further.
fn tool(
    id: &'static str,
    face: gpui_kit::Div,
    hover_bg: Hsla,
    hover_fg: Hsla,
    hover_line: Option<Hsla>,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let group = SharedString::from(format!("{id}-hit"));
    let press = pressed(hover_bg, hover_fg);
    let face = face
        .id(SharedString::from(format!("{id}-face")))
        .group_hover(group.clone(), move |s| {
            let s = s.bg(hover_bg).text_color(hover_fg);
            match hover_line {
                Some(line) => s.border_color(line),
                None => s,
            }
        })
        .group_active(group.clone(), move |s| s.bg(press).text_color(hover_fg));
    hit_area(SharedString::from(id), group, 3., 4.)
        .occlude()
        .child(face)
}

/// A zero-cost element that writes where its parent was laid out into `cell`, and draws the
/// view once more when that moved (the highlight is placed from last frame's layout).
fn measure(
    cell: Rc<[Cell<Bounds<Pixels>>; 3]>,
    at: Option<usize>,
    switch: Rc<Cell<Bounds<Pixels>>>,
    view: gpui_kit::WeakEntity<TitleBarView>,
) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let slot: &Cell<Bounds<Pixels>> = match at {
                Some(i) => &cell[i],
                None => &switch,
            };
            if slot.get() != bounds {
                slot.set(bounds);
                window.on_next_frame(move |_, cx| {
                    let _ = view.update(cx, |_, cx| cx.notify());
                });
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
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
        let stats_open = m.stats_open;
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
            .child(logo(&p))
            .child(
                div()
                    .text_size(theme::fs(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child("BoltTorrent"),
            )
            .when(demo, |this| {
                this.child(
                    div()
                        .id("tb-demo")
                        .occlude()
                        .text_size(theme::fs(10.))
                        .line_height(theme::fs(10.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.amber)
                        .border_1()
                        .border_color(p.amber.opacity(0.45))
                        .rounded(theme::r(4.))
                        .px(px(5.))
                        .py(px(3.))
                        .child(L("DEMO", "ДЕМО"))
                        .tooltip(tip(L(
                            "The window runs on demo data",
                            "Окно работает на демонстрационных данных",
                        ))),
                )
            });

        // The screen switch: the highlight under the open tab slides to the one clicked (and
        // moves at once for a key), the label colours follow it.
        let active = if stats_open {
            2
        } else if mode == Kind::Air {
            0
        } else {
            1
        };
        let still = self.shown_tab != Some(active) && !std::mem::take(&mut self.slide);
        self.shown_tab = Some(active);
        let switch_at = self.switch_at.get();
        let tab_at = self.tabs_at[active].get();
        // Until the tabs have been laid out once the highlight sits in its tab; then it is
        // simply there, with no slide in from nowhere.
        let placed = switch_at.size.width > px(0.) && tab_at.size.width > px(0.);
        let hold = still || !placed || !self.placed;
        self.placed |= placed;
        let pill_x = motion::tween_unless(
            window,
            cx,
            "tb-pill-x",
            (tab_at.left() - switch_at.left()).as_f32(),
            motion::MOVE,
            hold,
        );
        let pill_w = motion::tween_unless(
            window,
            cx,
            "tb-pill-w",
            tab_at.size.width.as_f32(),
            motion::MOVE,
            hold,
        );
        let lit: Vec<f32> = (0..3)
            .map(|i| {
                motion::tween_unless(
                    window,
                    cx,
                    SharedString::from(format!("tb-tab-lit-{i}")),
                    if i == active { 1. } else { 0. },
                    motion::MOVE,
                    still,
                )
            })
            .collect();
        let pill_shadow = vec![
            gpui_kit::BoxShadow {
                color: p.line_2,
                offset: gpui_kit::point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: true,
            },
            gpui_kit::BoxShadow {
                color: gpui_kit::black().opacity(if p.dark { 0.25 } else { 0.08 }),
                offset: gpui_kit::point(px(0.), px(1.)),
                blur_radius: px(3.),
                spread_radius: px(0.),
                inset: false,
            },
        ];
        let weak = cx.entity().downgrade();
        let (tabs_at, switch_cell) = (self.tabs_at.clone(), self.switch_at.clone());

        let mode_button =
            |slot: usize, kind: Option<Kind>, count: usize, cx: &mut Context<Self>| {
                let on = slot == active;
                let (id, label, hint) = match kind {
                    Some(Kind::Air) => (
                        "mode-air",
                        L("Air", "Эфир"),
                        L(
                            "Seed your own files (Ctrl+1)",
                            "Раздача своих файлов (Ctrl+1)",
                        ),
                    ),
                    Some(Kind::Intake) => (
                        "mode-intake",
                        L("Intake", "Приёмная"),
                        L("Downloads (Ctrl+2)", "Загрузки (Ctrl+2)"),
                    ),
                    None => (
                        "mode-stats",
                        L("Stats", "Статистика"),
                        L("Statistics (Ctrl+3)", "Статистика (Ctrl+3)"),
                    ),
                };
                // The label lights up as the highlight arrives under it (same weight, only colour).
                let color = theme::mix(p.text, p.text_2, lit[slot]);
                let (hover, press) = (p.text, p.raise_2);
                let icon = if let Some(kind) = kind {
                    theme::svg_icon(
                        if kind == Kind::Air {
                            "arrow-up"
                        } else {
                            "arrow-down"
                        },
                        13.,
                        if count > 0 {
                            theme::mix(p.k, color, lit[slot])
                        } else {
                            color
                        },
                    )
                    .into_any_element()
                } else {
                    theme::svg_icon_inherit("chart-column", 13.).into_any_element()
                };
                div()
                    .id(id)
                    .occlude()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(10.))
                    .pr(px(12.))
                    .py(px(4.))
                    .rounded(theme::r(8.))
                    .text_size(theme::fs(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color)
                    .cursor_pointer()
                    .child(measure(
                        tabs_at.clone(),
                        Some(slot),
                        switch_cell.clone(),
                        weak.clone(),
                    ))
                    // Before the tabs are measured the open one carries the highlight itself.
                    .when(on && !placed, |this| {
                        this.bg(p.menu).shadow(pill_shadow.clone())
                    })
                    // The open tab keeps its hover and press styles too (they change nothing on
                    // it): GPUI tracks the pointer only for an element that has them, so a tab
                    // left while open would otherwise come back lit as if still under it.
                    .hover(move |s| s.text_color(hover))
                    .active(move |s| {
                        let s = s.text_color(hover);
                        if on { s } else { s.bg(press) }
                    })
                    .child(icon)
                    .child(label)
                    .when(count > 0, |this| {
                        this.child(
                            div()
                                .text_size(theme::fs(11.))
                                .text_color(p.text_3)
                                .child(count.to_string()),
                        )
                    })
                    .tooltip(tip(hint))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if slot != active {
                            this.slide = true;
                        }
                        this.model.update(cx, |m, cx| match kind {
                            Some(kind) => m.set_mode(kind, cx),
                            None => m.open_stats(cx),
                        });
                    }))
            };

        // The highlight is its own box under the labels, so it can travel between them.
        let highlight = placed.then(|| {
            div()
                .absolute()
                .top(px(3.))
                .bottom(px(3.))
                .left(px(pill_x))
                .w(px(pill_w))
                .rounded(theme::r(8.))
                .bg(p.menu)
                .shadow(pill_shadow.clone())
        });
        let switch = div()
            .ml(px(8.))
            .relative()
            .flex()
            .gap(px(2.))
            .p(px(3.))
            .rounded(theme::r(11.))
            .bg(p.bg_2)
            .border_1()
            .border_color(p.line)
            .child(measure(
                tabs_at.clone(),
                None,
                switch_cell.clone(),
                weak.clone(),
            ))
            .children(highlight)
            .child(mode_button(0, Some(Kind::Air), busy[0], cx))
            .child(mode_button(1, Some(Kind::Intake), busy[1], cx))
            .child(mode_button(2, None, 0, cx));

        let _ = (pill.bg, pill.border, pill.glyph);
        let ok = pill.color != p.red && !pill.spin;
        let net_fg = if pill.color == p.red { p.red } else { p.text_2 };
        let net = div()
            .id("tb-pill")
            .occlude()
            .h(px(28.))
            .px(px(8.))
            .rounded(theme::r(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_size(theme::fs(11.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(net_fg)
            .cursor_pointer()
            .hover(move |s| s.text_color(p.text))
            .active(move |s| s.text_color(p.text).bg(p.raise_2))
            .child(if pill.spin {
                motion::spinner("tb-pill-spin", 10., p.text_2).into_any_element()
            } else {
                motion::pulse_dot("tb-led", 6., if ok { p.k } else { p.red }, ok).into_any_element()
            })
            .child(pill.label)
            .when(!pill.tip.is_empty(), |this| this.tooltip(tip(pill.tip)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_settings(true, Some(SettingsSection::Network), cx)
                });
            }));

        let (tool_hover_bg, tool_hover_fg) = (p.raise_2, p.text);
        let palette_face = div()
            .flex_shrink_0()
            .h(px(28.))
            .pl(px(10.))
            .pr(px(8.))
            .rounded(theme::r(8.))
            .border_1()
            .border_color(p.line)
            .flex()
            .items_center()
            .gap(px(8.))
            .text_size(theme::fs(12.))
            .text_color(p.text_3)
            .child(theme::svg_icon_inherit("search", 12.))
            .child(L("Commands", "Команды"))
            .child(
                div()
                    .px(px(5.))
                    .py(px(1.))
                    .rounded(theme::r(4.))
                    .border_1()
                    .border_color(p.line_2)
                    .text_size(theme::fs(10.5))
                    .line_height(theme::fs(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_2)
                    .child("Ctrl+P"),
            );
        let palette_btn = tool(
            "tb-palette",
            palette_face,
            p.raise_3,
            tool_hover_fg,
            Some(p.line_2),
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
        let quiet_face = div()
            .flex_shrink_0()
            .when(quiet_on, |d| {
                d.h(px(28.))
                    .px(px(9.))
                    .rounded(theme::r(7.))
                    .border_1()
                    .border_color(p.amber.opacity(0.38))
                    .gap(px(5.))
                    .text_size(theme::fs(12.))
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(!quiet_on, |d| d.w(px(34.)).h(px(32.)).rounded(theme::r(6.)))
            .flex()
            .items_center()
            .justify_center()
            .bg(quiet_bg)
            .text_color(quiet_fg)
            .child(theme::svg_icon_inherit(
                if quiet_on { "feather" } else { "zap" },
                14.,
            ))
            .when(quiet_on, |d| d.child(L("Quiet", "Тихо")));
        let quiet_btn = tool(
            "tb-quiet",
            quiet_face,
            quiet_hover_bg,
            if quiet_on { quiet_fg } else { tool_hover_fg },
            None,
        )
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
        let square = || {
            div()
                .flex_shrink_0()
                .w(px(34.))
                .h(px(32.))
                .rounded(theme::r(6.))
                .flex()
                .items_center()
                .justify_center()
        };
        let theme_btn = tool(
            "tb-theme",
            square()
                .text_color(p.text_2)
                .child(theme::svg_icon_inherit(theme_icon, 14.)),
            tool_hover_bg,
            tool_hover_fg,
            None,
        )
        .tooltip(tip(theme_tip))
        .on_click(cx.listener(|this, _, _, cx| {
            this.model.update(cx, |m, cx| m.cycle_theme(cx));
        }));

        let settings = tool(
            "tb-settings",
            square()
                .when(settings_open, |this| this.bg(tool_hover_bg))
                .text_color(if settings_open { p.text } else { p.text_2 })
                .child(theme::svg_icon_inherit("settings", 15.)),
            tool_hover_bg,
            tool_hover_fg,
            None,
        )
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
                    .child(palette_btn)
                    .child(div().flex_1().min_w(px(8.)))
                    .child(net)
                    .child(quiet_btn)
                    .child(theme_btn)
                    .child(settings),
            )
            .child(caps)
    }
}
