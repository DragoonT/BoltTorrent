//! Peers picked in either look's list (issue #92, `pick_list.rs`): their addresses are copied, and they are banned.

use gpui_kit::{App, Context, FocusHandle, Pixels, Point, Window};

use crate::{
    i18n::{L, Lf, count},
    views::list::viewport::Lines,
};

use super::{DetailsView, peer_extra::Extra, peers::sorted, pick::Pick, pick_list::PickList};

/// An I2P peer has no IP address to ban.
pub(super) fn bannable(addr: &str) -> bool {
    !addr.ends_with(".b32.i2p")
}

/// The list of peers; a line is known by its address.
pub(super) struct Peers;

impl PickList for Peers {
    type Line = String;

    fn pick(x: &Extra) -> &Pick<String> {
        &x.peers
    }
    fn pick_mut(x: &mut Extra) -> &mut Pick<String> {
        &mut x.peers
    }
    fn focus(v: &DetailsView) -> &FocusHandle {
        &v.peers_focus
    }
    fn lines(v: &DetailsView) -> &Lines {
        &v.peer_lines
    }
    fn order(v: &DetailsView, cx: &App) -> Vec<String> {
        let (key, back) = v.extra.panel_peers_by.map_or((v.peer_sort, v.peer_back), |key| (key, false));
        let ask = v.peers_ask(cx);
        let rows = v.peers.iter().flatten().filter(|x| ask.finds(x));
        sorted(rows, key, back, v.peers_all).into_iter().map(|x| x.addr.clone()).collect()
    }
    fn copy(v: &mut DetailsView, cx: &mut Context<DetailsView>) {
        let of = v.picked_of::<Self>(cx);
        v.copy_addresses(&of, false, cx);
        v.close_peer_menu(cx);
    }
    fn open_menu(
        v: &mut DetailsView,
        line: &String,
        at: Point<Pixels>,
        _: bool,
        _: &mut Window,
        cx: &mut Context<DetailsView>,
    ) {
        v.open_peer_menu(at, line, cx);
    }
    fn close_menu(v: &mut DetailsView, cx: &mut Context<DetailsView>) -> bool {
        v.close_peer_menu(cx)
    }
}

impl DetailsView {
    /// Bans one peer or several, and says where they are let in again.
    pub(super) fn ban_peers(&mut self, mut of: Vec<String>, cx: &mut Context<Self>) {
        of.retain(|a| bannable(a));
        let (what, ok) = match of.as_slice() {
            [] => return,
            [a] => (
                L("Couldn't ban the peer", "Не удалось заблокировать пира"),
                Lf!(
                    "Banned {a}. Unban it in Settings → Privacy.",
                    "{a} заблокирован. Снять блокировку — в настройках, «Приватность».",
                ),
            ),
            _ => (
                L("Couldn't ban the peers", "Не удалось заблокировать пиров"),
                Lf!(
                    "Banned {peers}. Unban them in Settings → Privacy.",
                    "Заблокировано: {peers}. Снять блокировку — в настройках, «Приватность».",
                    peers = count(of.len() as u64, ["peer", "peers"], ["пир", "пира", "пиров"]),
                ),
            ),
        };
        self.fire_then_toast(
            what,
            move |s| s.set_bans(of, Vec::new()),
            ok,
            cx,
        );
    }
}
