//! Network: Air (adapter, DHT, uTP, encryption, port, whether peers reach it) and Intake
//! (the session, its adapter with the warning about a VPN, DHT, UPnP, LSD, uTP, encryption).

use std::rc::Rc;

use gpui_kit::{
    AsyncApp, Context, Div, Hsla, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::{Key, SettingsView, tr, ui};
use crate::{
    api::{AppSettings, Encryption, IntakeLink, Kind, Link, NetworkSettings, Snapshot},
    i18n::L,
    theme::{Palette, glyph},
    views::dialogs::{Btn, OnPick, Size, btn, select},
};

const ENC: [Encryption; 4] = [
    Encryption::Prefer,
    Encryption::Require,
    Encryption::Allow,
    Encryption::Off,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum NetTab {
    #[default]
    Air,
    Intake,
    TrackersI2p,
}

fn enc_label(e: Encryption) -> &'static str {
    match e {
        Encryption::Prefer => L("Prefer encrypted", "Лучше с шифрованием"),
        Encryption::Require => L("Encrypted only", "Только с шифрованием"),
        Encryption::Allow => L("Plain first, encrypted if asked", "Сначала без шифрования"),
        Encryption::Off => L("Off", "Выключено"),
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl SettingsView {
    pub(super) fn load_adapters(&mut self, cx: &mut Context<Self>) {
        let gen_ = self.load_gen;
        let call = self.model.read(cx).backend().adapters();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                if this.load_gen == gen_ {
                    this.adapters = Some(got);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The encryption list of one tab.
    fn enc_select(
        &mut self,
        kind: Kind,
        now: Encryption,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let id = if kind == Kind::Air {
            "set-enc-air"
        } else {
            "set-enc-intake"
        };
        let choices: Vec<String> = ENC.iter().map(|e| enc_label(*e).to_owned()).collect();
        let chosen = ENC.iter().position(|e| *e == now).unwrap_or(0);
        let pick: OnPick<Self> = Rc::new(move |this: &mut Self, i, _, cx| {
            let Some(mode) = ENC.get(i).copied() else {
                return;
            };
            if mode == now {
                return;
            }
            this.call(
                L(
                    "Couldn't change encryption",
                    "Не удалось сменить шифрование",
                ),
                cx,
                move |b| b.set_encryption(kind, mode),
            );
        });
        let open = self.menus.open == Some(id);
        select(
            id,
            &choices,
            chosen,
            30.,
            p,
            window,
            cx,
            |this: &mut Self| &mut this.menus,
            pick,
            open,
        )
    }

    pub(super) fn network(
        &mut self,
        app: &AppSettings,
        snap: &Snapshot,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let s = &snap.settings;
        let enc_hint = L(
            "Peer protocol encryption (MSE), as in qBittorrent and uTorrent. Encrypted only refuses peers without it. The session restarts.",
            "Шифрование протокола пиров (MSE), как в qBittorrent и uTorrent. «Только с шифрованием» отказывает пирам без него. Сессия перезапустится.",
        );

        // ---- Air
        let adapter_line = match &snap.link {
            Link::Up {
                adapter,
                address,
                listen_port,
            } => {
                let port = listen_port
                    .map(|n| format!("{}{n}", L(" · port ", " · порт ")))
                    .unwrap_or_default();
                format!("{adapter} · {address}{port}")
            }
            _ => L("not found right now", "сейчас не найден").to_owned(),
        } + L(
            ". Adapter name, Air's port, DNS and connection timeouts are set in config.toml and apply after a restart.",
            ". Имя адаптера, порт Эфира, DNS и таймауты соединений — в config.toml, действуют после перезапуска.",
        );
        let config = app.config_path.clone();
        let (dht, utp) = (s.dht, s.utp);
        let air_toggle = |id: &'static str,
                          on: bool,
                          title: &str,
                          text: &str,
                          next: NetworkSettings,
                          what: &'static str,
                          window: &mut Window,
                          cx: &mut Context<Self>,
                          p: &Palette| {
            ui::toggle_row(
                ui::check_label(
                    id,
                    on,
                    title.to_owned(),
                    Some(text.to_owned().into()),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.call(what, cx, move |b| b.set_network(Kind::Air, next));
                })),
                p,
            )
        };
        let dht_t = air_toggle(
            "set-air-dht",
            dht,
            L("DHT through the adapter", "DHT через адаптер"),
            L(
                "Finds peers without a tracker. Private trackers don't use it. Air's session restarts.",
                "Находит пиров без трекера. Закрытые трекеры его не используют. Сессия Эфира перезапустится.",
            ),
            NetworkSettings {
                dht: !dht,
                utp,
                lsd: false,
                upnp: false,
            },
            L(
                "Couldn't switch DHT on or off",
                "Не удалось переключить DHT",
            ),
            window,
            cx,
            p,
        );
        let utp_t = air_toggle(
            "set-air-utp",
            utp,
            L("uTP through the adapter", "uTP через адаптер"),
            L(
                "Peer connections over UDP in addition to TCP. Air's session restarts.",
                "Соединения с пирами по UDP в дополнение к TCP. Сессия Эфира перезапустится.",
            ),
            NetworkSettings {
                dht,
                utp: !utp,
                lsd: false,
                upnp: false,
            },
            L(
                "Couldn't switch uTP on or off",
                "Не удалось переключить uTP",
            ),
            window,
            cx,
            p,
        );
        let air_enc = self.enc_select(Kind::Air, s.air_encryption, p, window, cx);

        let port_line = match s.air_port {
            Some(n) => tr(
                format!(
                    "{n}, kept across restarts. If your VPN forwards another port to you, enter that one here and press Set."
                ),
                format!(
                    "{n}, не меняется при перезапуске. Если VPN пробрасывает вам другой порт, впишите его сюда и нажмите «Задать»."
                ),
            ),
            None => L(
                "Chosen when Air starts, then kept.",
                "Выбирается при старте Эфира и дальше не меняется.",
            )
            .to_owned(),
        };
        let port_ph = s
            .air_port
            .map(|n| n.to_string())
            .unwrap_or_else(|| "51413".into());
        let (port_box, port_error) = self.input(
            Key::AirPort,
            None,
            &port_ph,
            false,
            Some(96.),
            32.,
            p,
            window,
            cx,
        );
        let port_text = self.text_of(Key::AirPort, cx);
        let port_empty = port_text.trim().is_empty();
        let mut set_btn = btn(
            "set-air-port",
            Btn::Ghost,
            Size::Sm,
            None,
            L("Set", "Задать"),
            port_empty,
            p,
        );
        if !port_empty {
            set_btn = set_btn.on_click(
                cx.listener(move |this, _, window, cx| this.set_air_port(window, cx)),
            );
        }
        let port_line: (SharedString, Hsla) = match port_error {
            Some(e) => (e.into(), p.red),
            None => (port_line.into(), p.text_3),
        };

        let reach = &snap.air_reach;
        let up = snap.link.is_up();
        let up_for = reach
            .up_since_unix
            .map(|t| now_unix().saturating_sub(t))
            .unwrap_or(0);
        let reach_bad = up && reach.incoming == 0 && up_for > 600;
        let reach_text = if !up {
            L(
                "Air isn't running: the adapter is not there.",
                "Эфир не работает: адаптера нет.",
            )
            .to_owned()
        } else if up_for <= 600 {
            L(
                "Checking: Air started less than 10 minutes ago.",
                "Проверяем: Эфир запущен меньше 10 минут назад.",
            )
            .to_owned()
        } else if reach.incoming > 0 {
            tr(
                format!(
                    "Yes: {} incoming connections since Air started.",
                    reach.incoming
                ),
                format!(
                    "Да: {} входящих подключений с запуска Эфира.",
                    reach.incoming
                ),
            )
        } else if reach.private_address {
            L(
                "No one has connected in. The adapter has a private address and nothing forwards a port to it, so peers can't reach you; you can only reach peers whose port is open. Seeding to a tracker needs a VPN that forwards a port to this computer.",
                "Входящих подключений не было. У адаптера частный адрес, и порт на него никто не пробрасывает: пиры до вас не достучатся, а вы — только до тех, у кого порт открыт. Для раздачи на трекере нужен VPN с пробросом порта на этот компьютер.",
            )
            .to_owned()
        } else {
            L(
                "No one has connected in yet. Check that the port is open on the VPN's side.",
                "Входящих подключений пока не было. Проверьте, открыт ли порт на стороне VPN.",
            )
            .to_owned()
        };

        // ---- Intake
        let session = match &snap.intake_link {
            IntakeLink::Up { listen_port } => {
                let port_en = listen_port
                    .map(|n| format!(", port {n}"))
                    .unwrap_or_default();
                let port_ru = listen_port
                    .map(|n| format!(", порт {n}"))
                    .unwrap_or_default();
                tr(
                    format!(
                        "Running{port_en}. Not the VPN: downloads keep going when the adapter is gone."
                    ),
                    format!(
                        "Работает{port_ru}. Не через VPN: без адаптера загрузки не останавливаются."
                    ),
                )
            }
            IntakeLink::Error { reason } => tr(
                format!("Stopped: {reason}"),
                format!("Остановлена: {reason}"),
            ),
            IntakeLink::Starting { .. } => L("Starting…", "Запускается…").to_owned(),
        } + L(
            " The port is changed in the settings file (the config.toml button on the Air · VPN tab) and applies after a restart.",
            " Порт меняется в файле настроек (кнопка «config.toml» на вкладке «Эфир · VPN») и действует после перезапуска.",
        );
        let adapters = self.adapters.clone().unwrap_or_default();
        let windows_default = adapters.iter().find(|a| a.default_route).cloned();
        let chosen_vpn = s
            .intake_adapter
            .as_ref()
            .and_then(|n| adapters.iter().find(|a| &a.name == n))
            .is_some_and(|a| a.vpn);
        let on_vpn = s.intake_adapter.is_none() && windows_default.as_ref().is_some_and(|a| a.vpn);
        let adapter_text = match (&s.intake_adapter, &windows_default) {
            (Some(name), _) => tr(
                format!("Intake leaves through {name} only."),
                format!("Приёмная выходит только через {name}."),
            ),
            (None, Some(d)) if d.vpn => tr(
                format!(
                    "Windows sends traffic through {}, a VPN, so Intake goes through it too. Pick your Wi-Fi or Ethernet to keep downloads off the VPN.",
                    d.name
                ),
                format!(
                    "Windows отправляет трафик через {} — это VPN, значит, и Приёмная идёт через него. Выберите Wi-Fi или Ethernet, чтобы загрузки шли мимо VPN.",
                    d.name
                ),
            ),
            (None, Some(d)) => tr(
                format!("Windows sends Intake through {}.", d.name),
                format!("Windows отправляет Приёмную через {}.", d.name),
            ),
            (None, None) => L(
                "Intake follows Windows routing.",
                "Приёмная идёт так, как решит Windows.",
            )
            .to_owned(),
        };
        let adapter_color: Hsla = if on_vpn || chosen_vpn {
            p.amber
        } else {
            p.text_3
        };

        // The list of adapters: Windows' choice first, then each one but Air's own; one without
        // an address can't be picked.
        let mut choices = vec![L("Follow Windows", "Как решит Windows").to_owned()];
        let mut names: Vec<Option<String>> = vec![None];
        for a in adapters.iter().filter(|a| a.name != app.interface) {
            let addr = match &a.ipv4 {
                Some(ip) => format!(" · {ip}"),
                None => L(" · not connected", " · не подключён").to_owned(),
            };
            let vpn = if a.vpn { L(" · VPN", " · VPN") } else { "" };
            choices.push(format!("{}{addr}{vpn}", a.name));
            names.push((a.up && a.ipv4.is_some()).then(|| a.name.clone()));
        }
        let chosen = match &s.intake_adapter {
            None => 0,
            Some(n) => match names.iter().position(|x| x.as_ref() == Some(n)) {
                Some(i) => i,
                None => {
                    choices.push(n.clone());
                    names.push(Some(n.clone()));
                    choices.len() - 1
                }
            },
        };
        let current = s.intake_adapter.clone();
        let picked_names = choices.clone();
        let pick: OnPick<Self> = Rc::new(move |this: &mut Self, i, _, cx| {
            let Some(next) = names.get(i) else { return };
            if i > 0 && next.is_none() {
                // An adapter without an address can't carry Intake: say so instead of a pick
                // that silently does nothing.
                let name = picked_names
                    .get(i)
                    .and_then(|c| c.split(" · ").next())
                    .unwrap_or_default()
                    .to_owned();
                let text = tr(
                    format!("{name} isn't connected: it can be picked once it has an address."),
                    format!("{name} не подключён: его можно выбрать, когда у него появится адрес."),
                );
                this.toast_info(&text, cx);
                return;
            }
            if *next == current {
                return;
            }
            let next = next.clone();
            this.call(
                L(
                    "Couldn't change Intake's adapter",
                    "Не удалось сменить адаптер Приёмной",
                ),
                cx,
                move |b| b.set_intake_adapter(next),
            );
        });
        let adapter_open = self.menus.open == Some("set-intake-adapter");
        let adapter_select = select(
            "set-intake-adapter",
            &choices,
            chosen,
            30.,
            p,
            window,
            cx,
            |this: &mut Self| &mut this.menus,
            pick,
            adapter_open,
        );

        let net = NetworkSettings {
            dht: s.intake_dht,
            utp: s.intake_utp,
            lsd: s.intake_lsd,
            upnp: s.intake_upnp,
        };
        let intake_switches: [(&'static str, bool, &str, &str, NetworkSettings); 4] = [
            (
                "set-in-dht",
                s.intake_dht,
                L("DHT and peer exchange", "DHT и обмен пирами"),
                L(
                    "More peers, and magnet links work without a tracker.",
                    "Больше пиров, magnet-ссылки работают без трекера.",
                ),
                NetworkSettings {
                    dht: !net.dht,
                    ..net
                },
            ),
            (
                "set-in-upnp",
                s.intake_upnp,
                L("UPnP / NAT-PMP port forwarding", "Проброс порта UPnP / NAT-PMP"),
                L(
                    "Asks your router to open the port, so more peers can connect to you.",
                    "Просит роутер открыть порт, чтобы к вам подключалось больше пиров.",
                ),
                NetworkSettings {
                    upnp: !net.upnp,
                    ..net
                },
            ),
            (
                "set-in-lsd",
                s.intake_lsd,
                L(
                    "Peers on your home network (LSD)",
                    "Пиры в домашней сети (LSD)",
                ),
                L(
                    "Finds computers on your local network that have the same torrent.",
                    "Находит компьютеры в вашей сети с той же раздачей.",
                ),
                NetworkSettings {
                    lsd: !net.lsd,
                    ..net
                },
            ),
            (
                "set-in-utp",
                s.intake_utp,
                L("uTP", "uTP"),
                L(
                    "Peer connections over UDP in addition to TCP.",
                    "Соединения с пирами по UDP в дополнение к TCP.",
                ),
                NetworkSettings {
                    utp: !net.utp,
                    ..net
                },
            ),
        ];
        let intake_enc = self.enc_select(Kind::Intake, s.intake_encryption, p, window, cx);

        let status_dot_color = match &snap.link {
            Link::Up { .. } => p.green,
            Link::Waiting { .. } => p.red,
            Link::Starting { .. } => p.amber,
        };
        let status_label = match &snap.link {
            Link::Up {
                adapter, address, ..
            } => format!("{adapter} · {address}"),
            Link::Waiting { .. } => L(
                "Adapter missing — Air stopped",
                "Адаптера нет — Эфир остановлен",
            )
            .to_owned(),
            Link::Starting { .. } => L("Looking for adapter…", "Поиск адаптера…").to_owned(),
        };
        let air_card = div()
            .mb(px(10.))
            .px(px(14.))
            .py(px(11.))
            .rounded(crate::theme::r(10.))
            .bg(status_dot_color.opacity(0.08))
            .border_1()
            .border_color(status_dot_color.opacity(0.28))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(crate::motion::status_dot(7., status_dot_color, up))
                    .child(
                        div()
                            .truncate()
                            .font_family(crate::theme::font_mono())
                            .text_size(crate::theme::fs(12.))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(status_label),
                    ),
            )
            .when_some(s.air_port, |this, port| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .px(px(8.))
                        .py(px(2.))
                        .rounded(crate::theme::r(6.))
                        .bg(p.raise_2)
                        .border_1()
                        .border_color(p.line)
                        .font_family(crate::theme::font_mono())
                        .text_size(crate::theme::fs(11.))
                        .text_color(p.text_2)
                        .child(format!(":{}", port)),
                )
            });

        let tab_bar = ui::seg(p)
            .w_full()
            .mb(px(14.))
            .child(
                ui::seg_item_icon(
                    "set-net-tab-air",
                    "shield-check",
                    L("Air · VPN", "Эфир · VPN"),
                    self.net_tab == NetTab::Air,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.net_tab = NetTab::Air;
                    cx.notify();
                })),
            )
            .child(
                ui::seg_item_icon(
                    "set-net-tab-intake",
                    "globe",
                    L("Intake · Regular", "Приёмная · Сеть"),
                    self.net_tab == NetTab::Intake,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.net_tab = NetTab::Intake;
                    cx.notify();
                })),
            )
            .child(
                ui::seg_item_icon(
                    "set-net-tab-i2p",
                    "waypoints",
                    L("Trackers & I2P", "Трекеры и I2P"),
                    self.net_tab == NetTab::TrackersI2p,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.net_tab = NetTab::TrackersI2p;
                    cx.notify();
                })),
            );

        let air_pane = div()
            .flex()
            .flex_col()
            .child(air_card)
            .child(
                ui::row(p)
                    .child(ui::label(L("Adapter", "Адаптер"), Some((adapter_line.into(), p.text_3)), p))
                    .child(ui::badge_restart(p))
                    .child(
                        btn("set-config", Btn::Ghost, Size::Sm, Some(glyph::DOCUMENT), "config.toml", false, p)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let path = config.clone();
                                this.call(
                                    L("Couldn't open config.toml", "Не удалось открыть config.toml"),
                                    cx,
                                    move |b| b.reveal(&path),
                                );
                            })),
                    ),
            )
            .child(dht_t)
            .child(utp_t)
            .child(
                ui::row(p)
                    .child(ui::label(L("Encryption", "Шифрование"), Some((enc_hint.into(), p.text_3)), p))
                    .child(air_enc),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Port for incoming peers", "Порт для входящих"),
                        Some(port_line),
                        p,
                    ))
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(port_box)
                            .child(set_btn),
                    ),
            )
            .child(ui::row(p).child(ui::label(
                L("Can peers reach Air?", "Достучатся ли пиры до Эфира?"),
                Some((reach_text.into(), if reach_bad { p.amber } else { p.text_3 })),
                p,
            )))
            .child(ui::cs(
                L(
                    "Air never uses the local network: peer discovery there (LSD) and router port forwarding (UPnP) would not go through the adapter.",
                    "Эфир не пользуется локальной сетью: поиск пиров в ней (LSD) и проброс порта на роутере (UPnP) не пошли бы через адаптер.",
                ),
                false,
                p,
            ));

        let intake_up = matches!(snap.intake_link, IntakeLink::Up { .. });
        let intake_card_color = if intake_up {
            p.blue
        } else if matches!(snap.intake_link, IntakeLink::Error { .. }) {
            p.red
        } else {
            p.amber
        };
        let intake_status_label = match &snap.intake_link {
            IntakeLink::Up { listen_port } => {
                let port = listen_port
                    .map(|n| tr(format!(" · port {n}"), format!(" · порт {n}")))
                    .unwrap_or_default();
                tr(
                    format!("Intake session active{port}"),
                    format!("Сессия Приёмной активна{port}"),
                )
            }
            IntakeLink::Error { reason } => reason.clone(),
            IntakeLink::Starting { .. } => L("Starting session…", "Запуск сессии…").to_owned(),
        };
        let intake_card = div()
            .mb(px(10.))
            .px(px(14.))
            .py(px(11.))
            .rounded(crate::theme::r(10.))
            .bg(intake_card_color.opacity(0.08))
            .border_1()
            .border_color(intake_card_color.opacity(0.28))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(crate::motion::status_dot(7., intake_card_color, intake_up))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(crate::theme::font_mono())
                    .text_size(crate::theme::fs(12.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(intake_status_label),
            );
        let forwarding = s.intake_upnp && s.intake_proxy.is_none();
        let mut intake_pane = div()
            .flex()
            .flex_col()
            .child(intake_card)
            .child(ui::row(p).child(ui::label(
                L("Download session", "Сессия загрузок"),
                Some((session.into(), p.text_3)),
                p,
            )))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Network adapter", "Сетевой адаптер"),
                        Some((SharedString::from(adapter_text), adapter_color)),
                        p,
                    ))
                    .child(adapter_select),
            );
        for (id, on, title, text, next) in intake_switches {
            intake_pane = intake_pane.child(ui::toggle_row(
                ui::check_label(
                    id,
                    on,
                    title.to_owned(),
                    Some(text.to_owned().into()),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.call(
                        L(
                            "Couldn't change the download network",
                            "Не удалось изменить сеть загрузок",
                        ),
                        cx,
                        move |b| b.set_network(Kind::Intake, next),
                    );
                })),
                p,
            ));
        }
        intake_pane = intake_pane
            .child(self.net_router_row(forwarding, p))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Encryption", "Шифрование"),
                        Some((enc_hint.into(), p.text_3)),
                        p,
                    ))
                    .child(intake_enc),
            )
            .child(ui::cs(
                L(
                    "Each switch restarts the download session; downloads pick up where they were.",
                    "Каждый переключатель перезапускает сессию загрузок; загрузки продолжатся с того же места.",
                ),
                false,
                p,
            ));

        let trackers_i2p_pane = div()
            .flex()
            .flex_col()
            .child(self.net_blocks(p, window, cx))
            .child(self.i2p_block(p, window, cx));

        div()
            .flex()
            .flex_col()
            .child(tab_bar)
            .child(match self.net_tab {
                NetTab::Air => air_pane,
                NetTab::Intake => intake_pane,
                NetTab::TrackersI2p => trackers_i2p_pane,
            })
    }

    /// "Set" (or Enter in the box): fixes Air's port and empties the box; a port out of range
    /// stays in the box with the error under the row.
    pub(super) fn set_air_port(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let text = self.text_of(Key::AirPort, cx);
        if text.trim().is_empty() {
            return;
        }
        let Some(n) = super::air_port(&text) else {
            let e = L("A port from 1 to 65535.", "Порт от 1 до 65535.");
            self.set_error(Key::AirPort, Some(e.to_owned()), cx);
            return;
        };
        self.set_error(Key::AirPort, None, cx);
        let intake = s.intake_port;
        let what = L("Couldn't change the port", "Не удалось сменить порт");
        self.call(what, cx, move |b| b.set_ports(Some(n), intake));
        if let Some(f) = self.fields.get(&Key::AirPort) {
            f.state.update(cx, |s, cx| s.set_value("", window, cx));
        }
        cx.notify();
    }
}
