//! What the lists of the details whose lines are picked have in common (issues #92 and #94, the peers and the
//! trackers): a click picks a line, Ctrl and Shift several, as in the list of torrents; Ctrl+A all, the arrows
//! go on, Ctrl+C copies, Esc lets go, and the menu speaks of all of them.

use std::hash::Hash;

use gpui_kit::{
    AnyElement, App, ClickEvent, ClipboardItem, Context, Div, FocusHandle, InteractiveElement as _, IntoElement as _,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window,
};

use crate::{
    i18n::{Lf, count},
    model::ToastTone,
    theme::Palette,
    views::{
        classic::{RemoveSelected, SelectAll},
        list::viewport::{Lines, line_key},
    },
};

use super::{DetailsView, check_files::picked_line, peer_extra::Extra, pick::Pick};

/// A list whose lines are picked, and what is its own in that.
pub(super) trait PickList: 'static {
    /// What a line is known by: it stays when the list is read again or sorted.
    type Line: Clone + PartialEq + Hash + 'static;

    fn pick(x: &Extra) -> &Pick<Self::Line>;
    fn pick_mut(x: &mut Extra) -> &mut Pick<Self::Line>;
    /// The list has the keys.
    fn focus(v: &DetailsView) -> &FocusHandle;
    /// Its lines as they were measured.
    fn lines(v: &DetailsView) -> &Lines;
    /// The lines in the order they are drawn in.
    fn order(v: &DetailsView, cx: &App) -> Vec<Self::Line>;
    /// Ctrl+C.
    fn copy(v: &mut DetailsView, cx: &mut Context<DetailsView>);
    /// The menu of the picked lines, opened on `line`.
    fn open_menu(
        v: &mut DetailsView,
        line: &Self::Line,
        at: Point<Pixels>,
        by_key: bool,
        window: &mut Window,
        cx: &mut Context<DetailsView>,
    );
    /// Closes a menu the view draws by itself; false when none was open.
    fn close_menu(_: &mut DetailsView, _: &mut Context<DetailsView>) -> bool {
        false
    }
}

impl DetailsView {
    /// The picked lines that are still in the list, in its order.
    pub(super) fn picked_of<L: PickList>(&self, cx: &App) -> Vec<L::Line> {
        let mut of = L::order(self, cx);
        of.retain(|x| L::pick(&self.extra).has(x));
        of
    }

    /// Lets go of the picked lines (Esc); false when there were none.
    pub(super) fn drop_picked<L: PickList>(&mut self, cx: &mut Context<Self>) -> bool {
        let had = L::pick_mut(&mut self.extra).drop_all();
        if had {
            cx.notify();
        }
        had
    }

    /// A line: its ground and mark when it is picked, the click that picks it, and its menu.
    pub(super) fn picks<L: PickList>(
        &self,
        row: Stateful<Div>,
        line: L::Line,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = L::pick(&self.extra).has(&line);
        let (of_menu, hover) = (line.clone(), p.raise);
        let row = if on { row } else { row.hover(move |s| s.bg(hover)) };
        picked_line(row, on, p)
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                let keys = e.modifiers();
                window.focus(L::focus(this), cx);
                let order = if keys.shift { L::order(this, cx) } else { Vec::new() };
                let pick = L::pick_mut(&mut this.extra);
                if !pick.click(&line, keys.secondary(cx), keys.shift, &order) {
                    pick.only(line.clone());
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                    // Of one that is not picked, the menu is about that one.
                    let pick = L::pick_mut(&mut this.extra);
                    if !pick.has(&of_menu) {
                        pick.only(of_menu.clone());
                    }
                    L::open_menu(this, &of_menu, e.position, false, window, cx);
                    cx.notify();
                }),
            )
    }

    /// The list with its keys.
    pub(super) fn pick_keys<L: PickList>(&self, list: Div, cx: &mut Context<Self>) -> AnyElement {
        list.track_focus(L::focus(self))
            .on_key_down(cx.listener(Self::pick_key::<L>))
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| this.pick_all::<L>(cx)))
            // Delete is about the torrent, whose list has not got the keys now.
            .on_action(|_: &RemoveSelected, _, _| {})
            .on_action(cx.listener(|this, _: &crate::app::CloseTop, _, cx| {
                if !L::close_menu(this, cx) && !this.drop_picked::<L>(cx) {
                    cx.propagate();
                }
            }))
            .into_any_element()
    }

    fn pick_all<L: PickList>(&mut self, cx: &mut Context<Self>) {
        let all = L::order(self, cx);
        L::pick_mut(&mut self.extra).all(all);
        cx.notify();
    }

    fn pick_key<L: PickList>(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // A button of a line has the keys then.
        if !L::focus(self).is_focused(window) {
            return;
        }
        let k = &e.keystroke;
        let m = &k.modifiers;
        let none = L::pick(&self.extra).lines.is_empty();
        match k.key.as_str() {
            "c" if m.secondary(cx) && !none => L::copy(self, cx),
            "a" if m.secondary(cx) => self.pick_all::<L>(cx),
            "up" | "down" if !(m.control || m.alt || m.platform) => {
                let order = L::order(self, cx);
                let Some(at) = L::pick_mut(&mut self.extra).step(k.key == "down", m.shift, &order) else { return };
                L::lines(self).reveal(&self.scroll, at, 30., |i| line_key(&order[i]));
                cx.notify();
            }
            "f10" if m.shift && !none => {
                let order = L::order(self, cx);
                let Some(at) = order.iter().position(|x| L::pick(&self.extra).has(x)) else { return };
                let under = L::lines(self).under(&self.scroll, at, 30., |i| line_key(&order[i]));
                L::open_menu(self, &order[at], under, true, window, cx);
            }
            "escape" if self.drop_picked::<L>(cx) => {}
            _ => return,
        }
        cx.stop_propagation();
    }

    /// The addresses, one on a line. `masked`: a personal key was left out of one.
    pub(super) fn copy_addresses(&mut self, of: &[String], masked: bool, cx: &mut Context<Self>) {
        let addresses = || count(of.len() as u64, ["address", "addresses"], ["адрес", "адреса", "адресов"]);
        let said = match of {
            [] => return,
            [addr] if masked => {
                Lf!("Copied without the personal key: {addr}", "Скопировано без личного ключа: {addr}")
            }
            [addr] => Lf!("Copied {addr}", "Скопировано: {addr}"),
            _ if masked => Lf!(
                "Copied {addresses}, without the personal keys",
                "Скопировано без личных ключей: {addresses}",
                addresses = addresses(),
            ),
            _ => Lf!("Copied {addresses}", "Скопировано: {addresses}", addresses = addresses()),
        };
        cx.write_to_clipboard(ClipboardItem::new_string(of.join("\n")));
        self.model.update(cx, |m, cx| m.say(said, ToastTone::Info, cx));
    }
}
