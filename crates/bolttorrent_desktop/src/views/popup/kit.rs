//! The same way into a list for the menus gpui-kit draws (Classic's, the remote page's). They open
//! a list beside its line by themselves, but at once, and the first line crossed on the way there
//! takes over. [`guarded`] stands around such a menu and keeps the pointer's moves from it while
//! the pointer heads for the open list ([`super::aim::Aim`]), and for a moment when it comes onto a
//! line that opens one, so that passing down the menu opens nothing.
//!
//! gpui-kit does not say where its lines are. Those that do something are drawn by
//! `theme::menu_item` and its kin, and each notes where it was ([`note`]): a line of the menu that
//! is none of those opens a list (or is a rule), and the lines beside the menu are the list's.

use std::{cell::RefCell, time::Duration};

use gpui_kit::component::menu::PopupMenu;
use gpui_kit::{
    App, Bounds, Context, DispatchPhase, Div, Edges, Entity, HitboxBehavior, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, ParentElement as _, Pixels, PlatformInput, Point, Styled as _,
    Task, Window, canvas, div, px,
};

use super::aim::{Aim, OPENS, RESTS, Way};
use crate::theme::Words as _;

thread_local! {
    /// The lines of gpui-kit's menus in the frame being drawn.
    static LINES: RefCell<Vec<Bounds<Pixels>>> = const { RefCell::new(Vec::new()) };
}

/// For a line of a gpui-kit menu: notes where it is.
pub fn note() -> impl IntoElement {
    canvas(|b, _, _| LINES.with(|l| l.borrow_mut().push(b)), |_, (), _, _| {}).cover()
}

/// A menu on screen, or a list beside its line.
struct Card {
    at: Bounds<Pixels>,
    /// The lines that note themselves.
    lines: Vec<Bounds<Pixels>>,
}

impl Card {
    /// The line at `p` that opens a list: how many of the noted ones are over it, and which one
    /// in the gap between them. None on a noted one, by its height: its words are noted, not its
    /// icon. A rule in the gap moves the count a little; then one line is two for a while, and
    /// is waited for twice.
    fn opener(&self, p: Point<Pixels>) -> Option<(usize, usize)> {
        if self.lines.iter().any(|l| l.top() <= p.y && p.y < l.bottom()) {
            return None;
        }
        let over = self.lines.iter().filter(|l| l.bottom() <= p.y);
        let (n, from) = over.fold((0, self.at.top()), |(n, y), l| (n + 1, y.max(l.bottom())));
        let high = self.lines[0].size.height.as_f32() + 2.;
        Some((n, ((p.y - from).as_f32() / high) as usize))
    }
}

/// From the words of a line to the edge of its card: gpui-kit's padding, and the place of an icon.
const SIDE: f32 = 13.;
const ICON: f32 = 24.;
const END: f32 = 5.;

/// The lines drawn last, for the tests of the window: gpui-kit's own have no names to find them by.
#[cfg(test)]
pub fn drawn() -> Vec<Bounds<Pixels>> {
    LINES.with(|l| l.borrow().clone())
}

/// The menus on screen, from the first, which lies at `first`, to the list opened last. The lines
/// of one end at the same place.
fn cards(lines: &[Bounds<Pixels>], first: Bounds<Pixels>) -> Vec<Card> {
    let mut out: Vec<Card> = Vec::new();
    for l in lines {
        let same = |c: &&mut Card| (c.lines[0].right() - l.right()).as_f32().abs() < 2.;
        match out.iter_mut().find(same) {
            Some(c) => c.lines.push(*l),
            None => out.push(Card { at: first, lines: vec![*l] }),
        }
    }
    let mut under = first;
    for c in out.iter_mut().skip(1) {
        let all = c.lines.iter().skip(1).fold(c.lines[0], |a, b| a.union(b));
        c.at = all.extend(Edges { left: px(SIDE + ICON), right: px(SIDE), top: px(END), bottom: px(END) });
        // It may have no icons; it does not begin before its menu ends.
        if c.at.center().x > under.center().x && c.at.left() < under.right() + px(2.) {
            let right = c.at.right();
            c.at.origin.x = under.right() + px(2.);
            c.at.size.width = right - c.at.origin.x;
        }
        under = c.at;
    }
    out
}

/// A line that opens a list: the menu it is in, and its place there ([`Card::opener`]).
type Opener = (usize, (usize, usize));

#[derive(Default)]
struct Held {
    /// The pointer left the line whose list is open, and may be on its way there.
    aim: Option<Aim>,
    /// The lines of the menu lie under a sheet: the pointer crosses them on its way.
    sheet: bool,
    /// The line that opens a list the pointer came to last, and whether it was let open it.
    opener: Option<(Opener, bool)>,
    /// The one the pointer is on.
    over: Option<Opener>,
    last: Option<Point<Pixels>>,
    waits: Option<Task<()>>,
}

impl Held {
    /// Once the wait is over gpui-kit looks where the pointer is, as the menu is drawn again.
    fn wait(&mut self, time: Duration, window: &Window, cx: &mut Context<Self>) {
        self.waits = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(time).await;
            let _ = this.update_in(cx, |this, window, cx| {
                (this.sheet, this.waits) = (false, None);
                this.opener = this.over.map(|o| (o, true));
                // From here it may set off to the list that opens now.
                this.aim = this.last.filter(|_| this.over.is_some()).map(Aim::new);
                window.refresh();
                cx.notify();
            });
        }));
    }

    fn lay(&mut self, sheet: bool, cx: &mut Context<Self>) {
        if self.sheet != sheet {
            self.sheet = sheet;
            cx.notify();
        }
    }

    /// Whether this move is kept from the menu.
    fn moved(
        &mut self,
        p: Point<Pixels>,
        cards: &[Card],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.last.replace(p) == Some(p) {
            return self.waits.is_some();
        }
        // The menu the pointer is in, and the list open beside it; over the gap between the two it
        // is on its way to the last one.
        let at = cards.iter().rposition(|c| c.at.contains(&p));
        let list = match at {
            Some(i) => cards.get(i + 1),
            None => cards.last().filter(|_| self.aim.is_some()),
        };
        self.over = at.and_then(|i| Some((i, cards[i].opener(p)?)));
        match (list, &mut self.aim) {
            (Some(list), Some(aim)) => match aim.way(p, list.at) {
                Way::Off => self.aim = None,
                way => {
                    if way == Way::Nearer || self.waits.is_none() {
                        self.wait(RESTS, window, cx);
                    }
                    if at == Some(0) {
                        self.lay(true, cx);
                    }
                    return true;
                }
            },
            _ => self.aim = None,
        }
        self.lay(false, cx);
        match (self.over, self.opener) {
            (None, _) => (self.opener, self.waits) = (None, None),
            (Some(o), Some((was, true))) if o == was => {
                self.waits = None;
                self.aim = Some(Aim::new(p));
            }
            (Some(o), Some((was, false))) if o == was => return true,
            (Some(o), _) => {
                self.opener = Some((o, false));
                self.wait(OPENS, window, cx);
                return true;
            }
        }
        false
    }
}

/// `menu` with the way into its lists held open.
pub fn guarded(menu: &Entity<PopupMenu>, window: &mut Window, cx: &mut App) -> Div {
    let held = window.use_keyed_state(("menu-way", menu.entity_id()), cx, |_, _| Held::default());
    let sheet = held.read(cx).sheet;
    let clear = canvas(|_, _, _| LINES.with(|l| l.borrow_mut().clear()), |_, (), _, _| {}).cover();
    // Over the menu and under its lists, which are drawn after everything of the menu.
    let hand = canvas(
        move |b, window, _| {
            if sheet {
                window.insert_hitbox(b, HitboxBehavior::BlockMouseExceptScroll);
            }
        },
        move |b, (), window, _| {
            let cards = cards(&LINES.with(|l| l.borrow().clone()), b);
            let presses = held.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && held.update(cx, |h, cx| h.moved(e.position, &cards, window, cx))
                {
                    cx.stop_propagation();
                }
            });
            // A press is for the line under the pointer, sheet or no sheet.
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || e.button != MouseButton::Left || !presses.read(cx).sheet {
                    return;
                }
                presses.update(cx, |h, cx| {
                    (h.aim, h.waits) = (None, None);
                    h.lay(false, cx);
                });
                cx.stop_propagation();
                let press = PlatformInput::MouseDown(e.clone());
                window.defer(cx, move |window, cx| {
                    window.draw(cx).clear(cx);
                    window.dispatch_event(press, cx);
                });
            });
        },
    )
    .cover();
    div().relative().child(clear).child(menu.clone()).child(hand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{point, size};

    #[test]
    fn the_lines_of_a_menu_and_of_its_lists_are_told_apart() {
        let line = |x: f32, y: f32, w: f32| Bounds { origin: point(px(x), px(y)), size: size(px(w), px(24.)) };
        let all = [line(30., 10., 200.), line(30., 36., 200.), line(270., 40., 160.), line(30., 90., 200.), line(270., 66., 160.)];
        let first = Bounds { origin: point(px(-10.), px(5.)), size: size(px(253.), px(120.)) };
        let cards = cards(&all, first);
        assert_eq!(cards.iter().map(|c| c.lines.len()).collect::<Vec<_>>(), [3, 2]);
        assert_eq!(cards[0].at, first);
        // By its icons it would begin over the menu.
        assert_eq!((cards[1].at.left(), cards[1].at.right()), (px(245.), px(443.)));
        // By the icon of a line one is on it; between two of them is one that opens a list.
        assert_eq!(cards[0].opener(point(px(0.), px(20.))), None);
        assert_eq!(cards[0].opener(point(px(40.), px(80.))), Some((2, 0)));
        assert_eq!(cards[0].opener(point(px(40.), px(120.))), Some((3, 0)));
    }
}
