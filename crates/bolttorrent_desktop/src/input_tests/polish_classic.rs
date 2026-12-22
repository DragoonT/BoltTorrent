//! The polish of Classic: what people who come from qBittorrent do all day in its table.

use gpui_kit::Bounds;

use super::*;
use crate::appearance::Density;

fn bounds(w: &mut Win, selector: &str) -> Bounds<Pixels> {
    let s: &'static str = selector.to_owned().leak();
    w.cx
        .debug_bounds(s)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn row(hash: &str) -> String {
    format!("torrent-row-{hash}")
}

/// The rows of the table, in its order.
fn shown(w: &mut Win) -> Vec<String> {
    w.keys("ctrl-a");
    let rows = w.read(|m| m.picked.clone());
    w.keys("escape");
    rows
}

fn with_density(density: Density, text_size: u32) -> Prefs {
    let mut prefs = Prefs::default();
    prefs.appearance.density = density;
    prefs.appearance.text_size = text_size;
    prefs
}

/// «Плотно» shows about as many rows as other torrent programs do; a row is picked where it is
/// drawn, the keys bring one into sight whole, and what it holds stays inside it.
#[gpui_kit::test]
fn compact_rows_are_as_low_as_their_text_and_still_exact(cx: &mut TestAppContext) {
    for (density, text, high) in [
        (Density::Compact, 100, 20.),
        (Density::Compact, 125, 24.),
        (Density::Normal, 100, 34.),
        (Density::Comfortable, 100, 39.),
    ] {
        let at = format!("{density:?}, text {text} %");
        let start = StartOptions::default();
        let mut w = open_with(cx, Look::Classic, Scenario::Normal, with_density(density, text), start);
        w.cx.simulate_resize(gpui_kit::size(px(1300.), px(700.)));
        w.frames(3);
        let rows = shown(&mut w);
        let first = bounds(&mut w, &row(&rows[0]));
        assert_eq!(first.size.height, px(high), "{at}");
        assert_eq!(bounds(&mut w, &row(&rows[1])).top() - first.top(), px(high), "{at}");
        // A click on the lower edge of a row is that row's.
        let third = bounds(&mut w, &row(&rows[2]));
        let edge = gpui_kit::point(third.left() + px(300.), third.bottom() - px(2.));
        w.cx.simulate_click(edge, Modifiers::none());
        w.frames(1);
        assert_eq!(w.read(|m| m.selected.get(m.mode).clone()).as_ref(), Some(&rows[2]), "{at}");
        // The bar, and the buttons over the row under the pointer.
        w.frames(1);
        let third = bounds(&mut w, &row(&rows[2]));
        for part in [format!("cl-progress-{}", rows[2]), "row-tool-go".to_owned()] {
            let b = bounds(&mut w, &part);
            assert!(b.top() >= third.top() && b.bottom() <= third.bottom(), "{at}: {part} {b:?} in {third:?}");
        }
        // The last row comes into sight whole, over the pane.
        w.keys("end");
        w.frames(2);
        let last = bounds(&mut w, &row(rows.last().unwrap()));
        let pane = bounds(&mut w, "cl-strip");
        assert!(last.bottom() <= pane.top() + px(1.), "{at}: {last:?} over {pane:?}");
    }
}

fn plain(cx: &mut TestAppContext) -> Win {
    let start = StartOptions::default();
    open_with(cx, Look::Classic, Scenario::Plain, Prefs::default(), start)
}

/// Two filters stand over the table with a cross each; one that the sidebar lights needs no line,
/// one that nothing shows does. What is let go lets its rows back.
#[gpui_kit::test]
fn filters_that_narrow_each_other_are_said_and_let_go(cx: &mut TestAppContext) {
    let mut w = plain(cx);
    w.frames(2);
    let all = shown(&mut w).len();
    assert!(!w.drawn("cl-filters"));
    let first = bounds(&mut w, "cl-head").top();
    // «Качаются» alone: lit in the sidebar, and the table stays where it is.
    w.click_at("cl-side-status-2");
    w.frames(2);
    let downloading = shown(&mut w).len();
    assert!(downloading < all && downloading > 1);
    assert!(!w.drawn("cl-filters"));
    assert_eq!(bounds(&mut w, "cl-head").top(), first);
    // With a category they are two.
    w.click_at("cl-side-cat-0");
    w.frames(2);
    let both = shown(&mut w).len();
    assert!(both < downloading, "they narrow each other");
    assert!(w.drawn("cl-filters") && w.drawn("cl-filter-1") && !w.drawn("cl-filter-2"));
    assert!(bounds(&mut w, "cl-filters").bottom() <= bounds(&mut w, "cl-head").top());
    // The first cross is the status's: the category stays, alone and in sight.
    w.click_at("cl-filter-0");
    w.frames(2);
    assert!(!w.drawn("cl-filters"));
    let linux = shown(&mut w);
    assert!(linux.len() > both && linux.len() < all);
    assert!(w.read(|m| linux.iter().all(|h| m.torrent(h).unwrap().category.as_deref() == Some("Linux"))));
    // Without the sidebar nothing else tells of it.
    w.keys("ctrl-b");
    w.frames(2);
    assert!(w.drawn("cl-filter-0") && !w.drawn("cl-filter-1"));
    w.keys("ctrl-b");
    w.frames(2);
    // A word in the box is the second one; one press lets everything go.
    w.keys("ctrl-f");
    w.type_text("arch");
    w.frames(2);
    assert!(w.drawn("cl-filter-1") && w.drawn("cl-find-clear"));
    assert_eq!(shown_of(&mut w), 1);
    w.click_at("cl-filters-reset");
    w.frames(2);
    assert!(!w.drawn("cl-filters") && !w.drawn("cl-find-clear"));
    assert_eq!(w.read(|m| m.search.clone()), "");
    assert_eq!(shown(&mut w).len(), all);
}

/// How many rows are drawn (the short list of the demo fits whole).
fn shown_of(w: &mut Win) -> usize {
    let all = w.read(|m| m.list_torrents().iter().map(|t| t.info_hash.clone()).collect::<Vec<_>>());
    all.iter().filter(|h| w.drawn(row(h).leak())).count()
}

/// The line counts the rows of folded groups too, and the cross in the search box empties it and
/// leaves the caret there.
#[gpui_kit::test]
fn the_filter_line_counts_what_passes(cx: &mut TestAppContext) {
    use crate::layout::GroupBy;
    let mut w = plain(cx);
    w.update_model(|m, cx| m.edit_layout(|l| l.classic.group = GroupBy::Category, cx));
    w.click_at("cl-side-status-2");
    w.click_at("cl-side-cat-0");
    w.frames(2);
    let narrow = bounds(&mut w, "cl-filters-count").size.width;
    w.click_at("cl-group-Linux");
    w.frames(2);
    assert_eq!(shown_of(&mut w), 0, "the group is folded");
    assert_eq!(bounds(&mut w, "cl-filters-count").size.width, narrow, "and still counted");
    w.click_at("cl-filters-reset");
    w.keys("ctrl-f");
    w.type_text("kden");
    w.frames(2);
    w.click_at("cl-find-clear");
    w.frames(2);
    assert_eq!(w.read(|m| m.search.clone()), "");
    assert!(w.box_in_focus().is_some(), "other words can be typed at once");
}

/// A line of «Вид» or of the header's menu changes the table at once and is kept.
#[gpui_kit::test]
fn the_view_menus_change_the_table(cx: &mut TestAppContext) {
    use crate::{
        layout::{Column, GroupBy},
        views::classic::arrange::{Arrange, Change},
    };
    let mut w = plain(cx);
    w.frames(2);
    let rows = shown(&mut w);
    let high = |w: &mut Win| bounds(w, &row(&rows[0])).size.height;
    assert_eq!(high(&mut w), px(34.));
    let say = |w: &mut Win, c: Change| {
        w.cx.dispatch_action(Arrange(c));
        w.frames(2);
    };
    say(&mut w, Change::Rows(Density::Compact));
    assert_eq!(high(&mut w), px(20.));
    assert_eq!(w.read(|m| m.prefs.appearance.density), Density::Compact);
    say(&mut w, Change::Group(GroupBy::Category));
    assert!(w.drawn("cl-group-Linux"));
    say(&mut w, Change::Group(GroupBy::None));
    assert!(!w.drawn("cl-group-Linux"));
    say(&mut w, Change::Column(Column::Size));
    assert!(w.read(|m| m.prefs.layout.classic.hidden.contains(&Column::Size)));
    say(&mut w, Change::Column(Column::Size));
    assert!(!w.read(|m| m.prefs.layout.classic.hidden.contains(&Column::Size)));
    // The reset of «Вид» takes the search with it.
    w.keys("ctrl-f");
    w.type_text("arch");
    w.click_at("cl-side-status-2");
    w.cx.dispatch_action(crate::views::classic::ResetFilters);
    w.frames(2);
    assert_eq!(shown(&mut w).len(), rows.len());
    assert_eq!(w.read(|m| m.search.clone()), "");
}
