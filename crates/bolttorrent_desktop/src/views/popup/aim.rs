//! The way of a pointer through a menu whose lines open lists beside them.
//!
//! A list hangs to the side of its line, so the shortest way into it is a diagonal over the lines
//! below. [`Aim`] knows that way: the triangle from where the pointer left the line to the two near
//! corners of the list. While the pointer moves on in it the lines it crosses do not take over;
//! once it stops or turns away they do. [`Walk`] is the whole walk: which line is lit, which list
//! is open, and what to wait for. It has no clock and no window: the menus give it the pointer and
//! the places of the last frame, and call [`Walk::waited`] when a wait is over. Our own menus walk
//! by it (`popup`), and gpui-kit's, which open their lists by themselves, are held by the same
//! [`Aim`] (`popup::kit`).

use std::time::Duration;

use gpui_kit::{Bounds, Pixels, Point};

/// A line that opens a list opens it after the pointer has been on it for this long: passing down
/// the menu opens nothing.
pub const OPENS: Duration = Duration::from_millis(100);
/// A pointer on its way to a list may stand still for this long before the line under it takes over.
pub const RESTS: Duration = Duration::from_millis(220);
/// A list stays for this long after the pointer went on to another line: the way back is short.
pub const STAYS: Duration = Duration::from_millis(200);

/// The triangle begins this far behind the pointer: at its very tip there is no room to aim.
const BEHIND: f32 = 6.;
/// It ends this far over and under the list: a hand does not draw a ruler's line.
const SLACK: f32 = 10.;
/// So far back from the nearest it came is turning away.
const BACK: f32 = 8.;

/// Whether the pointer still heads for the open list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It came nearer.
    Nearer,
    /// It is on the way, but no nearer than it was.
    Stands,
    Off,
}

/// A pointer that may be on its way to the list beside the line it stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    from: Point<Pixels>,
    /// How far from the list it was at the nearest.
    near: f32,
}

impl Aim {
    pub fn new(from: Point<Pixels>) -> Self {
        Aim { from, near: f32::INFINITY }
    }

    /// The pointer is at `p` now; `list` is where the list lies.
    pub fn way(&mut self, p: Point<Pixels>, list: Bounds<Pixels>) -> Way {
        let left = far(self.from, p, list);
        // The first look measures from where it set off.
        let near = self.near.min(far(self.from, self.from, list));
        if left < 0. || !inside(p, corners(self.from, list)) || left > near + BACK {
            return Way::Off;
        }
        if left < near - 0.5 {
            self.near = left;
            return Way::Nearer;
        }
        self.near = near;
        Way::Stands
    }
}

/// The list opened to the right of a pointer at `from`, else to its left.
fn to_the_right(from: Point<Pixels>, list: Bounds<Pixels>) -> bool {
    list.center().x >= from.x
}

/// How far `p` has to go to the near edge of the list; less than nothing past it.
fn far(from: Point<Pixels>, p: Point<Pixels>, list: Bounds<Pixels>) -> f32 {
    if to_the_right(from, list) {
        (list.left() - p.x).as_f32()
    } else {
        (p.x - list.right()).as_f32()
    }
}

/// The triangle from behind `from` to the near corners of the list.
fn corners(from: Point<Pixels>, list: Bounds<Pixels>) -> [(f32, f32); 3] {
    let (edge, behind) = if to_the_right(from, list) {
        (list.left(), -BEHIND)
    } else {
        (list.right(), BEHIND)
    };
    [
        (from.x.as_f32() + behind, from.y.as_f32()),
        (edge.as_f32(), list.top().as_f32() - SLACK),
        (edge.as_f32(), list.bottom().as_f32() + SLACK),
    ]
}

fn inside(p: Point<Pixels>, [a, b, c]: [(f32, f32); 3]) -> bool {
    let p = (p.x.as_f32(), p.y.as_f32());
    let side = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let sides = [side(a, b), side(b, c), side(c, a)];
    sides.iter().all(|s| *s >= 0.) || sides.iter().all(|s| *s <= 0.)
}

/// A line of a menu that can be stood on, where it was drawn.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub line: usize,
    pub at: Bounds<Pixels>,
    /// It opens a list.
    pub opens: bool,
}

/// Where a menu and its open list were drawn.
#[derive(Clone, Debug, Default)]
pub struct Spots {
    pub card: Bounds<Pixels>,
    pub lines: Vec<Spot>,
    pub list: Option<Bounds<Pixels>>,
    pub list_lines: Vec<Spot>,
}

impl Spots {
    /// On the menu or on its list.
    pub fn hold(&self, p: Point<Pixels>) -> bool {
        self.card.contains(&p) || self.list.is_some_and(|l| l.contains(&p))
    }
}

/// The line of a card under `p`; one that is scrolled out of the card is under nothing.
fn on(card: Bounds<Pixels>, lines: &[Spot], p: Point<Pixels>) -> Option<Spot> {
    lines.iter().find(|s| card.contains(&p) && s.at.contains(&p)).copied()
}

/// What a menu waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    /// The pointer rests on a line that opens a list.
    Opens(usize),
    /// It stopped on its way to the open list.
    Rests,
    /// It went on to another line.
    Closes,
}

impl Wait {
    pub fn time(self) -> Duration {
        match self {
            Wait::Opens(_) => OPENS,
            Wait::Rests => RESTS,
            Wait::Closes => STAYS,
        }
    }
}

/// What becomes of the wait that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    Goes,
    Stops,
    Starts(Wait),
}

/// Where the hand is in an open menu.
#[derive(Clone, Debug, Default)]
pub struct Walk {
    /// The line in light.
    pub lit: Option<usize>,
    /// The line whose list is open.
    pub open: Option<usize>,
    /// The hand is in the list: the keys walk that.
    pub within: bool,
    /// The line in light in the list.
    pub list_lit: Option<usize>,
    aim: Option<Aim>,
    last: Option<Point<Pixels>>,
    waits: Option<Wait>,
}

impl Walk {
    /// The hand of a menu that opens with the pointer at `p`.
    pub fn at(p: Point<Pixels>) -> Self {
        Walk { last: Some(p), ..Walk::default() }
    }

    /// What is lit and open: a menu is drawn again when that changes.
    pub fn face(&self) -> (Option<usize>, Option<usize>, bool, Option<usize>) {
        (self.lit, self.open, self.within, self.list_lit)
    }

    /// The pointer moved to `p`.
    pub fn moved(&mut self, p: Point<Pixels>, spots: &Spots) -> Clock {
        // Windows says that the pointer moved when the window under it did.
        if self.last.replace(p) == Some(p) {
            return Clock::Goes;
        }
        let clock = self.step(p, spots);
        match clock {
            Clock::Goes => {}
            Clock::Stops => self.waits = None,
            Clock::Starts(w) => self.waits = Some(w),
        }
        clock
    }

    fn step(&mut self, p: Point<Pixels>, spots: &Spots) -> Clock {
        if let (Some(open), Some(list)) = (self.open, spots.list) {
            if list.contains(&p) {
                (self.lit, self.within, self.aim) = (Some(open), true, None);
                if let Some(s) = on(list, &spots.list_lines, p) {
                    self.list_lit = Some(s.line);
                }
                return Clock::Stops;
            }
            if let Some(aim) = &mut self.aim
                && on(spots.card, &spots.lines, p).is_none_or(|s| s.line != open)
            {
                match aim.way(p, list) {
                    Way::Nearer => return Clock::Starts(Wait::Rests),
                    Way::Stands if self.waits.is_some() => return Clock::Goes,
                    Way::Stands => return Clock::Starts(Wait::Rests),
                    Way::Off => self.aim = None,
                }
            }
        }
        let Some(at) = on(spots.card, &spots.lines, p) else {
            // Beside the menu, on a rule or on a line that is off: all stays as it is. The list
            // keeps the light it had while the hand is out of both.
            return if self.waits == Some(Wait::Rests) { Clock::Stops } else { Clock::Goes };
        };
        let was = self.lit.replace(at.line);
        (self.within, self.list_lit) = (false, None);
        if self.open == Some(at.line) {
            self.aim = Some(Aim::new(p));
            return Clock::Stops;
        }
        let waits = match (at.opens, self.open) {
            (true, _) => Wait::Opens(at.line),
            (false, Some(_)) => Wait::Closes,
            (false, None) => return Clock::Stops,
        };
        // Moving about on one line does not begin the wait anew.
        if self.waits == Some(waits) && (was == Some(at.line) || waits == Wait::Closes) {
            Clock::Goes
        } else {
            Clock::Starts(waits)
        }
    }

    /// The wait is over.
    pub fn waited(&mut self, spots: &Spots) {
        match self.waits.take() {
            Some(Wait::Opens(i)) if self.lit == Some(i) => self.opens(i),
            Some(Wait::Closes) if self.lit != self.open => self.closes(),
            Some(Wait::Rests) => {
                // It has rested long enough: the line under it has its list at once.
                self.aim = None;
                let Some(at) = self.last.and_then(|p| on(spots.card, &spots.lines, p)) else { return };
                if self.open != Some(at.line) {
                    self.lit = Some(at.line);
                    self.closes();
                    if at.opens {
                        self.opens(at.line);
                    }
                }
            }
            _ => {}
        }
    }

    /// The list of line `i` opens; the hand stays on the line.
    pub fn opens(&mut self, i: usize) {
        (self.lit, self.open, self.within, self.list_lit) = (Some(i), Some(i), false, None);
        self.aim = self.last.map(Aim::new);
        self.waits = None;
    }

    pub fn closes(&mut self) {
        (self.open, self.within, self.list_lit, self.aim, self.waits) = (None, false, None, None, None);
    }

    /// The keys went to line `i` of the menu.
    pub fn stands(&mut self, i: usize) {
        self.lit = Some(i);
        self.closes();
    }

    /// The keys go into the open list, to its line `i`.
    pub fn enters(&mut self, i: Option<usize>) {
        (self.within, self.list_lit, self.aim, self.waits) = (true, i, None, None);
    }

    /// Out of the list, onto its line; false when none is open.
    pub fn back(&mut self) -> bool {
        let Some(line) = self.open else { return false };
        self.stands(line);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{point, px, size};

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    fn area(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds { origin: at(x, y), size: size(px(w), px(h)) }
    }

    /// A menu of eight lines of 32 px at (100, 100), 240 px wide; lines 3, 4 and 5 open lists.
    fn menu() -> Spots {
        let line = |i: usize| Spot {
            line: i,
            at: area(104., 104. + 32. * i as f32, 232., 32.),
            opens: (3..=5).contains(&i),
        };
        Spots { card: area(100., 100., 240., 264.), lines: (0..8).map(line).collect(), ..Spots::default() }
    }

    /// The same with the list of `line` open to the right, of seven lines.
    fn with_list(line: usize) -> Spots {
        let y = 100. + 32. * line as f32;
        let spot = |i: usize| Spot { line: i, at: area(348., y + 4. + 32. * i as f32, 200., 32.), opens: false };
        Spots {
            list: Some(area(344., y, 208., 232.)),
            list_lines: (0..7).map(spot).collect(),
            ..menu()
        }
    }

    fn middle(line: usize) -> f32 {
        120. + 32. * line as f32
    }

    /// Moves in a straight line, `steps` events.
    fn go(w: &mut Walk, from: (f32, f32), to: (f32, f32), steps: usize, spots: &Spots) -> Vec<Clock> {
        (1..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                w.moved(at(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t), spots)
            })
            .collect()
    }

    /// On line 3 with its list open.
    fn opened(x: f32) -> Walk {
        let mut w = Walk::default();
        assert_eq!(w.moved(at(x, middle(3)), &menu()), Clock::Starts(Wait::Opens(3)));
        w.waited(&menu());
        assert_eq!((w.lit, w.open), (Some(3), Some(3)));
        w
    }

    #[test]
    fn the_triangle_is_between_the_pointer_and_the_near_corners() {
        let list = area(344., 196., 208., 232.);
        let way = |to: Point<Pixels>| Aim::new(at(200., 216.)).way(to, list);
        assert_eq!(way(at(210., 216.)), Way::Nearer, "straight at it");
        assert_eq!(way(at(272., 300.)), Way::Nearer, "down to its lower lines");
        assert_eq!(way(at(340., 425.)), Way::Nearer, "nearly at its lower corner");
        assert_eq!(way(at(202., 250.)), Way::Off, "down the menu");
        assert_eq!(way(at(190., 216.)), Way::Off, "away from it");
        assert_eq!(way(at(272., 150.)), Way::Off, "over it");
        assert_eq!(way(at(400., 440.)), Way::Off, "past its edge, under it");
        // To the left the same, turned round.
        let list = area(-120., 196., 208., 232.);
        let way = |to: Point<Pixels>| Aim::new(at(200., 216.)).way(to, list);
        assert_eq!(way(at(190., 216.)), Way::Nearer);
        assert_eq!(way(at(140., 300.)), Way::Nearer);
        assert_eq!(way(at(210., 216.)), Way::Off);
        assert_eq!(way(at(198., 250.)), Way::Off);
    }

    #[test]
    fn who_comes_no_nearer_only_stands_on_the_way() {
        let list = area(344., 196., 208., 232.);
        let mut aim = Aim::new(at(200., 216.));
        assert_eq!(aim.way(at(280., 260.), list), Way::Nearer);
        assert_eq!(aim.way(at(280., 290.), list), Way::Stands, "straight down inside of it");
        assert_eq!(aim.way(at(275., 290.), list), Way::Stands, "a hand trembles");
        assert_eq!(aim.way(at(260., 290.), list), Way::Off, "it turned back");
        assert_eq!(aim.way(at(290., 290.), list), Way::Nearer);
    }

    #[test]
    fn the_diagonal_into_a_list_crosses_lines_that_do_not_take_over() {
        let spots = with_list(3);
        let mut w = opened(200.);
        // Over lines 4, 5, 6 and 7 to the last line of the list.
        for clock in go(&mut w, (200., middle(3)), (342., 400.), 20, &spots) {
            assert!(matches!(clock, Clock::Starts(Wait::Rests) | Clock::Stops), "{clock:?}");
            assert_eq!((w.lit, w.open), (Some(3), Some(3)));
        }
        w.moved(at(360., 410.), &spots);
        assert_eq!(w.face(), (Some(3), Some(3), true, Some(6)));
        // Back onto the line that opened it: still open, the hand on the line.
        w.moved(at(300., middle(3)), &spots);
        assert_eq!(w.face(), (Some(3), Some(3), false, None));
    }

    #[test]
    fn the_diagonal_works_to_the_left_and_upwards() {
        // A list on the left of the menu, shifted up by the edge of the window.
        let mut spots = with_list(5);
        spots.list = Some(area(-112., 60., 208., 232.));
        spots.list_lines.clear();
        let mut w = Walk::default();
        w.moved(at(300., middle(5)), &menu());
        w.waited(&menu());
        go(&mut w, (300., middle(5)), (98., 70.), 25, &spots);
        assert_eq!((w.lit, w.open), (Some(5), Some(5)), "up over lines 4 to 1");
    }

    #[test]
    fn who_stops_on_the_way_gets_the_line_under_the_pointer() {
        let spots = with_list(3);
        let mut w = opened(200.);
        go(&mut w, (200., middle(3)), (240., middle(4)), 8, &spots);
        assert_eq!((w.lit, w.open), (Some(3), Some(3)));
        w.waited(&spots);
        assert_eq!((w.lit, w.open), (Some(4), Some(4)), "its own list, at once");
        // A line without a list only closes the one that was open.
        let mut w = opened(200.);
        go(&mut w, (200., middle(3)), (280., middle(6)), 8, &spots);
        assert_eq!(w.lit, Some(3));
        w.waited(&spots);
        assert_eq!((w.lit, w.open), (Some(6), None));
    }

    #[test]
    fn who_turns_down_the_menu_gets_the_line_at_once_and_the_list_a_little_later() {
        let spots = with_list(3);
        let mut w = opened(200.);
        go(&mut w, (200., middle(3)), (200., middle(6)), 12, &spots);
        assert_eq!((w.lit, w.open), (Some(6), Some(3)), "the list waits for a hand that comes back");
        w.waited(&spots);
        assert_eq!((w.lit, w.open), (Some(6), None));
        // Back in time: nothing was closed.
        let mut w = opened(200.);
        go(&mut w, (200., middle(3)), (200., middle(2)), 6, &spots);
        assert_eq!(w.lit, Some(2));
        assert_eq!(w.moved(at(200., middle(3)), &spots), Clock::Stops);
        assert_eq!((w.lit, w.open), (Some(3), Some(3)));
    }

    #[test]
    fn passing_down_the_menu_opens_nothing() {
        let spots = menu();
        let mut w = Walk::default();
        let mut waits = Vec::new();
        for clock in go(&mut w, (200., middle(0)), (200., middle(7)), 28, &spots) {
            waits.push(clock);
            assert_eq!(w.open, None);
        }
        // Each line with a list began its own wait once, and the next one ended it.
        let began = |i| waits.iter().filter(|c| **c == Clock::Starts(Wait::Opens(i))).count();
        assert_eq!((began(3), began(4), began(5)), (1, 1, 1));
        assert_eq!(*waits.last().unwrap(), Clock::Stops);
        w.waited(&spots);
        assert_eq!((w.lit, w.open), (Some(7), None));
    }

    #[test]
    fn a_pointer_that_did_not_move_takes_nothing_from_the_keys() {
        let spots = menu();
        let mut w = Walk::default();
        w.moved(at(200., middle(1)), &spots);
        w.stands(5);
        assert_eq!(w.moved(at(200., middle(1)), &spots), Clock::Goes);
        assert_eq!(w.lit, Some(5));
        w.opens(5);
        w.enters(Some(0));
        assert_eq!(w.face(), (Some(5), Some(5), true, Some(0)));
        assert!(w.back());
        assert_eq!(w.face(), (Some(5), None, false, None));
        assert!(!w.back());
    }

    #[test]
    fn outside_of_the_menu_all_stays_as_it_is() {
        let spots = with_list(3);
        let mut w = opened(200.);
        // Up and out over the top of the window's other things.
        w.moved(at(200., 40.), &spots);
        w.waited(&spots);
        assert_eq!((w.lit, w.open), (Some(3), Some(3)));
    }
}
