//! Enter in a dialog that is not a question: the button it is all about.

use gpui_kit::{FocusHandle, KeyDownEvent, Window};

use crate::theme;

/// Whether this key is the Enter that presses the main button of the dialog `card`: opened and
/// Enter, whatever was ticked with the mouse meanwhile. Who walks with Tab presses the control the
/// walk has reached, a box keeps its own Enter (`typing`), and a key still held since it opened the
/// dialog presses nothing.
pub fn presses(e: &KeyDownEvent, card: &FocusHandle, typing: bool, window: &Window) -> bool {
    let k = &e.keystroke;
    k.key == "enter"
        && !k.modifiers.modified()
        && !e.is_held
        && !typing
        && (!theme::walking() || card.is_focused(window))
}
