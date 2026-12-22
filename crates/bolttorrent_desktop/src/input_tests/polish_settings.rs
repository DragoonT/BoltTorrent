//! The polish of Settings (2026-12-22): a refused number is told, the search answers wishes, rows
//! that moved are still led to, a state says what to do and its button does it.

use super::*;
use crate::model::SettingsSection;

/// A refused number left with Tab, or by a press elsewhere, says why under its row, and the box
/// keeps what was typed. (A window that is not the active one, as in the films taken off screen,
/// hears of no box losing the focus.)
#[gpui_kit::test]
fn a_refused_number_left_with_tab_says_why(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.cx.update(|window, _| window.activate_window());
    w.section(SettingsSection::Speed);
    // Its first box, whatever the search box and the boxes under Settings are called.
    let limits = |(_, p): &(TextBox, String)| p == "no limit" || p == "без предела";
    let boxes: Vec<TextBox> = w.boxes_on_screen().into_iter().filter(limits).map(|(b, _)| b).collect();
    let speed = boxes[0].clone();
    w.click(&speed);
    w.keys("ctrl-a");
    w.type_text("5");
    assert!(!w.drawn("set-num-Up-error"), "not judged while it is typed");
    w.keys("tab");
    w.frames(2);
    assert!(!speed.focused(&mut w.cx), "Tab left the box");
    assert!(w.drawn("set-num-Up-error"), "the reason stands under the row");
    assert_eq!(speed.value(&mut w.cx), "5");

    w.click(&speed);
    w.keys("ctrl-a");
    w.type_text("50");
    assert!(!w.drawn("set-num-Up-error"), "the reason goes once the number is right");
    w.keys("ctrl-a");
    w.type_text("7");
    w.click(&boxes[1]);
    assert!(w.drawn("set-num-Up-error"));
}
