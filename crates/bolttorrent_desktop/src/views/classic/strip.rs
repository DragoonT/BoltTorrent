//! The tab strip of the details pane (`.t-tabs`, 38 px): General, Trackers, Peers, Files,
//! Speed and Options, with their counts; the selected torrent's name on the right, the button
//! that docks the pane under the table or beside it, and the one that folds it. Beside the
//! table the strip is narrow: the tabs other than the open one keep only their icons. The
//! pane's body is the docked details view.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, prelude::FluentBuilder as _,
    px,
};

use crate::{i18n::L, layout::PaneDock, model::PaneTab, theme};

use super::{
    ClassicView, Frame, STRIP_H,
    ui::{self, tip, tok},
};

/// Where the selected torrent's name is drawn (`ClassicView::probes`).
const NAME_PROBE: &str = "strip-name";
/// The fewest letters of the name worth showing, before its ellipsis.
const NAME_MIN_CHARS: usize = 4;

/// A pane tab's Lucide icon and name (also the tabs of the details' own window).
pub fn tab_look(t: PaneTab) -> (&'static str, &'static str) {
    match t {
        PaneTab::General => ("info", L("General", "Общее")),
        PaneTab::Trackers => ("globe", L("Trackers", "Трекеры")),
        PaneTab::Peers => ("users", L("Peers", "Пиры")),
        PaneTab::Files => ("folder", L("Files", "Файлы")),
        PaneTab::Speed => ("activity", L("Speed", "Скорость")),
        PaneTab::Options => ("sliders-horizontal", L("Options", "Параметры")),
        PaneTab::Journal => ("scroll-text", L("Journal", "Журнал")),
        PaneTab::Sources => ("link", L("HTTP sources", "HTTP-источники")),
    }
}

impl ClassicView {
    pub(super) fn render_strip(
        &self,
        f: &Frame,
        right: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::colors(cx);
        let tk = tok(&p);
        let m = self.model.read(cx);
        let (open, folded) = (m.pane_tab, m.pane_folded);
        let t = f
            .selected
            .as_deref()
            .and_then(|h| f.all.iter().find(|t| t.info_hash == h));
        let files = t.and_then(|t| self.details.read(cx).pane_files_count(&t.info_hash));
        let narrow = window.viewport_size().width.as_f32() < 1100.;

        let mut strip = div()
            .id("cl-strip")
            .flex_shrink_0()
            .h(px(STRIP_H))
            .flex()
            .items_center()
            .gap(px(2.))
            .px(px(10.))
            .border_b_1()
            .border_color(if folded {
                gpui_kit::transparent_black()
            } else {
                p.line
            });
        for tab in PaneTab::ALL {
            let on = !folded && open == tab;
            let (icon, name) = tab_look(tab);
            let count = t.and_then(|t| match tab {
                PaneTab::Trackers => Some(t.trackers.len()),
                PaneTab::Peers => Some(t.peers_connected as usize),
                PaneTab::Files => files,
                PaneTab::Sources if t.web_seeds > 0 => Some(t.web_seeds as usize),
                _ => None,
            });
            let (hover_bg, press_bg) = (p.raise_2, p.raise_3);
            let hover_fg = p.text;
            // Beside the table only the open tab says its name.
            let icon_only = right && !on;
            // The open tab is told by its frame and colour; every tab keeps one weight, so
            // switching moves no names.
            strip = strip.child(
                div()
                    .id(SharedString::from(format!("cl-tab-{tab:?}")))
                    .flex_shrink_0()
                    .h(px(28.))
                    .px(px(if icon_only { 7. } else { 11. }))
                    .rounded(theme::r(7.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .text_color(if on { p.text } else { p.text_2 })
                    .when(on, |d| d.bg(tk.card2).border_1().border_color(p.line_2))
                    .when(!on, |d| {
                        d.border_1()
                            .border_color(gpui_kit::transparent_black())
                            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                            .active(move |s| s.bg(press_bg).text_color(hover_fg))
                    })
                    .when(!narrow || on || icon_only, |d| {
                        d.child(theme::svg_icon_inherit(icon, 14.))
                    })
                    .when(!icon_only, |d| d.child(name))
                    .when(icon_only, |d| d.tooltip(tip(name)))
                    .when_some(count.filter(|n| *n > 0 && !icon_only), |d, n| {
                        d.child(
                            div()
                                .text_size(theme::fs(11.))
                                .text_color(p.text_3)
                                .child(n.to_string()),
                        )
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| {
                            if m.pane_tab == tab && !m.pane_folded {
                                return;
                            }
                            m.set_pane_tab(tab, cx)
                        });
                    })),
            );
        }
        let small = |id: &'static str, icon: &'static str, hint: &'static str| {
            let (hover, press, ink) = (p.raise_2, p.raise_3, p.text);
            div()
                .id(id)
                .flex_shrink_0()
                .size(px(26.))
                .rounded(theme::r(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.text_3)
                .cursor_pointer()
                .hover(move |s| s.bg(hover).text_color(ink))
                .active(move |s| s.bg(press).text_color(ink))
                .child(theme::svg_icon_inherit(icon, 14.))
                .tooltip(tip(hint))
        };
        let (dock_icon, dock_hint, dock_to) = if right {
            (
                "panel-bottom",
                L(
                    "Dock under the table (Ctrl+Shift+J)",
                    "Поставить под таблицу (Ctrl+Shift+J)",
                ),
                PaneDock::Bottom,
            )
        } else {
            (
                "panel-right",
                L(
                    "Dock beside the table (Ctrl+Shift+J)",
                    "Поставить справа от таблицы (Ctrl+Shift+J)",
                ),
                PaneDock::Right,
            )
        };
        let fold_icon = match (right, folded) {
            (true, _) => "panel-right-close",
            (false, true) => "chevron-up",
            (false, false) => "chevron-down",
        };
        // The name takes the room the tabs leave. Too little for a few letters and an ellipsis,
        // it goes rather than shrink to a stray «…»; the room is measured as it is drawn, and a
        // change of verdict draws the strip once more.
        let name = t.filter(|_| !right).map(|t| t.name.clone());
        let need = name.as_deref().map(|n| {
            let head: String = n.chars().take(NAME_MIN_CHARS).collect();
            let head = if n.chars().count() > NAME_MIN_CHARS {
                format!("{head}…")
            } else {
                head
            };
            ui::text_w(window, &head, theme::fs(11.5).as_f32())
        });
        let fits = move |room: f32| need.is_some_and(|w| room >= w);
        let room = self
            .probes
            .borrow()
            .get(NAME_PROBE)
            .map(|b| b.size.width.as_f32());
        let show = room.is_some_and(fits);
        let probes = self.probes.clone();
        let view = cx.entity_id();
        let measure = canvas(
            move |bounds, window, _| {
                probes.borrow_mut().insert(NAME_PROBE, bounds);
                if fits(bounds.size.width.as_f32()) != show {
                    window.on_next_frame(move |_, cx| cx.notify(view));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        strip
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .ml(px(12.))
                    .flex()
                    .justify_end()
                    .text_size(theme::fs(11.5))
                    .text_color(p.text_3)
                    .child(measure)
                    .when_some(name.filter(|_| show), |d, name| {
                        d.child(
                            div()
                                .id("cl-strip-name")
                                .min_w_0()
                                .truncate()
                                .child(name.clone())
                                .tooltip(tip(name)),
                        )
                    }),
            )
            .child(
                small("cl-dock", dock_icon, dock_hint)
                    .ml(px(6.))
                    .on_click(cx.listener(move |this, _, _, cx| this.dock_pane(dock_to, cx))),
            )
            .child(crate::views::popout::button(
                "cl-pane-out",
                crate::layout::Panel::Details,
                &p,
            ))
            .child(
                small(
                    "cl-fold",
                    fold_icon,
                    if folded {
                        L("Show the details (Ctrl+J)", "Показать подробности (Ctrl+J)")
                    } else {
                        L("Hide the details (Ctrl+J)", "Скрыть подробности (Ctrl+J)")
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.fold_pane(!folded, cx));
                })),
            )
            .into_any_element()
    }
}
