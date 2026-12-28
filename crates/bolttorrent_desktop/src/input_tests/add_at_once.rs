//! Issue #113: the disk takes its time over an add. The press on «Скачать» is taken at once, the torrent stands
//! in the list as one that is being added, and what goes wrong later brings the dialog back as it was.

use std::{sync::Arc, time::Duration};

use gpui_kit::TestAppContext;

use super::{Win, add_names::Temp, add_window::with_windows, open, open_on};
use crate::{
    api::{AddRequest, Asked, Kind, Preview, Source, StateName, Torrent, demo::{DemoBackend, DemoOptions, ON_HOLD}},
    model::{AppModel, QUICK, StartOptions, ToastTone, WALKS},
    model_gate::TOLD,
    prefs::{Look, Prefs},
    views::{dialogs::quick::tell_let_go, list::menu::row_menu},
};

/// The disk does not answer until this goes.
struct Disk;

impl Disk {
    fn sleeps() -> Self {
        ON_HOLD.set(true);
        Disk
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        ON_HOLD.set(false);
    }
}

impl Win {
    fn ticks(&mut self, by: Duration) {
        self.cx.executor().advance_clock(by);
        self.cx.run_until_parked();
    }

    fn listed(&mut self, name: &str) -> Option<Torrent> {
        self.read(|m| {
            let all = &m.snap.as_ref().unwrap().torrents;
            all.iter().find(|t| t.original_name == name).cloned()
        })
    }

    fn asked(&mut self, name: &str) -> Option<Asked> {
        self.listed(name).and_then(|t| t.asked)
    }

    fn press_retry(&mut self) {
        self.update_model(|m, cx| {
            let toast = m.toaster.toasts.iter().find(|t| t.tone == ToastTone::Error).expect("a note of what failed");
            let again = toast.action.clone().expect("«Повторить»");
            (again.run)(m, cx);
        });
        self.frames(2);
    }
}

fn demo_of(cx: &mut TestAppContext, look: Look) -> (Win, Arc<DemoBackend>) {
    let demo = Arc::new(DemoBackend::without_clock(DemoOptions::default()));
    (open_on(cx, look, demo.clone(), Prefs::default(), StartOptions::default()), demo)
}

fn gate(m: &AppModel) -> bool {
    m.adding.gate.is_some()
}

/// The dialog goes and the torrent is in the list with words for what goes on; the engine's row takes its place
/// under the same hash, and is picked.
#[gpui_kit::test]
fn a_slow_disk_keeps_nobody_in_the_dialog(cx: &mut TestAppContext) {
    let dir = Temp::new("slow");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        let had = w.read(|m| m.snap.as_ref().unwrap().torrents.len());
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        w.click_on("g-file-2");
        let disk = Disk::sleeps();
        w.click_at("g-start");
        assert!(w.read(gate) && w.listed("Film.2026").is_none(), "{look:?}: a quick disk answers first");
        w.ticks(QUICK);
        assert!(!w.read(gate), "{look:?}");
        let row = w.listed("Film.2026").expect("in the list at once");
        assert_eq!((row.asked, row.state, row.selected_bytes), (Some(Asked::Add), StateName::Queued, 907), "{look:?}");
        let last = w.read(|m| m.torrents_of(Kind::Intake).iter().filter_map(|t| t.queue_pos).max());
        assert_eq!(row.queue_pos, last, "{look:?}: where the engine will put it");
        assert!(crate::present::line(&row, None, Default::default()).starts_with("adding… · waiting for the disk"));
        // The engine tells of the others meanwhile: the row stays, once.
        w.update_model(|m, cx| {
            let mut s = m.snap.as_deref().unwrap().clone();
            s.torrents.retain(|t| !t.is_coming());
            s.events_rev += 1;
            m.win.snap_at = None;
            m.on_event(crate::api::BackendEvent::Snapshot(Arc::new(s)), cx);
        });
        assert_eq!(w.read(|m| m.snap.as_ref().unwrap().torrents.len()), had + 1, "{look:?}");
        assert!(w.read(|m| m.toaster.toasts.is_empty()), "{look:?}: the row says it");
        drop(disk);
        w.wait(|m| m.adding.under_way.is_empty());
        let row = w.listed("Film.2026").unwrap();
        assert_eq!(row.asked, None, "{look:?}");
        assert_eq!(w.read(|m| m.list.selected.get(Kind::Intake).clone()), Some(row.info_hash.clone()), "{look:?}");
        assert_eq!(w.read(|m| m.snap.as_ref().unwrap().torrents.len()), had + 1, "{look:?}");
        assert_eq!(w.read(|m| m.toaster.toasts.len()), 1, "{look:?}: that it was added");
    }
}

/// Nothing is asked of the engine about a torrent it does not have: the commands say why.
#[gpui_kit::test]
fn a_torrent_on_its_way_takes_no_commands(cx: &mut TestAppContext) {
    let dir = Temp::new("commands");
    for look in [Look::Tablo, Look::Classic] {
        let mut w = open(cx, look);
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        let _disk = Disk::sleeps();
        w.keys("enter");
        w.ticks(QUICK);
        let row = w.listed("Film.2026").unwrap();
        assert_eq!(row_menu(&row, row.kind).len(), 2, "{look:?}: details and the name");
        w.update_model(|m, cx| m.select(Some(row.info_hash.clone()), cx));
        w.frames(2);
        assert!(!w.drawn("panel-pause"), "{look:?}");
        let hash = row.info_hash.clone();
        w.update_model(|m, cx| m.ask_remove(Some(vec![hash]), cx));
        assert!(w.read(|m| m.dialogs.removing.is_none()), "{look:?}");
        // Nor does any other way to them ask the engine: it would answer that it knows no such torrent.
        w.keys("space delete");
        w.wait(|m| m.dialogs.removing.is_none());
        w.keys("ctrl-shift-r");
        let said = |m: &AppModel| m.toaster.toasts.iter().map(|t| (t.tone, t.text.clone())).collect::<Vec<_>>();
        let said = w.read(said);
        assert_eq!(said.len(), 1, "{look:?}: {said:?}");
        let (tone, text) = &said[0];
        assert!(*tone == ToastTone::Info && text.contains("still being added"), "{look:?}: {said:?}");
    }
}

/// Another row picked while the disk was waited for stays picked.
#[gpui_kit::test]
fn the_added_one_takes_no_selection_away(cx: &mut TestAppContext) {
    let dir = Temp::new("picked");
    let mut w = open(cx, Look::Tablo);
    w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
    let disk = Disk::sleeps();
    w.keys("enter");
    w.ticks(QUICK);
    let other = w.read(|m| {
        let now = m.list.selected.get(Kind::Intake).clone();
        let others = m.torrents_of(Kind::Intake).into_iter().map(|t| t.info_hash.clone());
        others.into_iter().find(|h| Some(h) != now.as_ref()).unwrap()
    });
    w.update_model(|m, cx| m.select(Some(other.clone()), cx));
    drop(disk);
    w.wait(|m| m.adding.under_way.is_empty());
    assert_eq!(w.read(|m| m.list.selected.get(Kind::Intake).clone()), Some(other));
}

/// Refused after the dialog went: said, and the way back has the ticks, the names and the options.
#[gpui_kit::test]
fn a_late_refusal_brings_the_dialog_back_as_it_was(cx: &mut TestAppContext) {
    let dir = Temp::new("refused");
    for look in [Look::Tablo, Look::Classic] {
        let (mut w, demo) = demo_of(cx, look);
        w.update_model(|m, _| m.opens.gate_folder = Some("E:\\Chosen".into()));
        w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
        w.update_model(|m, _| m.opens.gate_names = Some("film.mkv=Other.mkv".into()));
        w.frames(3);
        w.click_on("g-file-2");
        let disk = Disk::sleeps();
        demo.refuse_late("Access is denied");
        w.click_at("g-start");
        w.ticks(QUICK);
        assert!(!w.read(gate) && w.listed("Film.2026").is_some(), "{look:?}");
        drop(disk);
        w.wait(|m| m.adding.under_way.is_empty());
        assert!(w.listed("Film.2026").is_none(), "{look:?}: it is not in the list");
        let said = w.read(|m| m.toaster.toasts.iter().map(|t| t.text.clone()).collect::<Vec<_>>());
        assert!(said.len() == 1 && said[0].contains("Film.2026") && said[0].contains("denied"), "{look:?}: {said:?}");
        w.press_retry();
        w.tick_until("the files are listed", |w| w.drawn("g-file-1"));
        w.click_at("g-start");
        w.wait(|m| m.adding.gate.is_none() && m.adding.under_way.is_empty());
        let row = w.listed("Film.2026").expect("the second time it goes");
        assert_eq!(row.folder, "E:\\Chosen\\Film.2026", "{look:?}");
        let files = futures::executor::block_on(w.read(|m| m.backend()).files().rows(&row.info_hash)).unwrap();
        let taken: Vec<&str> = files.iter().filter(|f| f.included).map(|f| f.path.last().unwrap().as_str()).collect();
        assert_eq!(taken, ["film-sample.mkv", "Other.mkv"], "{look:?}");
    }
}

/// Air's are asked about one by one: what was chosen of the refused one waits for its turn with it.
#[gpui_kit::test]
fn a_refused_one_of_air_keeps_its_folder_behind_another(cx: &mut TestAppContext) {
    let demo = Arc::new(DemoBackend::without_clock(DemoOptions::default()));
    let mut w = open_on(cx, Look::Tablo, demo.clone(), super::air_on(), StartOptions::default());
    let link = |n: u8| Source::File(format!("C:\\Torrents\\Own {n}.torrent"));
    w.add_dialog(Kind::Air, link(1), "g-air-folder");
    w.tick_until("the file is read", |w| w.drawn("g-dir-root") || w.here("g-file-0"));
    w.click_at("g-air-folder");
    w.cx.simulate_path_prompt_response(|_| Some(vec!["E:\\Mine".into()]));
    w.tick_until("its files are found there", |w| {
        w.frames(1);
        w.read(|m| m.adding.gate.is_some()) && w.here("g-file-0")
    });
    let disk = Disk::sleeps();
    demo.refuse_late("Access is denied");
    w.update_model(|m, cx| m.receive_as(Kind::Air, vec![link(2)], cx));
    w.click_at("g-start");
    w.ticks(QUICK);
    assert_eq!(w.read(|m| m.adding.gate.clone().unwrap().source), Some(link(2)), "the next one's turn");
    drop(disk);
    w.wait(|m| m.adding.under_way.is_empty());
    w.press_retry();
    assert!(w.read(|m| m.adding.again.is_some()), "not for the one that is asked about now");
    w.update_model(|m, cx| m.open_gate(None, cx));
    w.frames(2);
    assert_eq!(w.read(|m| m.adding.gate.clone().unwrap().source), Some(link(1)));
    assert!(w.read(|m| m.adding.again.is_none()));
}

/// A list goes the same way: each has its row, the next ones wait for their turn, and the refused are one note.
#[gpui_kit::test]
fn a_list_goes_at_once_too(cx: &mut TestAppContext) {
    let dir = Temp::new("list");
    let all: Vec<Source> = ["One", "Two", "Three"].map(|n| dir.torrent(n, &[("a.bin", 5), ("b.bin", 5)])).into();
    let (mut w, demo) = demo_of(cx, Look::Tablo);
    w.update_model(|m, cx| m.receive_as(Kind::Intake, all.clone(), cx));
    w.tick_until("all are read", |w| (0..3).all(|i| w.here(&format!("g-one-open-{i}"))));
    let disk = Disk::sleeps();
    demo.refuse_late("The disk is full");
    demo.refuse_late("The disk is full");
    w.click_at("g-start");
    w.ticks(QUICK);
    assert!(!w.read(|m| gate(m) || !m.adding.inbox.is_empty()));
    let asked = ["One", "Two", "Three"].map(|n| w.asked(n));
    assert_eq!(asked, [Some(Asked::Add), Some(Asked::AddInTurn), Some(Asked::AddInTurn)]);
    drop(disk);
    w.wait(|m| m.adding.under_way.is_empty());
    assert!(w.listed("One").is_none() && w.listed("Two").is_none() && w.listed("Three").is_some());
    let errors = w.read(|m| m.toaster.toasts.iter().filter(|t| t.tone == ToastTone::Error).count());
    assert_eq!(errors, 1);
    w.press_retry();
    assert_eq!(w.read(|m| m.adding.sources().cloned().collect::<Vec<_>>()), all[..2]);
    w.tick_until("each says why", |w| w.here("g-one-said-0: the disk is full"));
}

/// The small window of a link goes at once, and a refusal that comes when nobody sees the main window is told.
#[gpui_kit::test]
fn the_small_window_goes_at_once_too(cx: &mut TestAppContext) {
    from_the_small_window(cx, false);
}

#[gpui_kit::test]
fn a_late_refusal_is_told_when_nobody_sees_the_window(cx: &mut TestAppContext) {
    from_the_small_window(cx, true);
}

fn from_the_small_window(cx: &mut TestAppContext, late: bool) {
    let dir = Temp::new(if late { "small-late" } else { "small" });
    let Source::File(file) = dir.film() else { unreachable!() };
    {
        let demo = Arc::new(DemoBackend::without_clock(DemoOptions::default()));
        let mut w = super::add_window::with_demo(cx, Look::Tablo, demo.clone());
        w.work_elsewhere();
        w.launched(&[&file]);
        let mut small = w.small();
        small.tick_until("the file is read", |s| s.here("g-file-0"));
        let disk = Disk::sleeps();
        if late {
            demo.refuse_late("Access is denied");
        }
        small.keys("enter");
        w.tick_a_little();
        assert!(w.others().is_empty() && w.asked("Film.2026") == Some(Asked::Add));
        assert_eq!(TOLD.take(), Vec::<String>::new());
        drop(disk);
        w.wait(|m| m.adding.under_way.is_empty());
        w.tick_a_little();
        let told = TOLD.take();
        assert_eq!((told.len(), w.listed("Film.2026").is_some()), if late { (1, false) } else { (0, true) }, "{told:?}");
    }
}

/// Without the dialog the row says the same, and a quit tells what it cuts off, a search begun in the dialog too.
#[gpui_kit::test]
fn a_quit_tells_of_the_adds_it_cuts_off(cx: &mut TestAppContext) {
    let dir = Temp::new("quit");
    let mut w = with_windows(cx, Look::Tablo);
    w.add_dialog(Kind::Intake, dir.film(), "g-file-1");
    let disk = Disk::sleeps();
    w.keys("enter");
    w.update_model(|m, _| tell_let_go(m));
    let told = TOLD.take();
    assert!(told.len() == 1 && told[0].contains("“Film.2026” was being added"), "{told:?}");
    drop(disk);
    w.wait(|m| m.adding.under_way.is_empty() && m.adding.gate.is_none());
    w.update_model(|m, _| tell_let_go(m));
    assert_eq!(TOLD.take(), Vec::<String>::new());
    // «Скачать» before the files of a link were found.
    let _disk = Disk::sleeps();
    let link = Source::Magnet(format!("magnet:?xt=urn:btih:{:040x}&dn=Torrent+9", 9));
    w.update_model(|m, cx| m.receive_as(Kind::Intake, vec![link], cx));
    w.frames(1);
    w.click_at("g-start");
    w.update_model(|m, _| tell_let_go(m));
    let told = TOLD.take();
    assert!(told.len() == 1 && told[0].starts_with("“Torrent 9” was not added"), "{told:?}");
}

/// A search that was called off is over: a quit does not tell of it, and tells of the same link looked for anew.
#[gpui_kit::test]
fn a_quit_is_silent_about_a_search_called_off(cx: &mut TestAppContext) {
    let mut w = with_windows(cx, Look::Tablo);
    let disk = Disk::sleeps();
    let link = Source::Magnet(format!("magnet:?xt=urn:btih:{:040x}&dn=Torrent+9", 9));
    let begin = |w: &mut Win| {
        w.update_model(|m, cx| m.receive_as(Kind::Intake, vec![link.clone()], cx));
        w.frames(1);
        w.click_at("g-start");
        assert_eq!(w.read(|m| m.adding.sought.clone()), std::slice::from_ref(&link));
    };
    begin(&mut w);
    w.update_model(|m, cx| {
        let id = m.toaster.toasts.iter().find(|t| t.action.is_some()).expect("«Ищем файлы…»").id;
        m.run_toast_action(id, cx);
    });
    w.update_model(|m, _| tell_let_go(m));
    assert_eq!(TOLD.take(), Vec::<String>::new());
    // The answer to the first search takes nothing from the second.
    begin(&mut w);
    drop(disk);
    w.wait(|m| m.adding.sought.is_empty() && m.adding.under_way.is_empty());
    let left = w.read(|m| m.toaster.toasts.iter().filter(|t| t.action.is_some() && t.ttl == 0).count());
    assert_eq!(left, 0, "its note goes with it");
}

/// Hundreds at once into a list of thousands: that list is gone through a few times, not once or twice for each of them.
#[gpui_kit::test]
fn hundreds_at_once_do_not_stop_the_window(cx: &mut TestAppContext) {
    const N: usize = 500;
    let mut w = open(cx, Look::Tablo);
    super::list::populate(&mut w, 3_000);
    let adds: Vec<(AddRequest, Preview)> = (0..N).map(one_of_many).collect();
    WALKS.set(0);
    let ways = w.update_model_ret(|m, cx| m.adds_begin(adds.iter().map(|(req, p)| Some((req, p))), cx));
    w.ticks(QUICK);
    let coming = |w: &mut Win| {
        w.read(|m| {
            let all = m.snap.as_ref().unwrap().torrents.iter();
            all.filter(|t| t.is_coming()).map(|t| (t.asked, t.queue_pos.unwrap())).collect::<Vec<_>>()
        })
    };
    let rows = coming(&mut w);
    assert_eq!((rows.len(), rows[0].0, rows[1].0), (N, Some(Asked::Add), Some(Asked::AddInTurn)));
    assert!(rows.windows(2).all(|two| two[1].1 == two[0].1 + 1), "one behind the other");
    assert_eq!(WALKS.get(), 1, "one press");
    // One after another, a hundredth of a second each: refused, so that each leaves the list.
    for (i, id) in ways.into_iter().enumerate() {
        let id = id.unwrap();
        w.update_model(|m, cx| m.add_in_turn(id, cx));
        w.update_model(|m, cx| m.add_ends(id, None, cx));
        if i + 1 < N {
            w.ticks(Duration::from_millis(10));
        }
        if i == 249 {
            w.ticks(Duration::from_millis(100));
            let rows = coming(&mut w);
            assert_eq!(rows.len(), 250, "the list keeps up");
        }
    }
    assert!(coming(&mut w).is_empty(), "the end of them all does not wait");
    assert!(WALKS.get() < 80, "{} walks", WALKS.get());
}

fn one_of_many(n: usize) -> (AddRequest, Preview) {
    let name = format!("Mine {n}");
    let preview = Preview {
        info_hash: format!("{:040X}", 0xabc_0000 + n),
        name: name.clone(),
        total_bytes: 10,
        private: false,
        tracker_hosts: Vec::new(),
        files: Vec::new(),
        multi_file: false,
        already: None,
        air: None,
        select_only: None,
        info_hash_v2: None,
        direct: None,
    };
    let req = AddRequest {
        source: Source::File(format!("C:\\Torrents\\{name}.torrent")),
        kind: Kind::Intake,
        folder: "D:\\Downloads".into(),
        only_files: None,
        start_paused: false,
        ratio_limit: None,
        opts: Default::default(),
    };
    (req, preview)
}
