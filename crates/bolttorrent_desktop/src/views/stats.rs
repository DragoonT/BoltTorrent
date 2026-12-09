//! The Statistics screen in Tablo.

mod badge;

use chrono::{Datelike as _, Days, Local, Months, NaiveDate};
use gpui_kit::{
    Bounds, Context, Div, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Render, StatefulInteractiveElement as _, Styled as _, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use bolttorrent_core::DailyArchive;

use crate::{
    api::{DayPeak, DayTotal, EventKind, Kind, Torrent},
    format::{self, parse_ymd},
    i18n::L,
    model::AppModel,
    theme::{self, Palette},
};

use self::badge::Badge;
use super::{
    hero::{readout, split_unit, tile, tile_foot, tile_head},
    tablo::{
        figure::figure,
        meters::{self, Snap},
    },
};

const WEEKS: usize = 53;
const WEEK: usize = 7;
/// The size of the tiles' figures.
const FIG: f32 = 38.;
const TIB: u64 = 1 << 40;
const MARATHON_DAYS: u32 = 30;

struct Year {
    today: NaiveDate,
    first: NaiveDate,
    monday: NaiveDate,
    traffic: [u64; WEEKS * WEEK],
    peak: Option<DayPeak>,
}

impl Year {
    fn new(today: NaiveDate) -> Self {
        Self {
            today,
            first: today - Days::new(364),
            monday: today
                - Days::new((WEEKS as u64 - 1) * WEEK as u64)
                - Days::new(today.weekday().num_days_from_monday().into()),
            traffic: [0; WEEKS * WEEK],
            peak: None,
        }
    }

    fn index(&self, date: NaiveDate) -> Option<usize> {
        (self.first..=self.today)
            .contains(&date)
            .then(|| (date - self.monday).num_days() as usize)
    }

    fn record(&mut self, date: NaiveDate, day: &DayTotal) {
        if let Some(i) = self.index(date) {
            self.traffic[i] = day.up.saturating_add(day.down);
            if let Some(peak) = day.peak
                && self
                    .peak
                    .is_none_or(|best| peak.bytes_per_sec > best.bytes_per_sec)
            {
                self.peak = Some(peak);
            }
        }
    }
}

fn summarize(
    days: &[DayTotal],
    archive: &DailyArchive,
    today: NaiveDate,
) -> (DailyArchive, Year, u32) {
    let mut totals = archive.clone();
    let mut year = Year::new(today);
    let mut streak = 0;
    for day in days {
        let Some(date) = parse_ymd(&day.date) else {
            continue;
        };
        year.record(date, day);
        totals.add_day(&day.date, day.up, day.down);
        if day.up > 0 && (date == today || date.succ_opt() == Some(today)) {
            streak = totals.upload_streak;
        }
    }
    (totals, year, streak)
}

fn first_copy(kind: Kind, at: Option<u64>) -> bool {
    kind == Kind::Air && at.is_some()
}

fn rescued(size: u64, uploaded: u64, seeders: Option<u32>) -> bool {
    size > 0 && uploaded >= size && seeders.is_some_and(|count| count <= 1)
}

fn short_date(date: NaiveDate) -> String {
    format!("{} {}", date.day(), format::month_short(date))
}

fn readout_tile(
    id: &'static str,
    title: &str,
    (number, unit): (String, String),
    foot: &str,
    p: &Palette,
    window: &mut Window,
    cx: &mut Context<StatsView>,
) -> Div {
    let blank = number == "—";
    let digits = figure(
        id,
        &number,
        FIG,
        if blank { p.text_3 } else { p.text },
        window,
        cx,
    );
    tile(p)
        .flex_1()
        .min_w_0()
        .h(px(132.))
        .child(tile_head(title, None, false, p))
        .child(readout(digits, unit, FIG, p).mt(px(8.)))
        .child(tile_foot(foot, String::new(), false, p))
}

fn year_tile(year: Year, streak: u32, p: &Palette) -> Div {
    let days = format::count(streak.into(), ["day", "days"], ["день", "дня", "дней"]);
    let caption = format!(
        "{} · {} {}",
        L("Sent + received", "Отдано + скачано"),
        L("streak", "серия раздач"),
        days
    );
    let start = year.first;
    let end = year.today;
    let month_with_year = |date| format!("{} {}", format::month_short(date), date.year());
    let months = [
        month_with_year(start),
        format::month_short(start + Months::new(3)).to_owned(),
        format::month_short(start + Months::new(6)).to_owned(),
        format::month_short(start + Months::new(9)).to_owned(),
        month_with_year(end),
    ];
    let max = year.traffic.iter().copied().max().unwrap_or(0);
    let accent = if p.dark {
        p.k
    } else {
        theme::mix(gpui_kit::rgba(theme::DARK.green).into(), p.k, 0.52)
    };
    let (text, off) = (p.text, p.piece_miss);
    tile(p)
        .h(px(210.))
        .flex_shrink_0()
        .child(tile_head(
            L("Every day of the year", "Каждый день за год"),
            Some((caption, false)),
            true,
            p,
        ))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds: Bounds<Pixels>, (), window, _| {
                    // A rounded square a day, a week a column, on whole device pixels.
                    let snap = Snap::new(window);
                    let (left, w) = (f32::from(bounds.origin.x), f32::from(bounds.size.width));
                    let height = f32::from(bounds.size.height);
                    let q = (w / WEEKS as f32).min(height / WEEK as f32);
                    let top = f32::from(bounds.origin.y) + (height - q * WEEK as f32) / 2.;
                    for (i, &total) in year.traffic.iter().enumerate() {
                        let col = i / WEEK;
                        let row = i % WEEK;
                        let color = if total == 0 {
                            off
                        } else {
                            // Four calm steps by share of the best day: only the busiest
                            // days come near full ink, so the year reads as a texture.
                            let frac = total as f64 / max as f64;
                            let opacity = if frac <= 0.25 {
                                0.16
                            } else if frac <= 0.5 {
                                0.3
                            } else if frac <= 0.75 {
                                0.52
                            } else {
                                0.82
                            };
                            let ink = if col == WEEKS - 1 { accent } else { text };
                            ink.opacity(ink.a * opacity)
                        };
                        let gap = 4.;
                        let (x0, x1) = meters::span(snap, left, w, col, WEEKS, gap);
                        let (y0, y1) = meters::span(snap, top, q * WEEK as f32, row, WEEK, gap);
                        snap.rect(window, [x0, y0, x1, y1], [3.; 4], color);
                    }
                },
            )
            .flex_1()
            .w_full(),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(11.))
                .text_color(p.text_3)
                .children(months.map(|month| div().child(month))),
        )
}

fn badge_tile(
    totals: &DailyArchive,
    streak: u32,
    first_seed: bool,
    rescuer: bool,
    p: &Palette,
) -> Div {
    let badges = [
        (Badge::FirstSeed, first_seed),
        (Badge::Terabyte, terabyte_earned(totals.up)),
        (Badge::Rescuer, rescuer),
        (
            Badge::Marathon,
            marathon_earned(totals.longest_upload_streak),
        ),
    ];
    tile(p)
        .flex_1()
        .flex_grow(1.2)
        .min_w_0()
        .child(tile_head(L("Badges", "Награды"), None, false, p))
        .child(
            div()
                .mt(px(6.))
                .flex()
                .gap(px(14.))
                .children(badges.map(|(badge, earned)| {
                    let progress = match (badge, earned) {
                        (Badge::FirstSeed, true) => {
                            L("First copy given", "Отдана первая копия").into()
                        }
                        (Badge::FirstSeed, false) => L("0/1 copies", "0 из 1 копии").into(),
                        (Badge::Terabyte, true) => L("1 TB shared", "Отдан 1 ТБ").into(),
                        (Badge::Terabyte, false) => {
                            format!("{} / 1024 {}", totals.up >> 30, L("GB", "ГБ"))
                        }
                        (Badge::Rescuer, true) => {
                            L("Helped a rare torrent", "Поддержана редкая раздача").into()
                        }
                        (Badge::Rescuer, false) => {
                            L("0/1 rare torrents", "0 из 1 редкой раздачи").into()
                        }
                        (Badge::Marathon, true) => {
                            L("30 days seeding", "30 дней раздачи подряд").into()
                        }
                        (Badge::Marathon, false) => {
                            format!("{streak}/{MARATHON_DAYS} {}", L("days", "дней"))
                        }
                    };
                    badge.render(earned, progress, p)
                })),
        )
}

fn terabyte_earned(up: u64) -> bool {
    up >= TIB
}

fn marathon_earned(longest_upload_streak: u32) -> bool {
    longest_upload_streak >= MARATHON_DAYS
}

fn most_shared(torrents: &[Torrent], p: &Palette) -> Div {
    let mut ranked: Vec<_> = torrents
        .iter()
        .filter(|t| t.total_bytes > 0 && t.uploaded_bytes > 0)
        .map(|t| (&t.name, t.uploaded_bytes as f64 / t.total_bytes as f64))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let max = ranked.first().map_or(1., |(_, copies)| *copies);
    tile(p)
        .flex_1()
        .min_w_0()
        .child(tile_head(
            L("Most shared", "Больше всего роздано"),
            None,
            false,
            p,
        ))
        .when(ranked.is_empty(), |d| {
            d.child(
                div()
                    .text_size(px(12.))
                    .text_color(p.text_2)
                    .child(L("No uploads yet", "Пока ничего не отдано")),
            )
        })
        .children(ranked.into_iter().take(4).map(|(name, copies)| {
            div()
                .mt(px(6.))
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(name.clone()),
                )
                .child(meters::meter((copies / max) as f32, 5., p.text, p.piece_miss).w(px(134.)))
                .child(
                    div()
                        .min_w(px(40.))
                        .text_right()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .child(format::ratio(copies)),
                )
        }))
}

pub struct StatsView {
    model: Entity<AppModel>,
}

impl StatsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

impl Render for StatsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let today = Local::now().date_naive();
        let (totals, year, streak) = summarize(&m.daily, &m.daily_archive, today);
        let torrents = m
            .snap
            .as_deref()
            .map_or(&[][..], |snap| snap.torrents.as_slice());
        let first_seed = torrents
            .iter()
            .any(|t| first_copy(t.kind, t.first_copy_unix))
            || m.events.iter().any(|e| e.kind == EventKind::FirstCopy);
        let rescuer = torrents
            .iter()
            .any(|t| rescued(t.total_bytes, t.uploaded_bytes, t.seeders));
        let lower_row = div()
            .flex()
            .flex_1()
            .min_h(px(180.))
            .gap(px(10.))
            .child(badge_tile(&totals, streak, first_seed, rescuer, &p))
            .child(most_shared(torrents, &p));

        let since =
            totals
                .first_day
                .as_deref()
                .and_then(parse_ymd)
                .map_or_else(String::new, |date| {
                    let year = if date.year() == today.year() {
                        String::new()
                    } else {
                        format!(" {}", date.year())
                    };
                    format!("{} {}{year}", L("since", "с"), short_date(date))
                });
        let ratio = if totals.down == 0 {
            if totals.up > 0 {
                "∞".into()
            } else {
                "—".into()
            }
        } else {
            format::ratio(totals.up as f64 / totals.down as f64)
        };
        let ratio = format!("{} {ratio}", L("ratio", "рейтинг"));
        let blank = || ("—".to_owned(), String::new());
        let (best, best_date) = totals.best_day.as_ref().map_or_else(
            || (blank(), String::new()),
            |(date, bytes)| {
                (
                    split_unit(format::bytes(*bytes)),
                    parse_ymd(date).map(format::day).unwrap_or_default(),
                )
            },
        );
        let (peak, peak_date) = year.peak.map_or_else(
            || (blank(), String::new()),
            |peak| {
                let tab = match peak.kind {
                    Kind::Air => L("Air", "Эфир"),
                    Kind::Intake => L("Intake", "Приёмная"),
                };
                let date = short_date(format::local(peak.at_unix).date_naive());
                (
                    format::speed_parts(peak.bytes_per_sec),
                    format!("{tab}, {date} {}", format::clock(peak.at_unix, false)),
                )
            },
        );
        let tiles = [
            (
                "stats-upload",
                L("Shared, all time", "Отдано за всё время"),
                split_unit(format::bytes(totals.up)),
                since,
            ),
            (
                "stats-download",
                L("Downloaded", "Скачано"),
                split_unit(format::bytes(totals.down)),
                ratio,
            ),
            ("stats-best", L("Best day", "Лучший день"), best, best_date),
            (
                "stats-peak",
                L("Peak speed", "Пиковая скорость"),
                peak,
                peak_date,
            ),
        ];
        div()
            .id("stats")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(12.))
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap(px(10.))
                    .children(tiles.into_iter().map(|(id, title, value, foot)| {
                        readout_tile(id, title, value, &foot, &p, window, cx)
                    })),
            )
            .child(year_tile(year, streak, &p))
            .child(lower_row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> NaiveDate {
        parse_ymd(s).unwrap()
    }

    fn day(date: &str, up: u64, down: u64) -> DayTotal {
        DayTotal {
            date: date.into(),
            up,
            down,
            peak: None,
        }
    }

    #[test]
    fn year_is_a_monday_aligned_53_week_grid() {
        let year = Year::new(date("2026-12-09"));
        assert_eq!(year.index(date("2025-12-09")), None);
        assert_eq!(year.index(date("2025-12-10")), Some(2));
        assert_eq!(year.index(date("2026-12-06")), Some(51 * 7 + 6));
        assert_eq!(year.index(date("2026-12-07")), Some(52 * 7));
        assert_eq!(year.index(date("2026-12-09")), Some(52 * 7 + 2));
        assert_eq!(year.index(date("2026-12-10")), None);
    }

    #[test]
    fn totals_include_archived_days_and_peak_only_uses_the_year() {
        let peak = DayPeak {
            bytes_per_sec: 100,
            at_unix: 1,
            kind: Kind::Intake,
        };
        let mut archive = DailyArchive::default();
        archive.add_day("2024-01-02", 500, 300);
        let mut days = [
            day("2025-10-28", 22, 33),
            day("2026-12-08", 12, 14),
            day("2026-12-09", 20, 2),
        ];
        days[0].peak = Some(DayPeak {
            bytes_per_sec: 200,
            ..peak
        });
        days[1].peak = Some(peak);
        days[2].peak = Some(DayPeak {
            bytes_per_sec: 80,
            kind: Kind::Air,
            ..peak
        });
        let (totals, year, streak) = summarize(&days, &archive, date("2026-12-09"));
        assert_eq!((totals.up, totals.down), (554, 349));
        assert_eq!(totals.first_day.as_deref(), Some("2024-01-02"));
        assert_eq!(totals.best_day, Some(("2024-01-02".into(), 800)));
        assert_eq!(year.peak, Some(peak));
        assert_eq!(year.traffic[52 * 7 + 1], 26);
        assert_eq!(streak, 2);
    }

    #[test]
    fn upload_streak_keeps_yesterday_until_today_uploads_and_resets_after_a_gap() {
        let mut archive = DailyArchive::default();
        let today = date("2026-12-09");
        for n in (2..=30).rev() {
            archive.add_day(&(today - Days::new(n)).to_string(), 1, 0);
        }
        let mut days = [day("2026-12-08", 1, 0), day("2026-12-09", 0, 5)];
        let (totals, _, streak) = summarize(&days, &archive, today);
        assert_eq!(streak, 30);
        assert_eq!(totals.longest_upload_streak, 30);
        let (totals, _, streak) = summarize(&days, &archive, today + Days::new(1));
        assert_eq!(streak, 0);
        assert!(marathon_earned(totals.longest_upload_streak));
        days[1].up = 1;
        assert_eq!(summarize(&days, &archive, today).2, 31);
        assert_eq!(summarize(&days[1..], &archive, today).2, 1);
    }

    #[test]
    fn badge_thresholds_require_measured_copies_traffic_and_days() {
        assert!(first_copy(Kind::Air, Some(1)));
        assert!(!first_copy(Kind::Air, None));
        assert!(!first_copy(Kind::Intake, Some(1)));
        assert!(terabyte_earned(TIB));
        assert!(!terabyte_earned(TIB - 1));
        assert!(rescued(100, 100, Some(1)));
        assert!(rescued(100, 100, Some(0)));
        assert!(!rescued(100, 99, Some(1)));
        assert!(!rescued(100, 100, Some(2)));
        assert!(!rescued(100, 100, None));
        assert!(!rescued(0, 100, Some(1)));
        assert!(marathon_earned(30));
        assert!(!marathon_earned(29));
    }
}
