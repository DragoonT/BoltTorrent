//! The columns of the pane's tables (Peers, Trackers, Files) under the user's hand: an edge of the header is
//! dragged, the width is kept with the layout, a double click gives it back (issue #81).

use gpui_kit::{AppContext as _, ClickEvent, DragMoveEvent};

use super::*;

/// An edge being dragged; its numbers are in `DetailsView::pane_edge`.
#[derive(Clone, Copy)]
struct EdgeDrag;

/// Where a column's resize began.
#[derive(Clone, Debug)]
pub(in crate::views::details) struct EdgeHeld {
    key: &'static str,
    /// +1: to the right makes it wider.
    sign: f32,
    x0: f32,
    /// At 100 % text, as the layout keeps it.
    w0: f32,
    least: f32,
    most: f32,
}

/// An edge of a header.
pub(in crate::views::details) struct Edge {
    /// The column's name in the layout (`ClassicLayout::pane_widths`).
    pub key: &'static str,
    /// Its middle, from the header's left side.
    pub x: f32,
    pub sign: f32,
    /// How wide the column is drawn, the least it is dragged to, and how much it may take from the
    /// others.
    pub w: f32,
    pub least: f32,
    pub room: f32,
}

impl DetailsView {
    /// The width the user gave the column `key`, as it is drawn at their text size.
    pub(in crate::views::details) fn own_width(&self, key: &str, cx: &gpui_kit::App) -> Option<f32> {
        self.model.read(cx).prefs.layout.classic.pane_widths.get(key).map(|w| w * text_scale())
    }

    /// `head` with its edges to drag. `set` tells apart two headers of one table.
    pub(in crate::views::details) fn with_edges(
        &self,
        head: Div,
        set: &'static str,
        edges: Vec<Edge>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let s = text_scale();
        head.relative()
            .on_drag_move(cx.listener(|this, ev: &DragMoveEvent<EdgeDrag>, _, cx| {
                let Some(held) = this.pane_edge.clone() else { return };
                let dx = held.sign * (ev.event.position.x.as_f32() - held.x0) / text_scale();
                let w = (held.w0 + dx).clamp(held.least.min(held.w0), held.most.max(held.w0));
                this.set_pane_width(held.key, Some(w), cx);
            }))
            .children(edges.into_iter().map(|e| {
                let held = EdgeHeld {
                    key: e.key,
                    sign: e.sign,
                    x0: 0.,
                    w0: e.w / s,
                    least: e.least / s,
                    most: (e.w + e.room.max(0.)) / s,
                };
                let name = format!("{set}-edge-{}", e.key);
                crate::views::drag::grip(name.clone(), true, p.blue.opacity(0.6))
                    .debug_selector(move || name.clone())
                    .left(px(e.x - 3.5))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, _| {
                            this.pane_edge = Some(EdgeHeld { x0: ev.position.x.as_f32(), ..held.clone() });
                        }),
                    )
                    .on_drag(EdgeDrag, |_, _, _, cx| cx.new(|_| gpui_kit::EmptyView))
                    .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                        if ev.click_count() == 2 {
                            this.set_pane_width(e.key, None, cx);
                        }
                    }))
                    .tooltip(ui::tip(L(
                        "Drag to resize · double click to put it back",
                        "Перетащите, чтобы изменить ширину · двойной щелчок вернёт как было",
                    )))
            }))
    }

    fn set_pane_width(&mut self, key: &'static str, w: Option<f32>, cx: &mut Context<Self>) {
        let was = self.model.read(cx).prefs.layout.classic.pane_widths.get(key).copied();
        let same = match (was, w) {
            (Some(a), Some(b)) => (a - b).abs() <= 0.25,
            (a, b) => a == b,
        };
        if !same {
            self.model.update(cx, |m, cx| {
                m.edit_layout(|l| l.classic.set_pane_width(key, w), cx);
            });
            cx.notify();
        }
    }
}
