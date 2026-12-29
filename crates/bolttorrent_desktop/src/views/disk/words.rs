//! What is said of a job, in the status bar and in the list.

use crate::{
    api::{JobKind, JobUnit},
    format::{bytes, duration, percent, speed},
    i18n::{L, Lf, count, plural},
};

use super::now::{Job, State, away, drive};

/// The line in the status bar.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub icon: &'static str,
    pub text: String,
    /// Something needs the user, or stands: amber.
    pub hurt: bool,
}

pub fn icon(kind: JobKind) -> &'static str {
    match kind {
        JobKind::Reserving => "hard-drive",
        JobKind::Moving | JobKind::MovingParts => "folder-input",
        JobKind::MovingBack => "undo-2",
        JobKind::Deleting | JobKind::DeletingFiles | JobKind::DeletingOriginals => "trash",
        JobKind::Checking | JobKind::CheckingFiles | JobKind::CheckingFolder => "scan-search",
        JobKind::Renaming => "pencil",
        JobKind::Creating => "file-plus",
    }
}

/// What it does, in a word or two.
pub fn word(kind: JobKind) -> &'static str {
    match kind {
        JobKind::Reserving => L("Reserving space", "Занимает место"),
        JobKind::Moving | JobKind::MovingParts => L("Moving", "Перенос"),
        JobKind::MovingBack => L("Moving back", "Возврат файлов"),
        JobKind::Deleting | JobKind::DeletingFiles | JobKind::DeletingOriginals => L("Deleting", "Удаление"),
        JobKind::Checking | JobKind::CheckingFiles | JobKind::CheckingFolder => L("Checking", "Проверка"),
        JobKind::Renaming => L("Renaming", "Переименование"),
        JobKind::Creating => L("Making a torrent", "Создание торрента"),
    }
}

/// It stands for `d`, in the status bar: which work, and for how long.
fn standing(kind: JobKind, d: &str) -> String {
    match kind {
        JobKind::Reserving => Lf!("Reserving space stalled for {d}", "Место не занимается уже {d}"),
        JobKind::Moving | JobKind::MovingParts => Lf!("Move stalled for {d}", "Перенос стоит {d}"),
        JobKind::MovingBack => Lf!("Moving back stalled for {d}", "Возврат файлов стоит {d}"),
        JobKind::Deleting | JobKind::DeletingFiles | JobKind::DeletingOriginals => {
            Lf!("Deletion stalled for {d}", "Удаление стоит {d}")
        }
        JobKind::Checking | JobKind::CheckingFiles | JobKind::CheckingFolder => {
            Lf!("Check stalled for {d}", "Проверка стоит {d}")
        }
        JobKind::Renaming => Lf!("Renaming stalled for {d}", "Переименование стоит {d}"),
        JobKind::Creating => Lf!("Making a torrent stalled for {d}", "Создание торрента стоит {d}"),
    }
}

/// What a job that needs the user says of itself; None for the others.
pub fn trouble(j: &Job) -> Option<String> {
    let moves = matches!(j.kind, JobKind::Moving | JobKind::MovingBack);
    match j.state {
        State::Running => j.stands.map(|secs| standing(j.kind, &duration(secs))),
        State::Drive if !moves => Some(match drive(j.folder.as_ref()) {
            disk if disk.is_empty() => L("Deletion waits for its drive", "Удаление ждёт свой диск").to_owned(),
            disk => Lf!("Deletion waits for drive {disk}", "Удаление ждёт диск {disk}"),
        }),
        // Which of its two drives is away the engine says in its note only.
        State::Drive | State::User => Some(L("Move interrupted", "Перенос прервался").to_owned()),
        _ => None,
    }
}

/// How far it is, 0 to 1; None where that is not known.
pub fn share(j: &Job) -> Option<f64> {
    (j.total > 0).then(|| j.done as f64 / j.total as f64)
}

fn waiting(n: usize) -> String {
    Lf!("{n} waiting", "{ru_word} {n}", ru_word = plural(n as u64, ["", ""], ["ждёт", "ждут", "ждут"]))
}

/// The line of these jobs; None while the disk rests and nobody is asked for anything.
pub fn line(jobs: &[Job]) -> Option<Line> {
    let n = jobs.iter().filter(|j| j.waits_in_line()).count();
    let with = |icon, first: String, n: usize, hurt| {
        let mut parts = vec![first];
        if n > 0 {
            parts.push(waiting(n));
        }
        Some(Line { icon, text: parts.join(" · "), hurt })
    };
    // What the user has to do comes first, then a drive, then what stands.
    let first = jobs.iter().filter(|j| j.hurts()).min_by_key(|j| match j.state {
        State::User => 0,
        State::Drive => 1,
        _ => 2,
    });
    if let Some(job) = first {
        // Those that wait in a line wait for the one that stands, not for the user.
        let n = if job.state == State::Running { n } else { 0 };
        return with(icon(job.kind), trouble(job)?, n, true);
    }
    let running: Vec<&Job> = jobs.iter().filter(|j| j.state == State::Running).collect();
    match running[..] {
        [] => {
            let next = jobs.iter().find(|j| matches!(j.state, State::Queued(_)))?;
            with(icon(next.kind), word(next.kind).to_owned(), n, false)
        }
        [one] => {
            let far = share(one).map(percent);
            let text = [Some(word(one.kind).to_owned()), far].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            with(icon(one.kind), text, n, false)
        }
        [first, ..] => {
            let same = running.iter().all(|j| word(j.kind) == word(first.kind));
            let (icon, what) = match same {
                true => (icon(first.kind), word(first.kind)),
                false => ("hard-drive", L("Disk busy", "Диск занят")),
            };
            let k = running.len();
            let ru_word = plural(k as u64, ["", ""], ["идёт", "идут", "идут"]);
            let go = Lf!("{k} running", "{ru_word} {k}");
            with(icon, format!("{what} · {go}"), n, false)
        }
    }
}

/// Where its files are, or from where to where they go, by the drives.
fn route(j: &Job) -> Option<String> {
    let (from, to) = (drive(j.folder.as_ref()), drive(j.to.as_ref()));
    let moves = matches!(j.kind, JobKind::Moving | JobKind::MovingBack);
    match (from.is_empty(), to.is_empty() || !moves || to == from) {
        (true, _) => None,
        (false, true) => Some(from),
        (false, false) => Some(format!("{from} → {to}")),
    }
}

/// The second line of a job that runs: what, where, how much of it, how fast. `brief`: among several, where
/// the time left says enough of the speed.
pub fn facts(j: &Job, brief: bool) -> String {
    let route = route(j);
    // From one drive to another says that it moves.
    let what = (!route.as_ref().is_some_and(|r| r.contains('→'))).then(|| word(j.kind).to_owned());
    let amount = (j.total > 0).then(|| match j.unit {
        JobUnit::Bytes => {
            let (a, b) = (bytes(j.done), bytes(j.total));
            Lf!("{a} of {b}", "{a} из {b}")
        }
        JobUnit::Files => Lf!(
            "{done} of {files}",
            "{done} из {files}",
            done = j.done,
            files = count(j.total, ["file", "files"], ["файла", "файлов", "файлов"]),
        ),
    });
    [what, route, amount, j.speed.filter(|_| !brief).map(speed)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// The head over those that wait in one line: moves by where they go.
pub fn head(j: &Job) -> String {
    match j.kind {
        JobKind::Moving => match away(j.folder.as_ref(), j.to.as_ref()) {
            disk if disk.is_empty() => L("Waiting to be moved", "Ждут переноса").to_owned(),
            disk => Lf!("Then to {disk}", "Потом на {disk}"),
        },
        JobKind::MovingBack => L("Waiting to be moved back", "Ждут возврата").to_owned(),
        JobKind::Checking | JobKind::CheckingFiles | JobKind::CheckingFolder => {
            L("Waiting for their check", "Ждут проверки").to_owned()
        }
        JobKind::Deleting | JobKind::DeletingFiles | JobKind::DeletingOriginals => {
            L("Waiting to be deleted", "Ждут удаления").to_owned()
        }
        _ => L("Next", "Потом").to_owned(),
    }
}
