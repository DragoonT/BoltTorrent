//! Trackers picked in the table and in the narrow list (issue #94, `pick_list.rs`): their addresses are copied.

use std::sync::Arc;

use gpui_kit::{App, AsyncApp, Context, FocusHandle, Pixels, Point, WeakEntity, Window};

use bolttorrent_core::host_of;

use crate::{
    api::{Torrent, TrackerRow},
    i18n::Lf,
    theme::glyph,
    views::{
        list::viewport::Lines,
        popup::{self, Menu, act},
        right,
    },
};

use super::{DetailsView, peer_extra::Extra, pick::Pick, pick_list::PickList, tracker_table};

/// What a tracker's line is known by: its host, and which one of that host's lines it is.
pub(super) type Line = (Arc<str>, usize);

/// The lines of a torrent's trackers, in its own order.
pub(super) fn lines_of(t: &Torrent) -> Vec<Line> {
    let nth = |i: usize| t.trackers[..i].iter().filter(|y| y.host == t.trackers[i].host).count();
    t.trackers.iter().enumerate().map(|(i, x)| (x.host.clone(), nth(i))).collect()
}

/// The address of a line; None where that is not known (the addresses are not read yet, or were read of another list).
fn address<'a>(t: &Torrent, rows: &'a [TrackerRow], (host, nth): &Line) -> Option<&'a TrackerRow> {
    let mut of: Vec<_> = rows.iter().filter(|r| r.place.is_some() && *host_of(&r.url) == **host).collect();
    of.sort_by_key(|r| r.place);
    let lines = t.trackers.iter().filter(|x| x.host == *host).count();
    of.get(*nth).copied().filter(|_| of.len() == lines)
}

/// The addresses of the picked lines, and whether a personal key was left out of one. The host stands for an address
/// that is not known, as in the line.
fn addresses(t: &Torrent, rows: Option<&[TrackerRow]>, picked: &[Line]) -> (Vec<String>, bool) {
    let (mut out, mut masked) = (Vec::<String>::new(), false);
    for line in picked {
        let row = address(t, rows.unwrap_or_default(), line);
        masked |= row.is_some_and(|r| r.masked);
        let a = row.map_or(&*line.0, |r| &r.url);
        // Two that differ in their keys alone look the same.
        if !out.iter().any(|x| x == a) {
            out.push(a.to_owned());
        }
    }
    (out, masked)
}

/// The list of trackers.
pub(super) struct Trackers;

impl PickList for Trackers {
    type Line = Line;

    fn pick(x: &Extra) -> &Pick<Line> {
        &x.trackers
    }
    fn pick_mut(x: &mut Extra) -> &mut Pick<Line> {
        &mut x.trackers
    }
    fn focus(v: &DetailsView) -> &FocusHandle {
        &v.trackers_focus
    }
    fn lines(v: &DetailsView) -> &Lines {
        &v.tracker_lines
    }
    fn order(v: &DetailsView, cx: &App) -> Vec<Line> {
        let Some(t) = v.hash.as_deref().and_then(|h| v.model.read(cx).torrent(h)) else { return Vec::new() };
        let lines = lines_of(t);
        match v.extra.trackers_by {
            Some(by) => tracker_table::sorted(&t.trackers, by).into_iter().map(|i| lines[i].clone()).collect(),
            None => lines,
        }
    }
    fn copy(v: &mut DetailsView, cx: &mut Context<DetailsView>) {
        if v.tracker_rows.is_some() {
            let (of, masked) = v.picked_addresses(cx);
            return v.copy_addresses(&of, masked, cx);
        }
        // Asked for before the addresses were read: they are read first.
        let Some(hash) = v.hash.clone() else { return };
        let call = v.model.read(cx).backend().swarm().trackers(&hash);
        cx.spawn(async move |this: WeakEntity<DetailsView>, cx: &mut AsyncApp| {
            let rows = call.await.unwrap_or_default();
            let _ = this.update(cx, |v, cx| {
                if v.hash.as_deref() == Some(hash.as_str()) {
                    v.tracker_rows.get_or_insert(rows);
                    let (of, masked) = v.picked_addresses(cx);
                    v.copy_addresses(&of, masked, cx);
                }
            });
        })
        .detach();
    }
    fn open_menu(
        v: &mut DetailsView,
        line: &Line,
        at: Point<Pixels>,
        by_key: bool,
        window: &mut Window,
        cx: &mut Context<DetailsView>,
    ) {
        // The panel around it has a menu too, and the focus is the menu's until it closes.
        cx.stop_propagation();
        window.prevent_default();
        let Some(t) = v.hash.as_deref().and_then(|h| v.model.read(cx).torrent(h)) else { return };
        let lines = if v.picked_of::<Self>(cx).len() > 1 {
            let n = v.picked_addresses(cx).0.len();
            let label = Lf!("Copy the addresses ({n})", "Скопировать адреса ({n})");
            let view = cx.weak_entity();
            let copy = act("r-copy-urls", glyph::COPY, label, move |_, cx| {
                let _ = view.update(cx, Self::copy);
            });
            vec![copy.into(), popup::Line::Rule, right::announce(&t.info_hash, &v.model).into()]
        } else {
            let own = address(t, v.tracker_rows.as_deref().unwrap_or_default(), line);
            right::tracker(&t.info_hash, &line.0, own, &v.model)
        };
        let focus = v.trackers_focus.clone();
        Menu::new(at, lines).by_key(by_key).back(focus).open(window, cx);
    }
}

impl DetailsView {
    fn picked_addresses(&self, cx: &App) -> (Vec<String>, bool) {
        let Some(t) = self.hash.as_deref().and_then(|h| self.model.read(cx).torrent(h)) else { return Default::default() };
        addresses(t, self.tracker_rows.as_deref(), &self.picked_of::<Trackers>(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::{Kind, StateName, Tracker},
        views::list::sort::tests::torrent,
    };

    #[test]
    fn a_picked_line_gives_its_own_address() {
        let mut t = torrent("x", Kind::Intake, StateName::Seeding);
        t.trackers = ["a.org", "b.org", "b.org"].map(|h| Tracker { host: h.into(), ..Tracker::default() }).to_vec();
        // As the .torrent has them; the lines stand in the order of the addresses.
        let urls = ["udp://b.org:80/announce", "http://a.org/ann?uk=…", "udp://b.org:1337/announce", "udp://c.org/x"];
        let places = [Some(2), Some(0), Some(1), None];
        let row = |i: usize| TrackerRow { id: i as u64, url: urls[i].into(), masked: i == 1, tier: 0, place: places[i] };
        let rows: Vec<TrackerRow> = (0..4).map(row).collect();
        let lines = lines_of(&t);
        assert_eq!(lines, [("a.org".into(), 0), ("b.org".into(), 0), ("b.org".into(), 1)]);
        let of = |picked: &[Line]| addresses(&t, Some(&rows), picked);
        let all = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(of(&lines[..1]), (all(&[urls[1]]), true), "and that a key was left out");
        assert_eq!(of(&lines), (all(&[urls[1], urls[2], urls[0]]), true));
        assert_eq!(of(&lines[2..]), (all(&[urls[0]]), false), "one of two on a host: that one");
        assert_eq!(addresses(&t, None, &lines).0, ["a.org", "b.org"], "not read yet");
        // Read before one of them went: no guess.
        t.trackers.pop();
        assert_eq!(addresses(&t, Some(&rows), &lines_of(&t)).0, [urls[1], "b.org"]);
    }
}
