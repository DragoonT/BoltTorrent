//! The list «Что делает диск» over its line: what runs and what hurts as cards, what waits as numbered rows.
//! Of a thousand that wait only the rows in sight are drawn.

use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};

use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, Entity, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Render, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Task, Window, canvas, div, prelude::FluentBuilder as _, px, relative,
};

use super::{
    now::{Job, State},
    words::{facts, head, icon, share, trouble},
};
use crate::{
    api::JobKind,
    app::CloseTop,
    format::{bytes, duration, percent},
    i18n::{L, Lf},
    model::AppModel,
    motion,
    present::engine_text,
    theme::{self, KeyStop as _, Palette, Words as _},
    views::dialogs::{icon_button, inert_cover, press_shade, scroll_thumb, tip},
};

/// The list's width, the room it leaves at the window's edges, and how high it grows.
const WIDTH: f32 = 436.;
const EDGE: f32 = 8.;
const GAP: f32 = 6.;
const HIGH: f32 = 600.;
const PAD: f32 = 16.;
/// The icon of a card and the gap after it: the names of the rows stand under those of the cards.
const ICON: f32 = 16.;
const ICON_GAP: f32 = 11.;
/// A line that waits.
const ROW: f32 = 30.;
/// More than so many waiting in a line are folded to `FOLDED`.
const WHOLE: usize = 5;
const FOLDED: usize = 4;
/// So many cards; the rest are rows.
const CARDS: usize = 8;
/// Rows drawn beyond the edges of what is in sight.
const SPARE: usize = 6;

/// Put in the line (which is `relative`): remembers where it stands, for the list to stand over it.
pub fn probe(m: &AppModel) -> impl IntoElement + use<> {
    let at = m.disk.at.clone();
    canvas(
        move |b, window, _| {
            if at.get() != Some(b) {
                at.set(Some(b));
                window.on_next_frame(|window, _| window.refresh());
            }
        },
        |_, _, _, _| {},
    )
    .cover()
}

/// A press on the line: opens the list, or closes it.
pub fn press_line(m: &mut AppModel, e: &ClickEvent, cx: &mut Context<AppModel>) {
    // The same press, going down, has just closed the list (it was beside it).
    let shut = m.disk.shut_at.take();
    if let ClickEvent::Mouse(c) = e
        && shut == Some(c.down.position)
    {
        return;
    }
    let open = !m.disk.open;
    m.open_disk(open, cx);
}

/// What the program can do for a job today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Do {
    Pause,
    CheckFirst,
    Again,
}

/// The id of a part of a job: by the job, not by its number. A job that ends gives its number to the next one, and
/// the keys would go with it.
fn id_of(part: &str, j: &Job) -> SharedString {
    format!("disk-{part}-{}", j.id).into()
}

impl Do {
    pub fn of(j: &Job) -> Option<Do> {
        if !j.listed || j.hash.is_none() {
            return None;
        }
        match (j.kind, j.state) {
            (JobKind::Reserving | JobKind::Checking, State::Running) => Some(Do::Pause),
            // The next one is first already.
            (JobKind::Checking, State::Queued(n)) if n > 1 => Some(Do::CheckFirst),
            (JobKind::DeletingFiles | JobKind::DeletingOriginals, State::Drive | State::Again) => Some(Do::Again),
            (JobKind::Moving | JobKind::MovingBack, State::Drive | State::User) => Some(Do::Again),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Do::Pause => L("Pause", "Пауза"),
            Do::CheckFirst => L("Check first", "Проверить первым"),
            Do::Again => L("Check again", "Проверить снова"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Do::Pause => "pause",
            Do::CheckFirst => "arrow-up-to-line",
            Do::Again => "file-check",
        }
    }
}

/// The jobs as the list has them.
#[derive(Default)]
pub(super) struct Parts {
    pub cards: Vec<usize>,
    /// A head and the jobs under it.
    pub lines: Vec<(String, Vec<usize>)>,
}

pub(super) fn parts(jobs: &[Job]) -> Parts {
    let mut out = Parts::default();
    let (mut hurt, mut runs, mut again) = (Vec::new(), Vec::new(), Vec::new());
    for (i, j) in jobs.iter().enumerate() {
        match j.state {
            _ if j.hurts() => hurt.push(i),
            State::Running => runs.push(i),
            State::Again => again.push(i),
            _ => {
                let head = head(j);
                match out.lines.iter_mut().find(|(h, _)| *h == head) {
                    Some((_, line)) => line.push(i),
                    None => out.lines.push((head, vec![i])),
                }
            }
        }
    }
    out.cards = [hurt, runs, again].concat();
    if out.cards.len() > CARDS {
        let rest = out.cards.split_off(CARDS);
        out.lines.insert(0, (L("Also now", "Ещё сейчас").to_owned(), rest));
    }
    out
}

/// Which of `n` rows of height `h` are in sight, the first of them `top` px under the top of a view `view` px high.
pub(super) fn in_sight(n: usize, h: f32, top: f32, view: f32) -> Range<usize> {
    let from = ((-top / h).floor().max(0.) as usize).saturating_sub(SPARE);
    let to = (((view - top) / h).ceil().max(0.) as usize + SPARE).min(n);
    from.min(to)..to
}

pub struct DiskView {
    model: Entity<AppModel>,
    focus: FocusHandle,
    back: Option<FocusHandle>,
    open: bool,
    presence: motion::Presence,
    scroll: ScrollHandle,
    /// The lines are unfolded.
    whole: bool,
    /// What it showed last, to leave the way it was.
    last: Rc<Vec<Job>>,
    /// How far under the top of what scrolls each line of rows begins, as drawn last.
    tops: Rc<RefCell<HashMap<usize, f32>>>,
}

impl DiskView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |this, model, cx| {
            // A dialog has come over it.
            let m = model.read(cx);
            let open = m.disk.open;
            if open && m.modal_open() {
                model.update(cx, |m, cx| m.open_disk(false, cx));
            }
            if open || this.open {
                cx.notify();
            }
        })
        .detach();
        let now = model.read(cx).disk.now.clone();
        cx.observe(&now, |this, _, cx| {
            if this.open {
                cx.notify();
            }
        })
        .detach();
        Self {
            model,
            focus: cx.focus_handle(),
            back: None,
            open: false,
            presence: motion::Presence::default(),
            scroll: ScrollHandle::new(),
            whole: false,
            last: Rc::default(),
            tops: Rc::default(),
        }
    }

    /// The focus goes into the list while it is open, and back when it closes, unless a press took it elsewhere.
    fn sync(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open == self.open {
            return;
        }
        self.open = open;
        if open {
            self.back = window.focused(cx);
            self.whole = false;
            self.tops.borrow_mut().clear();
            self.scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
            let h = self.focus.clone();
            window.defer(cx, move |window, cx| window.focus(&h, cx));
            return;
        }
        let back = self.back.take();
        if self.focus.contains_focused(window, cx)
            && let Some(back) = back
        {
            window.defer(cx, move |window, cx| window.focus(&back, cx));
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.open_disk(false, cx));
    }

    fn show(&mut self, hash: &str, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            m.open_disk(false, cx);
            m.show_torrent(hash, cx);
        });
    }

    fn run(&mut self, what: Do, hash: String, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            let backend = m.backend();
            let torrents = backend.torrents();
            match what {
                Do::Pause => {
                    let call = torrents.set_paused(vec![hash], true);
                    then_look(m.act(L("Couldn't pause", "Не удалось поставить на паузу"), call, cx), cx);
                }
                Do::CheckFirst => {
                    let call = torrents.check_first(vec![hash]);
                    then_look(m.act(L("Couldn't move the check up", "Не удалось поднять проверку"), call, cx), cx);
                }
                Do::Again => {
                    let call = torrents.recheck(&hash);
                    then_look(m.act(L("Couldn't start the check", "Не удалось начать проверку"), call, cx), cx);
                }
            }
        });
    }

    // ---- drawing -----------------------------------------------------------------------------

    fn button(&self, i: usize, j: &Job, what: Do, main: bool, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let hash = j.hash.clone().unwrap_or_default();
        let (bg, fg) = if main { (p.k, p.k_ink) } else { (p.raise_2, p.text) };
        let bright = if p.dark { gpui_kit::white() } else { gpui_kit::black() };
        let hover = if main { theme::mix(p.k, bright, 0.88) } else { p.raise_3 };
        let press = press_shade(bg, hover, p);
        div()
            .id(id_of("do", j))
            .debug_selector(move || format!("disk-do-{i}"))
            .relative()
            .flex_shrink_0()
            .min_h(px(28.))
            .px(px(10.))
            .rounded(theme::r(8.))
            .row(6.)
            .text(12., 16.)
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .bg(bg)
            .text_color(fg)
            .cursor_pointer()
            .key_stop()
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(press))
            .child(theme::svg_icon_inherit(what.icon(), 16.))
            .child(what.name())
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.run(what, hash.clone(), cx)
            }))
    }

    /// The same as an icon, where there is room for no more.
    fn small_button(&self, i: usize, j: &Job, what: Do, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let hash = j.hash.clone().unwrap_or_default();
        let face = theme::svg_icon_inherit(what.icon(), 16.);
        icon_button(id_of("do", j), face, 20., 28., 6., p.text_3, p.text, p)
            .debug_selector(move || format!("disk-do-{i}"))
            .tooltip(tip(what.name()))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.run(what, hash.clone(), cx)
            }))
    }

    /// The name of a torrent that is in the list leads there.
    fn name(&self, i: usize, j: &Job, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let known = j.name.clone();
        let name = known.unwrap_or_else(|| L("Files of a removed torrent", "Файлы удалённой раздачи").to_owned());
        let leads = j.hash.clone().filter(|_| j.listed);
        let hover = p.raise_2;
        // Its size on the line is that of its letters; the light under the pointer reaches past them.
        div()
            .id(id_of("name", j))
            .debug_selector(move || format!("disk-name-{i}"))
            .relative()
            .min_w_0()
            .mx(px(-5.))
            .px(px(5.))
            .rounded(theme::r(5.))
            .child(div().truncate().text_color(p.text).child(name))
            .when_some(leads, |d, hash| {
                d.cursor_pointer()
                    .key_stop()
                    .hover(move |s| s.bg(hover))
                    .tooltip(tip(L("Show this torrent", "Показать эту раздачу")))
                    .on_click(cx.listener(move |this, _, _, cx| this.show(&hash, cx)))
            })
    }

    fn card(&self, i: usize, j: &Job, look: &Cards, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let hurt = j.hurts();
        let runs = j.state == State::Running;
        let what = Do::of(j);
        // Among several a pause is an icon at its line's end; what mends something keeps its words.
        let small = look.many && runs;
        let far = share(j).filter(|_| runs);
        let first = div()
            .row(10.)
            .text(13.5, 19.)
            .font_weight(FontWeight::MEDIUM)
            .child(div().rest().flex().child(self.name(i, j, p, cx)))
            .children(far.map(|f| div().flex_shrink_0().font_features(theme::tnum()).child(percent(f))))
            .children(what.filter(|_| small).map(|w| self.small_button(i, j, w, p, cx)));
        let aside = match j.stands {
            Some(secs) => {
                let d = duration(secs);
                Some((Lf!("stalled for {d}", "стоит {d}"), p.amber))
            }
            None => j.left.map(|secs| {
                let d = look.left.text(secs);
                (Lf!("{d} left", "ещё {d}"), p.text_2)
            }),
        };
        let note = j.note.as_deref().map(engine_text);
        let second = match j.state {
            State::Running => facts(j, small),
            State::Again => note.clone().unwrap_or_else(|| {
                L("It did not work. BoltTorrent will try again by itself", "Не получилось. BoltTorrent попробует ещё раз сам").to_owned()
            }),
            _ => note.clone().or_else(|| trouble(j)).unwrap_or_default(),
        };
        let second = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .mt(px(2.))
            .text(12.5, 17.)
            .font_features(theme::tnum())
            .text_color(if hurt && !runs { p.text } else { p.text_2 })
            .child(div().rest().child(second))
            .children(aside.map(|(text, ink)| div().flex_shrink_0().text_color(ink).child(text)));
        // The file under way, where it says more than the name over it.
        let file = j.file.as_ref().and_then(|f| f.file_name()).map(|f| f.to_string_lossy().into_owned());
        let file = file.filter(|f| runs && !small && Some(f) != j.name.as_ref());
        let small_print = |text: String| div().mt(px(1.)).text(12., 17.).text_color(p.text_3).child(text);
        let why = note.filter(|_| runs && j.stands.is_some());
        let ink = match j.stands {
            Some(_) => p.amber,
            None => p.text.opacity(0.9),
        };
        let bar = far.map(|f| {
            let part = relative(f.clamp(0., 1.) as f32);
            div()
                .mt(px(if small { 6. } else { 8. }))
                .h(px(4.))
                .rounded(theme::r(2.))
                .bg(p.text.opacity(0.11))
                .child(div().h_full().w(part).rounded(theme::r(2.)).bg(ink))
        });
        let acts = what.filter(|_| !small).map(|w| {
            // The answer to a question is the bright one, and there is one of these.
            let main = w == Do::Again && look.loud == Some(i);
            div().flex().mt(px(10.)).child(self.button(i, j, w, main, p, cx))
        });
        // Where it all is, whole.
        let paths = [&j.folder, &j.to].into_iter().flatten().map(|x| x.to_string_lossy().into_owned());
        let paths = paths.collect::<Vec<_>>().join("\n→ ");
        let whole = [Some(paths), j.file.as_ref().map(|f| f.to_string_lossy().into_owned())];
        let whole = whole.into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
        let filled = matches!(j.state, State::Running) || hurt;
        div()
            .id(id_of("card", j))
            .debug_selector(move || format!("disk-card-{i}"))
            .flex()
            .gap(px(ICON_GAP))
            .px(px(PAD))
            .py(px(if small { 7. } else { 9. }))
            .child(
                div()
                    .flex_shrink_0()
                    .pt(px(1.5))
                    .child(theme::svg_icon_as(icon(j.kind), ICON, if hurt { p.amber } else { p.text_2 }, filled)),
            )
            .child(
                div()
                    .rest()
                    .child(first)
                    .child(second.id(id_of("facts", j)).when(!whole.is_empty(), |d| d.tooltip(tip(whole))))
                    .children(file.map(|f| small_print(f).truncate()))
                    .children(why.map(small_print))
                    .children(bar)
                    .children(acts),
            )
    }

    /// One that waits: its place, its name, how big it is.
    fn row(&self, i: usize, j: &Job, places: f32, acts: bool, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let group = id_of("row", j);
        let size = || {
            let known = self.model.read(cx).torrent(j.hash.as_deref()?).map(|t| t.selected_bytes);
            known.filter(|_| j.listed).filter(|n| *n > 0).map(bytes)
        };
        let end = match j.waits_in_line() {
            true => size(),
            false => trouble(j),
        };
        let number = match j.state {
            State::Queued(n) => n.to_string(),
            _ => String::new(),
        };
        let what = Do::of(j);
        let button = what.map(|w| {
            // It comes with the pointer, and with Tab.
            self.small_button(i, j, w, p, cx).opacity(0.).group_hover(group.clone(), |s| s.opacity(1.)).focus(|s| s.opacity(1.))
        });
        div()
            .id(group.clone())
            .debug_selector(move || format!("disk-row-{i}"))
            .group(group)
            .h(px(row_h()))
            .px(px(PAD))
            .row(ICON_GAP)
            .text(13., 18.)
            .font_features(theme::tnum())
            .child(div().flex_shrink_0().w(px(places)).text_center().text_color(p.text_3).child(number))
            .child(div().rest().flex().child(self.name(i, j, p, cx)))
            .children(end.map(|s| {
                let ink = if j.hurts() { p.amber } else { p.text_3 };
                div().flex_shrink_0().text_color(ink).child(s)
            }))
            .when(acts, |d| d.child(div().flex_shrink_0().w(px(20.)).middle().children(button)))
    }

    /// The rows under one head.
    fn line(&self, g: usize, head: &str, of: &[usize], first: bool, p: &Palette, cx: &mut Context<Self>) -> Div {
        let jobs = self.last.clone();
        let n = if self.whole || of.len() <= WHOLE { of.len() } else { FOLDED };
        let h = row_h();
        let most = of.iter().filter_map(|&i| if let State::Queued(n) = jobs[i].state { Some(n) } else { None }).max();
        let places = ICON.max(theme::fs(8.).as_f32() * most.unwrap_or(0).max(1).ilog10().saturating_add(1) as f32);
        let acts = of.iter().any(|&i| Do::of(&jobs[i]).is_some());
        // Before the first frame of it nobody knows where it begins: from its top, as if it began the view.
        let top = self.tops.borrow().get(&g).copied().unwrap_or(0.) + self.scroll.offset().y.as_f32();
        let view = match self.scroll.bounds().size.height.as_f32() {
            v if v > 0. => v,
            _ => HIGH,
        };
        let seen = in_sight(n, h, top, view);
        let (tops, scroll) = (self.tops.clone(), self.scroll.clone());
        let mark = canvas(
            move |b, window, _| {
                let top = (b.top() - scroll.bounds().top() - scroll.offset().y).as_f32();
                let was = tops.borrow_mut().insert(g, top);
                if was.is_none_or(|was| (was - top).abs() > 0.5) {
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        );
        let rows: Vec<AnyElement> = seen
            .map(|k| {
                let i = of[k];
                let row = self.row(i, &jobs[i], places, acts, p, cx);
                row.absolute().left_0().w_full().top(px(k as f32 * h)).into_any_element()
            })
            .collect();
        let rest = of.len() - n;
        let hover = p.raise_2;
        let more = (rest > 0).then(|| {
            div()
                .named(format!("disk-more-{g}"))
                .h(px(h))
                .pl(px(PAD + ICON + ICON_GAP))
                .row(0.)
                .text(13., 18.)
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_2)
                .cursor_pointer()
                .key_stop()
                .hover(move |s| s.bg(hover))
                .child(Lf!("{rest} more", "Ещё {rest}"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.whole = true;
                    // This button goes: the keys stay in the list.
                    window.focus(&this.focus, cx);
                    cx.notify();
                }))
        });
        div()
            .col()
            .when(!first, |d| d.mt(px(4.)).border_t_1().border_color(p.line))
            .child(
                div()
                    .row(7.)
                    .px(px(PAD))
                    .pt(px(if first { 4. } else { 10. }))
                    .pb(px(4.))
                    .text(12., 17.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_3)
                    .child(head.to_owned())
                    .child(div().font_weight(FontWeight::NORMAL).font_features(theme::tnum()).child(of.len().to_string())),
            )
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .h(px(n as f32 * h))
                    .child(mark.cover())
                    .children(rows),
            )
            .children(more)
    }

    fn whole_card(&self, leaving: bool, max_h: f32, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let jobs = self.last.clone();
        let Parts { cards, lines } = parts(&jobs);
        let look = Cards {
            many: cards.iter().filter(|i| jobs[**i].state == State::Running).count() > 1,
            loud: cards.iter().copied().find(|i| Do::of(&jobs[*i]) == Some(Do::Again)),
            left: self.model.read(cx).time_left(),
        };
        let mut body = div().col().pb(px(8.));
        for (k, &i) in cards.iter().enumerate() {
            // A rule between two things to read; those that only go on stand close.
            let rule = k > 0 && !(look.many && jobs[i].state == State::Running && jobs[cards[k - 1]].state == State::Running);
            body = body.child(self.card(i, &jobs[i], &look, p, cx).when(rule, |d| d.border_t_1().border_color(p.line)));
        }
        for (g, (head, of)) in lines.iter().enumerate() {
            body = body.child(self.line(g, head, of, cards.is_empty() && g == 0, p, cx));
        }
        let title = div()
            .flex_shrink_0()
            .pl(px(PAD))
            .pr(px(12.))
            .pb(px(4.))
            .row(8.)
            .child(
                div()
                    .flex_1()
                    .text(14., 20.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(L("What the disk is doing", "Что делает диск")),
            )
            .child(
                icon_button("disk-close", theme::svg_icon_inherit("x", 12.), 22., 32., 6., p.text_3, p.text, p)
                    // The last stop: Tab goes through the jobs first.
                    .tab_index(1)
                    .tooltip(tip(L("Close (Esc)", "Закрыть (Esc)")))
                    .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
            );
        div()
            .named("disk")
            .occlude()
            .w_full()
            .max_h(px(max_h))
            .col()
            .pt(px(11.))
            .bg(p.menu)
            .border_1()
            .border_color(p.line_2)
            .rounded(theme::r(14.))
            .overflow_hidden()
            .shadow(p.shadow())
            .text_color(p.text)
            .font_weight(FontWeight::NORMAL)
            .child(title)
            .child(
                div()
                    .relative()
                    .flex_shrink(1.)
                    .min_h_0()
                    .col()
                    .child(
                        div()
                            .id("disk-scroll")
                            .debug_selector(|| "disk-scroll".into())
                            .track_scroll(&self.scroll)
                            .key_scroll(&self.scroll)
                            .flex_shrink(1.)
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(body),
                    )
                    .children(scroll_thumb(&self.scroll, p.line_2)),
            )
            .when(!leaving, |d| {
                d.track_focus(&self.focus)
                    .on_action(cx.listener(|this, _: &CloseTop, _, cx| this.close(cx)))
                    // A press in the list stays in it.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down_out(cx.listener(|this, e: &gpui_kit::MouseDownEvent, _, cx| {
                        let at = e.position;
                        this.model.update(cx, |m, cx| {
                            m.disk.shut_at = Some(at);
                            m.open_disk(false, cx);
                        });
                    }))
            })
            .when(leaving, |d| d.child(inert_cover("disk")))
    }
}

/// What every card of one frame is drawn with.
struct Cards {
    /// Several run: each says less.
    many: bool,
    /// The one whose button is the bright one.
    loud: Option<usize>,
    left: crate::format::TimeLeft,
}

fn row_h() -> f32 {
    theme::row_h(ROW)
}

/// The list is looked at again once a command has been answered.
fn then_look<T: 'static>(done: Task<T>, cx: &mut Context<AppModel>) {
    cx.spawn(async move |this, cx| {
        done.await;
        let _ = this.update(cx, |m, cx| m.watch_disk(cx));
    })
    .detach();
}

/// Where the list goes: its left edge, its distance from the window's bottom, its width and how high it may be.
/// Its icons stand over the line's own; it never leaves the window.
pub(super) fn place(line: (f32, f32), vw: f32, vh: f32) -> (f32, f32, f32, f32) {
    let (left, top) = line;
    let w = WIDTH.min(vw - 2. * EDGE);
    let up = vh - top + GAP;
    ((left - PAD + 6.).clamp(EDGE, (vw - 12. - w).max(EDGE)), up, w, (vh - up - EDGE).min(HIGH))
}

impl Render for DiskView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open, at, jobs) = {
            let m = self.model.read(cx);
            (m.disk.open, m.disk.at.get(), m.disk.now.read(cx).jobs.clone())
        };
        // Asked for at the start, before anybody knows of a job.
        let open = open && (self.open || !jobs.is_empty());
        self.sync(open, window, cx);
        let Some(v) = self.presence.tick(open, motion::POP_IN, motion::POP_OUT, window, cx) else {
            self.last = Rc::default();
            return div().into_any_element();
        };
        if open {
            self.last = jobs;
        }
        let p = theme::colors(cx);
        let vp = crate::chrome::room(window);
        let (vw, vh) = (vp.width.as_f32(), vp.height.as_f32());
        // Not drawn yet (the first frame): about where it will be.
        let line = at.map_or((vw - WIDTH, vh - 25.), |b| {
            let at = crate::chrome::inside(b.origin, window);
            (at.x.as_f32(), at.y.as_f32())
        });
        let (x, y, w, max_h) = place(line, vw, vh);
        let card = self.whole_card(!open, max_h, &p, cx);
        let card: AnyElement = if open {
            gpui_kit::base::FocusTrapElement::focus_trap(card, "disk", &self.focus).into_any_element()
        } else {
            card.into_any_element()
        };
        motion::drop(div().absolute().left(px(x)).w(px(w)).bottom(px(y)).child(card), v, true).into_any_element()
    }
}
