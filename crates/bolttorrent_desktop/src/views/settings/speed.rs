//! Speed (the caps of the full mode, the quiet cap, the way to the schedule) and Schedule (other
//! caps at a time of the week). Connections moved to `connections.rs`.

use gpui_kit::{
    Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};

use super::{Key, SettingsView, tr, ui};
use crate::{
    api::{AppSettings, EngineSettings},
    format::weekday_short,
    i18n::L,
    theme::Palette,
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
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Global limits", "Общие пределы"), true, p))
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
            // The Quiet mode's own limits (limits.rs).
            .child(ui::sub(L("Quiet mode", "Тихий режим"), false, p))
            .child(self.quiet_rows(s, p, window, cx))
            .child(ui::sub(L("Schedule", "Расписание"), false, p))
            .child(self.schedule_block(app, p, window, cx))
            .child(self.rate_rules(s, p, window, cx))
    }

    fn schedule_block(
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
        let mut block = div().flex().flex_col().child(ui::toggle_row(
            ui::check_label(
                "set-sch-on",
                s.enabled,
                L(
                    "Other speed limits on a schedule",
                    "Другие пределы скорости по расписанию",
                ),
                Some(
                    L(
                        "At the time below, these limits replace the full-mode limits. Quiet mode in Air still caps upload at its own value.",
                        "В это время пределы ниже заменяют обычные пределы. Режим «Тихо» в Эфире по-прежнему ограничивает отдачу своим значением.",
                    )
                    .to_owned()
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.edit_app(cx, |a| a.schedule.enabled = !a.schedule.enabled)
            })),
            p,
        ));
        if !s.enabled {
            return block;
        }
        let (from, from_err) = self.time_field(Key::SchFrom, L("from", "с"), &s.from, p, window, cx);
        let (to, to_err) = self.time_field(Key::SchTo, L("to", "до"), &s.to, p, window, cx);
        let time_line = match from_err.or(to_err) {
            Some(e) => (SharedString::from(e), p.red),
            None => (time_line.into(), p.text_3),
        };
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
        block = block
            .child(
                ui::row(p)
                    .child(ui::label(L("Time", "Время"), Some(time_line), p))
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
            .child(self.day_presets(&s.days, p, cx))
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
        block
    }

    /// `TimeField`: "HH:MM" next to its label, saved on Enter or when the box loses the focus;
    /// and what is wrong with the typed time.
    fn time_field(
        &mut self,
        key: Key,
        label: &str,
        value: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Option<String>) {
        let (boxed, error) = self.input(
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
        let el = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(crate::theme::fs(12.))
            .text_color(p.text_3)
            .child(label.to_owned())
            .child(boxed);
        (el, error)
    }
}
