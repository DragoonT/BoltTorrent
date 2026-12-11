//! Speed (the caps of the full mode, the quiet cap, the way to the schedule), Schedule (other
//! caps at a time of the week) and Connections (peer caps, the seeding queue and time).

use gpui_kit::{
    Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};

use super::{Key, SettingsView, tr, ui};
use crate::{
    api::{AppSettings, EngineSettings},
    format::{speed, weekday_short},
    i18n::L,
    model::SettingsSection,
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn},
};

impl SettingsView {
    pub(super) fn speed(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let quiet = speed(s.quiet_upload_bps);
        let sch = &app.schedule;
        let sch_line = if sch.enabled {
            tr(
                format!("On: other limits from {} to {}.", sch.from, sch.to),
                format!("Включены: другие пределы с {} до {}.", sch.from, sch.to),
            )
        } else {
            L("Off.", "Выключены.").to_owned()
        };
        div()
            .flex()
            .flex_col()
            .child(self.limit_row(
                Key::Up,
                L("Upload in Full mode", "Отдача в режиме «Полная»"),
                L(
                    "Empty means no limit. Quiet mode in Air always caps upload at its own value.",
                    "Пусто — без предела. Режим «Тихо» в Эфире всегда ограничивает отдачу своим значением.",
                ),
                s.upload_limit_kib,
                p,
                window,
                cx,
            ))
            .child(self.limit_row(
                Key::Down,
                L("Download", "Загрузка"),
                L(
                    "Empty means no limit. Applies to all Intake downloads together.",
                    "Пусто — без предела. Действует на все загрузки Приёмной сразу.",
                ),
                s.download_limit_kib,
                p,
                window,
                cx,
            ))
            .child(ui::row(p).child(ui::label(
                L("Quiet mode", "Режим «Тихо»"),
                Some((
                    tr(
                        format!("Upload at most {quiet}. It is changed in the settings file (the config.toml button in Network) and applies after a restart."),
                        format!("Отдача не больше {quiet}. Значение меняется в файле настроек (кнопка «config.toml» в разделе «Сеть») и действует после перезапуска."),
                    )
                    .into(),
                    p.text_3,
                )),
                p,
            )))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Speed limits on a schedule", "Пределы по расписанию"),
                        Some((sch_line.into(), p.text_3)),
                        p,
                    ))
                    .child(
                        btn(
                            "set-sch-open",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::CLOCK),
                            L("Set up…", "Настроить…"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.go(SettingsSection::Schedule, window, cx)
                        })),
                    ),
            )
    }

    pub(super) fn schedule(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let s = app.schedule.clone();
        let time_line = if s.from > s.to {
            tr(
                format!("Overnight: from {} until {} the next day.", s.from, s.to),
                format!("Через полночь: с {} до {} следующего дня.", s.from, s.to),
            )
        } else {
            L(
                "If it ends earlier than it starts, it runs overnight.",
                "Если конец раньше начала, время идёт через полночь.",
            )
            .to_owned()
        };
        let days_line = if s.days.is_empty() {
            (
                SharedString::from(L(
                    "Choose at least one day, or the schedule never starts.",
                    "Выберите хотя бы один день, иначе расписание не включится.",
                )),
                p.red,
            )
        } else {
            (
                SharedString::from(L(
                    "The time starts on the days you choose.",
                    "Время начинается в выбранные дни.",
                )),
                p.text_3,
            )
        };
        let from = self.time_field(Key::SchFrom, L("from", "с"), &s.from, p, window, cx);
        let to = self.time_field(Key::SchTo, L("to", "до"), &s.to, p, window, cx);
        // The week starts on Monday in both languages; 0 is Sunday.
        let mut days = div().flex_shrink_0().flex().gap(px(4.));
        for d in [1u8, 2, 3, 4, 5, 6, 0] {
            let on = s.days.contains(&d);
            days = days.child(
                ui::chip(format!("set-day-{d}"), weekday_short(d as usize), on, p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.edit_app(cx, |a| {
                            let days = &mut a.schedule.days;
                            if on {
                                days.retain(|x| *x != d);
                            } else {
                                days.push(d);
                                days.sort_unstable();
                            }
                        })
                    }),
                ),
            );
        }
        let rows = div()
            .flex()
            .flex_col()
            .when(!s.enabled, |this| this.opacity(0.6))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Time", "Время"),
                        Some((time_line.into(), p.text_3)),
                        p,
                    ))
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(from)
                            .child(to),
                    ),
            )
            .child(
                ui::row(p)
                    .child(ui::label(L("Days", "Дни"), Some(days_line), p))
                    .child(days),
            )
            .child(self.limit_row(
                Key::SchUp,
                L("Upload at that time", "Отдача в это время"),
                L("Empty means no limit.", "Пусто — без предела."),
                s.up_kib,
                p,
                window,
                cx,
            ))
            .child(self.limit_row(
                Key::SchDown,
                L("Download at that time", "Загрузка в это время"),
                L("Empty means no limit.", "Пусто — без предела."),
                s.down_kib,
                p,
                window,
                cx,
            ));
        div()
            .flex()
            .flex_col()
            .child(ui::toggle_row(
                ui::check_label(
                    "set-sch-on",
                    s.enabled,
                    L(
                        "Other speed limits on a schedule",
                        "Другие пределы скорости по расписанию",
                    ),
                    Some(
                        L(
                            "At the time below, these limits replace the ones in Speed. Quiet mode in Air still caps upload at its own value.",
                            "В это время пределы ниже заменяют заданные в разделе «Скорость». Режим «Тихо» в Эфире по-прежнему ограничивает отдачу своим значением.",
                        )
                        .to_owned()
                        .into(),
                    ),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.schedule.enabled = !a.schedule.enabled)
                })),
                p,
            ))
            .child(rows)
    }

    /// `TimeField`: "HH:MM" next to its label, saved when the box loses the focus.
    fn time_field(
        &mut self,
        key: Key,
        label: &str,
        value: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (boxed, _) = self.input(
            key,
            Some(value.to_owned()),
            "00:00",
            false,
            Some(118.),
            32.,
            p,
            window,
            cx,
        );
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(crate::theme::fs(12.))
            .text_color(p.text_3)
            .child(label.to_owned())
            .child(boxed)
    }

    /// "Seed up to": the ratio new downloads seed to (Tablo's side panel sets the same).
    fn default_ratio_row(
        &mut self,
        limit: Option<f32>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let choices: [(Option<f32>, &str); 5] = [
            (Some(1.0), L("1.0×", "1,0×")),
            (Some(1.5), L("1.5×", "1,5×")),
            (Some(2.0), L("2.0×", "2,0×")),
            (Some(3.0), L("3.0×", "3,0×")),
            (None, "∞"),
        ];
        let same = |a: Option<f32>, b: Option<f32>| match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() < 0.01,
            (None, None) => true,
            _ => false,
        };
        let mut seg = ui::seg(p);
        for (i, (r, label)) in choices.into_iter().enumerate() {
            let on = same(r, limit);
            seg = seg.child(
                ui::seg_item(SharedString::from(format!("set-ratio-{i}")), label, on, p).when(
                    !on,
                    |b| {
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.call(
                                L(
                                    "Couldn't change the ratio limit",
                                    "Не удалось сменить предел раздачи",
                                ),
                                cx,
                                move |b| b.set_default_ratio(r),
                            );
                        }))
                    },
                ),
            );
        }
        ui::row(p)
            .child(ui::label(
                L("Seed up to", "Раздавать до"),
                Some((
                    L(
                        "How much a new download sends before it stops; ∞ never stops. A torrent's own limit is in its details.",
                        "Сколько новая загрузка отдаст, прежде чем остановиться; ∞ — без остановки. Свой предел — в подробностях раздачи.",
                    )
                    .into(),
                    p.text_3,
                )),
                p,
            ))
            .child(seg)
    }

    pub(super) fn connections(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let no_limit = L("no limit", "без предела");
        div()
            .flex()
            .flex_col()
            .child(self.number_row(
                Key::PeersGlobal,
                L("Peers at once, all torrents", "Пиров одновременно на все раздачи"),
                L(
                    "Connections to peers across every torrent. Empty means no limit.",
                    "Соединений с пирами на все раздачи вместе. Пусто — без предела.",
                )
                .into(),
                s.peer_limit_global,
                "",
                no_limit,
                p,
                window,
                cx,
            ))
            .child(self.number_row(
                Key::PeersDefault,
                L("Peers per torrent", "Пиров на раздачу"),
                L(
                    "For torrents without a limit of their own; set one in a torrent's details. Empty means no limit.",
                    "Для раздач без своего предела — его задают в подробностях раздачи. Пусто — без предела.",
                )
                .into(),
                s.peer_limit_default,
                "",
                no_limit,
                p,
                window,
                cx,
            ))
            .child(ui::sub(
                L("Intake · download queue", "Приёмная · очередь загрузок"),
                false,
                p,
            ))
            .child(self.number_row(
                Key::Downloads,
                L("Downloads at once", "Качать одновременно"),
                L(
                    "The rest wait in the queue. A forced torrent does not count.",
                    "Остальные ждут в очереди. Запущенные вне очереди не считаются.",
                )
                .into(),
                Some(s.max_active_downloads),
                "",
                "3",
                p,
                window,
                cx,
            ))
            .child(ui::sub(
                L(
                    "Intake · seeding after download",
                    "Приёмная · раздача после загрузки",
                ),
                false,
                p,
            ))
            .child(self.default_ratio_row(s.default_ratio_limit, p, cx))
            .child(self.number_row(
                Key::Seeds,
                L("Seeding at once", "Раздаются одновременно"),
                L(
                    "Finished Intake downloads that seed at the same time; the rest wait their turn. Air always seeds everything. Empty means no limit.",
                    "Сколько готовых загрузок Приёмной раздаются одновременно, остальные ждут очереди. Эфир раздаёт всё. Пусто — без предела.",
                )
                .into(),
                s.max_active_seeds,
                "",
                no_limit,
                p,
                window,
                cx,
            ))
            .child(self.number_row(
                Key::SeedTime,
                L("Stop seeding after", "Остановить раздачу через"),
                L(
                    "Minutes of seeding, or the ratio limit, whichever comes first. A torrent's own limit wins. Empty means off.",
                    "Минут раздачи или предел рейтинга — что наступит раньше. Свой предел раздачи важнее. Пусто — выключено.",
                )
                .into(),
                s.default_seed_time_mins,
                L("min", "мин"),
                L("off", "выключено"),
                p,
                window,
                cx,
            ))
    }
}
