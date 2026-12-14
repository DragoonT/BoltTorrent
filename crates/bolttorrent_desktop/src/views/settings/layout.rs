//! Layout («Раскладка»): the title bar's tabs (their order, names, Air and Intake merged), which
//! panels show and where they dock, the table's columns, Tablo's tiles, and a reset to the
//! defaults. The values live in `crate::layout::Layout`; changes go through
//! `AppModel::set_layout`. Everything the window does by drag (move a tab, a column, a section,
//! a tile) is here too: the lines of every list drag by their grip, and arrows move them a step
//! for the keyboard and for those who never drag.

use gpui_kit::{
    Context, Div, DragMoveEvent, FontWeight, InteractiveElement as _, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::{Key, SettingsView, ui};
use crate::{
    api::{AppSettings, Kind},
    i18n::{L, Lang, lang},
    layout::{
        ClassicLayout, Column, InspectorDock, Layout, PaneDock, Panel, StatusItem, TabloLayout,
        Tile,
    },
    tabs::{TabId, Tabs},
    theme::{self, Palette},
    views::{dialogs::tip, drag, popout},
};

/// A line of one of the lists below, dragged by its grip: the list, and where the line stands.
#[derive(Clone, Copy)]
pub(super) struct RowMove(&'static str, usize);

/// Moves the item at `from` before (`after == false`) or after the one at `target`.
fn reorder<T>(v: &mut Vec<T>, from: usize, target: usize, after: bool) {
    if from == target || from >= v.len() || target >= v.len() {
        return;
    }
    let x = v.remove(from);
    let mut to = target + usize::from(after);
    if from < to {
        to -= 1;
    }
    v.insert(to.min(v.len()), x);
}

/// What a tab shows, as a quiet line beside its name.
fn tab_line(t: TabId) -> &'static str {
    match t {
        TabId::Air => L("What you seed", "Что вы раздаёте"),
        TabId::Intake => L("What you download", "Что вы скачиваете"),
        TabId::Stats => L("Days, records, badges", "Дни, рекорды, значки"),
        TabId::All => L(
            "Downloads and seeds in one list",
            "Загрузки и раздачи одним списком",
        ),
    }
}

/// The keys that open the `n` tabs of the bar, as many as there are.
fn tab_keys(n: usize) -> String {
    match (lang(), n) {
        (Lang::En, 1) => "Ctrl+1 opens it.".to_owned(),
        (Lang::Ru, 1) => "Ctrl+1 открывает её.".to_owned(),
        (Lang::En, 2) => "Ctrl+1 and 2 open them in this order.".to_owned(),
        (Lang::Ru, 2) => "Ctrl+1 и 2 открывают их в этом порядке.".to_owned(),
        (Lang::En, _) => "Ctrl+1, 2 and 3 open them in this order.".to_owned(),
        (Lang::Ru, _) => "Ctrl+1, 2 и 3 открывают их в этом порядке.".to_owned(),
    }
}

/// A 28 px square button with a Lucide icon and its hint; a disabled one is quiet.
fn mini(
    id: impl Into<SharedString>,
    icon: &'static str,
    hint: &'static str,
    enabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg, press_bg) = (p.raise_2, p.text, p.raise_3);
    div()
        .id(id.into())
        .flex_shrink_0()
        .size(px(28.))
        .rounded(theme::r(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(if enabled {
            p.text_2
        } else {
            p.text_3.opacity(0.5)
        })
        .when(enabled, |d| {
            d.cursor_pointer()
                .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                .active(move |s| s.bg(press_bg).text_color(hover_fg))
        })
        .child(theme::svg_icon_inherit(icon, 14.))
        .tooltip(tip(hint))
}

/// Which tab a tile belongs to, as a quiet line.
fn tile_tabs(t: Tile) -> &'static str {
    match (t.of(Kind::Intake), t.of(Kind::Air)) {
        (true, true) => L("Both tabs", "Обе вкладки"),
        (true, false) => L("Intake", "Приёмная"),
        _ => L("Air", "Эфир"),
    }
}

impl SettingsView {
    /// Changes the arrangement; it is saved a moment later.
    fn edit_arrangement(&self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Layout)) {
        self.model.update(cx, |m, cx| m.edit_layout(edit, cx));
    }

    /// A drag over line `i` of `list`: the marker goes to the half the pointer is in.
    fn row_drag_over(
        &mut self,
        list: &'static str,
        i: usize,
        ev: &DragMoveEvent<RowMove>,
        cx: &mut Context<Self>,
    ) {
        if ev.drag(cx).0 != list {
            return;
        }
        let (b, at) = (ev.bounds, ev.event.position);
        if !b.contains(&at) {
            // Off this line: its marker goes (else it stays on the last line passed when the
            // pointer leaves the list, and letting go there would move nothing).
            if matches!(self.row_drop, Some((l, k, _)) if l == list && k == i) {
                self.row_drop = None;
                cx.notify();
            }
            return;
        }
        let after = at.y > b.center().y;
        if self.row_drop != Some((list, i, after)) {
            self.row_drop = Some((list, i, after));
            cx.notify();
        }
    }

    /// The grip a line of `list` is dragged by; the ghost under the pointer carries `name`.
    fn grip(
        &self,
        list: &'static str,
        i: usize,
        name: SharedString,
        icon: Option<&'static str>,
        p: &Palette,
    ) -> Stateful<Div> {
        let hover = p.text;
        div()
            .id(SharedString::from(format!("{list}-grip-{i}")))
            .flex_shrink_0()
            .w(px(18.))
            .h(px(28.))
            .ml(px(-6.))
            .rounded(theme::r(5.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(p.text_3)
            .cursor_grab()
            .hover(move |s| s.text_color(hover))
            .child(theme::svg_icon_inherit("grip-vertical", 14.))
            .tooltip(tip(L("Drag to move", "Перетащите, чтобы переставить")))
            .on_drag(RowMove(list, i), move |_, at, _, cx| {
                drag::Ghost::new(name.clone(), Some(icon.unwrap_or("grip-vertical")), at, cx)
            })
    }

    /// Line `i` of `list` as a place to drop another line of it: the marker where that one
    /// would land, and `drop(layout, from, target, after)` when it is let go.
    fn droppable(
        &self,
        line: Div,
        list: &'static str,
        i: usize,
        p: &Palette,
        cx: &mut Context<Self>,
        drop: impl Fn(&mut Layout, usize, usize, bool) + 'static,
    ) -> Div {
        let marker = match self.row_drop {
            Some((l, at, after)) if l == list && at == i => {
                Some(drag::marker(false, p.k).map(|d| {
                    if after {
                        d.bottom(px(-1.))
                    } else {
                        d.top(px(-1.))
                    }
                }))
            }
            _ => None,
        };
        line.relative()
            .children(marker)
            .on_drag_move(
                cx.listener(move |this, ev: &DragMoveEvent<RowMove>, _, cx| {
                    this.row_drag_over(list, i, ev, cx)
                }),
            )
            .on_drop(cx.listener(move |this, m: &RowMove, _, cx| {
                if m.0 != list {
                    return;
                }
                if let Some((l, target, after)) = this.row_drop.take()
                    && l == list
                {
                    let from = m.1;
                    this.edit_arrangement(cx, |l| drop(l, from, target, after));
                }
                cx.notify();
            }))
    }

    /// One line of an ordered list: its grip, its name, a show/hide eye, and up and down.
    /// `drop(layout, from, target, after)` moves a line; the arrows use it too.
    #[allow(clippy::too_many_arguments)]
    fn order_item(
        &self,
        id: String,
        list: &'static str,
        i: usize,
        n: usize,
        name: &'static str,
        line: Option<SharedString>,
        shown: Option<bool>,
        p: &Palette,
        cx: &mut Context<Self>,
        toggle: impl Fn(&mut Layout) + 'static,
        drop: impl Fn(&mut Layout, usize, usize, bool) + Clone + 'static,
    ) -> Div {
        let (first, last) = (i == 0, i + 1 == n);
        let (step_up, step) = (drop.clone(), drop.clone());
        let item = ui::item(last, p)
            .when(shown == Some(false), |d| d.opacity(0.6))
            .child(self.grip(list, i, name.into(), None, p))
            .child(ui::item_text(name, line, false, p))
            .when_some(shown, |d, on| {
                d.child(
                    mini(
                        format!("{id}-eye"),
                        if on { "eye" } else { "eye-off" },
                        if on {
                            L("Shown: click to hide", "Видно: нажмите, чтобы скрыть")
                        } else {
                            L("Hidden: click to show", "Скрыто: нажмите, чтобы показать")
                        },
                        true,
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| toggle(l));
                    })),
                )
            })
            .child(
                mini(
                    format!("{id}-up"),
                    "arrow-up",
                    L("Move up", "Выше"),
                    !first,
                    p,
                )
                .when(!first, |d| {
                    d.on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| step_up(l, i, i - 1, false));
                    }))
                }),
            )
            .child(
                mini(
                    format!("{id}-down"),
                    "arrow-down",
                    L("Move down", "Ниже"),
                    !last,
                    p,
                )
                .when(!last, |d| {
                    d.on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| step(l, i, i + 1, true));
                    }))
                }),
            );
        self.droppable(item, list, i, p, cx, drop)
    }

    /// The title bar's tabs: a line each with its grip, a box for its name (empty: its own
    /// name), up and down; Statistics has an eye. Then Air and Intake merged, and a reset.
    fn tabs_part(
        &mut self,
        tabs: &Tabs,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        const LIST: &str = "lay-tabs";
        let shown = tabs.shown();
        let mut rows = shown.clone();
        if tabs.stats_hidden {
            rows.push(TabId::Stats);
        }
        let n_shown = shown.len();
        let drop = {
            let shown = shown.clone();
            move |l: &mut Layout, from: usize, target: usize, after: bool| {
                if let (Some(&a), Some(&b)) = (shown.get(from), shown.get(target)) {
                    l.tabs.move_to(a, b, after);
                }
            }
        };
        let mut list = ui::list(false, p);
        for (i, &t) in rows.iter().enumerate() {
            let hidden = i >= n_shown;
            let (first, last_shown) = (i == 0, i + 1 >= n_shown);
            let id = format!("lay-tab-{t:?}");
            let (name_box, _) = self.input(
                Key::TabName(t),
                Some(tabs.names.get(&t).cloned().unwrap_or_default()),
                t.default_name(),
                false,
                Some(190.),
                30.,
                p,
                window,
                cx,
            );
            let lead = if hidden {
                div().flex_shrink_0().w(px(18.)).ml(px(-6.))
            } else {
                div().child(self.grip(LIST, i, tabs.name(t).into(), Some(t.icon()), p))
            };
            let (up, down) = (drop.clone(), drop.clone());
            let mut row = ui::item(i + 1 == rows.len(), p)
                .child(lead)
                .child(
                    div()
                        .flex_shrink_0()
                        .when(hidden, |d| d.opacity(0.6))
                        .child(theme::svg_icon(t.icon(), 14., p.text_3)),
                )
                .child(name_box)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(theme::fs(12.))
                        .text_color(p.text_3)
                        .child(if hidden {
                            // The key after the shown tabs' opens a hidden Statistics.
                            let n = n_shown + 1;
                            match lang() {
                                Lang::En => format!("Hidden: Ctrl+{n} still opens it"),
                                Lang::Ru => format!("Скрыта: Ctrl+{n} по-прежнему открывает"),
                            }
                        } else {
                            tab_line(t).to_owned()
                        }),
                );
            if t == TabId::Stats {
                row = row.child(
                    mini(
                        format!("{id}-eye"),
                        if hidden { "eye-off" } else { "eye" },
                        if hidden {
                            L("Hidden: click to show", "Скрыта: нажмите, чтобы показать")
                        } else {
                            L("Shown: click to hide", "Видна: нажмите, чтобы скрыть")
                        },
                        true,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| {
                            m.edit_tabs(|t| t.stats_hidden = !t.stats_hidden, cx)
                        });
                    })),
                );
            }
            row = row
                .child(
                    mini(
                        format!("{id}-up"),
                        "arrow-up",
                        L("Move left", "Левее"),
                        !hidden && !first,
                        p,
                    )
                    .when(!hidden && !first, |d| {
                        d.on_click(cx.listener(move |this, _, _, cx| {
                            this.edit_arrangement(cx, |l| up(l, i, i - 1, false));
                        }))
                    }),
                )
                .child(
                    mini(
                        format!("{id}-down"),
                        "arrow-down",
                        L("Move right", "Правее"),
                        !hidden && !last_shown,
                        p,
                    )
                    .when(!hidden && !last_shown, |d| {
                        d.on_click(cx.listener(move |this, _, _, cx| {
                            this.edit_arrangement(cx, |l| down(l, i, i + 1, true));
                        }))
                    }),
                );
            list = list.child(if hidden {
                row
            } else {
                self.droppable(row, LIST, i, p, cx, drop.clone())
            });
        }

        let changed = *tabs != Tabs::default();
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Tabs", "Вкладки"), true, p))
            .child(
                ui::block(p)
                    .child(ui::title(L("Tabs of the title bar", "Вкладки в заголовке окна"), p))
                    .child(ui::block_small(
                        format!(
                            "{} {}",
                            L(
                                "Their order and names; an empty box keeps the tab's own name. In the window: drag a tab, double click it to rename it, right click it for the rest.",
                                "Порядок и названия; пустое поле оставляет вкладке её имя. В окне: перетащите вкладку, двойной щелчок переименовывает, правый щелчок — остальное.",
                            ),
                            tab_keys(n_shown)
                        ),
                        p.text_3,
                    ))
                    .child(list),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "lay-tabs-merge",
                    tabs.merged,
                    L(
                        "Air and Intake in one tab",
                        "Эфир и Приёмная в одной вкладке",
                    ),
                    Some(
                        L(
                            "One list: trouble first, then downloads, then what you seed. In Tablo the speed tile's switch picks which side the tiles show.",
                            "Один список: сначала ошибки, потом загрузки, потом раздачи. В Табло переключатель в плитке скорости выбирает, о какой стороне говорят плитки.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model
                        .update(cx, |m, cx| m.edit_tabs(|t| t.merged = !t.merged, cx));
                })),
                p,
            ))
            .when(changed, |d| {
                d.child(
                    ui::bar(false).child(
                        ui::tint_btn(
                            "lay-tabs-reset",
                            None,
                            L("Put the tabs back as they were", "Вернуть вкладки как были"),
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |m, cx| {
                                let before = m.tabs().clone();
                                m.edit_tabs(|t| *t = Tabs::default(), cx);
                                m.toast_undo(
                                    L("The tabs are as they were", "Вкладки вернулись к исходным"),
                                    move |m, cx| {
                                        let tabs = before.clone();
                                        m.edit_tabs(|t| *t = tabs, cx)
                                    },
                                    cx,
                                );
                            });
                        })),
                    ),
                )
            })
    }

    fn tablo_part(
        &self,
        t: &TabloLayout,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut dock = ui::seg(p);
        for (d, icon, label) in [
            (InspectorDock::Left, "panel-left", L("Left", "Слева")),
            (InspectorDock::Right, "panel-right", L("Right", "Справа")),
            (InspectorDock::Hidden, "eye-off", L("Hidden", "Скрыт")),
        ] {
            dock = dock.child(
                ui::seg_item_icon(format!("lay-insp-{d:?}"), icon, label, t.inspector == d, p)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| l.tablo.inspector = d);
                    })),
            );
        }
        let width_line: SharedString = match t.inspector_w {
            Some(w) => match crate::i18n::lang() {
                crate::i18n::Lang::En => format!("{w:.0} px, set by dragging its edge"),
                crate::i18n::Lang::Ru => format!("{w:.0} пкс — задана перетаскиванием края"),
            }
            .into(),
            // The widths of `layout::Tablo::inspector_width`.
            None => {
                let (wide, narrow) = (crate::layout::INSPECTOR_W, crate::layout::INSPECTOR_NARROW);
                match crate::i18n::lang() {
                    crate::i18n::Lang::En => format!(
                        "Follows the window: {wide:.0} px, {narrow:.0} in a narrow one. Drag its inner edge to change it."
                    ),
                    crate::i18n::Lang::Ru => format!(
                        "Следует за окном: {wide:.0} пкс, в узком — {narrow:.0}. Перетащите внутренний край, чтобы изменить."
                    ),
                }
                .into()
            }
        };

        let n = t.tiles.len();
        let mut tiles = ui::list(false, p);
        for (i, tile) in t.tiles.iter().copied().enumerate() {
            let shown = !t.hidden_tiles.contains(&tile);
            tiles = tiles.child(self.order_item(
                format!("lay-tile-{tile:?}"),
                "lay-tiles",
                i,
                n,
                tile.name(),
                Some(tile_tabs(tile).into()),
                Some(shown),
                p,
                cx,
                move |l| l.tablo.toggle_tile(tile),
                |l, from, to, after| reorder(&mut l.tablo.tiles, from, to, after),
            ));
        }

        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Tablo", "Табло"), false, p))
            .child(ui::toggle_row(
                ui::check_label(
                    "lay-hero",
                    t.hero,
                    L("Row of tiles", "Ряд плиток"),
                    Some(
                        L(
                            "The speed, the chart and the small tiles over the list. Ctrl+H makes it compact for a while.",
                            "Скорость, график и малые плитки над списком. Ctrl+H ненадолго делает его компактным.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_arrangement(cx, |l| l.tablo.hero = !l.tablo.hero);
                })),
                p,
            ))
            .child(
                ui::block(p)
                    .child(ui::title(L("Tiles", "Плитки"), p))
                    .child(ui::block_small(
                        L(
                            "Their order in the row. In the window: drag a tile by its title, right click it to hide it.",
                            "Порядок в ряду. В окне: перетащите плитку за заголовок, правый щелчок скрывает её.",
                        ),
                        p.text_3,
                    ))
                    .child(tiles),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Inspector", "Инспектор"),
                        Some((width_line, p.text_3)),
                        p,
                    ))
                    .child(dock),
            )
            .when(t.inspector_w.is_some(), |d| {
                d.child(
                    ui::bar(false).child(
                        ui::tint_btn(
                            "lay-insp-auto",
                            None,
                            L("Width by the window", "Ширина по окну"),
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.edit_arrangement(cx, |l| l.tablo.inspector_w = None);
                        })),
                    ),
                )
            })
    }

    fn classic_part(
        &self,
        c: &ClassicLayout,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut dock = ui::seg(p);
        for (d, icon, label) in [
            (PaneDock::Bottom, "panel-bottom", L("Below", "Снизу")),
            (PaneDock::Right, "panel-right", L("Right", "Справа")),
            (PaneDock::Hidden, "eye-off", L("Hidden", "Скрыта")),
        ] {
            dock = dock.child(
                ui::seg_item_icon(format!("lay-pane-{d:?}"), icon, label, c.pane == d, p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| l.classic.pane = d);
                        this.model.update(cx, |m, cx| m.fold_pane(false, cx));
                    }),
                ),
            );
        }

        // The sidebar's sections.
        let n = c.sections.len();
        let mut sections = ui::list(false, p);
        for (i, s) in c.sections.iter().copied().enumerate() {
            let folded = c.folded(s);
            let line: SharedString = if folded {
                L("Folded", "Свёрнут").into()
            } else {
                L("Open", "Развёрнут").into()
            };
            sections = sections.child(
                self.order_item(
                    format!("lay-sec-{s:?}"),
                    "lay-sections",
                    i,
                    n,
                    s.name(),
                    Some(line),
                    Some(!c.hidden_sections.contains(&s)),
                    p,
                    cx,
                    move |l| l.classic.toggle_section(s),
                    |l, from, to, after| reorder(&mut l.classic.sections, from, to, after),
                )
                .child(
                    mini(
                        format!("lay-sec-{s:?}-fold"),
                        if folded {
                            "chevron-right"
                        } else {
                            "chevron-down"
                        },
                        if folded {
                            L("Unfold", "Развернуть")
                        } else {
                            L("Fold", "Свернуть")
                        },
                        true,
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| l.classic.toggle_fold(s));
                    })),
                ),
            );
        }

        // The table's columns.
        let n = c.columns.len();
        let mut columns = ui::list(false, p);
        for (i, col) in c.columns.iter().copied().enumerate() {
            let line: Option<SharedString> = (col != Column::Name).then(|| {
                let w = c.width_of(col);
                let set = c.widths.contains_key(&col);
                match (crate::i18n::lang(), set) {
                    (crate::i18n::Lang::En, true) => format!("{w:.0} px, set by hand"),
                    (crate::i18n::Lang::En, false) => format!("{w:.0} px"),
                    (crate::i18n::Lang::Ru, true) => format!("{w:.0} пкс, задана вручную"),
                    (crate::i18n::Lang::Ru, false) => format!("{w:.0} пкс"),
                }
                .into()
            });
            let line = line.or_else(|| Some(L("Takes the rest", "Занимает остальное").into()));
            columns = columns.child(self.order_item(
                format!("lay-col-{col:?}"),
                "lay-columns",
                i,
                n,
                col.name(),
                line,
                (col != Column::Name).then(|| !c.hidden.contains(&col)),
                p,
                cx,
                move |l| l.classic.toggle_column(col),
                |l, from, to, after| reorder(&mut l.classic.columns, from, to, after),
            ));
        }

        // The status bar's parts, as chips.
        let mut chips = div().flex().flex_wrap().gap(px(6.)).mt(px(4.));
        for item in StatusItem::ALL {
            chips = chips.child(
                ui::chip(format!("lay-sb-{item:?}"), item.name(), c.shows(item), p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.edit_arrangement(cx, |l| l.classic.toggle_status(item));
                    }),
                ),
            );
        }

        let side_line: SharedString = match crate::i18n::lang() {
            crate::i18n::Lang::En => format!(
                "{:.0} px. Drag its right edge to change it; a double click there makes it 214 again.",
                c.side_w
            ),
            crate::i18n::Lang::Ru => format!(
                "{:.0} пкс. Перетащите правый край, чтобы изменить; двойной щелчок по нему вернёт 214.",
                c.side_w
            ),
        }
        .into();

        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Classic", "Классика"), false, p))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Details pane", "Панель подробностей"),
                        Some((
                            L(
                                "Under the table or beside it; its edge resizes it, Ctrl+J folds it.",
                                "Под таблицей или справа от неё; край меняет размер, Ctrl+J сворачивает.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(dock),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "lay-side",
                    c.side,
                    L("Sidebar", "Боковая панель"),
                    Some(side_line),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_arrangement(cx, |l| l.classic.side = !l.classic.side);
                })),
                p,
            ))
            .child(
                ui::block(p)
                    .child(ui::title(L("Sidebar sections", "Разделы боковой панели"), p))
                    .child(ui::block_small(
                        L(
                            "In the window: click a section's name to fold it, drag it to move it.",
                            "В окне: щелчок по названию раздела сворачивает его, перетаскивание переставляет.",
                        ),
                        p.text_3,
                    ))
                    .child(sections),
            )
            .child(
                ui::block(p)
                    .child(ui::title(L("Table columns", "Колонки таблицы"), p))
                    .child(ui::block_small(
                        L(
                            "In the window: drag a header to move its column, drag its edge to resize it (a double click fits it), right click the header for this list. A narrow window still lets the minor ones go.",
                            "В окне: перетащите заголовок, чтобы переставить колонку, его край — чтобы изменить ширину (двойной щелчок — по содержимому); правый щелчок по заголовкам — этот же список. Узкое окно по-прежнему убирает второстепенные.",
                        ),
                        p.text_3,
                    ))
                    .child(columns)
                    .child(ui::bar(false).child({
                        // Quiet, and nothing to press, while they are as out of the box.
                        let mut out_of_box = c.clone();
                        out_of_box.reset_columns();
                        let changed = out_of_box != *c;
                        let b = ui::tint_btn_if(
                            "lay-cols-reset",
                            None,
                            L("Reset the columns", "Сбросить колонки"),
                            changed,
                            p,
                        );
                        if changed {
                            b.on_click(cx.listener(|this, _, _, cx| {
                                this.edit_arrangement(cx, |l| l.classic.reset_columns());
                            }))
                        } else {
                            b
                        }
                    })),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "lay-labels",
                    c.labels,
                    L("Labels on the toolbar", "Подписи на кнопках панели инструментов"),
                    Some(
                        L(
                            "Off: the buttons keep only their icons; the hints still say what they do.",
                            "Выкл.: у кнопок остаются только значки, подсказки по-прежнему объясняют.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_arrangement(cx, |l| l.classic.labels = !l.classic.labels);
                })),
                p,
            ))
            .child(ui::toggle_row(
                ui::check_label(
                    "lay-menu",
                    c.menu_bar,
                    L("Menu bar", "Строка меню"),
                    Some(
                        L(
                            "Off: Alt shows it for a while, as in other Windows programs.",
                            "Выкл.: Alt ненадолго показывает её, как в других программах Windows.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_arrangement(cx, |l| l.classic.menu_bar = !l.classic.menu_bar);
                })),
                p,
            ))
            .child(
                ui::block(p)
                    .child(ui::title(L("Status bar", "Строка состояния"), p))
                    .child(ui::block_small(
                        L(
                            "The parts it shows; a right click on the bar offers the same.",
                            "Что в ней видно; правый щелчок по строке предлагает то же.",
                        ),
                        p.text_3,
                    ))
                    .child(chips),
            )
    }

    pub(super) fn layout(
        &mut self,
        _app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // A drag let go outside the lists leaves no marker behind.
        if !cx.has_active_drag() {
            self.row_drop = None;
        }
        let l = self.model.read(cx).prefs.layout.clone();
        // Anything but the windows' places differs from out of the box (those stay).
        let changed = l != l.reset();
        let mut windows = div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Windows", "Окна"), false, p));
        for (panel, id, name, line) in [
            (
                Panel::Stats,
                "lay-win-stats",
                L(
                    "Statistics in a window of their own",
                    "Статистика в отдельном окне",
                ),
                L(
                    "Its place and size are remembered; it opens again with BoltTorrent.",
                    "Место и размер запоминаются; окно откроется снова вместе с BoltTorrent.",
                ),
            ),
            (
                Panel::Details,
                "lay-win-details",
                L(
                    "Details in a window of their own",
                    "Подробности в отдельном окне",
                ),
                L(
                    "The selected torrent's tabs, in either look. Its place and size are remembered.",
                    "Вкладки выбранной раздачи, в любом виде окна. Место и размер запоминаются.",
                ),
            ),
        ] {
            windows = windows.child(ui::toggle_row(
                ui::check_label(
                    id,
                    popout::is_open(cx, panel),
                    name,
                    Some(line.into()),
                    p,
                    window,
                    cx,
                )
                .on_click(move |_, _, cx| cx.defer(move |cx| popout::toggle(cx, panel))),
                p,
            ));
        }
        div()
            .flex()
            .flex_col()
            .child(self.tabs_part(&l.tabs, p, window, cx))
            .child(self.tablo_part(&l.tablo, p, window, cx))
            .child(self.classic_part(&l.classic, p, window, cx))
            .child(windows)
            .child(ui::sub(L("Everything", "Всё сразу"), false, p))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Reset the layout", "Сбросить раскладку"),
                        Some((
                            L(
                                "Tabs, panels, docks, columns, sections and tiles as they were out of the box.",
                                "Вкладки, панели, их места, колонки, разделы и плитки — как было сразу после установки.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(
                        div()
                            .id("lay-reset")
                            .flex_shrink_0()
                            .h(px(30.))
                            .px(px(12.))
                            .rounded(theme::r(7.))
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .border_1()
                            .border_color(p.line_2)
                            .text_size(theme::fs(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if changed { p.text } else { p.text_3 })
                            .when(changed, |d| {
                                let (hover, press) = (p.raise_2, p.raise_3);
                                d.cursor_pointer()
                                    .hover(move |s| s.bg(hover))
                                    .active(move |s| s.bg(press))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.model.update(cx, |m, cx| {
                                            m.reset_layout(cx);
                                            m.fold_pane(false, cx);
                                        });
                                    }))
                            })
                            .child(theme::svg_icon_inherit("rotate-ccw", 14.))
                            .child(L("Reset", "Сбросить")),
                    ),
            )
    }
}
