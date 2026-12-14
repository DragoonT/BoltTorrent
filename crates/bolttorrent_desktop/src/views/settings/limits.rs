//! qBittorrent 5.3 parity in Speed and Connections: the Quiet mode's own limits, what the rate
//! limits apply to, upload slots and requests per peer, the overall queue cap, slow torrents,
//! the inactive seeding time, what happens at the share limits and "match all".

use gpui_kit::{
    Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};

use super::{Key, Num, SettingsView, carry, defaults, fmt_num, tr, ui};
use crate::{
    api::{EngineSettings, PeerRules, ShareAction, ShareSettings},
    format::speed,
    i18n::{L, Lang, lang},
    theme::Palette,
};

/// The number boxes of this module.
pub(super) fn owns(key: Key) -> bool {
    matches!(
        key,
        Key::AltUp
            | Key::AltDown
            | Key::Inactive
            | Key::MaxActive
            | Key::SlowDown
            | Key::SlowUp
            | Key::SlowSecs
            | Key::Slots
            | Key::SlotsTorrent
            | Key::PeerRequests
    )
}

/// The saved value behind one of this module's boxes.
pub(super) fn value(key: Key, s: &EngineSettings) -> Option<u32> {
    match key {
        Key::AltUp => s.alt.up_kib,
        Key::AltDown => s.alt.down_kib,
        Key::Inactive => s.share.inactive_mins,
        Key::MaxActive => s.share.max_active_torrents,
        Key::SlowDown => Some(s.share.slow_down_kib),
        Key::SlowUp => Some(s.share.slow_up_kib),
        Key::SlowSecs => Some(s.share.slow_secs),
        Key::Slots => s.rules.upload_slots,
        Key::SlotsTorrent => s.rules.upload_slots_per_torrent,
        Key::PeerRequests => s.rules.max_peer_requests,
        _ => None,
    }
}

/// (min, max, what to say outside the range) of one of this module's boxes.
pub(super) fn spec(key: Key) -> (u32, u32, String) {
    let whole = |max: u32, empty: (&str, &str)| match lang() {
        Lang::En => format!(
            "Enter a whole number from 1 to {}, or leave it empty {}.",
            fmt_num(max as u64),
            empty.0
        ),
        Lang::Ru => format!(
            "Целое число от 1 до {}, или пусто — {}.",
            fmt_num(max as u64),
            empty.1
        ),
    };
    let none = ("for no limit", "без предела");
    let default = ("for the default", "по умолчанию");
    match key {
        Key::Inactive => (
            1,
            525_600,
            match lang() {
                Lang::En => format!(
                    "Enter whole minutes from 1 to {} (a year), or leave it empty.",
                    fmt_num(525_600)
                ),
                Lang::Ru => format!(
                    "Целое число минут от 1 до {} (год), или пусто.",
                    fmt_num(525_600)
                ),
            },
        ),
        Key::MaxActive | Key::Slots | Key::SlotsTorrent => (1, 10_000, whole(10_000, none)),
        Key::PeerRequests => (1, 100_000, whole(100_000, none)),
        Key::SlowDown | Key::SlowUp => (1, 100_000, whole(100_000, default)),
        Key::SlowSecs => (1, 86_400, whole(86_400, default)),
        // AltUp, AltDown: KB/s from 16, like every speed box.
        _ => (
            16,
            10_000_000,
            L(
                "Enter a whole number of KB/s from 16 up, or leave it empty.",
                "Целое число КБ/с от 16, или пусто.",
            )
            .to_owned(),
        ),
    }
}

impl SettingsView {
    /// Saves one of this module's boxes.
    pub(super) fn save_limit_number(&mut self, key: Key, v: Option<u32>, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let defaults = ShareSettings::default();
        match key {
            Key::AltUp | Key::AltDown => {
                let (up, down) = if key == Key::AltUp {
                    (v, s.alt.down_kib)
                } else {
                    (s.alt.up_kib, v)
                };
                let what = L(
                    "Couldn't change the Quiet mode's limits",
                    "Не удалось сменить пределы режима «Тихо»",
                );
                self.call(what, cx, move |b| b.set_alt_limits(up, down));
                let (old_up, old_down) = (s.alt.up_kib, s.alt.down_kib);
                self.saved(
                    move |this, cx| {
                        this.call(what, cx, move |b| b.set_alt_limits(old_up, old_down))
                    },
                    cx,
                );
            }
            Key::Inactive => self.save_share(cx, |x| x.inactive_mins = v),
            Key::MaxActive => self.save_share(cx, |x| x.max_active_torrents = v),
            Key::SlowDown => self.save_share(cx, |x| {
                x.slow_down_kib = v.unwrap_or(defaults.slow_down_kib)
            }),
            Key::SlowUp => {
                self.save_share(cx, |x| x.slow_up_kib = v.unwrap_or(defaults.slow_up_kib))
            }
            Key::SlowSecs => self.save_share(cx, |x| x.slow_secs = v.unwrap_or(defaults.slow_secs)),
            Key::Slots => self.save_rules(cx, |r| r.upload_slots = v),
            Key::SlotsTorrent => self.save_rules(cx, |r| r.upload_slots_per_torrent = v),
            Key::PeerRequests => self.save_rules(cx, |r| r.max_peer_requests = v),
            _ => {}
        }
    }

    /// The share settings as they are now, with some changed («Отменить» puts the fields that
    /// changed back).
    pub(super) fn save_share(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut ShareSettings),
    ) {
        let Some(s) = self.engine(cx) else { return };
        let mut share = s.share.clone();
        edit(&mut share);
        if share == s.share {
            return;
        }
        self.send_share(s.share, share, cx);
    }

    fn send_share(&mut self, old: ShareSettings, new: ShareSettings, cx: &mut Context<Self>) {
        let next = new.clone();
        self.call(
            L(
                "Couldn't change the share limits",
                "Не удалось сменить пределы раздачи",
            ),
            cx,
            move |b| b.set_share_settings(next),
        );
        self.saved(
            move |this, cx| this.save_share(cx, move |x| *x = carry(x, &new, &old)),
            cx,
        );
    }

    /// The peer rules as they are now, with some changed («Отменить» puts the fields that
    /// changed back).
    pub(super) fn save_rules(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut PeerRules)) {
        let Some(s) = self.engine(cx) else { return };
        let mut rules = s.rules.clone();
        edit(&mut rules);
        if rules == s.rules {
            return;
        }
        self.send_rules(s.rules, rules, cx);
    }

    fn send_rules(&mut self, old: PeerRules, new: PeerRules, cx: &mut Context<Self>) {
        let next = new.clone();
        self.call(
            L(
                "Couldn't change the connection rules",
                "Не удалось сменить правила соединений",
            ),
            cx,
            move |b| b.set_peer_rules(next),
        );
        self.saved(
            move |this, cx| this.save_rules(cx, move |r| *r = carry(r, &new, &old)),
            cx,
        );
    }

    /// *Deprecated: use `ui::switch_row`.* A switch row that flips one thing.
    #[allow(clippy::too_many_arguments)]
    fn switch_row(
        &mut self,
        id: &'static str,
        on: bool,
        title: &str,
        text: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
        flip: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Div {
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
            .on_click(cx.listener(move |this, _, _, cx| flip(this, cx))),
            p,
        )
    }

    // ---- Speed -------------------------------------------------------------------------------

    /// The Quiet mode's own upload and download limits (qBittorrent's alternative limits).
    pub(super) fn quiet_rows(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let file_value = speed(s.quiet_upload_bps);
        let up_empty = (s.quiet_upload_bps / 1024).to_string();
        let down_empty = s.download_limit_kib.map_or_else(
            || L("no limit", "без предела").to_owned(),
            |k| k.to_string(),
        );
        let up_hint = SharedString::from(tr(
            format!(
                "Quiet mode is the alternative speed: switch it in the status bar. Empty means the value from the settings file ({file_value})."
            ),
            format!(
                "«Тихо» — запасная скорость, она включается в строке состояния. Пусто — значение из файла настроек ({file_value})."
            ),
        ));
        div()
            .flex()
            .flex_col()
            .child(self.number_row(
                Key::AltUp,
                L("Upload in Quiet mode", "Отдача в режиме «Тихо»"),
                up_hint,
                s.alt.up_kib,
                L("KB/s", "КБ/с"),
                &up_empty,
                p,
                window,
                cx,
            ))
            .child(
                self.number_row(
                    Key::AltDown,
                    L("Download in Quiet mode", "Загрузка в режиме «Тихо»"),
                    L(
                        "Empty means the same as in Full mode.",
                        "Пусто — как в режиме «Полная».",
                    )
                    .into(),
                    s.alt.down_kib,
                    L("KB/s", "КБ/с"),
                    &down_empty,
                    p,
                    window,
                    cx,
                ),
            )
    }

    /// What the rate limits apply to (qBittorrent's "Rate Limits Settings").
    pub(super) fn rate_rules(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let r = s.rules.clone();
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("The limits apply to", "Пределы действуют на"), false, p))
            .child(self.switch_row(
                "set-rule-utp",
                r.limit_utp,
                L("Connections over uTP", "Соединения по uTP"),
                L(
                    "Off: peers over uTP are not limited.",
                    "Выключено — пиры по uTP не ограничиваются.",
                ),
                p,
                window,
                cx,
                |this, cx| this.save_rules(cx, |r| r.limit_utp = !r.limit_utp),
            ))
            .child(self.switch_row(
                "set-rule-lan",
                r.limit_lan,
                L("Peers on the local network", "Пиров в локальной сети"),
                L(
                    "Off: peers with local addresses (192.168.x.x, 10.x.x.x and the like) are not limited. Air's limits always apply: its peers come through the VPN and can look local.",
                    "Выключено — пиры с локальными адресами (192.168.x.x, 10.x.x.x и подобными) не ограничиваются. В Эфире пределы действуют всегда: его пиры приходят через VPN и могут выглядеть локальными.",
                ),
                p,
                window,
                cx,
                |this, cx| this.save_rules(cx, |r| r.limit_lan = !r.limit_lan),
            ))
            .child(self.switch_row(
                "set-rule-overhead",
                r.limit_overhead,
                L("Protocol overhead", "Служебные данные протокола"),
                L(
                    "On: the headers of data blocks and of requests count against the limits too.",
                    "Включено — заголовки блоков и запросов тоже идут в счёт пределов.",
                ),
                p,
                window,
                cx,
                |this, cx| this.save_rules(cx, |r| r.limit_overhead = !r.limit_overhead),
            ))
    }

    /// Quick choices of the schedule's days, next to the days themselves.
    pub(super) fn day_presets(&mut self, days: &[u8], p: &Palette, cx: &mut Context<Self>) -> Div {
        let presets: [(&str, &str, Vec<u8>); 3] = [
            ("every", L("Every day", "Каждый день"), (0..7).collect()),
            ("weekdays", L("Weekdays", "Будни"), vec![1, 2, 3, 4, 5]),
            ("weekends", L("Weekends", "Выходные"), vec![0, 6]),
        ];
        let mut row = div().flex_shrink_0().flex().gap(px(4.));
        for (id, label, set) in presets {
            let on = days == set.as_slice();
            row = row.child(
                ui::chip(format!("set-days-{id}"), label, on, p).when(!on, |c| {
                    c.on_click(cx.listener(move |this, _, _, cx| {
                        let set = set.clone();
                        this.edit_app(cx, move |a| a.schedule.days = set);
                    }))
                }),
            );
        }
        ui::row(p)
            .child(ui::label(
                L("Quick choice", "Быстрый выбор"),
                Some((
                    L(
                        "Or pick the days one by one above.",
                        "Или отметьте дни по одному выше.",
                    )
                    .into(),
                    p.text_3,
                )),
                p,
            ))
            .child(row)
    }

    // ---- Connections -------------------------------------------------------------------------

    /// Upload slots and requests per peer: rows of «Пиры и слоты».
    pub(super) fn slot_rows(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        let d = &defaults::engine().rules;
        vec![
            self.num_row(
                Num::new(
                    Key::Slots,
                    L("Upload slots, all torrents", "Слотов отдачи на все раздачи"),
                    s.rules.upload_slots,
                )
                .hint(L(
                    "Peers that get data from us at once; the others wait their turn. Empty means every peer that asks.",
                    "Скольким пирам отдавать одновременно, остальные ждут своей очереди. Пусто — всем, кто просит.",
                ))
                .default(d.upload_slots),
                p,
                window,
                cx,
            ),
            self.num_row(
                Num::new(
                    Key::SlotsTorrent,
                    L("Upload slots per torrent", "Слотов отдачи на раздачу"),
                    s.rules.upload_slots_per_torrent,
                )
                .hint(L(
                    "The same for each torrent. Empty means no limit.",
                    "То же для каждой раздачи. Пусто — без предела.",
                ))
                .default(d.upload_slots_per_torrent),
                p,
                window,
                cx,
            ),
            self.num_row(
                Num::new(
                    Key::PeerRequests,
                    L("Requests from one peer", "Запросов от одного пира"),
                    s.rules.max_peer_requests,
                )
                .hint(L(
                    "Blocks one peer may ask for at once; more are dropped. Empty means no limit.",
                    "Сколько блоков один пир может запросить разом, лишние отбрасываются. Пусто — без предела.",
                ))
                .default(d.max_peer_requests),
                p,
                window,
                cx,
            ),
        ]
    }

    /// The overall queue cap and the slow-torrent exemption with its thresholds (after
    /// «Качать одновременно»).
    pub(super) fn queue_extras(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        let share = s.share.clone();
        let d = defaults::engine().share.clone();
        let slow = share.skip_slow;
        vec![
            self.num_row(
                Num::new(
                    Key::MaxActive,
                    L("Torrents at once, in all", "Всего одновременно"),
                    share.max_active_torrents,
                )
                .hint(L(
                    "Downloads and seeding together, in addition to the limits for each. Empty means no limit.",
                    "Загрузки и раздачи вместе — в дополнение к отдельным пределам. Пусто — без предела.",
                ))
                .default(d.max_active_torrents),
                p,
                window,
                cx,
            ),
            ui::switch_row(
                "set-slow",
                slow,
                L("Don't count slow torrents", "Не учитывать медленные"),
                p,
                window,
                cx,
            )
            .hint(L(
                "A torrent slower than both rates below for longer than the time below takes no place in the queue, and the next one starts.",
                "Раздача медленнее обоих порогов ниже дольше заданного времени не занимает место в очереди — запускается следующая.",
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_share(cx, |x| x.skip_slow = !x.skip_slow)
            }))
            .changed(
                slow != d.skip_slow,
                cx.listener(move |this, _, _, cx| {
                    this.save_share(cx, move |x| x.skip_slow = d.skip_slow)
                }),
            ),
            self.num_row(
                Num::new(
                    Key::SlowDown,
                    L("Download below", "Загрузка ниже"),
                    Some(share.slow_down_kib),
                )
                .hint(L("Empty means 2 KB/s.", "Пусто — 2 КБ/с."))
                .unit(L("KB/s", "КБ/с"))
                .empty("2")
                .sub(slow)
                .default(Some(d.slow_down_kib)),
                p,
                window,
                cx,
            ),
            self.num_row(
                Num::new(
                    Key::SlowUp,
                    L("Upload below", "Отдача ниже"),
                    Some(share.slow_up_kib),
                )
                .hint(L("Empty means 2 KB/s.", "Пусто — 2 КБ/с."))
                .unit(L("KB/s", "КБ/с"))
                .empty("2")
                .sub(slow)
                .default(Some(d.slow_up_kib)),
                p,
                window,
                cx,
            ),
            self.num_row(
                Num::new(
                    Key::SlowSecs,
                    L("For longer than", "Дольше чем"),
                    Some(share.slow_secs),
                )
                .hint(L("Empty means a minute.", "Пусто — минута."))
                .unit(L("s", "с"))
                .empty("60")
                .sub(slow)
                .default(Some(d.slow_secs)),
                p,
                window,
                cx,
            ),
        ]
    }

    /// The idle time, the action at the limits, "match all" and whether finished downloads
    /// connect out: the last rows of «Раздача после загрузки».
    pub(super) fn share_rows(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        let share = s.share.clone();
        let d = defaults::engine();
        let (ds, dr) = (d.share.clone(), d.rules.clone());
        let action = ui::choice(
            "set-share-action",
            &[
                (ShareAction::Stop, L("Stop", "Остановить")),
                (ShareAction::Remove, L("Remove", "Убрать")),
                (ShareAction::RemoveWithFiles, L("With files", "С файлами")),
                (ShareAction::SuperSeed, L("Super seed", "Суперсид")),
            ],
            share.action,
            p,
            |a| Box::new(cx.listener(move |this, _, _, cx| this.save_share(cx, move |x| x.action = a))),
        );
        let outgoing = s.rules.seeding_outgoing;
        vec![
            self.num_row(
                Num::new(
                    Key::Inactive,
                    L("Stop when idle for", "Остановить при простое"),
                    share.inactive_mins,
                )
                .hint(L(
                    "Minutes seeding without uploading anything, or the limits above, whichever comes first. Empty means off.",
                    "Минут, за которые ничего не отдано, или пределы выше — что наступит раньше. Пусто — выключено.",
                ))
                .unit(L("min", "мин"))
                .empty(L("off", "выключено"))
                .default(ds.inactive_mins),
                p,
                window,
                cx,
            ),
            ui::Row::new("set-share-action-row", L("At the limits", "На пределе"))
                .hint(L(
                    "What happens to a finished download at its limits. A torrent can choose otherwise in its Options. Air is never removed.",
                    "Что делать с готовой загрузкой на её пределах. Своё действие можно выбрать в параметрах раздачи. Эфир никогда не удаляется.",
                ))
                .control(action)
                .changed(
                    share.action != ds.action,
                    cx.listener(move |this, _, _, cx| {
                        this.save_share(cx, move |x| x.action = ds.action)
                    }),
                ),
            ui::switch_row(
                "set-share-all",
                share.match_all,
                L("Only when every limit is reached", "Только когда достигнуты все пределы"),
                p,
                window,
                cx,
            )
            .hint(L(
                "Off: the first limit reached is enough. On: the ratio, the seeding time and the idle time that are set must all be reached.",
                "Выключено — хватает первого достигнутого предела. Включено — нужны все заданные: рейтинг, время раздачи и простой.",
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_share(cx, |x| x.match_all = !x.match_all)
            }))
            .changed(
                share.match_all != d.share.match_all,
                cx.listener(move |this, _, _, cx| {
                    this.save_share(cx, |x| x.match_all = defaults::engine().share.match_all)
                }),
            ),
            ui::switch_row(
                "set-seed-out",
                outgoing,
                L("Finished downloads connect to peers", "Готовые загрузки сами подключаются к пирам"),
                p,
                window,
                cx,
            )
            .hint(L(
                "Off: Intake's finished downloads only take incoming connections. Air always connects: behind its adapter it would find almost no peers otherwise.",
                "Выключено — готовые загрузки Приёмной только принимают входящие соединения. Эфир подключается всегда: за своим адаптером он иначе почти не найдёт пиров.",
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_rules(cx, |r| r.seeding_outgoing = !r.seeding_outgoing)
            }))
            .changed(
                outgoing != dr.seeding_outgoing,
                cx.listener(move |this, _, _, cx| {
                    this.save_rules(cx, move |r| r.seeding_outgoing = dr.seeding_outgoing)
                }),
            ),
        ]
    }
}
