//! Settings → Access → Web UI: the qBittorrent-compatible Web UI and WebAPI (qBittorrent 5.3's
//! Options → Web UI). The values come from `Backend::webui` when Access opens and go back with
//! `set_webui`; the password is write-only (kept by the app only as a PBKDF2 hash).

use std::{collections::HashMap, rc::Rc};

use gpui_kit::component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, Hsla, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div, prelude::FluentBuilder as _, px,
};

use super::{SettingsView, Turns, tr, ui};
use crate::{
    api::{DynDnsService, WebUiSettings, WebUiView},
    i18n::L,
    theme::{self, Palette, glyph},
    views::dialogs::{Btn, OnPick, Size, btn, input_frame, select},
};

/// The one-line boxes of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum WebBox {
    Port,
    Cert,
    Key,
    User,
    Pass,
    Whitelist,
    MaxFail,
    BanSecs,
    Timeout,
    Sessions,
    Domains,
    Proxies,
    AltPath,
    DynDomain,
    DynUser,
    DynPass,
}

#[derive(Default)]
pub(super) struct WebPage {
    view: Option<WebUiView>,
    gen_: u64,
    boxes: HashMap<WebBox, Entity<InputState>>,
    synced: HashMap<WebBox, String>,
    errors: HashMap<WebBox, String>,
    headers: Option<Entity<TextareaState>>,
    headers_synced: Option<String>,
    headers_error: Option<String>,
    subs: Vec<Subscription>,
    /// The placeholder each box shows, in its language (the password's changes once one is
    /// set).
    placeholders: HashMap<WebBox, (crate::i18n::Lang, String)>,
    /// The settings to save and a new password with them.
    pub(super) turns: Turns<(WebUiSettings, Option<String>)>,
    /// A switch that was not flipped (its id) and what it needs first.
    refused: Option<(&'static str, String)>,
    /// The settings couldn't be read (else «Loading…» would stay for good).
    failed: bool,
}

/// What the Web UI would refuse in `s` because a switch needs a field below it, in the
/// reader's words (the service says it in English, as an error).
fn web_precheck(s: &WebUiSettings) -> Option<String> {
    if !s.enabled {
        return None;
    }
    if s.https && (s.cert_path.trim().is_empty() || s.key_path.trim().is_empty()) {
        return Some(
            L(
                "Fill in the certificate and the key below first.",
                "Сначала укажите сертификат и ключ ниже.",
            )
            .to_owned(),
        );
    }
    if s.alt_webui_enabled {
        let dir = s.alt_webui_path.trim();
        if dir.is_empty() {
            return Some(
                L(
                    "Fill in the folder below first.",
                    "Сначала укажите папку ниже.",
                )
                .to_owned(),
            );
        }
        if !std::path::Path::new(dir).is_dir() {
            return Some(tr(
                format!("Folder not found: {dir}"),
                format!("Папка не найдена: {dir}"),
            ));
        }
    }
    None
}

impl WebPage {
    /// The section opens again: the boxes show the saved values again, without errors.
    pub(super) fn forget(&mut self) {
        self.synced.clear();
        self.errors.clear();
        self.headers_synced = None;
        self.headers_error = None;
        self.refused = None;
    }
}

fn box_value(b: WebBox, s: &WebUiSettings) -> String {
    match b {
        WebBox::Port => s.port.to_string(),
        WebBox::Cert => s.cert_path.clone(),
        WebBox::Key => s.key_path.clone(),
        WebBox::User => s.username.clone(),
        WebBox::Pass => String::new(),
        WebBox::Whitelist => s.bypass_whitelist.clone(),
        WebBox::MaxFail => s.max_auth_fail.to_string(),
        WebBox::BanSecs => s.ban_secs.to_string(),
        WebBox::Timeout => s.session_timeout_secs.to_string(),
        WebBox::Sessions => s.max_sessions.to_string(),
        WebBox::Domains => s.domains.clone(),
        WebBox::Proxies => s.trusted_proxies.clone(),
        WebBox::AltPath => s.alt_webui_path.clone(),
        WebBox::DynDomain => s.dyndns_domain.clone(),
        WebBox::DynUser => s.dyndns_username.clone(),
        WebBox::DynPass => String::new(),
    }
}

fn number(t: &str, lo: u32, hi: u32) -> Result<u32, String> {
    match t.trim().parse::<u32>() {
        Ok(n) if (lo..=hi).contains(&n) => Ok(n),
        _ => Err(tr(
            format!("A whole number from {lo} to {hi}"),
            format!("Нужно целое число от {lo} до {hi}"),
        )),
    }
}

fn subnets_ok(t: &str) -> Result<(), String> {
    let probe = WebUiSettings {
        bypass_whitelist_enabled: true,
        bypass_whitelist: t.to_owned(),
        ..WebUiSettings::default()
    };
    probe.validate().map_err(|_| {
        L(
            "Addresses or subnets such as 192.168.1.0/24, separated by commas",
            "Адреса или подсети вроде 192.168.1.0/24 через запятую",
        )
        .to_owned()
    })
}

fn apply_box(b: WebBox, t: &str, s: &mut WebUiSettings) -> Result<(), String> {
    let t = t.trim();
    match b {
        WebBox::Port => s.port = number(t, 1024, 65535)? as u16,
        WebBox::Cert => s.cert_path = t.to_owned(),
        WebBox::Key => s.key_path = t.to_owned(),
        WebBox::User => {
            if t.chars().count() < 3 {
                return Err(L(
                    "At least 3 characters",
                    "Не короче 3 символов",
                )
                .to_owned());
            }
            s.username = t.to_owned();
        }
        WebBox::Pass => {
            if !t.is_empty() && t.chars().count() < 6 {
                return Err(L("At least 6 characters", "Не короче 6 символов").to_owned());
            }
        }
        WebBox::Whitelist => {
            subnets_ok(t)?;
            s.bypass_whitelist = t.to_owned();
        }
        WebBox::MaxFail => s.max_auth_fail = number(t, 0, 1000)?,
        WebBox::BanSecs => s.ban_secs = number(t, 1, 30 * 24 * 3600)?,
        WebBox::Timeout => s.session_timeout_secs = number(t, 0, 30 * 24 * 3600)?,
        WebBox::Sessions => s.max_sessions = number(t, 0, 10_000)?,
        WebBox::Domains => s.domains = t.to_owned(),
        WebBox::Proxies => {
            subnets_ok(t)?;
            s.trusted_proxies = t.to_owned();
        }
        WebBox::AltPath => s.alt_webui_path = t.to_owned(),
        WebBox::DynDomain => s.dyndns_domain = t.to_owned(),
        WebBox::DynUser => s.dyndns_username = t.to_owned(),
        WebBox::DynPass => s.dyndns_password = t.to_owned(),
    }
    Ok(())
}

impl SettingsView {
    /// Reads the Web UI's settings (when Access opens, and after a change).
    pub(super) fn load_webui(&mut self, cx: &mut Context<Self>) {
        self.web.gen_ += 1;
        let gen_ = self.web.gen_;
        let call = self.model.read(cx).backend().webui();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| {
                if this.web.gen_ == gen_ {
                    match got {
                        Ok(v) => {
                            this.web.view = Some(v);
                            this.web.failed = false;
                        }
                        Err(_) => this.web.failed = this.web.view.is_none(),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn save_web(
        &mut self,
        cx: &mut Context<Self>,
        password: Option<String>,
        edit: impl FnOnce(&mut WebUiSettings),
    ) {
        let Some(view) = &self.web.view else { return };
        let mut next = view.settings.clone();
        edit(&mut next);
        if next == view.settings && password.is_none() {
            return;
        }
        if let Some(v) = self.web.view.as_mut() {
            v.settings = next.clone();
        }
        // Saves go one after another (the password is hashed first, which takes a moment: a
        // switch flipped meanwhile must not be overwritten by the older settings), and a
        // reading on its way would show the old value.
        self.web.gen_ += 1;
        let merge = |(_, old_pw): (WebUiSettings, Option<String>),
                     (new, new_pw): (WebUiSettings, Option<String>)| {
            (new, new_pw.or(old_pw))
        };
        if let Some(job) = self.web.turns.ask((next, password), merge) {
            self.send_web(job, cx);
        }
        cx.notify();
    }

    fn send_web(&mut self, (next, password): (WebUiSettings, Option<String>), cx: &mut Context<Self>) {
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_webui(next, password);
            m.act(
                L(
                    "Couldn't save the Web UI settings",
                    "Не удалось сохранить настройки веб-интерфейса",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            task.await;
            let _ = this.update(cx, |this, cx| match this.web.turns.done() {
                Some(job) => this.send_web(job, cx),
                None => this.load_webui(cx),
            });
        })
        .detach();
    }

    fn web_box(
        &mut self,
        b: WebBox,
        value: String,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if !self.web.boxes.contains_key(&b) {
            let masked = matches!(b, WebBox::Pass | WebBox::DynPass);
            let state = cx.new(|cx| InputState::new(window, cx).masked(masked));
            self.web.subs.push(cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &InputEvent, window, cx| match ev {
                    InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        this.commit_web(b, window, cx)
                    }
                    InputEvent::Change => {
                        if this.web.errors.contains_key(&b) {
                            let t = this.web_text(b, cx);
                            if apply_box(b, &t, &mut WebUiSettings::default()).is_ok() {
                                this.web.errors.remove(&b);
                            }
                        }
                        cx.notify();
                    }
                    InputEvent::Focus => {}
                },
            ));
            self.web.boxes.insert(b, state);
        }
        let state = self.web.boxes[&b].clone();
        // The placeholder of the current language, and of the password's state.
        let want = (crate::i18n::lang(), placeholder.to_owned());
        if self.web.placeholders.get(&b) != Some(&want) {
            state.update(cx, |s, cx| s.set_placeholder(want.1.clone(), window, cx));
            self.web.placeholders.insert(b, want);
        }
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        if !focused && b != WebBox::Pass && b != WebBox::DynPass && self.web.synced.get(&b) != Some(&value) {
            state.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
            self.web.synced.insert(b, value);
            self.web.errors.remove(&b);
        }
        state
    }

    fn web_text(&self, b: WebBox, cx: &Context<Self>) -> String {
        self.web
            .boxes
            .get(&b)
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn commit_web(&mut self, b: WebBox, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = &self.web.view else { return };
        let t = self.web_text(b, cx);
        let mut next = view.settings.clone();
        match apply_box(b, &t, &mut next) {
            Err(e) => {
                self.web.errors.insert(b, e);
                cx.notify();
            }
            Ok(()) if b == WebBox::Pass => {
                // Spaces alone are no password (the check above trims them too).
                if t.trim().is_empty() {
                    return;
                }
                if let Some(state) = self.web.boxes.get(&WebBox::Pass) {
                    state.update(cx, |s, cx| s.set_value("", window, cx));
                }
                self.save_web(cx, Some(t), |_| {});
            }
            Ok(()) if b == WebBox::DynPass => {
                // write-only, like the sign-in password: an empty box keeps the saved one
                if t.is_empty() {
                    return;
                }
                if let Some(state) = self.web.boxes.get(&WebBox::DynPass) {
                    state.update(cx, |s, cx| s.set_value("", window, cx));
                }
                self.web.errors.remove(&b);
                self.save_web(cx, None, move |s| *s = next);
            }
            Ok(()) => {
                self.web.errors.remove(&b);
                // What a refused switch asked for may be here now.
                if matches!(b, WebBox::Cert | WebBox::Key | WebBox::AltPath) {
                    self.web.refused = None;
                }
                self.save_web(cx, None, move |s| *s = next);
            }
        }
    }

    fn web_headers(
        &mut self,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if self.web.headers.is_none() {
            let state = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .rows(3)
                    .placeholder("X-Example: 1")
            });
            self.web.subs.push(cx.subscribe_in(
                &state,
                window,
                |this, _, ev: &InputEvent, _, cx| match ev {
                    InputEvent::Blur => this.commit_web_headers(cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            ));
            self.web.headers = Some(state);
        }
        let Some(state) = self.web.headers.clone() else {
            unreachable!("the box was just made")
        };
        let focused = state.read(cx).focus_handle(cx).contains_focused(window, cx);
        if !focused && self.web.headers_synced.as_deref() != Some(value) {
            state.update(cx, |s, cx| s.set_value(value.to_owned(), window, cx));
            self.web.headers_synced = Some(value.to_owned());
            self.web.headers_error = None;
        }
        state
    }

    fn commit_web_headers(&mut self, cx: &mut Context<Self>) {
        let t = self
            .web
            .headers
            .as_ref()
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default();
        let probe = WebUiSettings {
            custom_headers_enabled: true,
            custom_headers: t.clone(),
            ..WebUiSettings::default()
        };
        if probe.validate().is_err() {
            self.web.headers_error = Some(
                L(
                    "One header a line, such as X-Name: value",
                    "По заголовку в строке, например X-Name: значение",
                )
                .to_owned(),
            );
            cx.notify();
            return;
        }
        self.web.headers_error = None;
        let text = t.trim_end().to_owned();
        self.save_web(cx, None, move |s| s.custom_headers = text);
    }

    #[allow(clippy::too_many_arguments)]
    fn web_toggle(
        &mut self,
        id: &'static str,
        on: bool,
        title: &str,
        hint: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
        flip: fn(&mut WebUiSettings),
    ) -> Div {
        // A switch the Web UI would refuse (HTTPS without its files, another web UI without its
        // folder) stays as it is and says what is missing, instead of flipping back with an
        // English toast.
        let refused = self
            .web
            .refused
            .as_ref()
            .filter(|(at, _)| *at == id)
            .map(|(_, e)| e.clone());
        let red = p.red;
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
            .when(refused.is_some(), |d| d.border_color(red))
            .on_click(cx.listener(move |this, _, _, cx| {
                let Some(view) = &this.web.view else { return };
                let mut next = view.settings.clone();
                flip(&mut next);
                match web_precheck(&next) {
                    Some(e) => this.web.refused = Some((id, e)),
                    None => {
                        this.web.refused = None;
                        this.save_web(cx, None, flip);
                    }
                }
                cx.notify();
            })),
            p,
        )
        .when_some(refused, |d, e| {
            d.child(ui::block_small(e, red).mt(px(6.)).px(px(16.)))
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn web_row(
        &mut self,
        b: WebBox,
        title: &str,
        hint: String,
        placeholder: &str,
        width: f32,
        s: &WebUiSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = self.web_box(b, box_value(b, s), placeholder, window, cx);
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.web.errors.get(&b).cloned();
        // A row without a description has its title alone, centred like the field.
        let line: Option<(SharedString, Hsla)> = match &error {
            Some(e) => Some((e.clone().into(), p.red)),
            None if hint.is_empty() => None,
            None => Some((hint.into(), p.text_3)),
        };
        ui::row(p)
            .child(ui::label(title.to_owned(), line, p))
            .child(ui::input_box(
                &state,
                focused,
                error.is_some(),
                // Plain text as in every other settings field (the API's port above).
                false,
                Some(width),
                32.,
                p,
            ))
    }

    /// Access → Web UI.
    pub(super) fn webui_blocks(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(view) = self.web.view.clone() else {
            let head = ui::sub(L("Web UI (qBittorrent)", "Веб-интерфейс (qBittorrent)"), false, p);
            if self.web.failed {
                return div().child(head).child(self.read_failed(
                    "set-web-retry",
                    L(
                        "Couldn't read the Web UI settings.",
                        "Не удалось прочитать настройки веб-интерфейса.",
                    ),
                    p,
                    cx,
                    |this, cx| this.load_webui(cx),
                ));
            }
            return div()
                .child(head)
                .child(ui::cs(L("Loading…", "Загрузка…"), false, p));
        };
        let s = &view.settings;
        let st = &view.status;

        // ---- what it is doing
        let (state_text, state_color) = if !s.enabled {
            (
                L(
                    "Off. qBittorrent clients (VueTorrent, Sonarr, Radarr, phone apps) connect here when it is on.",
                    "Выключен. Когда включён, сюда подключаются клиенты qBittorrent: VueTorrent, Sonarr, Radarr, приложения для телефона.",
                )
                .to_owned(),
                p.text_3,
            )
        } else if let Some(e) = &st.error {
            (
                tr(format!("Not running: {e}"), format!("Не работает: {e}")),
                p.red,
            )
        } else if st.listening.is_empty() {
            (L("Starting…", "Запускается…").to_owned(), p.text_3)
        } else {
            let list = st
                .listening
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            (
                tr(
                    format!("Listening on {list}. Address: {}", view.url),
                    format!("Слушает {list}. Адрес: {}", view.url),
                ),
                p.text_3,
            )
        };
        let enable = self.web_toggle(
            "set-web-on",
            s.enabled,
            L(
                "Web UI and qBittorrent WebAPI",
                "Веб-интерфейс и WebAPI qBittorrent",
            ),
            L(
                "Control BoltTorrent from a browser or another program, as qBittorrent's Web UI. Downloads it adds go to Intake; your Air releases are listed, and Air's rules still apply.",
                "Управление BoltTorrent из браузера или другой программы, как через веб-интерфейс qBittorrent. Добавленное через него идёт в Приёмную; раздачи Эфира видны, и правила Эфира действуют.",
            ),
            p,
            window,
            cx,
            |s| s.enabled = !s.enabled,
        );
        let url = view.url.clone();
        // Nothing answers at the address while it is off or not listening yet.
        let can_open = s.enabled && !st.listening.is_empty();
        let mut open = btn(
            "set-web-open",
            Btn::Ghost,
            Size::Sm,
            Some(glyph::GLOBE),
            L("Open Web UI", "Открыть веб-интерфейс"),
            !can_open,
            p,
        );
        if can_open {
            open = open.on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)));
        }
        let status_row = ui::row(p)
            .child(ui::label(
                L("Status", "Состояние"),
                Some((state_text.into(), state_color)),
                p,
            ))
            .child(open);

        // ---- warnings
        let air_pick = view
            .addresses
            .iter()
            .any(|a| a.air && a.address == s.address);
        let mut warnings: Vec<String> = Vec::new();
        if view.plain_on_network {
            warnings.push(
                L(
                    "It listens on the network without HTTPS: the password and the session cookie travel in plain text. Turn on HTTPS, or choose 127.0.0.1 to keep it on this computer.",
                    "Он слушает сеть без HTTPS: пароль и cookie сеанса передаются открытым текстом. Включите HTTPS или выберите 127.0.0.1, чтобы он был доступен только с этого компьютера.",
                )
                .to_owned(),
            );
        }
        if air_pick {
            warnings.push(
                L(
                    "This is Air's adapter: the Web UI would answer through the VPN. Air's guarantee covers torrent traffic only; choose another address unless you really want this.",
                    "Это адаптер Эфира: веб-интерфейс будет отвечать через VPN. Гарантия Эфира касается только торрент-трафика; выберите другой адрес, если это не нужно специально.",
                )
                .to_owned(),
            );
        }
        if s.enabled && (s.bypass_local_auth || s.bypass_whitelist_enabled) {
            warnings.push(
                L(
                    "Sign-in is skipped for some clients: every program there gets full control without a password. The skip works only when the address is an IP, localhost or a server domain written out in full (not a * pattern), so a web page cannot use it by pointing its own name at this computer.",
                    "Для части клиентов вход не нужен: любая программа оттуда получает полный доступ без пароля. Обход действует, только если адрес — IP, localhost или домен сервера, записанный полностью (не шаблон с *), поэтому чужая веб-страница не сможет им воспользоваться, направив своё имя на этот компьютер.",
                )
                .to_owned(),
            );
        }
        if s.enabled && !view.has_password && !s.bypass_local_auth && !s.bypass_whitelist_enabled
        {
            warnings.push(
                L(
                    "No password yet: nobody can sign in until you set one below.",
                    "Пароль не задан: войти никто не сможет, пока вы не зададите его ниже.",
                )
                .to_owned(),
            );
        }
        let mut warn_box = div().flex().flex_col();
        for w in warnings {
            warn_box = warn_box.child(
                div()
                    .px(px(14.))
                    .py(px(10.))
                    .mb(px(8.))
                    .rounded(theme::r(10.))
                    .bg(p.amber.opacity(if p.dark { 0.12 } else { 0.10 }))
                    .border_1()
                    .border_color(p.amber.opacity(0.28))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(div().pt(px(2.)).child(theme::svg_icon(
                        "triangle-alert",
                        14.,
                        p.amber,
                    )))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(theme::fs(12.5))
                            .line_height(theme::fs(17.))
                            .text_color(if p.dark { p.amber } else { p.text })
                            .child(w),
                    ),
            );
        }

        // ---- address
        let mut choices: Vec<String> = view
            .addresses
            .iter()
            .map(|a| {
                if a.address == "*" {
                    L("All addresses except Air's", "Все адреса, кроме Эфира").to_owned()
                } else if a.air {
                    tr(
                        format!("{} · {} · Air", a.address, a.adapter),
                        format!("{} · {} · Эфир", a.address, a.adapter),
                    )
                } else if a.adapter.is_empty() {
                    a.address.clone()
                } else {
                    format!("{} · {}", a.address, a.adapter)
                }
            })
            .collect();
        let mut values: Vec<String> = view.addresses.iter().map(|a| a.address.clone()).collect();
        if !values.contains(&s.address) {
            values.push(s.address.clone());
            choices.push(s.address.clone());
        }
        let chosen = values.iter().position(|v| *v == s.address).unwrap_or(0);
        let pick: OnPick<Self> = Rc::new(move |this: &mut Self, i, _, cx| {
            let Some(v) = values.get(i).cloned() else {
                return;
            };
            this.save_web(cx, None, move |s| s.address = v);
        });
        let open_menu = self.menus.open == Some("set-web-addr");
        let address = select(
            "set-web-addr",
            &choices,
            chosen,
            30.,
            p,
            window,
            cx,
            |this: &mut Self| &mut this.menus,
            pick,
            open_menu,
        );
        let address_row = ui::row(p)
            .child(ui::label(
                L("Listen on", "Адрес"),
                Some((
                    L(
                        "Air's adapter is left out of “all addresses”. 127.0.0.1: this computer only.",
                        "Адаптер Эфира в «все адреса» не входит. 127.0.0.1 — только этот компьютер.",
                    )
                    .into(),
                    p.text_3,
                )),
                p,
            ))
            .child(address);
        let port = self.web_row(
            WebBox::Port,
            L("Port", "Порт"),
            L("8080 in qBittorrent.", "В qBittorrent — 8080.").to_owned(),
            "8080",
            96.,
            s,
            p,
            window,
            cx,
        );
        let upnp = self.web_toggle(
            "set-web-upnp",
            s.upnp,
            L(
                "Forward the port on the router",
                "Пробрасывать порт на роутере",
            ),
            L(
                "UPnP / NAT-PMP, while port forwarding is on for Intake (Settings → Network). Never through Air's adapter.",
                "UPnP / NAT-PMP, пока проброс портов включён у Приёмной (Настройки → Сеть). Никогда через адаптер Эфира.",
            ),
            p,
            window,
            cx,
            |s| s.upnp = !s.upnp,
        );

        // ---- HTTPS
        let https = self.web_toggle(
            "set-web-https",
            s.https,
            L("Use HTTPS", "Использовать HTTPS"),
            L(
                "A certificate and its key in PEM files (for example from Let's Encrypt).",
                "Сертификат и ключ в файлах PEM (например, от Let's Encrypt).",
            ),
            p,
            window,
            cx,
            |s| s.https = !s.https,
        );
        let cert = self.web_row(
            WebBox::Cert,
            L("Certificate", "Сертификат"),
            L("Path to the .pem or .crt file.", "Путь к файлу .pem или .crt.").to_owned(),
            "C:\\certs\\fullchain.pem",
            300.,
            s,
            p,
            window,
            cx,
        );
        let key = self.web_row(
            WebBox::Key,
            L("Key", "Ключ"),
            L("Path to the private key file.", "Путь к файлу закрытого ключа.").to_owned(),
            "C:\\certs\\privkey.pem",
            300.,
            s,
            p,
            window,
            cx,
        );

        // ---- sign-in
        let user = self.web_row(
            WebBox::User,
            L("User name", "Имя пользователя"),
            String::new(),
            "admin",
            180.,
            s,
            p,
            window,
            cx,
        );
        let pass = self.web_row(
            WebBox::Pass,
            L("Password", "Пароль"),
            if view.has_password {
                L(
                    "Set. Type a new one to change it; only its hash is kept.",
                    "Задан. Введите новый, чтобы сменить; хранится только его хеш.",
                )
                .to_owned()
            } else {
                L(
                    "At least 6 characters; only its hash is kept.",
                    "Не короче 6 символов; хранится только его хеш.",
                )
                .to_owned()
            },
            if view.has_password { "••••••" } else { "" },
            180.,
            s,
            p,
            window,
            cx,
        );
        let local = self.web_toggle(
            "set-web-local",
            s.bypass_local_auth,
            L(
                "No sign-in for this computer",
                "Без входа с этого компьютера",
            ),
            L(
                "Requests from 127.0.0.1 skip the password. Any program on this computer gets full control.",
                "Запросы с 127.0.0.1 обходятся без пароля. Полный доступ получит любая программа на этом компьютере.",
            ),
            p,
            window,
            cx,
            |s| s.bypass_local_auth = !s.bypass_local_auth,
        );
        let wl = self.web_toggle(
            "set-web-wl",
            s.bypass_whitelist_enabled,
            L(
                "No sign-in for these subnets",
                "Без входа из этих подсетей",
            ),
            L(
                "For example your home network. Behind a reverse proxy, only its trusted list decides who the client is.",
                "Например, домашняя сеть. За обратным прокси клиента определяет только список доверенных прокси.",
            ),
            p,
            window,
            cx,
            |s| s.bypass_whitelist_enabled = !s.bypass_whitelist_enabled,
        );
        let wl_row = self.web_row(
            WebBox::Whitelist,
            L("Subnets", "Подсети"),
            L(
                "Separated by commas.",
                "Через запятую.",
            )
            .to_owned(),
            "192.168.1.0/24",
            240.,
            s,
            p,
            window,
            cx,
        );
        let fails = self.web_row(
            WebBox::MaxFail,
            L(
                "Ban after failed sign-ins",
                "Блокировать после неудачных входов",
            ),
            L("0: never.", "0 — никогда.").to_owned(),
            "5",
            96.,
            s,
            p,
            window,
            cx,
        );
        let ban = self.web_row(
            WebBox::BanSecs,
            L("Ban for, seconds", "Блокировать на, секунд"),
            String::new(),
            "3600",
            96.,
            s,
            p,
            window,
            cx,
        );
        let timeout = self.web_row(
            WebBox::Timeout,
            L("Session timeout, seconds", "Время сеанса, секунд"),
            L(
                "An idle session ends after this. 0: never.",
                "Неактивный сеанс завершится через это время. 0 — никогда.",
            )
            .to_owned(),
            "3600",
            96.,
            s,
            p,
            window,
            cx,
        );
        let sessions = self.web_row(
            WebBox::Sessions,
            L("Sessions at most", "Сеансов не больше"),
            L(
                "The least recently used one ends first. 0: no limit.",
                "Первым завершается давно не использованный. 0 — без предела.",
            )
            .to_owned(),
            "15",
            96.,
            s,
            p,
            window,
            cx,
        );

        // ---- security
        let click = self.web_toggle(
            "set-web-click",
            s.clickjacking,
            L("Clickjacking protection", "Защита от кликджекинга"),
            L(
                "Other sites can't show the Web UI in a frame.",
                "Другие сайты не смогут показать веб-интерфейс во фрейме.",
            ),
            p,
            window,
            cx,
            |s| s.clickjacking = !s.clickjacking,
        );
        let csrf = self.web_toggle(
            "set-web-csrf",
            s.csrf,
            L(
                "Cross-site request protection (CSRF)",
                "Защита от межсайтовых запросов (CSRF)",
            ),
            L(
                "A page on another site can't send commands through your browser.",
                "Страница другого сайта не сможет отправлять команды через ваш браузер.",
            ),
            p,
            window,
            cx,
            |s| s.csrf = !s.csrf,
        );
        let secure = self.web_toggle(
            "set-web-secure",
            s.secure_cookie,
            L("Secure cookie over HTTPS", "Защищённый cookie при HTTPS"),
            L(
                "The session cookie is never sent over plain HTTP.",
                "Cookie сеанса никогда не уходит по обычному HTTP.",
            ),
            p,
            window,
            cx,
            |s| s.secure_cookie = !s.secure_cookie,
        );
        let host = self.web_toggle(
            "set-web-host",
            s.host_validation,
            L("Check the Host header", "Проверять заголовок Host"),
            L(
                "Only this computer's address and the server domains below are answered.",
                "Ответ идёт только на адрес этого компьютера и на домены ниже.",
            ),
            p,
            window,
            cx,
            |s| s.host_validation = !s.host_validation,
        );
        let domains = self.web_row(
            WebBox::Domains,
            L("Server domains", "Домены сервера"),
            L(
                "Separated by “;”, with * as a wildcard; the whole name must match.",
                "Через «;», * — любые символы; имя должно совпасть целиком.",
            )
            .to_owned(),
            "*",
            240.,
            s,
            p,
            window,
            cx,
        );
        let headers_t = self.web_toggle(
            "set-web-headers",
            s.custom_headers_enabled,
            L("Add HTTP headers", "Добавлять заголовки HTTP"),
            L(
                "Sent with every answer, one Name: value a line.",
                "Отправляются с каждым ответом, по «Имя: значение» в строке.",
            ),
            p,
            window,
            cx,
            |s| s.custom_headers_enabled = !s.custom_headers_enabled,
        );
        let headers_state = self.web_headers(&s.custom_headers, window, cx);
        let headers_focused = headers_state
            .read(cx)
            .focus_handle(cx)
            .contains_focused(window, cx);
        // The press stays in the box, as in `ui::input`: the card would take the focus back.
        let headers_box = gpui_kit::InteractiveElement::on_mouse_down(
            input_frame(headers_focused, self.web.headers_error.is_some(), p),
            gpui_kit::MouseButton::Left,
            |_, _, cx| cx.stop_propagation(),
        )
        .child(
            Textarea::new(&headers_state)
                .appearance(false)
                .bordered(false)
                .font_family(theme::font_mono())
                .text_size(theme::fs(12.))
                .line_height(theme::fs(18.))
                .h(px(3. * 18. + 16.)),
        );
        let proxy = self.web_toggle(
            "set-web-proxy",
            s.reverse_proxy,
            L("Behind a reverse proxy", "За обратным прокси"),
            L(
                "The client's address is taken from X-Forwarded-For, but only from the proxies listed below.",
                "Адрес клиента берётся из X-Forwarded-For, но только от прокси из списка ниже.",
            ),
            p,
            window,
            cx,
            |s| s.reverse_proxy = !s.reverse_proxy,
        );
        let proxies = self.web_row(
            WebBox::Proxies,
            L("Trusted proxies", "Доверенные прокси"),
            L("Addresses or subnets, separated by commas.", "Адреса или подсети через запятую.")
                .to_owned(),
            "10.0.0.5",
            240.,
            s,
            p,
            window,
            cx,
        );
        let alt = self.web_toggle(
            "set-web-alt",
            s.alt_webui_enabled,
            L("Alternative Web UI", "Другой веб-интерфейс"),
            L(
                "A folder with a qBittorrent web UI such as VueTorrent; it is served instead of BoltTorrent's own page.",
                "Папка с веб-интерфейсом для qBittorrent, например VueTorrent; он открывается вместо страницы BoltTorrent.",
            ),
            p,
            window,
            cx,
            |s| s.alt_webui_enabled = !s.alt_webui_enabled,
        );
        let alt_path = self.web_row(
            WebBox::AltPath,
            L("Folder", "Папка"),
            L(
                "The folder that holds public\\ (and private\\).",
                "Папка, в которой лежит public\\ (и private\\).",
            )
            .to_owned(),
            "C:\\vuetorrent",
            300.,
            s,
            p,
            window,
            cx,
        );

        // ---- Dynamic DNS
        let dyn_t = self.web_toggle(
            "set-web-dyn",
            s.dyndns_enabled,
            L("Update a dynamic DNS name", "Обновлять динамическое DNS-имя"),
            L(
                "Every 30 minutes the public address is checked and sent when it changed. Over the regular network, never through Air.",
                "Раз в 30 минут проверяется внешний адрес и отправляется, если сменился. Через обычную сеть, никогда через Эфир.",
            ),
            p,
            window,
            cx,
            |s| s.dyndns_enabled = !s.dyndns_enabled,
        );
        let services = vec!["DynDNS".to_owned(), "No-IP".to_owned()];
        let chosen_service = usize::from(s.dyndns_service == DynDnsService::NoIp);
        let pick_service: OnPick<Self> = Rc::new(|this: &mut Self, i, _, cx| {
            let svc = if i == 1 {
                DynDnsService::NoIp
            } else {
                DynDnsService::DynDns
            };
            this.save_web(cx, None, move |s| s.dyndns_service = svc);
        });
        let dyn_open = self.menus.open == Some("set-web-dynsvc");
        let service = select(
            "set-web-dynsvc",
            &services,
            chosen_service,
            30.,
            p,
            window,
            cx,
            |this: &mut Self| &mut this.menus,
            pick_service,
            dyn_open,
        );
        let dyn_status = if let Some(e) = &st.dyndns_error {
            (
                tr(format!("Last update failed: {e}"), format!("Последнее обновление не удалось: {e}")),
                p.red,
            )
        } else if let Some(ip) = &st.dyndns_ip {
            (
                tr(format!("Points to {ip}."), format!("Указывает на {ip}.")),
                p.text_3,
            )
        } else {
            (
                L(
                    "Updates while the Web UI is on.",
                    "Обновляется, пока веб-интерфейс включён.",
                )
                .to_owned(),
                p.text_3,
            )
        };
        let service_row = ui::row(p)
            .child(ui::label(
                L("Service", "Сервис"),
                Some((dyn_status.0.into(), dyn_status.1)),
                p,
            ))
            .child(service);
        let dyn_domain = self.web_row(
            WebBox::DynDomain,
            L("Domain name", "Доменное имя"),
            String::new(),
            "changeme.dyndns.org",
            240.,
            s,
            p,
            window,
            cx,
        );
        let dyn_user = self.web_row(
            WebBox::DynUser,
            L("User name", "Имя пользователя"),
            String::new(),
            "",
            180.,
            s,
            p,
            window,
            cx,
        );
        let dyn_pass = self.web_row(
            WebBox::DynPass,
            L("Password", "Пароль"),
            if view.has_dyndns_password {
                L(
                    "Set. Kept encrypted for your Windows user; type a new one to change it.",
                    "Задан. Хранится зашифрованным для вашей учётной записи Windows; введите новый, чтобы сменить.",
                )
                .to_owned()
            } else {
                L(
                    "The service needs it as it is, so it is kept, encrypted for your Windows user.",
                    "Сервису он нужен как есть, поэтому он хранится — зашифрованным для вашей учётной записи Windows.",
                )
                .to_owned()
            },
            if view.has_dyndns_password { "••••••" } else { "" },
            180.,
            s,
            p,
            window,
            cx,
        );

        let headers_line = match &self.web.headers_error {
            Some(e) => ui::block_small(e.clone(), p.red),
            None => div(),
        };
        div()
            .flex()
            .flex_col()
            .child(ui::sub(
                L("Web UI (qBittorrent)", "Веб-интерфейс (qBittorrent)"),
                false,
                p,
            ))
            .child(enable)
            .child(status_row)
            .child(div().mb(px(6.)).child(warn_box))
            .child(address_row)
            .child(port)
            .child(upnp)
            .child(https)
            .child(cert)
            .child(key)
            .child(ui::sub(L("Web UI · sign-in", "Веб-интерфейс · вход"), false, p))
            .child(user)
            .child(pass)
            .child(local)
            .child(wl)
            .child(wl_row)
            .child(fails)
            .child(ban)
            .child(timeout)
            .child(sessions)
            .child(ui::sub(
                L("Web UI · security", "Веб-интерфейс · безопасность"),
                false,
                p,
            ))
            .child(click)
            .child(csrf)
            .child(secure)
            .child(host)
            .child(domains)
            .child(headers_t)
            .child(
                div()
                    .mb(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(headers_box)
                    .child(headers_line),
            )
            .child(proxy)
            .child(proxies)
            .child(alt)
            .child(alt_path)
            .child(ui::sub(
                L("Web UI · dynamic DNS", "Веб-интерфейс · динамический DNS"),
                false,
                p,
            ))
            .child(dyn_t)
            .child(service_row)
            .child(dyn_domain)
            .child(dyn_user)
            .child(dyn_pass)
    }
}
