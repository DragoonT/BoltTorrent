//! Layout («Раскладка»): which panels show and where they dock, the table's columns, Tablo's
//! tiles, and a reset to the defaults. The values live in `crate::layout::Layout`; changes go
//! through `AppModel::set_layout`. Everything the panels do by drag (move a column, a section,
//! a tile) is here too as buttons, for the keyboard and for those who never drag.

use gpui_kit::{
    Context, Div, FontWeight, InteractiveElement as _, ParentElement as _, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use super::{SettingsView, ui};
use crate::{
    api::{AppSettings, Kind},
    i18n::L,
    layout::{
        ClassicLayout, Column, InspectorDock, Layout, PaneDock, Panel, StatusItem, TabloLayout,
        Tile,
    },
    theme::{self, Palette},
    views::{dialogs::tip, popout},
};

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

    /// One line of an ordered list: its name, a show/hide eye, and up and down.
    #[allow(clippy::too_many_arguments)]
    fn order_item(
        &self,
        id: String,
        name: &'static str,
        line: Option<SharedString>,
        shown: Option<bool>,
        first: bool,
        last: bool,
        p: &Palette,
        cx: &mut Context<Self>,
        toggle: impl Fn(&mut Layout) + 'static,
        step: impl Fn(&mut Layout, bool) + Clone + 'static,
    ) -> Div {
        let step_up = step.clone();
        ui::item(last, p)
            .when(shown == Some(false), |d| d.opacity(0.6))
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
                        let step = step_up.clone();
                        this.edit_arrangement(cx, move |l| step(l, true));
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
                        let step = step.clone();
                        this.edit_arrangement(cx, move |l| step(l, false));
                    }))
                }),
            )
    }

    fn tablo_part(&self, t: &TabloLayout, p: &Palette, cx: &mut Context<Self>) -> Div {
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
            None => L(
                "Follows the window: 300 px, 264 in a narrow one. Drag its inner edge to change it.",
                "Следует за окном: 300 пкс, в узком — 264. Перетащите внутренний край, чтобы изменить.",
            )
            .into(),
        };

        let n = t.tiles.len();
        let mut tiles = ui::list(false, p);
        for (i, tile) in t.tiles.iter().copied().enumerate() {
            let shown = !t.hidden_tiles.contains(&tile);
            tiles = tiles.child(self.order_item(
                format!("lay-tile-{tile:?}"),
                tile.name(),
                Some(tile_tabs(tile).into()),
                Some(shown),
                i == 0,
                i + 1 == n,
                p,
                cx,
                move |l| l.tablo.toggle_tile(tile),
                move |l, up| {
                    let tiles = &mut l.tablo.tiles;
                    if let Some(i) = tiles.iter().position(|x| *x == tile) {
                        let j = if up { i.checked_sub(1) } else { Some(i + 1) };
                        if let Some(j) = j.filter(|j| *j < tiles.len()) {
                            tiles.swap(i, j);
                        }
                    }
                },
            ));
        }

        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Tablo", "Табло"), true, p))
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

    fn classic_part(&self, c: &ClassicLayout, p: &Palette, cx: &mut Context<Self>) -> Div {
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
                    s.name(),
                    Some(line),
                    Some(!c.hidden_sections.contains(&s)),
                    i == 0,
                    i + 1 == n,
                    p,
                    cx,
                    move |l| l.classic.toggle_section(s),
                    move |l, up| l.classic.step_section(s, up),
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
                col.name(),
                line,
                (col != Column::Name).then(|| !c.hidden.contains(&col)),
                i == 0,
                i + 1 == n,
                p,
                cx,
                move |l| l.classic.toggle_column(col),
                move |l, up| {
                    let cols = &mut l.classic.columns;
                    if let Some(i) = cols.iter().position(|x| *x == col) {
                        let j = if up { i.checked_sub(1) } else { Some(i + 1) };
                        if let Some(j) = j.filter(|j| *j < cols.len()) {
                            cols.swap(i, j);
                        }
                    }
                },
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
                    .child(
                        ui::bar(false).child(
                            ui::tint_btn(
                                "lay-cols-reset",
                                None,
                                L("Reset the columns", "Сбросить колонки"),
                                p,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.edit_arrangement(cx, |l| l.classic.reset_columns());
                            })),
                        ),
                    ),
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
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let l = self.model.read(cx).prefs.layout.clone();
        let changed = l.reset() != Layout::default();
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
                ui::check_label(id, popout::is_open(cx, panel), name, Some(line.into()), p)
                    .on_click(move |_, _, cx| cx.defer(move |cx| popout::toggle(cx, panel))),
                p,
            ));
        }
        div()
            .flex()
            .flex_col()
            .child(self.tablo_part(&l.tablo, p, cx))
            .child(self.classic_part(&l.classic, p, cx))
            .child(windows)
            .child(ui::sub(L("Everything", "Всё сразу"), false, p))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Reset the layout", "Сбросить раскладку"),
                        Some((
                            L(
                                "Panels, docks, columns, sections and tiles as they were out of the box.",
                                "Панели, их места, колонки, разделы и плитки — как было сразу после установки.",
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
                                        this.edit_arrangement(cx, |l| *l = l.reset());
                                        this.model.update(cx, |m, cx| m.fold_pane(false, cx));
                                    }))
                            })
                            .child(theme::svg_icon_inherit("rotate-ccw", 14.))
                            .child(L("Reset", "Сбросить")),
                    ),
            )
    }
}
