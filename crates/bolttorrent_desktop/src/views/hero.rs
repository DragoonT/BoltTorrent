//! The row of tiles at the top of a tab (Tablo; it took the hero's place), 158 px high.
//!
//! The first tile is the tab's speed in big figures over half an hour of traffic (or as much as
//! its button says, up to a month: `ChartSpan`) in solid columns, with the engine's events riding over them as signs (▲ ✓ ! ✕, round 13 «Знаки»: a
//! click opens the journal at the event) and the brush that picks a stretch (drag, or ← → with
//! Shift). Then three small tiles, each with one answer (`tablo::glance`): Intake shows the upload
//! over the same time, when the queue is done, and what the last seven days brought; Air the
//! adapter, the copies given away and its seven days.
//!
//! The columns are painted on a canvas; the marks, the band, the tip and the bubble are absolute
//! elements over it, placed in the pixels of the canvas as it was last painted. When the width
//! changes the canvas asks for one more frame, so both agree again.
//!
//! The tiles are the user's to arrange (`layout::TabloLayout`): a tile's title is a handle that
//! drags it to another place in the row, a right click on it hides it or the whole row. In a low
//! window they fold to one line by themselves (`folded`), so the list keeps its rows; Ctrl+H folds
//! and unfolds them by hand.
//!
//! In `hero/`: `chart` (the seconds, the columns, their paint), `marks`, `bubble`, `menus`, `tile` (what a
//! tile is made of), `folded` (the row as one line).

mod folded;
mod chart;
mod marks;
mod bubble;
mod tile;
mod menus;
#[cfg(test)]
mod tests;

use crate::theme::KeyStop as _;
use std::{cell::Cell, rc::Rc, time::UNIX_EPOCH};

use gpui_kit::component::menu::PopupMenu;
use gpui_kit::{
    AnyElement, Bounds, ClickEvent, Context, DismissEvent, DispatchPhase, Div, DragMoveEvent,
    Entity, FocusHandle, Focusable as _, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
    Pixels, Point, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    Window, anchored, canvas, deferred, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{
        AfterDone, ChartSpan, EngineEvent, EventKind, History, IntakeLink, Kind, Link, Snapshot,
        StateName, WindowShare,
    },
    app::CloseTop,
    format::{bytes, clock, day_month_whole, duration, local, speed, speed_parts, weekday_short},
    i18n::{L, Lf, count, plural},
    layout::Tile,
    miles::{Place, left_to, mile},
    model::{AppModel, Brush, SettingsSection},
    model_chart::{ChartAt, span_name, span_short},
    motion,
    present::{EventTone, after_colon, engine_text, event_for, event_text, event_tone},
    theme::{self, Palette},
    views::{
        dialogs::tip,
        drag,
        tablo::{
            anim,
            figure::{figure, split_sign, with_unit},
            meters::{self, Snap},
            figures_width,
            glance::{self, Queue},
            text_width,
        },
    },
};

use chart::{
    Axis, Counted, Scene, bars_h, chart_h, columns, far, lost_spans, marked, paint_columns,
    readout_at, stretch, FIRST_WIDTH, LONG_LOSS, MARKS_H, PITCH,
};
pub(crate) use chart::{moment, since};
use marks::{event_mark, mark_side, signs, MARK_DISC, MARK_FAR};
use bubble::bubble;
pub(in crate::views) use tile::{readout, tile};
use tile::{first_that_fits, readout_width, small_room, tile_foot, tile_head};
use menus::{TileMove, after_label, kind_switch};

/// The height of a tile's title, which is its drag handle.
fn handle_h() -> f32 {
    (32. * k()).round()
}

/// The row's height, and its share of the design's height, which the parts inside follow.
fn h() -> f32 {
    theme::size::hero()
}
fn k() -> f32 {
    h() / theme::Fit::DESIGN.hero
}
/// The height of the row folded to one line.
pub fn folded_h() -> f32 {
    (48. * k()).round()
}
/// The three small tiles, and how wide they get in a wide window.
const TILE_W: f32 = 174.;
const TILE_MAX: f32 = 232.;
/// The speed tile at its narrowest, and the gap between tiles.
const SPEED_MIN: f32 = 250.;
const TILE_GAP: f32 = 10.;

/// The width of a small tile in a row `room` px wide: a wide window is shared out among all of
/// them, the chart does not take the whole of it.
fn small_w(room: f32) -> f32 {
    (room * 0.158).round().clamp(TILE_W, TILE_MAX)
}

/// The tiles of `order` that fit in a row `room` px wide (0: not measured yet, all of them).
/// The last small tiles give way first; the speed tile stays and takes the room they leave.
/// The user's arrangement is not changed: a wider window brings them back.
fn fitting(order: &[Tile], room: f32) -> Vec<Tile> {
    let mut out = order.to_vec();
    if room <= 0. {
        return out;
    }
    let need = |t: &Tile| if *t == Tile::Speed { SPEED_MIN } else { TILE_W };
    while out.len() > 1 {
        let total = out.iter().map(need).sum::<f32>() + TILE_GAP * (out.len() - 1) as f32;
        if total <= room + 0.5 {
            break;
        }
        match out.iter().rposition(|t| *t != Tile::Speed) {
            Some(i) => {
                out.remove(i);
            }
            None => break,
        }
    }
    out
}

/// Whether the row of tiles over a list `room` px wide shows the queue and what comes after it.
/// Folded to one line it does in any window.
pub fn queue_in_sight(m: &AppModel, room: f32) -> bool {
    let l = &m.prefs.layout.tablo;
    let order = l.tiles_of(Kind::Intake);
    l.hero && order.contains(&Tile::Queue) && (m.hero_compact() || fitting(&order, room).contains(&Tile::Queue))
}

/// Whether the tiles over a list `room` px wide tell both speeds of everything: the status bar
/// need not say them again.
pub fn speeds_in_sight(m: &AppModel, room: f32) -> bool {
    let l = &m.prefs.layout.tablo;
    let order = l.tiles_of(m.mode);
    let both = |shown: &[Tile]| shown.contains(&Tile::Speed) && shown.contains(&Tile::Upload);
    !m.stats_open && l.hero && both(&order) && (m.hero_compact() || both(&fitting(&order, room)))
}

/// The size of the big figure and of the small tiles' figures, and of their units.
fn big_size() -> f32 {
    (48. * k()).round()
}
fn small_size() -> f32 {
    (30. * k()).round()
}
/// The button of the chart's span without its words: the padding, the gap and the arrow.
const SPAN_REST: f32 = 7. + 3. + 12. + 5.;

fn now_unix() -> u64 {
    crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn today_key() -> String {
    crate::clock::local().format("%Y-%m-%d").to_string()
}

/// "18.7 GB" as ("18.7", "GB").
pub(super) fn split_unit(s: String) -> (String, String) {
    match s.rsplit_once([' ', crate::format::NB]) {
        Some((n, u)) => (n.to_owned(), u.to_owned()),
        None => (s, String::new()),
    }
}

/// What Air's torrents give away now (before the first one-second sample).
fn air_speed(s: &Snapshot) -> u64 {
    s.torrents
        .iter()
        .filter(|t| t.kind == Kind::Air)
        .map(|t| t.up_bps)
        .sum()
}

/// The speed the tab is about: what comes in, or what Air sends.
fn speed_now(s: &Snapshot, mode: Kind) -> u64 {
    match (mode, s.sample) {
        (Kind::Air, Some(smp)) => smp.air_up,
        (Kind::Intake, Some(smp)) => smp.down,
        (Kind::Air, None) => air_speed(s),
        (Kind::Intake, None) => s.down_bps,
    }
}

/// A speed for a figure and its unit; a nought has a unit too.
fn parts_of(bps: u64) -> (String, String) {
    if bps > 0 { speed_parts(bps) } else { ("0".to_owned(), L("B/s", "Б/с").to_owned()) }
}

pub struct HeroView {
    model: Entity<AppModel>,
    focus: FocusHandle,
    /// Where the chart canvas was last painted, in window pixels.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// The row's width as last painted (0: not yet): a narrow one keeps the tiles that fit.
    row_w: Rc<Cell<f32>>,
    /// The end of the chart and its span, as last drawn.
    end: u64,
    span: ChartSpan,
    /// A drag in progress: where it started and where the pointer is, in chart pixels.
    drag: Option<(f32, f32)>,
    hover: Option<f32>,
    /// Keyboard: a cursor in seconds back from the end, and the anchor of a Shift selection.
    cursor: Option<u64>,
    anchor: Option<u64>,
    /// The event mark under the pointer (its time), whose label shows.
    hover_mark: Option<(u64, usize)>,
    /// The chart's column pitch rounded to the screen's pixels (set at every render).
    pitch: f32,
    /// Where a dragged tile would land: before (false) or after this one.
    tile_drop: Option<(Tile, bool)>,
    /// The tile dropped last, in which tab, and how many drops there were: it rises into its
    /// new place (once: another tab forgets it).
    settled: Option<(Tile, Kind, u32)>,
    drops: u32,
    /// A tile's menu (hide it, hide the row).
    menu: Option<(Entity<PopupMenu>, Point<Pixels>, Subscription)>,
    /// The tile's menu on its way out, drawn as it was until its exit ends.
    menu_gone: Option<(Entity<PopupMenu>, Point<Pixels>)>,
    /// Where the focus was before the tile's menu took it; Esc gives it back.
    menu_back: Option<FocusHandle>,
    /// Where the button of the chart's span was last drawn (its menu hangs from it), and
    /// whether that menu is the one open.
    span_at: Rc<Cell<Bounds<Pixels>>>,
    span_open: bool,
}

impl HeroView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: cx.focus_handle().tab_stop(true).tab_index(0),
            bounds: Rc::new(Cell::new(Bounds::default())),
            row_w: Rc::new(Cell::new(0.)),
            end: now_unix(),
            span: ChartSpan::default(),
            drag: None,
            hover: None,
            cursor: None,
            anchor: None,
            hover_mark: None,
            pitch: PITCH,
            tile_drop: None,
            settled: None,
            drops: 0,
            menu: None,
            menu_gone: None,
            menu_back: None,
            span_at: Rc::new(Cell::new(Bounds::default())),
            span_open: false,
        }
    }

    // ---- the tiles' arrangement ------------------------------------------------------------

    fn width(&self) -> f32 {
        let w = self.bounds.get().size.width.as_f32();
        if w > 1. { w } else { FIRST_WIDTH }
    }

    /// The columns that fit the chart, and the width they take.
    fn grid(&self) -> (usize, f32) {
        let n = ((self.width() / self.pitch).floor() as usize).max(12);
        (n, n as f32 * self.pitch)
    }

    fn axis(&self) -> Axis {
        Axis::new(self.span, self.end, self.grid().1)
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
        let brush = (b - a >= 6.).then(|| axis.brush(axis.t_of(a), axis.t_of(b)));
        self.model.update(cx, |m, cx| m.set_brush(brush, cx));
        cx.notify();
    }

    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = e.keystroke.key.as_str();
        let all = self.span.secs();
        // A minute and five of the half hour, and as far on the longer charts.
        let step = if k == "pageup" || k == "pagedown" {
            all / 6
        } else {
            all / 30
        };
        let cur = self.cursor.unwrap_or(0);
        let next = match k {
            "left" | "pageup" => (cur + step).min(all - 1),
            "right" | "pagedown" => cur.saturating_sub(step),
            "home" => all - 1,
            "end" => 0,
            _ => return,
        };
        cx.stop_propagation();
        if e.keystroke.modifiers.shift {
            let a = self.anchor.unwrap_or(cur);
            self.anchor = Some(a);
            let from = self.end.saturating_sub(a.max(next));
            let to = self.end.saturating_sub(a.min(next));
            if to - from >= all / 60 {
                let brush = self.axis().brush(from, to);
                self.model
                    .update(cx, |m, cx| m.set_brush(Some(brush), cx));
            }
        } else {
            self.anchor = None;
        }
        self.cursor = Some(next);
        cx.notify();
    }
}

/// The press became a drag: the pointer went further than a click lets it.
fn dragged(e: &ClickEvent) -> bool {
    match e {
        ClickEvent::Mouse(m) => {
            let by = m.up.position - m.down.position;
            by.x.as_f32().abs() > 4. || by.y.as_f32().abs() > 4.
        }
        _ => false,
    }
}

/// What the adapter tile says.
struct AdapterInfo {
    sub: String,
    /// `Some(true)` up, `Some(false)` gone, `None` still checking.
    up: Option<bool>,
    status: String,
    note: Option<String>,
    /// The note in a few words, for a tile with one line for it.
    brief: Option<String>,
    warn: bool,
    incoming: u64,
    /// The adapter is gone: the foot is the way to choose another (Settings → Network).
    pick: bool,
}

/// The three small tiles' numbers, read from the model.
enum Smalls {
    Intake {
        up_bps: u64,
        seeding: usize,
        queue: Queue,
        at_once: u32,
        after: AfterDone,
    },
    Air {
        adapter: AdapterInfo,
        /// The bytes given and the bytes of all the torrents; None without any.
        copies: Option<(u64, u64)>,
    },
}

impl Render for HeroView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _prof = crate::prof::probe("hero");
        let p = theme::colors(cx);
        self.pitch = meters::whole_px(PITCH, window.scale_factor());
        let pitch = self.pitch;
        let focused = self.focus.is_focused(window);
        if !focused {
            self.cursor = None;
            self.anchor = None;
        }
        // The tile's menu drops in at the pointer and leaves the same way.
        let menu_v = anim::pop(window, cx, "hero-tile-menu", self.menu.is_some());
        if menu_v.is_none() {
            self.menu_gone = None;
        }
        if self.model.read(cx).hero_compact() {
            return self.folded(menu_v, window, cx);
        }
        if !cx.has_active_drag() {
            self.tile_drop = None;
        }
        // A dropped tile rises once, in its own tab; coming back to it later it is just there.
        let mode_now = self.model.read(cx).mode;
        let unset = self.model.read(cx).needs_adapter();
        if self.settled.is_some_and(|(_, k, _)| k != mode_now) {
            self.settled = None;
        }
        // The brush's bubble rises in when a stretch is picked with the pointer; picked from
        // the keyboard it is simply there.
        let bubbled = {
            let m = self.model.read(cx);
            m.brush.is_some() && m.history_of(m.chart_span()).is_some() && self.drag.is_none()
        };
        let bubble_v = motion::tween_unless(
            window,
            cx,
            "hero-bubble",
            if bubbled { 1. } else { 0. },
            motion::POP_IN,
            self.cursor.is_some(),
        );
        let w = self.width();
        let (n, wc) = self.grid();

        // Everything read from the model, so the digits below can borrow the app.
        let m = self.model.read(cx);
        let mode = m.mode;
        // One list with Air on: a switch in the speed tile tells what the tiles speak of.
        let switch = m.merged() && m.air_on();
        // The user's tiles of this tab; without the speed tile the others share its room.
        let order = m.prefs.layout.tablo.tiles_of(mode);
        let stretch = !order.contains(&Tile::Speed);
        let small = if stretch { TILE_W } else { small_w(self.row_w.get()) };
        let sized = move |d: Div| {
            if stretch {
                d.flex_1().min_w(px(TILE_W))
            } else {
                d.w(px(small))
            }
        };
        let span = m.chart_span();
        let history: Option<&History> = m.history_of(span);
        self.end = history.map_or_else(now_unix, |h| h.end_unix);
        self.span = span;
        let end = self.end;
        let axis = Axis::new(span, end, wc);
        let start = axis.start;

        let series: &[u64] = match (history, mode) {
            (Some(h), Kind::Air) => &h.air_up,
            (Some(h), Kind::Intake) => &h.down,
            (None, _) => &[],
        };
        let disk: Option<&[u64]> = match (history, mode) {
            (Some(h), Kind::Intake) => Some(&h.disk),
            _ => None,
        };
        let secs: &[u32] = history.map_or(&[], |h| &h.secs);
        let cols = columns(series, secs, axis.total, n);
        let top = cols.iter().flatten().fold(0f64, |a, &b| a.max(b));
        let has_data = top > 0.;
        // A long chart's column is an average of hours: the peak is the fastest ten seconds.
        let peaks: &[u64] = match (history, mode) {
            (Some(h), Kind::Air) => &h.peak_air_up,
            (Some(h), Kind::Intake) => &h.peak_down,
            (None, _) => &[],
        };
        let fastest = peaks.iter().copied().max().unwrap_or(0).max(top as u64);
        let peak = top.max(64. * 1024.);

        let snap = m.snap.as_deref();
        let link_up = snap.is_some_and(|s| s.link.is_up());
        let spans = if mode == Kind::Air {
            lost_spans(&m.events, end, link_up)
        } else {
            Vec::new()
        };
        // Red where the adapter was gone for most of the column; ▲ tells of the shorter losses.
        let lost: Vec<bool> = (0..n)
            .map(|c| {
                let (from, to) = (axis.column(c, n), axis.column(c + 1, n));
                let gone: u64 = spans
                    .iter()
                    .map(|&(a, b)| (b + 1).min(to).saturating_sub(a.max(from)))
                    .sum();
                gone * 2 > to - from && cols[c].is_some()
            })
            .collect();

        let kind_of = |h: &str| m.kind_of(h);
        let marks: Vec<EngineEvent> = m
            .events
            .iter()
            .filter(|e| {
                let passing = || {
                    let lasted = spans.iter().find(|s| s.0 == e.at_unix).map(|s| s.1 - s.0);
                    far(span)
                        && e.kind == EventKind::AdapterLost
                        && lasted.is_some_and(|secs| secs < LONG_LOSS)
                };
                e.at_unix >= start
                    && marked(mode, span, e.kind)
                    && event_for(e, mode, kind_of)
                    && !passing()
            })
            .cloned()
            .collect();
        // A label shows on hover only: the tiles beside the chart have no room for one that
        // stays (the adapter tile tells about the latest loss in words).
        let sign = mark_side(window.scale_factor());
        let places: Vec<(f32, EventTone)> = marks
            .iter()
            .map(|e| (axis.x_of(e.at_unix), event_tone(e)))
            .collect();
        let groups = signs(&places, if far(span) { MARK_FAR } else { MARK_DISC });
        // Over a sign its own label speaks: the column's tip would lie across it.
        let on_mark = self.hover_mark.is_some_and(|(at, i)| {
            groups.get(i).is_some_and(|g| marks[g[0]].at_unix == at)
        });
        let mark_els: Vec<AnyElement> = groups
            .iter()
            .enumerate()
            .map(|(i, group)| {
                let told: Vec<&EngineEvent> = group.iter().map(|&k| &marks[k]).collect();
                let (head, x) = (told[0], places[group[0]].0);
                let show = self.hover_mark == Some((head.at_unix, i));
                // Where a click leads: a torrent's journal, or the window's.
                let to_torrent = m.journal_of(head).is_some();
                event_mark(&told, span, i, x, show, to_torrent, sign, &p, cx)
            })
            .collect();

        let band = match (self.drag, m.brush) {
            (Some((x0, x1)), _) => Some((x0.min(x1), x0.max(x1))),
            (None, Some(b)) => Some((axis.x_of(b.from), axis.x_of(b.to))),
            _ => None,
        };
        let bubble = match (m.brush, band, history, self.drag) {
            (Some(b), Some(band), Some(h), None) => {
                // The window's edges, as the chart counts its own width.
                let left = crate::chrome::inside(self.bounds.get().origin, window).x.as_f32();
                let room = (8. - left, crate::chrome::room(window).width.as_f32() - left - 8.);
                Some(bubble(
                    b,
                    span,
                    band,
                    room,
                    &axis,
                    Counted { secs: &h.secs, series, disk },
                    mode,
                    m.shares.as_deref(),
                    bubble_v,
                    window,
                    &p,
                ))
            }
            _ => None,
        };

        let cursor_x = self.cursor.map(|c| axis.x_of(end.saturating_sub(c)));
        // A menu over the chart has the pointer to itself.
        let pointer = self
            .hover
            .or(cursor_x)
            .filter(|x| !on_mark && self.menu.is_none() && *x >= 0. && *x < wc);
        let hover_col = pointer.map(|x| ((x / pitch).floor() as usize).min(n - 1));
        let tip_el = match (pointer, hover_col, self.drag, history) {
            (Some(x), Some(c), None, Some(h)) => {
                let of = Counted { secs: &h.secs, series, disk };
                Some((x, readout_at(of, span, &cols, &axis, x, c)))
            }
            _ => None,
        };

        let value = snap.map_or(0, |s| speed_now(s, mode));
        let (num, unit) = parts_of(value);

        let list = m.torrents_of(mode);
        let day = m.daily.iter().find(|d| d.date == today_key());
        let today = day.map_or(0, |d| if mode == Kind::Air { d.air_up() } else { d.down });
        let (today_num, today_unit) = split_unit(bytes(today));
        let week = glance::week(&m.daily, crate::clock::local().date_naive(), mode == Kind::Air);
        // What went out over the time of the big chart, in the columns that fit a small tile.
        let up: &[u64] = history.map_or(&[], |h| &h.up);
        let up_cols = columns(up, secs, axis.total, ((small_room(small) / pitch) as usize).max(8));
        let up_sum: u64 = up.iter().sum();

        let session_down = (mode == Kind::Intake && !snap.is_some_and(|s| s.intake_link.is_up()))
            .then(|| match snap.map(|s| &s.intake_link) {
                Some(IntakeLink::Error { reason }) => Lf!(
                    "The download session stopped: {reason}. BoltTorrent retries by itself.",
                    "Сессия загрузок остановилась: {reason}. BoltTorrent повторит сам.",
                    // The engine's reason in the reader's words, after the colon.
                    reason = after_colon(&engine_text(reason)),
                ),
                _ => match snap.and_then(|s| s.startup.as_ref()) {
                    Some(st) => crate::present::startup_text(st),
                    None => L("Starting the download session…", "Запускаем сессию загрузок…")
                        .to_owned(),
                },
            });

        let smalls = match mode {
            Kind::Intake => {
                // The upload tile sums what the list shows: in the one list, both networks.
                let all = m.list_torrents();
                Smalls::Intake {
                    up_bps: all.iter().map(|t| t.up_bps).sum(),
                    seeding: all
                        .iter()
                        .filter(|t| t.state == StateName::Seeding)
                        .count(),
                    queue: Queue::of(list.iter().copied()),
                    at_once: snap.map_or(3, |s| s.settings.max_active_downloads),
                    after: m.app.as_ref().map_or(AfterDone::Nothing, |a| a.after_done),
                }
            }
            Kind::Air => {
                let now = now_unix();
                let adapter_name = m
                    .adapter_name()
                    .unwrap_or_else(|| L("Adapter", "Адаптер").to_owned());
                let adapter = match snap.map(|s| (&s.link, &s.air_reach)) {
                    Some((
                        Link::Up {
                            adapter, address, ..
                        },
                        reach,
                    )) => {
                        let back = m
                            .events
                            .iter()
                            .filter(|e| e.kind == EventKind::AdapterBack)
                            .max_by_key(|e| e.at_unix);
                        let loss = back.and_then(|b| {
                            m.events
                                .iter()
                                .filter(|e| {
                                    e.kind == EventKind::AdapterLost && e.at_unix <= b.at_unix
                                })
                                .max_by_key(|e| e.at_unix)
                                .map(|l| (l.at_unix, b.at_unix))
                        });
                        let unreachable = reach.incoming == 0
                            && reach
                                .up_since_unix
                                .is_some_and(|t| now.saturating_sub(t) > 600)
                            && list.iter().any(|t| t.state == StateName::Seeding);
                        let mut brief = None;
                        let note = if unreachable {
                            brief = Some(L("Nobody came in ›", "Входящих нет ›").to_owned());
                            Some(
                                L(
                                    "No peer has connected in yet. Why?",
                                    "Ни один пир ещё не подключился. Почему?",
                                )
                                .to_owned(),
                            )
                        } else if let Some((lost_at, back_at)) = loss {
                            let lasted = duration(back_at.saturating_sub(lost_at).max(1));
                            brief = Some(Lf!("Lost for {lasted}", "Пропадал на {lasted}"));
                            // The clock for today, the date for an older day.
                            let at = since(lost_at, now);
                            let today = at == clock(lost_at, false);
                            Some(match today {
                                true => Lf!(
                                    "Lost for {lasted} at {at}, back by itself",
                                    "Пропадал на {lasted} в\u{a0}{at}, вернулся сам",
                                ),
                                false => Lf!(
                                    "Lost for {lasted} on {at}, back by itself",
                                    "Пропадал на {lasted} {at}, вернулся сам",
                                ),
                            })
                        } else {
                            reach.up_since_unix.map(|t| {
                                Lf!("Steady since {when}", "Без сбоев с {when}", when = since(t, now))
                            })
                        };
                        AdapterInfo {
                            sub: format!("{} · {address}", adapter.to_uppercase()),
                            up: Some(true),
                            status: L("Up · kill switch on", "Работает · с защитой")
                                .to_owned(),
                            note,
                            brief,
                            warn: unreachable,
                            incoming: reach.incoming,
                            pick: false,
                        }
                    }
                    // A first start without an adapter: nothing went, so nothing comes back.
                    Some((Link::Waiting { .. }, reach)) if m.needs_adapter() => AdapterInfo {
                        sub: "VPN".to_owned(),
                        up: Some(false),
                        status: L("No adapter chosen", "Адаптер не выбран").to_owned(),
                        // The bar over the list says what it is for.
                        note: None,
                        brief: None,
                        warn: false,
                        incoming: reach.incoming,
                        pick: true,
                    },
                    Some((Link::Waiting { .. }, reach)) => {
                        // A loss it has not come back from (`health::losses`), not just the
                        // last one in the journal.
                        let gone = snap
                            .and_then(|s| crate::health::losses(&m.events, s).pop())
                            .filter(|l| l.gone)
                            .map(|l| duration(now.saturating_sub(l.at)));
                        AdapterInfo {
                            sub: Lf!("{name} · NOT FOUND", "{name} · НЕ НАЙДЕН", name = adapter_name.to_uppercase()),
                            up: Some(false),
                            status: L("No adapter · Air stopped", "Адаптера нет · Эфир стоит")
                                .to_owned(),
                            brief: gone.as_ref().map(|a| Lf!("Gone for {a}", "Нет уже {a}")),
                            // Two lines at the most: the tile's footer stays on the row's line.
                            note: Some(match gone {
                                Some(a) => Lf!(
                                    "Gone for {a}; resumes when it is back",
                                    "Нет уже {a}. Вернётся\u{a0}— продолжим",
                                ),
                                None => Lf!(
                                    "Resumes when it is back",
                                    "Вернётся\u{a0}— продолжим",
                                ),
                            }),
                            warn: false,
                            incoming: reach.incoming,
                            // If it does not come back by itself: where to choose another.
                            pick: true,
                        }
                    }
                    _ => AdapterInfo {
                        sub: adapter_name.to_uppercase(),
                        up: None,
                        status: L("Checking…", "Проверка…").to_owned(),
                        note: None,
                        brief: None,
                        warn: false,
                        incoming: 0,
                        pick: false,
                    },
                };
                let size: u64 = list.iter().map(|t| t.total_bytes).sum();
                let sent: u64 = list.iter().map(|t| t.uploaded_bytes).sum();
                Smalls::Air {
                    adapter,
                    copies: (size > 0).then_some((sent, size)),
                }
            }
        };

        // ---- the elements ---------------------------------------------------------------

        let panel_off = p.text.opacity(if p.dark { 0.055 } else { 0.07 });
        let big = figure(
            "hero-led",
            &num,
            big_size(),
            if value > 0 { p.text } else { p.faint },
            window,
            cx,
        );
        // The tip's place: it begins at the pointer and never leaves the chart.
        let tip_el = tip_el.map(|(x, text)| {
            let chip = text_width(window, &text, theme::fs(11.5), FontWeight::MEDIUM) + 16.;
            ((x - 6.).min(wc - chip).max(0.), text)
        });
        let ink = if today > 0 { p.text } else { p.faint };
        let today_led = figure("hero-today", &today_num, small_size(), ink, window, cx);

        let scene = Scene {
            cols,
            peak,
            empty: !has_data,
            lost,
            hover: hover_col,
            pitch,
            on: p.text,
            off: panel_off,
            hot: p.k,
            red: p.red,
        };
        let bounds_cell = self.bounds.clone();
        let weak = cx.entity().downgrade();
        let graph = canvas(
            {
                let weak = weak.clone();
                move |bounds, window, _| {
                    bounds_cell.set(bounds);
                    // The marks were placed for another width: draw once more.
                    if (bounds.size.width.as_f32() - w).abs() > 0.5 {
                        window.on_next_frame(move |_, cx| {
                            let _ = weak.update(cx, |_, cx| cx.notify());
                        });
                    }
                }
            },
            move |bounds, (), window, _| {
                paint_columns(&scene, bounds, window);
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

        let chart = div()
            .id("hero-chart")
            .debug_selector(|| "hero-chart".into())
            .relative()
            .h(px(chart_h()))
            .w_full()
            .flex_shrink_0()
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
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, e: &MouseDownEvent, window, cx| {
                    this.tile_menu(Tile::Speed, e.position, window, cx);
                    window.prevent_default();
                }),
            )
            .child(graph)
            .children(mark_els)
            .when_some(band, |el, (a, b)| {
                el.child(
                    div()
                        .absolute()
                        .top(px(MARKS_H - 3.))
                        .bottom(px(-3.))
                        .left(px(a))
                        .w(px((b - a).max(1.)))
                        .rounded(theme::r(3.))
                        .bg(p.text.opacity(0.07))
                        .border_l_1()
                        .border_r_1()
                        .border_color(p.text.opacity(0.45)),
                )
            })
            .when_some(tip_el, |el, (x, text)| {
                let chip = div()
                    .debug_selector(|| "hero-tip".to_owned())
                    .absolute()
                    .bottom(px(chart_h() + 4.))
                    .px(px(7.))
                    .py(px(2.))
                    .rounded(theme::r(6.))
                    .bg(p.menu)
                    .border_1()
                    .border_color(p.line_2)
                    .text_size(theme::fs(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text)
                    .whitespace_nowrap()
                    .child(text);
                el.child(deferred(chip.left(px(x))).with_priority(1))
            })
            .children(bubble.map(|b| deferred(b).with_priority(2)));

        let title = if mode == Kind::Air {
            L("Upload", "Отдача")
        } else {
            L("Download", "Приём")
        };
        // Beside the title: whole or not at all. The chart below is as wide as this line.
        let mut beside = w - text_width(window, title, theme::fs(12.5), FontWeight::SEMIBOLD) - 16.;
        let caption = if self.cursor.is_some() {
            let hint = L(
                "← → time · Shift to select · Esc to clear",
                "← → время · Shift — выделить · Esc — снять",
            );
            let clear = L("Esc to clear", "Esc — снять");
            Some(first_that_fits(window, &[hint, clear], 11.5, FontWeight::NORMAL, beside).to_owned())
        } else {
            // The last pixels are the layout's rounding.
            beside -= 8. + 3. + SPAN_REST + text_width(window, span_short(span), theme::fs(11.5), FontWeight::NORMAL);
            has_data
                .then(|| Lf!("peak {speed}", "пик {speed}", speed = speed(fastest)))
                .filter(|c| figures_width(window, c, theme::fs(11.5), FontWeight::NORMAL) <= beside)
        };
        let span_button = self.cursor.is_none().then(|| self.span_button(span, &p, cx));
        let main = tile(&p)
            .flex_1()
            .min_w(px(250.))
            .child(
                tile_head(title, None, true, &p)
                .children(span_button)
                .children(caption.map(|text| {
                    div()
                        .text_size(theme::fs(11.5))
                        .text_color(p.text_3)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(text)
                })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(readout(big, unit, big_size(), &p))
                    .when(switch, |d| {
                        d.child(div().flex_1()).child(kind_switch(mode, &p, cx))
                    }),
            )
            .child(div().flex_1())
            .child(match session_down {
                Some(msg) => div()
                    .h(px(chart_h()))
                    .flex()
                    .items_end()
                    .text_size(theme::fs(12.))
                    .text_color(p.red)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(msg)
                    .into_any_element(),
                None => chart.into_any_element(),
            })
            // Tab is on the chart: ← and → walk along it, and then its cursor shows where.
            .children(
                theme::list_wash(
                    focused && window.last_input_was_keyboard() && self.cursor.is_none(),
                )
                .map(|d| d.rounded(theme::r(16.))),
            );

        let sent = if mode == Kind::Air {
            L("sent since midnight", "отдано с полуночи")
        } else {
            L("received since midnight", "скачано с полуночи")
        };
        let short = L("since midnight", "с полуночи");
        let sent = first_that_fits(window, &[sent, short], 11.5, FontWeight::NORMAL, small_room(small));
        let today_tile = tile(&p)
            .map(sized)
            .flex_shrink_0()
            .child(tile_head(
                L("Today", "Сегодня"),
                Some((sent.to_owned(), false)),
                false,
                &p,
            ))
            .child(readout(today_led, today_unit, small_size(), &p))
            .child(
                // As high as the columns of the tiles beside it.
                div()
                    .id("hero-days")
                    .debug_selector(|| "hero-days".into())
                    .mt_auto()
                    .h(px(bars_h()))
                    .rounded(theme::r(4.))
                    .cursor_pointer()
                    .key_stop()
                    .child(glance::week_columns(&week, panel_off, &p))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.open_stats(cx));
                    })),
            );

        let smalls: Vec<(Tile, AnyElement)> = match smalls {
            Smalls::Intake {
                up_bps,
                seeding,
                queue,
                at_once,
                after,
            } => {
                let (up_num, up_unit) = parts_of(up_bps);
                let up_led = figure(
                    "hero-up",
                    &up_num,
                    small_size(),
                    if up_bps > 0 { p.text } else { p.faint },
                    window,
                    cx,
                );
                // Big text or a narrow font: the unit keeps its first word rather than running
                // into the tile's edge. Without a time there is a word in the figure's place.
                let left = match queue.left() {
                    Some((num, [unit, short])) => {
                        let fits = readout_width(window, &num, unit) <= small_room(small);
                        let led = figure("hero-eta", &num, small_size(), p.text, window, cx);
                        readout(led, if fits { unit } else { short }, small_size(), &p)
                    }
                    None => div()
                        .h(theme::fs(small_size()))
                        .flex()
                        .items_center()
                        .whitespace_nowrap()
                        .text_size(theme::fs(15.))
                        .line_height(theme::fs(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_2)
                        .child(queue.word()),
                };
                let up_tile = tile(&p)
                    .map(sized)
                    .flex_shrink_0()
                    .child(tile_head(
                        L("Upload", "Отдача"),
                        Some((
                            Lf!(
                                "{seeding} seeding",
                                "{ru_word} {seeding}",
                                ru_word = plural(seeding as u64, ["", ""], ["раздаётся", "раздаются", "раздаются"]),
                            ),
                            false,
                        )),
                        false,
                        &p,
                    ))
                    .child(readout(up_led, up_unit, small_size(), &p))
                    .child({
                        let sum = bytes(up_sum);
                        let hint = Lf!(
                            "{period}: {sum} sent",
                            "{period}: отдано {sum}",
                            period = span_short(span),
                        );
                        let peak = up_cols.iter().flatten().fold(64. * 1024., |a: f64, &b| a.max(b));
                        div()
                            .id("hero-up-chart")
                            .mt_auto()
                            .tooltip(tip(hint))
                            .child(glance::flow(up_cols, peak, p.text, panel_off).w_full().h(px(bars_h())))
                    });
                let [caption, short] = queue.captions(at_once);
                let words = [caption.as_str(), short.as_str()];
                let caption = first_that_fits(window, &words, 11.5, FontWeight::NORMAL, small_room(small));
                let armed = after != AfterDone::Nothing;
                let queue_tile = tile(&p)
                    .map(sized)
                    .flex_shrink_0()
                    .child(tile_head(
                        L("Queue", "Очередь"),
                        Some((caption.to_owned(), false)),
                        false,
                        &p,
                    ))
                    .child(left)
                    .child(div().mt_auto())
                    .children(queue.progress().map(|(share, hint)| {
                        div()
                            .id("hero-queue-bar")
                            .py(px(1.))
                            .tooltip(tip(hint))
                            .child(meters::meter(share, 6., p.text, p.piece_miss).w_full())
                    }))
                    .child(
                        // Quiet while nothing is to happen, in full ink once something is.
                        div()
                            .flex()
                            .items_center()
                            .gap(px(3.))
                            .text_size(theme::fs(11.5))
                            .whitespace_nowrap()
                            .text_color(if armed { p.text } else { p.text_2 })
                            .when(armed, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(after_label(after))
                            .child(theme::svg_icon_inherit("chevron-down", 12.))
                            .id("hero-after")
                            .debug_selector(|| "hero-after".into())
                            .cursor_pointer()
                            .key_stop()
                            .hover(|s| s.text_color(p.text))
                            .active(|s| s.text_color(p.text).opacity(0.7))
                            // The hint would cover the menu it opens.
                            .when(self.menu.is_none(), |d| {
                                d.tooltip(tip(L(
                                    "What happens when the queue is done",
                                    "Что сделать, когда очередь скачается",
                                )))
                            })
                            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                this.after_menu(ev.position(), after, window, cx);
                            })),
                    );
                vec![
                    (Tile::Upload, up_tile.into_any_element()),
                    (Tile::Queue, queue_tile.into_any_element()),
                ]
            }
            Smalls::Air {
                adapter,
                copies,
            } => {
                let given = copies.map(|(sent, size)| sent as f64 / size as f64);
                let (copies_num, copies_unit) = match given {
                    Some(c) => split_sign(&crate::format::ratio(c)),
                    None => ("—".to_owned(), String::new()),
                };
                let copies_led = figure(
                    "hero-copies",
                    &copies_num,
                    small_size(),
                    if copies.is_some() { p.text } else { p.faint },
                    window,
                    cx,
                );
                let dot_c = match adapter.up {
                    Some(true) => p.k,
                    Some(false) => p.red,
                    None => p.text_3,
                };
                let warn = adapter.warn;
                // The status on one line when it fits; else it breaks where its «·» is, each part
                // on a line of its own, never a word left alone on the second.
                let status_room = small_room(small) - 6. - 7.;
                let status_lines: Vec<String> = if text_width(
                    window,
                    &adapter.status,
                    theme::fs(12.),
                    FontWeight::SEMIBOLD,
                ) <= status_room
                {
                    vec![adapter.status.clone()]
                } else {
                    adapter.status.split(" · ").map(str::to_owned).collect()
                };
                // The road of copies, for all the torrents together: to the next milestone.
                let road = copies.zip(given).and_then(|((sent, size), c)| {
                    let at = Place::of(c);
                    let m = at.next?;
                    let left = crate::format::bytes(left_to(m, size, sent));
                    let to = Lf!("to {ratio}", "до {ratio}", ratio = mile(m));
                    let left = Lf!("{left} more", "ещё {left}");
                    Some(
                        div()
                            .mt_auto()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(meters::road(&at, 8., 6., &p).w_full())
                            .child(tile_foot(&to, left, false, &p)),
                    )
                });
                // Tighter than the other tiles: a lost adapter needs two lines of status and two
                // of note. Bigger text leaves the note fewer lines (the tile does not grow): what
                // it may take is the tile's height less its padding and hairline, the head, the
                // status, the foot and the gaps (GPUI's line height is 1.618 where none is set).
                let s = theme::fs(16.).as_f32() / 16.;
                let used = 2. * 12. + 2. + 3. * 4. + 2. + 1.
                    + s * ((12.5 + 10.5) * 1.618 + status_lines.len() as f32 * 15. + 11. * 1.618);
                let fit = ((h() - used) / (13.5 * s)).floor().clamp(0., 2.) as usize;
                // A warning keeps a line (it says why to press the tile); the foot gives way.
                let squeezed = warn && fit == 0 && adapter.note.is_some();
                let note_lines = if squeezed { 1 } else { fit };
                // One line rarely has the room for a sentence: it says the same in a few words, and
                // the tooltip has it whole.
                let fits = adapter.note.as_ref().is_none_or(|n| {
                    figures_width(window, n, theme::fs(11.), FontWeight::NORMAL) <= small_room(small)
                });
                let brief = adapter.brief.clone().filter(|_| note_lines == 1 && !fits);
                // A note with no room at all is the status's tooltip.
                let note_tip = adapter.note.clone().filter(|_| note_lines == 0);
                let adapter_tile =
                    tile(&p)
                        .map(sized)
                        .id("hero-adapter")
                        .debug_selector(|| "hero-adapter".into())
                        .flex_shrink_0()
                        .gap(px(4.))
                        // The whole tile asks «why»: it opens «Здоровье Эфира».
                        .when(!unset, |d| {
                            d.cursor_pointer()
                                .key_stop()
                                .hover(|s| s.border_color(p.line_2))
                                .on_click(cx.listener(|this, e: &ClickEvent, _, cx| {
                                    // Its title drags the tile: where it is let go is no click.
                                    if !dragged(e) {
                                        this.model.update(cx, |m, cx| m.open_health(true, cx));
                                    }
                                }))
                        })
                        .child(tile_head(
                            L("Adapter", "Адаптер"),
                            Some((adapter.sub, true)),
                            false,
                            &p,
                        ))
                        .child(
                            div()
                                .id("hero-adapter-status")
                                .when_some(note_tip, |d, n| d.tooltip(tip(n)))
                                .mt(px(2.))
                                .flex()
                                .items_start()
                                .gap(px(7.))
                                .child(
                                    div().h(px(15.)).flex().items_center().child(
                                        motion::status_dot(6., dot_c, adapter.up == Some(true)),
                                    ),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(theme::fs(12.))
                                        .line_height(theme::fs(15.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if adapter.up == Some(false) {
                                            p.red
                                        } else {
                                            p.text
                                        })
                                        .children(status_lines.into_iter().map(|l| div().child(l))),
                                ),
                        )
                        .children(adapter.note.filter(|_| note_lines > 0).map(|n| {
                            // Cut with "…" to its lines; the tooltip has it whole.
                            div()
                                .id("hero-adapter-note")
                                .text_size(theme::fs(11.))
                                .line_height(theme::fs(13.5))
                                .line_clamp(note_lines)
                                .text_ellipsis()
                                .tooltip(tip(n.clone()))
                                .text_color(if warn { p.amber } else { p.text_2 })
                                // «Почему?»: the tile's own click answers it.
                                .when(warn, |d| d.underline())
                                .child(brief.unwrap_or(n))
                        }))
                        .when(!squeezed && !adapter.pick, |d| {
                            d.child(tile_foot(
                                L("reached by", "входящих"),
                                adapter.incoming.to_string(),
                                false,
                                &p,
                            ))
                        })
                        // No one comes in without an adapter: the foot leads to where another
                        // one is chosen, the first row of Settings → Network.
                        .when(adapter.pick, |d| {
                            d.child(
                                div()
                                    .id("hero-adapter-pick")
                                    .mt_auto()
                                    .text_size(theme::fs(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .whitespace_nowrap()
                                    .cursor_pointer()
                                    .key_stop()
                                    .hover(|s| s.underline())
                                    .tooltip(tip(L(
                                        "Settings → Network → Adapter",
                                        "Настройки → Сеть → Адаптер",
                                    )))
                                    .child(L("Choose the adapter ›", "Выбрать адаптер ›"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.model.update(cx, |m, cx| m.pick_adapter(cx));
                                    })),
                            )
                        });
                let copies_tile = tile(&p)
                    .map(sized)
                    .flex_shrink_0()
                    .child(tile_head(
                        L("Copies", "Копии"),
                        Some((L("given away in all", "отдано всего").to_owned(), false)),
                        false,
                        &p,
                    ))
                    .child(readout(copies_led, copies_unit, small_size(), &p))
                    .children(road);
                vec![
                    (Tile::Adapter, adapter_tile.into_any_element()),
                    (Tile::Copies, copies_tile.into_any_element()),
                ]
            }
        };

        // The tiles in the user's order.
        let mut els: Vec<(Tile, AnyElement)> = smalls;
        els.push((Tile::Speed, main.into_any_element()));
        els.push((Tile::Today, today_tile.into_any_element()));
        let mut placed = Vec::new();
        for t in fitting(&order, self.row_w.get()).iter() {
            if let Some(pos) = els.iter().position(|(x, _)| x == t) {
                let (_, el) = els.swap_remove(pos);
                placed.push(self.place_tile(*t, el, stretch, cx));
            }
        }
        let menu = self.menu_layer(menu_v);
        // The row's width, measured as it is painted: when it changes, the tiles that fit are
        // counted again on the next frame.
        let row_cell = self.row_w.clone();
        let row_weak = cx.entity().downgrade();
        let measure = canvas(
            move |bounds, window, _| {
                let w = bounds.size.width.as_f32();
                if (row_cell.get() - w).abs() > 0.5 {
                    row_cell.set(w);
                    window.on_next_frame(move |_, cx| {
                        let _ = row_weak.update(cx, |_, cx| cx.notify());
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        div()
            .id("hero")
            .track_focus(&self.focus)
            .relative()
            .flex()
            .gap(px(TILE_GAP))
            .h(px(h()))
            .w_full()
            .flex_shrink_0()
            .font_features(theme::tnum())
            .child(measure)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.key(e, cx)))
            .on_action(cx.listener(|this, _: &CloseTop, window, cx| {
                if this.close_menu(window, cx) {
                    return;
                }
                let brushed = this.model.read(cx).brush.is_some();
                if brushed || this.anchor.is_some() {
                    this.anchor = None;
                    this.model.update(cx, |m, cx| m.set_brush(None, cx));
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
            .on_drop(cx.listener(|this, m: &TileMove, _, cx| this.drop_tile(m.0, cx)))
            .children(placed)
            .children(menu)
            .into_any_element()
    }
}
