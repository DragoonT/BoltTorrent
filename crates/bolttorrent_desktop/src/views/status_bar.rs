//! The status bar (components/StatusBar.tsx): the session at a glance, like rqbit's footer:
//! speeds, peers, connections, DHT, session totals, uptime, the speed limits and the Log
//! button, 30 px high. The session numbers come from `session_stats()` every 2 s; the view asks
//! for them itself, as the React footer does.

use std::time::Duration;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    App, AsyncApp, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{ConnStat, Link, SessionStats, SpeedMode},
    format::{bytes, duration, speed},
    i18n::{L, Lang, lang},
    model::{AppModel, SettingsSection},
    theme::{self, glyph, size},
    views::tablo::anim::pressed,
};

/// Below this window width the optional parts go (`.sb-opt` of app.css).
const NARROW: f32 = 1000.;

pub struct StatusBarView {
    model: Entity<AppModel>,
    stats: Option<SessionStats>,
}

impl StatusBarView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        let backend = model.read(cx).backend();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                // A failed call just leaves the last numbers (React: `() => {}`).
                if let Ok(s) = backend.session_stats().await {
                    let alive = this.update(cx, |v, cx| {
                        if v.stats.as_ref() != Some(&s) {
                            v.stats = Some(s);
                            cx.notify();
                        }
                    });
                    if alive.is_err() {
                        break;
                    }
                }
                cx.background_executor().timer(Duration::from_secs(2)).await;
            }
        })
        .detach();
        Self { model, stats: None }
    }
}

fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui_kit::AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

/// One part of the bar with its tooltip.
fn part(id: &'static str, hint: String) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .tooltip(tip(hint))
}

/// Tablo has no rules between the parts, only air.
fn sep(_: &theme::Palette) -> gpui_kit::Div {
    div().w(px(4.)).flex_shrink_0()
}

fn kib(n: u32) -> String {
    match lang() {
        Lang::En => format!("{n} KiB/s"),
        Lang::Ru => format!("{n} КиБ/с"),
    }
}

fn conn(c: &ConnStat) -> String {
    if c.attempts == 0 {
        return "—".to_owned();
    }
    match lang() {
        Lang::En => format!("{} of {}", c.successes, c.attempts),
        Lang::Ru => format!("{} из {}", c.successes, c.attempts),
    }
}

impl Render for StatusBarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _prof = crate::prof::probe("status_bar");
        let p = theme::colors(cx);
        let wide = window.viewport_size().width >= px(NARROW);
        let m = self.model.read(cx);
        let snap = m.snap.as_deref();
        let (down, up) = snap.map_or((0, 0), |s| (s.down_bps, s.up_bps));
        let up_link =
            snap.is_some_and(|s| matches!(s.link, Link::Up { .. }) || s.intake_link.is_up());
        let settings = snap.map(|s| s.settings.clone());
        let ru = lang() == Lang::Ru;

        // Cached by the window, laid out on its own: the whole width of the box it was given.
        let mut bar = div()
            .w_full()
            .h(px(size::STATUS_BAR))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(14.))
            .pl(px(16.))
            .pr(px(10.))
            .border_t_1()
            .border_color(p.line)
            .text_size(theme::fs(11.5))
            .text_color(p.text_3)
            .whitespace_nowrap()
            .overflow_hidden()
            .child(
                part("sb-down", L("Download now", "Приём сейчас").to_owned())
                    .when(down > 0, |this| this.text_color(p.text_2))
                    .child(theme::icon_inherit(glyph::DOWN, 11.))
                    .child(speed(down)),
            )
            .child(
                part("sb-up", L("Upload now", "Отдача сейчас").to_owned())
                    .when(up > 0, |this| this.text_color(p.text_2))
                    .child(theme::icon_inherit(glyph::UP, 11.))
                    .child(speed(up)),
            )
            .child(sep(&p));

        if let Some(st) = &self.stats {
            let peers_tip = if ru {
                format!(
                    "Подключены {}, подключаются {}, ждут {}, отвалились {}, известны {}",
                    st.peers_live,
                    st.peers_connecting,
                    st.peers_queued,
                    st.peers_dead,
                    st.peers_seen
                )
            } else {
                format!(
                    "Connected {}, connecting {}, waiting {}, dropped {}, known {}",
                    st.peers_live,
                    st.peers_connecting,
                    st.peers_queued,
                    st.peers_dead,
                    st.peers_seen
                )
            };
            let mut peers = format!("{} {}", L("peers", "пиры"), st.peers_live);
            if st.peers_connecting > 0 {
                peers.push_str(&if ru {
                    format!(" · подключаются {}", st.peers_connecting)
                } else {
                    format!(" · connecting {}", st.peers_connecting)
                });
            }
            bar = bar.child(
                part("sb-peers", peers_tip)
                    .child(theme::icon_inherit(glyph::PEOPLE, 11.))
                    .child(peers),
            );
            if wide {
                let utp = settings.as_ref().is_some_and(|s| s.utp);
                let mut tcp = format!("TCP {}", conn(&st.tcp));
                if utp {
                    tcp.push_str(&format!(" · uTP {}", conn(&st.utp)));
                }
                let dht = match (&st.dht, ru) {
                    (Some(d), false) => format!("DHT {} nodes", d.nodes),
                    (Some(d), true) => format!("DHT {} узлов", d.nodes),
                    (None, _) => L("DHT off", "DHT выкл").to_owned(),
                };
                let session = format!(
                    "{} ↓ {} ↑ {}",
                    L("session", "за сессию"),
                    bytes(st.downloaded_bytes),
                    bytes(st.uploaded_bytes)
                );
                let hover_bg = p.raise_2;
                let hover_fg = p.text;
                let press = pressed(hover_bg, hover_fg);
                bar = bar
                    .child(sep(&p))
                    .child(
                        part(
                            "sb-conn",
                            L(
                                "Successful connections out of attempts (click to open Network settings)",
                                "Удачные соединения из попыток (нажмите, чтобы открыть настройки сети)",
                            )
                            .to_owned(),
                        )
                        .px(px(6.))
                        .h(px(22.))
                        .rounded(theme::r(4.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                        .active(move |s| s.bg(press).text_color(hover_fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |m, cx| {
                                m.open_settings(true, Some(SettingsSection::Network), cx)
                            });
                        }))
                        .child(tcp),
                    )
                    .child(
                        part(
                            "sb-dht",
                            L(
                                "DHT nodes in the table (click to open Network settings)",
                                "Узлы DHT в таблице (нажмите, чтобы открыть настройки сети)",
                            )
                            .to_owned(),
                        )
                        .px(px(6.))
                        .h(px(22.))
                        .rounded(theme::r(4.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                        .active(move |s| s.bg(press).text_color(hover_fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |m, cx| {
                                m.open_settings(true, Some(SettingsSection::Network), cx)
                            });
                        }))
                        .child(theme::icon_inherit(glyph::GLOBE, 11.))
                        .child(dht),
                    )
                    .child(sep(&p))
                    .child(
                        part(
                            "sb-session",
                            L("During this session", "За время текущей сессии").to_owned(),
                        )
                        .child(session),
                    );
            }
            if up_link {
                bar = bar.child(
                    part(
                        "sb-uptime",
                        L("Time since the sessions started", "Сколько идут сессии").to_owned(),
                    )
                    .child(theme::icon_inherit(glyph::CLOCK, 11.))
                    .child(format!(
                        "{} {}",
                        L("up", "сессия"),
                        duration(st.uptime_secs)
                    )),
                );
            }
        }

        bar = bar.child(div().flex_1());

        let limits = settings.as_ref().filter(|s| {
            s.download_limit_kib.is_some()
                || s.upload_limit_kib.is_some()
                || s.speed_mode == SpeedMode::Quiet
        });
        if let (Some(s), true) = (limits, wide) {
            let down = s
                .download_limit_kib
                .map_or_else(|| L("none", "нет").to_owned(), kib);
            let up = if s.speed_mode == SpeedMode::Quiet {
                let q = speed(s.quiet_upload_bps);
                if ru {
                    format!("тихо, {q}")
                } else {
                    format!("quiet, {q}")
                }
            } else {
                s.upload_limit_kib
                    .map_or_else(|| L("none", "нет").to_owned(), kib)
            };
            let amber_hover = p.amber.opacity(0.14);
            let amber_press = pressed(amber_hover, p.amber);
            bar = bar.child(
                part(
                    "sb-limits",
                    L(
                        "Speed limits are in Settings, under Speed (click to open)",
                        "Пределы скорости — в настройках, раздел «Скорость» (нажмите, чтобы открыть)",
                    )
                    .to_owned(),
                )
                .px(px(6.))
                .h(px(22.))
                .rounded(theme::r(4.))
                .text_color(p.amber)
                .cursor_pointer()
                .hover(move |s| s.bg(amber_hover))
                .active(move |s| s.bg(amber_press))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| {
                        m.open_settings(true, Some(SettingsSection::Speed), cx)
                    });
                }))
                .child(theme::svg_icon("gauge", 11., p.amber))
                .child(format!("{}: ↓ {down} · ↑ {up}", L("limits", "пределы"))),
            );
        }

        let (hover_bg, hover_fg) = (p.raise_2, p.text);
        let press = pressed(hover_bg, hover_fg);
        bar.child(
            div()
                .id("sb-log")
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(6.))
                .h(px(24.))
                .px_2()
                .rounded(theme::r(5.))
                .text_color(p.text_2)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                .active(move |s| s.bg(press).text_color(hover_fg))
                .child(theme::icon_inherit(glyph::LOGS, 11.))
                .child(L("Log", "Журнал"))
                .tooltip(tip(L("App log (Ctrl+L)", "Журнал программы (Ctrl+L)")))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.open_logs(true, cx));
                })),
        )
    }
}
