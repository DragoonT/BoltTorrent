//! The table of torrents (`.t-cols` of variant A): # | name | size | progress | status | seeds |
//! peers | down | up | left | ratio. A header sorts by its column and turns the order round on
//! a second click; rows are picked with a click, Ctrl, Shift and the keys of Tablo's list; the
//! row menu is Tablo's, in a gpui-component popup. Narrow windows let the less important
//! columns go, down to the 960 px minimum.

use std::cmp::Ordering;

use gpui_kit::component::{
    Icon,
    menu::{PopupMenu, PopupMenuItem},
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, DismissEvent, Div, Focusable as _, FontWeight,
    InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Pixels,
    Point, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{ContentHint, Kind, StateName, Torrent},
    format::{bytes, speed},
    i18n::{L, Lang, lang},
    model::{Gate, SortKey},
    motion,
    theme::{self, Palette},
    views::list::{
        self as tablo,
        menu::{Entry, Pick, RowAct, row_menu},
        sort::{cmp_names, order_key, share_of, sorted},
    },
};

use super::{
    ClassicView, Frame, LIST, RowMenu, anim, row_actions,
    ui::{self, cat_color, look_of, short_eta, tok, two},
};

pub const HEAD_H: f32 = 32.;
pub const ROW_H: f32 = 34.;
const GAP: f32 = 8.;
const PAD: f32 = 12.;
/// The name keeps at least this much before other columns go.
const NAME_MIN: f32 = 150.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Col {
    Num,
    Name,
    Size,
    Progress,
    Status,
    Seeds,
    Peers,
    Down,
    Up,
    Eta,
    Ratio,
}

impl Col {
    const ALL: [Col; 11] = [
        Col::Num,
        Col::Name,
        Col::Size,
        Col::Progress,
        Col::Status,
        Col::Seeds,
        Col::Peers,
        Col::Down,
        Col::Up,
        Col::Eta,
        Col::Ratio,
    ];

    /// The columns a narrowing window lets go of, first to go first.
    const DROP: [Col; 5] = [Col::Ratio, Col::Peers, Col::Seeds, Col::Eta, Col::Num];

    /// The concept's grid widths; the name takes what is left.
    fn width(self) -> f32 {
        match self {
            Col::Num => 22.,
            Col::Name => 0.,
            Col::Size => 66.,
            Col::Progress => 128.,
            Col::Status => 104.,
            Col::Seeds => 62.,
            Col::Peers => 56.,
            Col::Down => 74.,
            Col::Up => 68.,
            Col::Eta => 66.,
            Col::Ratio => 44.,
        }
    }

    fn right(self) -> bool {
        matches!(
            self,
            Col::Size | Col::Seeds | Col::Peers | Col::Down | Col::Up | Col::Eta | Col::Ratio
        )
    }

    fn label(self) -> &'static str {
        match self {
            Col::Num => "#",
            Col::Name => L("Name", "Название"),
            Col::Size => L("Size", "Размер"),
            Col::Progress => L("Progress", "Прогресс"),
            Col::Status => L("Status", "Статус"),
            Col::Seeds => L("Seeds", "Сиды"),
            Col::Peers => L("Peers", "Пиры"),
            Col::Down => L("Down", "Приём"),
            Col::Up => L("Up", "Отдача"),
            Col::Eta => L("ETA", "Осталось"),
            Col::Ratio => L("Ratio", "Рейт."),
        }
    }

    /// Big numbers first on the first click.
    fn first_desc(self) -> bool {
        matches!(
            self,
            Col::Size | Col::Progress | Col::Seeds | Col::Peers | Col::Down | Col::Up | Col::Ratio
        )
    }

    /// An order that speeds do not move; the others are worked out again every few seconds.
    fn steady(self) -> bool {
        matches!(self, Col::Num | Col::Name | Col::Size | Col::Status)
    }
}

/// The columns that fit in a table `width` wide.
pub fn columns(width: f32) -> Vec<Col> {
    let mut cols: Vec<Col> = Col::ALL.to_vec();
    let fixed = |cols: &[Col]| {
        cols.iter().map(|c| c.width()).sum::<f32>()
            + GAP * (cols.len().saturating_sub(1)) as f32
            + 2. * PAD
    };
    for c in Col::DROP {
        if width - fixed(&cols) >= NAME_MIN {
            break;
        }
        cols.retain(|x| *x != c);
    }
    cols
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sort {
    pub col: Col,
    pub desc: bool,
}

impl Default for Sort {
    fn default() -> Self {
        Sort {
            col: Col::Num,
            desc: false,
        }
    }
}

impl Sort {
    /// A click on a header: the same column turns round, another starts its own way.
    fn click(self, col: Col) -> Sort {
        if self.col == col {
            Sort {
                col,
                desc: !self.desc,
            }
        } else {
            Sort {
                col,
                desc: col.first_desc(),
            }
        }
    }
}

fn size_of(t: &Torrent) -> u64 {
    match t.kind {
        Kind::Intake => t.selected_bytes,
        Kind::Air => t.total_bytes,
    }
}

/// Connected seeds (peers with every piece) and the swarm's seeds as the tracker counts them.
/// The connected count is known only when the peer list covers every connection and each
/// peer's share: a partial list would call most seeds leeches.
pub fn seeds(t: &Torrent) -> (Option<u32>, Option<u32>) {
    let whole =
        t.peers.len() as u32 >= t.peers_connected && t.peers.iter().all(|p| p.progress.is_some());
    let n = whole.then(|| {
        t.peers
            .iter()
            .filter(|p| p.progress.is_some_and(|x| x >= 0.999))
            .count() as u32
    });
    (n, t.seeders)
}

/// Connected peers that are not known seeds, and the swarm's downloaders.
pub fn leeches(t: &Torrent) -> (u32, Option<u32>) {
    let known_seeds = seeds(t).0.unwrap_or(0);
    (t.peers_connected.saturating_sub(known_seeds), t.leechers)
}

fn eta(t: &Torrent) -> Option<u64> {
    t.eta_secs
        .filter(|_| t.state == StateName::Downloading && t.down_bps > 0)
}

/// Where a state stands when the table is sorted by status: busy first, trouble last.
fn rank(t: &Torrent) -> u8 {
    match t.state {
        StateName::Downloading => 0,
        StateName::Seeding => 1,
        StateName::Checking => 2,
        StateName::Queued => 3,
        StateName::WaitingAdapter | StateName::WaitingNetwork => 4,
        StateName::Paused => 5,
        StateName::Done => 6,
        StateName::Error => 7,
    }
}

fn cmp(col: Col, a: &Torrent, b: &Torrent) -> Ordering {
    let f = |x: f64, y: f64| x.partial_cmp(&y).unwrap_or(Ordering::Equal);
    match col {
        Col::Num => Ordering::Equal,
        Col::Name => cmp_names(&a.name, &b.name, true),
        Col::Size => size_of(a).cmp(&size_of(b)),
        Col::Progress => f(share_of(a).0, share_of(b).0),
        Col::Status => rank(a).cmp(&rank(b)),
        Col::Seeds => seeds(a).cmp(&seeds(b)),
        Col::Peers => leeches(a).cmp(&leeches(b)),
        Col::Down => a.down_bps.cmp(&b.down_bps),
        Col::Up => a.up_bps.cmp(&b.up_bps),
        Col::Eta => eta(a).unwrap_or(u64::MAX).cmp(&eta(b).unwrap_or(u64::MAX)),
        Col::Ratio => f(crate::present::copies(a), crate::present::copies(b)),
    }
}

/// The rows in the order of `sort`; ties keep the engine's order (`base`).
pub fn order<'a>(base: &[&'a Torrent], sort: Sort) -> Vec<&'a Torrent> {
    let mut v = base.to_vec();
    v.sort_by(|a, b| cmp(sort.col, a, b));
    if sort.desc {
        v.reverse();
    }
    v
}

/// "64.2%" / "64,2 %": one decimal while it moves.
fn pct(f: f64) -> String {
    let p = (f.clamp(0., 1.) * 100.).max(0.);
    let sign = match lang() {
        Lang::En => "%",
        Lang::Ru => " %",
    };
    if p >= 99.95 {
        return format!("100{sign}");
    }
    if p <= 0. {
        return format!("0{sign}");
    }
    let s = format!("{p:.1}");
    let s = match lang() {
        Lang::Ru => s.replace('.', ","),
        Lang::En => s,
    };
    format!("{s}{sign}")
}

/// «connected (swarm)»; a dash where the connected count is not known.
fn pair((n, swarm): (Option<u32>, Option<u32>)) -> String {
    let n = n.map_or_else(|| "—".to_owned(), |n| n.to_string());
    match swarm {
        Some(s) => format!("{n} ({s})"),
        None => n,
    }
}

/// The colour of a content type's square, when the torrent has no category.
fn content_color(c: ContentHint, p: &Palette) -> (gpui_kit::Hsla, &'static str) {
    let rgb =
        |d: u32, l: u32| -> gpui_kit::Hsla { gpui_kit::rgb(if p.dark { d } else { l }).into() };
    match c {
        ContentHint::Video => (rgb(0xf472b6, 0xec4899), "film"),
        ContentHint::Audio => (rgb(0xf59e0b, 0xf59e0b), "music"),
        ContentHint::Image => (rgb(0x34d399, 0x10b981), "image"),
        ContentHint::Archive => (rgb(0xa78bfa, 0x8b5cf6), "archive"),
        ContentHint::Disk => (rgb(0x60a5fa, 0x3b82f6), "disc"),
        ContentHint::Book => (rgb(0xfbbf24, 0xd97706), "book-open"),
        ContentHint::App => (rgb(0x22d3ee, 0x0891b2), "code"),
        ContentHint::Other => (p.gray, "file"),
    }
}

/// `.t-ico`: a 16 px square with the category's letter, or the content type's icon.
fn type_icon(t: &Torrent, p: &Palette) -> Div {
    let sq = div()
        .flex_shrink_0()
        .size(px(16.))
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(gpui_kit::white())
        .text_size(px(9.))
        .font_weight(FontWeight::BOLD);
    if t.state == StateName::Error {
        return sq.bg(p.red).child("!");
    }
    match &t.category {
        Some(c) => sq.bg(cat_color(c, p)).child(
            c.chars()
                .next()
                .map(|ch| ch.to_uppercase().to_string())
                .unwrap_or_default(),
        ),
        None => {
            let (bg, icon) = content_color(t.content, p);
            sq.bg(bg)
                .child(theme::svg_icon(icon, 11., gpui_kit::white()))
        }
    }
}

/// `.t-chip.t-air`: a torrent going out through TorrentVPN right now.
fn air_chip(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .px(px(6.))
        .h(px(18.))
        .flex()
        .items_center()
        .rounded(px(5.))
        .border_1()
        .border_color(p.green.opacity(0.4))
        .text_size(px(10.5))
        .text_color(p.green)
        .child(L("Air", "Эфир"))
}

impl ClassicView {
    /// The steady order and the "#" numbers, worked out again only when the set, a state or
    /// the queue changes (or every few seconds for orders that follow speeds).
    pub(super) fn reorder(&mut self, f: &Frame, now: u64) {
        let refs: Vec<&Torrent> = f.all.iter().collect();
        let by = if self.sort.col.steady() {
            SortKey::State
        } else {
            SortKey::Speed
        };
        let key = (f.mode, self.sort, order_key(&refs, by, now));
        if self.order_for == Some(key) {
            return;
        }
        let base = sorted(&refs, f.mode, SortKey::State);
        self.numbers = base
            .iter()
            .enumerate()
            .map(|(i, t)| (t.info_hash.clone(), i + 1))
            .collect();
        self.order = order(&base, self.sort)
            .into_iter()
            .map(|t| t.info_hash.clone())
            .collect();
        self.order_for = Some(key);
    }

    // ---- selection (as Tablo's list) ----------------------------------------------------------

    fn selected(&self, cx: &gpui_kit::App) -> Option<String> {
        let m = self.model.read(cx);
        m.selected.get(m.mode).clone()
    }

    fn select(&self, hash: Option<String>, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.select(hash, cx));
    }

    fn set_picked(&self, hashes: Vec<String>, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.set_picked(hashes, cx));
    }

    fn cur_index(&self, cx: &gpui_kit::App) -> Option<usize> {
        let sel = self.selected(cx)?;
        self.rows.iter().position(|h| *h == sel)
    }

    /// A click on a row: Ctrl adds or drops it, Shift picks the stretch from the selected one,
    /// a double click opens the details pane on it.
    fn click_row(
        &mut self,
        hash: &str,
        ev: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.kbd = false;
        window.focus(&self.table_focus, cx);
        let mods = ev.modifiers();
        let selected = self.selected(cx);
        let picked = self.model.read(cx).picked.clone();
        if mods.control {
            let mut base: Vec<String> = if !picked.is_empty() {
                picked
            } else {
                selected.iter().filter(|s| *s != hash).cloned().collect()
            };
            if let Some(i) = base.iter().position(|h| h == hash) {
                base.remove(i);
            } else {
                base.push(hash.to_owned());
            }
            self.set_picked(base, cx);
            self.select(Some(hash.to_owned()), cx);
        } else if mods.shift && selected.is_some() {
            let a = self.rows.iter().position(|h| Some(h) == selected.as_ref());
            let b = self.rows.iter().position(|h| h == hash);
            if let (Some(a), Some(b)) = (a, b) {
                let range = self.rows[a.min(b)..=a.max(b)].to_vec();
                self.set_picked(range, cx);
            }
        } else {
            self.set_picked(Vec::new(), cx);
            self.select(Some(hash.to_owned()), cx);
        }
        if ev.click_count() == 2 {
            let h = hash.to_owned();
            self.model
                .update(cx, |m, cx| m.open_details(Some(h), None, cx));
        }
    }

    /// ↑/↓ with or without Shift.
    fn step(&mut self, down: bool, extend: bool, cx: &mut Context<Self>) {
        self.kbd = true;
        if self.rows.is_empty() {
            return;
        }
        let i = self.cur_index(cx).map(|i| i as isize).unwrap_or(-1);
        let n = (i + if down { 1 } else { -1 }).clamp(0, self.rows.len() as isize - 1) as usize;
        let next = self.rows[n].clone();
        if extend {
            let picked = self.model.read(cx).picked.clone();
            let mut base = if !picked.is_empty() {
                picked
            } else if i >= 0 {
                vec![self.rows[i as usize].clone()]
            } else {
                Vec::new()
            };
            if !base.contains(&next) {
                base.push(next.clone());
            }
            self.set_picked(base, cx);
        } else if !self.model.read(cx).picked.is_empty() {
            self.set_picked(Vec::new(), cx);
        }
        self.select(Some(next), cx);
    }

    fn select_at(&mut self, last: bool, cx: &mut Context<Self>) {
        self.kbd = true;
        let h = if last {
            self.rows.last()
        } else {
            self.rows.first()
        };
        if let Some(h) = h.cloned() {
            self.set_picked(Vec::new(), cx);
            self.select(Some(h), cx);
        }
    }

    // ---- the row menu ------------------------------------------------------------------------

    pub(super) fn run_row(&mut self, act: RowAct, hash: &str, cx: &mut Context<Self>) {
        row_actions::run_row(&self.model, act, hash, cx);
    }

    fn open_row_menu(
        &mut self,
        hash: String,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let m = self.model.read(cx);
        let Some(t) = m.torrent(&hash).cloned() else {
            return;
        };
        let entries = row_menu(&t, m.mode);
        let view = cx.weak_entity();
        let menu = PopupMenu::build(window, cx, move |mut menu, _, _| {
            for e in entries {
                match e {
                    Entry::Sep => menu = menu.separator(),
                    Entry::Item(it) => {
                        let Pick::Row(act) = it.pick else { continue };
                        let (h, view) = (hash.clone(), view.clone());
                        let mut item = PopupMenuItem::new(it.label).disabled(it.disabled).on_click(
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| this.run_row(act, &h, cx));
                            },
                        );
                        if let Some(path) = it.glyph.and_then(theme::svg_for_glyph) {
                            item = item.icon(Icon::empty().path(path));
                        }
                        if it.danger {
                            item = item.danger();
                        }
                        menu = menu.item(item);
                    }
                }
            }
            menu.min_w(px(232.))
        });
        let sub = cx.subscribe_in(&menu, window, |this, _, _: &DismissEvent, window, cx| {
            this.close_row_menu(window, cx)
        });
        let fh = menu.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        self.row_menu = Some(RowMenu {
            menu,
            at,
            _sub: sub,
        });
        cx.notify();
    }

    // ---- drawing -----------------------------------------------------------------------------

    fn render_head(&self, cols: &[Col], p: &Palette, cx: &mut Context<Self>) -> Div {
        let sort = self.sort;
        let mut head = div()
            .flex_shrink_0()
            .h(px(HEAD_H))
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(PAD))
            .border_b_1()
            .border_color(p.line)
            .text_size(px(11.5))
            .text_color(p.text_3);
        for &c in cols {
            let on = sort.col == c;
            let hover = p.text_2;
            let arrow = if sort.desc {
                "chevron-down"
            } else {
                "chevron-up"
            };
            let cell = div()
                .id(SharedString::from(format!("cl-th-{c:?}")))
                .h_full()
                .flex()
                .items_center()
                .gap(px(3.))
                .when(c.right(), |d| d.justify_end())
                .whitespace_nowrap()
                .overflow_hidden()
                .cursor_pointer()
                .when(on, |d| d.text_color(p.text).font_weight(FontWeight::MEDIUM))
                .when(!on, |d| d.hover(move |s| s.text_color(hover)))
                .map(|d| match c {
                    Col::Name => d.flex_1().min_w_0(),
                    _ => d.w(px(c.width())).flex_shrink_0(),
                })
                .child(c.label())
                .when(on, |d| d.child(theme::svg_icon_inherit(arrow, 11.)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sort = this.sort.click(c);
                    cx.notify();
                }));
            head = head.child(cell);
        }
        head
    }

    #[allow(clippy::too_many_arguments)]
    fn render_row(
        &self,
        t: &Torrent,
        cols: &[Col],
        highlighted: bool,
        cursor: bool,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tk = tok(p);
        let h = t.info_hash.clone();
        let id = |what: &str| SharedString::from(format!("cl-{what}-{h}"));
        let hov = anim::fade(
            window,
            cx,
            id("hov"),
            self.hovered.as_deref() == Some(h.as_str()),
            anim::FADE,
        );
        let sel = anim::fade(window, cx, id("sel"), highlighted, anim::FADE);
        let bar = anim::fade(window, cx, id("bar"), cursor, anim::FADE);
        let lk = look_of(t, p);
        let share = share_of(t).0;
        let shown = anim::ease(window, cx, id("prog"), share as f32, anim::GLIDE);
        let err = t.state == StateName::Error;
        let muted = |s: String| div().text_color(p.text_3).child(s);
        let num = |s: String, zero: bool| {
            if zero { muted(s) } else { div().child(s) }
        };
        let running = matches!(t.state, StateName::Downloading | StateName::Seeding);

        let mut row = div()
            .id(id("row"))
            .relative()
            .flex_shrink_0()
            .h(px(theme::row_h(ROW_H)))
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(PAD))
            .border_b_1()
            .border_color(p.line)
            .bg(tk.hov.opacity(hov * (1. - sel)))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(tk.sel.opacity(sel)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(px(2.))
                    .bg(p.select.opacity(bar)),
            );
        for &c in cols {
            let cell = div()
                .relative()
                .h_full()
                .flex()
                .items_center()
                .when(c.right(), |d| d.justify_end())
                .whitespace_nowrap()
                .overflow_hidden()
                .map(|d| match c {
                    Col::Name => d.flex_1().min_w_0(),
                    _ => d.w(px(c.width())).flex_shrink_0(),
                });
            let body: AnyElement = match c {
                Col::Num => muted(
                    self.numbers
                        .get(&h)
                        .map(|n| n.to_string())
                        .unwrap_or_default(),
                )
                .into_any_element(),
                Col::Name => {
                    let live_air = t.kind == Kind::Air
                        && t.state == StateName::Seeding
                        && (t.up_bps > 0 || t.peers_connected > 0);
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(type_icon(t, p))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_color(if err { p.red } else { p.text })
                                .child(t.name.clone()),
                        )
                        .when(live_air, |d| d.child(air_chip(p)))
                        .into_any_element()
                }
                Col::Size => div().child(bytes(size_of(t))).into_any_element(),
                Col::Progress => {
                    let color = if lk.dim {
                        lk.color.opacity(0.55)
                    } else {
                        lk.color
                    };
                    ui::progress(shown, pct(share), color, c.width(), p).into_any_element()
                }
                Col::Status => div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .min_w_0()
                    .text_color(if err { p.red } else { p.text })
                    .child(theme::svg_icon(lk.icon, 13., lk.color))
                    .child(div().min_w_0().truncate().child(lk.word))
                    .into_any_element(),
                Col::Seeds | Col::Peers => {
                    let v = if c == Col::Seeds {
                        seeds(t)
                    } else {
                        let (n, s) = leeches(t);
                        (Some(n), s)
                    };
                    if running || v.0.is_some_and(|n| n > 0) {
                        div().child(pair(v)).into_any_element()
                    } else {
                        muted("—".into()).into_any_element()
                    }
                }
                Col::Down => num(
                    if running {
                        speed(t.down_bps)
                    } else {
                        "—".into()
                    },
                    t.down_bps == 0,
                )
                .into_any_element(),
                Col::Up => num(
                    if running {
                        speed(t.up_bps)
                    } else {
                        "—".into()
                    },
                    t.up_bps == 0,
                )
                .into_any_element(),
                Col::Eta => match eta(t) {
                    Some(s) => div().child(short_eta(s)).into_any_element(),
                    None if matches!(t.state, StateName::Checking | StateName::Error) => {
                        muted("—".into()).into_any_element()
                    }
                    None => muted("∞".into()).into_any_element(),
                },
                Col::Ratio => div()
                    .child(two(crate::present::copies(t)))
                    .into_any_element(),
            };
            row = row.child(cell.child(body));
        }
        let (h1, h2, h3) = (h.clone(), h.clone(), h.clone());
        row.on_hover(cx.listener(move |this, on: &bool, _, cx| {
            if *on {
                this.hovered = Some(h1.clone());
            } else if this.hovered.as_deref() == Some(h1.as_str()) {
                this.hovered = None;
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |this, ev, window, cx| this.click_row(&h2, ev, window, cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                this.kbd = false;
                let picked = this.model.read(cx).picked.clone();
                if !picked.contains(&h3) {
                    this.set_picked(Vec::new(), cx);
                }
                this.select(Some(h3.clone()), cx);
                this.open_row_menu(h3.clone(), ev.position, window, cx);
            }),
        )
        .into_any_element()
    }

    /// The network has no torrents yet.
    fn render_empty(&self, mode: Kind, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let (icon, title, text) = match mode {
            Kind::Air => (
                "upload",
                L(
                    "Nothing is seeded on Air yet",
                    "В Эфире пока ничего не раздаётся",
                ),
                L(
                    "Drop a .torrent on the window and pick the folder with its files. BoltTorrent seeds them only through TorrentVPN and never writes to them.",
                    "Перетащите .torrent в окно и укажите папку с файлами. BoltTorrent раздаёт их только через TorrentVPN и ничего в них не пишет.",
                ),
            ),
            Kind::Intake => (
                "download",
                L("No downloads yet", "Загрузок пока нет"),
                L(
                    "Drop a .torrent on the window or paste a magnet link (Ctrl+V). Downloads use your regular connection, not the VPN.",
                    "Перетащите .torrent в окно или вставьте magnet-ссылку (Ctrl+V). Загрузки идут через обычный интернет, а не через VPN.",
                ),
            ),
        };
        let content = div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .p(px(24.))
            .child(
                div()
                    .size(px(44.))
                    .rounded(px(12.))
                    .bg(tok(p).card)
                    .border_1()
                    .border_color(p.line_2)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(theme::svg_icon(icon, 20., p.k)),
            )
            .child(
                div()
                    .font_family(theme::font_display())
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(
                div()
                    .max_w(px(420.))
                    .text_center()
                    .text_size(px(12.5))
                    .line_height(px(18.))
                    .text_color(p.text_2)
                    .child(text),
            )
            .child(
                ui::tool_button(
                    "cl-empty-add",
                    ui::Btn::Primary,
                    "plus",
                    Some(L("Add torrent", "Добавить торрент")),
                    true,
                    p,
                )
                .mt(px(4.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| {
                        m.open_gate(
                            Some(Gate {
                                kind: mode,
                                source: None,
                            }),
                            cx,
                        )
                    })
                })),
            );
        motion::enter_fade_slide_y(content, "cl-empty-anim", 6., motion::MEDIUM).into_any_element()
    }

    /// Nothing passes the filters.
    fn render_none(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let k = p.k;
        div()
            .p(px(24.))
            .flex()
            .justify_center()
            .gap(px(6.))
            .text_color(p.text_3)
            .child(L(
                "Nothing passes the filters.",
                "Под фильтры ничего не подходит.",
            ))
            .child(
                div()
                    .id("cl-reset-filters")
                    .text_color(k)
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .child(L("Show all", "Показать все"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.status = super::Status::All;
                        this.category = None;
                        this.tracker = None;
                        this.model
                            .update(cx, |m, cx| m.set_search(String::new(), cx));
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    pub(super) fn render_table(
        &mut self,
        f: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::colors(cx);
        let width = window.viewport_size().width.as_f32() - super::SIDE_W - 1.;
        let cols = columns(width);

        // Keep the selected row in sight when the selection changes.
        if f.selected != self.scrolled_to {
            if let Some(sel) = &f.selected
                && let Some(i) = f.rows.iter().position(|t| &t.info_hash == sel)
            {
                self.scroll.scroll_to_item(i);
            }
            self.scrolled_to = f.selected.clone();
        }

        let body: AnyElement = if !f.ready {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .text_color(p.text_2)
                .child(motion::spinner("cl-boot-spin", 14., p.k))
                .child(L("Starting BoltTorrent…", "Запуск BoltTorrent…"))
                .into_any_element()
        } else if f.all.is_empty() {
            self.render_empty(f.mode, &p, cx)
        } else {
            let mut list = div()
                .id("cl-rows")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .flex()
                .flex_col();
            for t in &f.rows {
                let h = t.info_hash.as_str();
                let picked = f.picked.iter().any(|x| x == h);
                let cursor = f.selected.as_deref() == Some(h);
                let highlighted = picked || (f.picked.is_empty() && cursor);
                list = list.child(self.render_row(t, &cols, highlighted, cursor, &p, window, cx));
            }
            if f.rows.is_empty() {
                list = list.child(self.render_none(&p, cx));
            }
            list.into_any_element()
        };

        div()
            .id("cl-table")
            .key_context(LIST)
            .track_focus(&self.table_focus)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.kbd = false;
                    window.focus(&this.table_focus, cx);
                }),
            )
            .on_action(
                cx.listener(|this, _: &tablo::SelectPrev, _, cx| this.step(false, false, cx)),
            )
            .on_action(cx.listener(|this, _: &tablo::SelectNext, _, cx| this.step(true, false, cx)))
            .on_action(cx.listener(|this, _: &tablo::ExtendPrev, _, cx| this.step(false, true, cx)))
            .on_action(cx.listener(|this, _: &tablo::ExtendNext, _, cx| this.step(true, true, cx)))
            .on_action(cx.listener(|this, _: &tablo::QueueUp, _, cx| this.queue_selected(true, cx)))
            .on_action(
                cx.listener(|this, _: &tablo::QueueDown, _, cx| this.queue_selected(false, cx)),
            )
            .on_action(cx.listener(|this, _: &tablo::SelectFirst, _, cx| this.select_at(false, cx)))
            .on_action(cx.listener(|this, _: &tablo::SelectLast, _, cx| this.select_at(true, cx)))
            .on_action(cx.listener(|this, _: &tablo::OpenRow, _, cx| {
                if let Some(i) = this.cur_index(cx) {
                    let h = this.rows[i].clone();
                    this.model
                        .update(cx, |m, cx| m.open_details(Some(h), None, cx));
                }
            }))
            .on_action(cx.listener(|this, _: &tablo::ToggleRow, _, cx| {
                let t = this
                    .cur_index(cx)
                    .and_then(|i| this.model.read(cx).torrent(&this.rows[i]).cloned());
                if let Some(t) = t {
                    row_actions::toggle_pause(&this.model, &t, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &tablo::RemoveRows, _, cx| this.remove_selected(cx)))
            .on_action(cx.listener(|this, _: &tablo::RowMenu, window, cx| {
                let Some(i) = this.cur_index(cx) else { return };
                let h = this.rows[i].clone();
                let at = this
                    .scroll
                    .bounds_for_item(i)
                    .map(|b| point(b.left() + px(40.), b.bottom()))
                    .unwrap_or_else(|| window.mouse_position());
                this.open_row_menu(h, at, window, cx);
            }))
            .on_action(cx.listener(|this, _: &tablo::PickAll, _, cx| {
                let all = this.rows.clone();
                this.set_picked(all, cx);
            }))
            .on_action(cx.listener(|this, _: &tablo::ClearPicked, _, cx| {
                if this.model.read(cx).picked.is_empty() {
                    cx.propagate();
                } else {
                    this.set_picked(Vec::new(), cx);
                }
            }))
            .child(self.render_head(&cols, &p, cx))
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::list::sort::tests::torrent;

    #[test]
    fn narrow_tables_let_the_minor_columns_go() {
        assert_eq!(columns(1200. - 215.).len(), 11);
        // A 1200 px window's client area is a little narrower than 1200.
        assert_eq!(columns(1184. - 215.).len(), 11);
        let at_min = columns(960. - 215.);
        assert!(at_min.contains(&Col::Name) && at_min.contains(&Col::Progress));
        for gone in [Col::Ratio, Col::Peers, Col::Seeds, Col::Eta] {
            assert!(!at_min.contains(&gone), "{gone:?} should go at 960 px");
        }
        assert!(at_min.contains(&Col::Down) && at_min.contains(&Col::Up));
    }

    #[test]
    fn a_second_click_turns_the_order_round() {
        let s = Sort::default().click(Col::Down);
        assert_eq!(
            s,
            Sort {
                col: Col::Down,
                desc: true
            }
        );
        assert_eq!(
            s.click(Col::Down),
            Sort {
                col: Col::Down,
                desc: false
            }
        );
        assert_eq!(
            s.click(Col::Name),
            Sort {
                col: Col::Name,
                desc: false
            }
        );
    }

    #[test]
    fn rows_sort_by_their_column_and_keep_the_engine_order_on_ties() {
        let mut a = torrent("a", Kind::Intake, StateName::Downloading);
        a.down_bps = 5;
        let mut b = torrent("b", Kind::Intake, StateName::Downloading);
        b.down_bps = 9;
        let c = torrent("c", Kind::Intake, StateName::Paused);
        let base = [&a, &b, &c];
        let names = |v: Vec<&Torrent>| v.iter().map(|t| t.name.clone()).collect::<Vec<_>>();
        let down = Sort {
            col: Col::Down,
            desc: true,
        };
        assert_eq!(names(order(&base, down)), ["b", "a", "c"]);
        assert_eq!(names(order(&base, Sort::default())), ["a", "b", "c"]);
        let status = Sort {
            col: Col::Status,
            desc: false,
        };
        assert_eq!(names(order(&base, status)), ["a", "b", "c"]);
    }

    #[test]
    fn connected_seeds_are_counted_only_from_the_whole_peer_list() {
        use crate::api::Peer;
        let peer = |progress| Peer {
            progress,
            up_bps: 0,
        };
        let mut t = torrent("a", Kind::Intake, StateName::Downloading);
        t.seeders = Some(409);
        t.leechers = Some(25);
        t.peers_connected = 22;
        t.peers = vec![peer(Some(1.)), peer(Some(0.4)), peer(None)];
        assert_eq!(seeds(&t), (None, Some(409)), "a partial list says nothing");
        assert_eq!(leeches(&t), (22, Some(25)));
        assert_eq!(pair(seeds(&t)), "— (409)");
        t.peers_connected = 2;
        t.peers = vec![peer(Some(1.)), peer(Some(0.4))];
        assert_eq!(seeds(&t), (Some(1), Some(409)));
        assert_eq!(leeches(&t), (1, Some(25)));
        assert_eq!(pair(seeds(&t)), "1 (409)");
    }

    #[test]
    fn progress_reads_with_one_decimal() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        assert_eq!(pct(0.642), "64.2%");
        assert_eq!(pct(1.0), "100%");
        assert_eq!(pct(0.0), "0%");
        crate::i18n::set_lang(Lang::Ru);
        assert_eq!(pct(0.094), "9,4 %");
        crate::i18n::set_lang(Lang::En);
    }
}
