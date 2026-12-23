//! Settings → Access → Web UI: the qBittorrent-compatible Web UI and WebAPI (qBittorrent 5.3's
//! Options → Web UI), as groups of «Группы» rows. The values come from `Backend::webui` when
//! Access opens and go back with `set_webui`; each save says `saved`, so the toast offers
//! «Отменить» (not for a password: it is write-only, kept by the app only as a PBKDF2 hash, or
//! encrypted for the DynDNS service, and there is nothing to put back).
//!
//! In `webui/`: `loads` (reading and saving), `boxes` (the text boxes and their checks).

mod boxes;
mod loads;

use std::{collections::HashMap, rc::Rc};

use gpui_kit::component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Entity, Focusable as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    prelude::FluentBuilder as _, px,
};

use super::{
    SettingsView, Turns,
    advice::{Advice, advices},
    carry,
    help::Term,
    ui,
};
use crate::{
    api::{DynDnsService, WebUiSettings, WebUiView},
    i18n::{L, Lf},
    theme::{self, Palette},
    views::dialogs::{OnPick, select},
};

use boxes::{WebBox, web_precheck};

#[derive(Default)]
pub(super) struct WebPage {
    view: Option<WebUiView>,
    gen_: u64,
    boxes: HashMap<WebBox, Entity<InputState>>,
    synced: HashMap<WebBox, String>,
    errors: HashMap<WebBox, String>,
    /// The title of each box's row: the toast names the box that was left.
    titles: HashMap<WebBox, SharedString>,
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
    /// A switch that was refused: the rows under it stay open to fill in, though it is off.
    opened: Option<&'static str>,
    /// The settings couldn't be read (else «Loading…» would stay for good).
    failed: bool,
}

impl WebPage {
    /// The engine answered, one way or the other: the page has the rows it will have.
    pub(super) fn settled(&self) -> bool {
        self.view.is_some() || self.failed
    }

    /// The section opens again: the boxes show the saved values again, without errors.
    pub(super) fn forget(&mut self) {
        self.synced.clear();
        self.errors.clear();
        self.headers_synced = None;
        self.headers_error = None;
        self.refused = None;
        self.opened = None;
    }

    /// The settings as last read, if they were.
    pub(super) fn view(&self) -> Option<&WebUiView> {
        self.view.as_ref()
    }
}

/// How a box of the page looks: a number (with its unit), or a line of text `width` px wide.
enum Look {
    Num(&'static str),
    Text(f32),
}

/// An on/off field of the Web UI's settings.
type WebFlag = fn(&mut WebUiSettings) -> &mut bool;

impl SettingsView {
    /// A switch of the Web UI, with its changed mark against the real default. A switch the
    /// Web UI would refuse (HTTPS without its files, another web UI without its folder) stays
    /// as it is and says in red what is missing, instead of flipping back with an English
    /// toast; the rows under it open to be filled in.
    #[allow(clippy::too_many_arguments)]
    fn web_switch(
        &mut self,
        id: &'static str,
        flag: WebFlag,
        s: &WebUiSettings,
        title: &str,
        hint: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Row {
        let refused = self
            .web
            .refused
            .as_ref()
            .filter(|(at, _)| *at == id)
            .map(|(_, e)| e.clone());
        let on = *flag(&mut s.clone());
        let default = *flag(&mut WebUiSettings::default());
        ui::switch_row(id, on, title.to_owned(), p, window, cx)
            .hint(hint.to_owned())
            .error(refused)
            .on_click(cx.listener(move |this, _, _, cx| {
                let Some(view) = &this.web.view else { return };
                let mut next = view.settings.clone();
                let to = !*flag(&mut next);
                *flag(&mut next) = to;
                match web_precheck(&next) {
                    Some(e) => {
                        this.web.refused = Some((id, e));
                        this.web.opened = Some(id);
                    }
                    None => {
                        this.web.refused = None;
                        if this.web.opened == Some(id) {
                            this.web.opened = None;
                        }
                        this.save_web(cx, None, move |s| *flag(s) = to);
                    }
                }
                cx.notify();
            }))
            .changed(
                on != default,
                cx.listener(move |this, _, _, cx| {
                    this.web.refused = None;
                    this.save_web(cx, None, move |s| *flag(s) = default)
                }),
            )
    }

    /// What the state of the Web UI means and what to do: from a phone, without a password,
    /// without HTTPS.
    fn web_advice(&self, view: &WebUiView, p: &Palette, cx: &mut Context<Self>) -> Vec<Advice> {
        let (s, st) = (&view.settings, &view.status);
        let mut out = Vec::new();
        if !s.enabled {
            return out;
        }
        if st.listening.is_empty() && st.error.is_some() {
            let port = ui::button("set-web-port-go", None, L("Change the port", "Сменить порт"), p)
                .on_click(cx.listener(|this, _, window, cx| this.web_focus(WebBox::Port, window, cx)));
            out.push(
                Advice::calm(L(
                    "If another program has the port, choose the next one, such as 8081",
                    "Если порт занят другой программой, возьмите следующий, например 8081",
                ))
                .act(port),
            );
            return out;
        }
        let without = s.bypass_local_auth || s.bypass_whitelist_enabled;
        if !view.has_password && !without {
            let set = ui::button("set-web-pass-go", None, L("Set a password", "Задать пароль"), p)
                .on_click(cx.listener(|this, _, window, cx| this.web_focus(WebBox::Pass, window, cx)));
            out.push(
                Advice::warn(L("Nobody can sign in until there is a password", "Пока нет пароля, войти не сможет никто"))
                    .act(set),
            );
        }
        let air_pick = view.addresses.iter().any(|a| a.air && a.address == s.address);
        let only_here = matches!(s.address.as_str(), "127.0.0.1" | "::1");
        if air_pick {
            out.push(Advice::warn(L(
                "It answers through the VPN's adapter. Choose another address below unless that is what you want",
                "Он отвечает через адаптер VPN. Если это не нужно специально, выберите ниже другой адрес",
            )));
        } else if only_here {
            let all = ui::button("set-web-phone", Some("monitor-smartphone"), L("Open to a phone", "Открыть для телефона"), p)
                .on_click(cx.listener(|this, _, _, cx| {
                    ui::touch(L("Who can connect", "Откуда можно подключиться").into());
                    this.save_web(cx, None, |s| s.address = "*".to_owned())
                }));
            out.push(
                Advice::calm(L(
                    "Now it opens on this computer only",
                    "Сейчас он открывается только на этом компьютере",
                ))
                .act(all),
            );
        } else if let Some(ip) = self.phone_address(&s.address) {
            let url = format!("{}://{ip}:{}/", if s.https { "https" } else { "http" }, s.port);
            let said = Lf!(
                "From a phone on the same network: {url}",
                "С\u{a0}телефона в\u{a0}этой\u{a0}же сети: {url}",
            );
            out.push(Advice::calm(said).act(
                ui::button("set-web-phone-copy", Some("copy"), L("Copy the address", "Скопировать адрес"), p)
                    .on_click(cx.listener(move |this, _, _, cx| this.copy(&url, cx))),
            ));
        }
        if view.plain_on_network {
            let forwarded = s.upnp && self.engine(cx).is_some_and(|e| e.intake_upnp);
            out.push(if forwarded {
                Advice::warn(L(
                    "The router opens it to the internet, and the password goes without encryption. Close the port or turn on HTTPS",
                    "Роутер открыл его в\u{a0}интернет, а\u{a0}пароль идёт без шифрования. Закройте порт или включите HTTPS",
                ))
                .act(
                    ui::button("set-web-unforward", None, L("Close the port", "Закрыть порт"), p).on_click(
                        cx.listener(|this, _, _, cx| {
                            ui::touch(L("Forward the port on the router", "Пробрасывать порт на роутере").into());
                            this.save_web(cx, None, |s| s.upnp = false)
                        }),
                    ),
                )
            } else {
                Advice::calm(L(
                    "The password goes without encryption. That is fine at home, but don't open this port to the internet without HTTPS",
                    "Пароль идёт без шифрования. Дома это не\u{a0}страшно, но не\u{a0}открывайте этот порт в\u{a0}интернет без HTTPS",
                ))
            });
        }
        if without {
            out.push(Advice::warn(L(
                "Some addresses need no password, so any program there has full control. You can turn this off below, under Sign-in",
                "С\u{a0}некоторых адресов пускают без пароля, и\u{a0}любая программа оттуда может управлять всем. Это выключается ниже, в\u{a0}части «Вход»",
            )));
        }
        out
    }

    /// The address a phone at home opens: of the home network, never a VPN's.
    fn phone_address(&self, listening: &str) -> Option<String> {
        if listening == "*" {
            return self.home_ip(None);
        }
        let of = self.adapters.as_deref().unwrap_or_default();
        let own = of.iter().find(|a| a.ipv4.as_deref() == Some(listening))?;
        (!own.vpn && !own.air).then(|| listening.to_owned())
    }

    /// Access → Web UI: the server, sign-in, security and dynamic DNS (four groups).
    pub(super) fn webui_groups(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Group> {
        let head = L("Web UI", "Веб-интерфейс");
        let Some(view) = self.web.view.clone() else {
            let row = if self.web.failed {
                self.retry_row(
                    "set-web-retry",
                    L(
                        "Couldn't read the Web UI settings",
                        "Не удалось прочитать настройки веб-интерфейса",
                    ),
                    p,
                    cx,
                    |this, cx| this.load_webui(cx),
                )
            } else {
                Self::loading_row("set-web-loading")
            };
            return vec![ui::Group::new(head).row(row)];
        };
        let s = &view.settings;
        let st = &view.status;
        let d = WebUiSettings::default();
        let air = self.air_on(cx);

        // ---- the server -------------------------------------------------------------------------
        let enable = self
            .web_switch(
                "set-web-on",
                |s| &mut s.enabled,
                s,
                L("Turn on the Web UI", "Включить веб-интерфейс"),
                &ui::and_air(
                    air,
                    L(
                        "The same page and WebAPI as qBittorrent's.",
                        "Та\u{a0}же страница и\u{a0}тот\u{a0}же WebAPI, что у\u{a0}qBittorrent",
                    ),
                    L(
                        "Torrents seeded through the VPN are listed too, and their rules still apply.",
                        "Раздачи через VPN тоже видны, и\u{a0}их правила действуют",
                    ),
                ),
                p,
                window,
                cx,
            )
            .keywords("webui web ui webapi qbittorrent vuetorrent sonarr radarr remote удалённый")
            .help(Term::WebUi);

        let running = s.enabled && !st.listening.is_empty();
        let (state_text, state_error) = if !s.enabled {
            (L("Off", "Выключен").to_owned(), None)
        } else if let (Some(e), false) = (&st.error, st.listening.is_empty()) {
            let e = crate::present::engine_text(e);
            (
                String::new(),
                Some(Lf!(
                    "Works with the old certificate. The new one is not in use: {e}",
                    "Работает со\u{a0}старым сертификатом. Новый не\u{a0}используется: {e}",
                )),
            )
        } else if let Some(e) = &st.error {
            let e = crate::present::engine_text(e);
            (String::new(), Some(Lf!("Not running: {e}", "Не\u{a0}работает: {e}")))
        } else if !running {
            (L("Starting…", "Запускается…").to_owned(), None)
        } else {
            (
                Lf!(
                    "Running. On this computer: {url}",
                    "Работает. На этом компьютере: {url}",
                    url = view.url,
                ),
                None,
            )
        };
        let url = view.url.clone();
        // Nothing answers at the address while it is off or not listening yet.
        let mut open = ui::button_if(
            "set-web-open",
            Some("external-link"),
            L("Open Web UI", "Открыть веб-интерфейс"),
            running,
            p,
        );
        if running {
            open = open.on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)));
        }
        let status = ui::Row::new("set-web-state", L("Status", "Состояние"))
            .hint(state_text)
            .error(state_error)
            .keywords("listening address url адрес")
            .control(open)
            .below_all(advices(self.web_advice(&view, p, cx), p));

        let mut choices: Vec<String> = view
            .addresses
            .iter()
            .map(|a| {
                if a.address == "*" {
                    if air {
                        L("Any device, but not through the VPN", "С любого устройства, но не через VPN").to_owned()
                    } else {
                        L("Any device", "С любого устройства").to_owned()
                    }
                } else if a.address == "127.0.0.1" {
                    L("Only this computer", "Только с этого компьютера").to_owned()
                } else if a.address == "::1" {
                    L("Only this computer, IPv6", "Только с этого компьютера, IPv6").to_owned()
                } else if a.air {
                    format!("{} · {} · VPN", a.address, a.adapter)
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
        let address_list = select(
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
        let d_addr = d.address.clone();
        let address = ui::Row::new("set-web-addr-row", L("Who can connect", "Откуда можно подключиться"))
            .hint(L(
                "A phone needs “Any device”. One address: only over that network.",
                "Телефону нужно «С любого устройства». Отдельный адрес: только через эту сеть",
            ))
            .keywords("address interface listen слушать адрес интерфейс")
            .control(address_list)
            .changed(
                s.address != d.address,
                cx.listener(move |this, _, _, cx| {
                    let a = d_addr.clone();
                    this.save_web(cx, None, move |s| s.address = a)
                }),
            );
        let port = self.web_field(
            WebBox::Port,
            L("Web UI port", "Порт веб-интерфейса"),
            L(
                "From 1024 to 65535. qBittorrent usually has 8080.",
                "От 1024 до 65535. В qBittorrent обычно 8080",
            )
            .to_owned(),
            "8080",
            Look::Num(""),
            None,
            s,
            p,
            window,
            cx,
        );
        let upnp = self.web_switch(
            "set-web-upnp",
            |s| &mut s.upnp,
            s,
            L(
                "Forward the port on the router",
                "Пробрасывать порт на роутере",
            ),
            &ui::and_air(
                air,
                L(
                    "UPnP / NAT-PMP, while port forwarding is on in Network.",
                    "UPnP / NAT-PMP, пока проброс портов включён в\u{a0}разделе «Сеть»",
                ),
                L("Never through the VPN's adapter.", "Никогда через адаптер VPN"),
            ),
            p,
            window,
            cx,
        )
        .help(Term::Upnp);
        let https = self
            .web_switch(
                "set-web-https",
                |s| &mut s.https,
                s,
                L("Use HTTPS", "Использовать HTTPS"),
                L(
                    "A certificate and its key in PEM files (for example from Let's Encrypt).",
                    "Сертификат и ключ в\u{a0}файлах PEM (например, от Let's Encrypt)",
                ),
                p,
                window,
                cx,
            )
            .keywords("https tls ssl certificate сертификат")
            .help(Term::Https);
        let https_open = s.https || self.web.opened == Some("set-web-https");
        let cert = self.web_field(
            WebBox::Cert,
            L("Certificate", "Сертификат"),
            L(
                "Path to the .pem or .crt file.",
                "Путь к\u{a0}файлу .pem или .crt",
            )
            .to_owned(),
            "C:\\certs\\fullchain.pem",
            Look::Text(300.),
            Some(https_open),
            s,
            p,
            window,
            cx,
        );
        let key = self.web_field(
            WebBox::Key,
            L("Key", "Ключ"),
            L(
                "Path to the private key file.",
                "Путь к\u{a0}файлу закрытого ключа",
            )
            .to_owned(),
            "C:\\certs\\privkey.pem",
            Look::Text(300.),
            Some(https_open),
            s,
            p,
            window,
            cx,
        );
        let server = ui::Group::new(head)
            .icon("globe")
            .about(L(
                "Control BoltTorrent from a browser, a phone or programs made for qBittorrent: VueTorrent, Sonarr, Radarr",
                "Управление BoltTorrent из браузера, с телефона и из программ для qBittorrent: VueTorrent, Sonarr, Radarr",
            ))
            .row(enable)
            .row(status)
            .row(address)
            .row(port)
            .rows([https, cert, key])
            .rows([upnp]);

        // ---- sign-in ------------------------------------------------------------------------------
        let user = self.web_field(
            WebBox::User,
            L("User name", "Имя пользователя"),
            L("At least 3 characters.", "Не короче 3 символов").to_owned(),
            "admin",
            Look::Text(180.),
            None,
            s,
            p,
            window,
            cx,
        );
        let pass = self.web_field(
            WebBox::Pass,
            L("Password", "Пароль"),
            if view.has_password {
                L(
                    "Set. Type a new one to change it; only its hash is kept.",
                    "Задан. Введите новый, чтобы сменить; хранится только его хеш",
                )
                .to_owned()
            } else {
                L(
                    "At least 6 characters; only its hash is kept.",
                    "Не короче 6 символов; хранится только его хеш",
                )
                .to_owned()
            },
            if view.has_password {
                "••••••"
            } else {
                ""
            },
            Look::Text(180.),
            None,
            s,
            p,
            window,
            cx,
        );
        let local = self.web_switch(
            "set-web-local",
            |s| &mut s.bypass_local_auth,
            s,
            L(
                "No sign-in for this computer",
                "Без входа с\u{a0}этого компьютера",
            ),
            L(
                "Requests from 127.0.0.1 skip the password. Any program on this computer gets full control.",
                "Запросы с\u{a0}127.0.0.1 обходятся без пароля. Полный доступ получит любая программа на этом компьютере",
            ),
            p,
            window,
            cx,
        );
        let wl = self.web_switch(
            "set-web-wl",
            |s| &mut s.bypass_whitelist_enabled,
            s,
            L(
                "No sign-in for these subnets",
                "Без входа из этих подсетей",
            ),
            L(
                "For example your home network. Behind a reverse proxy, only its trusted list decides who the client is.",
                "Например, домашняя сеть. За обратным прокси клиента определяет только список доверенных прокси",
            ),
            p,
            window,
            cx,
        );
        let wl_row = self.web_field(
            WebBox::Whitelist,
            L("Subnets", "Подсети"),
            L("Separated by commas.", "Через запятую").to_owned(),
            "192.168.1.0/24",
            Look::Text(240.),
            Some(s.bypass_whitelist_enabled),
            s,
            p,
            window,
            cx,
        );
        let fails = self.web_field(
            WebBox::MaxFail,
            L(
                "Ban after failed sign-ins",
                "Блокировать после неудачных входов",
            ),
            L(
                "How many wrong passwords in a row ban the address. 0: never.",
                "Сколько неверных паролей подряд блокируют адрес. 0: никогда",
            )
            .to_owned(),
            "5",
            Look::Num(""),
            None,
            s,
            p,
            window,
            cx,
        );
        let ban = self.web_field(
            WebBox::BanSecs,
            L("Ban for", "Блокировать на"),
            super::comes_to(s.ban_secs, 1).unwrap_or_default(),
            "3600",
            Look::Num(L("s", "с")),
            Some(s.max_auth_fail > 0),
            s,
            p,
            window,
            cx,
        );
        let timeout = self.web_field(
            WebBox::Timeout,
            L("Session timeout", "Время сеанса"),
            {
                let rule = L(
                    "An idle session ends after this. 0: never.",
                    "Неактивный сеанс завершится через это время. 0: никогда",
                );
                let much = super::comes_to(s.session_timeout_secs, 1);
                much.map_or(rule.to_owned(), |m| format!("{m}{stop}{rule}", stop = crate::i18n::stop()))
            },
            "3600",
            Look::Num(L("s", "с")),
            None,
            s,
            p,
            window,
            cx,
        );
        let sessions = self.web_field(
            WebBox::Sessions,
            L("Sessions at most", "Сеансов не больше"),
            L(
                "The least recently used one ends first. 0: no limit.",
                "Первым завершается давно не использованный. 0: без предела",
            )
            .to_owned(),
            "15",
            Look::Num(""),
            None,
            s,
            p,
            window,
            cx,
        );
        let sign_in = ui::Group::new(L("Sign-in", "Вход"))
            .icon("key-round")
            .about(L(
                "Who signs in to the web UI and how",
                "Кто и как входит в веб-интерфейс",
            ))
            .row(user)
            .row(pass)
            .row(local)
            .rows([wl, wl_row, fails, ban, timeout, sessions]);

        // ---- security -------------------------------------------------------------------------------
        let click = self.web_switch(
            "set-web-click",
            |s| &mut s.clickjacking,
            s,
            L("Block framing by other sites", "Защита от встраивания в\u{a0}чужие сайты"),
            L(
                "Other sites can't show the Web UI in a frame.",
                "Другие сайты не смогут показать веб-интерфейс во фрейме",
            ),
            p,
            window,
            cx,
        )
        .help(Term::Clickjacking);
        let csrf = self.web_switch(
            "set-web-csrf",
            |s| &mut s.csrf,
            s,
            L(
                "Cross-site request protection (CSRF)",
                "Защита от межсайтовых запросов (CSRF)",
            ),
            L(
                "A page on another site can't send commands through your browser.",
                "Страница другого сайта не сможет отправлять команды через ваш браузер",
            ),
            p,
            window,
            cx,
        )
        .help(Term::Csrf);
        let secure = self.web_switch(
            "set-web-secure",
            |s| &mut s.secure_cookie,
            s,
            L("Secure cookie over HTTPS", "Защищённый cookie при HTTPS"),
            L(
                "The session cookie is never sent over plain HTTP.",
                "Cookie сеанса никогда не уходит по обычному HTTP",
            ),
            p,
            window,
            cx,
        );
        let host = self.web_switch(
            "set-web-host",
            |s| &mut s.host_validation,
            s,
            L("Check the Host header", "Проверять заголовок Host"),
            L(
                "Only this computer's address and the server domains below are answered.",
                "Ответ идёт только на адрес этого компьютера и на домены ниже",
            ),
            p,
            window,
            cx,
        )
        .help(Term::HostHeader);
        let domains = self.web_field(
            WebBox::Domains,
            L("Server domains", "Домены сервера"),
            L(
                "Separated by “;”, with * as a wildcard; the whole name must match.",
                "Через «;», звёздочка заменяет любые символы. Имя должно совпасть целиком",
            )
            .to_owned(),
            "*",
            Look::Text(240.),
            Some(s.host_validation),
            s,
            p,
            window,
            cx,
        );
        let headers_t = self.web_switch(
            "set-web-headers",
            |s| &mut s.custom_headers_enabled,
            s,
            L("Add HTTP headers", "Добавлять заголовки HTTP"),
            L("Sent with every answer.", "Отправляются с\u{a0}каждым ответом"),
            p,
            window,
            cx,
        );
        let headers_on = s.custom_headers_enabled;
        let headers_state = self.web_headers(&s.custom_headers, window, cx);
        let headers_focused = headers_state
            .read(cx)
            .focus_handle(cx)
            .contains_focused(window, cx);
        let headers = ui::Row::new("set-web-headers-list", L("Headers", "Заголовки"))
            .hint(L(
                "One Name: value a line. Saved when you leave the box.",
                "По «Имя: значение» в\u{a0}строке. Сохраняется, когда уходите из поля",
            ))
            .error(self.web.headers_error.clone())
            .keywords("http headers заголовки")
            .wide()
            .sub(headers_on)
            .control(
                ui::text_area(headers_focused, self.web.headers_error.is_some(), p).child(
                    Textarea::new(&headers_state)
                        .appearance(false)
                        .bordered(false)
                        .disabled(!headers_on)
                        .font_family(theme::font_mono())
                        .text_size(theme::fs(12.))
                        .line_height(theme::fs(18.))
                        .h(px(3. * f32::from(theme::fs(18.)) + 8.)),
                ),
            )
            .changed(
                s.custom_headers != d.custom_headers,
                cx.listener(|this, _, _, cx| this.save_web(cx, None, |s| s.custom_headers.clear())),
            );
        let proxy = self.web_switch(
            "set-web-proxy",
            |s| &mut s.reverse_proxy,
            s,
            L("Behind a reverse proxy", "За обратным прокси"),
            L(
                "The client's address is taken from X-Forwarded-For, but only from the proxies listed below.",
                "Адрес клиента берётся из X-Forwarded-For, но только от прокси из списка ниже",
            ),
            p,
            window,
            cx,
        )
        .keywords("reverse proxy nginx x-forwarded-for прокси")
        .help(Term::ReverseProxy);
        let proxies = self.web_field(
            WebBox::Proxies,
            L("Trusted proxies", "Доверенные прокси"),
            L(
                "Addresses or subnets, separated by commas.",
                "Адреса или подсети через запятую",
            )
            .to_owned(),
            "10.0.0.5",
            Look::Text(240.),
            Some(s.reverse_proxy),
            s,
            p,
            window,
            cx,
        );
        let alt = self
            .web_switch(
                "set-web-alt",
                |s| &mut s.alt_webui_enabled,
                s,
                L("Alternative Web UI", "Другой веб-интерфейс"),
                L(
                    "A folder with a qBittorrent web UI such as VueTorrent; it is served instead of BoltTorrent's own page.",
                    "Папка с\u{a0}веб-интерфейсом для qBittorrent, например VueTorrent; он открывается вместо страницы BoltTorrent",
                ),
                p,
                window,
                cx,
            )
            .keywords("vuetorrent alternative webui");
        let alt_open = s.alt_webui_enabled || self.web.opened == Some("set-web-alt");
        let alt_path = self
            .folder_row(
                "set-web-altpath",
                L("Folder", "Папка"),
                (!s.alt_webui_path.trim().is_empty()).then(|| s.alt_webui_path.clone()),
                L(
                    "The folder that holds public\\ (and private\\).",
                    "Папка, в\u{a0}которой лежит public\\ (и private\\)",
                ),
                None,
                Rc::new(|this, f, cx| {
                    // What a refused switch asked for may be here now.
                    this.web.refused = None;
                    this.save_web(cx, None, move |s| s.alt_webui_path = f.unwrap_or_default())
                }),
                p,
                cx,
            )
            .sub(alt_open);
        let security = ui::Group::new(L("Security", "Безопасность"))
            .icon("shield-half")
            .about(L(
                "Guards the web UI against other pages and requests. Usually left alone",
                "Защита веб-интерфейса от чужих страниц и запросов. Обычно не трогают",
            ))
            .rows([
                    click, csrf, secure, host, domains, headers_t, headers, proxy, proxies, alt,
                    alt_path,
                ]);

        // ---- dynamic DNS ------------------------------------------------------------------------------
        let dyn_on = s.dyndns_enabled;
        let dyn_t = self
            .web_switch(
                "set-web-dyn",
                |s| &mut s.dyndns_enabled,
                s,
                L("Update a dynamic DNS name", "Обновлять динамическое DNS-имя"),
                &ui::and_air(
                    air,
                    L(
                        "Every 30 minutes the public address is checked and sent when it changed.",
                        "Раз в\u{a0}30 минут проверяется внешний адрес и отправляется, если сменился",
                    ),
                    L("Never through the VPN's adapter.", "Никогда через адаптер VPN"),
                ),
                p,
                window,
                cx,
            )
            .keywords("dyndns no-ip ddns")
            .help(Term::DynDns);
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
        let service_list = select(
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
        let mut service = ui::Row::new("set-web-dynsvc-row", L("Service", "Сервис"))
            .keywords("dyndns no-ip")
            .sub(dyn_on)
            .control(service_list)
            .changed(
                s.dyndns_service != d.dyndns_service,
                cx.listener(move |this, _, _, cx| {
                    this.save_web(cx, None, move |s| {
                        s.dyndns_service = DynDnsService::default()
                    })
                }),
            );
        service = if let Some(e) = &st.dyndns_error {
            service
                .hint(L("Where the name is kept.", "Где хранится имя"))
                .error(Some(Lf!("Last update failed: {e}", "Последнее обновление не удалось: {e}")))
        } else if let Some(ip) = &st.dyndns_ip {
            service.hint(Lf!("Points to {ip}.", "Указывает на {ip}."))
        } else {
            service.hint(L(
                "Updates while the Web UI is on.",
                "Обновляется, пока веб-интерфейс включён.",
            ))
        };
        let dyn_domain = self.web_field(
            WebBox::DynDomain,
            L("Domain name", "Доменное имя"),
            String::new(),
            "changeme.dyndns.org",
            Look::Text(240.),
            Some(dyn_on),
            s,
            p,
            window,
            cx,
        );
        let dyn_user = self.web_field(
            WebBox::DynUser,
            L("User name at the service", "Имя у\u{a0}сервиса"),
            String::new(),
            "",
            Look::Text(180.),
            Some(dyn_on),
            s,
            p,
            window,
            cx,
        );
        let dyn_pass = self.web_field(
            WebBox::DynPass,
            L("Password at the service", "Пароль у\u{a0}сервиса"),
            if view.has_dyndns_password {
                L(
                    "Set. Kept encrypted for your Windows user; type a new one to change it.",
                    "Задан. Хранится зашифрованным для вашей учётной записи Windows; введите новый, чтобы сменить",
                )
                .to_owned()
            } else {
                L(
                    "The service needs it as it is, so it is kept, encrypted for your Windows user.",
                    "Сервису он нужен как есть, поэтому хранится зашифрованным для вашей учётной записи Windows",
                )
                .to_owned()
            },
            if view.has_dyndns_password { "••••••" } else { "" },
            Look::Text(180.),
            Some(dyn_on),
            s,
            p,
            window,
            cx,
        );
        let dyndns = ui::Group::new(L("Dynamic DNS", "Динамический DNS"))
            .icon("at-sign")
            .about(L(
                "A name that stays when your home IP changes",
                "Постоянное имя для меняющегося домашнего IP",
            ))
            .row(dyn_t)
            .rows([service, dyn_domain, dyn_user, dyn_pass]);

        vec![server, sign_in, security, dyndns]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::boxes::copy_box;

    #[test]
    fn a_switch_that_needs_a_field_says_so() {
        let mut s = WebUiSettings {
            enabled: true,
            https: true,
            ..WebUiSettings::default()
        };
        assert!(web_precheck(&s).is_some(), "HTTPS without its files");
        s.cert_path = "C:\\c.pem".into();
        s.key_path = "C:\\k.pem".into();
        assert!(web_precheck(&s).is_none());
        s.alt_webui_enabled = true;
        assert!(
            web_precheck(&s).is_some(),
            "another web UI without its folder"
        );
        s.enabled = false;
        assert!(
            web_precheck(&s).is_none(),
            "nothing is checked while it is off"
        );
    }

    #[test]
    fn reset_puts_the_default_of_one_box_back_and_never_a_password() {
        let d = WebUiSettings::default();
        let mut s = WebUiSettings {
            port: 9090,
            max_sessions: 3,
            dyndns_password: "secret".into(),
            ..WebUiSettings::default()
        };
        copy_box(WebBox::Port, &mut s, &d);
        assert_eq!(s.port, d.port);
        assert_eq!(s.max_sessions, 3);
        copy_box(WebBox::DynPass, &mut s, &d);
        assert_eq!(s.dyndns_password, "secret");
    }
}
