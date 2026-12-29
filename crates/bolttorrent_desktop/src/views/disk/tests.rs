use std::time::{Duration, Instant};

use super::{
    DiskNow, line,
    now::Job,
    view::{Do, in_sight, parts, place},
    words::{facts, head, trouble, word},
};
use crate::{
    api::{DiskJob, JobKind, JobState, JobUnit, WaitsFor},
    i18n::{Lang, own_lang, set_lang},
};

const GB: u64 = 1 << 30;

fn job(id: &str, kind: JobKind, state: JobState) -> DiskJob {
    DiskJob {
        id: id.into(),
        kind,
        state,
        info_hash: Some(id.into()),
        name: Some(format!("Film {id}")),
        listed: true,
        folder: Some("D:\\Films".into()),
        to: None,
        file: None,
        files: None,
        unit: JobUnit::Bytes,
        done: 0,
        total: 0,
        since: None,
        moved: None,
        at_once: false,
        note: None,
    }
}

fn moving(id: &str, state: JobState) -> DiskJob {
    DiskJob { to: Some("E:\\Films".into()), ..job(id, JobKind::Moving, state) }
}

/// What is shown of these once they are older than two seconds.
fn shown(jobs: Vec<DiskJob>) -> Vec<Job> {
    let (mut now, at) = (DiskNow::default(), Instant::now());
    now.take(jobs.clone(), at);
    now.take(jobs, at + Duration::from_secs(3));
    now.jobs.to_vec()
}

fn said(jobs: Vec<DiskJob>) -> Option<(String, bool)> {
    line(&shown(jobs)).map(|l| (l.text.replace('\u{a0}', " "), l.hurt))
}

fn waits(n: u32) -> impl Iterator<Item = DiskJob> {
    (1..=n).map(|place| moving(&format!("w{place}"), JobState::Queued { place }))
}

#[test]
fn the_line_says_the_kind_and_how_far() {
    let _g = own_lang();
    let one = || DiskJob { done: 39, total: 100, ..moving("a", JobState::Running) };
    let check = |id: &str| job(id, JobKind::Checking, JobState::Running);
    for (lang, texts) in [
        (Lang::En, ["Moving · 39% · 3 waiting", "Moving · 39%", "Checking · 3 running · 1 waiting", "Disk busy · 2 running", "Moving · 2 waiting"]),
        (Lang::Ru, ["Перенос · 39 % · ждут 3", "Перенос · 39 %", "Проверка · идут 3 · ждёт 1", "Диск занят · идут 2", "Перенос · ждут 2"]),
    ] {
        set_lang(lang);
        let all = [
            std::iter::once(one()).chain(waits(3)).collect(),
            vec![one()],
            vec![check("a"), check("b"), check("c"), job("d", JobKind::Checking, JobState::Queued { place: 1 })],
            vec![check("a"), one()].into_iter().enumerate().map(|(i, j)| DiskJob { id: i.to_string(), ..j }).collect(),
            waits(2).collect(),
        ];
        for (jobs, text) in all.into_iter().zip(texts) {
            assert_eq!(said(jobs), Some((text.to_owned(), false)));
        }
    }
    set_lang(Lang::En);
    assert_eq!(said(vec![]), None);
    // It is tried again by itself: nobody has to look.
    assert_eq!(said(vec![job("a", JobKind::DeletingOriginals, JobState::Waiting(WaitsFor::NextTry(None)))]), None);
}

#[test]
fn what_hurts_comes_first() {
    let _g = own_lang();
    set_lang(Lang::Ru);
    let run = || DiskJob { done: 1, total: 2, ..job("r", JobKind::Checking, JobState::Running) };
    let gone = DiskJob { folder: Some("F:\\Music".into()), ..job("g", JobKind::DeletingFiles, JobState::Waiting(WaitsFor::Drive)) };
    let held = moving("h", JobState::Waiting(WaitsFor::User));
    assert_eq!(said(vec![run(), gone.clone()]), Some(("Удаление ждёт диск F:".into(), true)));
    assert_eq!(said(vec![run(), gone, held]), Some(("Перенос прервался".into(), true)));
    // Nothing for four minutes and a half, and three wait for it.
    let old = Instant::now().checked_sub(Duration::from_secs(270));
    let still = DiskJob { since: old, moved: old, done: 1, total: 2, ..moving("s", JobState::Running) };
    let with = |j: DiskJob| std::iter::once(j).chain(waits(3)).collect::<Vec<_>>();
    assert_eq!(said(with(still.clone())), Some(("Перенос стоит 4 мин · ждут 3".into(), true)));
    // The system does it in one piece: a long silence says nothing.
    assert_eq!(said(with(DiskJob { at_once: true, ..still.clone() })), Some(("Перенос · 50 % · ждут 3".into(), false)));
    // One that has not done anything yet counts from its beginning.
    assert!(said(with(DiskJob { moved: None, ..still })).unwrap().1);
}

#[test]
fn every_kind_has_words_of_its_own_in_both_languages() {
    let _g = own_lang();
    use JobKind::*;
    let all = [
        Reserving, Moving, MovingBack, Deleting, DeletingFiles, DeletingOriginals, Checking, CheckingFiles, CheckingFolder,
        Renaming, MovingParts, Creating,
    ];
    let old = Instant::now().checked_sub(Duration::from_secs(130));
    for lang in [Lang::En, Lang::Ru] {
        set_lang(lang);
        for kind in all {
            let still = shown(vec![DiskJob { since: old, moved: old, ..job("a", kind, JobState::Running) }]);
            assert!(!word(kind).is_empty() && !head(&still[0]).is_empty(), "{kind:?}");
            assert!(trouble(&still[0]).unwrap().contains('2'), "{kind:?}");
        }
    }
    set_lang(Lang::En);
    let of = |j: DiskJob| facts(&shown(vec![j])[0], false).replace('\u{a0}', " ");
    let run = JobState::Running;
    assert_eq!(of(DiskJob { done: 23 * GB, total: 60 * GB, ..moving("a", run) }), "D: → E: · 23.0 GB of 60.0 GB");
    // On one drive it says what it does.
    assert_eq!(of(DiskJob { to: Some("D:\\Other".into()), ..moving("a", run) }), "Moving · D:");
    let files = DiskJob { unit: JobUnit::Files, done: 411, total: 960, ..job("a", Deleting, run) };
    assert_eq!(of(files), "Deleting · D: · 411 of 960 files");
}

#[test]
fn a_short_job_is_not_told_of_and_a_long_one_is_at_once() {
    let (mut now, at) = (DiskNow::default(), Instant::now());
    let young = job("a", JobKind::Deleting, JobState::Running);
    assert!(!now.take(vec![young.clone()], at) && now.jobs.is_empty());
    assert!(!now.take(vec![young.clone()], at + Duration::from_secs(1)));
    assert!(now.take(vec![young.clone()], at + Duration::from_secs(2)) && now.jobs.len() == 1);
    // Nothing has changed: nothing is drawn again. Gone, it goes at once.
    assert!(!now.take(vec![young], at + Duration::from_secs(3)));
    assert!(now.take(vec![], at + Duration::from_secs(4)) && now.jobs.is_empty());
    // It runs since before the window looked.
    let old = DiskJob { since: at.checked_sub(Duration::from_secs(9)), ..job("b", JobKind::Checking, JobState::Running) };
    assert!(now.take(vec![old], at) && now.jobs.len() == 1);
}

#[test]
fn the_speed_is_told_once_it_is_steady() {
    let (mut now, at) = (DiskNow::default(), Instant::now());
    let mut look = |secs: u64, done: u64| {
        let j = DiskJob { done, total: 1000, moved: Some(at + Duration::from_secs(secs)), ..moving("a", JobState::Running) };
        now.take(vec![j], at + Duration::from_secs(secs));
        now.jobs.first().map(|j| (j.speed, j.left))
    };
    assert_eq!(look(0, 0), None);
    assert_eq!(look(3, 30), Some((None, None)));
    assert_eq!(look(5, 50), Some((Some(10), Some(95))));
    // The last seconds count, not the first ones.
    for s in 6..40 {
        look(s, 50 + (s - 5) * 20);
    }
    assert_eq!(look(40, 750), Some((Some(20), Some(13))));
    // Begun anew: nothing is known again.
    assert_eq!(look(41, 5), Some((None, None)));
}

#[test]
fn only_what_the_program_can_do_has_a_button() {
    let of = |j: DiskJob| Do::of(&shown(vec![j])[0]);
    let run = JobState::Running;
    let wait = |place| JobState::Queued { place };
    use JobKind::*;
    assert_eq!(of(job("a", Reserving, run)), Some(Do::Pause));
    assert_eq!(of(job("a", Checking, run)), Some(Do::Pause));
    assert_eq!(of(job("a", Checking, wait(2))), Some(Do::CheckFirst));
    assert_eq!(of(job("a", Checking, wait(1))), None, "it is the next one");
    assert_eq!(of(moving("a", run)), None);
    assert_eq!(of(moving("a", wait(2))), None);
    for (kind, what) in [
        (Moving, WaitsFor::User),
        (Moving, WaitsFor::Drive),
        (DeletingFiles, WaitsFor::Drive),
        (DeletingOriginals, WaitsFor::NextTry(None)),
    ] {
        assert_eq!(of(job("a", kind, JobState::Waiting(what))), Some(Do::Again), "{kind:?}");
    }
    assert_eq!(of(DiskJob { listed: false, ..job("a", Deleting, JobState::Waiting(WaitsFor::Drive)) }), None);
}

#[test]
fn what_hurts_and_runs_are_cards_and_the_rest_stands_in_lines() {
    let _g = own_lang();
    set_lang(Lang::En);
    let mut jobs = vec![moving("r", JobState::Running), moving("u", JobState::Waiting(WaitsFor::User))];
    jobs.extend(waits(2));
    jobs.push(DiskJob { to: Some("G:\\X".into()), ..moving("g", JobState::Queued { place: 3 }) });
    jobs.push(job("c", JobKind::Checking, JobState::Waiting(WaitsFor::ListOpening)));
    let p = parts(&shown(jobs));
    assert_eq!(p.cards, [1, 0]);
    let lines: Vec<(&str, usize)> = p.lines.iter().map(|(h, l)| (h.as_str(), l.len())).collect();
    assert_eq!(lines, [("Then to E:", 2), ("Then to G:", 1), ("Waiting for their check", 1)]);
    // Fifty that need the user are not fifty cards.
    let many = (0..50).map(|i| moving(&i.to_string(), JobState::Waiting(WaitsFor::User))).collect();
    let p = parts(&shown(many));
    assert_eq!((p.cards.len(), p.lines[0].1.len()), (8, 42));
}

#[test]
fn the_list_stands_over_its_line_and_stays_in_the_window() {
    // As drawn: 12 px from the right edge, over the line that begins at 909.
    assert_eq!(place((909., 819.), 1346., 844.), (898., 31., 436., 600.));
    let (x, _, w, h) = place((880., 455.), 911., 480.);
    assert!(x >= 8. && x + w <= 911. - 8. && h <= 455. - 8.);
    assert_eq!(in_sight(1000, 30., -3000., 300.), 94..116);
    assert_eq!(in_sight(3, 30., 40., 300.), 0..3);
    assert!(in_sight(1000, 30., 9000., 300.).len() < 10, "far under what is in sight");
}
