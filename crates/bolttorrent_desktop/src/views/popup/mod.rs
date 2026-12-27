//! The menu at a point: a torrent's, whatever has one under the right button, the menus of Search
//! and RSS. One for a window ([`host`]), drawn over everything in it; anything in the window opens
//! it ([`Menu::open`], [`RightMenu::right_menu`]) with lines of its own.
//!
//! A line does something or opens a list beside itself, the menu staying where it is. The pointer
//! walks by [`aim::Walk`]: it may cross other lines on its way into the list. The keys are bound in
//! `list::bind_keys` for `list::MENU`: ↑ ↓ and first letters, Enter or Space, → into a list, ← and
//! Esc out of it, Esc once more out of the menu. A press opens a list too, so a finger or a pen does.
//!
//! gpui-kit's own menus have lists beside their lines already; [`kit`] gives them the same way in.

pub mod aim;
pub mod kit;

use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Instant};

use gpui_kit::{
    Anchor, AnyElement, App, AppContext as _, AvailableSpace, Bounds, ClickEvent, Context, DispatchPhase, Edges,
    Entity, FocusHandle, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, ParentElement as _, Pixels, Point, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, WindowId, anchored,
    canvas, deferred, div, prelude::FluentBuilder as _, px, size,
};

use self::aim::{Clock, Spot, Spots, Walk};
use crate::theme::Words as _;
use crate::{
    motion,
    prefs::Look,
    theme::{self, Palette, glyph},
    views::{
        dialogs::press_shade,
        jump,
        list::{MENU, MenuBack, MenuClose, MenuInto, MenuNext, MenuPick, MenuPrev},
        tablo::anim,
    },
};

/// The least width of a menu; a list beside it may be narrower.
const LEAST_W: f32 = 200.;
const LIST_W: f32 = 180.;
/// A name of the user's may be any length.
const MOST_W: f32 = 440.;
/// From the edge of a card to its lines, the border and the padding.
const EDGE: f32 = 5.;
/// Between a menu and the list beside it.
const APART: f32 = 3.;
/// Room left to the window's edges.
const MARGIN: f32 = 8.;

// ---- what is in a menu --------------------------------------------------------------------------

/// An icon of the set: by the program's glyph for it, or by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Glyph(char),
    Named(&'static str),
}

impl From<char> for Icon {
    fn from(g: char) -> Self {
        Icon::Glyph(g)
    }
}

impl From<&'static str> for Icon {
    fn from(name: &'static str) -> Self {
        Icon::Named(name)
    }
}

/// How a line looks.
#[derive(Clone)]
struct Face {
    id: SharedString,
    glyph: Option<Icon>,
    label: SharedString,
    /// The keys that do the same.
    keys: Option<&'static str>,
    danger: bool,
    off: bool,
    /// Why it is off: its tooltip.
    why: Option<&'static str>,
    /// It is the one chosen, or it is on.
    on: bool,
}

type Do = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
enum Does {
    Run(Do),
    List(Rc<[Line]>),
}

/// A line of a menu.
#[derive(Clone)]
pub struct Act {
    face: Face,
    does: Does,
}

#[derive(Clone)]
pub enum Line {
    /// Between groups. Two in a row are one, and none stands at an end: a menu is put together
    /// without looking back at what is in it already.
    Rule,
    /// A small heading over the lines that follow.
    Head(SharedString),
    Act(Act),
}

impl From<Act> for Line {
    fn from(a: Act) -> Self {
        Line::Act(a)
    }
}

/// A line «`label`» with its icon, drawn as `id`.
pub fn act(
    id: impl Into<SharedString>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> Act {
    Act { face: Face::new(id.into(), icon.into(), label.into()), does: Does::Run(Rc::new(run)) }
}

/// A line that opens `lines` beside itself.
pub fn list(id: impl Into<SharedString>, icon: impl Into<Icon>, label: impl Into<SharedString>, lines: Vec<Line>) -> Act {
    let lines = tidy(lines);
    let mut face = Face::new(id.into(), icon.into(), label.into());
    face.off = !lines.iter().any(|l| matches!(l, Line::Act(a) if !a.face.off));
    Act { face, does: Does::List(lines.into()) }
}

impl Face {
    fn new(id: SharedString, glyph: Icon, label: SharedString) -> Self {
        Face { id, glyph: Some(glyph), label, keys: None, danger: false, off: false, why: None, on: false }
    }
}

impl Act {
    /// The words under a line that is off.
    pub fn why(mut self, why: Option<&'static str>) -> Self {
        self.face.why = why;
        self
    }

    pub fn keys(mut self, k: &'static str) -> Self {
        self.face.keys = Some(k);
        self
    }

    pub fn danger(mut self) -> Self {
        self.face.danger = true;
        self
    }

    pub fn off(mut self, off: bool) -> Self {
        self.face.off |= off;
        self
    }

    /// A choice or a switch: a tick stands where its icon would.
    pub fn on(mut self, on: bool) -> Self {
        (self.face.on, self.face.glyph) = (on, None);
        self
    }
}

type Run<V> = Rc<dyn Fn(&mut V, &mut Window, &mut Context<V>)>;

/// A line of a menu of the view `V`, whose lines run on it; None in a list of them is a rule
/// between groups.
pub struct Item<V> {
    face: Face,
    does: OnView<V>,
}

enum OnView<V> {
    Run(Run<V>),
    List(Vec<Option<Item<V>>>),
}

/// [`act`] for a line that runs on a view.
pub fn item<V: 'static>(
    id: impl Into<SharedString>,
    glyph: char,
    label: impl Into<SharedString>,
    run: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> Item<V> {
    Item { face: Face::new(id.into(), glyph.into(), label.into()), does: OnView::Run(Rc::new(run)) }
}

/// [`list`] for lines that run on a view.
pub fn items<V: 'static>(
    id: impl Into<SharedString>,
    glyph: char,
    label: impl Into<SharedString>,
    lines: Vec<Option<Item<V>>>,
) -> Item<V> {
    Item { face: Face::new(id.into(), glyph.into(), label.into()), does: OnView::List(lines) }
}

impl<V> Item<V> {
    pub fn keys(mut self, k: &'static str) -> Self {
        self.face.keys = Some(k);
        self
    }

    pub fn danger(mut self) -> Self {
        self.face.danger = true;
        self
    }

    pub fn off(mut self, off: bool) -> Self {
        self.face.off |= off;
        self
    }
}

/// The lines of a view's menu.
pub fn lines<V: 'static>(view: &Entity<V>, items: Vec<Option<Item<V>>>) -> Vec<Line> {
    items
        .into_iter()
        .map(|it| {
            let Some(Item { face, does }) = it else { return Line::Rule };
            Line::Act(match does {
                OnView::Run(run) => {
                    let view = view.downgrade();
                    let does = move |window: &mut Window, cx: &mut App| {
                        let _ = view.update(cx, |v, cx| run(v, window, cx));
                    };
                    Act { face, does: Does::Run(Rc::new(does)) }
                }
                OnView::List(items) => {
                    let mut a = list(face.id.clone(), glyph::MORE, face.label.clone(), lines(view, items));
                    let off = a.face.off || face.off;
                    a.face = Face { off, ..face };
                    a
                }
            })
        })
        .collect()
}

/// No rule at an end, none after another, no heading over nothing.
fn tidy(lines: Vec<Line>) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    for l in lines {
        while !matches!(l, Line::Act(_)) && matches!(out.last(), Some(Line::Rule | Line::Head(_))) {
            // A heading stands under a rule; anything else in a row takes the place of the last.
            if matches!((out.last(), &l), (Some(Line::Rule), Line::Head(_))) {
                break;
            }
            out.pop();
        }
        if !(out.is_empty() && matches!(l, Line::Rule)) {
            out.push(l);
        }
    }
    while matches!(out.last(), Some(Line::Rule | Line::Head(_))) {
        out.pop();
    }
    out
}

fn usable(l: &Line) -> bool {
    matches!(l, Line::Act(a) if !a.face.off)
}

/// The next line that can be stood on, round the ends.
fn next(lines: &[Line], now: Option<usize>, down: bool) -> Option<usize> {
    let on: Vec<usize> = (0..lines.len()).filter(|i| usable(&lines[*i])).collect();
    let n = on.len();
    let at = now.and_then(|h| on.iter().position(|i| *i == h));
    let to = match (at, down) {
        _ if n == 0 => return None,
        (None, true) => 0,
        (None, false) => n - 1,
        (Some(i), true) => (i + 1) % n,
        (Some(i), false) => (i + n - 1) % n,
    };
    on.get(to).copied()
}

/// The line that begins with what was typed, the next one after `now` for the same letter again.
fn lettered(lines: &[Line], now: Option<usize>, typed: &str) -> Option<usize> {
    let on: Vec<(usize, &str)> = (lines.iter().enumerate())
        .filter_map(|(i, l)| match l {
            Line::Act(a) if !a.face.off => Some((i, a.face.label.as_ref())),
            _ => None,
        })
        .collect();
    let at = now.and_then(|h| on.iter().position(|(i, _)| *i == h));
    let found = jump::find(on.iter().map(|(_, s)| *s), at, typed)?;
    Some(on[found].0)
}

/// About how high a card of `lines` is.
fn height(lines: &[Line], p: &Palette) -> f32 {
    let line = theme::menu_line(p).as_f32();
    let sum: f32 = lines
        .iter()
        .map(|l| match l {
            Line::Rule => 9.,
            Line::Head(_) => theme::fs(16.).as_f32() + 10.,
            Line::Act(_) => line,
        })
        .sum();
    sum + 2. * EDGE
}

// ---- opening it ---------------------------------------------------------------------------------

/// A menu to be opened.
pub struct Menu {
    at: Point<Pixels>,
    lines: Rc<[Line]>,
    name: &'static str,
    least: f32,
    by_key: bool,
    closed: Option<Do>,
    back: Option<FocusHandle>,
}

impl Menu {
    pub fn new(at: Point<Pixels>, lines: Vec<Line>) -> Self {
        Menu { at, lines: tidy(lines).into(), name: "popup", least: LEAST_W, by_key: false, closed: None, back: None }
    }

    /// What the tests find its card by.
    pub fn named(self, name: &'static str) -> Self {
        Menu { name, ..self }
    }

    pub fn least(self, least: f32) -> Self {
        Menu { least, ..self }
    }

    /// From the keyboard it is there at once, with its first line in light.
    pub fn by_key(self, by_key: bool) -> Self {
        Menu { by_key, ..self }
    }

    /// Where the focus goes once it is closed, when not back to what had it.
    pub fn back(self, to: FocusHandle) -> Self {
        Menu { back: Some(to), ..self }
    }

    /// Once it is closed, whatever closed it, before the line that was picked does its work.
    pub fn closed(self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Menu { closed: Some(Rc::new(f)), ..self }
    }

    /// Opens it in this window, in the place of the one that was open. Nothing opens that has
    /// nothing to press.
    pub fn open(self, window: &mut Window, cx: &mut App) {
        if self.lines.iter().any(usable) {
            host(window, cx).update(cx, |h, cx| h.open(self, window, cx));
        }
    }
}

/// Puts the menu of this window away; false when none is open.
pub fn close(window: &mut Window, cx: &mut App) -> bool {
    host(window, cx).update(cx, |h, cx| h.close(true, window, cx))
}

/// The press at `at` has just closed the menu: a button that opens one leaves it closed then.
pub fn shut_by(at: Point<Pixels>, window: &mut Window, cx: &mut App) -> bool {
    host(window, cx).update(cx, |h, _| h.shut_by.take() == Some(at))
}

/// The press of this click closed the menu it would open again.
pub fn pressed_again(e: &ClickEvent, window: &mut Window, cx: &mut App) -> bool {
    matches!(e, ClickEvent::Mouse(m) if shut_by(m.down.position, window, cx))
}

/// The press was on a text box, which has a menu of its own (cut, copy, paste): the box has just
/// taken the focus with it.
pub fn on_a_box(window: &Window) -> bool {
    window.default_prevented() && crate::app::typing(window)
}

/// A menu under the right button.
pub trait RightMenu: InteractiveElement + Sized {
    /// `lines` are made when it is pressed; with none of them the press goes on to what is under.
    fn right_menu(self, lines: impl Fn(&mut Window, &mut App) -> Vec<Line> + 'static) -> Self {
        self.on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, window, cx| {
            if on_a_box(window) {
                return;
            }
            let menu = Menu::new(e.position, lines(window, cx));
            if menu.lines.is_empty() {
                return;
            }
            cx.stop_propagation();
            // What is around takes the focus on a press unless told not to: the menu has it.
            window.prevent_default();
            menu.open(window, cx);
        })
    }
}

impl<E: InteractiveElement> RightMenu for E {}

// ---- the menu of a window ------------------------------------------------------------------------

#[derive(Default)]
struct Hosts(HashMap<WindowId, Entity<Host>>);

impl gpui_kit::Global for Hosts {}

/// The menu of this window: its root draws it over everything.
pub fn host(window: &mut Window, cx: &mut App) -> Entity<Host> {
    let id = window.window_handle().window_id();
    if let Some(h) = cx.try_global::<Hosts>().and_then(|h| h.0.get(&id)) {
        return h.clone();
    }
    let open: Vec<WindowId> = cx.windows().iter().map(|w| w.window_id()).collect();
    let new = cx.new(|cx| Host::new(window, cx));
    let hosts = &mut cx.default_global::<Hosts>().0;
    hosts.retain(|w, _| open.contains(w));
    hosts.insert(id, new.clone());
    new
}

/// A menu on screen, or on its way out.
struct Shown {
    menu: Menu,
    presence: motion::Presence,
    leaving: bool,
    walk: Walk,
    /// The lists beside it, by the line that opened each: the open one and one on its way out.
    lists: Vec<(usize, motion::Presence)>,
    /// The keys moved last: what they open is there at once.
    kbd: bool,
    spots: Rc<RefCell<Spots>>,
    scroll: ScrollHandle,
    list_scroll: ScrollHandle,
    typed: jump::Typed,
    /// What had the focus, and gets it back.
    back: Option<FocusHandle>,
}

pub struct Host {
    focus: FocusHandle,
    shown: Option<Shown>,
    waits: Option<Task<()>>,
    shut_by: Option<Point<Pixels>>,
    _left: Subscription,
}

/// Which card a line stands in.
#[derive(Clone, Copy, PartialEq)]
enum Card {
    Menu,
    /// The list of a line.
    List(usize),
}

impl Host {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // A dialog opened with its keys, another program: a menu without the keys has nothing to do.
        let _left = cx.on_focus_out(&focus, window, |this, _, window, cx| {
            this.close(false, window, cx);
        });
        Host { focus, shown: None, waits: None, shut_by: None, _left }
    }

    fn open(&mut self, mut menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        // One that is open gives the focus to the next, not back and forth.
        let had = self.shown.as_mut().filter(|s| !s.leaving).and_then(|s| s.back.take());
        self.close(false, window, cx);
        let back = menu.back.take().or(had).or_else(|| window.focused(cx).filter(|f| *f != self.focus));
        let mut walk = Walk::at(window.mouse_position());
        if menu.by_key {
            walk.lit = next(&menu.lines, None, true);
        }
        self.shut_by = None;
        self.shown = Some(Shown {
            presence: if menu.by_key { motion::Presence::shown() } else { motion::Presence::default() },
            kbd: menu.by_key,
            leaving: false,
            walk,
            lists: Vec::new(),
            spots: Rc::default(),
            scroll: ScrollHandle::new(),
            list_scroll: ScrollHandle::new(),
            typed: jump::Typed::default(),
            back,
            menu,
        });
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn live(&mut self) -> Option<&mut Shown> {
        self.shown.as_mut().filter(|s| !s.leaving)
    }

    /// `refocus`: the focus goes back to what had it.
    fn close(&mut self, refocus: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let focused = self.focus.contains_focused(window, cx);
        let Some(s) = self.live() else { return false };
        s.leaving = true;
        let (back, closed) = (s.back.take(), s.menu.closed.take());
        self.waits = None;
        if refocus && focused {
            match back {
                Some(back) => window.focus(&back, cx),
                None => window.blur(cx),
            }
        }
        if let Some(f) = closed {
            // Whoever is told may be the one that is being worked on.
            window.defer(cx, move |window, cx| f(window, cx));
        }
        cx.notify();
        true
    }

    // ---- the pointer -----------------------------------------------------------------------------

    /// One step of the hand; the menu is drawn again when it lit, opened or closed anything.
    fn walk(&mut self, step: &dyn Fn(&mut Walk, &Spots) -> Clock, cx: &mut Context<Self>) -> Clock {
        let Some(s) = self.live() else { return Clock::Goes };
        let was = s.walk.face();
        let clock = step(&mut s.walk, &s.spots.borrow());
        if s.walk.face() != was {
            s.kbd = false;
            s.typed.clear();
            if s.walk.open != was.1 {
                s.list_scroll = ScrollHandle::new();
            }
            cx.notify();
        }
        clock
    }

    fn moved(&mut self, p: Point<Pixels>, cx: &mut Context<Self>) {
        match self.walk(&|w, spots| w.moved(p, spots), cx) {
            Clock::Goes => {}
            Clock::Stops => self.waits = None,
            Clock::Starts(wait) => {
                self.waits = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(wait.time()).await;
                    let over = |w: &mut Walk, spots: &Spots| {
                        w.waited(spots);
                        Clock::Goes
                    };
                    let _ = this.update(cx, |this, cx| this.walk(&over, cx));
                }));
            }
        }
    }

    fn pressed(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.live() else { return };
        if !s.spots.borrow().hold(at) {
            self.close(true, window, cx);
            self.shut_by = Some(at);
        }
    }

    // ---- the keys --------------------------------------------------------------------------------

    /// The lines the keys walk now, and the one they are on.
    fn under_keys(s: &Shown) -> (Rc<[Line]>, Option<usize>, bool) {
        if s.walk.within
            && let Some(list) = s.walk.open.and_then(|i| list_of(&s.menu.lines, i))
        {
            return (list, s.walk.list_lit, true);
        }
        (s.menu.lines.clone(), s.walk.lit, false)
    }

    fn go(&mut self, to: impl FnOnce(&[Line], Option<usize>) -> Option<usize>, cx: &mut Context<Self>) {
        let Some(s) = self.live() else { return };
        let (lines, now, within) = Self::under_keys(s);
        let Some(i) = to(&lines, now) else { return };
        s.kbd = true;
        if within {
            s.walk.enters(Some(i));
            s.list_scroll.scroll_to_item(i);
        } else {
            s.walk.stands(i);
            s.scroll.scroll_to_item(i);
        }
        self.waits = None;
        cx.notify();
    }

    fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        if let Some(s) = self.live() {
            s.typed.clear();
        }
        self.go(|lines, now| next(lines, now, down), cx);
    }

    fn letter(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(letter) = jump::letter(&e.keystroke) else { return };
        cx.stop_propagation();
        let Some(s) = self.live() else { return };
        let typed = s.typed.push(&letter, Instant::now()).to_owned();
        self.go(|lines, now| lettered(lines, now, &typed), cx);
    }

    /// The list of the line the keys are on, with its first line in light; false for a line that
    /// opens none.
    fn enter_list(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(s) = self.live() else { return false };
        let Some(i) = s.walk.lit.filter(|_| !s.walk.within) else { return false };
        let Some(list) = list_of(&s.menu.lines, i) else { return false };
        if s.walk.open != Some(i) {
            s.walk.opens(i);
            s.list_scroll = ScrollHandle::new();
        }
        s.walk.enters(next(&list, None, true));
        s.kbd = true;
        self.waits = None;
        cx.notify();
        true
    }

    /// Out of the list, or out of the menu.
    fn out(&mut self, menu_too: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.live() else { return };
        s.kbd = true;
        if s.walk.back() {
            self.waits = None;
            cx.notify();
        } else if menu_too {
            self.close(true, window, cx);
        }
    }

    /// Enter, Space or a click on line `i` of a card.
    fn pick(&mut self, card: Card, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.live() else { return };
        let lines = match card {
            Card::Menu => s.menu.lines.clone(),
            Card::List(of) => list_of(&s.menu.lines, of).unwrap_or_default(),
        };
        let Some(Line::Act(a)) = lines.get(i).filter(|l| usable(l)) else { return };
        match &a.does {
            Does::Run(run) => {
                let run = run.clone();
                self.close(true, window, cx);
                // After the menu has gone: what it does may open another one, or a dialog that
                // takes the focus for itself.
                window.defer(cx, move |window, cx| run(window, cx));
            }
            Does::List(_) => {
                // At once, without the wait.
                if s.walk.open != Some(i) {
                    s.walk.opens(i);
                    s.list_scroll = ScrollHandle::new();
                }
                self.waits = None;
                cx.notify();
            }
        }
    }

    // ---- drawing ---------------------------------------------------------------------------------

    /// The lines of a card, one under another; `lit`, `press`: whether the hand can do anything here.
    #[allow(clippy::too_many_arguments)]
    fn card(
        &self,
        s: &Shown,
        of: Card,
        lines: &[Line],
        lit: Option<usize>,
        mut list: Option<(usize, AnyElement)>,
        p: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        let live = !s.leaving && !matches!(of, Card::List(i) if s.walk.open != Some(i));
        let scroll = if of == Card::Menu { &s.scroll } else { &s.list_scroll };
        let slots = lines.iter().any(|l| matches!(l, Line::Act(a) if a.face.glyph.is_some() || a.face.on));
        let most = crate::chrome::room(window).height - px(2. * MARGIN + 2.);
        let mut col = div()
            .id(if of == Card::Menu { "menu-lines" } else { "menu-list-lines" })
            .p(px(EDGE - 1.))
            .col()
            .max_h(most)
            .when(live, |d| d.track_scroll(scroll))
            .overflow_y_scroll();
        for (i, l) in lines.iter().enumerate() {
            let a = match l {
                Line::Rule => {
                    col = col.child(div().flex_shrink_0().h(px(1.)).mx(px(6.)).my(px(4.)).bg(p.line));
                    continue;
                }
                Line::Head(name) => {
                    col = col.child(
                        div()
                            .flex_shrink_0()
                            .px(px(10.))
                            .pt(px(6.))
                            .pb(px(4.))
                            .text(11.5, 16.)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_3)
                            .whitespace_nowrap()
                            .child(name.clone()),
                    );
                    continue;
                }
                Line::Act(a) => a,
            };
            let f = &a.face;
            let opens = matches!(a.does, Does::List(_));
            let (fg, ic) = if f.danger { (p.red, p.red) } else { (p.text, p.text_2) };
            let (hover, press) = (p.raise_2, press_shade(p.menu, p.raise_2, p));
            let spots = s.spots.clone();
            // Where the hand finds it, and for a line with a list where the list hangs.
            let list = list.take_if(|(line, _)| *line == i).map(|(_, el)| el);
            let place = canvas(
                move |b, window, cx| {
                    if live {
                        let mut s = spots.borrow_mut();
                        let to = if of == Card::Menu { &mut s.lines } else { &mut s.list_lines };
                        to.push(Spot { line: i, at: b, opens });
                    }
                    list.map(|el| hang(el, b, window, cx))
                },
                |_, list, window, cx| {
                    if let Some(mut list) = list {
                        list.paint(window, cx);
                    }
                },
            )
            .cover();
            let line = div()
                .id(f.id.clone())
                .when(live, |d| {
                    let id = f.id.clone();
                    d.debug_selector(move || id.to_string())
                })
                .relative()
                .flex_shrink_0()
                .w_full()
                .row(10.)
                .px(px(10.))
                .min_h(theme::menu_line(p))
                .rounded(theme::r(5.))
                .text_color(fg)
                .when(lit == Some(i), |d| d.bg(hover));
            let line = if f.off {
                line.opacity(0.4)
                    .when_some(f.why.filter(|_| live), |d, why| d.tooltip(crate::views::tip::tip(why)))
            } else {
                line.child(place).when(live, |d| {
                    d.active(move |s| s.bg(press))
                        .when(opens, |d| {
                            d.on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| this.pick(of, i, window, cx)),
                            )
                        })
                        .when(!opens, |d| {
                            d.on_click(cx.listener(move |this, _, window, cx| this.pick(of, i, window, cx)))
                        })
                })
            };
            col = col.child(
                line.when(slots, |d| {
                    d.child(
                        div()
                            .w(px(16.))
                            .flex_shrink_0()
                            .text_color(ic)
                            .when_some(f.glyph, |d, i| match i {
                                Icon::Glyph(g) => d.child(theme::icon_inherit_as(g, 16., false)),
                                Icon::Named(name) => d.child(theme::svg_icon_inherit(name, 16.)),
                            })
                            .when(f.on, |d| {
                                d.child(theme::svg_icon_inherit("check", 16.).text_color(p.k_text()))
                            }),
                    )
                })
                // The air after it gives way first: the longest one is not cut for a hair's breadth.
                .child(div().flex_auto().min_w_0().flex().child(div().min_w_0().truncate().child(f.label.clone())))
                .child(div().w(px(6.)).ml(px(-10.)).flex_shrink(1000.))
                .when_some(f.keys.filter(|_| !opens), |d, k| {
                    d.child(
                        div()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_size(theme::fs(11.))
                            .text_color(p.text_3)
                            .child(crate::keys::shown(k)),
                    )
                })
                .when(opens, |d| {
                    d.child(theme::svg_icon_inherit("chevron-right", 12.).text_color(p.text_3))
                }),
            );
        }
        let spots = s.spots.clone();
        let whole = canvas(
            move |b, _, _| {
                if live {
                    let mut s = spots.borrow_mut();
                    match of {
                        Card::Menu => s.card = b,
                        Card::List(_) => s.list = Some(b),
                    }
                }
            },
            |_, (), _, _| {},
        )
        .cover();
        div()
            .relative()
            // On its way out it takes no clicks.
            .when(live, |d| d.occlude())
            .min_w(px(if of == Card::Menu { s.menu.least } else { LIST_W }))
            .max_w(theme::fs(MOST_W))
            .bg(p.menu)
            .border_1()
            .border_color(p.line_2)
            .rounded(theme::r(8.))
            .shadow(p.shadow_sm())
            .font_weight(FontWeight::NORMAL)
            .map(|d| match p.look {
                Look::Tablo => d.text(13., 18.),
                // As gpui-kit's menus, which Classic's others are.
                Look::Classic => d.text(14., 18.),
            })
            .child(whole)
            .child(col)
    }
}

fn list_of(lines: &[Line], i: usize) -> Option<Rc<[Line]>> {
    match lines.get(i) {
        Some(Line::Act(Act { does: Does::List(l), face })) if !face.off => Some(l.clone()),
        _ => None,
    }
}

/// Lays `list` out beside the line at `line`: to its right, its first line level with this one; to
/// its left where there is no room, and moved up from the lower edge of the window.
fn hang(list: AnyElement, line: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> AnyElement {
    let beside = line.extend(Edges {
        top: px(EDGE),
        bottom: px(EDGE),
        left: px(EDGE + APART),
        right: px(EDGE + APART),
    });
    let mut el = deferred(
        anchored()
            .attach(beside, Anchor::TopRight)
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(MARGIN))
            .child(list),
    )
    .with_priority(5)
    .into_any_element();
    el.prepaint_as_root(line.origin, AvailableSpace::min_size(), window, cx);
    el
}

/// A list slides out from its menu.
fn slid(el: gpui_kit::Div, v: f32, from_left: bool) -> gpui_kit::Div {
    let shift = motion::DROP * (1. - v) * if from_left { -1. } else { 1. };
    el.opacity(motion::lead(v)).ml(px(shift)).mr(px(-shift))
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The place of the focus is there with nothing open too: a menu may be opened while a frame
        // is being drawn, and a focus that this frame has no place for goes back to the list.
        let nothing = |h: &Self| div().absolute().size_0().track_focus(&h.focus).into_any_element();
        let Some(mut s) = self.shown.take() else {
            return nothing(self);
        };
        let Some(v) = s.presence.tick(!s.leaving, motion::POP_IN, motion::POP_OUT, window, cx) else {
            return nothing(self);
        };
        let p = theme::colors(cx);
        // The lists: the open one, and the last one while it leaves.
        if let Some(i) = s.walk.open
            && !s.lists.iter().any(|(line, _)| *line == i)
        {
            let at_once = s.kbd || !s.lists.is_empty();
            s.lists.push((i, if at_once { motion::Presence::shown() } else { motion::Presence::default() }));
        }
        let mut lists = Vec::new();
        let (open, swapped) = (s.walk.open, s.walk.open.is_some());
        s.lists.retain_mut(|(line, presence)| {
            let here = open == Some(*line);
            // Another list takes its place at once.
            let v = if !here && swapped {
                None
            } else {
                presence.tick(here, motion::POP_IN, motion::POP_OUT, window, cx)
            };
            lists.extend(v.map(|v| (*line, v)));
            v.is_some()
        });
        let from_left = {
            let spots = s.spots.borrow();
            spots.list.is_none_or(|l| l.left() >= spots.card.left())
        };
        *s.spots.borrow_mut() = Spots::default();

        let lines = s.menu.lines.clone();
        let list = lists.first().and_then(|&(line, lv)| {
            let inner = list_of(&lines, line)?;
            let lit = s.walk.list_lit.filter(|_| s.walk.open == Some(line));
            let card = self.card(&s, Card::List(line), &inner, lit, None, &p, window, cx);
            let card = card.when(!s.leaving, |d| d.debug_selector(|| "menu-list".into()));
            Some((line, slid(card, lv.min(v), from_left).into_any_element()))
        });
        // A line stays lit under its list.
        let card = self.card(&s, Card::Menu, &lines, s.walk.lit, list, &p, window, cx);
        let live = !s.leaving;
        let name = s.menu.name;
        let vh = crate::chrome::room(window).height;
        let up = anim::opens_up(s.menu.at.y, height(&lines, &p), vh);
        let card = card
            .when(live, |d| d.debug_selector(move || name.into()))
            .map(|d| motion::drop(d, v, up));
        // To the other side of the pointer where there is no room for it.
        let (corner, anchor) = if up {
            (Anchor::RightCenter, Anchor::BottomLeft)
        } else {
            (Anchor::RightCenter, Anchor::TopLeft)
        };
        let at = Bounds { origin: s.menu.at, size: size(px(0.), px(0.)) };
        let menu = deferred(
            anchored()
                .attach(at, corner)
                .anchor(anchor)
                .snap_to_window_with_margin(px(MARGIN))
                .child(card),
        )
        .with_priority(4);
        self.shown = Some(s);

        let host = cx.entity().downgrade();
        let hand = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let (moves, presses) = (host.clone(), host);
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = moves.update(cx, |h, cx| h.moved(e.position, cx));
                    }
                });
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = presses.update(cx, |h, cx| h.pressed(e.position, window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0();
        div()
            .absolute()
            .when(live, |d| {
                d.track_focus(&self.focus)
                    .key_context(MENU)
                    .on_action(cx.listener(|h, _: &MenuPrev, _, cx| h.step(false, cx)))
                    .on_action(cx.listener(|h, _: &MenuNext, _, cx| h.step(true, cx)))
                    .on_action(cx.listener(|h, _: &MenuInto, _, cx| {
                        h.enter_list(cx);
                    }))
                    .on_action(cx.listener(|h, _: &MenuPick, window, cx| {
                        if h.enter_list(cx) {
                            return;
                        }
                        let Some(s) = h.live() else { return };
                        let (card, line) = match (s.walk.within, s.walk.open) {
                            (true, Some(of)) => (Card::List(of), s.walk.list_lit),
                            _ => (Card::Menu, s.walk.lit),
                        };
                        if let Some(i) = line {
                            h.pick(card, i, window, cx);
                        }
                    }))
                    .on_action(cx.listener(|h, _: &MenuBack, window, cx| h.out(false, window, cx)))
                    .on_action(cx.listener(|h, _: &MenuClose, window, cx| h.out(true, window, cx)))
                    .on_key_down(cx.listener(|h, e: &KeyDownEvent, _, cx| h.letter(e, cx)))
                    .child(hand)
            })
            .child(menu)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(label: &'static str) -> Line {
        act(label, glyph::COPY, label, |_, _| {}).into()
    }

    fn said(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|l| match l {
                Line::Rule => "—".to_owned(),
                Line::Head(h) => format!("[{h}]"),
                Line::Act(a) => a.face.label.to_string(),
            })
            .collect()
    }

    #[test]
    fn a_menu_put_together_of_what_there_is_has_no_loose_rules() {
        let menu = tidy(vec![
            Line::Rule,
            line("One"),
            Line::Rule,
            Line::Rule,
            Line::Head("Empty".into()),
            Line::Rule,
            Line::Head("Two".into()),
            line("Three"),
            Line::Rule,
            Line::Head("Nothing".into()),
        ]);
        assert_eq!(said(&menu), ["One", "—", "[Two]", "Three"]);
        assert!(tidy(vec![Line::Rule, Line::Head("x".into())]).is_empty());
    }

    #[test]
    fn the_keys_walk_what_can_be_pressed() {
        let menu = [line("Pause"), Line::Rule, act("off", glyph::COPY, "Play", |_, _| {}).off(true).into(), line("Copy"), line("Check")];
        assert_eq!(next(&menu, None, true), Some(0));
        assert_eq!(next(&menu, Some(0), true), Some(3), "over the rule and the line that is off");
        assert_eq!(next(&menu, Some(4), true), Some(0), "round the end");
        assert_eq!(next(&menu, None, false), Some(4));
        assert_eq!(next(&[Line::Rule], None, true), None);
        assert_eq!(lettered(&menu, Some(0), "c"), Some(3));
        assert_eq!(lettered(&menu, Some(3), "c"), Some(4), "the same letter goes on");
        assert_eq!(lettered(&menu, None, "p"), Some(0), "not the one that is off");
        assert_eq!(lettered(&menu, None, "ch"), Some(4));
        assert_eq!(lettered(&menu, None, "z"), None);
    }

    #[test]
    fn a_line_whose_list_has_nothing_to_press_is_off() {
        assert!(!usable(&list("a", glyph::MORE, "More", vec![Line::Rule]).into()));
        assert!(usable(&list("a", glyph::MORE, "More", vec![line("One")]).into()));
    }
}
