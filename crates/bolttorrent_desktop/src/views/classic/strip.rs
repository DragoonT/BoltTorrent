//! The tab strip of the details pane (`.t-tabs`, 38 px): General, Trackers, Peers, Files,
//! Speed and Options, with their counts; the selected torrent's name on the right and the
//! button that folds the pane to this strip. The pane's body is the docked details view.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{i18n::L, model::PaneTab, theme};

use super::{
    ClassicView, Frame, STRIP_H,
    ui::{tip, tok},
};

fn tab_look(t: PaneTab) -> (&'static str, &'static str) {
    match t {
        PaneTab::General => ("info", L("General", "Общее")),
        PaneTab::Trackers => ("globe", L("Trackers", "Трекеры")),
        PaneTab::Peers => ("users", L("Peers", "Пиры")),
        PaneTab::Files => ("folder", L("Files", "Файлы")),
        PaneTab::Speed => ("activity", L("Speed", "Скорость")),
        PaneTab::Options => ("sliders-horizontal", L("Options", "Параметры")),
    }
}

impl ClassicView {
    pub(super) fn render_strip(
        &self,
        f: &Frame,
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
                _ => None,
            });
            let hover_bg = p.raise_2;
            let hover_fg = p.text;
            strip = strip.child(
                div()
                    .id(SharedString::from(format!("cl-tab-{tab:?}")))
                    .flex_shrink_0()
                    .h(px(28.))
                    .px(px(11.))
                    .rounded(px(7.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .text_color(if on { p.text } else { p.text_2 })
                    .when(on, |d| {
                        d.bg(tk.card2)
                            .border_1()
                            .border_color(p.line_2)
                            .font_weight(FontWeight::MEDIUM)
                    })
                    .when(!on, |d| {
                        d.border_1()
                            .border_color(gpui_kit::transparent_black())
                            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    })
                    .active(|s| s.opacity(0.82))
                    .when(!narrow || on, |d| {
                        d.child(theme::svg_icon_inherit(icon, 14.))
                    })
                    .child(name)
                    .when_some(count.filter(|n| *n > 0), |d, n| {
                        d.child(
                            div()
                                .text_size(px(11.))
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
        let fold_hover = p.raise_2;
        strip
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(px(12.))
                    .flex()
                    .justify_end()
                    .text_size(px(11.5))
                    .text_color(p.text_3)
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(t.map(|t| t.name.clone()).unwrap_or_default()),
                    ),
            )
            .child(
                div()
                    .id("cl-fold")
                    .flex_shrink_0()
                    .ml(px(6.))
                    .size(px(26.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(p.text_3)
                    .cursor_pointer()
                    .hover(move |s| s.bg(fold_hover))
                    .active(|s| s.opacity(0.8))
                    .child(theme::svg_icon_inherit(
                        if folded { "chevron-up" } else { "chevron-down" },
                        14.,
                    ))
                    .tooltip(tip(if folded {
                        L("Show the details (Ctrl+J)", "Показать подробности (Ctrl+J)")
                    } else {
                        L("Hide the details (Ctrl+J)", "Скрыть подробности (Ctrl+J)")
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.fold_pane(!folded, cx));
                    })),
            )
            .into_any_element()
    }
}
