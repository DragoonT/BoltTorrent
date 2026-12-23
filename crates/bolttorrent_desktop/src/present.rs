//! How a torrent reads in the list: its colour and its one-line story (ui/src/app/present.ts).

use crate::{
    api::{
        Asked, CheckPhase, ContentHint, DirectRetry, DirectRow, EngineEvent, EventKind, Kind, StateName, Startup, StartupStep, Torrent,
    },
    format::{bytes, count, duration, percent},
    i18n::{L, Lf, Lang, lang},
    stops::{self, Stop},
    theme::glyph,
};

/// green: giving away; blue: busy (checking, downloading); gray: resting; red: needs a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Green,
    Blue,
    Gray,
    Red,
}

pub fn tone(t: &Torrent) -> Tone {
    match t.state {
        StateName::Seeding => Tone::Green,
        StateName::Checking | StateName::Moving | StateName::Downloading => Tone::Blue,
        StateName::Error => Tone::Red,
        // Waiting for the adapter is not the torrent's fault: the title bar and the graph say
        // it once.
        _ => Tone::Gray,
    }
}

/// What was asked of a torrent and has not begun (issue #50): the engine is still at something else.
/// As the details and Classic's Status column say it.
pub fn asked_word(asked: Asked) -> &'static str {
    match asked {
        Asked::Pause => L("Pausing…", "Пауза…"),
        Asked::Start => L("Starting…", "Запуск…"),
        Asked::Check => L("Will be checked", "Будет проверена"),
    }
}

/// `asked_word` in a row of the list.
fn asked_low(asked: Asked) -> &'static str {
    match asked {
        Asked::Pause => L("pausing…", "пауза…"),
        Asked::Start => L("starting…", "запуск…"),
        Asked::Check => L("will be checked", "будет проверена"),
    }
}

/// What the wait is for, after either.
fn asked_after() -> &'static str {
    L("once BoltTorrent is free", "когда программа освободится")
}

pub fn state_word(t: &Torrent) -> &'static str {
    if let Some(asked) = t.asked {
        return asked_low(asked);
    }
    match t.state {
        StateName::Seeding if t.kind == Kind::Intake => L("seeding", "раздаётся"),
        StateName::Seeding => L("sharing", "отдаёт"),
        StateName::Checking if t.check_waits() => L("waiting for check", "ждёт проверки"),
        StateName::Checking => L("checking", "проверка"),
        StateName::Moving => L("moving files", "перенос файлов"),
        StateName::Downloading => L("downloading", "качается"),
        StateName::Queued => L("queued", "в очереди"),
        StateName::Paused if check_paused(t) => L("check paused", "проверка на паузе"),
        // Why it stands (issue #39): the cause, never "completed", the word of the filters.
        StateName::Paused | StateName::Done => Stop::of(t).map_or("", Stop::low),
        StateName::Error => L("error", "ошибка"),
        StateName::WaitingAdapter => L("waiting for adapter", "ждёт адаптер"),
        StateName::WaitingNetwork => L("waiting for network", "ждёт сеть"),
        // Issue #24: «загрузка» reads as downloading in Russian; BoltTorrent opens its own list.
        StateName::Loading => L("waiting to load", "ещё не открыта"),
    }
}

/// How many full copies were given away (uploaded / chosen size).
pub fn copies(t: &Torrent) -> f64 {
    if t.selected_bytes > 0 {
        t.uploaded_bytes as f64 / t.selected_bytes as f64
    } else {
        0.0
    }
}

// ---- the trackers at a glance (issue #36) ------------------------------------------------------

pub use bolttorrent_core::status::{TrackerState, tracker_summary};

/// The word of a torrent's tracker state, as the column, its hint and the row say it.
pub fn tracker_state_word(s: TrackerState) -> &'static str {
    match s {
        TrackerState::Working => L("Working", "Работает"),
        TrackerState::Updating => L("Updating…", "Обновляется…"),
        TrackerState::NotWorking => L("Not working", "Не работает"),
        TrackerState::NotContacted => L("Not contacted yet", "Ещё не опрошен"),
        TrackerState::Disabled => L("No trackers", "Без трекеров"),
    }
}

/// The tracker cell: the best state of its trackers and, with more than one, how many work
/// («Работает 1/3»). Whether one that works sent a warning.
pub fn tracker_status(t: &Torrent) -> (TrackerState, String, bool) {
    let s = tracker_summary(&t.trackers);
    let word = tracker_state_word(s.state);
    let text = if s.total > 1 {
        format!("{word} {}/{}", s.working, s.total)
    } else {
        word.to_owned()
    };
    (s.state, text, s.state == TrackerState::Working && s.message.is_some())
}

/// Each tracker on a line of its own: its host (never the address, it may hold a key), what it
/// said, the swarm it counted and when it is asked next.
pub fn tracker_status_tip(t: &Torrent) -> Option<String> {
    if t.trackers.is_empty() {
        return None;
    }
    let lines: Vec<String> = t
        .trackers
        .iter()
        .map(|x| {
            let mut parts = vec![x.host.clone(), crate::views::details::tracker_sub(x)];
            if let Some(w) = x.warning.as_ref().filter(|_| x.error.is_none()) {
                parts.push(w.clone());
            }
            match (x.seeders, x.leechers) {
                (Some(s), Some(l)) => {
                    parts.push(Lf!("{s} seeds, {l} peers", "сидов {s}, пиров {l}"))
                }
                (Some(s), None) => parts.push(Lf!("{s} seeds", "сидов {s}")),
                (None, Some(l)) => parts.push(Lf!("{l} peers", "пиров {l}")),
                (None, None) if x.silent() => {
                    parts.push(L("doesn't report numbers", "не сообщает чисел").to_owned())
                }
                (None, None) => {}
            }
            if let Some(n) = x.next_announce_secs.filter(|_| !x.updating) {
                let d = if n < 60 { L("a minute", "минуту").to_owned() } else { duration(n) };
                parts.push(Lf!("next in {d}", "снова через {d}"));
            }
            parts.join(" · ")
        })
        .collect();
    Some(lines.join("\n"))
}

/// The row's fact about its trackers, while it runs and none of them answers.
pub fn tracker_fact(t: &Torrent) -> Option<String> {
    if !matches!(t.state, StateName::Downloading | StateName::Seeding) {
        return None;
    }
    let s = tracker_summary(&t.trackers);
    (s.state == TrackerState::NotWorking).then(|| {
        let n = s.total;
        if n > 1 {
            Lf!("no tracker works, 0/{n}", "трекеры не работают, 0/{n}")
        } else {
            L("tracker not working", "трекер не работает").to_owned()
        }
    })
}

/// `story` with the tracker fact after its first part, where a narrow row keeps it longest.
pub fn with_tracker_fact(story: String, t: &Torrent) -> String {
    let Some(fact) = tracker_fact(t) else {
        return story;
    };
    match story.split_once(" · ") {
        Some((first, rest)) => format!("{first} · {fact} · {rest}"),
        None if story.is_empty() => fact,
        None => format!("{story} · {fact}"),
    }
}

fn downloaded() -> String {
    L("downloaded", "скачано").to_owned()
}

/// "sent 140 MB".
fn sent(t: &Torrent) -> String {
    if t.uploaded_bytes == 0 {
        return L("nothing sent yet", "пока ничего не отдано").to_owned();
    }
    let sent = bytes(t.uploaded_bytes);
    Lf!("sent {sent}", "отдано {sent}")
}

/// What a seed gave back, and of how much: «отдано 140 МБ из 3,4 ГБ» up to its limit, the twin of
/// a download's «856 МБ из 1,3 ГБ», so that nobody has to know what a ratio is. Without that limit,
/// what holds it instead, or how far the next milestone is.
fn given_back(t: &Torrent) -> Vec<String> {
    if t.ratio_limit == Some(0.) {
        return vec![L("don't seed", "не раздавать").to_owned()];
    }
    if let Some(limit) = crate::miles::goal_limit(t) {
        let all = bytes((limit * t.selected_bytes as f64) as u64);
        let part = bytes(t.uploaded_bytes);
        return vec![Lf!("sent {part} of {all}", "отдано {part} из {all}")];
    }
    let mut out = vec![sent(t)];
    match (t.seed_time_limit_mins, t.inactive_limit_mins) {
        (Some(m), _) => {
            let d = duration(u64::from(m) * 60);
            out.push(Lf!("seeding for {d} at most", "раздаём не дольше {d}"));
        }
        (None, Some(m)) => {
            let d = duration(u64::from(m) * 60);
            out.push(Lf!("seeding until idle for {d}", "раздаём до простоя в {d}"));
        }
        (None, None) if t.uploaded_bytes > 0 => out.extend(crate::miles::ahead(t)),
        (None, None) => {}
    }
    out
}

fn peers(t: &Torrent) -> String {
    if t.peers_connected > 0 {
        count(
            t.peers_connected as u64,
            ["peer", "peers"],
            ["пир", "пира", "пиров"],
        )
    } else {
        L("no peers yet", "пиров пока нет").to_owned()
    }
}

fn ordinal(n: u32) -> String {
    let suffix = if (11..=13).contains(&(n % 100)) {
        "th"
    } else {
        ["th", "st", "nd", "rd"]
            .get((n % 10) as usize)
            .unwrap_or(&"th")
    };
    format!("{n}{suffix}")
}

/// "queued, 2nd in line".
fn queued_text(n: Option<u32>) -> String {
    match n {
        Some(n) if n > 0 => Lf!("queued, {nth} in line", "в очереди, {n}-я", nth = ordinal(n)),
        _ => L("queued", "в очереди").to_owned(),
    }
}

/// The place in the queue where the speed of a running one stands: "2nd in line", and in fewer
/// letters.
pub fn place_in_line(n: u32) -> (String, String) {
    if n == 0 {
        let s = L("queued", "в очереди").to_owned();
        return (s.clone(), s);
    }
    (
        Lf!("{nth} in line", "{n}-я в очереди", nth = ordinal(n)),
        // translators: The place in the queue in as few letters as it can be: "2nd", or only {n}.
        Lf!("{nth}", "{n}-я", nth = ordinal(n)),
    )
}

/// How much of a download is here: the line of one that waits, where its place is said elsewhere.
pub fn what_is_here(t: &Torrent) -> String {
    let size = bytes(t.selected_bytes);
    let mut parts = vec![if t.progress_bytes > 0 {
        let here = bytes(t.progress_bytes);
        Lf!("{here} of {size}", "{here} из {size}")
    } else {
        Lf!("{size}, not started yet", "{size}, ещё не начата")
    }];
    parts.extend(rest_words(t));
    parts.extend(t.direct.as_ref().map(|d| d.host.clone()));
    parts.join(" · ")
}

/// Issue #9: the check of its files was paused midway (the engine keeps where it stood). It reads
/// every file again once started: what is whole on disk is not known till then.
pub fn check_paused(t: &Torrent) -> bool {
    t.state == StateName::Paused && t.check.is_some()
}

/// What is on disk waits for a check: its turn has not come, or the check was paused midway; or
/// a download unfinished last time is not opened yet at a start (issue #24: the list keeps
/// whether it was finished, not how much of it is here, and the engine sends 0). No share of it
/// is shown then, neither the last one nor 0 %: a dash, and the words of [`check_aside`] or
/// [`line`].
pub fn share_unknown(t: &Torrent) -> bool {
    // Issue #46: the server did not say how large its file is.
    if let Some(d) = &t.direct {
        return !d.size_known && !t.finished;
    }
    // Issue #32: of one that downloads before its check is over, what is here for sure is known.
    t.rest.is_none()
        && (t.check_waits() || check_paused(t) || (t.state == StateName::Loading && !t.finished))
}

/// Issue #32: a download gets what is missing at once, and its files on the disk wait for their
/// check or are read meanwhile: how much of them is not read yet, or how far their check is. A
/// part of a line («800 MB waiting for check», «checking files, 34%»); None where the state
/// itself is the check's.
pub fn rest_words(t: &Torrent) -> Option<String> {
    // Issue #42: files somebody waits for, whatever the torrent does.
    if t.state != StateName::Error
        && let Some(words) = crate::views::check_files::row_words(t)
    {
        return Some(words);
    }
    let rest = t.rest.filter(|_| !t.state.on_files() && t.state != StateName::Error)?;
    let left = bytes(rest.bytes);
    Some(match rest.fraction {
        Some(f) => {
            let p = percent(f64::from(f));
            Lf!("checking files, {p}", "проверка файлов, {p}")
        }
        None if t.state == StateName::Downloading => {
            Lf!("{left} waiting for check", "{left} ждут проверки")
        }
        // It stands: nothing is read till it goes on.
        None => Lf!("{left} not checked yet", "{left} ещё не проверено"),
    })
}

/// The same under Classic's bars, as [`check_aside`]: the word, then what follows it.
pub fn rest_aside(t: &Torrent) -> Option<(&'static str, String)> {
    let rest = t.rest.filter(|r| r.fraction.is_none())?;
    let left = bytes(rest.bytes);
    match t.state {
        StateName::Downloading => Some((
            L("Waiting for check", "Ждёт проверки"),
            Lf!(
                "{left} on the disk; what is missing downloads meanwhile",
                "{left} на диске; недостающее пока качается",
            ),
        )),
        StateName::Paused | StateName::Queued => Some((
            L("Not checked yet", "Ещё не проверено"),
            Lf!("{left} on the disk", "{left} на диске"),
        )),
        _ => None,
    }
}

/// A time left would mean nothing now: a dash for it, not the ∞ of a download that stands for
/// want of speed (queued, paused, nobody to download from). Nothing is left (finished, or seeded
/// through the VPN as it is), its files are checked or moved, it is in error, what it has waits
/// for a check, or it waits for its session or its turn to be loaded.
pub fn no_time_left(t: &Torrent) -> bool {
    t.finished
        || t.kind == Kind::Air
        || t.state.on_files()
        || share_unknown(t)
        || matches!(
            t.state,
            StateName::Error
                | StateName::Loading
                | StateName::WaitingNetwork
                | StateName::WaitingAdapter
        )
}

/// Seconds until all of `list` that runs or waits its turn is here, at the speeds of now: what the
/// queue's tile, the mini window and the panel of several picked say. No sooner than the slowest
/// of them says of itself in the list, and no sooner than all that is to come takes at their speeds
/// together (the rest of the queue comes after those that run). None while nothing comes in.
pub fn all_done_in<'a>(list: impl IntoIterator<Item = &'a Torrent>) -> Option<u64> {
    let (mut left, mut rate, mut slowest) = (0u128, 0u128, 0u64);
    for t in list.into_iter().filter(|t| t.kind == Kind::Intake && !t.finished) {
        match t.state {
            StateName::Downloading => {
                rate += u128::from(t.down_bps);
                slowest = slowest.max(t.eta_secs.filter(|_| t.down_bps > 0).unwrap_or(0));
            }
            StateName::Queued => {}
            _ => continue,
        }
        left += u128::from(t.selected_bytes.saturating_sub(t.progress_bytes));
    }
    if left == 0 || rate == 0 {
        return None;
    }
    Some(u64::try_from(left.div_ceil(rate)).unwrap_or(u64::MAX).max(slowest))
}

/// What was asked of it and has not begun (issue #50), or a check that reads nothing now, as the
/// details say it: the word, then what follows. The same
/// words in Tablo's status line and under Classic's bars.
pub fn check_aside(t: &Torrent) -> Option<(&'static str, &'static str)> {
    // Short: a narrow column cuts what follows the word.
    if let Some(asked) = t.asked {
        Some((asked_word(asked), asked_after()))
    } else if t.check_waits() {
        Some((
            L("Waiting for check", "Ждёт проверки"),
            L("in the line of checks", "в очереди проверок"),
        ))
    } else if check_paused(t) {
        Some((
            L("Check paused", "Проверка на паузе"),
            L("starts over when resumed", "начнётся заново"),
        ))
    } else {
        None
    }
}

/// Issue #9: what the check of the files reads now, as the details say it: the word, then the
/// file and how far into it («Checking» · «Episode 3.mkv, 1.2 GB of 4.0 GB»). A quick check of
/// the saved progress reads a few pieces of each file: it counts them. None while nothing is read.
pub fn check_now(t: &Torrent) -> Option<(&'static str, String)> {
    // Issue #42: a file somebody asked about.
    if let Some(f) = t.file_check.as_ref().and_then(|c| c.file.as_ref()) {
        let (name, a, b) = (f.path.last().cloned().unwrap_or_default(), bytes(f.checked), bytes(f.length));
        return Some((
            L("Checking a file", "Проверяется файл"),
            Lf!("{name}, {a} of {b}", "{name}, {a} из {b}"),
        ));
    }
    // Issue #32: a download's files are read while it goes on.
    let reads = t.state == StateName::Checking
        || (t.state == StateName::Downloading && t.rest.is_some_and(|r| r.fraction.is_some()));
    let c = t.check.as_ref().filter(|_| reads)?;
    let f = c.file.as_ref()?;
    let name = f.path.last().cloned().unwrap_or_default();
    Some(match c.phase {
        CheckPhase::Quick { done, total } => (
            L("Quick check", "Быстрая проверка"),
            Lf!("{name}, piece {done} of {total}", "{name}, кусок {done} из {total}"),
        ),
        CheckPhase::Full | CheckPhase::Waiting => {
            let (a, b) = (bytes(f.checked), bytes(f.length));
            (
                L("Checking", "Проверяется"),
                Lf!("{name}, {a} of {b}", "{name}, {a} из {b}"),
            )
        }
    })
}

/// The second line of a list row. `queue_no` is the place in line among queued torrents.
pub fn line(t: &Torrent, queue_no: Option<u32>) -> String {
    if let Some(d) = t.direct.as_ref().filter(|_| t.state != StateName::Error) {
        return file_line(t, d);
    }
    if let Some(asked) = t.asked {
        return format!("{} · {}", asked_low(asked), asked_after());
    }
    match t.state {
        StateName::Error => {
            // In the row's lower case, like the other lines; the details say it as a sentence.
            // A torrent's error is its own (files, storage), not a tracker's: a path holding a
            // network word must not read as "the tracker's address was not found".
            return t.error.as_deref().map_or_else(
                || L("error", "ошибка").to_owned(),
                |e| after_colon(&engine_text(e)),
            );
        }
        StateName::Checking if t.check_waits() => {
            // The words of `check_aside`: the row, the details and Classic's pane say the same.
            return L(
                "waiting for check · in the line of checks",
                "ждёт проверки · в очереди проверок",
            )
            .to_owned();
        }
        StateName::Checking => {
            let p = percent(t.check_fraction.unwrap_or(0.0) as f64);
            // A quick check reads a few pieces against the progress saved last time.
            if t.check.as_ref().is_some_and(|c| matches!(c.phase, CheckPhase::Quick { .. })) {
                return Lf!("quick check · {p}", "быстрая проверка · {p}");
            }
            return Lf!("checking files · {p}", "проверка файлов · {p}");
        }
        // What it had is not known until the check runs again: no «0 B of 4 GB».
        StateName::Paused if check_paused(t) => {
            return L(
                "check paused · starts over when resumed",
                "проверка на паузе · начнётся заново",
            )
            .to_owned();
        }
        StateName::Moving => {
            let p = percent(t.check_fraction.unwrap_or(0.0) as f64);
            return Lf!("moving files · {p}", "перенос файлов · {p}");
        }
        _ => {}
    }
    let mut parts: Vec<String> = Vec::new();
    if t.kind == Kind::Air {
        if let Some(stop) = Stop::of(t) {
            parts.push(stop.low().to_owned());
            if stop == Stop::Limit {
                parts.extend(stops::limit_facts_short(t));
            }
            parts.push(sent(t));
        } else if t.state == StateName::Seeding {
            parts.extend(given_back(t));
            parts.push(peers(t));
        } else {
            parts.push(sent(t));
        }
        parts.extend(rest_words(t));
        return parts.join(" · ");
    }
    let of = |a: u64, b: u64| {
        let (a, b) = (bytes(a), bytes(b));
        Lf!("{a} of {b}", "{a} из {b}")
    };
    match t.state {
        StateName::Downloading => {
            parts.push(of(t.progress_bytes, t.selected_bytes));
            parts.extend(rest_words(t));
            if let Some(eta) = t.eta_secs.filter(|_| t.down_bps > 0) {
                let d = crate::format::eta(eta);
                parts.push(Lf!("{d} left", "ещё {d}"));
            }
            parts.push(peers(t));
        }
        StateName::Queued => {
            parts.push(queued_text(queue_no));
            parts.push(bytes(t.selected_bytes));
            parts.extend(rest_words(t));
        }
        // Its sign and the right column say that it stands; what stopped it but its person, the
        // line says first (issue #39).
        StateName::Paused => {
            if let Some(stop) = Stop::of(t).filter(|s| *s != Stop::ByHand) {
                parts.push(stop.low().to_owned());
            }
            if t.finished {
                parts.extend([downloaded(), sent(t)]);
            } else {
                parts.push(of(t.progress_bytes, t.selected_bytes));
            }
            parts.extend(rest_words(t));
        }
        StateName::Seeding => {
            parts.push(downloaded());
            parts.extend(given_back(t));
            if t.peers_connected > 0 {
                parts.push(peers(t));
            }
            parts.extend(rest_words(t));
        }
        // Which limit, with its numbers: "limit reached · ratio 3.00 of 3.00".
        StateName::Done => {
            parts.push(Stop::Limit.low().to_owned());
            parts.push(stops::limit_facts_short(t).unwrap_or_else(|| sent(t)));
            parts.extend(rest_words(t));
        }
        // The chip says what is going on; the line keeps the numbers: nothing is lost while it
        // waits to be loaded.
        StateName::WaitingAdapter | StateName::WaitingNetwork | StateName::Loading => {
            // Nothing else in the row says it waits to be loaded: its word first, as a check
            // waiting its turn has («ждёт проверки · …»).
            if t.state == StateName::Loading {
                parts.push(state_word(t).to_owned());
            }
            parts.push(if t.finished {
                format!("{} · {}", downloaded(), sent(t))
            } else if share_unknown(t) {
                // Issue #24: what comes once it is open (it downloads on), not a «0 B of» that
                // reads as lost.
                let size = bytes(t.selected_bytes);
                Lf!("not finished · {size}", "не докачана · {size}")
            } else {
                of(t.progress_bytes, t.selected_bytes)
            })
        }
        StateName::Error | StateName::Checking | StateName::Moving => {}
    }
    if t.note.is_some() {
        // The details say which file and why.
        parts.push(L("a moved file's original stays", "оригинал перенесённого файла остался").to_owned());
    }
    parts.join(" · ")
}

/// The line of a file from a link (issue #46): how much is here, and where it comes from.
fn file_line(t: &Torrent, d: &DirectRow) -> String {
    let mut parts: Vec<String> = Vec::new();
    match t.state {
        StateName::Paused => parts.extend(Stop::of(t).filter(|s| *s != Stop::ByHand).map(|s| s.low().to_owned())),
        StateName::Done | StateName::Queued | StateName::WaitingNetwork => parts.push(state_word(t).to_owned()),
        _ => {}
    }
    if t.finished {
        parts.push(bytes(t.total_bytes));
    } else {
        parts.push(how_much(t, d));
    }
    if let Some(again) = &d.retry {
        parts.push(asked_again(again));
    } else if let Some(eta) = t.eta_secs.filter(|_| t.state == StateName::Downloading && t.down_bps > 0) {
        let time = crate::format::eta(eta);
        parts.push(Lf!("{time} left", "ещё {time}"));
    }
    parts.push(d.host.clone());
    parts.join(" · ")
}

/// "12 MB of 40 MB", or only what came while the server does not say how much there is.
pub fn how_much(t: &Torrent, d: &DirectRow) -> String {
    let here = bytes(t.progress_bytes);
    if d.size_known {
        let all = bytes(t.total_bytes);
        Lf!("{here} of {all}", "{here} из {all}")
    } else {
        Lf!("{here}, size unknown", "{here}, размер неизвестен")
    }
}

/// When a file from a link that failed is asked for again.
pub fn asked_again(r: &DirectRetry) -> String {
    if r.in_secs == 0 {
        return L("trying again now", "пробуем снова").to_owned();
    }
    let time = soon(r.in_secs);
    Lf!("trying again in {time}", "попробуем снова через {time}")
}

/// A short wait that is watched: in seconds under a minute.
pub fn soon(secs: u64) -> String {
    match secs {
        0..60 => Lf!("{n} s", "{n} с", n = secs),
        _ => duration(secs),
    }
}

/// A tracker's or a torrent's error in plain words. Network errors come from the OS in its own
/// wording, and the common ones read better said simply; the rest goes through
/// [`engine_text`]. Where a view keeps the original in a tooltip, it stays there.
pub fn human_error(text: &str) -> String {
    let host = text
        .split_once(" · ")
        .map(|(h, _)| h)
        .filter(|h| !h.is_empty() && !h.contains(char::is_whitespace) && !h.contains('·'));
    let say = |s: &str| match host {
        Some(h) => format!("{h}{colon}{s}", colon = crate::i18n::colon()),
        None => s.to_owned(),
    };
    let rest = match host {
        Some(h) => &text[h.len() + " · ".len()..],
        None => text,
    };
    // A torrent's own trouble first: its text may mention a path or a size that looks like a
    // network word.
    if let Some(s) = whole_text(rest) {
        return say(&s);
    }
    let t = rest.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    if has(&["actively refused", "10061", "connection refused"]) {
        return say(L(
            "the tracker refuses connections",
            "трекер не принимает соединения",
        ));
    }
    if has(&["timed out", "timedout", "time out", "timeout", "10060"]) {
        return say(L(
            "the tracker did not answer in time",
            "трекер не ответил вовремя",
        ));
    }
    if has(&[
        "no such host",
        "failed to lookup",
        "looking up",
        "dns",
        "name resolution",
        "11001",
    ]) {
        return say(L(
            "the tracker's address was not found",
            "не найден адрес трекера",
        ));
    }
    if has(&["certificate", "tls", "ssl"]) {
        return say(L(
            "secure connection failed",
            "ошибка защищённого соединения",
        ));
    }
    if has(&["unreachable", "10051", "10065"]) {
        return say(L("the tracker can't be reached", "трекер недоступен"));
    }
    if has(&["reset by peer", "10054", "broken pipe"]) {
        return say(L(
            "the tracker dropped the connection",
            "трекер оборвал соединение",
        ));
    }
    // The library's words when the other side hung up or never spoke, address and all.
    if t.starts_with("error sending request") || has(&["connection closed before message"]) {
        return say(L(
            "no answer from the tracker",
            "трекер не ответил на запрос",
        ));
    }
    // The tracker answered, but with an error of its own: its words are kept.
    if let Some(code) = rest.strip_prefix("tracker responded with HTTP ") {
        return say(&Lf!("the tracker answered with HTTP {code}", "трекер ответил ошибкой HTTP {code}"));
    }
    let refusal = rest
        .strip_prefix("tracker returned failure. Failure reason: ")
        .or_else(|| rest.strip_prefix("remote errored: "));
    if let Some(why) = refusal {
        return say(&Lf!("the tracker refused: {why}", "трекер отказал: {why}"));
    }
    say(&engine_text(rest))
}

/// The download session's start with its list (issue #12): the title bar, the status bar, the
/// big card and the tray say its step and how far it got, so a long start does not look like a
/// hang. «Loading torrents 1250 / 3163 · 40%».
pub fn startup_text(s: &Startup) -> String {
    let (done, total) = (s.done.min(s.total), s.total);
    let part = percent(startup_part(s).into());
    match s.step {
        StartupStep::Opening => L("Opening the network…", "Открываем сеть…").to_owned(),
        StartupStep::Loading => Lf!(
            "Loading torrents {done} / {total} · {part}",
            "Открываем раздачи: {done} из {total} · {part}",
        ),
        StartupStep::Checking => Lf!(
            "Checking torrents {done} / {total} · {part}",
            "Проверяем раздачи: {done} из {total} · {part}",
        ),
    }
}

/// Its short form, for a narrow title bar: «1250 / 3163».
pub fn startup_short(s: &Startup) -> String {
    match s.step {
        StartupStep::Opening => L("Opening…", "Открываем…").to_owned(),
        _ => format!("{} / {}", s.done.min(s.total), s.total),
    }
}

/// How far its step got, 0..=1, for a bar: none while the session opens.
pub fn startup_part(s: &Startup) -> f32 {
    match s.step {
        StartupStep::Opening => 0.0,
        _ => s.done.min(s.total) as f32 / s.total.max(1) as f32,
    }
}

/// The rest of it, for a tooltip: the time left, the download it is at, and where the downloads
/// are. «About 2 min left · now: Ubuntu 24.04» and «Waiting to load 1913 · waiting for check
/// 12 · checking 2 · ready 1100 · seeding 136».
pub fn startup_details(s: &Startup) -> String {
    let mut now = Vec::new();
    if let Some(secs) = s.eta_secs {
        now.push(Lf!("About {time} left", "Осталось около {time}", time = duration(secs.max(1))));
    }
    if let Some(name) = &s.current {
        now.push(Lf!("now: {name}", "сейчас: {name}"));
    }
    let where_ = [
        (s.load_waiting, L("waiting to load", "ещё не открыты")),
        (s.check_waiting, L("waiting for check", "ждут проверки")),
        (s.checking, L("checking", "проверяются")),
        (s.ready, L("ready", "готовы")),
        (s.seeding, L("seeding", "раздаются")),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{what} {n}"))
    .collect::<Vec<_>>()
    .join(" · ");
    let mut lines: Vec<String> = Vec::new();
    if !now.is_empty() {
        lines.push(upper_first(&now.join(" · ")));
    }
    if !where_.is_empty() {
        lines.push(upper_first(&where_));
    }
    lines.join("\n")
}

/// What the engine said (an error, a notice), in the reader's words. The engine writes
/// English, as a chain of reasons "outer: inner: cause"; in another language each link it sends
/// often is said in that one, and a link it does not know keeps the engine's words (a reason in
/// English beats none). A path or a name in it stays as it is.
pub fn engine_text(text: &str) -> String {
    let text = text.trim();
    if let Some(s) = whole_text(text) {
        return s;
    }
    if lang() == Lang::En {
        return text.to_owned();
    }
    let parts: Vec<String> = text
        .split(": ")
        .enumerate()
        .map(|(i, part)| match part_text(part) {
            // Only the first link starts the sentence.
            Some(said) if i > 0 => after_colon(&said),
            Some(said) => said,
            None => part.to_owned(),
        })
        .collect();
    parts.join(crate::i18n::colon())
}

/// What went wrong and no more, for a place without room for the sentence: the last link of the
/// chain («не удалось записать "a.mkv": на диске нет места» → «на диске нет места»), or the
/// beginning of a sentence that has its numbers and its advice after it.
pub fn error_brief(text: &str) -> String {
    if files_missing(text) {
        return L("the files do not match", "файлы не совпадают").to_owned();
    }
    // The system's own words are a sentence with a number: in English the cause is said shorter.
    if lang() == Lang::En
        && let Some(cause) = os_error(text.trim())
        && DISK_CAUSES.contains(&cause)
    {
        return cause.to_owned();
    }
    let said = engine_text(text);
    let brief = match whole_text(text.trim()) {
        Some(whole) => whole.split([':', '.', '：', '。']).next().map(str::to_owned),
        None => said.rsplit(crate::i18n::colon()).next().map(str::to_owned),
    };
    let brief = brief.map(|b| b.trim().trim_end_matches(crate::i18n::STOPS).to_owned());
    after_colon(&brief.filter(|b| !b.is_empty()).unwrap_or(said))
}

/// The causes a disk has, as [`os_error`] says them in English on either system.
const DISK_CAUSES: [&str; 8] = [
    "the disk is full",
    "no access",
    "the file is in use",
    "file not found",
    "folder not found",
    "the drive is not ready",
    "the disk is read-only",
    "the disk could not be read or written",
];

/// `s` to follow a colon: its first letter in lower case, unless it starts a name or an
/// abbreviation ("HTTP", "TorrentVPN", "E:\").
pub fn after_colon(s: &str) -> String {
    let word = s.split_whitespace().next().unwrap_or("");
    let mut chars = word.chars();
    let plain = matches!(
        (chars.next(), chars.next()),
        (Some(a), Some(b)) if a.is_uppercase() && b.is_lowercase()
    ) && !chars.any(char::is_uppercase);
    if !plain {
        return s.to_owned();
    }
    let mut chars = s.chars();
    chars
        .next()
        .map(|a| a.to_lowercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The engine's messages that are one sentence with colons inside, which [`engine_text`] must
/// not cut at them: they are said whole, in English too where the engine's numbers would read
/// badly (raw byte counts).
fn whole_text(text: &str) -> Option<String> {
    if let Some(said) = no_file_window(text) {
        return Some(said);
    }
    // librqbit, a torrent set to seed only whose files are gone or changed.
    if let Some(rest) = text.strip_prefix("The files do not match the torrent: verified ") {
        let (done, rest) = rest.split_once(" of ")?;
        let (total, _) = rest.split_once(" bytes")?;
        let (done, total) = (bytes(done.parse().ok()?), bytes(total.parse().ok()?));
        return Some(Lf!(
            "The files do not match the torrent: {done} of {total} verified. Choose the folder with the complete original files and check again",
            "Файлы не совпадают с торрентом: сверено {done} из {total}. Укажите папку с полными исходными файлами и проверьте снова",
        ));
    }
    // bolttorrent_core's engine/trust.rs: a piece taken on trust that failed before its upload
    // (issue #21). The names of the files stay as they are.
    if lang() == Lang::En {
        return None;
    }
    // "a.mkv, b.mkv and 3 more"
    let more = |files: &str| match files.rsplit_once(" and ").map(|(head, n)| (head, n.strip_suffix(" more"))) {
        Some((head, Some(n))) => Lf!("{head} and {n} more", "{head} и ещё {n}"),
        _ => files.to_owned(),
    };
    if let Some(rest) = text.strip_prefix("Piece ")
        && let Some((piece, rest)) = rest.split_once(" in ")
    {
        let rest = rest.strip_suffix(". Nothing of it was sent. All files are checked again")?;
        if let Some(files) = rest.strip_suffix(" did not match its hash before upload") {
            return Some(Lf!(
                "Piece {piece} in {files} did not match its hash before upload. Nothing of it was sent. All files are checked again",
                "Кусок {piece} в {files} не совпал с хешем перед отдачей. Из него ничего не отправлено. Все файлы проверяются заново",
                files = more(files),
            ));
        }
        let (files, why) = rest.split_once(" could not be read before upload (")?;
        return Some(Lf!(
            "Piece {piece} in {files} could not be read before upload ({why}). Nothing of it was sent. All files are checked again",
            "Кусок {piece} в {files} не прочитался перед отдачей ({why}). Из него ничего не отправлено. Все файлы проверяются заново",
            files = more(files),
            why = why.strip_suffix(')').unwrap_or(why),
        ));
    }
    if text.trim_end_matches('.') == "Expected a magnet: link" {
        return Some(L("Expected a magnet: link", "Нужна magnet-ссылка").to_owned());
    }
    // bolttorrent_core's check of a folder for Air (`Analysis::problem`).
    if let Some(rest) = text.strip_prefix("In ")
        && let Some((folder, rest)) = rest.split_once(", found ")
        && let Some((found, rest)) = rest.split_once(" of ")
        && let Some((total, rest)) = rest.split_once(" files. ")
    {
        let parts: Vec<String> = rest
            .split("; ")
            .map(|part| {
                if let Some(names) = part.strip_prefix("missing files: ") {
                    Lf!("missing files: {names}", "нет файлов: {names}", names = more(names))
                } else if let Some(names) = part.strip_prefix("size mismatch: ") {
                    Lf!("size mismatch: {names}", "другой размер: {names}", names = more(names))
                } else {
                    part.to_owned()
                }
            })
            .collect();
        return Some(Lf!(
            "In {folder}, found {found} of {files}. {parts}",
            "В {folder} найдено {found} из {files}. {parts}",
            files = count(total.parse().ok()?, ["file", "files"], ["файла", "файлов", "файлов"]),
            parts = upper_first(&parts.join("; ")),
        ));
    }
    // A port fallback ("Air port 51413 is reserved or in use. Using port 50122."; without
    // "Air" for the regular network, and with "Intake" in journals up to 2.2.0).
    if let Some((of, rest)) = text.split_once(" is reserved or in use. Using port ")
        && let Some((whose, old)) = of.rsplit_once(' ')
    {
        let new = rest.trim_end_matches('.');
        let tab = match whose {
            "Air port" => L("Air", "Эфир"),
            "Port" | "Intake port" => "BoltTorrent",
            _ => return None,
        };
        return Some(if !cfg!(windows) {
            Lf!("Port {old} is in use: {tab} listens on port {new}", "Порт {old} занят: {tab} слушает порт {new}")
        } else {
            Lf!(
                "Port {old} is in use or reserved by Windows: {tab} listens on port {new}",
                "Порт {old} занят или зарезервирован Windows: {tab} слушает порт {new}",
            )
        });
    }
    None
}

/// `s` with its first letter in upper case.
fn upper_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(a) => a.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// One link of the engine's chain of reasons in the reader's words; None for one not known here.
fn part_text(s: &str) -> Option<String> {
    let s = s.trim().trim_end_matches('.');
    // What a move of single files left (bolttorrent_core's engine/moves/files.rs): the reason
    // first, then the way out.
    const LEFT: &[(&str, &str)] = &[
        (
            ". Close the program that holds it, or delete it yourself; Check again tries at once",
            ". Закройте программу, которая его держит, или удалите его сами; «Проверить снова» \
             попробует сразу",
        ),
        // Of a download taken off the list: nothing to check again.
        (
            ". Close the program that holds it, or delete it yourself",
            ". Закройте программу, которая его держит, или удалите его сами",
        ),
        (". Delete it if you do not need it", ". Удалите его, если он не нужен"),
        (
            ". Its other files move once that is done; Check again tries at once",
            ". Остальные файлы перенесутся после этого; «Проверить снова» попробует сразу",
        ),
    ];
    for (en, ru) in LEFT {
        if let Some(why) = s.strip_suffix(en) {
            let why = part_text(why).unwrap_or_else(|| why.to_owned());
            return Some(format!("{why}{}", L(en, ru)));
        }
    }
    const FIXED: &[(&str, &str)] = &[
        ("Engine stopped", "Движок остановлен"),
        // What a move of single files left (bolttorrent_core's engine/moves).
        ("A move of its files cannot be ended", "Перенос файлов не удаётся закончить"),
        (
            "The original of a moved file is still open in another program. Try again in a few \
             minutes",
            "Оригинал перенесённого файла ещё открыт в другой программе. Попробуйте через \
             несколько минут",
        ),
        (
            "its copy was renamed or moved since, so it is not deleted",
            "его копию с тех пор переименовали или перенесли, поэтому он не удалён",
        ),
        (
            "the file has another name in the torrent now, so it is not deleted",
            "у файла теперь другое имя в торренте, поэтому он не удалён",
        ),
        (
            "the download has its file there again, so it is not deleted",
            "загрузка снова держит там свой файл, поэтому он не удалён",
        ),
        // The import from qBittorrent (bolttorrent_services::qb_import).
        (
            "qBittorrent is open. Close it first",
            "qBittorrent открыт. Сначала закройте его",
        ),
        (
            "it saves its list when it quits",
            "он сохраняет список при выходе",
        ),
        ("The import is already running", "Перенос уже идёт"),
        (
            "There is no qBittorrent on this computer",
            "На этом компьютере нет qBittorrent",
        ),
        ("qBittorrent's list is empty", "Список qBittorrent пуст"),
        // BEP 52 (v2 and hybrid torrents) and the torrent creator.
        ("Torrent creation cancelled", "Создание торрента отменено"),
        ("Invalid web seed URL", "Неверный адрес HTTP-источника"),
        ("Magnet link has no info hash", "В magnet-ссылке нет хеша"),
        (
            "no peer sent the v2 piece layers of this torrent",
            "ни один пир не прислал хеши v2 этого торрента",
        ),
        (
            "the peers did not send all piece layers",
            "пиры прислали не все хеши v2",
        ),
        (
            "a v2 torrent needs a piece size that is a power of two of at least 16 KiB",
            "торренту v2 нужен размер куска — степень двойки, не меньше 16 КБ",
        ),
        // Renaming files of a download (bolttorrent_core::disk) and the piece order.
        ("Type a name", "Введите имя"),
        (
            "A name cannot contain any of \\/:*?\"<>|",
            "В имени не может быть знаков \\/:*?\"<>|",
        ),
        (
            "A name cannot contain control characters",
            "В имени не может быть управляющих символов",
        ),
        (
            "A name cannot end with a dot or a space",
            "Имя не может кончаться точкой или пробелом",
        ),
        (
            "A name cannot end with .!qB, which marks unfinished files",
            "Имя не может кончаться на .!qB: так помечаются недокачанные файлы",
        ),
        ("The name is too long", "Слишком длинное имя"),
        // The ending of unfinished files (bolttorrent_core::disk::validate_incomplete_suffix).
        (
            "The ending of unfinished files must start with a dot",
            "Окончание недокачанных файлов начинается с точки",
        ),
        ("Type the ending after the dot", "Допишите окончание после точки"),
        (
            "The ending of unfinished files can be 24 characters at most",
            "Окончание недокачанных файлов может быть не длиннее 24 знаков",
        ),
        (
            "The ending cannot contain any of \\/:*?\"<>|",
            "В окончании не может быть знаков \\/:*?\"<>|",
        ),
        (
            "The ending cannot contain spaces or control characters",
            "В окончании не может быть пробелов и управляющих символов",
        ),
        ("The ending cannot end with a dot", "Окончание не может кончаться точкой"),
        (
            "This ending would let an unfinished file run or open on a double click",
            "С таким окончанием недокачанный файл запустится или откроется двойным щелчком",
        ),
        (
            "Finished files have this ending. Choose one that no file has, such as .part",
            "Такое окончание бывает у готовых файлов. Выберите другое, например .part",
        ),
        (
            "Choose a file or a folder to rename",
            "Выберите файл или папку",
        ),
        (
            "No such file or folder in the torrent",
            "В торренте нет такого файла или папки",
        ),
        (
            "Air only seeds, it has no pieces to download",
            "Эфир только раздаёт, качать ему нечего",
        ),
        (
            "Files seeded in Air are never renamed. Air seeds your originals as they are",
            "Файлы Эфира не переименовываются: Эфир раздаёт ваши оригиналы как есть",
        ),
        ("Internal error", "Внутренняя ошибка"),
        ("Torrent error", "Ошибка раздачи"),
        ("Torrent not found in the list", "Раздачи нет в списке"),
        (
            "It is not kept any more. Add it again",
            "Прошло больше десяти минут. Добавьте её заново",
        ),
        (
            "Torrent is not open in the session",
            "Раздача не открыта в сессии",
        ),
        (
            "The torrent is not open in the session yet. Try again in a moment",
            "Раздача ещё не открыта в сессии. Попробуйте чуть позже",
        ),
        (
            "The download waits for its turn to load. Try again in a moment",
            "Торрент ещё не открыт после запуска. Попробуйте чуть позже",
        ),
        ("Torrent is not running", "Раздача не запущена"),
        ("Torrent is still being checked", "Раздача ещё проверяется"),
        ("Torrent is in an error state", "У раздачи ошибка"),
        ("Torrent metadata unavailable", "Нет данных торрента"),
        (
            "Could not add torrent to the session",
            "Не удалось добавить торрент в сессию",
        ),
        ("Could not pause torrent", "Не удалось поставить на паузу"),
        ("Could not start torrent", "Не удалось запустить"),
        (
            "Saved .torrent file does not match the record",
            "Сохранённый .torrent-файл не совпадает с записью",
        ),
        (
            "The .torrent file contains no files",
            "В .torrent-файле нет файлов",
        ),
        ("File not found", "Не найден файл"),
        ("File not found in torrent", "Такого файла нет в торренте"),
        ("Path not found", "Путь не найден"),
        ("Invalid path", "Неверный путь"),
        ("Invalid magnet link", "Неверная magnet-ссылка"),
        ("Expected a magnet", "Нужна magnet-ссылка"),
        (
            "Magnet link has no BitTorrent v1 info hash",
            "В magnet-ссылке нет хеша BitTorrent v1",
        ),
        (
            "Could not fetch magnet metadata within 60 seconds",
            "За минуту никто не прислал список файлов",
        ),
        (
            "Could not fetch magnet metadata",
            "Не удалось получить данные по magnet-ссылке",
        ),
        (
            "The session did not return magnet metadata",
            "Сессия не вернула данные по magnet-ссылке",
        ),
        (
            "Could not download .torrent file",
            "Не удалось скачать .torrent-файл",
        ),
        (
            "The server did not send the .torrent file within 60 seconds",
            "Сервер не прислал .torrent-файл за 60 секунд",
        ),
        (
            "The link gives something other than a .torrent file, most often a web page or a sign-in page",
            "По ссылке не .torrent-файл, а что-то другое, чаще всего веб-страница или страница входа",
        ),
        ("Corrupt .torrent file", "Повреждённый .torrent-файл"),
        ("Could not start the download session", "Сеть не запустилась"),
        // As journals up to 2.2.0 have it.
        ("Could not start Intake session", "Сеть не запустилась"),
        ("Could not start session", "Сессия не запустилась"),
        (
            "Could not find a free TCP and UDP port",
            "Не нашлось свободного порта TCP и UDP",
        ),
        ("Adapter address changed", "Сменился адрес адаптера"),
        (
            "Choose an adapter or use system routing",
            "Выберите адаптер или обычную маршрутизацию",
        ),
        (
            "Binding to a network adapter is available only on Windows",
            "Привязка к адаптеру есть только в Windows",
        ),
        ("Could not create torrent", "Не удалось создать торрент"),
        (
            "Torrent created but could not be added to Air",
            "Торрент создан, но в Эфир не добавился",
        ),
        (
            "Torrent created but could not be added to the list",
            "Торрент создан, но в список не добавился",
        ),
        // "Mark as complete" and the check of pieces before upload (bolttorrent_core's
        // engine/trust.rs, issues #21 and #29).
        (
            "Marked complete by hand. Each piece is checked before it is uploaded",
            "Отмечено завершённой без проверки. Каждый кусок проверяется перед первой отдачей",
        ),
        (
            "Not changed, another of the torrents cannot be marked complete",
            "Не изменено: другую раздачу нельзя отметить завершённой",
        ),
        (
            "Only downloads can be marked complete",
            "Завершёнными можно отмечать только загрузки",
        ),
        ("Its files are being moved", "Её файлы сейчас переносятся"),
        (
            "None of the chosen files has data to seed",
            "Ни у одного выбранного файла нет данных для раздачи",
        ),
        (
            "None of its pieces lies wholly in files of their full size",
            "Ни один кусок не лежит целиком в файлах полного размера",
        ),
        (
            "The torrent is not in its session yet. Try again in a moment",
            "Раздача ещё не открыта. Попробуйте чуть позже",
        ),
        (
            "Could not check the files again",
            "Не удалось заново проверить файлы",
        ),
    ];
    if let Some((en, ru)) = FIXED.iter().find(|(en, _)| *en == s) {
        return Some(L(en, ru).to_owned());
    }
    if let Some(said) = crate::engine_ru::say(s) {
        return Some(said);
    }
    // bolttorrent_core's sizes: "Not enough room in D:\\ (12.4 GB needed, 3.1 GB free)".
    if let Some((folder, sizes)) = s
        .strip_prefix("Not enough room in ")
        .and_then(|r| r.strip_suffix(" free)")?.rsplit_once(" ("))
        && let Some((needed, free)) = sizes.split_once(" needed, ")
    {
        let here = |size: &str| {
            let Some((n, unit)) = size.split_once(' ') else { return size.to_owned() };
            let at = ["B", "KB", "MB", "GB", "TB"].iter().position(|u| *u == unit);
            let unit = at.map_or(unit, |i| crate::format::units()[i]);
            format!("{}\u{a0}{unit}", crate::format::decimal(n.to_owned()))
        };
        return Some(Lf!(
            "Not enough room in {folder}: {needed} needed, {free} free",
            "В {folder} не хватает места: нужно {needed}, свободно {free}",
            needed = here(needed),
            free = here(free),
        ));
    }
    // What follows these is a path or a name, kept as it is.
    const LEAD: &[(&str, &str)] = &[
        ("Could not read ", "Не удалось прочитать "),
        ("Could not save ", "Не удалось сохранить "),
        ("Could not create ", "Не удалось создать "),
        ("Could not move ", "Не удалось переместить "),
        ("Could not copy ", "Не удалось скопировать "),
        ("Could not delete ", "Не удалось удалить "),
        ("Could not write ", "Не удалось записать "),
        ("error writing to ", "Не удалось записать "),
        ("Could not check ", "Не удалось проверить "),
        ("Air already seeds it from ", "Она уже раздаётся через VPN из "),
        ("Invalid .torrent file", "Неверный .torrent-файл"),
        (
            "Could not open a free TCP and UDP port",
            "Не нашлось свободного порта TCP и UDP",
        ),
        ("Could not open ", "Не удалось открыть "),
        (
            "The original of a moved file stays at ",
            "Не удалён оригинал перенесённого файла ",
        ),
    ];
    for (en, ru) in LEAD {
        if let Some(rest) = s.strip_prefix(en) {
            return Some(match *en {
                // The parser's detail and the session's name add nothing.
                "Invalid .torrent file" | "Could not open a free TCP and UDP port" => {
                    L(en, ru).to_owned()
                }
                _ => format!("{}{rest}", L(en, ru)),
            });
        }
    }
    os_error(s).map(str::to_owned)
}

/// Windows' own reason ("Access is denied. (os error 5)") in the reader's words, for the codes the
/// engine meets on files and sockets.
fn os_error(s: &str) -> Option<&'static str> {
    let code = s
        .rsplit_once("(os error ")?
        .1
        .strip_suffix(')')?
        .parse::<u32>()
        .ok()?;
    // A Mac's own numbers end before 110, those of Linux before 134. The demo speaks as Windows
    // everywhere: a full disk is its 112 (a host that is down on Linux, which nobody meets).
    if cfg!(target_os = "macos") && code < 110 {
        return mac_error(code);
    }
    if cfg!(target_os = "linux") && code < 134 && code != 112 {
        return linux_error(code);
    }
    Some(match code {
        2 => L("file not found", "файл не найден"),
        3 => L("folder not found", "папка не найдена"),
        5 => L("no access", "нет доступа"),
        21 => L("the drive is not ready", "диск не готов"),
        32 | 33 => L("the file is in use", "файл занят другой программой"),
        39 | 112 => L("the disk is full", "на диске нет места"),
        10013 => L("Windows does not let this port be opened", "Windows не даёт открыть этот порт"),
        10048 => L("the port is in use", "порт уже занят"),
        10051 | 10065 => L("the network is unreachable", "сеть недоступна"),
        10054 => L("the connection was lost", "соединение оборвано"),
        10060 => L("no answer in time", "нет ответа вовремя"),
        10061 => L("the connection was refused", "соединение отклонено"),
        11001 => L("the address was not found", "адрес не найден"),
        _ => return None,
    })
}

/// The same for a Mac's numbers (`errno`).
fn mac_error(code: u32) -> Option<&'static str> {
    Some(match code {
        1 | 13 => L("no access", "нет доступа"),
        2 => L("file not found", "файл не найден"),
        5 => L("the disk could not be read or written", "ошибка чтения или записи диска"),
        16 | 26 => L("the file is in use", "файл занят другой программой"),
        17 => L("there is such a file already", "такой файл уже есть"),
        20 => L("it is not a folder", "это не папка"),
        27 => L("the file is too big for this disk", "файл слишком большой для этого диска"),
        28 | 69 => L("the disk is full", "на диске нет места"),
        30 => L("the disk is read-only", "диск только для чтения"),
        48 => L("the port is in use", "порт уже занят"),
        49 => L("the Mac has no such address", "у Мака нет такого адреса"),
        50 | 51 | 64 | 65 => L("the network is unreachable", "сеть недоступна"),
        54 => L("the connection was lost", "соединение оборвано"),
        60 => L("no answer in time", "нет ответа вовремя"),
        61 => L("the connection was refused", "соединение отклонено"),
        63 => L("the name is too long", "слишком длинное имя"),
        _ => return None,
    })
}

/// The same for the numbers of Linux (`errno`).
fn linux_error(code: u32) -> Option<&'static str> {
    Some(match code {
        1 | 13 => L("no access", "нет доступа"),
        2 => L("file not found", "файл не найден"),
        5 => L("the disk could not be read or written", "ошибка чтения или записи диска"),
        6 | 19 => L("the drive is not ready", "диск не готов"),
        16 | 26 => L("the file is in use", "файл занят другой программой"),
        17 => L("there is such a file already", "такой файл уже есть"),
        20 => L("it is not a folder", "это не папка"),
        27 => L("the file is too big for this disk", "файл слишком большой для этого диска"),
        28 | 122 => L("the disk is full", "на диске нет места"),
        30 => L("the disk is read-only", "диск только для чтения"),
        36 => L("the name is too long", "слишком длинное имя"),
        98 => L("the port is in use", "порт уже занят"),
        99 => L("the computer has no such address", "у компьютера нет такого адреса"),
        100 | 101 | 113 => L("the network is unreachable", "сеть недоступна"),
        103 | 104 => L("the connection was lost", "соединение оборвано"),
        110 => L("no answer in time", "нет ответа вовремя"),
        111 => L("the connection was refused", "соединение отклонено"),
        _ => return None,
    })
}

/// Whether a torrent's error is about its files: gone, moved or changed.
pub fn files_missing(error: &str) -> bool {
    let e = error.to_lowercase();
    [
        "files do not match the torrent",
        "missing files",
        "missing or unreadable",
        "files are missing",
        "files are not in ",
    ]
    .iter()
    .any(|w| e.contains(w))
}

/// Whether a complete download stands because its files are not found: it downloads them again
/// only when it is told to.
pub fn files_gone(error: &str) -> bool {
    error.contains("iles are not in ")
}

/// The adapter went away: what it was and that Air stopped, like the torrent's journal says.
fn adapter_lost(reason: &str) -> String {
    let between = |pre: &str, post: &str| {
        reason
            .strip_prefix(pre)
            .and_then(|r| r.strip_suffix(post))
            .map(str::to_owned)
    };
    if let Some(n) = between("Adapter \"", "\" not found") {
        return Lf!("Adapter {n} went away: Air stopped", "Адаптер {n} пропал: Эфир встал");
    }
    if let Some(n) = between("Adapter \"", "\" is down") {
        return Lf!("Adapter {n} is down: Air stopped", "Адаптер {n} отключился: Эфир встал");
    }
    if let Some(n) = between("Adapter \"", "\" has no IP address")
        .or_else(|| between("Adapter \"", "\" has no IPv4 address"))
    {
        return Lf!("Adapter {n} lost its address: Air stopped", "Адаптер {n} потерял адрес: Эфир встал");
    }
    if reason == "Adapter address changed" {
        return L(
            "The adapter's address changed: Air restarted",
            "Адрес адаптера сменился: Эфир перезапустился",
        )
        .to_owned();
    }
    // Any other reason is Windows' own wording: in English it says more than nothing.
    Lf!("The adapter went away: Air stopped ({reason})", "Адаптер пропал: Эфир встал")
}

/// GPUI's words where the desktop has no part that shows a window for files: which one is missing.
fn no_file_window(text: &str) -> Option<String> {
    let said = text.contains("missing xdg-desktop-portal implementation")
        || text.contains("org.freedesktop.portal.FileChooser")
        || text.contains("org.freedesktop.portal.Desktop");
    said.then(|| {
        L(
            "This desktop has nothing that shows a window for files. Install xdg-desktop-portal and its part for your desktop, such as xdg-desktop-portal-gtk, then sign in again",
            "На этом рабочем столе нечем показать окно выбора файла. Установите xdg-desktop-portal и его часть для вашего рабочего стола, например xdg-desktop-portal-gtk, и войдите в систему заново",
        )
        .to_owned()
    })
}

/// "5 full copies given away" / "Отдано 5 полных копий"; one copy is the first. A milestone that
/// opens a rank names it: "10 full copies given away: a Tree now".
pub fn copies_given(n: u32) -> String {
    let given = if n <= 1 {
        L("First full copy given away", "Ушла первая полная копия").to_owned()
    } else {
        let w = crate::i18n::plural(
            u64::from(n),
            ["full copy", "full copies"],
            ["полная копия", "полные копии", "полных копий"],
        );
        let n = crate::views::classic::grouped(u64::from(n));
        Lf!("{n} {w} given away", "Отдано {n} {w}")
    };
    match crate::miles::Rank::opened_by(n.max(1)) {
        Some(r) => Lf!("{given}: a {name} now", "{given}: теперь {name}", name = r.name()),
        None => given,
    }
}

/// A spell of uploading: "Sent 41 GB in 6 h 22 min, up to 9 peers".
pub fn spell_text(s: &crate::api::UploadSpell) -> String {
    let (b, d) = (bytes(s.bytes), duration(s.secs.max(1)));
    let peers = if s.peers > 0 {
        let n = count(
            u64::from(s.peers),
            ["peer", "peers"],
            ["пира", "пиров", "пиров"],
        );
        Lf!(", up to {n}", ", до {n}")
    } else {
        String::new()
    };
    Lf!("Sent {b} in {d}{peers}", "Отдано {b} за {d}{peers}")
}

/// What an engine event says. The engine writes English; in Russian the plain events get their
/// own words, and the ones that carry a detail (a tracker's error, a port, the adapter's
/// reason) say it in Russian too where it is known.
pub fn event_text(e: &EngineEvent) -> String {
    event_words(e.kind, &e.text)
}

/// [`event_text`] of an event known by its kind and its text alone.
pub fn event_words(kind: EventKind, text: &str) -> String {
    match kind {
        EventKind::Copies => {
            return copies_given(text.trim().parse().unwrap_or(2));
        }
        EventKind::FirstCopy => return copies_given(1),
        EventKind::Upload => {
            if let Some(s) = crate::api::UploadSpell::parse(text) {
                return spell_text(&s);
            }
        }
        _ => {}
    }
    if lang() != Lang::En {
        if kind == EventKind::RatioReached {
            return share_limit(text);
        }
        // Marked complete without a check (issue #29): no check was done.
        if kind == EventKind::CheckDone && text.starts_with("Marked complete by hand") {
            return engine_text(text);
        }
        // Found under other names (issues #43 and #44): which, and what was left alone.
        if kind == EventKind::CheckDone && text.starts_with("Its files were found") {
            return engine_text(text);
        }
        // Files deleted from the disk, the torrent stays (issue #34).
        if kind == EventKind::Removed && text.starts_with("Files deleted from the disk") {
            return engine_text(text);
        }
        let plain = match kind {
            EventKind::AdapterBack => Some(L("The adapter is back", "Адаптер снова на месте")),
            EventKind::CheckDone => Some(L("Files checked", "Файлы проверены")),
            EventKind::DownloadDone => Some(L("Downloaded", "Скачано")),
            EventKind::Added => Some(L("Added", "Добавлено")),
            EventKind::Removed => Some(L("Removed", "Убрано")),
            _ => None,
        };
        if let Some(p) = plain {
            return p.to_owned();
        }
    }
    match kind {
        EventKind::AdapterLost => adapter_lost(text.trim()),
        // A torrent's error is its own (files, storage), not a tracker's: see `line`.
        EventKind::PortFallback | EventKind::SessionError | EventKind::TorrentError => {
            engine_text(text)
        }
        _ => human_error(text),
    }
}

/// A share limit event: which limit, and what was done ("Ratio limit reached · removing" and the
/// like, see `bolttorrent_core::share`).
fn share_limit(text: &str) -> String {
    // In the words of the state it leaves the torrent in (issue #39).
    let limit = if text.starts_with("Seeding time") {
        L("Limit reached: seeding time", "Предел достигнут: время раздачи")
    } else if text.starts_with("Inactive") {
        L("Limit reached: time without upload", "Предел достигнут: время без отдачи")
    } else {
        L("Limit reached: ratio", "Предел достигнут: рейтинг")
    };
    let done = if text.ends_with("removing with files") {
        L(" · removed with its files", " · убрано вместе с файлами")
    } else if text.ends_with("removing") {
        L(" · removed from the list", " · убрано из списка")
    } else if text.ends_with("super seeding on") {
        L(" · super seeding is on", " · включён суперсид")
    } else {
        ""
    };
    format!("{limit}{done}")
}

/// Which events belong on the graph and the journal of a tab.
pub fn event_for(e: &EngineEvent, kind: Kind, kind_of: impl Fn(&str) -> Option<Kind>) -> bool {
    // The adapter is Air's alone, so its comings and goings stay off Intake's graph and journal.
    let Some(hash) = &e.info_hash else {
        return match e.scope {
            Some(scope) => scope == kind,
            None => !e.kind.is_adapter() || kind == Kind::Air,
        };
    };
    match kind_of(hash) {
        Some(k) => k == kind,
        None => matches!(e.kind, EventKind::Removed | EventKind::Added),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventTone {
    Red,
    Gray,
    Green,
    Blue,
    Amber,
}

/// The sign of an event, one for each kind: in the log, in the journal beside the list and in the
/// torrent's own.
pub fn event_icon(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Added => "circle-plus",
        EventKind::DownloadDone => "package-check",
        EventKind::CheckDone => "badge-check",
        EventKind::Removed => "trash",
        EventKind::FirstCopy | EventKind::Copies => "flag",
        EventKind::Upload => "upload",
        EventKind::RatioReached => "medal",
        EventKind::AdapterLost => "unplug",
        EventKind::AdapterBack => "plug",
        EventKind::TrackerError => "server-off",
        EventKind::PortFallback | EventKind::TorrentError | EventKind::SessionError => "circle-alert",
    }
}

pub fn event_tone(e: &EngineEvent) -> EventTone {
    match e.kind {
        EventKind::AdapterLost | EventKind::TorrentError | EventKind::SessionError => {
            EventTone::Red
        }
        EventKind::TrackerError => EventTone::Amber,
        EventKind::FirstCopy
        | EventKind::Copies
        | EventKind::AdapterBack
        | EventKind::CheckDone => EventTone::Green,
        EventKind::DownloadDone | EventKind::Added => EventTone::Blue,
        _ => EventTone::Gray,
    }
}

/// The file type icon of a library tile.
pub fn content_glyph(c: ContentHint) -> char {
    match c {
        ContentHint::Video => glyph::VIDEO,
        ContentHint::Audio => glyph::MUSIC,
        ContentHint::Image => glyph::PHOTO,
        ContentHint::Archive => glyph::ZIP,
        ContentHint::Disk => glyph::DISC,
        ContentHint::Book => glyph::BOOK,
        ContentHint::App => glyph::CODE,
        ContentHint::Other => glyph::DOCUMENT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::{Backend, demo::DemoBackend},
        i18n::{TEST_LOCK, set_lang},
    };

    #[test]
    fn rows_tell_their_story() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let demo = DemoBackend::without_clock(Default::default());
        let snap = futures::executor::block_on(demo.snapshot()).unwrap();
        let by = |name: &str| {
            snap.torrents
                .iter()
                .find(|t| t.name.starts_with(name))
                .unwrap()
        };
        let blender = by("Blender");
        assert_eq!(tone(blender), Tone::Green);
        assert_eq!(state_word(blender), "sharing");
        let l = line(blender, None);
        assert_eq!(
            l.replace('\u{a0}', " "),
            "sent 230 GB · 89.6 GB more to 5× · 5 peers"
        );
        assert_eq!(
            line(by("Shareware"), None),
            "the files do not match the torrent: 2.0\u{a0}GB of 2.4\u{a0}GB verified. Choose \
             the folder with the complete original files and check again"
        );
        assert!(files_missing(by("Shareware").error.as_deref().unwrap()));
        assert_eq!(line(by("Live recordings"), None), "checking files · 42%");
        assert!(line(by("Fedora"), Some(2)).starts_with("queued, 2nd in line · "));
        assert_eq!(ordinal(11), "11th");
        assert_eq!(ordinal(22), "22nd");
    }

    #[test]
    fn an_error_has_a_short_form() {
        let _g = TEST_LOCK.lock();
        let full = "error writing to \"lesson-02.mkv\": There is not enough space on the disk. (os error 112)";
        let gone = "The files do not match the torrent: verified 2147483648 of 2576980377 bytes (83.3%). \
                    Choose the folder with the complete original files and check again";
        set_lang(Lang::Ru);
        let full = if cfg!(target_os = "macos") { full.replace("112", "28") } else { full.to_owned() };
        let full = full.as_str();
        assert_eq!(error_brief(full), "на диске нет места");
        assert_eq!(error_brief(gone), "файлы не совпадают");
        set_lang(Lang::En);
        assert_eq!(error_brief(full), "the disk is full");
        assert_eq!(error_brief(gone), "the files do not match");
        assert_eq!(error_brief("something odd"), "something odd");
        assert_eq!(error_brief(""), "");
    }

    /// The numbers of the system the window runs on: 5 is «no access» on Windows and a broken disk
    /// on Linux.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_reasons_of_linux_are_read_as_its_own() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let brief = |code: i32| {
            let e = std::io::Error::from_raw_os_error(code);
            error_brief(&format!("error writing to \"a.mkv\": {e}"))
        };
        for (code, want) in [
            (28, "the disk is full"),
            (122, "the disk is full"),
            (13, "no access"),
            (5, "the disk could not be read or written"),
            (30, "the disk is read-only"),
            (21, "is a directory (os error 21)"),
        ] {
            assert!(brief(code).contains(want), "{code}: {}", brief(code));
        }
        assert_eq!(os_error("Address already in use (os error 98)"), Some("the port is in use"));
        for portal in [
            "Couldn't open file picker due to missing xdg-desktop-portal implementation.",
            "portal request failed: org.freedesktop.DBus.Error.UnknownInterface: No such interface \u{201c}org.freedesktop.portal.FileChooser\u{201d} on object",
        ] {
            assert!(engine_text(portal).contains("Install xdg-desktop-portal"), "{portal}");
        }
        assert_eq!(os_error("Directory not empty (os error 39)"), None, "a full disk on Windows");
    }

    /// Issue #32: a download that started before its check says both: what is here for sure and
    /// how much waits for the check, then how far the check is; standing, that it is not checked.
    /// No percent of the check stands where the percent of the download did.
    #[test]
    fn a_download_says_what_waits_for_its_check() {
        use crate::{
            api::{CheckRow, CheckingFile, RestRow},
            views::list::sort::{share_of, tests::torrent},
        };
        let _g = TEST_LOCK.lock();
        let mb = 1024 * 1024;
        let mut t = torrent("a", Kind::Intake, StateName::Downloading);
        (t.selected_bytes, t.progress_bytes) = (800 * mb, 200 * mb);
        t.rest = Some(RestRow { bytes: 500 * mb, fraction: None });
        assert!(!share_unknown(&t) && t.in_check_line());
        for (l, story, aside) in [
            (
                Lang::En,
                "200\u{a0}MB of 800\u{a0}MB · 500\u{a0}MB waiting for check · no peers yet",
                (
                    "Waiting for check",
                    "500\u{a0}MB on the disk; what is missing downloads meanwhile",
                ),
            ),
            (
                Lang::Ru,
                "200\u{a0}МБ из 800\u{a0}МБ · 500\u{a0}МБ ждут проверки · пиров пока нет",
                ("Ждёт проверки", "500\u{a0}МБ на диске; недостающее пока качается"),
            ),
        ] {
            set_lang(l);
            assert_eq!(line(&t, None), story);
            assert_eq!(rest_aside(&t), Some((aside.0, aside.1.to_owned())));
        }
        set_lang(Lang::En);
        t.rest = Some(RestRow { bytes: 330 * mb, fraction: Some(0.34) });
        t.check = Some(CheckRow {
            phase: CheckPhase::Full,
            file: Some(CheckingFile {
                index: 0,
                path: vec!["a.mkv".to_owned()],
                checked: 170 * mb,
                length: 500 * mb,
            }),
        });
        assert!(!t.in_check_line());
        assert!(line(&t, None).contains(" · checking files, 34% · "), "{}", line(&t, None));
        assert_eq!(
            check_now(&t),
            Some(("Checking", "a.mkv, 170\u{a0}MB of 500\u{a0}MB".to_owned()))
        );
        assert_eq!(rest_aside(&t), None);
        // All that was missing is here: only the check is left, and the share stays what it was.
        (t.state, t.check_fraction) = (StateName::Checking, Some(0.34));
        assert_eq!(line(&t, None), "checking files · 34%");
        assert_eq!(rest_words(&t), None);
        assert!((share_of(&t).0 - 0.25).abs() < 1e-6);
        t.check_fraction = None;
        assert!(!share_unknown(&t));
        assert!((share_of(&t).0 - 0.25).abs() < 1e-6);
        // Paused, nothing is read, and nothing waits in the line.
        (t.state, t.check) = (StateName::Paused, None);
        t.rest = Some(RestRow { bytes: 330 * mb, fraction: None });
        assert_eq!(
            line(&t, None),
            "200\u{a0}MB of 800\u{a0}MB · 330\u{a0}MB not checked yet"
        );
        assert!(!t.in_check_line());
        t.rest = None;
        assert_eq!((rest_words(&t), rest_aside(&t)), (None, None));
    }

    /// Issue #9: the details name the file the check reads and how far into it it is.
    /// Issue #37: why an ending of unfinished files is refused is said in Russian too.
    #[test]
    fn every_refused_ending_is_explained_in_russian() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::Ru);
        for bad in ["part", ".", ".a/b", ".a b", ".part.", ".exe", ".mkv", &format!(".{}", "x".repeat(40))] {
            let e = bolttorrent_core::disk::validate_incomplete_suffix(bad).unwrap_err();
            let shown = engine_text(&format!("{e:#}"));
            assert!(shown.chars().any(|c| ('а'..='я').contains(&c)), "{bad}: {shown}");
        }
        set_lang(Lang::En);
    }

    #[test]
    fn the_check_names_the_file_it_reads() {
        use crate::api::{CheckRow, CheckingFile};
        let _g = TEST_LOCK.lock();
        let mut t = crate::views::list::sort::tests::torrent("a", Kind::Air, StateName::Checking);
        assert_eq!(check_now(&t), None, "the engine said nothing");
        let file = CheckingFile {
            index: 3,
            path: vec!["Live".to_owned(), "03 — Encore.flac".to_owned()],
            checked: 512 * 1024 * 1024,
            length: 2048 * 1024 * 1024,
        };
        t.check = Some(CheckRow {
            phase: CheckPhase::Full,
            file: Some(file.clone()),
        });
        set_lang(Lang::En);
        assert_eq!(
            check_now(&t),
            Some((
                "Checking",
                "03 — Encore.flac, 512\u{a0}MB of 2.0\u{a0}GB".to_owned()
            ))
        );
        set_lang(Lang::Ru);
        t.check = Some(CheckRow {
            phase: CheckPhase::Quick { done: 12, total: 70 },
            file: Some(file),
        });
        assert_eq!(
            check_now(&t),
            Some((
                "Быстрая проверка",
                "03 — Encore.flac, кусок 12 из 70".to_owned()
            ))
        );
        set_lang(Lang::En);
        // Paused, the torrent is not being checked: the details say so instead.
        t.state = StateName::Paused;
        assert_eq!(check_now(&t), None);
    }

    /// A download not loaded yet at a start says so in its row, as one waiting for its check does,
    /// and what comes once it is open. A finished one keeps what it had; of an unfinished one the
    /// list kept no share (the engine sends 0): a dash, not «0 B of 922 MB» (issue #24). In
    /// Russian it is «ещё не открыта», not «ждёт загрузки», which reads as waiting to download.
    #[test]
    fn a_download_waiting_to_load_says_so_and_what_comes_next() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let mut t = crate::views::list::sort::tests::torrent("a", Kind::Intake, StateName::Loading);
        (t.selected_bytes, t.progress_bytes, t.finished) = (922 << 20, 0, false);
        assert!(share_unknown(&t) && no_time_left(&t));
        assert_eq!(line(&t, None), "waiting to load · not finished · 922\u{a0}MB");
        set_lang(Lang::Ru);
        assert_eq!(line(&t, None), "ещё не открыта · не докачана · 922\u{a0}МБ");
        (t.progress_bytes, t.finished, t.uploaded_bytes) = (922 << 20, true, 0);
        assert!(!share_unknown(&t));
        assert_eq!(line(&t, None), "ещё не открыта · скачано · пока ничего не отдано");
        set_lang(Lang::En);
        assert_eq!(line(&t, None), "waiting to load · downloaded · nothing sent yet");
    }

    /// Issue #24: the start says it opens its own list, in words no Russian reader takes for
    /// downloading («Загружаем торренты» did).
    #[test]
    fn the_start_opens_torrents_and_never_says_it_downloads_them() {
        let _g = TEST_LOCK.lock();
        let s = Startup {
            step: StartupStep::Loading,
            done: 65,
            total: 3164,
            load_waiting: 3099,
            ..Startup::default()
        };
        set_lang(Lang::Ru);
        let (text, details) = (startup_text(&s), startup_details(&s));
        set_lang(Lang::En);
        assert!(text.starts_with("Открываем раздачи: 65 из 3164 · "), "{text}");
        assert_eq!(details, "Ещё не открыты 3099");
        for words in [text, details] {
            assert!(!words.to_lowercase().contains("загруз"), "{words}");
        }
        assert!(startup_text(&s).starts_with("Loading torrents 65 / 3164 · "));
    }

    /// A check that waits for its turn, or was paused midway, shows no share of the files: not
    /// the one the torrent had, nor 0 %. The words say why.
    #[test]
    fn a_check_that_reads_nothing_promises_no_share() {
        use crate::api::CheckRow;
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let mut t = crate::views::list::sort::tests::torrent("a", Kind::Intake, StateName::Checking);
        (t.selected_bytes, t.progress_bytes) = (100, 0);
        let waiting = CheckRow {
            phase: CheckPhase::Waiting,
            file: None,
        };
        // In the line of checks: no fraction yet.
        t.check = Some(waiting.clone());
        assert!(t.check_waits() && share_unknown(&t) && !check_paused(&t));
        assert_eq!(check_now(&t), None);
        assert_eq!(check_aside(&t), Some(("Waiting for check", "in the line of checks")));
        assert_eq!(line(&t, None), "waiting for check · in the line of checks");
        // Air's torrents wait in the same line and say the same (issue #17).
        let mut air = t.clone();
        air.kind = Kind::Air;
        assert!(air.check_waits() && share_unknown(&air));
        assert_eq!(line(&air, None), "waiting for check · in the line of checks");
        // Issue #50: what was asked of it is said at once, before what it does.
        for (asked, says) in [
            (Asked::Pause, "pausing… · once BoltTorrent is free"),
            (Asked::Start, "starting… · once BoltTorrent is free"),
            (Asked::Check, "will be checked · once BoltTorrent is free"),
        ] {
            t.asked = Some(asked);
            assert_eq!(line(&t, None), says);
            assert_eq!(check_aside(&t).map(|(word, _)| word), Some(asked_word(asked)));
        }
        t.asked = None;
        // Its check runs: the fraction is how far it read.
        t.check_fraction = Some(0.3);
        assert!(!share_unknown(&t) && check_aside(&t).is_none());
        assert_eq!(line(&t, None), "checking files · 30%");
        t.check = Some(CheckRow {
            phase: CheckPhase::Quick { done: 3, total: 9 },
            file: None,
        });
        assert_eq!(line(&t, None), "quick check · 30%");
        t.check = Some(waiting);
        // Paused midway: the engine keeps the check's row.
        (t.state, t.check_fraction) = (StateName::Paused, None);
        assert!(check_paused(&t) && share_unknown(&t));
        assert_eq!(line(&t, None), "check paused · starts over when resumed");
        set_lang(Lang::Ru);
        assert_eq!(check_aside(&t), Some(("Проверка на паузе", "начнётся заново")));
        assert_eq!(line(&t, None), "проверка на паузе · начнётся заново");
        set_lang(Lang::En);
        // Paused before the check read anything (every paused one after a start): no row, the
        // line it always had.
        t.check = None;
        assert!(!share_unknown(&t));
        assert_eq!(line(&t, None), "0\u{a0}B of 100\u{a0}B");
    }

    #[test]
    fn the_line_names_the_limit_that_holds() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let mut t = crate::views::list::sort::tests::torrent("a", Kind::Intake, StateName::Seeding);
        t.finished = true;
        (t.ratio_limit, t.seed_time_limit_mins, t.inactive_limit_mins) = (None, None, None);
        assert_eq!(line(&t, None), "downloaded · nothing sent yet");
        t.inactive_limit_mins = Some(60);
        assert!(line(&t, None).contains("until idle for 1\u{a0}h"), "{}", line(&t, None));
        t.seed_time_limit_mins = Some(120);
        assert!(line(&t, None).contains("for 2\u{a0}h at most"), "{}", line(&t, None));
    }

    /// A seed's line is the twin of a download's «856 MB of 1.3 GB»: no ratio to know about.
    #[test]
    fn a_seed_says_what_it_gave_and_of_how_much() {
        let _g = TEST_LOCK.lock();
        let gb = 1024 * 1024 * 1024;
        let mut t = crate::views::list::sort::tests::torrent("a", Kind::Intake, StateName::Seeding);
        (t.finished, t.selected_bytes, t.uploaded_bytes) = (true, 2 * gb, gb / 2);
        t.ratio_limit = Some(2.);
        let say = |t: &Torrent, l: Lang| {
            set_lang(l);
            let s = line(t, None).replace('\u{a0}', " ");
            set_lang(Lang::En);
            s
        };
        assert_eq!(say(&t, Lang::En), "downloaded · sent 512 MB of 4.0 GB");
        assert_eq!(say(&t, Lang::Ru), "скачано · отдано 512 МБ из 4,0 ГБ");
        t.ratio_limit = None;
        assert_eq!(say(&t, Lang::Ru), "скачано · отдано 512 МБ · до целой копии ещё 1,5 ГБ");
        (t.kind, t.finished, t.uploaded_bytes) = (Kind::Air, false, 82 * gb);
        assert_eq!(say(&t, Lang::Ru), "отдано 82,0 ГБ · до 50× ещё 18,0 ГБ · пиров пока нет");
        assert_eq!(say(&t, Lang::En), "sent 82.0 GB · 18.0 GB more to 50× · no peers yet");
        t.state = StateName::Paused;
        assert_eq!(say(&t, Lang::En), "paused · sent 82.0 GB");
        // A limit of nothing is no «0 of 0».
        (t.kind, t.finished, t.state) = (Kind::Intake, true, StateName::Seeding);
        t.ratio_limit = Some(0.);
        assert_eq!(say(&t, Lang::Ru), "скачано · не раздавать");
    }

    /// An original of a moved file that stays is said on the row, and in full in Russian too.
    #[test]
    fn an_original_left_behind_is_on_the_row_and_reads_in_russian() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let mut t =
            crate::views::list::sort::tests::torrent("a", Kind::Intake, StateName::Downloading);
        assert!(!line(&t, None).contains("original"));
        let busy = if cfg!(windows) { 32 } else { 16 };
        t.note = Some(format!(
            "The original of a moved file stays at D:\\inc\\a.mkv: The process cannot access the \
             file because it is being used by another process. (os error {busy}). Close the \
             program that holds it, or delete it yourself; Check again tries at once"
        ));
        assert!(line(&t, None).ends_with(" · a moved file's original stays"), "{}", line(&t, None));
        set_lang(Lang::Ru);
        assert_eq!(
            engine_text(t.note.as_deref().unwrap()),
            "Не удалён оригинал перенесённого файла D:\\inc\\a.mkv: файл занят другой программой. \
             Закройте программу, которая его держит, или удалите его сами; «Проверить снова» \
             попробует сразу"
        );
        // Of a download taken off the list, in the events.
        let gone = t.note.as_deref().unwrap().replace("; Check again tries at once", "");
        assert_eq!(
            engine_text(&gone),
            "Не удалён оригинал перенесённого файла D:\\inc\\a.mkv: файл занят другой программой. \
             Закройте программу, которая его держит, или удалите его сами"
        );
        assert_eq!(
            engine_text(
                "The original of a moved file stays at D:\\inc\\a.mkv: its copy was renamed or moved \
                 since, so it is not deleted. Delete it if you do not need it"
            ),
            "Не удалён оригинал перенесённого файла D:\\inc\\a.mkv: его копию с тех пор \
             переименовали или перенесли, поэтому он не удалён. Удалите его, если он не нужен"
        );
        assert_eq!(
            engine_text(
                "The original of a moved file is still open in another program. Try again in a \
                 few minutes"
            ),
            "Оригинал перенесённого файла ещё открыт в другой программе. Попробуйте через \
             несколько минут"
        );
        set_lang(Lang::En);
    }

    /// A path that holds a network word is a path, not a tracker's trouble.
    #[test]
    fn a_torrents_error_is_not_read_as_a_trackers() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let text = r#"error writing to "D:\Kessler\tls.mkv": Access is denied. (os error 5)"#;
        let e = EngineEvent {
            id: 0,
            at_unix: 0,
            kind: EventKind::TorrentError,
            info_hash: None,
            name: None,
            text: text.to_owned(),
            scope: None,
            hidden: false,
        };
        assert_eq!(event_text(&e), text);
    }

    #[test]
    fn errors_read_in_plain_words() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        assert_eq!(
            human_error("bt.example.org · tracker timed out after 20 s"),
            "bt.example.org: the tracker did not answer in time"
        );
        assert_eq!(human_error("something else"), "something else");
        assert_eq!(
            human_error("tracker.example · tracker responded with HTTP 404"),
            "tracker.example: the tracker answered with HTTP 404"
        );
    }

    /// What the real engine sends (bolttorrent_core, librqbit) reads in Russian in the Russian UI.
    #[test]
    fn engine_words_read_in_russian() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::Ru);
        let ev = |kind, text: &str| EngineEvent {
            id: 0,
            at_unix: 0,
            kind,
            info_hash: None,
            name: None,
            text: text.to_owned(),
            scope: Some(Kind::Air),
            hidden: false,
        };
        assert_eq!(
            event_text(&ev(
                EventKind::AdapterLost,
                "Adapter \"TorrentVPN\" not found"
            )),
            "Адаптер TorrentVPN пропал: Эфир встал"
        );
        assert_eq!(
            event_text(&ev(EventKind::AdapterLost, "Adapter address changed")),
            "Адрес адаптера сменился: Эфир перезапустился"
        );
        assert_eq!(
            event_text(&ev(
                EventKind::PortFallback,
                "Air port 51413 is reserved or in use. Using port 50122."
            )),
            if !cfg!(windows) {
                "Порт 51413 занят: Эфир слушает порт 50122"
            } else {
                "Порт 51413 занят или зарезервирован Windows: Эфир слушает порт 50122"
            }
        );
        assert_eq!(
            event_text(&ev(
                EventKind::SessionError,
                "Could not start the download session: Could not open a free TCP and UDP port"
            )),
            "Сеть не запустилась: не нашлось свободного порта TCP и UDP"
        );
        assert_eq!(
            human_error(
                "The files do not match the torrent: verified 0 of 1073741824 bytes (0.0%). \
                 This torrent is set to seed only. Choose the folder with the complete original \
                 files and check again"
            ),
            "Файлы не совпадают с торрентом: сверено 0\u{a0}Б из 1,0\u{a0}ГБ. Укажите папку с \
             полными исходными файлами и проверьте снова"
        );
        let denied = if cfg!(windows) { 5 } else { 13 };
        assert_eq!(
            engine_text(&format!(
                "Could not add torrent to the session: error opening \"E:\\x.iso\" in \
                 read/write mode: Access is denied. (os error {denied})"
            )),
            "Не удалось добавить торрент в сессию: не удалось открыть \"E:\\x.iso\": нет доступа"
        );
        // A download that ran out of room, as librqbit says it.
        assert_eq!(
            human_error(
                "error writing to \"lesson-02.mkv\": There is not enough space on the disk. \
                 (os error 112)"
            ),
            "Не удалось записать \"lesson-02.mkv\": на диске нет места"
        );
        assert_eq!(
            engine_text(
                "In E:\\Games, found 5 of 8 files. missing files: A.EXE, B.DAT, C.CFG and 1 more"
            ),
            "В E:\\Games найдено 5 из 8 файлов. Нет файлов: A.EXE, B.DAT, C.CFG и ещё 1"
        );
        // Files of a finished download deleted or moved by hand (bolttorrent_core::engine::paths).
        let gone = "2 of 3 files are not in D:\\dl. Put them back and check again, choose the folder \
                    they are in, or download them again";
        assert!(files_missing(gone) && files_gone(gone));
        assert_eq!(
            engine_text(gone),
            "Не хватает файлов (2 из 3) в D:\\dl. Верните их и проверьте снова, укажите папку, где \
             они лежат, или скачайте их заново"
        );
        let gone = "2 of 3 files are not in D:\\dl, but 1 found in D:\\new. Put them back and check \
                    again, choose the folder they are in, or download them again";
        assert!(files_gone(gone));
        assert!(engine_text(gone).starts_with("Не хватает файлов (2 из 3) в D:\\dl, зато нашлось 1 в D:\\new."));
        let found = "Its files were found under the names they have on the disk in D:\\dl, 8 of 9. \
                     Nothing was renamed or moved";
        let ru = "Файлы нашлись под теми именами, какие у них на диске, в D:\\dl, 8 из 9. Ничего не \
                  переименовано и не перенесено";
        assert_eq!(event_words(EventKind::CheckDone, found), ru);
        set_lang(Lang::En);
        assert_eq!(event_words(EventKind::CheckDone, found), found);
        set_lang(Lang::Ru);
        let left = format!(
            "{found}. What lies under the names it had before was left alone, 8 files, such as \
             D:\\dl\\a.zip"
        );
        assert_eq!(
            event_words(EventKind::CheckDone, &left),
            format!(
                "{ru}. То, что лежит под прежними именами, не тронуто, файлов 8, например \
                 D:\\dl\\a.zip"
            )
        );
        let gone = "The files are not in D:\\dl. Put them back and check again. A check without \
                    them downloads them once more";
        assert!(files_missing(gone));
        assert_eq!(
            engine_text(gone),
            "Файлов нет в D:\\dl. Верните их на место и проверьте снова. Проверка без них \
             скачает их заново"
        );
        assert_eq!(
            engine_text(&gone.replace("The files", "2 of 14 files")),
            "Не хватает файлов (2 из 14) в D:\\dl. Верните их на место и проверьте снова. \
             Проверка без них скачает их заново"
        );
        assert_eq!(
            engine_text("Not enough room in D:\\ (12.4 GB needed, 310 MB free)"),
            "В D:\\ не хватает места: нужно 12,4\u{a0}ГБ, свободно 310\u{a0}МБ"
        );
        assert_eq!(
            engine_text(
                "Removed from the list, but 1 of 3 files could not be deleted and stay in D:\\dl: \
                 D:\\dl\\a.mkv: it does not fit into the Recycle Bin"
            ),
            "Убрано из списка, но файлы удалены не все: осталось 1 из 3 в D:\\dl: \
             D:\\dl\\a.mkv: он не помещается в корзину"
        );
        assert_eq!(
            after_colon(&engine_text("Torrent not found in the list")),
            "раздачи нет в списке"
        );
        // Names keep their case after a colon; an unknown reason keeps the engine's words.
        assert_eq!(after_colon("TorrentVPN пропал"), "TorrentVPN пропал");
        assert_eq!(after_colon("HTTP 404"), "HTTP 404");
        assert_eq!(engine_text("Something new"), "Something new");
        set_lang(Lang::En);
    }

    /// Issues #21 and #29: the journal's lines of a piece withheld before upload and of a
    /// download marked complete read in Russian; the latter never as «Файлы проверены».
    #[test]
    fn the_check_before_upload_reads_in_russian() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::Ru);
        let ev = |kind, text: &str| EngineEvent {
            id: 0,
            at_unix: 0,
            kind,
            info_hash: None,
            name: None,
            text: text.to_owned(),
            scope: Some(Kind::Intake),
            hidden: false,
        };
        let mismatch = event_text(&ev(
            EventKind::TorrentError,
            "Piece 3 in a.bin, b.bin, c.bin and 2 more did not match its hash before upload. \
             Nothing of it was sent. All files are checked again",
        ));
        let unread = event_text(&ev(
            EventKind::TorrentError,
            "Piece 5 in data.bin could not be read before upload (reading 16384 bytes of \
             \"data.bin\" at 0 - failed to fill whole buffer). Nothing of it was sent. All files \
             are checked again",
        ));
        let marked = event_text(&ev(
            EventKind::CheckDone,
            "Marked complete by hand. Each piece is checked before it is uploaded",
        ));
        let failed = engine_text("Could not check the files again: Engine stopped");
        let deleted = event_text(&ev(EventKind::Removed, "Files deleted from the disk: 2"));
        let removed = event_text(&ev(EventKind::Removed, "Removed"));
        set_lang(Lang::En);
        assert_eq!(deleted, "Удалено файлов с\u{a0}диска: 2");
        assert_eq!(removed, "Убрано");
        assert_eq!(
            mismatch,
            "Кусок 3 в a.bin, b.bin, c.bin и ещё 2 не совпал с хешем перед отдачей. Из него \
             ничего не отправлено. Все файлы проверяются заново"
        );
        assert!(unread.starts_with("Кусок 5 в data.bin не прочитался перед отдачей (reading"));
        assert!(unread.ends_with("Все файлы проверяются заново"), "{unread}");
        assert_eq!(
            marked,
            "Отмечено завершённой без проверки. Каждый кусок проверяется перед первой отдачей"
        );
        assert_eq!(failed, "Не удалось заново проверить файлы: движок остановлен");
    }

    /// Issue #46: a file from a link says how much of it is here and where it comes from, never a
    /// word of peers, seeds or a ratio.
    #[test]
    fn a_file_from_a_link_tells_its_own_story() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        let mut t = crate::views::list::sort::tests::torrent("a.zip", Kind::Intake, StateName::Downloading);
        (t.total_bytes, t.selected_bytes, t.progress_bytes) = (4 << 20, 4 << 20, 1 << 20);
        t.direct = Some(DirectRow { host: "h.example".into(), size_known: true, resumes: true, retry: None });
        (t.down_bps, t.eta_secs) = (1 << 20, Some(3));
        let said = line(&t, None);
        assert!(said.contains(" of ") && said.contains("left") && said.ends_with("h.example"), "{said}");
        (t.down_bps, t.eta_secs) = (0, None);
        t.direct.as_mut().unwrap().retry =
            Some(DirectRetry { in_secs: 20, tries: 1, why: "The connection broke".into() });
        assert!(line(&t, None).contains("trying again in 20 s"));
        let d = t.direct.as_mut().unwrap();
        (d.retry, d.size_known) = (None, false);
        assert!(share_unknown(&t) && line(&t, None).contains("size unknown"));
        (t.state, t.finished) = (StateName::Done, true);
        let said = line(&t, None);
        assert!(said.starts_with("downloaded") && !said.contains("limit"), "{said}");
        assert!(!share_unknown(&t));
        assert_eq!(state_word(&t), "downloaded");
    }
}
