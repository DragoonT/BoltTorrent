//! Trackers picked in the table and in the narrow list (issue #94, `pick_list.rs`): their addresses are copied.

use std::sync::Arc;

use gpui_kit::{App, Context, FocusHandle, Pixels, Point, Window};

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

use super::{DetailsView, peer_extra::Extra, pick::Pick, pick_list::PickList, tracker_table, trackers::own_rows};

/// What a tracker's line is known by: its host, and which one of that host's lines it is.
pub(super) type Line = (Arc<str>, usize);

/// The lines of a torrent's trackers, in its own order.
pub(super) fn lines_of(t: &Torrent) -> Vec<Line> {
    let nth = |i: usize| t.trackers[..i].iter().filter(|y| y.host == t.trackers[i].host).count();
    t.trackers.iter().enumerate().map(|(i, x)| (x.host.clone(), nth(i))).collect()
}

/// The addresses of the picked lines. Which address is which line's is not known where a host has several: they are
/// taken when all its lines are picked, else its name stands for them, as in the line.
fn addresses(t: &Torrent, rows: Option<&[TrackerRow]>, picked: &[Line]) -> Vec<String> {
    let rows = rows.unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for (host, _) in picked {
        let of: Vec<&str> = rows.iter().map(|r| r.url.as_str()).filter(|u| *host_of(u) == **host).collect();
        let lines = t.trackers.iter().filter(|x| x.host == *host).count();
        let whole = picked.iter().filter(|(h, _)| h == host).count() == lines && !of.is_empty();
        let of = if whole { of } else { vec![&**host] };
        for a in of {
            if !out.iter().any(|x| x == a) {
                out.push(a.to_owned());
            }
        }
    }
    out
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
        let of = v.picked_addresses(cx);
        v.copy_addresses(&of, cx);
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
            let of = v.picked_addresses(cx);
            let label = Lf!("Copy the addresses ({n})", "Скопировать адреса ({n})", n = of.len());
            let view = cx.weak_entity();
            let copy = act("r-copy-urls", glyph::COPY, label, move |_, cx| {
                let _ = view.update(cx, |v, cx| v.copy_addresses(&of, cx));
            });
            vec![copy.into(), popup::Line::Rule, right::announce(&t.info_hash, &v.model).into()]
        } else {
            let own = lines_of(t).iter().position(|x| x == line);
            let own = own.and_then(|i| own_rows(t, v.tracker_rows.as_deref()).swap_remove(i));
            right::tracker(&t.info_hash, &line.0, own.as_ref().map(|(_, r)| r.url.as_str()), &v.model)
        };
        let focus = v.trackers_focus.clone();
        Menu::new(at, lines).by_key(by_key).back(focus).open(window, cx);
    }
}

impl DetailsView {
    fn picked_addresses(&self, cx: &App) -> Vec<String> {
        let Some(t) = self.hash.as_deref().and_then(|h| self.model.read(cx).torrent(h)) else { return Vec::new() };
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
    fn the_addresses_of_picked_lines_are_never_a_guess() {
        let mut t = torrent("x", Kind::Intake, StateName::Seeding);
        t.trackers = ["a.org", "b.org", "b.org"].map(|h| Tracker { host: h.into(), ..Tracker::default() }).to_vec();
        let urls = ["udp://b.org:80/announce", "http://a.org/ann?uk=…", "udp://b.org:1337/announce"];
        let rows: Vec<TrackerRow> =
            urls.iter().zip(1..).map(|(u, id)| TrackerRow { id, url: (*u).into(), tier: 0 }).collect();
        let lines = lines_of(&t);
        assert_eq!(lines, [("a.org".into(), 0), ("b.org".into(), 0), ("b.org".into(), 1)]);
        let of = |picked: &[Line]| addresses(&t, Some(&rows), picked);
        assert_eq!(of(&lines[..1]), [urls[1]]);
        assert_eq!(of(&lines), [urls[1], urls[0], urls[2]], "all of a host's: all its addresses");
        assert_eq!(of(&lines[..2]), [urls[1], "b.org"], "one of two: which one is not known");
        assert_eq!(addresses(&t, None, &lines), ["a.org", "b.org"], "not read yet");
    }
}
