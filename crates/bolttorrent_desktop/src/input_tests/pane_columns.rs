//! Issue #81: the columns of the pane's tables under the user's hand, and the percent of each file.

use gpui_kit::{Bounds, MouseButton, MouseDownEvent, MouseUpEvent};

use super::*;
use crate::model::PaneTab;

fn at(w: &mut Win, selector: &str) -> Bounds<Pixels> {
    let s: &'static str = selector.to_owned().leak();
    w.cx.debug_bounds(s).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn on(cx: &mut TestAppContext, tab: PaneTab) -> Win {
    let mut w = open_with(cx, Look::Classic, Scenario::Normal, Prefs::default(), StartOptions::default());
    w.cx.simulate_resize(gpui_kit::size(px(1430.), px(766.)));
    w.update_model(move |m, cx| {
        m.set_mode(Kind::Intake, cx);
        m.set_pane_tab(tab, cx);
    });
    let hash = w.download("Arch");
    w.update_model(move |m, cx| m.select(Some(hash), cx));
    w.frames(6);
    w
}

fn double_click(w: &mut Win, selector: &str) {
    let position = at(w, selector).center();
    for click_count in [1, 2] {
        let (button, modifiers) = (MouseButton::Left, Modifiers::none());
        w.cx.simulate_event(MouseDownEvent { position, button, modifiers, click_count, first_mouse: false });
        w.cx.simulate_event(MouseUpEvent { position, button, modifiers, click_count });
    }
    w.frames(3);
}

fn pull(w: &mut Win, edge: &str, by: f32) {
    let from = at(w, edge).center();
    w.drag(from, gpui_kit::point(from.x + px(by), from.y));
    w.frames(3);
}

#[gpui_kit::test]
fn the_name_of_the_files_table_leaves_no_desert(cx: &mut TestAppContext) {
    let mut w = on(cx, PaneTab::Files);
    let (name, done) = (at(&mut w, "ft-th-Name"), at(&mut w, "ft-th-Progress"));
    assert!(name.size.width < px(600.), "one short name does not take the whole screen: {name:?}");
    assert!(done.size.width > px(100.), "the bar and its percent");
    // Wider by hand, and the others move away; the width is there at the next start.
    pull(&mut w, "ft-th-edge-files-name", 200.);
    let wider = at(&mut w, "ft-th-Name").size.width;
    assert!((wider - name.size.width - px(200.)).abs() < px(3.), "{wider:?}");
    let kept = w.read(|m| m.prefs.layout.classic.pane_widths.clone());
    assert!((kept["files-name"] - f32::from(wider)).abs() < 3., "{kept:?}");
    let again: crate::layout::Layout = serde_json::from_value(serde_json::to_value(w.read(|m| m.prefs.layout.clone())).unwrap()).unwrap();
    assert_eq!(again.classic.pane_widths, kept);
    // Never over the edge of the pane.
    pull(&mut w, "ft-th-edge-files-name", 3000.);
    let left = at(&mut w, "ft-th-Left");
    assert!(left.right() <= px(1430.), "{left:?}");
    double_click(&mut w, "ft-th-edge-files-name");
    assert_eq!(at(&mut w, "ft-th-Name").size.width, name.size.width, "as it was");
    assert!(w.read(|m| m.prefs.layout.classic.pane_widths.is_empty()));
}

#[gpui_kit::test]
fn the_peers_columns_are_dragged(cx: &mut TestAppContext) {
    let mut w = on(cx, PaneTab::Peers);
    let (addr, up) = (at(&mut w, "pane-th-Addr"), at(&mut w, "pane-th-Up"));
    // Left of the client by the right edge, right of it by the left one.
    pull(&mut w, "pane-th-edge-peers-address", -60.);
    let now = at(&mut w, "pane-th-Addr");
    assert!((addr.size.width - now.size.width - px(60.)).abs() < px(3.), "{now:?}");
    assert_eq!(at(&mut w, "pane-th-Up"), up, "the client gives the difference");
    pull(&mut w, "pane-th-edge-peers-up", -20.);
    let wider = at(&mut w, "pane-th-Up");
    assert!((wider.size.width - up.size.width - px(20.)).abs() < px(3.), "{wider:?}");
    assert_eq!(wider.right(), up.right());
    // The order did not change under the hand, and nothing went out of the window.
    pull(&mut w, "pane-th-edge-peers-address", 3000.);
    assert!(at(&mut w, "pane-th-Sent").right() <= px(1430.));
    double_click(&mut w, "pane-th-edge-peers-address");
    assert_eq!(at(&mut w, "pane-th-Addr").left(), addr.left());
    assert!(!w.read(|m| m.prefs.layout.classic.pane_widths.contains_key("peers-address")));
}

/// Beside the table there is no room for the client; the address has all that is left, not a part.
#[gpui_kit::test]
fn a_narrow_pane_gives_the_address_what_is_left(cx: &mut TestAppContext) {
    let mut w = on(cx, PaneTab::Peers);
    w.update_model(|m, cx| {
        m.edit_layout(
            |l| {
                l.classic.pane = crate::layout::PaneDock::Right;
                l.classic.pane_w = 440.;
            },
            cx,
        )
    });
    w.frames(3);
    assert!(!w.drawn("pane-th-Client"));
    // After the last column only the ban button stands, with a gap before it and the pane's padding.
    let last = at(&mut w, "pane-th-Down");
    assert!((px(1430. - 16. - 24. - 10.) - last.right()).abs() < px(3.), "{last:?}");
}

/// The digits of a speed stand at the right: a column cut to 36 px made 37 KB/s of 337.
#[gpui_kit::test]
fn a_figure_is_never_cut(cx: &mut TestAppContext) {
    let mut w = on(cx, PaneTab::Peers);
    pull(&mut w, "pane-th-edge-peers-down", 300.);
    let down = at(&mut w, "pane-th-Down").size.width;
    assert!((down - px(68.)).abs() < px(1.), "{down:?}");
}

/// Dragged to its end the name's column still shows names: its buttons went under the bars.
#[gpui_kit::test]
fn a_narrow_name_is_a_name(cx: &mut TestAppContext) {
    let mut w = on(cx, PaneTab::Files);
    assert!(w.drawn("ft-cp-f0"));
    pull(&mut w, "ft-th-edge-files-name", -3000.);
    let name = at(&mut w, "ft-th-Name");
    assert!((name.size.width - px(140.)).abs() < px(2.), "{name:?}");
    assert!(!w.drawn("ft-cp-f0"), "the menu of the line has it");
    // A width of the version before, narrower than that.
    w.update_model(|m, cx| m.edit_layout(|l| l.classic.set_pane_width("files-name", Some(36.)), cx));
    w.frames(3);
    assert_eq!(at(&mut w, "ft-th-Name").size.width, name.size.width);
}
