//! The queue of downloads moved by hand in the list, rows and table alike: a row that has a place
//! in it is dragged between the others of its group, a line shows where it lands. Alt+↑ and Alt+↓
//! do the same by one place. In any other order than the queue's the list says so instead of taking
//! the row nowhere. The arithmetic is `queue.rs`.

use std::{collections::HashMap, rc::Rc, time::Duration};

use gpui_kit::{
    App, AsyncApp, Context, Div, DragMoveEvent, InteractiveElement as _, ParentElement as _, Pixels,
    Point, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Task, WeakEntity, Window,
    div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{StateName, Torrent},
    i18n::{L, Lang, lang},
    model::{AppModel, SortKey, ToastAction, ToastTone},
    theme::{self, Palette},
    views::{classic::groups::Line, drag},
};

use super::{Frame, ListView, actions, queue, ui::tip, viewport::Steps};

/// A row of the queue dragged: its hash.
#[derive(Clone)]
pub(super) struct QueueMove(String);

/// What the list knows of a drag while it lasts.
pub(super) struct Dragged {
    hash: String,
    /// Where it began and where the pointer is.
    from: Point<Pixels>,
    at: Point<Pixels>,
    /// The rows that go: the dragged one, or all of the picked if it is one of them.
    taken: Vec<String>,
    /// Where they land, none where nothing would change.
    land: Option<Land>,
}

struct Land {
    /// The line's place in the list, from its top.
    top: f32,
    /// The engine's calls that bring them there.
    calls: Vec<(String, u32)>,
}

/// How near an edge of the list the pointer makes it scroll, and by how much a tick at the most.
const EDGE: f32 = 44.;
const FASTEST: f32 = 14.;
const TICK: Duration = Duration::from_millis(16);
/// A press that slipped less than this is a click.
const SLIP: f32 = 6.;

/// It can be moved: it has a place in the queue, and the list shows it there. What is in error
/// stands at the head of the list, out of its place.
fn movable(t: &Torrent) -> bool {
    queue::in_line(t) && t.state != StateName::Error
}

/// The rows `hash` can stand among, each with its line: those that can be moved, under its own
/// heading. Between them, and only there, a drop is seen where the line was.
fn lane<'a>(rows: &[&'a Torrent], lines: &[Line], hash: &str) -> Vec<(usize, &'a Torrent)> {
    let (mut head, mut own) = (0, None);
    let mut all = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        match line {
            Line::Head(_) => head += 1,
            Line::Row(r) if movable(rows[*r]) => {
                if rows[*r].info_hash == hash {
                    own = Some(head);
                }
                all.push((head, i, rows[*r]));
            }
            Line::Row(_) => {}
        }
    }
    all.into_iter().filter(|x| Some(x.0) == own).map(|x| (x.1, x.2)).collect()
}

/// Which row of the lane is nearest to `y`, and whether the drop is under it.
fn nearest(lane: &[(usize, &Torrent)], steps: &Steps, y: f32) -> Option<(usize, bool)> {
    let last = lane.len().checked_sub(1)?;
    let line = steps.at(y.max(0.));
    let k = lane.partition_point(|x| x.0 < line);
    Some(match lane.get(k) {
        None => (last, true),
        Some(x) if x.0 == line => (k, y > (steps.top(line) + steps.top(line + 1)) / 2.),
        Some(_) => (k, false),
    })
}

/// How far the list goes in a tick with the pointer at `y` of its `h`: up before nought.
fn pull(y: f32, h: f32) -> f32 {
    let edge = EDGE.min(h / 3.);
    let near = |d: f32| (1. - d / edge).clamp(0., 1.) * FASTEST;
    if y < edge {
        -near(y)
    } else {
        near(h - y)
    }
}

impl ListView {
    /// Makes a row of the queue one that can be dragged; the others stay as they are.
    pub(super) fn queue_row(&self, el: Stateful<Div>, t: &Torrent, cx: &App) -> Stateful<Div> {
        if !movable(t) {
            return el;
        }
        let model = self.model.clone();
        let name = t.name.clone();
        let by_queue = self.model.read(cx).cur_order().by == SortKey::State;
        let away = self.dragged.as_ref().is_some_and(|d| d.taken.contains(&t.info_hash));
        el.when(away, |d| d.opacity(0.4))
            .on_drag(QueueMove(t.info_hash.clone()), move |v, at, _, cx| {
                let n = taken(model.read(cx), &v.0).len();
                let mut label = match (n > 1, lang()) {
                    (true, Lang::En) => format!("{n} downloads"),
                    (true, Lang::Ru) => format!("Загрузок: {n}"),
                    _ if name.chars().count() > 40 => name.chars().take(39).chain(['…']).collect(),
                    _ => name.clone(),
                };
                if !by_queue {
                    label = format!(
                        "{label} · {}",
                        L("the list is in another order", "список стоит не по очереди")
                    );
                }
                drag::Ghost::new(label, Some("list-ordered"), at, cx)
            })
    }

    /// The grip in the left margin of the row under the pointer: this one can be dragged.
    pub(super) fn grip(&self, t: &Torrent, left: f32, p: &Palette, cx: &App) -> Option<Stateful<Div>> {
        let shown = self.hovered.as_ref() == Some(&t.info_hash)
            && self.popup.is_none()
            && self.dragged.is_none()
            && movable(t)
            && self.model.read(cx).cur_order().by == SortKey::State;
        let h = &t.info_hash;
        shown.then(|| {
            div()
                .id(SharedString::from(format!("grip-{h}")))
                .debug_selector(|| format!("grip-{h}"))
                .absolute()
                .left(px(left))
                .top_0()
                .bottom_0()
                .w(px(12.))
                .flex()
                .items_center()
                .cursor_grab()
                .child(theme::svg_icon("grip-vertical", 12., p.text_3))
                .tooltip(tip(L(
                    "Drag to change the queue (Alt+↑, Alt+↓)",
                    "Перетащите, чтобы изменить очередь (Alt+↑, Alt+↓)",
                )))
        })
    }

    pub(super) fn drag_moves(&mut self, ev: &DragMoveEvent<QueueMove>, cx: &mut Context<Self>) {
        let (hash, at) = (ev.drag(cx).0.clone(), ev.event.position);
        match &mut self.dragged {
            Some(d) if d.hash == hash => d.at = at,
            _ => {
                self.dragged = Some(Dragged {
                    taken: taken(self.model.read(cx), &hash),
                    hash,
                    // Where the button went down: a quick drag has no move to tell of near it.
                    from: self.pressed_at.unwrap_or(at),
                    at,
                    land: None,
                })
            }
        }
        self.scroll_by_drag(cx);
        cx.notify();
    }

    /// Works out where the dragged rows land, from what this frame shows.
    pub(super) fn aim(&mut self, f: &Frame, cx: &App) {
        if !cx.has_active_drag() {
            // Let go outside the list: nothing moves.
            self.dragged = None;
        }
        let Some(d) = &mut self.dragged else { return };
        d.land = None;
        if f.order.by != SortKey::State {
            return;
        }
        let lane = lane(&f.rows, &f.lines, &d.hash);
        let y = (d.at.y - self.scroll.bounds().top() - self.scroll.offset().y).as_f32();
        let Some((k, under)) = nearest(&lane, &self.steps, y) else {
            return;
        };
        let (line, by) = (lane[k].0, lane[k].1.info_hash.as_str());
        // Turned round, the list has the first of the queue at the bottom.
        let to = if under != f.order.turned { queue::Place::After(by) } else { queue::Place::Before(by) };
        let queue: Vec<String> = queue::line(&f.all).iter().map(|t| t.info_hash.clone()).collect();
        // Only rows of the lane go: those under another heading would not be seen at the line.
        let taken: Vec<String> = d
            .taken
            .iter()
            .filter(|h| lane.iter().any(|x| x.1.info_hash == **h))
            .cloned()
            .collect();
        let calls = queue::steps(&queue, &taken, &queue::moved(&queue, &taken, to));
        d.taken = taken;
        d.land = (!calls.is_empty()).then(|| Land {
            top: self.steps.top(line + usize::from(under)),
            calls,
        });
    }

    /// The line where they land, over the list's rows.
    pub(super) fn landing(&self, p: &Palette) -> Option<Div> {
        let land = self.dragged.as_ref()?.land.as_ref()?;
        let y = land.top + self.scroll.offset().y.as_f32();
        let h = self.scroll.bounds().size.height.as_f32();
        (y > -2. && y < h + 2.).then(|| {
            drag::marker(false, p.k)
                .debug_selector(|| "queue-landing".into())
                .top(px((y - 1.).clamp(0., (h - 2.).max(0.))))
        })
    }

    pub(super) fn drag_ends(&mut self, m: &QueueMove, window: &Window, cx: &mut Context<Self>) {
        let Some(d) = self.dragged.take() else { return };
        cx.notify();
        let slip = (d.at - d.from).magnitude() as f32;
        if self.model.read(cx).cur_order().by != SortKey::State && slip > SLIP {
            self.say_other_order(cx);
            return;
        }
        if slip <= SLIP {
            // A press that slipped was a click, with its Ctrl or Shift.
            let mods = window.modifiers();
            self.model.update(cx, |x, cx| {
                x.pick_row(&self.rows, &m.0, mods.secondary(cx), mods.shift, cx)
            });
            return;
        }
        // What was dragged is what one looks at now.
        if !self.model.read(cx).picked.contains(&m.0) {
            self.select(Some(m.0.clone()), cx);
        }
        if let Some(land) = d.land {
            actions::move_in_line(&self.model, land.calls, cx);
        }
    }

    /// «Очереди здесь не видно»: with the button that brings its order.
    fn say_other_order(&self, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            let show = ToastAction {
                label: L("Show the queue", "Показать очередь").to_owned(),
                run: Rc::new(|m: &mut AppModel, cx: &mut Context<AppModel>| {
                    if m.cur_order().by != SortKey::State {
                        m.set_sort(SortKey::State, cx);
                    }
                }),
            };
            m.toast(
                L(
                    "The list is not in the order of the queue",
                    "Список стоит не по очереди",
                ),
                ToastTone::Info,
                Some(8),
                Some(show),
                cx,
            );
        });
    }

    /// Near the top or the bottom of the list the drag scrolls it, for as long as it stays there.
    fn scroll_by_drag(&mut self, cx: &mut Context<Self>) {
        if self.drag_scroll.is_some() || self.drag_pull() == 0. {
            return;
        }
        self.drag_scroll = Some(cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(TICK).await;
                let goes = this.update(cx, |this, cx| {
                    let by = if cx.has_active_drag() { this.drag_pull() } else { 0. };
                    if by == 0. {
                        this.drag_scroll = None;
                        return false;
                    }
                    let mut to = this.scroll.offset();
                    let h = this.scroll.bounds().size.height.as_f32();
                    let end = (this.steps.height() - h).max(0.);
                    to.y = px((to.y.as_f32() - by).clamp(-end, 0.));
                    this.scroll.set_offset(to);
                    cx.notify();
                    true
                });
                if !matches!(goes, Ok(true)) {
                    break;
                }
            }
        }));
    }

    fn drag_pull(&self) -> f32 {
        let Some(d) = &self.dragged else { return 0. };
        let b = self.scroll.bounds();
        // Beside the list, or far over it, it is on its way elsewhere.
        let over = d.at.x >= b.left() && d.at.x <= b.right();
        let y = (d.at.y - b.top()).as_f32();
        let h = b.size.height.as_f32();
        if over && y > -EDGE && y < h + EDGE { pull(y, h) } else { 0. }
    }

    /// Alt+↑/↓: the picked downloads, or the one the keys are on, go one place up or down among the
    /// rows of their group; on any other row the keys just move the selection.
    pub(crate) fn queue_step(&mut self, up: bool, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let Some(hash) = self.cur_index(cx).map(|i| self.rows[i].clone()) else {
            return self.step(!up, false, cx);
        };
        if !m.torrent(&hash).is_some_and(movable) {
            return self.step(!up, false, cx);
        }
        let all = m.list_torrents();
        let line: Vec<String> = queue::line(&all).iter().map(|t| t.info_hash.clone()).collect();
        let mut taken = taken(m, &hash);
        let order = m.cur_order();
        let goal = if order.by == SortKey::State {
            let by: HashMap<&str, &Torrent> = all.iter().map(|t| (t.info_hash.as_str(), *t)).collect();
            let rows: Vec<&Torrent> =
                self.rows.iter().filter_map(|h| by.get(h.as_str()).copied()).collect();
            let plain: Vec<Line>;
            let lines = if self.lines.is_empty() {
                plain = (0..rows.len()).map(Line::Row).collect();
                &plain
            } else {
                &self.lines
            };
            let mut shown: Vec<String> =
                lane(&rows, lines, &hash).iter().map(|x| x.1.info_hash.clone()).collect();
            if order.turned {
                shown.reverse();
            }
            taken.retain(|h| shown.contains(h));
            queue::through(&line, &shown, &queue::stepped(&shown, &taken, up != order.turned), &taken)
        } else {
            queue::stepped(&line, &taken, up)
        };
        self.kbd = true;
        actions::move_in_line(&self.model, queue::steps(&line, &taken, &goal), cx);
    }
}

/// What goes when `hash` is dragged: all of the picked that can be moved, if it is one of them.
fn taken(m: &AppModel, hash: &str) -> Vec<String> {
    if !m.picked.iter().any(|h| h == hash) {
        return vec![hash.to_owned()];
    }
    let can = m.list_torrents();
    can.into_iter()
        .filter(|t| movable(t) && m.picked.contains(&t.info_hash))
        .map(|t| t.info_hash.clone())
        .collect()
}

/// The scrolling a drag started, while it lasts.
pub(super) type Scrolling = Option<Task<()>>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{api::Kind, views::list::sort::tests::torrent};

    fn download(name: &str, state: StateName, place: u32) -> Torrent {
        let mut t = torrent(name, Kind::Intake, state);
        t.queue_pos = Some(place);
        t
    }

    #[test]
    fn a_row_lands_among_those_of_its_own_heading() {
        let e = download("e", StateName::Error, 0);
        let a = download("a", StateName::Downloading, 1);
        let b = download("b", StateName::Queued, 3);
        let p = download("p", StateName::Paused, 2);
        let s = torrent("s", Kind::Air, StateName::Seeding);
        let rows = [&e, &a, &b, &s, &p];
        let lines = [
            Line::Head(0), Line::Row(0), Line::Head(1), Line::Row(1), Line::Row(2),
            Line::Head(2), Line::Row(3), Line::Head(3), Line::Row(4),
        ];
        let own = lane(&rows, &lines, "b");
        assert_eq!(own.iter().map(|x| x.0).collect::<Vec<_>>(), [3, 4]);
        assert_eq!(lane(&rows, &lines, "p").len(), 1);
        assert!(lane(&rows, &lines, "e").is_empty(), "it stands out of its place");

        let steps = Steps::new(9, 30., 20., vec![0, 2, 5, 7]);
        let at = |y| nearest(&own, &steps, y).unwrap();
        // Over everything, over the lane's first row, in its halves, under the last, under all.
        assert_eq!((at(-50.), at(5.)), ((0, false), (0, false)));
        let top = steps.top(3);
        assert_eq!((at(top + 5.), at(top + 25.)), ((0, false), (0, true)));
        assert_eq!((at(top + 35.), at(top + 55.)), ((1, false), (1, true)));
        assert_eq!((at(top + 65.), at(5000.)), ((1, true), (1, true)));
        assert_eq!(nearest(&[], &steps, 10.), None);
    }

    #[test]
    fn the_list_scrolls_near_its_edges_and_faster_at_them() {
        assert_eq!(pull(200., 400.), 0.);
        assert!(pull(30., 400.) < 0. && pull(10., 400.) < pull(30., 400.));
        assert_eq!(pull(0., 400.), -FASTEST);
        assert!(pull(390., 400.) > 0.);
        // A list of two rows still has a middle that stands.
        assert_eq!(pull(40., 80.), 0.);
    }
}
