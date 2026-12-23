//! The text boxes of the Web UI: what each holds, how it is checked and saved.

use super::*;

/// The one-line boxes of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum WebBox {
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
    DynDomain,
    DynUser,
    DynPass,
}

/// What the Web UI would refuse in `s` because a switch needs a field below it, in the
/// reader's words (the service says it in English, as an error).
pub(super) fn web_precheck(s: &WebUiSettings) -> Option<String> {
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
                    "Choose the folder below first.",
                    "Сначала выберите папку ниже.",
                )
                .to_owned(),
            );
        }
        if !std::path::Path::new(dir).is_dir() {
            return Some(Lf!("Folder not found: {dir}", "Папка не найдена: {dir}"));
        }
    }
    None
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
        WebBox::DynDomain => s.dyndns_domain.clone(),
        WebBox::DynUser => s.dyndns_username.clone(),
        WebBox::DynPass => String::new(),
    }
}

/// Puts `from`'s value of box `b` into `to` («Вернуть как было»; never a password).
pub(super) fn copy_box(b: WebBox, to: &mut WebUiSettings, from: &WebUiSettings) {
    match b {
        WebBox::Port => to.port = from.port,
        WebBox::Cert => to.cert_path = from.cert_path.clone(),
        WebBox::Key => to.key_path = from.key_path.clone(),
        WebBox::User => to.username = from.username.clone(),
        WebBox::Whitelist => to.bypass_whitelist = from.bypass_whitelist.clone(),
        WebBox::MaxFail => to.max_auth_fail = from.max_auth_fail,
        WebBox::BanSecs => to.ban_secs = from.ban_secs,
        WebBox::Timeout => to.session_timeout_secs = from.session_timeout_secs,
        WebBox::Sessions => to.max_sessions = from.max_sessions,
        WebBox::Domains => to.domains = from.domains.clone(),
        WebBox::Proxies => to.trusted_proxies = from.trusted_proxies.clone(),
        WebBox::DynDomain => to.dyndns_domain = from.dyndns_domain.clone(),
        WebBox::DynUser => to.dyndns_username = from.dyndns_username.clone(),
        WebBox::Pass | WebBox::DynPass => {}
    }
}

fn number(t: &str, lo: u32, hi: u32) -> Result<u32, String> {
    match t.trim().parse::<u32>() {
        Ok(n) if (lo..=hi).contains(&n) => Ok(n),
        _ => Err(Lf!("A whole number from {lo} to {hi}", "Нужно целое число от {lo} до {hi}")),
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
                return Err(L("At least 3 characters", "Не короче 3 символов").to_owned());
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
        WebBox::DynDomain => s.dyndns_domain = t.to_owned(),
        WebBox::DynUser => s.dyndns_username = t.to_owned(),
        WebBox::DynPass => s.dyndns_password = t.to_owned(),
    }
    Ok(())
}

impl SettingsView {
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
                        // The toast names this box's row; the row pressed to leave it keeps
                        // its name for its own change.
                        let pressed = ui::take_touched();
                        if let Some(t) = this.web.titles.get(&b).cloned() {
                            ui::touch(t);
                        }
                        this.commit_web(b, window, cx);
                        ui::untouch();
                        if let Some(t) = pressed {
                            ui::touch(t);
                        }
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
        if !focused
            && b != WebBox::Pass
            && b != WebBox::DynPass
            && self.web.synced.get(&b) != Some(&value)
        {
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
                if matches!(b, WebBox::Cert | WebBox::Key) {
                    self.web.refused = None;
                }
                self.save_web(cx, None, move |s| *s = next);
            }
        }
    }

    pub(super) fn web_headers(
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
                    InputEvent::Blur => {
                        let pressed = ui::take_touched();
                        ui::touch(L("Headers", "Заголовки").into());
                        this.commit_web_headers(cx);
                        ui::untouch();
                        if let Some(t) = pressed {
                            ui::touch(t);
                        }
                    }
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

    /// A box of the Web UI as a row: its hint (or error), the changed mark against the real
    /// default (not for passwords), dimmed and inert under a switch that is off (`parent`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn web_field(
        &mut self,
        b: WebBox,
        title: &str,
        hint: String,
        placeholder: &str,
        look: Look,
        parent: Option<bool>,
        s: &WebUiSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Row {
        let state = self.web_box(b, box_value(b, s), placeholder, window, cx);
        let focus = state.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let error = self.web.errors.get(&b).cloned();
        let title: SharedString = title.to_owned().into();
        self.web.titles.insert(b, title.clone());
        let inert = parent == Some(false);
        let control = match look {
            Look::Num(unit) => ui::num_box(
                &state,
                focus.clone(),
                focused,
                error.is_some(),
                unit,
                inert,
                p,
            ),
            Look::Text(w) => ui::text_box_inert(
                &state,
                focus.clone(),
                focused,
                error.is_some(),
                Some(w),
                inert,
                p,
            ),
        };
        let d = WebUiSettings::default();
        let secret = matches!(b, WebBox::Pass | WebBox::DynPass);
        let changed = !secret && box_value(b, s) != box_value(b, &d);
        let row = ui::Row::new(SharedString::from(format!("set-web-{b:?}")), title)
            .when(!hint.is_empty(), |r| r.hint(hint))
            .error(error)
            .focus_on_label(focus)
            .control(control)
            .changed(
                changed,
                cx.listener(move |this, _, _, cx| {
                    let d = d.clone();
                    this.save_web(cx, None, move |s| copy_box(b, s, &d))
                }),
            );
        match parent {
            Some(on) => row.sub(on),
            None => row,
        }
    }

    /// Brings a box of the page into sight and puts the caret in it.
    pub(super) fn web_focus(&mut self, b: WebBox, window: &mut Window, cx: &mut Context<Self>) {
        self.jump_next = Some(format!("set-web-{b:?}").into());
        if let Some(state) = self.web.boxes.get(&b).cloned() {
            state.update(cx, |s, cx| s.focus(window, cx));
        }
        cx.notify();
    }
}
