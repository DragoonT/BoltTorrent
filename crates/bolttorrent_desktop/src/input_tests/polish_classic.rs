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
