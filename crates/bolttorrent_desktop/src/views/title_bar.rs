//! The title bar (components/TitleBar.tsx): the window has no OS frame, so this 48 px bar is its
//! caption. The mark and name, the screen switch, the network pill, Settings and the window
//! buttons. Empty parts of the bar drag the window; the window buttons are Windows' own caption
//! buttons (snap layouts included) through GPUI's window control areas.

use std::{cell::Cell, rc::Rc};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, Context, DismissEvent, DragMoveEvent,
    Entity, Focusable as _, FontWeight, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, Pixels, Point, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, WindowControlArea,
    anchored, canvas, deferred, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{IntakeLink, Kind, Link, SpeedMode, ThemePref},
    app::CloseTop,
    i18n::{L, Lang, lang},
    model::{AppModel, SettingsSection},
    motion,
    tabs::TabId,
    theme::{self, Palette, glyph, size},
    views::{
        drag,
        tablo::anim::{self, hit_area, pressed},
    },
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
    /// The tab being renamed in place, its field and the field's events.
    rename: Option<(TabId, Entity<InputState>, Subscription)>,
    /// A tab's menu at the pointer, and the one on its way out.
    menu: Option<(Entity<PopupMenu>, Point<Pixels>, Subscription)>,
    menu_gone: Option<(Entity<PopupMenu>, Point<Pixels>)>,
    /// Where a dragged tab would land: beside which tab, after it or before.
    tab_drop: Option<(TabId, bool)>,
}

/// A tab being dragged to another place.
#[derive(Clone)]
struct TabMove(TabId);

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
            rename: None,
            menu: None,
            menu_gone: None,
            tab_drop: None,
        }
    }

    // ---- the tabs: rename in place, the menu, moves ------------------------------------------

    /// A field over the tab's name: Enter or a click elsewhere keeps it, Esc drops it.
    fn start_rename(&mut self, t: TabId, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.model.read(cx).tab_name(t);
        let st = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let sub = cx.subscribe_in(&st, window, |this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                this.finish_rename(true, cx);
            }
        });
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        self.rename = Some((t, st, sub));
        cx.notify();
    }

    fn finish_rename(&mut self, keep: bool, cx: &mut Context<Self>) {
        let Some((t, st, _)) = self.rename.take() else {
            return;
        };
        if keep {
            let name = st.read(cx).value().to_string();
            self.model
                .update(cx, |m, cx| m.edit_tabs(|tabs| tabs.set_name(t, &name), cx));
        }
        cx.notify();
    }

    /// The tab's menu: rename, move, merge or split the lists, hide Statistics.
    fn tab_menu(
        &mut self,
        t: TabId,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.clone();
        let view = cx.entity().downgrade();
        let tabs = self.model.read(cx).tabs().clone();
        let shown = tabs.shown();
        let i = shown.iter().position(|x| *x == t).unwrap_or(0);
        let (air, intake) = (tabs.name(TabId::Air), tabs.name(TabId::Intake));
        let menu = PopupMenu::build(window, cx, move |menu, _, _| {
            let edit = |f: fn(&mut crate::tabs::Tabs, TabId)| {
                let model = model.clone();
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    model.update(cx, |m, cx| m.edit_tabs(|tabs| f(tabs, t), cx))
                }
            };
            let rename = {
                let view = view.clone();
                move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    // After the menu has gone and given the focus back.
                    let view = view.clone();
                    window.defer(cx, move |window, cx| {
                        let _ = view.update(cx, |this, cx| this.start_rename(t, window, cx));
                    });
                }
            };
            let mut menu = menu
                .label(tabs.name(t))
                .item(PopupMenuItem::new(L("Rename…", "Переименовать…")).on_click(rename))
                .item(
                    PopupMenuItem::new(L("Move left", "Сдвинуть влево"))
                        .disabled(i == 0)
                        .on_click(edit(|tabs, t| tabs.step(t, true))),
                )
                .item(
                    PopupMenuItem::new(L("Move right", "Сдвинуть вправо"))
                        .disabled(i + 1 >= shown.len())
                        .on_click(edit(|tabs, t| tabs.step(t, false))),
                )
                .separator();
            if t != TabId::Stats {
                let label = if tabs.merged {
                    match lang() {
                        Lang::En => format!("Split into «{air}» and «{intake}»"),
                        Lang::Ru => format!("Разделить на «{air}» и «{intake}»"),
                    }
                } else {
                    match lang() {
                        Lang::En => format!("Merge «{air}» and «{intake}» into one tab"),
                        Lang::Ru => format!("Объединить «{air}» и «{intake}» в одну вкладку"),
                    }
                };
                menu = menu.item(
                    PopupMenuItem::new(label).on_click(edit(|tabs, _| tabs.merged = !tabs.merged)),
                );
            }
            if t == TabId::Stats {
                menu = menu.item(
                    PopupMenuItem::new(L("Hide this tab", "Скрыть вкладку"))
                        .on_click(edit(|tabs, _| tabs.stats_hidden = true)),
                );
            } else if tabs.stats_hidden {
                let label = match lang() {
                    Lang::En => format!("Show «{}»", tabs.name(TabId::Stats)),
                    Lang::Ru => format!("Показать «{}»", tabs.name(TabId::Stats)),
                };
                menu = menu.item(
                    PopupMenuItem::new(label).on_click(edit(|tabs, _| tabs.stats_hidden = false)),
                );
            }
            if tabs.renamed(t) {
                let label = match lang() {
                    Lang::En => format!("Back to «{}»", t.default_name()),
                    Lang::Ru => format!("Вернуть название «{}»", t.default_name()),
                };
                menu = menu
                    .item(PopupMenuItem::new(label).on_click(edit(|tabs, t| tabs.set_name(t, ""))));
            }
            let open = model.clone();
            menu.separator()
                .item(
                    PopupMenuItem::new(L("Tab settings…", "Настроить вкладки…")).on_click(
                        move |_, _, cx| {
                            open.update(cx, |m, cx| {
                                m.open_settings(true, Some(SettingsSection::Layout), cx)
                            })
                        },
                    ),
                )
                .min_w(px(240.))
        });
        let sub = cx.subscribe_in(&menu, window, |this, _, _: &DismissEvent, _, cx| {
            // It leaves as it was drawn; the subscription goes with it.
            this.menu_gone = this.menu.take().map(|(menu, at, _)| (menu, at));
            cx.notify();
        });
        let fh = menu.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        self.menu_gone = None;
        self.menu = Some((menu, at, sub));
        cx.notify();
    }

    fn tab_drag_over(&mut self, t: TabId, ev: &DragMoveEvent<TabMove>, cx: &mut Context<Self>) {
        let b = ev.bounds;
        let at = ev.event.position;
        if !b.contains(&at) {
            return;
        }
        let after = at.x > b.center().x;
        if self.tab_drop != Some((t, after)) {
            self.tab_drop = Some((t, after));
            cx.notify();
        }
    }

    fn drop_tab(&mut self, moved: TabId, cx: &mut Context<Self>) {
        if let Some((target, after)) = self.tab_drop.take()
            && target != moved
        {
            self.model.update(cx, |m, cx| {
                m.edit_tabs(|tabs| tabs.move_to(moved, target, after), cx)
            });
        }
        cx.notify();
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
        let _prof = crate::prof::probe("title_bar");
        let p = theme::colors(cx);
        let m = self.model.read(cx);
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

        // The screen switch: the tabs in the user's order and names; the highlight under the
        // open one slides to the one clicked (and moves at once for a key), the labels' colours
        // follow it. A hidden Statistics, open, lights none.
        if !cx.has_active_drag() {
            self.tab_drop = None;
        }
        let tabs = m.tabs().clone();
        let shown = tabs.shown();
        let active = shown.iter().position(|t| *t == m.active_tab());
        let still = self.shown_tab != active && !std::mem::take(&mut self.slide);
        self.shown_tab = active;
        let switch_at = self.switch_at.get();
        let tab_at = active.map(|i| self.tabs_at[i].get());
        // Until the tabs have been laid out once the highlight sits in its tab; then it is
        // simply there, with no slide in from nowhere.
        let placed = switch_at.size.width > px(0.) && tab_at.is_some_and(|b| b.size.width > px(0.));
        let hold = still || !placed || !self.placed;
        self.placed |= placed;
        let tab_at = tab_at.unwrap_or_default();
        let pill_x = anim::travel(
            window,
            cx,
            "tb-pill-x",
            (tab_at.left() - switch_at.left()).as_f32(),
            hold,
        );
        let pill_w = anim::travel(window, cx, "tb-pill-w", tab_at.size.width.as_f32(), hold);
        let lit: Vec<f32> = (0..shown.len())
            .map(|i| {
                motion::tween_unless(
                    window,
                    cx,
                    SharedString::from(format!("tb-tab-lit-{i}")),
                    if Some(i) == active { 1. } else { 0. },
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
        let renaming = self.rename.as_ref().map(|(t, st, _)| (*t, st.clone()));
        let menu_open = self.menu.is_some();
        let drop_at = self.tab_drop;

        let mut tab_buttons: Vec<AnyElement> = Vec::new();
        for (slot, &t) in shown.iter().enumerate().take(3) {
            let on = Some(slot) == active;
            let name = tabs.name(t);
            let count = match t {
                TabId::Air => busy[0],
                TabId::Intake => busy[1],
                TabId::All => busy[0] + busy[1],
                TabId::Stats => 0,
            };
            let what = match t {
                TabId::Air => L("Seed your own files", "Раздача своих файлов"),
                TabId::Intake => L("Downloads", "Загрузки"),
                TabId::Stats => L("Statistics", "Статистика"),
                TabId::All => L("Seeds and downloads together", "Раздачи и загрузки вместе"),
            };
            let hint = match lang() {
                Lang::En => format!(
                    "{what} (Ctrl+{}) · double-click to rename, right-click for more",
                    slot + 1
                ),
                Lang::Ru => format!(
                    "{what} (Ctrl+{}) · двойной щелчок — переименовать, правый — ещё",
                    slot + 1
                ),
            };
            // The label lights up as the highlight arrives under it (same weight, only colour).
            let color = theme::mix(p.text, p.text_2, lit[slot]);
            let (hover, press) = (p.text, p.raise_2);
            let icon = if t == TabId::Stats {
                theme::svg_icon_inherit(t.icon(), 13.).into_any_element()
            } else {
                theme::svg_icon(
                    t.icon(),
                    13.,
                    if count > 0 {
                        theme::mix(p.k, color, lit[slot])
                    } else {
                        color
                    },
                )
                .into_any_element()
            };
            let label: AnyElement = match &renaming {
                Some((rt, st)) if *rt == t => div()
                    .w(px(150.))
                    .text_size(theme::fs(13.))
                    .child(
                        Input::new(st)
                            .appearance(false)
                            .bordered(false)
                            .h(px(22.))
                            .px_0()
                            .text_size(theme::fs(13.)),
                    )
                    .into_any_element(),
                _ => div()
                    .max_w(px(180.))
                    .truncate()
                    .child(name.clone())
                    .into_any_element(),
            };
            let marker = match drop_at {
                Some((target, after)) if target == t => Some(drag::marker(true, p.k).map(|d| {
                    if after {
                        d.right(px(-2.))
                    } else {
                        d.left(px(-2.))
                    }
                })),
                _ => None,
            };
            let ghost_name = name.clone();
            let icon_name = t.icon();
            tab_buttons.push(
                div()
                    .id(SharedString::from(format!("tab-{t:?}")))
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
                    .children(marker)
                    .when(!menu_open && renaming.is_none(), |d| d.tooltip(tip(hint)))
                    .on_drag(TabMove(t), move |_, at, _, cx| {
                        drag::Ghost::new(ghost_name.clone(), Some(icon_name), at, cx)
                    })
                    .on_drag_move(
                        cx.listener(move |this, ev: &DragMoveEvent<TabMove>, _, cx| {
                            this.tab_drag_over(t, ev, cx)
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                            this.tab_menu(t, ev.position, window, cx);
                            window.prevent_default();
                        }),
                    )
                    .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                        if this.rename.as_ref().is_some_and(|(rt, _, _)| *rt == t) {
                            return;
                        }
                        if ev.click_count() >= 2 {
                            this.start_rename(t, window, cx);
                            return;
                        }
                        if !on {
                            this.slide = true;
                        }
                        this.model.update(cx, |m, cx| m.open_tab(t, cx));
                    }))
                    .into_any_element(),
            );
        }

        // The highlight is its own box under the labels, so it can travel between them.
        let highlight = (placed && active.is_some()).then(|| {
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
            .children(tab_buttons)
            .on_drop(cx.listener(|this, m: &TabMove, _, cx| this.drop_tab(m.0, cx)));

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

        // A tab's menu drops in at the pointer and leaves the same way.
        let menu_v = anim::pop(window, cx, "tb-tab-menu", self.menu.is_some());
        if menu_v.is_none() {
            self.menu_gone = None;
        }
        let live = self
            .menu
            .as_ref()
            .map(|(menu, at, _)| (menu.clone(), *at, true));
        let gone = self.menu_gone.clone().map(|(menu, at)| (menu, at, false));
        let menu_el = menu_v.zip(live.or(gone)).map(|(v, (menu, at, live))| {
            let card = div().relative().child(menu).when(!live, |d| {
                d.child(
                    div()
                        .id("tb-menu-gone")
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .occlude(),
                )
            });
            deferred(
                anchored()
                    .position(at)
                    .snap_to_window_with_margin(px(8.))
                    .child(anim::popped(card, v, false)),
            )
            .with_priority(2)
        });

        // Cached by the window (`app.rs`), the bar is laid out on its own in the box it was
        // given: it fills that box, rather than taking the width of its content.
        div()
            .size_full()
            .id("title-bar")
            .on_action(cx.listener(|this, _: &CloseTop, _, cx| {
                if this.rename.is_some() {
                    this.finish_rename(false, cx);
                } else if let Some((menu, _, _)) = &this.menu {
                    let menu = menu.clone();
                    menu.update(cx, |_, cx| cx.emit(DismissEvent));
                } else {
                    cx.propagate();
                }
            }))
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
            .children(menu_el)
    }
}
