//! The panel of the main chart: a column an hour of today, a day, or a month for long periods.
//! Everything: what was sent stands on the line and what was received hangs under it. One
//! direction alone stands on the bottom and has the whole height. Each in Air's and the regular
//! network's colour. Here are its title, its legend and what it says when there is nothing to
//! draw; the columns and all that answers the pointer are `stats::plot`, over the page.
//!
//! «Спокойно» (round 13): thin rules (the top, the line or the middle, the bottom) and the
//! columns alone, with no full-height backing behind them, in both looks.

use chrono::Datelike as _;
use gpui_kit::{
    Div, InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};

use crate::{format, i18n::{L, Lf}, prefs::Flow};

use super::{
    data::{Bucket, Sum, Unit, month_name},
    plot::{Column, Marks, Plot, Sheet, gutter_w},
    scale::Scale,
    ui::Skin,
};

pub const CHART_H: f32 = 196.;

/// "21:00–22:00".
pub fn hour_name(hour: usize) -> String {
    format!("{hour:02}:00–{:02}:00", (hour + 1) % 24)
}

/// The name of a column: "21:00–22:00", "Mon, 7 Dec" or "Nov 2026".
pub fn bucket_name(b: &Bucket, unit: Unit) -> String {
    match (unit, b.hour) {
        (Unit::Hour, Some(h)) => hour_name(h as usize),
        (Unit::Month, _) => format::month_year(month_name(b.start), b.start),
        _ => format::day(b.start),
    }
}

/// The label under column `i`: hours, days by date, months by name (with the year in January
/// and on the first column).
pub fn tick(b: &Bucket, i: usize, unit: Unit, n: usize) -> String {
    match unit {
        Unit::Hour => format!("{i:02}:00"),
        // translators: A month with the last two digits of its year, under a chart: "Nov ’26".
        Unit::Month if i == 0 || b.start.month() == 1 => Lf!(
            "{month} ’{year:02}",
            "{month} ’{year:02}",
            month = month_name(b.start),
            year = b.start.year() % 100,
        ),
        Unit::Month => month_name(b.start).to_owned(),
        Unit::Day if n <= 7 => format::day(b.start),
        Unit::Day => format::day_month(b.start),
    }
}

pub struct ChartArgs {
    pub buckets: Vec<Bucket>,
    pub marks: Vec<Marks>,
    pub unit: Unit,
    pub flow: Flow,
    /// The whole period, for the legend and the share of a column in it.
    pub sum: Sum,
    /// How many hours of today have passed: the ones after it are to come.
    pub clock: f64,
    pub modal: bool,
    /// Today is the history's first day: the plot says that its columns come one a day.
    pub first_day: bool,
    /// What the plot says when its period has nothing to show.
    pub quiet: Div,
    /// The days before this one kept no split, as the legend says.
    pub unsplit_until: Option<String>,
    /// The first day of the history.
    pub since: chrono::NaiveDate,
}

pub fn chart(a: ChartArgs, plot: &Plot, skin: &Skin) -> Div {
    let n = a.buckets.len();
    // The hours are kept for the two networks together.
    let split = skin.split && a.unit != Unit::Hour;
    let cols: Vec<Column> = a.buckets.iter().map(|b| Column::of(b, split, a.flow)).collect();
    let scale = Scale::of(&cols.iter().map(Column::whole).collect::<Vec<_>>(), CHART_H - 2.);
    let any = scale.up.top + scale.down.top > 0.;
    let quiet = a.buckets.iter().map(|b| {
        let ahead = b.hour.is_some_and(|h| f64::from(h) >= a.clock);
        a.flow.of(b.sum.up, b.sum.down) == 0 && !ahead && b.end >= a.since
    });
    let quiet = quiet.collect();

    let what = match a.flow {
        Flow::All => L("Traffic", "Трафик"),
        Flow::Up => L("Sent", "Отдано"),
        Flow::Down => L("Received", "Скачано"),
    };
    let caption = match a.unit {
        Unit::Hour => L("by hour", "по часам"),
        Unit::Day => L("by day", "по дням"),
        Unit::Month => L("by month", "по месяцам"),
    };
    let cut = scale.cut().then(|| L("the tallest are cut", "самые высокие срезаны").to_owned());
    let legend = legend(&a, split, skin);
    let words = |text: Div, right: f32| {
        div()
            .absolute()
            .top_0()
            .left(px(gutter_w()))
            .right(px(right))
            .h(px(scale.line()))
            .flex()
            .child(text)
    };
    // The first day: the plot is the empty frame of the days to come, so it says so where the
    // columns will stand.
    let note = if !any {
        Some(words(a.quiet, 0.))
    } else if a.first_day && a.unit == Unit::Day && n > 1 {
        let slot = plot.width() / n as f32;
        Some(words(
            skin.empty(L(
                "The history starts today: every day from now on adds a column here, and the figures above compare it with the days before.",
                "История начинается сегодня: каждый следующий день встанет здесь столбиком, а цифры наверху начнут сравнивать его с прошлыми.",
            )),
            slot.max(36.) + 8.,
        ))
    } else {
        None
    };
    let sheet = Sheet {
        buckets: a.buckets,
        cols,
        marks: a.marks,
        scale,
        quiet,
        unit: a.unit,
        flow: a.flow,
        split,
        sum: a.sum,
        clock: a.clock,
        modal: a.modal,
        skin: *skin,
    };
    let plot = div()
        .relative()
        .mt(px(4.))
        .debug_selector(|| "stats-plot".to_owned())
        .child(plot.slot(sheet))
        .children(note);
    skin.panel()
        .flex_shrink_0()
        .gap(px(10.))
        .child(skin.head(&format!("{what} {caption}"), cut, Some(legend)))
        .child(plot)
}

/// What the colours mean. The two networks come with what each sent (or received) over the
/// period, and Air with its share: the stacked columns say the same by the day.
fn legend(a: &ChartArgs, split: bool, skin: &Skin) -> Div {
    let row = div().flex().flex_wrap().items_center().gap_x(px(14.));
    let received = || skin.key(skin.down(skin.intake), L("Received", "Скачано"));
    if !split {
        // One direction alone is the one colour there is: the title names it.
        return row.when(a.flow == Flow::All, |d| {
            d.child(skin.key(skin.air, L("Sent", "Отдано")))
                .child(received())
        });
    }
    let intake = a.sum.intake();
    let of = |up: u64, down: u64| if a.flow == Flow::Down { down } else { up };
    let (air, regular, unsplit) = (
        of(a.sum.air.up, a.sum.air.down),
        of(intake.up, intake.down),
        of(a.sum.unsplit.up, a.sum.unsplit.down),
    );
    // Everything came through the regular network, as downloads do: nothing to tell apart.
    if a.flow == Flow::Down && air == 0 {
        return row;
    }
    let total = air + regular + unsplit;
    let share = if total > 0 {
        format!(
            "{}, {}",
            format::bytes(air),
            format::percent(air as f64 / total as f64)
        )
    } else {
        String::new()
    };
    let size = |v: u64| if v > 0 { format::bytes(v) } else { String::new() };
    row.child(skin.key_with(
        if a.flow == Flow::Down { skin.down(skin.air) } else { skin.air },
        L("Air · VPN seeding", "Эфир · раздача через VPN"),
        share,
    ))
    .child(skin.key_with(
        if a.flow == Flow::Down { skin.ink(Flow::Down) } else { skin.intake },
        L("Regular network", "Обычная сеть"),
        size(regular),
    ))
    .when(unsplit > 0, |d| {
        let key = skin.key_with(skin.unsplit, L("No split", "Без разбивки"), size(unsplit));
        d.child(match &a.unsplit_until {
            Some(text) => div()
                .child(
                    key.id("stats-unsplit")
                        .tooltip(crate::views::dialogs::tip(text.clone())),
                ),
            None => key,
        })
    })
    .when(a.flow == Flow::All, |d| d.child(received()))
}
