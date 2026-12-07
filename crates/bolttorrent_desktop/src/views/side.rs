//! The side column (components/Side.tsx, `.rcol` of app.css), 300 px wide (264 in a narrow
//! window); in the table view it opens on demand.
//!
//! Air: the upload heatmap (its own view), the Full / Quiet upload speed and the journal of the
//! tab's events. Intake: what to do when everything is downloaded, the queue (downloads at once,
//! the ratio to seed up to) and tiles of the latest finished downloads.
//!
//! The small controls of ui.tsx (`Card`, `Segmented`, the stepper, the select) are drawn here
//! for now; other regions have their own until they move into a shared module.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    AnyElement, App, AppContext as _, BoxShadow, Context, Div, Entity, FontWeight, HighlightStyle,
    Hsla, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, StyledText, Window, anchored,
    deferred, div, linear_color_stop, linear_gradient, point, prelude::FluentBuilder as _, px, rgb,
    rgba,
};

use crate::{
    api::{AfterDone, ContentHint, Kind, SpeedMode, StateName},
    format::{ago, bytes, clock, ratio, speed},
    i18n::{L, Lang, lang},
    model::AppModel,
    present::{EventTone, content_glyph, event_for, event_text, event_tone},
    theme::{self, Palette, glyph, size},
    views::heatmap::HeatmapView,
};

/// Below this window width the column narrows to 264 px (`@media (max-width: 1120px)`).
const NARROW: f32 = 1120.;
/// The journal shows the latest this many events.
const JOURNAL_MAX: usize = 30;
/// The ratios "Seed up to" offers; None: no limit.
const RATIOS: [Option<f32>; 5] = [Some(1.), Some(1.5), Some(2.), Some(3.), None];

pub struct SideView {
    model: Entity<AppModel>,
    heatmap: Entity<HeatmapView>,
    /// The "Seed up to" list is open.
    ratio_open: bool,
}

impl SideView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        let heatmap = cx.new(|cx| HeatmapView::new(model.clone(), cx));
        Self {
            model,
            heatmap,
            ratio_open: false,
        }
    }
}

// ---- small controls (ui.tsx) -------------------------------------------------------------------

fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

fn shadow(color: u32, y: f32, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: rgba(color).into(),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }]
}

/// `.card`: a raised box with a title, optional Lucide icon, and an optional note on the right.
fn card(title: &str, svg: Option<&'static str>, aside: Option<String>, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .bg(p.raise)
        .border_1()
        .border_color(p.line)
        .rounded(px(12.))
        .pt(px(10.))
        .px(px(12.))
        .pb(px(11.))
        .when(!p.dark, |this| this.shadow(shadow(0x0f17200a, 1., 2.)))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap_2()
                .mb(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .when_some(svg, |this, name| {
                            this.child(theme::svg_icon(name, 14., p.text_2))
                        })
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(title.to_owned()),
                        ),
                )
                .when_some(aside, |this, a| {
                    this.child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(12.))
                            .text_color(p.text_3)
                            .whitespace_nowrap()
                            .child(a),
                    )
                }),
        )
}

/// `.cs`: the quiet explanation under a control.
fn note(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .mt(px(6.))
        .text_size(px(11.5))
        .line_height(px(16.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `.kv`: a label on the left, a control on the right.
fn kv(label: &str, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .min_h(px(34.))
        .text_size(px(13.))
        .text_color(p.text_2)
        .child(label.to_owned())
}

struct Seg<T> {
    value: T,
    glyph: Option<char>,
    label: &'static str,
    hint: Option<&'static str>,
}

/// `Segmented` of ui.tsx (`.seg`): one choice of a few; a click on another one calls `pick`
/// on the model.
fn segmented<T: Copy + PartialEq + 'static>(
    id: &'static str,
    value: Option<T>,
    options: Vec<Seg<T>>,
    p: &Palette,
    model: &Entity<AppModel>,
    pick: fn(&mut AppModel, T, &mut Context<AppModel>),
) -> Div {
    let mut row = div()
        .flex()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(8.))
        .bg(p.raise_2);
    for (i, o) in options.into_iter().enumerate() {
        let on = value == Some(o.value);
        let hover = p.text;
        let model = model.clone();
        let v = o.value;
        let button = div()
            .id(SharedString::from(format!("{id}-{i}")))
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .px_2()
            .py(px(5.))
            .rounded(px(6.))
            .text_size(px(13.))
            .line_height(px(18.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(if on { p.text } else { p.text_2 })
            .cursor_pointer()
            .when(on, |this| {
                if p.dark {
                    this.bg(p.raise_3).shadow(shadow(0x00000033, 1., 2.))
                } else {
                    this.bg(gpui_kit::white())
                        .shadow(shadow(0x0f17201f, 1., 2.))
                }
            })
            .when(!on, |this| this.hover(move |s| s.text_color(hover)))
            .when_some(o.glyph, |this, g| this.child(theme::icon_inherit(g, 12.)))
            .child(o.label)
            .when_some(o.hint, |this, h| this.tooltip(tip(h)))
            .on_click(move |_, _, cx: &mut App| {
                if !on {
                    model.update(cx, |m, cx| pick(m, v, cx));
                }
            });
        row = row.child(button);
    }
    row
}

/// `.ibtn` of the stepper: 26 px, a Lucide glyph, dimmed and inert when `enabled` is false.
fn step_button(
    id: &'static str,
    svg: &'static str,
    hint: &'static str,
    enabled: bool,
    p: &Palette,
) -> gpui_kit::Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_3, p.text);
    div()
        .id(id)
        .size(px(26.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .bg(p.raise_2)
        .text_color(p.text_2)
        .child(theme::svg_icon_inherit(svg, 11.))
        .tooltip(tip(hint))
        .when(enabled, |this| {
            this.cursor_pointer()
                .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                .active(|s| s.opacity(0.8))
        })
        .when(!enabled, |this| this.opacity(0.35))
}

fn ratio_label(r: Option<f32>) -> String {
    match r {
        None => L("no limit", "без предела").to_owned(),
        Some(r) => ratio(r as f64),
    }
}

fn same_ratio(a: Option<f32>, b: Option<f32>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => (a - b).abs() < 1e-3,
        _ => false,
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The gradient of a library tile (`.tile-video` …).
fn tile_colors(c: ContentHint) -> (u32, u32) {
    match c {
        ContentHint::Video => (0x3b5bdb, 0x1e2a5a),
        ContentHint::Audio => (0xa23bdb, 0x3d1a5a),
        ContentHint::Image => (0xdb8a3b, 0x5a341a),
        ContentHint::Archive | ContentHint::Other => (0x4b5563, 0x1f2937),
        ContentHint::Disk => (0x0ea5a4, 0x0f3a40),
        ContentHint::Book => (0xb45309, 0x45210a),
        ContentHint::App => (0x2563eb, 0x172554),
    }
}

// ---- the journal ---------------------------------------------------------------------------

struct JournalRow {
    at_unix: u64,
    tone: EventTone,
    name: Option<String>,
    text: String,
    /// The engine's own words, for the tooltip.
    raw: String,
    /// The torrent to select on click: only one that is in this tab.
    hash: Option<String>,
}

impl SideView {
    fn journal(&self, mode: Kind, p: &Palette, cx: &mut Context<Self>) -> Div {
        let m = self.model.read(cx);
        let rows: Vec<JournalRow> = m
            .events
            .iter()
            .filter(|e| event_for(e, mode, |h| m.kind_of(h)))
            .take(JOURNAL_MAX)
            .map(|e| JournalRow {
                at_unix: e.at_unix,
                tone: event_tone(e),
                name: e.name.clone(),
                text: event_text(e),
                raw: e.text.clone(),
                hash: e.info_hash.clone().filter(|h| m.kind_of(h) == Some(mode)),
            })
            .collect();
        let aside = rows.first().map(|r| ago(r.at_unix, now_unix()));
        let body: AnyElement = if rows.is_empty() {
            note(
                L(
                    "Adapter drops, tracker errors and copies sent will show up here.",
                    "Здесь появятся пропажи адаптера, ошибки трекеров и отданные копии.",
                ),
                p,
            )
            .mt_0()
            .into_any_element()
        } else {
            let mut list = div()
                .id("journal")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .mx(px(-6.))
                .flex()
                .flex_col();
            for (i, r) in rows.into_iter().enumerate() {
                list = list.child(self.journal_row(i, r, p, cx));
            }
            list.into_any_element()
        };
        card(L("Journal", "Журнал"), Some("scroll-text"), aside, p)
            .flex_1()
            .flex_shrink(1.)
            .min_h_0()
            .overflow_hidden()
            .child(body)
    }

    fn journal_row(
        &self,
        i: usize,
        r: JournalRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (dot, dot_svg) = match r.tone {
            EventTone::Red => (p.red, "triangle-alert"),
            EventTone::Amber => (p.amber, "triangle-alert"),
            EventTone::Green => (p.green, "circle-check"),
            EventTone::Blue => (p.blue, "info"),
            EventTone::Gray => (p.gray, "info"),
        };
        // "<b>Name</b> — text", wrapping as one paragraph.
        let mut line = String::new();
        let mut highlights = Vec::new();
        if let Some(n) = &r.name {
            line.push_str(n);
            highlights.push((
                0..n.len(),
                HighlightStyle {
                    color: Some(p.text),
                    font_weight: Some(FontWeight::SEMIBOLD),
                    ..Default::default()
                },
            ));
            line.push_str(" — ");
        }
        line.push_str(&r.text);
        let text = StyledText::new(line).with_highlights(highlights);
        let hover = p.raise_2;
        div()
            .id(SharedString::from(format!("j-{i}")))
            .flex()
            .items_start()
            .gap_2()
            .px(px(6.))
            .py(px(4.))
            .rounded(px(6.))
            .text_size(px(12.))
            .line_height(px(17.))
            .text_color(p.text_2)
            .child(
                div()
                    .w(px(12.))
                    .h(px(17.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(theme::svg_icon(dot_svg, 11., dot)),
            )
            .child(
                div()
                    .w(px(38.))
                    .flex_shrink_0()
                    .text_color(p.text_3)
                    .child(clock(r.at_unix, false)),
            )
            .child(div().flex_1().min_w_0().child(text))
            .map(|this| match r.hash {
                Some(hash) => this
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .tooltip(tip(L("Show in the list", "Показать в списке")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hash.clone();
                        this.model.update(cx, |m, cx| m.select(Some(hash), cx));
                    })),
                None => this.tooltip(tip(r.raw)),
            })
    }

    // ---- Air -------------------------------------------------------------------------------

    fn air(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let m = self.model.read(cx);
        let settings = m.snap.as_deref().map(|s| &s.settings);
        let mode = settings.map_or(SpeedMode::Full, |s| s.speed_mode);
        let quiet = speed(settings.map_or(0, |s| s.quiet_upload_bps));
        let explain = match (mode, lang()) {
            (SpeedMode::Full, _) => L(
                "Sending as fast as the adapter allows.",
                "Отдаём сколько пропускает адаптер.",
            )
            .to_owned(),
            (SpeedMode::Quiet, Lang::En) => {
                format!("At most {quiet} in total, so the network stays free for games and calls.")
            }
            (SpeedMode::Quiet, Lang::Ru) => {
                format!("Не больше {quiet} на всё — сеть остаётся свободной для игр и звонков.")
            }
        };
        let speed_seg = segmented(
            "speed",
            Some(mode),
            vec![
                Seg {
                    value: SpeedMode::Full,
                    glyph: Some(glyph::SPEED_HIGH),
                    label: L("Full", "Полная"),
                    hint: None,
                },
                Seg {
                    value: SpeedMode::Quiet,
                    glyph: Some(glyph::SPEED_LOW),
                    label: L("Quiet", "Тихо"),
                    hint: None,
                },
            ],
            p,
            &self.model,
            |m, v, cx| {
                let call = m.backend().set_speed_mode(v);
                m.act(
                    L("Couldn't change the speed", "Не удалось сменить скорость"),
                    call,
                    cx,
                )
                .detach();
            },
        );
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                card(
                    L("Upload by day", "Отдача по дням"),
                    Some("activity"),
                    Some(L("16 weeks", "16 недель").to_owned()),
                    p,
                )
                .child(
                    div()
                        .min_h(px(108.))
                        .flex()
                        .flex_col()
                        .child(self.heatmap.clone()),
                ),
            )
            .child(
                card(L("Upload speed", "Скорость отдачи"), Some("gauge"), None, p)
                    .child(speed_seg)
                    .child(note(explain, p)),
            )
            .child(self.journal(Kind::Air, p, cx))
            .into_any_element()
    }

    // ---- Intake ----------------------------------------------------------------------------

    fn intake(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let m = self.model.read(cx);
        let list = m.torrents_of(Kind::Intake);
        let waiting = list
            .iter()
            .filter(|t| {
                matches!(
                    t.state,
                    StateName::Downloading | StateName::Queued | StateName::Checking
                )
            })
            .count();
        let mut done: Vec<_> = list.iter().filter(|t| t.finished).collect();
        let done_count = done.len();
        let done_bytes: u64 = done.iter().map(|t| t.selected_bytes).sum();
        done.sort_by_key(|t| std::cmp::Reverse(t.finished_unix.unwrap_or(0)));
        let tiles: Vec<Tile> = done
            .into_iter()
            .take(3)
            .map(|t| Tile {
                hash: t.info_hash.clone(),
                name: t.name.clone(),
                folder: t.folder.clone(),
                content: t.content,
                size: t.selected_bytes,
                finished: t.finished_unix,
            })
            .collect();
        let settings = m.snap.as_deref().map(|s| &s.settings);
        let n = settings.map_or(3, |s| s.max_active_downloads);
        let limit = settings.and_then(|s| s.default_ratio_limit);
        let after = m.app.as_ref().map(|a| a.after_done);

        let when_aside = if waiting > 0 {
            match lang() {
                Lang::En => format!("{waiting} to go"),
                Lang::Ru => format!("ждём ещё {waiting}"),
            }
        } else {
            L("all downloaded", "всё скачано").to_owned()
        };
        let when_note = match after {
            Some(AfterDone::Sleep) => L(
                "When the whole queue is downloaded, the computer goes to sleep. You get a minute's notice to cancel.",
                "Когда всё в очереди скачается, компьютер уснёт. За минуту до этого покажем, чтобы можно было отменить.",
            ),
            Some(AfterDone::Shutdown) => L(
                "When the whole queue is downloaded, the computer shuts down. You get a minute's notice to cancel.",
                "Когда всё в очереди скачается, компьютер выключится. За минуту до этого покажем, чтобы можно было отменить.",
            ),
            _ => L(
                "When everything is downloaded, BoltTorrent keeps seeding up to the ratio limit.",
                "Когда всё скачается, BoltTorrent продолжит раздавать до предела.",
            ),
        };
        let after_seg = segmented(
            "after",
            Some(after.unwrap_or(AfterDone::Nothing)),
            vec![
                Seg {
                    value: AfterDone::Nothing,
                    glyph: None,
                    label: L("Nothing", "Ничего"),
                    hint: Some(L(
                        "Leave the computer as it is",
                        "Оставить компьютер как есть",
                    )),
                },
                Seg {
                    value: AfterDone::Sleep,
                    glyph: Some(glyph::MOON),
                    label: L("Sleep", "Сон"),
                    hint: Some(L("Put the computer to sleep", "Перевести компьютер в сон")),
                },
                Seg {
                    value: AfterDone::Shutdown,
                    glyph: Some(glyph::POWER),
                    label: L("Shut down", "Выключить"),
                    hint: Some(L("Shut the computer down", "Выключить компьютер")),
                },
            ],
            p,
            &self.model,
            |m, v, cx| {
                m.save_app_settings(
                    L(
                        "Couldn't save the setting",
                        "Не удалось сохранить настройку",
                    ),
                    move |app| app.after_done = v,
                    cx,
                );
            },
        );

        let queue_what = L("Couldn't change the queue", "Не удалось изменить очередь");
        let stepper = div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                step_button("q-fewer", "minus", L("Fewer", "Меньше"), n > 1, p).when(
                    n > 1,
                    |this| {
                        this.on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |m, cx| {
                                let call = m.backend().set_max_active(n - 1);
                                m.act(queue_what, call, cx).detach();
                            });
                        }))
                    },
                ),
            )
            .child(
                div()
                    .min_w(px(20.))
                    .flex()
                    .justify_center()
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text)
                    .child(n.to_string()),
            )
            .child(
                step_button("q-more", "plus", L("More", "Больше"), n < 10, p).when(
                    n < 10,
                    |this| {
                        this.on_click(cx.listener(move |this, _, _, cx| {
                            this.model.update(cx, |m, cx| {
                                let call = m.backend().set_max_active(n + 1);
                                m.act(queue_what, call, cx).detach();
                            });
                        }))
                    },
                ),
            );

        let done_aside = (done_count > 0).then(|| format!("{done_count} · {}", bytes(done_bytes)));

        // The column scrolls when the window is too short for all three cards.
        div()
            .id("side")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        card(
                            L("When done", "После завершения"),
                            Some("power"),
                            Some(when_aside),
                            p,
                        )
                        .child(after_seg)
                        .child(note(when_note, p)),
                    )
                    .child(
                        card(L("Queue", "Очередь"), Some("layers"), None, p)
                            .child(kv(L("Downloads at once", "Качать одновременно"), p).child(stepper))
                            .child(
                                kv(L("Seed up to", "Раздавать до"), p)
                                    .child(self.ratio_select(limit, p, cx)),
                            )
                            .child(note(
                                L(
                                    "After a download, BoltTorrent seeds until it has sent this much. Applies to new downloads; change it for one in its Details.",
                                    "После загрузки раздаём, пока не отдадим столько. Для новых загрузок; у каждой меняется в «Подробнее».",
                                ),
                                p,
                            )),
                    )
                    .child(
                        card(
                            L("Done", "Готово"),
                            Some("circle-check"),
                            done_aside,
                            p,
                        )
                        .child(self.library(tiles, p, cx)),
                    ),
            )
            .into_any_element()
    }

    /// The "Seed up to" select: a button with the current ratio and, when open, the list of
    /// ratios under it.
    fn ratio_select(&self, limit: Option<f32>, p: &Palette, cx: &mut Context<Self>) -> Div {
        let open = self.ratio_open;
        let (hover_bg, line_2) = (p.raise_3, p.line_2);
        let button = div()
            .id("ratio")
            .h(px(30.))
            .min_w(px(84.))
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .pl(px(10.))
            .pr(px(8.))
            .rounded(px(6.))
            .bg(p.raise_2)
            .border_1()
            .border_color(if open { p.line_2 } else { p.line })
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.text)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).border_color(line_2))
            .child(ratio_label(limit))
            .child(theme::icon(glyph::CHEVRON_DOWN, 10., p.text_2))
            .on_click(cx.listener(|this, _, _, cx| {
                this.ratio_open = !this.ratio_open;
                cx.notify();
            }));
        let mut menu = div()
            .id("ratio-menu")
            .occlude()
            .min_w(px(104.))
            .flex()
            .flex_col()
            .p_1()
            .rounded(px(8.))
            .border_1()
            .border_color(p.line_2)
            .bg(p.menu)
            .shadow(p.shadow_sm());
        for (i, r) in RATIOS.into_iter().enumerate() {
            let on = same_ratio(r, limit);
            let hover = p.raise_2;
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("ratio-{i}")))
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .rounded(px(5.))
                    .text_size(px(13.))
                    .text_color(p.text)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(
                        div()
                            .w(px(12.))
                            .when(on, |this| this.child(theme::icon(glyph::CHECK, 11., p.k))),
                    )
                    .child(ratio_label(r))
                    // Mouse down, not click: the column closes the list on any mouse down
                    // outside it, and this one is outside too.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.ratio_open = false;
                            cx.notify();
                            if !on {
                                this.model.update(cx, |m, cx| {
                                    let call = m.backend().set_default_ratio(r);
                                    m.act(
                                        L(
                                            "Couldn't change the ratio limit",
                                            "Не удалось сменить предел раздачи",
                                        ),
                                        call,
                                        cx,
                                    )
                                    .detach();
                                });
                            }
                        }),
                    ),
            );
        }
        div()
            .relative()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if this.ratio_open {
                    this.ratio_open = false;
                    cx.notify();
                }
            }))
            .child(button)
            .when(open, |this| {
                // A zero-size box at the button's bottom right corner: `anchored` hangs the
                // list from where it is laid out.
                this.child(
                    div().absolute().top(px(34.)).right_0().child(
                        deferred(
                            anchored()
                                .anchor(gpui_kit::Anchor::TopRight)
                                .snap_to_window_with_margin(px(8.))
                                .child(menu),
                        )
                        .with_priority(1),
                    ),
                )
            })
    }

    /// `Library`: tiles of the latest three finished downloads; a click opens the folder, a
    /// right click the details.
    fn library(&self, tiles: Vec<Tile>, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        if tiles.is_empty() {
            return note(
                L(
                    "Finished downloads show up here; one click opens the folder.",
                    "Скачанное появится здесь — открыть папку в один клик.",
                ),
                p,
            )
            .mt_0()
            .into_any_element();
        }
        let now = now_unix();
        let mut row = div().flex().gap_2();
        for t in tiles {
            let (c1, c2) = tile_colors(t.content);
            let when = t.finished.map(|f| ago(f, now)).unwrap_or_default();
            let hint = format!(
                "{}\n{} · {when}\n{}",
                t.name,
                bytes(t.size),
                L("Open folder", "Открыть папку")
            );
            let folder = t.folder.clone();
            let hash = t.hash.clone();
            let white: Hsla = gpui_kit::white();
            row = row.child(
                div()
                    .id(SharedString::from(format!("tile-{}", t.hash)))
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(66.))
                    .rounded(px(8.))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .items_start()
                    .p(px(8.))
                    .overflow_hidden()
                    .text_color(white)
                    .cursor_pointer()
                    .border_1()
                    .border_color(white.opacity(0.10))
                    .bg(linear_gradient(
                        160.,
                        linear_color_stop(rgb(c1), 0.),
                        linear_color_stop(rgb(c2), 1.),
                    ))
                    .hover(move |s| s.top(px(-2.)).border_color(white.opacity(0.28)))
                    .active(|s| s.opacity(0.88))
                    .child(
                        div()
                            .absolute()
                            .top(px(7.))
                            .right(px(7.))
                            .opacity(0.55)
                            .child(theme::icon(content_glyph(t.content), 18., white)),
                    )
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .text_size(px(12.))
                            .line_height(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t.name.clone()),
                    )
                    .child(div().text_size(px(11.)).opacity(0.8).child(bytes(t.size)))
                    .tooltip(tip(hint))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let folder = folder.clone();
                        this.model.update(cx, |m, cx| {
                            let call = m.backend().reveal(&folder);
                            m.act(
                                L("Couldn't open the folder", "Не удалось открыть папку"),
                                call,
                                cx,
                            )
                            .detach();
                        });
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, _, cx| {
                            let hash = hash.clone();
                            this.model
                                .update(cx, |m, cx| m.open_details(Some(hash), None, cx));
                        }),
                    ),
            );
        }
        row.into_any_element()
    }
}

struct Tile {
    hash: String,
    name: String,
    folder: String,
    content: ContentHint,
    size: u64,
    finished: Option<u64>,
}

impl Render for SideView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let width = if window.viewport_size().width < px(NARROW) {
            264.
        } else {
            size::SIDE
        };
        let mode = self.model.read(cx).mode;
        if mode != Kind::Intake && self.ratio_open {
            self.ratio_open = false;
        }
        let body = match mode {
            Kind::Air => self.air(&p, cx),
            Kind::Intake => self.intake(&p, cx),
        };
        div()
            .w(px(width))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(body)
    }
}
