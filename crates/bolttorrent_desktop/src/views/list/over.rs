//! What the pointer brings to a row of the list, in both views: a shade, a deeper one under a press, the
//! row's buttons and its grip (round 44: «когда я навожусь на что-либо, почему-то подлагивает»).
//!
//! It is a view of its own, laid over the list by `app.rs`, because the list is a cached one: to change
//! a single row the whole of it was built, laid out and painted again, a dozen times for every row the
//! pointer passed. Now the pointer touches this layer alone: a shade or two and four buttons, however
//! long the list is.
//!
//! It knows the rows from what the list left when it was last drawn (`ListView::shown`, its steps and its
//! scroll) and is laid out after the list in the same frame, so a scroll takes it along. The shade is
//! see-through and lies over the words; the buttons stand on the row's own colour. Each row left behind
//! goes out by itself.

use std::{cell::RefCell, rc::Rc};

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Context, DispatchPhase, Entity, Hitbox, HitboxBehavior,
    Hsla, IntoElement, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement as _, Pixels, Point, Render, Styled as _, Window, canvas, div, linear_color_stop,
    linear_gradient, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{StateName, Torrent},
    model::ViewMode,
    motion::{self, touch::Hand},
    theme::{self, Palette, Words as _},
    views::tablo::anim::pressed,
};

use super::{ListView, row::TOOLS_W};

/// A row in sight, as the list drew it.
#[derive(Clone, Debug)]
pub(super) struct Shown {
    pub hash: String,
    /// Its place among the lines (`ListView::steps`).
    pub line: usize,
    /// The colour under its words.
    pub ground: Hsla,
    pub selected: bool,
    /// The first and the last line of the list: their corners are the panel's.
    pub edge: (bool, bool),
}

pub struct ListOver {
    list: Entity<ListView>,
    hand: Rc<RefCell<Under>>,
}

/// What the layer knows of the pointer.
#[derive(Default)]
struct Under {
    /// It is over the list, and nothing lies between.
    inside: bool,
    row: Option<String>,
    /// The rows that are lit, or still going out.
    rows: Vec<(String, Hand)>,
}

/// No more rows than this go out at once: a quick hand leaves a tail, not a curtain.
const TAIL: usize = 6;
/// The buttons come so far from the right.
const COME: f32 = 6.;
/// Where the colour under the buttons begins to cover a long name.
const VEIL: f32 = 22.;

impl ListOver {
    pub fn new(list: Entity<ListView>) -> Self {
        Self { list, hand: Rc::default() }
    }
}

impl Render for ListOver {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let _prof = crate::prof::probe("list_over");
        let (list, hand) = (self.list.clone(), self.hand.clone());
        let (l, h) = (list.clone(), hand.clone());
        // Built while it is placed: the list, drawn just before, has said by then where its rows are.
        canvas(
            move |_, window, cx| {
                let area = l.read(cx).scroll.bounds();
                let hit = window.insert_hitbox(area, HitboxBehavior::Normal);
                let mut el = l.update(cx, |v, cx| v.over(&mut h.borrow_mut(), window, cx));
                if let Some(el) = &mut el {
                    let room = area.size.map(AvailableSpace::Definite);
                    el.prepaint_as_root(area.origin, room, window, cx);
                }
                (hit, el)
            },
            move |_: Bounds<Pixels>, (hit, mut el): (Hitbox, Option<AnyElement>), window, cx| {
                if let Some(el) = &mut el {
                    el.paint(window, cx);
                }
                // Something came between, or went: the next frame knows.
                let inside = inside(&hit, window, cx);
                if std::mem::replace(&mut hand.borrow_mut().inside, inside) != inside {
                    window.request_animation_frame();
                }
                listen(list, hand, hit, window);
            },
        )
        .cover()
    }
}

fn inside(hit: &Hitbox, window: &Window, cx: &App) -> bool {
    hit.is_hovered(window) && !cx.has_active_drag()
}

fn listen(list: Entity<ListView>, hand: Rc<RefCell<Under>>, hit: Hitbox, window: &mut Window) {
    let view = window.current_view();
    let (l, h, at) = (list.clone(), hand.clone(), hit.clone());
    window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
        // A row that is pressed keeps the hand until it lets go.
        if phase != DispatchPhase::Capture || e.pressed_button.is_some() && !cx.has_active_drag() {
            return;
        }
        let inside = inside(&at, window, cx);
        let row = inside.then(|| l.read(cx).row_at(e.position)).flatten();
        let was = {
            let mut u = h.borrow_mut();
            u.inside = inside;
            if u.row == row {
                return;
            }
            std::mem::replace(&mut u.row, row.clone())
        };
        l.update(cx, |v, cx| v.pointed(was, row, cx));
        cx.notify(view);
    });
    let (l, h) = (list, hand.clone());
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture {
            return;
        }
        h.borrow_mut().inside = false;
        let was = h.borrow_mut().row.take();
        if was.is_some() {
            l.update(cx, |v, cx| v.pointed(was, None, cx));
            cx.notify(view);
        }
    });
    let h = hand.clone();
    window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
        if phase == DispatchPhase::Capture
            && e.button == MouseButton::Left
            && hit.is_hovered(window)
            && h.borrow_mut().press(true)
        {
            cx.notify(view);
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture && hand.borrow_mut().press(false) {
            cx.notify(view);
        }
    });
}

impl Under {
    /// The button goes down on the row under the pointer, or up again; whether that changed anything.
    fn press(&mut self, down: bool) -> bool {
        let row = self.row.clone();
        let mut some = false;
        for (hash, hand) in &mut self.rows {
            some |= hand.press(down && Some(&*hash) == row.as_ref());
        }
        some
    }

    /// The rows as they are this frame, with the one under the pointer among them.
    fn look(&mut self, row: Option<String>, still: bool) {
        self.row = row;
        if let Some(row) = &self.row
            && !self.rows.iter().any(|(h, _)| h == row)
        {
            self.rows.push((row.clone(), Hand::new(false)));
        }
        for (hash, hand) in &mut self.rows {
            hand.look(Some(&*hash) == self.row.as_ref(), still);
        }
        let row = self.row.clone();
        self.rows.retain(|(h, hand)| Some(h) == row.as_ref() || !still && hand.now().0 > 0.004);
        let over = self.rows.len().saturating_sub(TAIL);
        self.rows.drain(..over);
    }
}

impl ListView {
    /// The torrent whose row is there, among those in sight.
    fn row_at(&self, at: Point<Pixels>) -> Option<String> {
        let b = self.scroll.bounds();
        if !b.contains(&at) {
            return None;
        }
        let y = (at.y - b.top() - self.scroll.offset().y).as_f32();
        if y >= self.steps.height() {
            return None;
        }
        let line = self.steps.at(y);
        self.shown.iter().find(|s| s.line == line).map(|s| s.hash.clone())
    }

    /// The pointer went from one row to another. The list itself is drawn anew only when it leaves the
    /// rows: what waited for it to go takes its place then (`calm.rs`).
    fn pointed(&mut self, was: Option<String>, row: Option<String>, cx: &mut Context<Self>) {
        if was.is_some() && row.is_none() {
            cx.notify();
        }
        self.hovered = row;
    }

    /// The layer over the rows in sight; None while the pointer is elsewhere and nothing goes out.
    fn over(&mut self, hand: &mut Under, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // The rows may have moved under a pointer that rests: a scroll, another order.
        let row = hand.inside.then(|| self.row_at(window.mouse_position())).flatten();
        if self.hovered != row {
            self.hovered = row.clone();
        }
        hand.look(row, motion::touch::still(cx));
        // Whoever walks with Tab sees the buttons of the selected row before coming to them; the
        // table's selected row keeps them while its whole name fits beside them.
        let table = self.model.read(cx).view == ViewMode::Table;
        let keeps = self.shown.iter().find(|s| s.selected && (theme::walking() || table)).cloned();
        if hand.rows.is_empty() && keeps.is_none() {
            return None;
        }
        let p = theme::colors(cx);
        let snap = self.model.read(cx).snap.clone()?;
        let find = |hash: &str| snap.torrents.iter().find(|t| t.info_hash == hash);
        let mut layer = div().size_full().relative().overflow_hidden();
        for (hash, h) in &hand.rows {
            let Some(shown) = self.shown.iter().find(|s| s.hash == *hash).cloned() else { continue };
            let Some(t) = find(hash) else { continue };
            let (lit, push, moving) = h.now();
            if moving {
                window.request_animation_frame();
            }
            let under = Some(hash) == hand.row.as_ref();
            layer = layer.child(self.lit_row(t, &shown, (lit, push), under, &p, window, cx));
        }
        if let Some(shown) = keeps.filter(|s| !hand.rows.iter().any(|(h, _)| *h == s.hash))
            && let Some(t) = find(&shown.hash)
            && (!table || self.table.whole_name(window, t))
        {
            let tools = self.tools_of(t, &shown, shown.ground, 1., &p, cx);
            layer = layer.child(self.box_of(&shown).children(tools));
        }
        Some(layer.into_any_element())
    }

    /// The place of a row in the layer.
    fn box_of(&self, shown: &Shown) -> gpui_kit::Div {
        let top = self.steps.top(shown.line);
        let high = self.steps.top(shown.line + 1) - top;
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(top) + self.scroll.offset().y)
            .h(px(high))
    }

    #[allow(clippy::too_many_arguments)]
    fn lit_row(
        &self,
        t: &Torrent,
        shown: &Shown,
        (lit, push): (f32, f32),
        under: bool,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shade = shade(p);
        let shade = theme::mix(pressed(shade, p.text), shade, push);
        let shade = shade.opacity(lit);
        // Under a corner of the panel it is round as well, and so is one half scrolled out of sight.
        let top = px(self.steps.top(shown.line)) + self.scroll.offset().y;
        let radius = theme::r_in(16., 1.);
        let heads = self.model.read(cx).view == ViewMode::Table;
        let first = !heads && (shown.edge.0 || top < px(0.));
        // A line stays between two rows.
        let line = if shown.edge.1 { 0. } else { 1. };
        let ground = theme::over(shade, shown.ground);
        let grip = under.then(|| self.grip(t, if heads { 1. } else { 2. }, p, cx)).flatten();
        let tools = if heads && !under && shown.selected && self.table.whole_name(window, t) {
            // The table's selected row keeps its buttons.
            self.tools_of(t, shown, ground, 1., p, cx)
        } else {
            self.tools_of(t, shown, ground, lit, p, cx)
        };
        self.box_of(shown)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bottom(px(line))
                    .when(first, |d| d.rounded_t(radius))
                    .when(shown.edge.1, |d| d.rounded_b(radius))
                    .bg(shade),
            )
            .children(tools)
            .children(grip)
            .into_any_element()
    }

    /// The buttons of a row on a piece of its own colour, `v` of the way in: over the strip's columns,
    /// or where the speed is; in the table at the end of the name.
    fn tools_of(
        &self,
        t: &Torrent,
        shown: &Shown,
        ground: Hsla,
        v: f32,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::Div> {
        // The colour comes first and the buttons on it: at no moment does the bar strike through them.
        let come = px(-COME * (1. - v));
        let cover = motion::lead(v);
        let buttons = ((v - 0.25) / 0.75).clamp(0., 1.);
        if self.model.read(cx).view == ViewMode::Table {
            let (left, w) = self.table.tools_at();
            let veil = linear_gradient(
                90.,
                linear_color_stop(ground.opacity(0.), 0.),
                linear_color_stop(ground, 1.),
            );
            return Some(
                div()
                    .absolute()
                    .top_0()
                    .bottom(px(1.))
                    .left(px(left - VEIL))
                    .w(px(w + VEIL))
                    .flex()
                    .child(div().w(px(VEIL)).h_full().bg(veil).opacity(cover))
                    .child(
                        div()
                            .relative()
                            .w(px(w))
                            .h_full()
                            .middle()
                            .child(div().cover().bg(ground).opacity(cover))
                            .child(self.tools(t, shown.selected, p, cx).ml(-come).opacity(buttons)),
                    ),
            );
        }
        let plan = self.plan;
        let beside = plan.beside();
        // An error's way out stands at the end of its row and stays there.
        if !beside && t.state == StateName::Error {
            return None;
        }
        let (w, h) = match beside {
            true => (TOOLS_W, super::bar::TOOLS_H),
            false => (plan.side.max(TOOLS_W), super::row_height() - 2.),
        };
        let row_h = super::row_height();
        let top = if beside { (row_h - super::bar::STRIP_H) / 2. + super::bar::TOOLS_TOP } else { 1. };
        // The columns lie under all of the road, an error's sentence under the buttons alone.
        let wide = match plan.strip.filter(|_| beside && t.state != StateName::Error) {
            Some(strip) => strip - super::bar::TAIL,
            None => w + VEIL,
        };
        Some(
            div()
                .absolute()
                .right(px(plan.tools_right()))
                .top(px(top))
                .w(px(wide))
                .h(px(h))
                .child(div().cover().bg(ground).opacity(cover))
                .child(
                    div()
                        .absolute()
                        .right(come)
                        .top_0()
                        .bottom_0()
                        .row(0.)
                        .opacity(buttons)
                        .child(self.row_tools(t, beside, shown.selected, p, cx)),
                ),
        )
    }
}

/// The shade of a row under the pointer: see-through in every theme, for it lies over the words.
fn shade(p: &Palette) -> Hsla {
    if p.raise.a < 0.5 { p.raise } else { p.raise_2 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_left_behind_goes_out_by_itself_and_the_tail_is_short() {
        let mut u = Under::default();
        u.look(Some("a".into()), false);
        u.look(Some("b".into()), false);
        let names = |u: &Under| u.rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>();
        assert_eq!(names(&u), ["a", "b"], "the one before still goes out");
        for i in 0..20 {
            u.look(Some(format!("{i}")), false);
        }
        assert!(u.rows.len() <= TAIL && u.rows.last().unwrap().0 == "19");
        // Without motion only the row under the pointer is lit.
        u.look(Some("c".into()), true);
        assert_eq!(names(&u), ["c"]);
        u.look(None, true);
        assert!(u.rows.is_empty());
    }

    #[test]
    fn a_press_belongs_to_the_row_under_the_pointer() {
        let mut u = Under::default();
        assert!(!u.press(true), "no row there");
        u.look(Some("a".into()), true);
        assert!(u.press(true) && !u.press(true));
        assert!(u.press(false) && !u.press(false));
    }

    #[test]
    fn the_shade_never_hides_the_words() {
        for preset in crate::theme::PRESETS {
            let p = Palette::of(&preset.tokens, true, crate::api::Kind::Air, false, crate::prefs::Look::Tablo, None);
            assert!(shade(&p).a < 0.25, "{}", shade(&p).a);
        }
    }
}
