//! The chart of the speed tile: the seconds it shows, its columns, what the pointer reads off it and how it is
//! painted.

use super::*;

/// The chart: the pitch of its columns (a column and its gap), their height, and the band for
/// the event marks above them.
pub(super) const PITCH: f32 = 6.3;

pub(super) fn bars_h() -> f32 {
    (38. * k()).round()
}

pub(super) const MARKS_H: f32 = 9.;

pub(super) fn chart_h() -> f32 {
    MARKS_H + bars_h()
}

/// The chart's width before its first paint.
pub(super) const FIRST_WIDTH: f32 = 320.;

/// The steps of the history a column of `n` shows, out of `total`.
pub(super) fn steps_of(c: usize, n: usize, total: usize) -> std::ops::Range<usize> {
    let n = n.max(1);
    let a = c * total / n;
    a..((c + 1) * total / n).max(a + 1)
}

/// The speeds of `total` steps (the last of them are `vals`) in `n` columns, each an average
/// over the time BoltTorrent ran (`secs`); `None` where it did not, or before the history begins.
pub(super) fn columns(vals: &[u64], secs: &[u32], total: usize, n: usize) -> Vec<Option<f64>> {
    // Steps before the history begins.
    let offset = total.saturating_sub(vals.len());
    (0..n.max(1))
        .map(|c| {
            let (mut sum, mut ran) = (0f64, 0u64);
            for i in steps_of(c, n, total) {
                let Some(j) = i.checked_sub(offset) else {
                    continue;
                };
                sum += vals.get(j).copied().unwrap_or(0) as f64;
                ran += u64::from(secs.get(j).copied().unwrap_or(0));
            }
            (ran > 0).then(|| sum / ran as f64)
        })
        .collect()
}

/// How high a column stands, 0..1 of the chart; any traffic shows (the paint gives it at least
/// two pixels).
pub(super) fn level(v: Option<f64>, peak: f64) -> f32 {
    match v {
        Some(v) if v > 0. && peak > 0. => ((v / peak) as f32).clamp(0.001, 1.),
        _ => 0.,
    }
}

/// The stretches without an adapter, oldest first; the last one stays open to `now` while the
/// adapter is still gone.
pub(super) fn lost_spans(events: &[EngineEvent], now: u64, up: bool) -> Vec<(u64, u64)> {
    let mut sorted: Vec<&EngineEvent> = events.iter().collect();
    sorted.sort_by_key(|e| e.at_unix);
    let mut out = Vec::new();
    let mut open: Option<u64> = None;
    for e in sorted {
        if e.kind == EventKind::AdapterLost && open.is_none() {
            open = Some(e.at_unix);
        }
        if e.kind == EventKind::AdapterBack
            && let Some(from) = open.take()
        {
            out.push((from, e.at_unix));
        }
    }
    if let Some(from) = open
        && !up
    {
        out.push((from, now));
    }
    out
}

/// A chart of a day and more: an event is a point on it, not a moment.
pub(super) fn far(span: ChartSpan) -> bool {
    span.secs() >= ChartSpan::Day.secs()
}

/// On the chart of a day and more only a loss of the adapter this long has a mark: most are the
/// seconds a VPN takes to connect again.
pub(super) const LONG_LOSS: u64 = 300;

/// The events each tab marks on its chart. The chart of a day and more leaves out what comes by
/// the dozen: the checks of every start, a tracker that does not answer.
pub(super) fn marked(mode: Kind, span: ChartSpan, k: EventKind) -> bool {
    use EventKind::*;
    if far(span) && matches!(k, CheckDone | TrackerError) {
        return false;
    }
    match mode {
        Kind::Air => matches!(
            k,
            AdapterLost
                | PortFallback
                | SessionError
                | FirstCopy
                | TrackerError
                | CheckDone
                | TorrentError
        ),
        Kind::Intake => matches!(
            k,
            PortFallback | SessionError | DownloadDone | RatioReached | TorrentError
        ),
    }
}

/// Since when, after "since": the clock today, else the day and the month ("00:04", "9 Dec" /
/// "9 дек"), as the rest of the window writes dates.
pub(crate) fn since(t: u64, now: u64) -> String {
    let (at, today) = (local(t), local(now));
    if at.date_naive() == today.date_naive() {
        clock(t, false)
    } else {
        day_month_whole(at.date_naive())
    }
}

/// A moment as the chart says it: the clock, with the day where the chart has several.
pub(crate) fn moment(t: u64, span: ChartSpan, seconds: bool) -> String {
    match day_of(t, span) {
        Some(day) => format!("{day} {}", clock(t, false)),
        None => clock(t, seconds),
    }
}

/// The day of a moment for the charts longer than one: "Thu" in a week, "5 Dec," in a month.
fn day_of(t: u64, span: ChartSpan) -> Option<String> {
    use chrono::Datelike as _;
    let at = local(t);
    match span {
        ChartSpan::Week => {
            Some(weekday_short(at.weekday().num_days_from_sunday() as usize).to_owned())
        }
        ChartSpan::Month => {
            Some(day_month_whole(at.date_naive()) + ",")
        }
        _ => None,
    }
}

/// A stretch of the chart: "14:02–14:08", "Thu 18:00–21:00", "Thu 18:00 – Fri 03:00".
pub(super) fn stretch(from: u64, to: u64, span: ChartSpan) -> String {
    if day_of(from, span) == day_of(to, span) {
        format!("{}–{}", moment(from, span, false), clock(to, false))
    } else {
        format!("{} – {}", moment(from, span, false), moment(to, span, false))
    }
}

/// Where the seconds of the chart are: x of a time and the time under an x.
#[derive(Clone, Copy, Debug)]
pub(super) struct Axis {
    pub(super) start: u64,
    /// Seconds in a step of the history, and how many steps.
    pub(super) step: u64,
    pub(super) total: usize,
    pub(super) w: f32,
}

impl Axis {
    /// The chart ends with the step `end` is in.
    pub(super) fn new(span: ChartSpan, end: u64, w: f32) -> Self {
        let step = span.step();
        Axis {
            start: (end / step * step).saturating_sub(span.secs() - step),
            step,
            total: (span.secs() / step) as usize,
            w: w.max(1.),
        }
    }
    /// From the first second to the last one.
    pub(super) fn secs(&self) -> f64 {
        (self.total as u64 * self.step - 1) as f64
    }
    pub(super) fn x_of(&self, t: u64) -> f32 {
        ((t as f64 - self.start as f64) / self.secs()) as f32 * self.w
    }
    pub(super) fn t_of(&self, x: f32) -> u64 {
        let x = x.clamp(0., self.w);
        self.start + (f64::from(x / self.w) * self.secs()).round() as u64
    }
    /// The step a time is in.
    pub(super) fn step_of(&self, t: u64) -> usize {
        ((t.saturating_sub(self.start) / self.step) as usize).min(self.total - 1)
    }
    /// The first second of a column of `n`.
    pub(super) fn column(&self, c: usize, n: usize) -> u64 {
        self.start + (c * self.total / n.max(1)) as u64 * self.step
    }
    /// A stretch between two times, in whole steps: what it says is what it counts.
    pub(super) fn brush(&self, from: u64, to: u64) -> Brush {
        let cut = |t: u64| self.start + self.step_of(t) as u64 * self.step;
        Brush {
            from: cut(from),
            to: cut(to) + self.step - 1,
        }
    }
}

/// What the canvas paints.
pub(super) struct Scene {
    pub(super) cols: Vec<Option<f64>>,
    pub(super) peak: f64,
    /// Nothing moved in the whole span.
    pub(super) empty: bool,
    pub(super) lost: Vec<bool>,
    pub(super) hover: Option<usize>,
    /// The pitch of the columns, already whole device pixels.
    pub(super) pitch: f32,
    pub(super) on: Hsla,
    pub(super) off: Hsla,
    pub(super) hot: Hsla,
    pub(super) red: Hsla,
}

/// The columns: one a pitch, two device pixels of air between them, a faint ghost of the full
/// height behind each (the board's panel). A stretch without the adapter is a red floor. Where
/// BoltTorrent was not running, and in a span with no traffic at all, only the floor of each
/// column shows: a row of full-height ghosts and nothing in them read as a chart at its top.
pub(super) fn paint_columns(s: &Scene, bounds: Bounds<Pixels>, window: &mut Window) {
    let snap = Snap::new(window);
    let n = s.cols.len();
    let left = snap.edge(bounds.origin.x.as_f32());
    let top = bounds.origin.y.as_f32() + MARKS_H;
    let bottom = top + bars_h();
    let gap = 2. * snap.one();
    for (x, v) in s.cols.iter().enumerate() {
        let x0 = left + x as f32 * s.pitch;
        let x1 = x0 + s.pitch - gap;
        let r = [1.5, 1.5, 0., 0.];
        if s.lost.get(x).copied().unwrap_or(false) {
            snap.rect(window, [x0, top, x1, bottom], r, s.red.opacity(0.1));
            snap.rect(window, [x0, bottom - 2., x1, bottom], [0.; 4], s.red);
            continue;
        }
        if s.empty || v.is_none() {
            let floor = Hsla {
                a: (s.off.a * 2.).min(1.),
                ..s.off
            };
            snap.rect(window, [x0, bottom - 2., x1, bottom], [0.; 4], floor);
            continue;
        }
        snap.rect(window, [x0, top, x1, bottom], r, s.off);
        let l = level(*v, s.peak);
        if l <= 0. {
            continue;
        }
        let c = if s.hover == Some(x) {
            s.hot
        } else if x + 1 == n {
            s.on
        } else {
            s.on.opacity(s.on.a * 0.86)
        };
        let tall = (l * bars_h()).max(2.);
        snap.rect(window, [x0, bottom - tall, x1, bottom], r, c);
    }
}

/// What the chart counted: for how long BoltTorrent ran in each step, the series it draws, and
/// for downloads the disk's.
pub(super) struct Counted<'a> {
    pub(super) secs: &'a [u32],
    pub(super) series: &'a [u64],
    pub(super) disk: Option<&'a [u64]>,
}

/// What the pointer reads off the chart at `x`, over column `c`: the second under it in the half
/// hour, the column's average on the longer charts, or that BoltTorrent was not running.
pub(super) fn readout_at(
    of: Counted,
    span: ChartSpan,
    cols: &[Option<f64>],
    axis: &Axis,
    x: f32,
    c: usize,
) -> String {
    let offset = axis.total.saturating_sub(of.series.len());
    let off = L("BoltTorrent was not running", "BoltTorrent не работал");
    if span == ChartSpan::HalfHour {
        let t = axis.t_of(x);
        let i = axis.step_of(t).checked_sub(offset);
        let ran = i.and_then(|i| of.secs.get(i)).is_some_and(|s| *s > 0);
        let v = i.and_then(|i| of.series.get(i)).copied().unwrap_or(0);
        let said = if ran { speed(v) } else { off.to_owned() };
        return format!("{} · {said}", clock(t, true));
    }
    let said = match cols.get(c).copied().flatten() {
        Some(v) if v >= 1. => Lf!("on average {speed}", "в среднем {speed}", speed = speed(v as u64)),
        Some(_) => L("quiet", "тихо").to_owned(),
        None => {
            // Before the first step that was ever counted nobody knows.
            let first = of.secs.iter().position(|s| *s > 0).map(|i| i + offset);
            let known = first.is_some_and(|i| steps_of(c, cols.len(), axis.total).end > i);
            if known { off } else { L("not counted yet", "ещё не считали") }.to_owned()
        }
    };
    format!("{} · {said}", moment(axis.column(c, cols.len()), span, false))
}
