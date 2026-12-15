//! «Скорость» (Speed): the caps of the full mode, Quiet mode's own caps, the schedule (other caps
//! at a time of the week) and what the caps apply to. Groups of rows (`ui`); the Quiet mode and
//! rate-rule rows are in `limits.rs`. Connections moved to `connections.rs`.

use gpui_kit::{
    Context, Div, Focusable as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{Key, Num, SettingsView, defaults, tr, ui};
use crate::{
    api::{AppSettings, EngineSettings},
    format::weekday_short,
    i18n::L,
    theme::Palette,
};

/// The schedule's quick choices of days: id, label, the days (0 is Sunday).
fn day_sets() -> [(&'static str, &'static str, Vec<u8>); 3] {
    [
        ("every", L("Every day", "Каждый день"), (0..7).collect()),
        ("weekdays", L("Weekdays", "Будни"), vec![1, 2, 3, 4, 5]),
        ("weekends", L("Weekends", "Выходные"), vec![0, 6]),
    ]
}

/// The speed limits' words for the settings search: qBittorrent's «limit» and the everyday
/// ones (the titles say «Отдача», «Загрузка»).
pub(super) const LIMIT_WORDS: &str =
    "limit limits rate bandwidth speed throttle лимит лимиты ограничение ограничить скорость";

impl SettingsView {
    pub(super) fn speed(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let d = defaults::engine();
        let kbs = L("KB/s", "КБ/с");
        let up = self.num_row(
            Num::new(
                Key::Up,
                L("Upload in Full mode", "Отдача в режиме «Полная»"),
                s.upload_limit_kib,
            )
            .hint(L(
                "Air and Intake together. Empty means no limit. Quiet mode caps Air's upload at its own value below.",
                "Эфир и Приёмная вместе. Пусто — без предела. Режим «Тихо» ограничивает отдачу Эфира своим значением ниже.",
            ))
            .unit(kbs)
            .default(d.upload_limit_kib),
            p,
            window,
            cx,
        )
        .keywords(LIMIT_WORDS);
        let down = self.num_row(
            Num::new(Key::Down, L("Download", "Загрузка"), s.download_limit_kib)
                .hint(L(
                    "All Intake downloads together. Empty means no limit.",
                    "Все загрузки Приёмной вместе. Пусто — без предела.",
                ))
                .unit(kbs)
                .default(d.download_limit_kib),
            p,
            window,
            cx,
        )
        .keywords(LIMIT_WORDS);
        let global = ui::Group::new(L("Global limits", "Общие пределы"))
            .row(up)
            .row(down);
        let quiet = ui::Group::new(L("Quiet mode", "Тихий режим")).rows(self.quiet_rows(s, p, window, cx));
        let schedule =
            ui::Group::new(L("Schedule", "Расписание")).rows(self.schedule_rows(app, p, window, cx));
        let rules = ui::Group::new(L("The limits apply to", "Пределы действуют на"))
            .rows(self.rate_rules(s, p, window, cx));

        div()
            .flex()
            .flex_col()
            .child(global.build(p))
            .child(quiet.build(p))
            .child(schedule.build(p))
            .child(rules.build(p))
    }

    /// The schedule: its switch, then (dimmed while it is off) the time, the days and the
    /// limits of that time.
    fn schedule_rows(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<ui::Row> {
        let s = app.schedule.clone();
        let d = &defaults::window().schedule;
        let on = s.enabled;
        let kbs = L("KB/s", "КБ/с");

        let switch = ui::switch_row(
            "set-sch-on",
            on,
            L(
                "Other speed limits on a schedule",
                "Другие пределы скорости по расписанию",
            ),
            p,
            window,
            cx,
        )
        .hint(L(
            "At the time below, its limits replace the full-mode ones. Quiet mode in Air still caps upload at its own value.",
            "В это время его пределы заменяют обычные. Режим «Тихо» в Эфире по-прежнему ограничивает отдачу своим значением.",
        ))
        .keywords("calendar hours календарь часы")
        .on_click(cx.listener(|this, _, _, cx| {
            this.edit_app(cx, |a| a.schedule.enabled = !a.schedule.enabled)
        }))
        .changed(
            on != d.enabled,
            cx.listener(|this, _, _, cx| {
                let d = defaults::window().schedule.enabled;
                this.edit_app(cx, move |a| a.schedule.enabled = d)
            }),
        );

        // ---- the time of day ----------------------------------------------------------------
        let (from, from_err, from_focus) = self.time_box(Key::SchFrom, &s.from, !on, p, window, cx);
        let (to, to_err, _) = self.time_box(Key::SchTo, &s.to, !on, p, window, cx);
        let time_hint = if s.from > s.to {
            tr(
                format!("Overnight: from {} until {} the next day.", s.from, s.to),
                format!("Через полночь: с {} до {} следующего дня.", s.from, s.to),
            )
        } else {
            L(
                "From — to, such as 07:30. If it ends earlier than it starts, it runs overnight.",
                "С — до, например 07:30. Если конец раньше начала, время идёт через полночь.",
            )
            .to_owned()
        };
        let dash = div().text_color(p.text_3).child("—");
        let time_changed = s.from != d.from || s.to != d.to;
        let time = ui::Row::new("set-sch-time", L("Time", "Время"))
            .hint(time_hint)
            .error(from_err.or(to_err))
            .focus_on_label(from_focus)
            .control(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(from)
                    .child(dash)
                    .child(to),
            )
            .sub(on)
            .changed(
                time_changed,
                cx.listener(|this, _, window, cx| {
                    let d = defaults::window().schedule.clone();
                    // The boxes show the default times at once, without an error left over.
                    this.reset(Key::SchFrom, d.from.clone(), window, cx);
                    this.reset(Key::SchTo, d.to.clone(), window, cx);
                    this.edit_app(cx, move |a| {
                        a.schedule.from = d.from;
                        a.schedule.to = d.to;
                    })
                }),
            );

        // ---- the days: each one, or a set of them at once ----------------------------------
        let mut days = ui::segmented(p);
        // The week starts on Monday in both languages; 0 is Sunday.
        for day in [1u8, 2, 3, 4, 5, 6, 0] {
            let picked = s.days.contains(&day);
            days = days.child(
                ui::segment(
                    SharedString::from(format!("set-day-{day}")),
                    weekday_short(day as usize),
                    picked,
                    p,
                )
                .min_w(px(38.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit_app(cx, |a| {
                        let days = &mut a.schedule.days;
                        if picked {
                            days.retain(|x| *x != day);
                        } else {
                            days.push(day);
                            days.sort_unstable();
                        }
                    })
                })),
            );
        }
        let mut sets = ui::segmented(p);
        for (id, label, set) in day_sets() {
            let picked = s.days == set;
            let item = ui::segment(SharedString::from(format!("set-days-{id}")), label, picked, p);
            sets = sets.child(if picked {
                item
            } else {
                item.on_click(cx.listener(move |this, _, _, cx| {
                    let set = set.clone();
                    this.edit_app(cx, move |a| a.schedule.days = set);
                }))
            });
        }
        let no_days = s.days.is_empty();
        let days_row = ui::Row::new("set-sch-days", L("Days", "Дни"))
            .hint(L(
                "The time starts on the days ticked: pick them one by one, or a set on the right.",
                "Время начинается в отмеченные дни: выберите их по одному или набором справа.",
            ))
            .error(no_days.then_some(L(
                "Choose at least one day, or the schedule never starts.",
                "Выберите хотя бы один день, иначе расписание не включится.",
            )))
            .keywords("weekdays weekends every day будни выходные каждый день")
            .wide()
            .control(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(12.))
                    .gap_y(px(8.))
                    .child(days)
                    .child(sets),
            )
            .sub(on)
            .changed(
                s.days != d.days,
                cx.listener(|this, _, _, cx| {
                    let days = defaults::window().schedule.days.clone();
                    this.edit_app(cx, move |a| a.schedule.days = days)
                }),
            );

        // ---- the limits of that time --------------------------------------------------------
        let up = self.num_row(
            Num::new(Key::SchUp, L("Upload at that time", "Отдача в это время"), s.up_kib)
                .hint(L("Empty means no limit.", "Пусто — без предела."))
                .unit(kbs)
                .sub(on)
                .default(d.up_kib),
            p,
            window,
            cx,
        );
        let down = self.num_row(
            Num::new(
                Key::SchDown,
                L("Download at that time", "Загрузка в это время"),
                s.down_kib,
            )
            .hint(L("Empty means no limit.", "Пусто — без предела."))
            .unit(kbs)
            .sub(on)
            .default(d.down_kib),
            p,
            window,
            cx,
        );
        vec![switch, time, days_row, up, down]
    }

    /// A time of day ("HH:MM") as a box of the schedule's time row: saved on Enter or when the
    /// box is left (`commit_time`); what is wrong with the typed time; its focus. `inert`: the
    /// schedule is off.
    fn time_box(
        &mut self,
        key: Key,
        value: &str,
        inert: bool,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Option<String>, gpui_kit::FocusHandle) {
        let state = self.field(key, Some(value.to_owned()), "00:00", window, cx);
        self.titles.insert(key, L("Time", "Время").into());
        let focus = state.read(cx).focus_handle(cx);
        let focused = focus.is_focused(window);
        let error = self.fields.get(&key).and_then(|f| f.error.clone());
        let boxed = ui::text_box_inert(
            &state,
            focus.clone(),
            focused,
            error.is_some(),
            Some(72.),
            inert,
            p,
        );
        (boxed, error, focus)
    }
}
