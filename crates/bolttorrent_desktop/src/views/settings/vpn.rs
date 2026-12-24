//! «VPN» (issue #75): what the torrents go through, for people who know their VPN by its name. On top
//! what is so now, drawn as a way from BoltTorrent to the peers; then what goes through the VPN, and
//! every VPN there is: of this computer's programs and those kept here (`bolttorrent_services::vpn`).
//! One press turns one on, and only once it answers.
//!
//! What the block on top says is known, never supposed: that others don't see the usual address is said when both
//! addresses were asked and differ. A VPN is not in «Изменено вами»: «Вернуть всё» would send the torrents
//! straight without a word.
//!
//! The window speaks of Air here only while it is on: without it «все торренты» are the downloads.

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use futures::channel::oneshot;
use gpui_kit::{
    AnyElement, AsyncApp, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use super::{Key, SettingsView, ui};
use crate::theme::Words as _;
use crate::{
    api::{EngineSettings, Hides, Snapshot, VpnScope, VpnView, VpnWay, WayKind, WayState},
    i18n::{L, Lf},
    model::SettingsSection,
    present::engine_text,
    theme::{self, Palette},
    views::{after::After as _, session_ctl::Confirm},
};

/// The row of the way that is there first: links lead to it.
const FIRST_WAY: &str = "set-vpn-way-0";
/// The row where a proxy is typed in.
const PROXY_ROW: &str = "set-vpn-proxy";
/// The row that says what goes through the VPN.
const SCOPE_ROW: &str = "set-vpn-scope-row";

/// A way that is being tried.
struct Try {
    way: String,
    name: String,
    scope: VpnScope,
    /// It is in use already: only what goes through it changes.
    same: bool,
    /// «Отмена» was pressed.
    stopped: bool,
}

#[derive(Default)]
pub(super) struct Page {
    view: Option<VpnView>,
    busy: Option<Try>,
    /// Which one did not work, and why: a way or a row. Empty for a file that was not taken.
    error: Option<(String, String)>,
    /// The way whose pencil was pressed.
    rename: Option<String>,
    looking: bool,
    /// How many times the page was read again since the last look around.
    since_look: u32,
}

/// What a way is, said after its state.
fn what(w: &VpnWay) -> String {
    match w.kind {
        WayKind::Adapter => Lf!("adapter {place}", "адаптер {place}", place = w.place),
        WayKind::Proxy if w.place.starts_with("127.") => L("a proxy on this computer", "прокси на этом компьютере").to_owned(),
        WayKind::Proxy => Lf!("proxy {place}", "прокси {place}", place = w.place),
        WayKind::WireGuard => L("WireGuard file", "файл WireGuard").to_owned(),
        WayKind::AmneziaWg => L("AmneziaWG file", "файл AmneziaWG").to_owned(),
    }
}

fn of_ours(w: &VpnWay) -> bool {
    matches!(w.kind, WayKind::WireGuard | WayKind::AmneziaWg)
}

/// The word for how a way is, whether it is good or bad news, and what follows it.
fn state_of(w: &VpnWay) -> (&'static str, Option<bool>, String) {
    match &w.state {
        WayState::On if of_ours(w) => (L("Connected inside BoltTorrent", "Подключён внутри BoltTorrent"), Some(true), what(w)),
        WayState::On => (L("On", "Включён"), Some(true), what(w)),
        WayState::Ready => (L("Ready", "Готов"), None, what(w)),
        WayState::Connecting => (L("Connecting…", "Подключается…"), None, what(w)),
        WayState::Off => (
            L("Off", "Выключен"),
            None,
            L("connect in its own program, and it can be used here", "подключитесь в\u{a0}самой программе, и\u{a0}он станет доступен").to_owned(),
        ),
        WayState::Lost(_) if of_ours(w) => (
            L("Doesn't answer", "Не отвечает"),
            Some(false),
            L("BoltTorrent keeps trying by itself", "BoltTorrent пробует снова сам").to_owned(),
        ),
        WayState::Lost(_) | WayState::Gone => (
            L("Doesn't answer", "Не отвечает"),
            Some(false),
            L("turn it on, and the torrents go on by themselves", "включите его, и\u{a0}торренты продолжатся сами").to_owned(),
        ),
    }
}

/// A square with an icon before a line about a VPN.
fn tile(icon: &'static str, size: f32, bg: gpui_kit::Hsla, ink: gpui_kit::Hsla) -> Div {
    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded(theme::r(size / 4.))
        .bg(bg)
        .middle()
        .child(theme::svg_icon(icon, (size * 0.46).round(), ink))
}

/// How a VPN is, for the block at the top.
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// None is used.
    Straight,
    Works,
    /// It is on and hides nothing.
    Open,
    Connects,
    Lost,
}

impl How {
    fn of(w: &VpnWay) -> Self {
        match (&w.state, w.hides) {
            (WayState::On, Hides::No | Hides::Past) => Self::Open,
            (WayState::On, _) => Self::Works,
            (WayState::Lost(_) | WayState::Gone | WayState::Off, _) => Self::Lost,
            _ => Self::Connects,
        }
    }
}

/// A line of the drawing: what goes, through what, and how that is. An empty name: straight.
struct Leg {
    from: &'static str,
    through: String,
    ms: Option<u32>,
    how: How,
}

/// What the torrents go through now, for the block at the top.
struct Now {
    icon: &'static str,
    how: How,
    /// Which sentence it is, for the tests.
    key: &'static str,
    title: String,
    text: String,
    way: Option<VpnWay>,
    legs: Vec<Leg>,
    can_leave: bool,
}

impl SettingsView {
    // ---- what the page is made of ------------------------------------------------------------

    pub(super) fn load_vpns(&mut self, cx: &mut Context<Self>) {
        let call = self.model.read(cx).backend().vpns();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(view) = got
                    && this.vpn.view.as_ref() != Some(&view)
                {
                    this.vpn.view = Some(view);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Looks around for VPN programs: a second or a few.
    pub(super) fn look_for_vpns(&mut self, cx: &mut Context<Self>) {
        self.vpn.since_look = 0;
        if std::mem::replace(&mut self.vpn.looking, true) {
            return;
        }
        let call = self.model.read(cx).backend().look_for_vpns();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let _ = call.await;
            let _ = this.update(cx, |this, cx| {
                this.vpn.looking = false;
                this.load_vpns(cx);
            });
        })
        .detach();
    }

    /// While the page is open: how they are, each time; who is there, now and then.
    pub(super) fn poll_vpns(&mut self, cx: &mut Context<Self>) {
        self.load_vpns(cx);
        // What the router behind an adapter opened.
        if !self.net.form.turns.busy() {
            self.load_net_extras(cx);
        }
        self.vpn.since_look += 1;
        if self.vpn.since_look >= 3 {
            self.look_for_vpns(cx);
        }
    }

    pub(super) fn forget_vpns(&mut self) {
        self.vpn.error = None;
        self.vpn.rename = None;
    }

    // ---- what a press does -------------------------------------------------------------------

    /// What a VPN is to carry when nobody chose: everything the window speaks of.
    fn all_of_it(&self, cx: &Context<Self>) -> VpnScope {
        if self.air_on(cx) { VpnScope::All } else { VpnScope::Downloads }
    }

    /// Lets the torrents through `way`, once it answers.
    fn use_way(&mut self, way: String, scope: VpnScope, cx: &mut Context<Self>) {
        if self.vpn.busy.is_some() {
            return;
        }
        let there = self.vpn.view.iter().flat_map(|v| &v.ways).find(|w| w.id == way);
        let name = there.map(|w| w.name.clone()).unwrap_or_default();
        let same = there.is_some_and(VpnWay::used);
        self.vpn.busy = Some(Try { way: way.clone(), name: name.clone(), scope, same, stopped: false });
        self.vpn.error = None;
        cx.notify();
        let call = self.model.read(cx).backend().use_vpn(way.clone(), scope);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let done = call.await;
            let _ = this.update(cx, |this, cx| {
                let stopped = this.vpn.busy.take().is_some_and(|t| t.stopped);
                match done {
                    Ok(()) => {
                        let air = scope == VpnScope::Seeding && !this.air_on(cx);
                        if air {
                            this.model.update(cx, |m, cx| m.set_air(true, cx));
                        }
                        let said = if same || name.is_empty() {
                            L("Changed what goes through the VPN", "Изменено, что идёт через VPN").to_owned()
                        } else {
                            Lf!("The torrents go through {name}", "Торренты идут через {name}")
                        };
                        this.said(said, air, cx);
                    }
                    Err(_) if stopped => {}
                    Err(e) => {
                        let at = if same { SCOPE_ROW.to_owned() } else { way };
                        this.vpn.error = Some((at, format!("{e:#}")));
                    }
                }
                this.look_for_vpns(cx);
                this.load_vpns(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// «Отмена» while a way is tried.
    fn stop_trying(&mut self, cx: &mut Context<Self>) {
        if let Some(t) = self.vpn.busy.as_mut() {
            t.stopped = true;
            drop(self.model.read(cx).backend().give_up_vpn());
            cx.notify();
        }
    }

    /// `said` with «Отменить», which goes back exactly one step: to the VPN that was there a moment before, if one
    /// was. `air`: seeding through a VPN was turned on on the way.
    fn said(&mut self, said: String, air: bool, cx: &mut Context<Self>) {
        let undo = move |this: &mut Self, cx: &mut Context<Self>| {
            if air {
                this.model.update(cx, |m, cx| m.set_air(false, cx));
            }
            let call = this.model.read(cx).backend().undo_vpn();
            this.after_vpn(L("Couldn't undo it", "Не удалось отменить"), call, cx, |this, cx| this.look_for_vpns(cx));
        };
        self.show_saved(Some(said.into()), true, Box::new(undo), cx);
    }

    /// «Отключить». Where others would see the usual address at once, it asks first: that is not taken back.
    fn ask_to_leave(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.vpn.view.as_ref().filter(|v| v.exposes) else {
            return self.leave_vpn(cx);
        };
        let name = view.ways.iter().find(|w| w.downloads).map(|w| w.name.clone()).filter(|n| !n.is_empty());
        let other = view.ways.iter().any(|w| !w.used() && matches!(w.state, WayState::On | WayState::Ready));
        let straight = if self.air_on(cx) {
            L("Downloads go straight at once, and peers see your usual address.", "Загрузки сразу пойдут напрямую, и\u{a0}пиры увидят ваш обычный адрес.")
        } else {
            L("The torrents go straight at once, and peers see your usual address.", "Торренты сразу пойдут напрямую, и\u{a0}пиры увидят ваш обычный адрес.")
        };
        let text = if other {
            Lf!(
                "{straight} To change the VPN there is no need to turn this one off: press “Use” beside another.",
                "{straight} Чтобы сменить VPN, отключать этот не нужно: нажмите «Использовать» у\u{a0}другого.",
            )
        } else {
            straight.to_owned()
        };
        let (tx, rx) = oneshot::channel::<()>();
        let tx = RefCell::new(Some(tx));
        self.model.update(cx, |m, cx| {
            m.win.confirm = Some(Confirm {
                title: L("Turn the VPN off?", "Отключить VPN?").to_owned(),
                about: name,
                text,
                ok: L("Turn off", "Отключить").to_owned(),
                danger: true,
                run: Rc::new(move |_, _| {
                    if let Some(tx) = tx.borrow_mut().take() {
                        let _ = tx.send(());
                    }
                }),
                other: None,
            });
            cx.notify();
        });
        cx.after_ok(rx, |this, (), cx| this.leave_vpn(cx));
    }

    fn leave_vpn(&mut self, cx: &mut Context<Self>) {
        self.vpn.error = None;
        let call = self.model.read(cx).backend().leave_vpn();
        self.after_vpn(L("Couldn't turn the VPN off", "Не удалось отключить VPN"), call, cx, |this, cx| {
            this.said(L("The VPN is off", "VPN отключён").to_owned(), false, cx);
            this.look_for_vpns(cx);
        });
    }

    /// The trash. The key goes with it, and comes back with «Отменить».
    fn remove_vpn(&mut self, way: &VpnWay, cx: &mut Context<Self>) {
        let call = self.model.read(cx).backend().remove_vpn(way.id.clone());
        let said = Lf!("{name} removed", "«{name}» удалён", name = way.name);
        self.after_vpn(L("Couldn't remove the VPN", "Не удалось удалить VPN"), call, cx, move |this, cx| this.said(said, false, cx));
    }

    /// A way was added: with no other in use, it is what it was added for.
    fn added(&mut self, got: anyhow::Result<String>, cx: &mut Context<Self>) {
        match got {
            Ok(way) => {
                self.vpn.error = None;
                if self.vpn.view.as_ref().is_none_or(|v| !v.ways.iter().any(VpnWay::used)) {
                    self.use_way(way, self.all_of_it(cx), cx);
                } else {
                    self.toast_info(L("Added to the list", "Добавлен в\u{a0}список"), cx);
                }
            }
            Err(e) => self.vpn.error = Some((String::new(), format!("{e:#}"))),
        }
        self.load_vpns(cx);
        cx.notify();
    }

    fn add_vpn(&mut self, call: crate::api::Call<String>, cx: &mut Context<Self>) {
        self.vpn.error = None;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| this.added(got, cx));
        })
        .detach();
    }

    pub(super) fn add_vpn_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let call = self.model.read(cx).backend().add_vpn_file(path);
        self.add_vpn(call, cx);
    }

    /// «Использовать» of the line for a proxy, and Enter in its box.
    pub(super) fn add_vpn_proxy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.text_of(Key::VpnProxy, cx).trim().to_owned();
        if typed.is_empty() {
            return;
        }
        if let Some(f) = self.fields.get(&Key::VpnProxy) {
            f.state.update(cx, |s, cx| s.set_value("", window, cx));
        }
        let back = typed.clone();
        let call = self.model.read(cx).backend().add_vpn_proxy(typed);
        let mut win = window.to_async(cx);
        cx.spawn(async move |this: WeakEntity<Self>, _: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update_in(&mut win, |this, window, cx| {
                if got.is_err()
                    && let Some(f) = this.fields.get(&Key::VpnProxy)
                {
                    // What was typed is there to be mended.
                    f.state.update(cx, |s, cx| s.set_value(back, window, cx));
                }
                this.vpn.error = None;
                match got {
                    Err(e) => {
                        this.vpn.error = Some((PROXY_ROW.into(), format!("{e:#}")));
                        cx.notify();
                    }
                    ok => this.added(ok, cx),
                }
            });
        })
        .detach();
    }

    fn start_vpn_rename(&mut self, way: &VpnWay, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.field(Key::VpnName, None, &way.name, window, cx);
        self.vpn.rename = Some(way.id.clone());
        let name = way.name.clone();
        state.update(cx, |s, cx| {
            s.set_value(name, window, cx);
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        cx.notify();
    }

    /// Enter in the pencil's box gives the name; leaving it keeps the old one.
    pub(super) fn vpn_renamed(&mut self, enter: bool, cx: &mut Context<Self>) {
        let Some(way) = self.vpn.rename.take() else { return };
        let name = self.text_of(Key::VpnName, cx).trim().to_owned();
        if enter && !name.is_empty() {
            let call = self.model.read(cx).backend().rename_vpn(way, name);
            self.after_vpn(L("Couldn't rename the VPN", "Не удалось переименовать VPN"), call, cx, |_, _| {});
        }
        cx.notify();
    }

    /// Reads the list again once `call` is over; `then`, if it went well.
    fn after_vpn(
        &mut self,
        what: &str,
        call: crate::api::Call<()>,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let done = self.model.update(cx, |m, cx| m.act(what, call, cx));
        cx.after(done, |this, ok, cx| {
            if ok.is_some() {
                then(this, cx);
            }
            this.load_vpns(cx);
        });
    }

    // ---- drawing -----------------------------------------------------------------------------

    /// The way the downloads take, or Air alone.
    fn vpn_now(&self, view: &VpnView, s: &EngineSettings, snap: &Snapshot, cx: &Context<Self>) -> Now {
        let air = self.air_on(cx);
        let of_air = view.ways.iter().find(|w| air && w.air);
        let of_downloads = view.ways.iter().find(|w| w.downloads);
        let waiting = self.model.read(cx).air_torrents();
        let sentence = |a: String, b: String| if b.is_empty() { a } else { format!("{a}{} {b}", crate::i18n::stop().trim_end()) };
        let Some(w) = of_downloads.or(of_air).cloned() else {
            let straight = match (&view.direct, &view.plain) {
                (Some(ip), Some(name)) => {
                    Lf!("Past any VPN, over {name}. Peers see {ip}", "Мимо VPN, через {name}. Пиры видят {ip}")
                }
                (None, Some(name)) => Lf!("Past any VPN, over {name}", "Мимо VPN, через {name}"),
                (Some(ip), None) => Lf!("Peers see your usual address: {ip}", "Пиры видят ваш обычный адрес: {ip}"),
                (None, None) => L("Peers see your usual address", "Пиры видят ваш обычный адрес").to_owned(),
            };
            let (title, text) = if s.intake_proxy.is_some() {
                (
                    L("Torrents go through a proxy", "Торренты идут через прокси").to_owned(),
                    L("It is set on the Privacy page", "Он задан на странице «Приватность»").to_owned(),
                )
            } else if let Some(name) = &view.system {
                (
                    Lf!("Torrents go through {name}", "Торренты идут через {name}"),
                    L(
                        "As everything on this computer does. When it goes off, they go straight. Choose it below, and they will wait instead",
                        "Как и\u{a0}всё на этом компьютере. Если он выключится, они пойдут напрямую. Выберите его ниже, и\u{a0}тогда они будут ждать",
                    )
                    .to_owned(),
                )
            } else {
                (L("Torrents go straight", "Торренты идут напрямую").to_owned(), straight)
            };
            let held = (air && waiting > 0 && !snap.link.is_up()).then(|| {
                Lf!("Your seeds in Air wait for a VPN: {waiting}", "Ваши раздачи в\u{a0}Эфире ждут VPN: {waiting}")
            });
            let text = sentence(text, held.unwrap_or_default());
            return Now { icon: "globe", how: How::Straight, key: "straight", title, text, way: None, legs: Vec::new(), can_leave: false };
        };
        let name = w.name.clone();
        let all = of_downloads.is_some();
        // Air can have a way of its own.
        let apart = of_air.filter(|a| all && a.id != w.id);
        let how = How::of(&w);
        let (icon, title, text) = match how {
            How::Lost if w.state == WayState::Gone => (
                "shield-x",
                if all {
                    L("The VPN was removed, the torrents wait", "VPN удалён, торренты ждут")
                } else {
                    L("The VPN was removed, your seeds wait", "VPN удалён, ваши раздачи ждут")
                }
                .to_owned(),
                L(
                    "The one they went through is not in the list any more. Choose another below. Nothing has gone around the VPN",
                    "Того, через который они шли, больше нет в\u{a0}списке. Выберите другой ниже. В\u{a0}обход VPN ничего не ушло",
                )
                .to_owned(),
            ),
            How::Lost => {
                let title = if all {
                    L("The VPN is gone, the torrents wait", "VPN пропал, торренты ждут")
                } else {
                    L("The VPN is gone, your seeds wait", "VPN пропал, ваши раздачи ждут")
                };
                let why = match &w.state {
                    WayState::Lost(why) if !why.is_empty() => {
                        format!("{name}{}{}", crate::i18n::colon(), crate::present::after_colon(&engine_text(why)))
                    }
                    _ => Lf!("{name} is off", "{name} выключен"),
                };
                let kept = L("Nothing has gone around the VPN", "В\u{a0}обход VPN ничего не ушло").to_owned();
                ("shield-x", title.to_owned(), sentence(why, kept))
            }
            How::Open if w.hides == Hides::Past => (
                "triangle-alert",
                Lf!("{name} lets torrents past the VPN", "{name} пускает торренты мимо VPN"),
                Lf!(
                    "Peers see your usual address. Find the rule about torrents (BitTorrent) in the routing of {name} and turn it off",
                    "Пиры видят ваш обычный адрес. Найдите в\u{a0}маршрутизации {name} правило про торренты (BitTorrent) и\u{a0}выключите его",
                ),
            ),
            How::Open => (
                "triangle-alert",
                Lf!("{name} doesn't hide your address", "{name} не скрывает ваш адрес"),
                Lf!(
                    "Peers see {ip}, the same address as without the VPN. Check which server is chosen in it",
                    "Пиры видят {ip}, тот же адрес, что и\u{a0}без VPN. Проверьте, какой сервер в\u{a0}нём выбран",
                    ip = w.seen.map(|ip| ip.to_string()).unwrap_or_default(),
                ),
            ),
            How::Works if all => (
                "shield-check",
                if apart.is_some() {
                    Lf!("Downloads go through {name}", "Загрузки идут через {name}")
                } else {
                    Lf!("Torrents go through {name}", "Торренты идут через {name}")
                },
                match &w.seen {
                    Some(ip) if w.hides == Hides::Yes => {
                        Lf!("Peers see {ip}, not your usual address", "Пиры видят {ip}, а\u{a0}не ваш обычный адрес")
                    }
                    Some(ip) => Lf!("Peers see {ip}", "Пиры видят {ip}"),
                    None if w.asked => {
                        L("Nobody could tell which address peers see", "Какой адрес видят пиры, узнать не удалось").to_owned()
                    }
                    None => L("Asking which address peers see…", "Узнаём, какой адрес видят пиры…").to_owned(),
                },
            ),
            How::Works => (
                "shield-check",
                Lf!("Your seeds go through {name}", "Ваши раздачи идут через {name}"),
                match (&view.direct, &view.plain) {
                    (Some(ip), Some(name)) => {
                        Lf!("Downloads go over {name}: peers see {ip}", "Загрузки идут через {name}: пиры видят {ip}")
                    }
                    (None, Some(name)) => Lf!("Downloads go over {name}", "Загрузки идут через {name}"),
                    (Some(ip), None) => Lf!("Downloads go as usual: peers see {ip}", "Загрузки идут как обычно: пиры видят {ip}"),
                    (None, None) => L("Downloads go as usual", "Загрузки идут как обычно").to_owned(),
                },
            ),
            How::Connects | How::Straight => (
                "shield-half",
                Lf!("Connecting to {name}…", "Подключаемся к\u{a0}{name}…"),
                L("The torrents wait until it answers", "Торренты ждут, пока он ответит").to_owned(),
            ),
        };
        let apart_text = apart.map(|a| match How::of(a) {
            How::Lost => Lf!("Your seeds in Air wait for {name}", "Ваши раздачи в\u{a0}Эфире ждут {name}", name = a.name),
            _ => Lf!("Your seeds in Air go through {name}", "Ваши раздачи в\u{a0}Эфире идут через {name}", name = a.name),
        });
        let leg = |from: &'static str, w: &VpnWay| Leg { from, through: w.name.clone(), ms: w.round_trip_ms, how: How::of(w) };
        let (downloads, seeds) = (L("Downloads", "Загрузки"), L("Your seeds", "Ваши раздачи"));
        let legs = match apart {
            Some(a) => vec![leg(downloads, &w), leg(seeds, a)],
            None if all => vec![leg("BoltTorrent", &w)],
            // Air alone goes through it: the drawing has the other way too.
            None => vec![leg(seeds, &w), Leg { from: downloads, through: String::new(), ms: None, how: How::Straight }],
        };
        let key = match (how, w.hides) {
            (How::Works, _) if !all => "seeds",
            (How::Works, Hides::Yes) => "hidden",
            (How::Works, _) if w.seen.is_some() => "seen",
            (How::Works, _) if w.asked => "unsaid",
            (How::Works, _) => "asking",
            (How::Open, Hides::Past) => "past",
            (How::Open, _) => "same",
            (How::Lost, _) if w.state == WayState::Gone => "gone",
            (How::Lost, _) => "lost",
            (How::Connects | How::Straight, _) => "connects",
        };
        Now { icon, how, key, title, text: sentence(text, apart_text.unwrap_or_default()), way: Some(w), legs, can_leave: view.can_leave }
    }

    /// One line of the drawing. What it goes through stands in the middle, so two lines are one under another.
    fn vpn_leg(leg: &Leg, p: &Palette) -> Div {
        let (on, warn) = (leg.how == How::Works, ui::warn_color(p));
        let pill = |text: String| {
            div()
                .px(px(11.))
                .py(px(6.))
                .rounded(theme::r(8.))
                .text(13., 18.)
                .font_weight(FontWeight::SEMIBOLD)
                .bg(p.raise_2)
                .text_color(p.text)
                .child(div().truncate().child(text))
        };
        let line = || {
            let d = div().rest().min_w(px(14.)).h(px(0.)).border_t_2();
            match leg.how {
                How::Works => d.border_color(p.k),
                How::Open => d.border_color(warn),
                How::Straight => d.border_color(p.line_2),
                How::Connects | How::Lost => d.border_dashed().border_color(p.line_2),
            }
        };
        let through = if leg.how == How::Straight {
            div().flex_shrink_0().text(12.5, 18.).text_color(p.text_2).child(L("straight", "напрямую")).into_any_element()
        } else {
            let text = match leg.ms {
                Some(ms) if on => Lf!("{name} · {ms} ms", "{name} · {ms} мс", name = leg.through),
                _ if leg.through.is_empty() => L("no VPN", "нет VPN").to_owned(),
                _ => leg.through.clone(),
            };
            let d = pill(text).min_w_0();
            match leg.how {
                How::Works => d.bg(p.k).text_color(p.k_ink),
                How::Open => d.bg(warn.opacity(0.18)).text_color(warn),
                _ => d,
            }
            .into_any_element()
        };
        let there = matches!(leg.how, How::Works | How::Open | How::Straight);
        let side = || div().flex_1().row(10.);
        div()
            .row(10.)
            .child(side().child(pill(leg.from.to_owned()).flex_shrink_0()).child(line()))
            .child(through)
            .child(side().child(line()).child(
                pill(L("peers and trackers", "пиры и\u{a0}трекеры").to_owned()).flex_shrink_0().when(!there, |d| d.opacity(0.5)),
            ))
    }

    /// The block at the top: what is so now, and the way drawn under it. Before the page has read it the same
    /// block stands there, so nothing under it moves.
    fn vpn_block(&self, now: &Now, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let ready = self.vpn.view.is_some();
        let tried = self.vpn.busy.as_ref().filter(|t| !t.same);
        let (icon, title, text) = match tried {
            Some(t) => (
                "shield-half",
                match t.name.as_str() {
                    "" => L("Connecting…", "Подключаем…").to_owned(),
                    name => Lf!("Connecting to {name}…", "Подключаемся к\u{a0}{name}…"),
                },
                L("Until it answers, everything stays as it was", "Пока он не ответит, всё остаётся как было").to_owned(),
            ),
            None if ready => (now.icon, now.title.clone(), now.text.clone()),
            None => ("shield-half", L("Checking how the torrents go…", "Смотрим, как идут торренты…").to_owned(), "\u{a0}".to_owned()),
        };
        let (bg, ink) = match now.how {
            How::Works if tried.is_none() && ready => (p.k, p.k_ink),
            How::Lost | How::Open if tried.is_none() && ready => (ui::warn_color(p).opacity(0.18), ui::warn_color(p)),
            _ => (p.raise_2, p.text_2),
        };
        let key = format!("set-vpn-how-{}", if tried.is_some() { "tried" } else { now.key });
        let button = match tried {
            Some(t) => Some(ui::button_if("set-vpn-stop", None, L("Cancel", "Отмена"), !t.stopped, p).when(!t.stopped, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.stop_trying(cx)))
            })),
            None => (ready && now.can_leave).then(|| {
                let can = self.vpn.busy.is_none();
                ui::button_if("set-vpn-off", None, L("Turn off", "Отключить"), can, p)
                    .when(can, |b| b.on_click(cx.listener(|this, _, _, cx| this.ask_to_leave(cx))))
            }),
        };
        let head = div()
            .row(16.)
            .px(px(ui::ROW_X))
            .py(px(18.))
            .child(tile(icon, 52., bg, ink))
            .child(
                div()
                    .rest()
                    .col()
                    .child(
                        div()
                            .debug_selector(|| "set-vpn-now".into())
                            .text(17., 24.)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(title),
                    )
                    .child(div().debug_selector(move || key).mt(px(2.)).text(13., 19.).text_color(p.text_2).child(text)),
            )
            .children(button);
        let legs = (ready && !now.legs.is_empty()).then(|| {
            div()
                .border_t_1()
                .border_color(p.line)
                .col()
                .gap(px(8.))
                .px(px(ui::ROW_X))
                .py(px(13.))
                .children(now.legs.iter().map(|leg| Self::vpn_leg(leg, p)))
        });
        let title = SharedString::from(L("Now", "Сейчас"));
        let card = ui::card(vec![div().col().child(head).children(legs).into_any_element()], p);
        ui::part(title.clone(), false, ui::group_frame(Some(icon), title, None, None, card, p), p).into_any_element()
    }

    fn way_row(&mut self, i: usize, w: &VpnWay, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> ui::Row {
        let id = SharedString::from(format!("set-vpn-way-{i}"));
        let icon = match w.kind {
            WayKind::Adapter => "network",
            WayKind::Proxy => "shield-check",
            WayKind::WireGuard | WayKind::AmneziaWg => "file-lock",
        };
        let row = ui::Row::new(id, w.name.clone())
            .lead(tile(icon, 38., p.raise_2, p.text))
            .keywords("vpn впн proton mullvad nordvpn surfshark airvpn wireguard amnezia hiddify v2rayn happ clash warp vless hysteria shadowsocks openvpn");
        if self.vpn.rename.as_deref() == Some(w.id.as_str()) {
            let state = self.field(Key::VpnName, None, &w.name, window, cx);
            let focus = gpui_kit::Focusable::focus_handle(state.read(cx), cx);
            let focused = focus.is_focused(window);
            let name_box = ui::text_box(&state, focus.clone(), focused, false, Some(230.), p)
                // Esc drops the new name here, not the whole of Settings.
                .on_action(cx.listener(|this, _: &crate::app::CloseTop, _, cx| {
                    this.vpn.rename = None;
                    cx.notify();
                }));
            return row.focus_on_label(focus).control(name_box);
        }
        let (word, good, rest) = state_of(w);
        let color = match good {
            Some(true) => p.k_text(),
            Some(false) => ui::warn_color(p),
            None => p.text_2,
        };
        let error = self.vpn.error.as_ref().filter(|(id, _)| *id == w.id).map(|(_, e)| engine_text(e));
        // The room a row leaves over what is under its title is more than a hint has.
        let said = div()
            .mt(px(-5.))
            .flex()
            .flex_wrap()
            .text(12.5, 18.)
            .text_color(p.text_2)
            .child(div().mr(px(4.)).text_color(color).child(word))
            .child(format!("· {rest}"));
        let busy = self.vpn.busy.as_ref().is_some_and(|t| t.way == w.id && !t.same);
        let quiet = |text: &str| div().flex_shrink_0().text(13., 18.).text_color(p.text_3).child(text.to_owned());
        let control = if busy {
            quiet(L("Connecting…", "Подключаем…")).into_any_element()
        } else if w.downloads || w.air && self.air_on(cx) {
            div()
                .flex_shrink_0()
                .text(13., 18.)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.k_text())
                .child(L("In use", "Используется"))
                .into_any_element()
        } else {
            let (way, scope) = (w.id.clone(), self.scope_now(cx));
            let can = w.state != WayState::Off && self.vpn.busy.is_none();
            ui::button_if(SharedString::from(format!("set-vpn-use-{i}")), None, L("Use", "Использовать"), can, p)
                .when(can, |b| b.on_click(cx.listener(move |this, _, _, cx| this.use_way(way.clone(), scope, cx))))
                .into_any_element()
        };
        let acts = (w.kept && !busy).then(|| {
            let of = w.clone();
            let acts = ui::acts().child(
                ui::x_btn(SharedString::from(format!("set-vpn-name-{i}")), "pencil", Lf!("Rename {name}", "Переименовать «{name}»", name = w.name), p)
                    .on_click(cx.listener(move |this, _, window, cx| this.start_vpn_rename(&of, window, cx))),
            );
            let of = w.clone();
            acts.when(!w.used(), |d| {
                d.child(
                    ui::x_btn(SharedString::from(format!("set-vpn-del-{i}")), "trash", Lf!("Remove {name}", "Удалить «{name}»", name = w.name), p).on_click(
                        cx.listener(move |this, _, _, cx| this.remove_vpn(&of, cx)),
                    ),
                )
            })
        });
        let failed = error.is_some();
        row.error(error)
            .when(!failed, |r| r.below(said))
            .control(div().row(10.).children(acts).child(control))
    }

    /// What goes through the VPN in use: the same goes through the next one.
    fn scope_now(&self, cx: &Context<Self>) -> VpnScope {
        let ways = self.vpn.view.iter().flat_map(|v| &v.ways);
        let (mut downloads, mut air) = (false, false);
        for w in ways {
            (downloads, air) = (downloads || w.downloads, air || w.air);
        }
        if !downloads && air && self.air_on(cx) { VpnScope::Seeding } else { self.all_of_it(cx) }
    }

    /// «Что пускать через VPN», while one works.
    fn vpn_rules(&self, w: &VpnWay, s: &EngineSettings, snap: &Snapshot, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        // What was pressed stands there at once; if it does not come to that, it goes back and the row says why.
        let tried = self.vpn.busy.as_ref();
        let scope = tried.filter(|t| t.same).map_or_else(|| self.scope_now(cx), |t| t.scope);
        let way = w.id.clone();
        let all = self.all_of_it(cx);
        let choice = ui::choice(
            "set-vpn-scope",
            &[(all, L("All torrents", "Все торренты")), (VpnScope::Seeding, L("Only my seeds", "Только мои раздачи"))],
            scope,
            p,
            |to| {
                let way = way.clone();
                Box::new(cx.listener(move |this, _, _, cx| {
                    if to != scope {
                        this.use_way(way.clone(), to, cx);
                    }
                }))
            },
        );
        let error = self.vpn.error.as_ref().filter(|(at, _)| at == SCOPE_ROW).map(|(_, e)| engine_text(e));
        let what = ui::Row::new(SCOPE_ROW, L("Through the VPN", "Через VPN идут"))
            .hint(if scope == VpnScope::Seeding {
                L(
                    "Only what you seed in Air, the network for your own torrents. Downloads go as usual.",
                    "Только то, что вы раздаёте в\u{a0}Эфире, сети для своих раздач. Загрузки идут как обычно",
                )
            } else {
                L(
                    "Downloading, seeding, trackers and the search for peers. Updates and the Web UI go as usual.",
                    "Скачивание, раздача, трекеры и\u{a0}поиск пиров. Обновления и\u{a0}веб-интерфейс идут как обычно",
                )
            })
            .error(error)
            // Nothing is chosen here while another VPN is tried.
            .control(choice.when(tried.is_some_and(|t| !t.same), |d| d.opacity(0.5)));
        let word = |text: &str| {
            div().flex_shrink_0().text(13., 18.).font_weight(FontWeight::MEDIUM).text_color(p.k_text()).child(text.to_owned())
        };
        let gone = ui::Row::new("set-vpn-kill", L("If the VPN goes away", "Если VPN пропадёт"))
            .hint(L(
                "The torrents stop, and go on by themselves when it is back. Nothing goes around it.",
                "Торренты остановятся и\u{a0}сами продолжат, когда он вернётся. В\u{a0}обход ничего не уйдёт",
            ))
            .keywords("kill switch leak утечка защита")
            .control(word(L("Always on", "Всегда включено")));
        let port = self.vpn_port(w, scope, s, snap, p, cx);
        // Programs like v2rayN have such a rule, some sets of rules bring it along, and nobody on this side of the
        // proxy sees it. Once peers tell of it, the block on top does.
        let rules = (w.kind == WayKind::Proxy && w.place.starts_with("127.") && w.hides != Hides::Past).then(|| {
            ui::Row::new("set-vpn-program", Lf!("Rules of {name}", "Правила {name}", name = w.name))
                .hint(L(
                    "Some programs have a rule that lets torrents past the VPN, “BitTorrent direct”. Turn it off there. If peers see your usual address, BoltTorrent tells you.",
                    "В\u{a0}некоторых программах есть правило «торрент напрямую», оно пускает торренты мимо VPN. Выключите его там. Если пиры увидят ваш обычный адрес, BoltTorrent предупредит",
                ))
                .keywords("v2rayn routing bittorrent direct rule маршрутизация правило напрямую")
        });
        let udp = (w.udp == Some(false)).then(|| {
            ui::Row::new("set-vpn-udp", L("Finding peers without a tracker", "Поиск пиров без трекера")).hint(L(
                "This proxy carries no UDP, so DHT and uTP are off and there are fewer peers.",
                "Этот прокси не пропускает UDP, поэтому DHT и\u{a0}uTP не работают и\u{a0}пиров меньше",
            ))
        });
        ui::Group::new(L("What goes through the VPN", "Что пускать через VPN"))
            .icon("arrow-left-right")
            .rows([what, gone, port])
            .rows(rules)
            .rows(udp)
            .build(p)
    }

    /// «Порт для входящих»: whether others get in, as far as that is known, and else what the port is.
    fn vpn_port(&self, w: &VpnWay, scope: VpnScope, s: &EngineSettings, snap: &Snapshot, p: &Palette, cx: &mut Context<Self>) -> ui::Row {
        let port = ui::Row::new("set-vpn-port", L("Port for incoming peers", "Порт для входящих"))
            .keywords("port forward forwarding проброс порта");
        if w.kind == WayKind::Proxy {
            return port.hint(L(
                "Nobody can connect to you through a proxy: that is how proxies are. Downloading works, seeding reaches fewer people.",
                "Через прокси к\u{a0}вам никто не подключится, так они устроены. Скачиванию это не мешает, раздача дойдёт до меньшего числа людей",
            ));
        }
        // Each network has a port of its own.
        let (row, came, typed) = if scope == VpnScope::Seeding {
            ("set-air-port-row", snap.air_reach.incoming, s.air_port_fixed.or(s.air_port))
        } else {
            ("set-in-port-row", snap.intake_reach.incoming, s.intake_port_fixed.or(s.intake_port))
        };
        // A program's own adapter: the port was asked of the router behind it, as at home.
        let mapped = (w.kind == WayKind::Adapter && w.downloads)
            .then_some(self.net.form.view.as_ref())
            .flatten()
            .and_then(|v| super::reach::mapped(&v.status.natpmp_mapped).first().map(|(_, outer)| *outer));
        let good = |text: &'static str| {
            div()
                .flex_shrink_0()
                .row(7.)
                .child(div().size(px(8.)).rounded_full().bg(p.k))
                .child(div().text(13., 18.).text_color(p.text_2).child(text))
        };
        let to_network = |label: &'static str, cx: &mut Context<Self>| {
            ui::button("set-vpn-port-go", None, label, p).on_click(cx.listener(move |this, _, window, cx| {
                this.lead_to(SettingsSection::Network, row, window, cx);
            }))
        };
        if came > 0 {
            let n = super::fmt_num(came);
            return port
                .hint(Lf!("Others get in: {n} connections since the start", "До вас добираются: {n} подключений с\u{a0}запуска"))
                .control(good(L("Works", "Работает")));
        }
        match (w.port.or(mapped), typed) {
            (Some(open), _) => port
                .hint(Lf!(
                    "The VPN opened port {open}, and BoltTorrent took it by itself. Nobody has connected yet.",
                    "VPN открыл порт {open}, BoltTorrent взял его сам. Пока никто не подключался",
                ))
                .control(good(L("Open", "Открыт"))),
            (None, Some(n)) => port
                .hint(Lf!(
                    "Port {n} is entered on the Network page. Nobody has connected yet. It works if this is the port your VPN gave you.",
                    "На странице «Сеть» вписан порт {n}. Пока никто не подключался. Он работает, если именно его вам выдал VPN",
                ))
                .control(to_network(L("Change the port", "Изменить порт"), cx)),
            (None, None) => port
                .hint(L(
                    "This VPN opened no port by itself. If it gave you one in your account, enter it on the Network page.",
                    "Сам этот VPN порт не открыл. Если он выдал вам порт в\u{a0}личном кабинете, впишите его на странице «Сеть»",
                ))
                .control(to_network(L("Enter the port", "Указать порт"), cx)),
        }
    }

    pub(super) fn vpn(
        &mut self,
        s: &EngineSettings,
        snap: &Snapshot,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = self.vpn.view.clone().unwrap_or_default();
        let now = self.vpn_now(&view, s, snap, cx);
        let mut page = div().flex().flex_col();
        if !ui::searching() {
            page = page.child(self.vpn_block(&now, p, cx));
        }
        if let Some(w) = now.way.as_ref().filter(|_| now.how != How::Lost) {
            page = page.child(self.vpn_rules(w, s, snap, p, cx));
        }

        let mut list = ui::Group::new(if now.way.is_some() {
            L("Your VPNs", "Ваши VPN")
        } else {
            L("Found on this computer", "Найдено на этом компьютере")
        })
        .icon("radar");
        if now.way.is_none() && !view.ways.is_empty() {
            list = list.about(L("Choose your VPN. There is nothing to set up", "Выберите свой VPN. Настраивать ничего не нужно"));
        }
        let mut rows = Vec::new();
        // One that was removed is told of on top: there is nothing to press in a row of it.
        for (i, w) in view.ways.iter().filter(|w| w.state != WayState::Gone).enumerate() {
            rows.push(self.way_row(i, w, p, window, cx));
        }
        if rows.is_empty() {
            rows.push(if view.looked {
                ui::Row::new(FIRST_WAY, L("No VPN found", "VPN не нашёлся")).hint(L(
                    "Connect in the program of your VPN, and it will appear here by itself.",
                    "Подключитесь в\u{a0}программе вашего VPN, и\u{a0}он появится здесь сам",
                ))
            } else {
                ui::Row::new(FIRST_WAY, L("Looking…", "Ищем…"))
            });
        }
        page = page.child(list.rows(rows).build(p));

        let failed = |id: &str| self.vpn.error.as_ref().filter(|(at, _)| at == id).map(|(_, e)| engine_text(e));
        let (file_error, proxy_error) = (failed(""), failed(PROXY_ROW));
        let file = ui::Row::new("set-vpn-file", L("Add a WireGuard or AmneziaWG file", "Добавить файл WireGuard или AmneziaWG"))
            .lead(tile("file-plus", 38., p.raise_2, p.text))
            .hint(L(
                "Proton, Mullvad, Surfshark and AirVPN give a .conf file in your account. No other program is needed.",
                "Файл .conf скачивают в\u{a0}кабинете Proton, Mullvad, Surfshark, AirVPN. Другая программа не нужна",
            ))
            .error(file_error)
            .keywords("wireguard amnezia amneziawg awg wg conf config конфиг впн")
            .control(ui::button("set-vpn-file-go", None, L("Choose file…", "Выбрать файл…"), p).on_click(cx.listener(
                |this, _, _, cx| {
                    this.pick_path(false, cx, |this, path, cx| this.add_vpn_file(PathBuf::from(path), cx));
                },
            )));
        let state = self.field(Key::VpnProxy, None, "127.0.0.1:1080", window, cx);
        let focus = gpui_kit::Focusable::focus_handle(state.read(cx), cx);
        let typed = !state.read(cx).value().trim().is_empty();
        let proxy_box = ui::text_box(&state, focus.clone(), focus.is_focused(window), proxy_error.is_some(), Some(210.), p);
        let proxy = ui::Row::new(PROXY_ROW, L("Another proxy", "Другой прокси"))
            .lead(tile("plug", 38., p.raise_2, p.text))
            .hint(L(
                "If your program was not found: its SOCKS5 address and port.",
                "Если ваша программа не нашлась: её адрес и\u{a0}порт SOCKS5",
            ))
            .error(proxy_error)
            .keywords("socks socks5 proxy port hiddify v2rayn nekobox throne clash shadowsocks прокси впн")
            .focus_on_label(focus)
            .control(div().row(8.).child(proxy_box).child(
                ui::button_if("set-vpn-proxy-go", None, L("Use", "Использовать"), typed, p).when(typed, |b| {
                    b.on_click(cx.listener(|this, _, window, cx| this.add_vpn_proxy(window, cx)))
                }),
            ));
        page.child(
            ui::Group::new(L("Not in the list?", "Нет в\u{a0}списке?"))
                .icon("plus")
                .rows([file, proxy])
                .build(p),
        )
    }
}
