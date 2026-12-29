//! Issue #181: the line of what the disk is doing in the status bar, its list, and the places in the rows.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{Modifiers, TestAppContext, point, px, size};

use super::{Win, open_on, open_with};
use crate::{
    api::{
        DiskJob, JobKind, JobState, JobUnit, Kind, StateName, WaitsFor,
        demo::{DemoBackend, DemoOptions, Scenario},
    },
    model::StartOptions,
    prefs::{Look, Prefs},
};

const LOOKS: [Look; 2] = [Look::Tablo, Look::Classic];

fn window(cx: &mut TestAppContext, look: Look, scenario: Scenario) -> Win {
    let mut w = open_with(cx, look, scenario, Prefs::default(), StartOptions::default());
    // Those of no known age come after two seconds.
    w.tick_until("the places in the lines", |w| w.read(|m| m.disk.places.len() >= 3));
    w.frames(2);
    w
}

/// A window whose disk does what the test says.
fn on(cx: &mut TestAppContext, look: Look, jobs: Vec<DiskJob>) -> (Win, Arc<DemoBackend>) {
    let demo = Arc::new(DemoBackend::without_clock(DemoOptions { scenario: Scenario::Few, ..Default::default() }));
    demo.test_jobs(|t| t.list = Some(jobs));
    let mut w = open_on(cx, look, demo.clone(), Prefs::default(), StartOptions::default());
    w.frames(2);
    (w, demo)
}

fn long_ago(secs: u64) -> Option<Instant> {
    Instant::now().checked_sub(Duration::from_secs(secs))
}

fn job(id: usize, kind: JobKind, state: JobState) -> DiskJob {
    DiskJob {
        id: format!("job-{id}"),
        kind,
        state,
        info_hash: Some(format!("{id:040x}")),
        name: Some(format!("Film {id}")),
        listed: false,
        folder: Some("D:\\Films".into()),
        to: None,
        file: None,
        files: None,
        unit: JobUnit::Bytes,
        done: 40,
        total: 100,
        since: long_ago(30),
        moved: Some(Instant::now()),
        at_once: false,
        note: None,
    }
}

fn hash_of(w: &mut Win, name: &str) -> String {
    let name = name.to_owned();
    w.read(move |m| m.snap.as_ref().unwrap().torrents.iter().find(|t| t.name.starts_with(&name)).unwrap().info_hash.clone())
}

fn text(w: &mut Win) -> Option<(String, bool)> {
    let line = w.model.read_with(&w.cx.cx, |m, cx| crate::views::disk::line(&m.disk.now.read(cx).jobs));
    line.map(|l| (l.text.replace('\u{a0}', " "), l.hurt))
}

fn sel(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The place of a job in the list as it is now.
fn at(w: &mut Win, is: impl Fn(&crate::views::disk::Job) -> bool) -> usize {
    w.model.read_with(&w.cx.cx, |m, cx| m.disk.now.read(cx).jobs.iter().position(is)).expect("the job is shown")
}

#[gpui_kit::test]
fn a_disk_that_rests_has_no_line_and_a_young_job_none_yet(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (mut w, demo) = on(cx, look, vec![]);
        assert!(!w.drawn("disk-line"), "{look:?}");
        demo.test_jobs(|t| t.list = Some(vec![DiskJob { since: Some(Instant::now()), ..job(1, JobKind::Checking, JobState::Running) }]));
        w.cx.executor().advance_clock(Duration::from_secs(2));
        w.settle();
        assert!(!w.drawn("disk-line"), "{look:?}: it has only begun");
        w.tick_until("two seconds are over", |w| w.drawn("disk-line"));
        assert_eq!(text(&mut w), Some(("Checking · 40%".into(), false)));
        // It is over: the line goes with it.
        demo.test_jobs(|t| t.list = Some(vec![]));
        w.tick_until("the job is gone", |w| !w.drawn("disk-line"));
    }
}

#[gpui_kit::test]
fn a_press_opens_the_list_and_escape_or_a_press_beside_closes_it(cx: &mut TestAppContext) {
    for look in LOOKS {
        let mut w = window(cx, look, Scenario::Moves);
        let (said, hurt) = text(&mut w).unwrap();
        assert!(said.starts_with("Moving · ") && said.ends_with("% · 3 waiting") && !hurt, "{said}");
        // By the keys, and back.
        // Not `tab_to`: what is scrolled out of the panel beside it reaches under it.
        let line = w.cx.debug_bounds("disk-line").unwrap();
        assert!((0..200).any(|_| w.tab() == Some(line)), "{look:?}: Tab reaches the line");
        w.press("enter");
        assert!(w.drawn("disk"), "{look:?}: Enter");
        w.keys("escape");
        w.press("enter");
        assert!(w.drawn("disk"), "{look:?}: the line has the keys again");
        w.keys("escape");
        w.click_at("disk-line");
        assert!(w.drawn("disk") && w.drawn("disk-card-0") && w.drawn("disk-row-3"), "{look:?}");
        let (card, line) = (w.cx.debug_bounds("disk").unwrap(), w.cx.debug_bounds("disk-line").unwrap());
        assert!(card.bottom() <= line.top() && card.right() <= px(1200. - 8.) && card.top() >= px(0.), "{look:?}: {card:?}");
        assert!(!w.drawn("disk-do-0"), "a move cannot be stopped");
        w.keys("escape");
        assert!(!w.drawn("disk"), "{look:?}: Esc");
        w.click_at("disk-line");
        w.click_at("disk-line");
        assert!(!w.drawn("disk"), "{look:?}: the same line closes it");
        w.click_at("disk-line");
        w.cx.simulate_click(point(px(300.), px(500.)), Modifiers::none());
        w.settle();
        assert!(!w.drawn("disk"), "{look:?}: a press beside it");
        // A name leads to its torrent.
        w.click_at("disk-line");
        w.tab_to("disk-name-1");
        w.press("enter");
        assert!(!w.drawn("disk"));
        let sintel = hash_of(&mut w, "Sintel");
        assert_eq!(w.read(|m| m.list.selected.get(Kind::Intake).clone()), Some(sintel), "{look:?}");
    }
}

#[gpui_kit::test]
fn the_buttons_do_what_they_say(cx: &mut TestAppContext) {
    for look in LOOKS {
        let mut w = window(cx, look, Scenario::Jobs);
        let state = |w: &mut Win, name: &str| {
            let hash = hash_of(w, name);
            w.read(move |m| m.torrent(&hash).unwrap().state)
        };
        // Two things wait for the user: that is what the line is about.
        assert_eq!(text(&mut w), Some(("Move interrupted".into(), true)), "{look:?}");
        w.click_at("disk-line");
        let i = at(&mut w, |j| j.kind == JobKind::Reserving);
        w.click_at(sel(format!("disk-do-{i}")));
        w.tick_until("the download is paused", |w| state(w, "Blender") == StateName::Paused);
        assert!(w.drawn("disk"), "{look:?}: the list stays");
        // The window takes a snapshot a second.
        let next = || std::thread::sleep(Duration::from_millis(1100));
        next();
        // The last of the checks goes first, once its line is in sight.
        let last = hash_of(&mut w, "Project Gutenberg");
        let i = at(&mut w, |j| j.hash.as_ref() == Some(&last));
        w.tab_to(sel(format!("disk-do-{i}")));
        w.press("enter");
        w.tick_until("the check has begun", |w| {
            let last = last.clone();
            w.read(move |m| !m.torrent(&last).unwrap().check_waits())
        });
        // An interrupted move is looked at again.
        next();
        let photo = hash_of(&mut w, "Photo");
        let i = at(&mut w, |j| j.hash.as_ref() == Some(&photo));
        w.tab_to(sel(format!("disk-do-{i}")));
        w.press("enter");
        w.tick_until("its files are checked", |w| state(w, "Photo") == StateName::Checking);
    }
}

#[gpui_kit::test]
fn a_job_that_ends_leaves_the_open_list_and_the_last_one_closes_it(cx: &mut TestAppContext) {
    for look in LOOKS {
        let all = vec![job(1, JobKind::Deleting, JobState::Running), job(2, JobKind::Deleting, JobState::Queued { place: 1 })];
        let (mut w, demo) = on(cx, look, all);
        w.click_at("disk-line");
        assert!(w.drawn("disk-card-0") && w.drawn("disk-row-1"));
        demo.test_jobs(|t| t.list.as_mut().unwrap().truncate(1));
        w.tick_until("the one that waited is gone", |w| !w.drawn("disk-row-1"));
        assert!(w.drawn("disk"), "{look:?}");
        demo.test_jobs(|t| t.list = Some(vec![]));
        w.tick_until("nothing is left", |w| !w.drawn("disk"));
        assert!(!w.read(|m| m.disk.open) && !w.drawn("disk-line"), "{look:?}");
    }
}

#[gpui_kit::test]
fn a_thousand_that_wait_are_drawn_a_screen_at_a_time(cx: &mut TestAppContext) {
    let mut all = vec![job(0, JobKind::Deleting, JobState::Running)];
    all.extend((1..=1000).map(|place| job(place as usize, JobKind::Deleting, JobState::Queued { place })));
    let (mut w, _demo) = on(cx, Look::Tablo, all);
    assert_eq!(text(&mut w), Some(("Deleting · 40% · 1000 waiting".into(), false)));
    w.click_at("disk-line");
    assert!(w.drawn("disk-row-4") && !w.drawn("disk-row-5"), "folded after a few");
    w.click_at("disk-more-0");
    w.frames(2);
    let drawn = |w: &mut Win| (1..=1000).filter(|i| w.drawn(sel(format!("disk-row-{i}")))).collect::<Vec<_>>();
    let first = drawn(&mut w);
    assert!(first.first() == Some(&1) && first.len() < 40, "{}", first.len());
    // The keys stayed in the list, and the wheel goes on to the last one.
    let middle = w.cx.debug_bounds("disk").unwrap().center();
    for _ in 0..60 {
        w.cx.simulate_event(gpui_kit::ScrollEvent {
            position: middle,
            delta: gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-900.))),
            ..Default::default()
        });
        w.frames(1);
    }
    let last = drawn(&mut w);
    assert!(last.last() == Some(&1000) && last.len() < 40, "{last:?}");
    w.keys("escape");
    assert!(!w.drawn("disk"));
}

#[gpui_kit::test]
fn a_minute_without_a_byte_is_amber_but_not_in_one_piece(cx: &mut TestAppContext) {
    for look in LOOKS {
        let still = DiskJob { moved: long_ago(250), since: long_ago(900), ..job(1, JobKind::Moving, JobState::Running) };
        let (mut w, demo) = on(cx, look, vec![still.clone()]);
        assert_eq!(text(&mut w), Some(("Move stalled for 4 min".into(), true)), "{look:?}");
        demo.test_jobs(|t| t.list = Some(vec![DiskJob { at_once: true, ..still }]));
        w.tick_until("the system does it at once", |w| text(w) == Some(("Moving · 40%".into(), false)));
    }
}

#[gpui_kit::test]
fn a_narrow_window_keeps_the_line_whole(cx: &mut TestAppContext) {
    for look in LOOKS {
        let gone = DiskJob { folder: Some("F:\\Music".into()), ..job(1, JobKind::DeletingFiles, JobState::Waiting(WaitsFor::Drive)) };
        let (mut w, _demo) = on(cx, look, vec![gone]);
        assert_eq!(text(&mut w), Some(("Deletion waits for drive F:".into(), true)));
        for width in [911., 1500.] {
            w.cx.simulate_resize(size(px(width), px(480.)));
            w.frames(3);
            let line = w.cx.debug_bounds("disk-line").unwrap();
            assert!(line.left() >= px(0.) && line.right() <= px(width), "{look:?} {width}: {line:?}");
            w.click_at("disk-line");
            let card = w.cx.debug_bounds("disk").unwrap();
            assert!(card.left() >= px(8.) && card.right() <= px(width - 8.) && card.top() >= px(8.), "{look:?} {width}: {card:?}");
            w.keys("escape");
        }
    }
}

#[gpui_kit::test]
fn a_row_says_its_place(cx: &mut TestAppContext) {
    let mut w = window(cx, Look::Tablo, Scenario::Moves);
    let godot = hash_of(&mut w, "Godot");
    assert_eq!(w.read(|m| m.disk.places[&godot].words()), "to E:, 2nd in line");
    let mut w = window(cx, Look::Classic, Scenario::Jobs);
    let kdenlive = hash_of(&mut w, "Project Gutenberg");
    assert_eq!(w.read(|m| m.disk.places[&kdenlive].words()), "2nd in the line of checks");
}

#[gpui_kit::test]
fn nothing_is_asked_while_nobody_can_see_it(cx: &mut TestAppContext) {
    let (mut w, demo) = on(cx, Look::Tablo, vec![]);
    let asked = || demo.test_jobs(|t| (t.asked, t.counted));
    let tick = |w: &mut Win, n: usize| {
        for _ in 0..n {
            w.cx.executor().advance_clock(Duration::from_secs(1));
            w.settle();
        }
    };
    let was = asked();
    tick(&mut w, 10);
    let now = asked();
    assert_eq!(now.0, 0, "a disk that rests is only counted");
    assert!((4..=6).contains(&(now.1 - was.1)), "{was:?} {now:?}");
    w.update_model(|m, cx| m.set_shown(false, cx));
    tick(&mut w, 1);
    let was = asked();
    tick(&mut w, 10);
    assert_eq!(asked(), was, "hidden");
    w.update_model(|m, cx| m.set_shown(true, cx));
    assert!(asked().1 > was.1, "at once when it is back");
}

/// A job that ends takes its button with it: the keys are not on that of the next torrent then.
#[gpui_kit::test]
fn the_keys_do_not_slip_to_the_next_job(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (mut w, demo) = on(cx, look, vec![]);
        let hashes = w.read(|m| m.snap.as_ref().unwrap().torrents.iter().map(|t| t.info_hash.clone()).take(3).collect::<Vec<_>>());
        let job = |(i, hash): (usize, &String)| DiskJob {
            info_hash: Some(hash.clone()),
            listed: true,
            ..job(i, JobKind::Checking, JobState::Running)
        };
        let all: Vec<DiskJob> = hashes.iter().enumerate().map(job).collect();
        let paused = |w: &mut Win| {
            // The window takes a snapshot a second.
            std::thread::sleep(Duration::from_millis(1100));
            w.cx.executor().advance_clock(Duration::from_secs(2));
            w.settle();
            let hashes = hashes.clone();
            w.read(move |m| hashes.iter().map(|h| m.torrent(h).unwrap().state == StateName::Paused).collect::<Vec<_>>())
        };
        demo.test_jobs(|t| t.list = Some(all.clone()));
        w.tick_until("the three are told of", |w| w.drawn("disk-line"));
        w.click_at("disk-line");
        w.tab_to("disk-do-0");
        demo.test_jobs(|t| t.list = Some(all[1..].to_vec()));
        w.tick_until("the first is over", |w| !w.drawn("disk-card-2"));
        w.press("enter");
        assert_eq!(paused(&mut w), [false; 3], "{look:?}");
        w.tab_to("disk-do-0");
        w.press("enter");
        assert_eq!(paused(&mut w), [false, true, false], "{look:?}: the one the button stands at");
    }
}

/// A details window of its own is looked at while the main one is hidden: it says no place nobody asks about.
#[gpui_kit::test]
fn a_hidden_window_leaves_no_old_places(cx: &mut TestAppContext) {
    let mut w = window(cx, Look::Tablo, Scenario::Moves);
    w.update_model(|m, cx| m.set_shown(false, cx));
    assert!(w.read(|m| m.disk.places.is_empty()));
    w.update_model(|m, cx| m.set_shown(true, cx));
    w.tick_until("they are known again", |w| w.read(|m| m.disk.places.len() >= 3));
}
