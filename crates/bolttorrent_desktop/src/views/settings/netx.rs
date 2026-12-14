//! Intake's network extras from qBittorrent 5.3 in Settings: trackers added to new downloads,
//! the embedded tracker, announcing to trackers and the router's NAT-PMP status (Network), and
//! anonymous mode and bans by range (Privacy). The values come from `Backend::net_extras`
//! when the section opens and go back with `set_net_extras`.

use std::collections::HashMap;

use gpui_kit::component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, Hsla, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div, px,
};

use super::{SettingsView, Turns, newest, tr, ui};
use crate::{
    api::{BanRule, NetExtras, NetExtrasView},
    i18n::{L, plural},
    theme::{self, Palette},
    views::dialogs::{Btn, Size, btn, input_frame},
};

/// The one-line boxes of the extras.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum NetBox {
    Url,
    TrackerPort,
    AnnounceIp,
    AnnouncePort,
    MaxHttp,
    StopTimeout,
    Ban,
}

/// What the page keeps between frames.
#[derive(Default)]
pub(super) struct NetPage {
    view: Option<NetExtrasView>,
    gen_: u64,
    list: Option<Entity<TextareaState>>,
    list_synced: Option<String>,
    list_error: Option<String>,
    boxes: HashMap<NetBox, Entity<InputState>>,
    /// The saved value each box showed last: a new one replaces the text.
    synced: HashMap<NetBox, String>,
    errors: HashMap<NetBox, String>,
    subs: Vec<Subscription>,
    pub(super) turns: Turns<NetExtras>,
    /// The settings couldn't be read (else «Loading…» would stay for good).
    failed: bool,
}

impl NetPage {
    /// The section opens again: the boxes show the saved values again, without errors.
    pub(super) fn forget(&mut self) {
        self.synced.clear();
        self.errors.clear();
        self.list_synced = None;
        self.list_error = None;
    }
}

/// The saved value a box shows.
fn box_value(b: NetBox, s: &NetExtras) -> String {
    match b {
        NetBox::Url => s.add_trackers_url.clone(),
        NetBox::TrackerPort => s.tracker_port.to_string(),
        NetBox::AnnounceIp => s.announce_ip.clone(),
        NetBox::AnnouncePort => s.announce_port.to_string(),
        NetBox::MaxHttp => s.max_http_announces.to_string(),
        NetBox::StopTimeout => s.stop_tracker_timeout_secs.to_string(),
        NetBox::Ban => String::new(),
    }
}

/// A whole number from `lo` to `hi`, or the error in the reader's words.
fn number(t: &str, lo: u32, hi: u32) -> Result<u32, String> {
    match t.trim().parse::<u32>() {
        Ok(n) if (lo..=hi).contains(&n) => Ok(n),
        _ => Err(tr(
            format!("A whole number from {lo} to {hi}"),
            format!("Нужно целое число от {lo} до {hi}"),
        )),
    }
}

/// Checks a box's text and writes it into `s`.
fn apply_box(b: NetBox, t: &str, s: &mut NetExtras) -> Result<(), String> {
    let t = t.trim();
    match b {
        NetBox::Url => {
            if !t.is_empty() && !bolttorrent_core::netx::is_http_link(t) {
                return Err(L(
                    "An http:// or https:// link to a list of trackers",
                    "Нужна ссылка http:// или https:// на список трекеров",
                )
                .to_owned());
            }
            s.add_trackers_url = t.to_owned();
        }
        NetBox::TrackerPort => s.tracker_port = number(t, 1, 65535)? as u16,
        NetBox::AnnounceIp => {
            if !t.is_empty() && t.parse::<std::net::IpAddr>().is_err() {
                return Err(L(
                    "An IP address like 203.0.113.7, or empty",
                    "Нужен IP-адрес вроде 203.0.113.7 или пусто",
                )
                .to_owned());
            }
            s.announce_ip = t.to_owned();
        }
        NetBox::AnnouncePort => s.announce_port = number(t, 0, 65535)? as u16,
        NetBox::MaxHttp => s.max_http_announces = number(t, 1, 1000)?,
        NetBox::StopTimeout => s.stop_tracker_timeout_secs = number(t, 0, 60)?,
        NetBox::Ban => {}
    }
    Ok(())
}

/// The lines of the tracker list that are not tracker addresses, by number.
fn bad_lines(text: &str) -> Vec<usize> {
    bolttorrent_core::netx::bad_tracker_lines(text)
}

fn ago_text(unix: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mins = now.saturating_sub(unix) / 60;
    if mins < 1 {
        L("just now", "только что").to_owned()
    } else if mins < 60 {
        tr(format!("{mins} min ago"), format!("{mins} мин назад"))
    } else {
        let h = mins / 60;
        tr(format!("{h} h ago"), format!("{h} ч назад"))
    }
}

impl SettingsView {
    /// Reads the extras from the engine (when Network or Privacy opens, and after a change).
    pub(super) fn load_net_extras(&mut self, cx: &mut Context<Self>) {
        self.net.gen_ += 1;
        let gen_ = self.net.gen_;
        let call = self.model.read(cx).backend().net_extras();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| {
                if this.net.gen_ == gen_ {
                    match got {
                        Ok(v) => {
                            this.net.view = Some(v);
                            this.net.failed = false;
                        }
                        Err(_) => this.net.failed = this.net.view.is_none(),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Saves the extras with one change; the box errors stay until the text is right.
    fn save_net(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut NetExtras)) {
        let Some(view) = &self.net.view else { return };
        let mut next = view.settings.clone();
        edit(&mut next);
        if next == view.settings {
            return;
        }
        // Shown at once; the engine's answer follows. A reading on its way would show the old
        // value: it is dropped.
        if let Some(v) = self.net.view.as_mut() {
            v.settings = next.clone();
        }
        self.net.gen_ += 1;
        if let Some(next) = self.net.turns.ask(next, newest) {
            self.send_net(next, cx);
        }
        cx.notify();
    }

    /// One save of the extras; the next waiting one follows it, the last reads them back.
    fn send_net(&mut self, next: NetExtras, cx: &mut Context<Self>) {
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_net_extras(next);
            m.act(
                L(
                    "Couldn't save the network settings",
                    "Не удалось сохранить настройки сети",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            task.await;
            let _ = this.update(cx, |this, cx| match this.net.turns.done() {
                Some(next) => this.send_net(next, cx),
                None => this.load_net_extras(cx),
            });
        })
        .detach();
    }

    /// The box `b`, made the first time; it takes the saved value when that changed and the
    /// box is not being typed in.
    fn net_box(
        &mut self,
        b: NetBox,
        value: String,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if !self.net.boxes.contains_key(&b) {
            let placeholder = placeholder.to_owned();
            let state = cx.new(|cx| InputState::new(window, cx));
            state.update(cx, |s, cx| s.set_placeholder(placeholder, window, cx));
            self.net.subs.push(cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &InputEvent, window, cx| match ev {
                    // Enter in the ban box is its «Ban».
                    InputEvent::PressEnter { .. } if b == NetBox::Ban => this.ban_typed(window, cx),
                    InputEvent::Blur | InputEvent::PressEnter { .. } => this.commit_net(b, cx),
                    InputEvent::Change => {
                        if this.net.errors.contains_key(&b) {
                            let t = this.net_text(b, cx);
                            let mut probe = NetExtras::default();
                            let ok = if b == NetBox::Ban {
                                BanRule::parse(&t).is_ok()
                            } else {
                                apply_box(b, &t, &mut probe).is_ok()
                            };
                            if ok {
                                this.net.errors.remove(&b);
                            }
                        }
                        cx.notify();
                    }
                    InputEvent::Focus => {}
                },
            ));
            self.net.boxes.insert(b, state);
        }
        let state = self.net.boxes[&b].clone();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        if !focused && b != NetBox::Ban && self.net.synced.get(&b) != Some(&value) {
            state.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
            self.net.synced.insert(b, value);
            self.net.errors.remove(&b);
        }
        state
    }

    fn net_text(&self, b: NetBox, cx: &Context<Self>) -> String {
        self.net
            .boxes
            .get(&b)
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default()
    }

    /// A box was left (or Enter pressed): check and save.
    fn commit_net(&mut self, b: NetBox, cx: &mut Context<Self>) {
        if b == NetBox::Ban {
            return;
        }
        let Some(view) = &self.net.view else { return };
        let t = self.net_text(b, cx);
        let mut next = view.settings.clone();
        match apply_box(b, &t, &mut next) {
            Err(e) => {
                self.net.errors.insert(b, e);
                cx.notify();
            }
            Ok(()) => {
                self.net.errors.remove(&b);
                self.save_net(cx, move |s| *s = next);
            }
        }
    }

    /// The tracker list box; saved when it is left.
    fn net_list(
        &mut self,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if self.net.list.is_none() {
            let state = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .rows(4)
                    .placeholder("udp://tracker.example.org:1337/announce")
            });
            self.net.subs.push(cx.subscribe_in(
                &state,
                window,
                |this, _, ev: &InputEvent, _, cx| match ev {
                    InputEvent::Blur => this.commit_net_list(cx),
                    InputEvent::Change => {
                        if this.net.list_error.is_some() {
                            let t = this.net_list_text(cx);
                            if bad_lines(&t).is_empty() {
                                this.net.list_error = None;
                            }
                        }
                        cx.notify();
                    }
                    _ => {}
                },
            ));
            self.net.list = Some(state);
        }
        let Some(state) = self.net.list.clone() else {
            unreachable!("the list was just made")
        };
        let focused = state.read(cx).focus_handle(cx).contains_focused(window, cx);
        if !focused && self.net.list_synced.as_deref() != Some(value) {
            state.update(cx, |s, cx| s.set_value(value.to_owned(), window, cx));
            self.net.list_synced = Some(value.to_owned());
            self.net.list_error = None;
        }
        state
    }

    fn net_list_text(&self, cx: &Context<Self>) -> String {
        self.net
            .list
            .as_ref()
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn commit_net_list(&mut self, cx: &mut Context<Self>) {
        let t = self.net_list_text(cx);
        let bad = bad_lines(&t);
        if let Some(&first) = bad.first() {
            self.net.list_error = Some(tr(
                format!("Line {first} is not a tracker address: use http://, https:// or udp://"),
                format!("В строке {first} не адрес трекера: нужен http://, https:// или udp://"),
            ));
            cx.notify();
            return;
        }
        self.net.list_error = None;
        let text = t.trim_end().to_owned();
        self.save_net(cx, move |s| s.add_trackers = text);
    }

    /// A switch of the extras.
    #[allow(clippy::too_many_arguments)]
    fn net_toggle(
        &mut self,
        id: &'static str,
        on: bool,
        title: &str,
        hint: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
        flip: fn(&mut NetExtras),
    ) -> Div {
        ui::toggle_row(
            ui::check_label(
                id,
                on,
                title.to_owned(),
                Some(hint.to_owned().into()),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| this.save_net(cx, flip))),
            p,
        )
    }

    /// A row with a box on the right and its hint (or error) under the title.
    #[allow(clippy::too_many_arguments)]
    fn net_row(
        &mut self,
        b: NetBox,
        title: &str,
        hint: String,
        placeholder: &str,
        width: f32,
        s: &NetExtras,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = self.net_box(b, box_value(b, s), placeholder, window, cx);
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.net.errors.get(&b).cloned();
        let line: (SharedString, Hsla) = match &error {
            Some(e) => (e.clone().into(), p.red),
            None => (hint.into(), p.text_3),
        };
        ui::row(p)
            .child(ui::label(title.to_owned(), Some(line), p))
            .child(ui::input_box(
                &state,
                focused,
                error.is_some(),
                true,
                Some(width),
                32.,
                p,
            ))
    }

    /// Intake sub-tab: the router's answer to UPnP / NAT-PMP.
    pub(super) fn net_router_row(&self, forwarding: bool, p: &Palette) -> Div {
        let Some(view) = self.net.view.as_ref() else {
            return div();
        };
        let st = &view.status;
        let (router_text, router_color) = if !forwarding {
            (
                L(
                    "Off: UPnP / NAT-PMP is off for Intake (or Intake uses a proxy).",
                    "Выключено: UPnP / NAT-PMP у Приёмной выключен (или она идёт через прокси).",
                )
                .to_owned(),
                p.text_3,
            )
        } else if let Some(e) = &st.natpmp_error {
            (
                tr(
                    format!("NAT-PMP: {e}. UPnP may still have opened the port."),
                    format!("NAT-PMP: {e}. Порт мог открыть UPnP."),
                ),
                p.amber,
            )
        } else if !st.natpmp_mapped.is_empty() {
            let ext = st
                .natpmp_external_ip
                .clone()
                .unwrap_or_else(|| "?".to_owned());
            let list = st.natpmp_mapped.join(", ");
            (
                tr(
                    format!("NAT-PMP: the router forwards {list}; external address {ext}."),
                    format!("NAT-PMP: роутер пробрасывает {list}; внешний адрес {ext}."),
                ),
                p.text_3,
            )
        } else {
            (
                L(
                    "Asking the router (NAT-PMP and UPnP)…",
                    "Спрашиваем роутер (NAT-PMP и UPnP)…",
                )
                .to_owned(),
                p.text_3,
            )
        };
        ui::row(p).child(ui::label(
            L("Port forwarding on the router", "Проброс порта на роутере"),
            Some((router_text.into(), router_color)),
            p,
        ))
    }

    /// Trackers & I2P sub-tab: trackers added to new downloads, the embedded tracker,
    /// announcing to trackers.
    pub(super) fn net_blocks(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(view) = self.net.view.clone() else {
            if self.net.failed {
                return div().child(self.read_failed(
                    "set-net-retry",
                    L(
                        "Couldn't read the network settings.",
                        "Не удалось прочитать настройки сети.",
                    ),
                    p,
                    cx,
                    |this, cx| this.load_net_extras(cx),
                ));
            }
            return div().child(ui::cs(L("Loading…", "Загрузка…"), false, p));
        };
        let (s, st) = (&view.settings, &view.status);

        // ---- Trackers for new downloads
        let list_t = self.net_toggle(
            "set-net-addtr",
            s.add_trackers_enabled,
            L(
                "Add these trackers to new downloads",
                "Добавлять эти трекеры к новым загрузкам",
            ),
            L(
                "One address per line; an empty line starts the next tier. Private torrents keep only their own trackers.",
                "По адресу в строке, пустая строка начинает следующий уровень. Закрытые раздачи остаются только со своими трекерами.",
            ),
            p,
            window,
            cx,
            |s| s.add_trackers_enabled = !s.add_trackers_enabled,
        );
        let list_state = self.net_list(&s.add_trackers, window, cx);
        let list_focused = list_state
            .read(cx)
            .focus_handle(cx)
            .contains_focused(window, cx);
        // The press stays in the box, as in `ui::input`: the card would take the focus back.
        let list_box = gpui_kit::InteractiveElement::on_mouse_down(
            input_frame(list_focused, self.net.list_error.is_some(), p),
            gpui_kit::MouseButton::Left,
            |_, _, cx| cx.stop_propagation(),
        )
        .child(
            Textarea::new(&list_state)
                .appearance(false)
                .bordered(false)
                .font_family(theme::font_mono())
                .text_size(theme::fs(12.))
                .line_height(theme::fs(18.))
                .h(px(4. * 18. + 16.)),
        );
        let list_line = match &self.net.list_error {
            Some(e) => ui::block_small(e.clone(), p.red),
            None => ui::block_small(
                L(
                    "WebTorrent trackers (wss://) are skipped: BoltTorrent doesn't speak WebRTC.",
                    "Трекеры WebTorrent (wss://) пропускаются: BoltTorrent не работает с WebRTC.",
                ),
                p.text_3,
            ),
        };
        let url_t = self.net_toggle(
            "set-net-urltr",
            s.add_trackers_url_enabled,
            L(
                "Add trackers from a list on the web",
                "Добавлять трекеры из списка по ссылке",
            ),
            L(
                "The list is downloaded over Intake's network and refreshed every 6 hours.",
                "Список скачивается через сеть Приёмной и обновляется раз в 6 часов.",
            ),
            p,
            window,
            cx,
            |s| s.add_trackers_url_enabled = !s.add_trackers_url_enabled,
        );
        let url_hint = if !s.add_trackers_url_enabled {
            L("Off.", "Выключено.").to_owned()
        } else if let Some(e) = &st.url_error {
            tr(
                format!("Couldn't load it: {e}. Trying again in 10 minutes."),
                format!("Не удалось загрузить: {e}. Новая попытка через 10 минут."),
            )
        } else if let Some(at) = st.url_fetched_unix {
            let n = st.url_trackers as u64;
            let word = plural(
                n,
                ["tracker", "trackers"],
                ["трекер", "трекера", "трекеров"],
            );
            tr(
                format!("Loaded {n} {word}, {}.", ago_text(at)),
                format!("Загружено: {n} {word}, {}.", ago_text(at)),
            )
        } else {
            L(
                "Loads while Intake is running.",
                "Загрузится, пока работает Приёмная.",
            )
            .to_owned()
        };
        let url_row = self.net_row(
            NetBox::Url,
            L("List address", "Адрес списка"),
            url_hint,
            "https://…/trackers.txt",
            300.,
            s,
            p,
            window,
            cx,
        );

        // ---- Embedded tracker
        let tracker_t = self.net_toggle(
            "set-net-tracker",
            s.tracker_enabled,
            L("Embedded tracker", "Встроенный трекер"),
            L(
                "A tracker on this computer for your own torrents: put http://your-address:port/announce in them. It never answers on Air's adapter.",
                "Трекер на этом компьютере для ваших раздач: укажите в них http://ваш-адрес:порт/announce. На адаптере Эфира он не отвечает.",
            ),
            p,
            window,
            cx,
            |s| s.tracker_enabled = !s.tracker_enabled,
        );
        let tracker_hint = match (&st.tracker_error, st.tracker_listening) {
            (Some(e), _) if s.tracker_enabled => {
                tr(format!("Not listening: {e}."), format!("Не слушает: {e}."))
            }
            (_, Some(port)) => {
                let (t, n) = (st.tracker_torrents as u64, st.tracker_peers as u64);
                let tw = plural(t, ["torrent", "torrents"], ["раздача", "раздачи", "раздач"]);
                let pw = plural(n, ["peer", "peers"], ["пир", "пира", "пиров"]);
                tr(
                    format!("Listening on port {port}: {t} {tw}, {n} {pw}."),
                    format!("Слушает порт {port}: {t} {tw}, {n} {pw}."),
                )
            }
            _ => L(
                "Not listening while the tracker is off.",
                "Пока трекер выключен, порт не слушается.",
            )
            .to_owned(),
        };
        let port_row = self.net_row(
            NetBox::TrackerPort,
            L("Tracker port", "Порт трекера"),
            tracker_hint,
            "9000",
            96.,
            s,
            p,
            window,
            cx,
        );
        let forward_t = self.net_toggle(
            "set-net-trfwd",
            s.tracker_port_forwarding,
            L(
                "Forward the tracker's port on the router",
                "Пробрасывать порт трекера на роутере",
            ),
            L(
                "Through UPnP / NAT-PMP, while it is on for Intake.",
                "Через UPnP / NAT-PMP, пока он включён у Приёмной.",
            ),
            p,
            window,
            cx,
            |s| s.tracker_port_forwarding = !s.tracker_port_forwarding,
        );

        // ---- Announcing to trackers
        let tier_t = self.net_toggle(
            "set-net-alltier",
            s.announce_all_in_tier,
            L(
                "Announce to every tracker of a tier",
                "Анонсировать всем трекерам уровня",
            ),
            L(
                "Off: only to the first one that answers, the next when it stops answering.",
                "Если выключить — только первому ответившему, следующему — когда тот перестанет отвечать.",
            ),
            p,
            window,
            cx,
            |s| s.announce_all_in_tier = !s.announce_all_in_tier,
        );
        let tiers_t = self.net_toggle(
            "set-net-alltiers",
            s.announce_all_tiers,
            L("Announce to every tier", "Анонсировать всем уровням"),
            L(
                "Off: only to the first tier that has a working tracker.",
                "Если выключить — только первому уровню, где есть рабочий трекер.",
            ),
            p,
            window,
            cx,
            |s| s.announce_all_tiers = !s.announce_all_tiers,
        );
        let ip_row = self.net_row(
            NetBox::AnnounceIp,
            L("IP address reported to trackers", "IP-адрес для трекеров"),
            L(
                "Empty: trackers see the address you connect from. Not sent in anonymous mode.",
                "Пусто — трекер видит адрес, с которого вы подключились. В анонимном режиме не отправляется.",
            )
            .to_owned(),
            L("automatic", "автоматически"),
            180.,
            s,
            p,
            window,
            cx,
        );
        let aport_row = self.net_row(
            NetBox::AnnouncePort,
            L("Port reported to trackers", "Порт для трекеров"),
            L(
                "0: the port Intake listens on. Set another when the router forwards a different outside port.",
                "0 — порт, который слушает Приёмная. Другой — если роутер пробрасывает иной внешний порт.",
            )
            .to_owned(),
            "0",
            96.,
            s,
            p,
            window,
            cx,
        );
        let http_row = self.net_row(
            NetBox::MaxHttp,
            L("HTTP announces at once", "HTTP-анонсов одновременно"),
            L(
                "From 1 to 1000; the others wait their turn.",
                "От 1 до 1000, остальные ждут своей очереди.",
            )
            .to_owned(),
            "50",
            96.,
            s,
            p,
            window,
            cx,
        );
        let stop_row = self.net_row(
            NetBox::StopTimeout,
            L(
                "Time to say “stopped”, seconds",
                "Время на анонс «остановлено», секунд",
            ),
            L(
                "How long a stopped download may take to tell its trackers it left. 0: it doesn't tell them.",
                "Сколько остановленная загрузка может сообщать трекерам, что ушла. 0 — не сообщать.",
            )
            .to_owned(),
            "5",
            96.,
            s,
            p,
            window,
            cx,
        );
        let change_t = self.net_toggle(
            "set-net-reann",
            s.reannounce_on_address_change,
            L(
                "Announce again when the IP or port changes",
                "Повторять анонс при смене IP или порта",
            ),
            L(
                "Every running download tells its trackers the new address at once.",
                "Каждая запущенная загрузка сразу сообщит трекерам новый адрес.",
            ),
            p,
            window,
            cx,
            |s| s.reannounce_on_address_change = !s.reannounce_on_address_change,
        );
        let tls_t = self.net_toggle(
            "set-net-tls",
            s.validate_https_trackers,
            L(
                "Check HTTPS tracker certificates",
                "Проверять сертификаты HTTPS-трекеров",
            ),
            L(
                "Off accepts a tracker with a self-signed or expired certificate.",
                "Если выключить, подойдёт трекер с самоподписанным или просроченным сертификатом.",
            ),
            p,
            window,
            cx,
            |s| s.validate_https_trackers = !s.validate_https_trackers,
        );

        div()
            .flex()
            .flex_col()
            .child(ui::sub(
                L("Intake · trackers for new downloads", "Приёмная · трекеры для новых загрузок"),
                true,
                p,
            ))
            .child(list_t)
            .child(
                div()
                    .mb(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(list_box)
                    .child(list_line),
            )
            .child(url_t)
            .child(url_row)
            .child(ui::sub(
                L("Intake · embedded tracker", "Приёмная · встроенный трекер"),
                false,
                p,
            ))
            .child(tracker_t)
            .child(port_row)
            .child(forward_t)
            .child(ui::sub(
                L("Intake · announcing to trackers", "Приёмная · анонсы трекерам"),
                false,
                p,
            ))
            .child(tier_t)
            .child(tiers_t)
            .child(ip_row)
            .child(aport_row)
            .child(http_row)
            .child(stop_row)
            .child(change_t)
            .child(tls_t)
            .child(ui::cs(
                L(
                    "Only for Intake. Changing these restarts the download session; downloads go on where they were. Air announces only through its adapter, as before.",
                    "Только для Приёмной. При изменении сессия загрузок перезапустится, загрузки продолжатся с того же места. Эфир по-прежнему анонсирует только через адаптер.",
                ),
                false,
                p,
            ))
    }

    /// Privacy page: anonymous mode for Intake.
    pub(super) fn anon_block(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let on = self.net.view.as_ref().is_some_and(|v| v.settings.anonymous);
        div()
            .flex()
            .flex_col()
            .child(ui::sub(
                L("Anonymous mode · Intake only", "Анонимный режим · только Приёмная"),
                false,
                p,
            ))
            .child(self.net_toggle(
                "set-net-anon",
                on,
                L("Anonymous mode", "Анонимный режим"),
                L(
                    "Trackers and peers aren't told the client's name or version, the peer id has no client prefix, LSD is off and no IP address is reported. Some private trackers refuse unknown clients. The download session restarts.",
                    "Трекеры и пиры не узнают название и версию клиента, в идентификаторе пира нет его префикса, LSD выключен, IP-адрес трекерам не сообщается. Некоторые закрытые трекеры не пускают неизвестные клиенты. Сессия загрузок перезапустится.",
                ),
                p,
                window,
                cx,
                |s| s.anonymous = !s.anonymous,
            ))
    }

    /// Privacy page, under the banned peers: a box to ban an address, a CIDR block or a range.
    pub(super) fn ban_box(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = self.net_box(
            NetBox::Ban,
            String::new(),
            L(
                "1.2.3.4, 10.0.0.0/8 or 1.2.3.4-1.2.3.200",
                "1.2.3.4, 10.0.0.0/8 или 1.2.3.4-1.2.3.200",
            ),
            window,
            cx,
        );
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.net.errors.get(&NetBox::Ban).cloned();
        let line = match &error {
            Some(e) => ui::block_small(e.clone(), p.red),
            None => ui::block_small(
                L(
                    "An address, a CIDR block or a range from–to, IPv4 or IPv6; /32 and /128 are one address. Each refused peer goes to the log.",
                    "Адрес, блок CIDR или диапазон «от–до», IPv4 или IPv6; /32 и /128 — один адрес. Каждый отклонённый пир попадает в журнал.",
                ),
                p.text_3,
            ),
        };
        let ban = btn(
            "set-net-ban",
            Btn::Ghost,
            Size::Sm,
            None,
            L("Ban", "Заблокировать"),
            false,
            p,
        )
        .on_click(cx.listener(|this, _, window, cx| this.ban_typed(window, cx)));
        ui::block(p)
            .child(ui::title(
                L(
                    "Ban an address or a range",
                    "Заблокировать адрес или диапазон",
                ),
                p,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(ui::input_box(
                        &state,
                        focused,
                        error.is_some(),
                        true,
                        None,
                        32.,
                        p,
                    ))
                    .child(ban),
            )
            .child(line)
    }

    /// "Ban": the typed rule goes to the engine; the box empties when it took it.
    fn ban_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let t = self.net_text(NetBox::Ban, cx);
        let rule = match BanRule::parse(&t) {
            Ok(rule) => rule,
            Err(_) => {
                self.net.errors.insert(
                    NetBox::Ban,
                    L(
                        "Enter an IP address, a CIDR block like 10.0.0.0/8 or a range like 1.2.3.4-1.2.3.200",
                        "Нужен IP-адрес, блок CIDR вроде 10.0.0.0/8 или диапазон вроде 1.2.3.4-1.2.3.200",
                    )
                    .to_owned(),
                );
                cx.notify();
                return;
            }
        };
        self.net.errors.remove(&NetBox::Ban);
        let text = rule.to_text();
        let what = tr(
            format!("Couldn't ban {text}"),
            format!("Не удалось заблокировать {text}"),
        );
        self.call(&what, cx, move |b| b.ban_peer(&text));
        if let Some(state) = self.net.boxes.get(&NetBox::Ban) {
            state.update(cx, |s, cx| s.set_value("", window, cx));
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_check_what_is_typed() {
        let mut s = NetExtras::default();
        apply_box(NetBox::TrackerPort, " 9001 ", &mut s).unwrap();
        assert_eq!(s.tracker_port, 9001);
        assert!(apply_box(NetBox::TrackerPort, "0", &mut s).is_err());
        assert!(apply_box(NetBox::MaxHttp, "1001", &mut s).is_err());
        apply_box(NetBox::StopTimeout, "0", &mut s).unwrap();
        assert_eq!(s.stop_tracker_timeout_secs, 0);
        assert!(apply_box(NetBox::AnnounceIp, "1.2.3", &mut s).is_err());
        apply_box(NetBox::AnnounceIp, "", &mut s).unwrap();
        assert!(apply_box(NetBox::Url, "ftp://x/list", &mut s).is_err());
        apply_box(NetBox::Url, "https://x/list.txt", &mut s).unwrap();
        assert_eq!(bad_lines("udp://a:1/x\n\n# c\nnope\nhttp://b/"), vec![4]);
    }
}
