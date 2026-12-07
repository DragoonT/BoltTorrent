//! The hero (components/Hero.tsx): the tab's big number, half an hour of traffic as a graph with
//! the engine's events on it, and the brush that picks a stretch of it. 262 px high, full width.
//!
//! The graph is painted on a canvas; everything with text on it (the overlay, the legend, event
//! marks, the axis, the bubble and the tip) is an absolute element over it, placed in the pixels
//! of the canvas as it was last painted. When the width changes the canvas asks for one more
//! frame, so both agree again.

use std::{
    cell::Cell,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use gpui_kit::{
    AnyElement, Bounds, ContentMask, Context, DispatchPhase, Entity, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, PathBuilder, Pixels, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, fill, linear_color_stop,
    linear_gradient, point, prelude::FluentBuilder as _, px, size,
};

use crate::{
    api::{EngineEvent, EventKind, History, IntakeLink, Kind, Link, StateName, WindowShare},
    app::CloseTop,
    format::{bytes, clock, duration, speed, speed_parts},
    i18n::{L, count},
    model::{self, AppModel, Brush, SettingsSection},
    motion,
    present::{EventTone, event_for, event_text, event_tone},
    theme::{self, Palette, glyph},
    views::dialogs::tip,
};

/// Half an hour, in seconds.
const SPAN: u64 = model::SPAN as u64;
const H: f32 = theme::size::HERO;
/// The graph starts under the big number and its line.
const TOP: f32 = 136.;
/// The baseline; the time axis is under it.
const BASE: f32 = H - 26.;
/// The width before the first paint (React's `useState(1180)`).
const FIRST_WIDTH: f32 = 1180.;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bucket {
    x: f32,
    v: f64,
    d: f64,
}

/// Averages the seconds into buckets about 3 px wide, then softens them a little (1-2-1).
fn buckets(vals: &[u64], disk: Option<&[u64]>, w: f32) -> Vec<Bucket> {
    let n = ((w / 3.).floor().max(0.) as i64).max(40);
    let span = SPAN as i64;
    // Seconds before the history begins.
    let offset = span - vals.len() as i64;
    let mut raw = Vec::with_capacity(n as usize);
    for b in 0..n {
        let a = b * span / n;
        let z = (b + 1) * span / n;
        let (mut s, mut sd, mut k) = (0f64, 0f64, 0u32);
        for i in a..z {
            let j = i - offset;
            if j < 0 {
                continue;
            }
            let j = j as usize;
            s += vals.get(j).copied().unwrap_or(0) as f64;
            sd += disk.and_then(|d| d.get(j)).copied().unwrap_or(0) as f64;
            k += 1;
        }
        if k == 0 {
            continue;
        }
        raw.push(Bucket {
            x: ((a + z) as f32 / 2. / (span - 1) as f32) * w,
            v: s / k as f64,
            d: sd / k as f64,
        });
    }
    (0..raw.len())
        .map(|i| {
            let p = raw[i];
            let l = if i > 0 { raw[i - 1] } else { p };
            let r = raw.get(i + 1).copied().unwrap_or(p);
            Bucket {
                x: p.x,
                v: (l.v + 2. * p.v + r.v) / 4.,
                d: (l.d + 2. * p.d + r.d) / 4.,
            }
        })
        .collect()
}

/// The stretches without an adapter, oldest first; the last one stays open to `now` while the
/// adapter is still gone.
fn lost_spans(events: &[EngineEvent], now: u64, up: bool) -> Vec<(u64, u64)> {
    let mut sorted: Vec<&EngineEvent> = events.iter().collect();
    sorted.sort_by_key(|e| e.at_unix);
    let mut out = Vec::new();
    let mut open: Option<u64> = None;
    for e in sorted {
        if e.kind == EventKind::AdapterLost && open.is_none() {
            open = Some(e.at_unix);
        }
        if e.kind == EventKind::AdapterBack
            && let Some(from) = open.take()
        {
            out.push((from, e.at_unix));
        }
    }
    if let Some(from) = open
        && !up
    {
        out.push((from, now));
    }
    out
}

/// The time axis: every 5 minutes on the clock, none too close to "now".
fn ticks(start: u64, end: u64) -> Vec<u64> {
    let mut out = Vec::new();
    let mut t = start.div_ceil(300) * 300;
    while t + 150 < end {
        out.push(t);
        t += 300;
    }
    out
}

/// The events each tab marks on its graph.
fn marked(mode: Kind, k: EventKind) -> bool {
    use EventKind::*;
    match mode {
        Kind::Air => matches!(
            k,
            AdapterLost
                | PortFallback
                | SessionError
                | FirstCopy
                | TrackerError
                | CheckDone
                | TorrentError
        ),
        Kind::Intake => matches!(
            k,
            PortFallback | SessionError | DownloadDone | RatioReached | TorrentError
        ),
    }
}

fn event_glyph(k: EventKind) -> char {
    match k {
        EventKind::AdapterLost | EventKind::TrackerError => glyph::WARNING,
        EventKind::AdapterBack | EventKind::RatioReached => glyph::CHECK,
        EventKind::PortFallback => glyph::LINK,
        EventKind::CheckDone => glyph::REFRESH,
        EventKind::DownloadDone => glyph::DOWNLOAD,
        EventKind::FirstCopy => glyph::UPLOAD,
        EventKind::Added => glyph::ADD,
        EventKind::Removed => glyph::DELETE,
        EventKind::TorrentError | EventKind::SessionError => glyph::ERROR,
    }
}

fn tone_color(t: EventTone, p: &Palette) -> Hsla {
    match t {
        EventTone::Red => p.red,
        EventTone::Gray => p.gray,
        EventTone::Green => p.green,
        EventTone::Blue => p.blue,
        EventTone::Amber => p.amber,
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn today_key() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Where the seconds of the half hour are: x of a time and the time under an x.
#[derive(Clone, Copy, Debug)]
struct Axis {
    start: u64,
    w: f32,
}

impl Axis {
    fn new(end: u64, w: f32) -> Self {
        Axis {
            start: end.saturating_sub(SPAN - 1),
            w: w.max(1.),
        }
    }
    fn x_of(&self, t: u64) -> f32 {
        (t as f64 - self.start as f64) as f32 / (SPAN - 1) as f32 * self.w
    }
    fn t_of(&self, x: f32) -> u64 {
        let x = x.clamp(0., self.w);
        self.start + ((x / self.w) * (SPAN - 1) as f32).round() as u64
    }
}

/// What the canvas paints, in its own pixels.
struct Scene {
    line: Vec<(f32, f32)>,
    disk: Option<Vec<(f32, f32)>>,
    spans: Vec<(f32, f32)>,
    peak_y: Option<f32>,
    w: f32,
    k: Hsla,
    red: Hsla,
    line_c: Hsla,
    line_2: Hsla,
    disk_c: Hsla,
}

fn paint_scene(s: Scene, bounds: Bounds<Pixels>, window: &mut Window) {
    let o = bounds.origin;
    let at = |x: f32, y: f32| point(o.x + px(x), o.y + px(y));
    let w = bounds.size.width.as_f32();

    // "No adapter": a red wash with diagonal hatching, from just above the graph to the base.
    for &(a, b) in &s.spans {
        let a = a.max(0.);
        let b = b.min(w);
        if b <= a {
            continue;
        }
        let rect = Bounds::new(
            at(a, TOP - 8.),
            size(px((b - a).max(2.)), px(BASE - TOP + 8.)),
        );
        window.paint_quad(fill(rect, s.red.opacity(0.08)));
        window.with_content_mask(Some(ContentMask { bounds: rect }), |window| {
            hatch(window, rect, 6., 1.5, s.red.opacity(0.35), true);
        });
    }

    if let Some(y) = s.peak_y {
        let mut b = PathBuilder::stroke(px(1.)).dash_array(&[px(2.), px(5.)]);
        b.move_to(at(0., y));
        b.line_to(at(s.w.max(w), y));
        if let Ok(path) = b.build() {
            window.paint_path(path, s.line_2);
        }
    }

    if s.line.len() >= 2 {
        let first = s.line[0];
        let last = s.line[s.line.len() - 1];
        let mut area = PathBuilder::fill();
        area.move_to(at(first.0, first.1));
        for &(x, y) in &s.line[1..] {
            area.line_to(at(x, y));
        }
        area.line_to(at(last.0, BASE));
        area.line_to(at(first.0, BASE));
        area.close();
        if let Ok(path) = area.build() {
            window.paint_path(
                path,
                linear_gradient(
                    180.,
                    linear_color_stop(s.k.opacity(0.42), 0.),
                    linear_color_stop(s.k.opacity(0.02), 1.),
                ),
            );
        }
        let mut line = PathBuilder::stroke(px(2.));
        line.move_to(at(first.0, first.1));
        for &(x, y) in &s.line[1..] {
            line.line_to(at(x, y));
        }
        if let Ok(path) = line.build() {
            window.paint_path(path, s.k);
        }
    }

    if let Some(disk) = &s.disk
        && disk.len() >= 2
    {
        let mut b = PathBuilder::stroke(px(1.4)).dash_array(&[px(4.), px(4.)]);
        b.move_to(at(disk[0].0, disk[0].1));
        for &(x, y) in &disk[1..] {
            b.line_to(at(x, y));
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, s.disk_c.opacity(0.85));
        }
    }

    window.paint_quad(fill(
        Bounds::new(at(0., BASE - 0.5), size(px(w), px(1.))),
        s.line_c,
    ));

    if let Some(&(x, y)) = s.line.last()
        && y < BASE - 0.5
    {
        for (r, c) in [(7., s.k.opacity(0.25)), (3.5, s.k)] {
            window.paint_quad(
                fill(
                    Bounds::new(at(x - r, y - r), size(px(2. * r), px(2. * r))),
                    c,
                )
                .corner_radii(px(r)),
            );
        }
    }
}

/// Diagonal lines `gap` apart over `rect` (clip it first): "/" when `up`, else "\".
fn hatch(window: &mut Window, rect: Bounds<Pixels>, gap: f32, width: f32, c: Hsla, up: bool) {
    let (x0, y0) = (rect.origin.x.as_f32(), rect.origin.y.as_f32());
    let (w, h) = (rect.size.width.as_f32(), rect.size.height.as_f32());
    let step = gap * std::f32::consts::SQRT_2;
    let mut b = PathBuilder::stroke(px(width));
    let mut x = x0 - h;
    while x < x0 + w + step {
        if up {
            b.move_to(point(px(x), px(y0 + h)));
            b.line_to(point(px(x + h), px(y0)));
        } else {
            b.move_to(point(px(x), px(y0)));
            b.line_to(point(px(x + h), px(y0 + h)));
        }
        x += step;
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, c);
    }
}

pub struct HeroView {
    model: Entity<AppModel>,
    focus: FocusHandle,
    /// Where the canvas was last painted, in window pixels.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// The end of the half hour as last drawn.
    end: u64,
    /// A drag in progress: where it started and where the pointer is, in hero pixels.
    drag: Option<(f32, f32)>,
    hover: Option<f32>,
    /// Keyboard: a cursor in seconds back from the end, and the anchor of a Shift selection.
    cursor: Option<u64>,
    anchor: Option<u64>,
    /// The event mark under the pointer (its time), whose label shows.
    hover_mark: Option<(u64, usize)>,
}

impl HeroView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: cx.focus_handle().tab_stop(true).tab_index(0),
            bounds: Rc::new(Cell::new(Bounds::default())),
            end: now_unix(),
            drag: None,
            hover: None,
            cursor: None,
            anchor: None,
            hover_mark: None,
        }
    }

    fn width(&self) -> f32 {
        let w = self.bounds.get().size.width.as_f32();
        if w > 1. { w } else { FIRST_WIDTH }
    }

    fn axis(&self) -> Axis {
        Axis::new(self.end, self.width())
    }

    fn local_x(&self, x: Pixels) -> f32 {
        (x - self.bounds.get().origin.x).as_f32()
    }

    fn mouse_move(&mut self, x: f32, inside: bool, cx: &mut Context<Self>) {
        if let Some((x0, _)) = self.drag {
            self.drag = Some((x0, x));
            cx.notify();
            return;
        }
        let hover = (inside && !self.model.read(cx).modal_open()).then_some(x);
        if hover != self.hover {
            self.hover = hover;
            cx.notify();
        }
    }

    fn mouse_up(&mut self, x: f32, cx: &mut Context<Self>) {
        let Some((x0, _)) = self.drag.take() else {
            return;
        };
        let (a, b) = (x0.min(x), x0.max(x));
        let axis = self.axis();
        let brush = (b - a >= 6.).then(|| Brush {
            from: axis.t_of(a),
            to: axis.t_of(b),
        });
        self.model.update(cx, |m, cx| m.set_brush(brush, cx));
        cx.notify();
    }

    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = e.keystroke.key.as_str();
        let step = if k == "pageup" || k == "pagedown" {
            300
        } else {
            60
        };
        let cur = self.cursor.unwrap_or(0);
        let next = match k {
            "left" | "pageup" => (cur + step).min(SPAN - 1),
            "right" | "pagedown" => cur.saturating_sub(step),
            "home" => SPAN - 1,
            "end" => 0,
            _ => return,
        };
        cx.stop_propagation();
        if e.keystroke.modifiers.shift {
            let a = self.anchor.unwrap_or(cur);
            self.anchor = Some(a);
            let from = self.end.saturating_sub(a.max(next));
            let to = self.end.saturating_sub(a.min(next));
            if to - from >= 30 {
                self.model
                    .update(cx, |m, cx| m.set_brush(Some(Brush { from, to }), cx));
            }
        } else {
            self.anchor = None;
        }
        self.cursor = Some(next);
        cx.notify();
    }
}

impl Render for HeroView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let focused = self.focus.is_focused(window);
        if !focused {
            self.cursor = None;
            self.anchor = None;
        }
        let w = self.width();

        let m = self.model.read(cx);
        let mode = m.mode;
        if m.hero_compact {
            return render_compact_hero(m, mode, &p, cx).into_any_element();
        }
        let history: Option<&History> = m.history.as_ref();
        self.end = history.map_or_else(now_unix, |h| h.end_unix);
        let end = self.end;
        let axis = Axis::new(end, w);
        let start = axis.start;

        let series: &[u64] = match (history, mode) {
            (Some(h), Kind::Air) => &h.up,
            (Some(h), Kind::Intake) => &h.down,
            (None, _) => &[],
        };
        let disk: Option<&[u64]> = match (history, mode) {
            (Some(h), Kind::Intake) => Some(&h.disk),
            _ => None,
        };
        let pts = buckets(series, disk, w);
        let top = pts.iter().fold(0f64, |a, b| a.max(b.v).max(b.d));
        let has_data = top > 0.;
        let peak = top.max(64. * 1024.);
        let y_of = |v: f64| BASE - (v / (peak * 1.08)) as f32 * (BASE - TOP);
        let line: Vec<(f32, f32)> = pts.iter().map(|b| (b.x, y_of(b.v))).collect();
        let disk_line = disk.map(|_| pts.iter().map(|b| (b.x, y_of(b.d))).collect::<Vec<_>>());
        let peak_y = has_data.then(|| y_of(peak));

        let link_up = m
            .snap
            .as_ref()
            .is_some_and(|s| matches!(s.link, Link::Up { .. }));
        let kind_of = |h: &str| m.kind_of(h);
        let marks: Vec<EngineEvent> = m
            .events
            .iter()
            .filter(|e| e.at_unix >= start && marked(mode, e.kind) && event_for(e, mode, kind_of))
            .cloned()
            .collect();
        let spans = if mode == Kind::Air {
            lost_spans(&m.events, end, link_up)
        } else {
            Vec::new()
        };
        // Only the latest loss is labelled: two labels side by side would run into each other.
        let labelled = marks.iter().position(|e| e.kind == EventKind::AdapterLost);

        let band = match (self.drag, m.brush) {
            (Some((x0, x1)), _) => Some((x0.min(x1), x0.max(x1))),
            (None, Some(b)) => Some((axis.x_of(b.from), axis.x_of(b.to))),
            _ => None,
        };

        let bubble = match (m.brush, band, history, self.drag) {
            (Some(b), Some(band), Some(_), None) => Some(bubble(
                b,
                band,
                w,
                series,
                disk,
                start,
                mode,
                m.shares.as_deref(),
                kind_of,
                &p,
            )),
            _ => None,
        };

        let cursor_x = self.cursor.map(|c| axis.x_of(end.saturating_sub(c)));
        let pointer = self.hover.or(cursor_x);
        let tip = match (pointer, self.drag, history) {
            (Some(x), None, Some(_)) => {
                let t = axis.t_of(x);
                let i = t as i64 - start as i64 - (SPAN as i64 - series.len() as i64);
                let v = usize::try_from(i)
                    .ok()
                    .and_then(|i| series.get(i))
                    .copied()
                    .unwrap_or(0);
                Some((x, format!("{} · {}", clock(t, true), speed(v))))
            }
            _ => None,
        };

        let overlay = overlay(m, mode, &p, w, cx);

        let mark_els: Vec<AnyElement> = marks
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let x = axis.x_of(e.at_unix);
                let key = (e.at_unix, i);
                let show = labelled == Some(i) || self.hover_mark == Some(key);
                event_mark(e, i, x, x > w * 0.7, show, &p, cx)
            })
            .collect();

        let legend = legend(mode, !spans.is_empty(), &p, cx);

        let scene = Scene {
            line,
            disk: disk_line,
            spans: spans
                .iter()
                .map(|&(a, b)| (axis.x_of(a), axis.x_of(b)))
                .collect(),
            peak_y,
            w,
            k: p.k,
            red: p.red,
            line_c: p.line,
            line_2: p.line_2,
            disk_c: p.text_2,
        };

        let bounds_cell = self.bounds.clone();
        let weak = cx.entity().downgrade();
        let graph = canvas(
            {
                let weak = weak.clone();
                move |bounds, window, _| {
                    bounds_cell.set(bounds);
                    // The overlay was placed for another width: draw once more.
                    if (bounds.size.width.as_f32() - w).abs() > 0.5 {
                        window.on_next_frame(move |_, cx| {
                            let _ = weak.update(cx, |_, cx| cx.notify());
                        });
                    }
                }
            },
            move |bounds, (), window, _| {
                paint_scene(scene, bounds, window);
                let w1 = weak.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    let x = (e.position.x - bounds.origin.x).as_f32();
                    let inside = bounds.contains(&e.position);
                    let _ = w1.update(cx, |this, cx| this.mouse_move(x, inside, cx));
                });
                let w2 = weak.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase != DispatchPhase::Bubble || e.button != MouseButton::Left {
                        return;
                    }
                    let x = (e.position.x - bounds.origin.x).as_f32();
                    let _ = w2.update(cx, |this, cx| this.mouse_up(x, cx));
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let ticks_els = ticks(start, end).into_iter().map(|t| {
            div()
                .absolute()
                .top_0()
                .left(px(axis.x_of(t) - 30.))
                .w(px(60.))
                .flex()
                .justify_center()
                .child(clock(t, false))
        });

        div()
            .id("hero")
            .track_focus(&self.focus)
            .relative()
            .h(px(H))
            .w_full()
            .flex_shrink_0()
            .overflow_hidden()
            .border_t_1()
            .border_b_1()
            .border_color(p.line)
            .bg(p.bg_2)
            .cursor_crosshair()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    let x = this.local_x(e.position.x);
                    this.drag = Some((x, x));
                    this.hover = None;
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.key(e, cx)))
            .on_action(cx.listener(|this, _: &CloseTop, _, cx| {
                let brushed = this.model.read(cx).brush.is_some();
                if brushed || this.anchor.is_some() {
                    this.anchor = None;
                    this.model.update(cx, |m, cx| m.set_brush(None, cx));
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
            // `.hero`: a soft glow of the tab's colour in the top left over --bg-2.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(p.k.opacity(0.06), 0.),
                        linear_color_stop(p.k.opacity(0.), 0.6),
                    )),
            )
            .child(graph)
            .when_some(peak_y.filter(|_| has_data), |el, y| {
                el.child(
                    div()
                        .absolute()
                        .right(px(14.))
                        .top(px(y - 18.))
                        .text_size(px(11.))
                        .text_color(p.text_3)
                        .child(format!("{} {}", L("peak", "пик"), speed(peak as u64))),
                )
            })
            .child(legend)
            .child(overlay)
            .when_some(band, |el, (a, b)| {
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(a))
                        .w(px((b - a).max(1.)))
                        .bg(p.text.opacity(0.07))
                        .border_l_1()
                        .border_r_1()
                        .border_color(p.text.opacity(0.4)),
                )
            })
            .when_some(tip, |el, (x, text)| {
                let tip = div()
                    .absolute()
                    .bottom(px(30.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .bg(p.bg.opacity(0.85))
                    .text_size(px(11.))
                    .text_color(p.text)
                    .whitespace_nowrap()
                    .child(text);
                let tip = if x > w - 160. {
                    tip.right(px(w - x + 8.))
                } else {
                    tip.left(px(x + 8.))
                };
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom(px(24.))
                        .left(px(x))
                        .w(px(1.))
                        .bg(p.text.opacity(0.25)),
                )
                .child(tip)
            })
            .children(mark_els)
            .when(self.cursor.is_some(), |el| {
                el.child(
                    div()
                        .absolute()
                        .left(px(24.))
                        .bottom(px(26.))
                        .text_size(px(11.))
                        .text_color(p.text_3)
                        .child(L(
                            "← → time · Shift to select · Esc to clear",
                            "← → время · Shift — выделить · Esc — снять",
                        )),
                )
            })
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(5.))
                    .h(px(14.))
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .text_color(p.text_3)
                    .children(ticks_els)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right(px(12.))
                            .text_color(p.text_2)
                            .child(L("now", "сейчас")),
                    ),
            )
            .children(bubble)
            .when(focused && self.cursor.is_some(), |el| {
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .border_2()
                        .border_color(p.k),
                )
            })
            .into_any_element()
    }
}

/// `.legend`: what the colours mean, the span of the graph, and a compact collapse button.
fn legend(mode: Kind, lost: bool, p: &Palette, cx: &Context<HeroView>) -> impl IntoElement {
    let item = |swatch: AnyElement, text: &str| {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(swatch)
            .child(text.to_owned())
    };
    let red = p.red;
    div()
        .absolute()
        .right(px(16.))
        .top(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .text_size(px(12.))
        .text_color(p.text_2)
        .child(item(
            div()
                .size(px(10.))
                .rounded(px(3.))
                .bg(p.k)
                .into_any_element(),
            if mode == Kind::Air {
                L("upload", "отдача")
            } else {
                L("download", "приём")
            },
        ))
        .when(mode == Kind::Intake, |el| {
            el.child(item(
                div()
                    .flex()
                    .gap(px(2.))
                    .children((0..3).map(|_| div().w(px(4.)).h(px(2.)).bg(p.text_2)))
                    .into_any_element(),
                L("to disk", "на диск"),
            ))
        })
        .when(lost, |el| {
            el.child(item(
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, _| {
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            hatch(window, bounds, 5., 2., red.opacity(0.55), false);
                        });
                    },
                )
                .w(px(12.))
                .h(px(10.))
                .into_any_element(),
                L("no adapter", "адаптера не было"),
            ))
        })
        .child(
            div()
                .font_family(theme::font_mono())
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(p.text_3)
                .child(L("30 min", "30 мин")),
        )
        .child(
            div()
                .id("hero-collapse")
                .size(px(22.))
                .rounded(px(5.))
                .bg(p.raise_2)
                .border_1()
                .border_color(p.line)
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.text_2)
                .cursor_pointer()
                .hover(|s| s.bg(p.raise_3).text_color(p.text))
                .active(|s| s.opacity(0.82))
                .child(theme::svg_icon_inherit("chevrons-up", 12.))
                .tooltip(tip(L(
                    "Collapse chart (Ctrl+H)",
                    "Свернуть график (Ctrl+H)",
                )))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.toggle_hero_compact(cx));
                })),
        )
}

/// `.ev`: an event on the graph, a round button with its glyph over the axis; its label shows
/// on hover, or always for the latest adapter loss.
fn event_mark(
    e: &EngineEvent,
    i: usize,
    x: f32,
    right: bool,
    show: bool,
    p: &Palette,
    cx: &Context<HeroView>,
) -> AnyElement {
    let tone = event_tone(e);
    let label = format!(
        "{} · {}{}",
        clock(e.at_unix, false),
        e.name
            .as_ref()
            .map(|n| format!("{n}: "))
            .unwrap_or_default(),
        event_text(e)
    );
    let key = (e.at_unix, i);
    let label_el = div()
        .absolute()
        .bottom(px(22.))
        .px(px(6.))
        .py(px(2.))
        .rounded(px(4.))
        .bg(p.bg.opacity(0.88))
        .text_size(px(11.))
        .whitespace_nowrap()
        .text_color(if tone == EventTone::Red {
            p.red
        } else {
            p.text_2
        })
        .child(label);
    let label_el = if right {
        label_el.right(px(-3.))
    } else {
        label_el.left(px(-3.))
    };
    div()
        .id(SharedString::from(format!("hero-ev-{i}")))
        .absolute()
        .bottom(px(18.))
        .left(px(x - 9.))
        .size(px(18.))
        .cursor_default()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            if *hovered {
                this.hover_mark = Some(key);
            } else if this.hover_mark == Some(key) {
                this.hover_mark = None;
            }
            cx.notify();
        }))
        .child(
            div()
                .size_full()
                .rounded_full()
                .border_2()
                .border_color(p.bg_2)
                .bg(tone_color(tone, p))
                .flex()
                .items_center()
                .justify_center()
                .child(theme::icon(event_glyph(e.kind), 9., p.bg)),
        )
        .when(show, |el| el.child(label_el))
        .into_any_element()
}

/// `.ov`: the tab's name, the big number and the line under it, and the warning when nobody
/// can reach Air.
fn overlay(m: &AppModel, mode: Kind, p: &Palette, w: f32, cx: &Context<HeroView>) -> AnyElement {
    let snap = m.snap.as_deref();
    let now = now_unix();
    let list = m.torrents_of(mode);
    let unreachable = mode == Kind::Air
        && snap.is_some_and(|s| {
            matches!(s.link, Link::Up { .. })
                && s.air_reach.incoming == 0
                && s.air_reach
                    .up_since_unix
                    .is_some_and(|t| now.saturating_sub(t) > 600)
        })
        && list.iter().any(|t| t.state == StateName::Seeding);
    let value = snap.map_or(0, |s| match (mode, s.sample) {
        (Kind::Air, Some(smp)) => smp.up,
        (Kind::Intake, Some(smp)) => smp.down,
        (Kind::Air, None) => s.up_bps,
        (Kind::Intake, None) => s.down_bps,
    });
    let (num, unit) = if value > 0 {
        speed_parts(value)
    } else {
        ("0".to_owned(), L("B/s", "Б/с").to_owned())
    };
    let key = today_key();
    let day = m.daily.iter().find(|d| d.date == key);

    let lang_ru = crate::i18n::lang() == crate::i18n::Lang::Ru;
    let air_link = snap.map(|s| &s.link);
    let mut bad_msg: Option<String> = None;
    let mut kpis: Vec<(String, String)> = Vec::new();
    match mode {
        Kind::Intake if !snap.is_some_and(|s| s.intake_link.is_up()) => {
            bad_msg = Some(match snap.map(|s| &s.intake_link) {
                Some(IntakeLink::Error { reason }) => {
                    if lang_ru {
                        format!("Сессия загрузок остановилась: {reason}. BoltTorrent повторит сам.")
                    } else {
                        format!(
                            "The download session stopped: {reason}. BoltTorrent retries by itself."
                        )
                    }
                }
                _ => L(
                    "Starting the download session…",
                    "Запускаем сессию загрузок…",
                )
                .to_owned(),
            });
        }
        Kind::Air if matches!(air_link, None | Some(Link::Starting { .. })) => {
            kpis.push((
                L("Adapter", "Адаптер").to_owned(),
                L("checking…", "проверка…").to_owned(),
            ));
        }
        Kind::Air if matches!(air_link, Some(Link::Waiting { .. })) => {
            let ago = m
                .events
                .iter()
                .find(|e| e.kind == EventKind::AdapterLost)
                .map(|e| duration(now.saturating_sub(e.at_unix)));
            bad_msg = Some(if lang_ru {
                format!(
                    "Адаптера нет — Эфир остановлен{}. Начнём сами, когда адаптер вернётся; загрузки идут.",
                    ago.map(|a| format!(" {a} назад")).unwrap_or_default()
                )
            } else {
                format!(
                    "No adapter, so Air is stopped{}. It picks up again when the adapter is back; downloads keep going.",
                    ago.map(|a| format!(" ({a} ago)")).unwrap_or_default()
                )
            });
        }
        Kind::Air => {
            let giving = list.iter().filter(|t| t.up_bps > 0).count();
            let peers: u64 = list.iter().map(|t| t.peers_connected as u64).sum();
            if let Some(d) = day {
                kpis.push((L("Today", "Сегодня").to_owned(), bytes(d.up)));
            }
            kpis.push((
                L("Sending", "Отдают").to_owned(),
                if list.is_empty() {
                    "0".to_owned()
                } else {
                    format!("{giving} / {}", list.len())
                },
            ));
            if peers > 0 {
                kpis.push((L("Peers", "Пиры").to_owned(), peers.to_string()));
            }
        }
        Kind::Intake => {
            let dl: Vec<_> = list
                .iter()
                .filter(|t| t.state == StateName::Downloading)
                .collect();
            let queued = list.iter().filter(|t| t.state == StateName::Queued).count();
            let left: u64 = dl
                .iter()
                .map(|t| t.selected_bytes.saturating_sub(t.progress_bytes))
                .sum();
            let rate: u64 = dl.iter().map(|t| t.down_bps).sum();
            kpis.push((
                L("Active", "Активны").to_owned(),
                if queued > 0 {
                    format!("{} · +{}", dl.len(), queued)
                } else {
                    dl.len().to_string()
                },
            ));
            if rate > 0 && left > 0 {
                kpis.push((
                    L("ETA", "Осталось").to_owned(),
                    format!("~{}", duration(left / rate)),
                ));
            }
            if let Some(d) = day {
                kpis.push((L("Today", "Сегодня").to_owned(), bytes(d.down)));
            }
        }
    }

    let open_net = cx.listener(|this, _, _, cx| {
        this.model.update(cx, |m, cx| {
            m.open_settings(true, Some(SettingsSection::Network), cx)
        });
    });

    div()
        .absolute()
        .left(px(24.))
        .top(px(18.))
        .max_w(px(w * 0.64))
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .when(value > 0, |this| {
                    this.child(motion::pulse_dot("hero-live-dot", 6., p.k, true))
                })
                .child(
                    div()
                        .font_family(theme::font_mono())
                        .text_size(px(11.))
                        .line_height(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.k)
                        .child(if mode == Kind::Air {
                            L("AIR · UPLOAD", "ЭФИР · ОТДАЧА")
                        } else {
                            L("INTAKE · DOWNLOAD", "ПРИЁМНАЯ · ПРИЁМ")
                        }),
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .flex()
                .items_baseline()
                .font_family(theme::font_display())
                .child(
                    div()
                        .text_size(px(64.))
                        .line_height(px(64.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if value > 0 { p.text } else { p.text_3 })
                        .child(num),
                )
                .child(
                    div()
                        .ml(px(8.))
                        .text_size(px(26.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_2)
                        .child(unit),
                ),
        )
        .when_some(bad_msg, |el, msg| {
            el.child(
                div()
                    .mt(px(8.))
                    .text_size(px(13.))
                    .text_color(p.red)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(msg),
            )
        })
        .when(!kpis.is_empty(), |el| {
            el.child(
                div()
                    .mt(px(8.))
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .children(kpis.into_iter().map(|(label, val)| {
                        div()
                            .px(px(9.))
                            .py(px(3.))
                            .rounded(px(7.))
                            .bg(p.raise)
                            .border_1()
                            .border_color(p.line)
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .text_size(px(12.))
                            .child(div().text_color(p.text_3).child(label))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(val),
                            )
                    })),
            )
        })
        .when(unreachable, |el| {
            el.child(
                div()
                    .mt(px(6.))
                    .max_w(px(560.))
                    .text_size(px(12.))
                    .text_color(p.amber)
                    // The sentence and its link flow as one paragraph: a word per item.
                    .flex()
                    .flex_wrap()
                    .gap_x(px(3.))
                    .children(
                        L(
                            "No peer has connected in since Air started: peers can't reach this adapter, so seeding barely happens.",
                            "С запуска Эфира к вам не подключился ни один пир: до этого адаптера не достучаться, и раздача почти не идёт.",
                        )
                        .split(' ')
                        .map(|w| div().child(w.to_owned())),
                    )
                    .child(
                        div()
                            .id("hero-why")
                            .underline()
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(open_net)
                            .child(L("Why and what to do", "Почему и что делать")),
                    ),
            )
        })
        .into_any_element()
}

/// Compact 52 px horizontal telemetry bar (`Ctrl+H`) when the chart is collapsed.
fn render_compact_hero(
    m: &AppModel,
    mode: Kind,
    p: &Palette,
    cx: &Context<HeroView>,
) -> impl IntoElement {
    let snap = m.snap.as_deref();
    let value = snap.map_or(0, |s| match (mode, s.sample) {
        (Kind::Air, Some(smp)) => smp.up,
        (Kind::Intake, Some(smp)) => smp.down,
        (Kind::Air, None) => s.up_bps,
        (Kind::Intake, None) => s.down_bps,
    });
    let (num, unit) = if value > 0 {
        speed_parts(value)
    } else {
        ("0".to_owned(), L("B/s", "Б/с").to_owned())
    };
    let day = m.daily.iter().find(|d| d.date == today_key());
    let list = m.torrents_of(mode);
    let mut kpis: Vec<(String, String)> = Vec::new();
    match mode {
        Kind::Air => {
            if let Some(d) = day {
                kpis.push((L("Today", "Сегодня").to_owned(), bytes(d.up)));
            }
            let giving = list.iter().filter(|t| t.up_bps > 0).count();
            kpis.push((
                L("Sending", "Отдают").to_owned(),
                format!("{giving} / {}", list.len()),
            ));
        }
        Kind::Intake => {
            if let Some(d) = day {
                kpis.push((L("Today", "Сегодня").to_owned(), bytes(d.down)));
            }
            let active = list
                .iter()
                .filter(|t| t.state == StateName::Downloading)
                .count();
            kpis.push((L("Downloading", "Качается").to_owned(), active.to_string()));
        }
    }

    div()
        .id("hero-compact")
        .relative()
        .h(px(52.))
        .w_full()
        .flex_shrink_0()
        .bg(p.bg_2)
        .border_b_1()
        .border_color(p.line)
        .px(px(24.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .when(value > 0, |this| {
                            this.child(motion::pulse_dot("hero-compact-dot", 6., p.k, true))
                        })
                        .child(
                            div()
                                .font_family(theme::font_mono())
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.k)
                                .child(if mode == Kind::Air {
                                    L("AIR · UPLOAD", "ЭФИР · ОТДАЧА")
                                } else {
                                    L("INTAKE · DOWNLOAD", "ПРИЁМНАЯ · ПРИЁМ")
                                }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(5.))
                        .font_family(theme::font_display())
                        .child(
                            div()
                                .text_size(px(22.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if value > 0 { p.text } else { p.text_3 })
                                .child(num),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text_2)
                                .child(unit),
                        ),
                )
                .children(kpis.into_iter().map(|(label, val)| {
                    div()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(6.))
                        .bg(p.raise)
                        .border_1()
                        .border_color(p.line)
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .text_size(px(12.))
                        .child(div().text_color(p.text_3).child(label))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(val),
                        )
                })),
        )
        .child(
            div()
                .id("hero-expand")
                .h(px(28.))
                .px(px(9.))
                .rounded(px(6.))
                .bg(p.raise_2)
                .border_1()
                .border_color(p.line)
                .flex()
                .items_center()
                .gap(px(5.))
                .text_size(px(12.))
                .text_color(p.text_2)
                .cursor_pointer()
                .hover(|s| s.bg(p.raise_3).text_color(p.text))
                .active(|s| s.opacity(0.84))
                .child(theme::svg_icon_inherit("chevrons-down", 12.))
                .child(L("Chart", "График"))
                .tooltip(tip(L(
                    "Expand chart (Ctrl+H)",
                    "Развернуть график (Ctrl+H)",
                )))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.toggle_hero_compact(cx));
                })),
        )
}

/// `.bubble`: what moved in the brushed stretch and who moved the most.
#[allow(clippy::too_many_arguments)]
fn bubble(
    brush: Brush,
    (a, b): (f32, f32),
    w: f32,
    series: &[u64],
    disk: Option<&[u64]>,
    start: u64,
    mode: Kind,
    shares: Option<&[WindowShare]>,
    kind_of: impl Fn(&str) -> Option<Kind>,
    p: &Palette,
) -> AnyElement {
    let pad = SPAN as i64 - series.len() as i64;
    let from = (brush.from as i64 - start as i64 - pad).max(0) as usize;
    let to = (brush.to as i64 - start as i64 - pad).max(0) as usize;
    let mut sum = 0u64;
    let mut sum_disk = 0u64;
    for i in from..=to.min(series.len().saturating_sub(1)) {
        if i >= series.len() {
            break;
        }
        sum += series[i];
        sum_disk += disk.and_then(|d| d.get(i)).copied().unwrap_or(0);
    }
    let moved = |s: &WindowShare| if mode == Kind::Air { s.up } else { s.down };
    let mine: Vec<&WindowShare> = shares
        .unwrap_or_default()
        .iter()
        .filter(|s| kind_of(&s.info_hash) == Some(mode) && moved(s) > 0)
        .collect();

    let bold = |t: String| {
        div()
            .text_color(p.text)
            .font_weight(FontWeight::BOLD)
            .child(t)
    };
    let plain = |t: String| div().child(t);
    let mut first = div().flex().flex_wrap().gap(px(4.)).child(bold(format!(
        "{}–{}",
        clock(brush.from, false),
        clock(brush.to, false)
    )));
    if mode == Kind::Air {
        first = first
            .child(plain(format!("· {}", L("sent", "ушло"))))
            .child(bold(bytes(sum)));
    } else {
        first = first
            .child(plain(format!("· {}", L("received", "пришло"))))
            .child(bold(bytes(sum)))
            .child(plain(format!(
                "· {} {}",
                L("to disk", "на диск"),
                bytes(sum_disk)
            )));
    }

    let second = match (shares, mine.first()) {
        (None, _) => L("working out who…", "считаем, кто…").to_owned(),
        (Some(_), Some(top)) => {
            let peers = if mode == Kind::Air && top.peers_max > 0 {
                let n = count(
                    top.peers_max as u64,
                    ["peer", "peers"],
                    ["пира", "пиров", "пиров"],
                );
                match crate::i18n::lang() {
                    crate::i18n::Lang::En => format!(", up to {n}"),
                    crate::i18n::Lang::Ru => format!(", до {n}"),
                }
            } else {
                String::new()
            };
            format!(
                "{}{}: {}{peers}",
                if mine.len() > 1 {
                    L("most: ", "больше всех — ")
                } else {
                    ""
                },
                top.name,
                bytes(moved(top)),
            )
        }
        (Some(_), None) => L(
            "nothing moved in this time",
            "в это время ничего не передавалось",
        )
        .to_owned(),
    };
    let third = (mine.len() > 1).then(|| {
        let n = count(
            (mine.len() - 1) as u64,
            ["more", "more"],
            ["раздача", "раздачи", "раздач"],
        );
        match crate::i18n::lang() {
            crate::i18n::Lang::En => format!("and {n}, highlighted in the list"),
            crate::i18n::Lang::Ru => format!("и ещё {n} — подсвечены в списке"),
        }
    });

    let el = div()
        .id("hero-bubble")
        .absolute()
        .top(px(22.))
        .max_w(px(380.))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(8.))
        .border_1()
        .border_color(p.line_2)
        .bg(p.surface)
        .shadow(p.shadow_sm())
        .text_size(px(12.))
        .line_height(px(18.6))
        .text_color(p.text_2)
        .child(first)
        .child(
            div()
                .text_color(p.text)
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(second),
        )
        .children(third.map(|t| div().text_color(p.text_3).child(t)));
    let placed = if b > w * 0.68 {
        el.right(px(w - a + 10.))
    } else {
        el.left(px(b + 10.))
    };
    motion::enter_fade_slide_y(placed, "hero-bubble-anim", 6., motion::FAST).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(at: u64, kind: EventKind) -> EngineEvent {
        EngineEvent {
            at_unix: at,
            kind,
            info_hash: None,
            name: None,
            text: String::new(),
            scope: None,
        }
    }

    #[test]
    fn buckets_skip_the_time_before_the_history() {
        // 600 s of history: the first two thirds of the span have no buckets.
        let vals = vec![100u64; 600];
        let b = buckets(&vals, None, 1200.);
        assert!(!b.is_empty());
        assert!(b[0].x > 1200. * 0.66, "first bucket at {}", b[0].x);
        assert!(b.iter().all(|p| (p.v - 100.).abs() < 1e-9));
    }

    #[test]
    fn buckets_are_at_least_forty_and_smoothed() {
        let mut vals = vec![0u64; SPAN as usize];
        vals[900] = 4000;
        let b = buckets(&vals, Some(&vals), 30.);
        assert_eq!(b.len(), 40);
        let peak = b.iter().map(|p| p.v).fold(0., f64::max);
        // One second in a 45 s bucket, then halved by the 1-2-1 kernel.
        assert!((peak - 4000. / 45. / 2.).abs() < 1e-6, "{peak}");
        assert_eq!(b.iter().map(|p| p.d).fold(0., f64::max), peak);
    }

    #[test]
    fn buckets_of_nothing_are_empty() {
        assert!(buckets(&[], None, 800.).is_empty());
    }

    #[test]
    fn lost_spans_pair_losses_with_returns() {
        // Newest first, as the journal comes.
        let events = vec![
            ev(500, EventKind::AdapterLost),
            ev(300, EventKind::AdapterBack),
            ev(100, EventKind::AdapterLost),
        ];
        assert_eq!(
            lost_spans(&events, 900, false),
            vec![(100, 300), (500, 900)]
        );
        // The adapter is back up: the open loss is not drawn to now.
        assert_eq!(lost_spans(&events, 900, true), vec![(100, 300)]);
    }

    #[test]
    fn ticks_every_five_minutes_away_from_now() {
        let start = 1_000_000;
        let t = ticks(start, start + SPAN - 1);
        assert!(t.iter().all(|t| t % 300 == 0 && *t >= start));
        assert!(t.iter().all(|t| *t + 150 < start + SPAN - 1));
        // 1_000_200 … 1_001_400; 1_001_700 is too close to the end.
        assert_eq!(t.len(), 5);
        // On a 5-minute boundary the first tick is the start itself.
        assert_eq!(ticks(999_900, 999_900 + SPAN - 1).len(), 6);
    }

    #[test]
    fn axis_maps_both_ways() {
        let a = Axis::new(10_000, 1799.);
        assert_eq!(a.start, 10_000 - 1799);
        assert!((a.x_of(a.start)).abs() < 1e-3);
        assert!((a.x_of(10_000) - 1799.).abs() < 1e-3);
        assert_eq!(a.t_of(-50.), a.start);
        assert_eq!(a.t_of(5000.), 10_000);
        assert_eq!(a.t_of(a.x_of(9_000)), 9_000);
    }

    #[test]
    fn marks_follow_the_tab() {
        assert!(marked(Kind::Air, EventKind::AdapterLost));
        assert!(!marked(Kind::Intake, EventKind::AdapterLost));
        assert!(marked(Kind::Intake, EventKind::DownloadDone));
        assert!(!marked(Kind::Air, EventKind::Added));
    }
}
