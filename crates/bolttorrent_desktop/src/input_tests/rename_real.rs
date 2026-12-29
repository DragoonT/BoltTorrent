//! Issue #170: "Rename files" over the real engine and real files, as the second review tried it.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use bolttorrent_core::{self as core, engine::AddRequest};
use bolttorrent_services::{Logging, RunMode, Services};
use futures::executor::block_on;
use gpui_kit::{TestAppContext, px};

use super::{Win, open_on};
use crate::{
    api::live::LiveBackend,
    model::StartOptions,
    prefs::{Look, Prefs},
};

/// A torrent of real files in a folder of the test's own, all there.
pub(super) struct Real {
    pub root: PathBuf,
    pub home: PathBuf,
    pub services: Services,
    pub hash: String,
    pub rt: &'static tokio::runtime::Runtime,
}

impl Drop for Real {
    fn drop(&mut self) {
        self.rt.block_on(self.services.shutdown());
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub(super) fn real(name: &str, torrent: &str, files: &[&str]) -> Real {
    let files: Vec<_> = files.iter().enumerate().map(|(i, f)| (*f, 20_000 + i * 700)).collect();
    real_by(name, torrent, &files, |config, rt| {
        let probe = Arc::new(core::SystemProbe::new(config.interface.clone()));
        core::Engine::start_offline(config, probe, rt).unwrap()
    })
}

pub(super) fn real_by(
    name: &str,
    torrent: &str,
    files: &[(&str, usize)],
    start: impl FnOnce(core::Config, tokio::runtime::Handle) -> core::Engine,
) -> Real {
    let root = std::env::temp_dir().join(format!("bolt-rename-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let home = root.join("dl").join(torrent);
    for (i, (f, length)) in files.iter().enumerate() {
        let at = home.join(f);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, vec![i as u8 + 1; *length]).unwrap();
    }
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(3).enable_all().build().unwrap();
    let rt: &'static _ = Box::leak(Box::new(rt));
    let data = root.join("state");
    fs::create_dir_all(&data).unwrap();
    let config = core::Config { data_dir: Some(data.clone()), ..core::Config::default() };
    let engine = Arc::new(start(config, rt.handle().clone()));
    let services = Services::new(engine, rt.handle().clone(), &data.join("config.toml"), Logging::install("warn"), RunMode::Check);
    let made = root.join("made.torrent");
    let hash = rt.block_on(async {
        let torrent = core::CreateRequest {
            path: home.clone(),
            name: None,
            trackers: vec![],
            private: false,
            piece_length: Some(16384),
            comment: None,
            output: made.clone(),
            seed: None,
            format: Default::default(),
            tracker_tiers: vec![],
            web_seeds: vec![],
            source: None,
            ignore_dotfiles: false,
            align_files_from: None,
        };
        services.create_torrent(torrent).await.unwrap();
        let add = AddRequest {
            source: core::Source::File(made),
            kind: core::Kind::Intake,
            folder: root.join("dl"),
            only_files: None,
            start_paused: false,
            ratio_limit: None,
            opts: Default::default(),
        };
        services.add(add).await.unwrap()
    });
    Real { root, home, services, hash, rt }
}

pub(super) fn window(cx: &mut TestAppContext, r: &Real) -> Win {
    let (tx, _rx) = async_channel::unbounded();
    let backend = LiveBackend::new(r.services.clone(), r.rt.handle().clone(), tx);
    let mut w = open_on(cx, Look::Tablo, backend, Prefs::default(), StartOptions::default());
    w.cx.simulate_resize(gpui_kit::size(px(1200.), px(1500.)));
    w.cx.update(|window, _| window.activate_window());
    w.frames(2);
    w
}

fn ask(w: &mut Win, hash: &str) {
    let hash = hash.to_owned();
    w.update_model(|m, cx| m.ask_rename_files(hash, Vec::new(), cx));
    w.tick_until("the names are read", |w| w.drawn("rf-example"));
}

pub(super) fn disk(home: &Path) -> Vec<String> {
    fn walk(at: &Path, home: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(at).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, home, out)
            } else {
                out.push(p.strip_prefix(home).unwrap().to_string_lossy().replace('\\', "/"))
            }
        }
    }
    let mut out = Vec::new();
    walk(home, home, &mut out);
    out.sort();
    out
}

fn listed(w: &mut Win, hash: &str) -> Vec<String> {
    let rows = block_on(w.read(|m| m.backend()).files().rows(hash)).unwrap();
    let mut out: Vec<String> = rows.iter().map(|f| f.path.join("/")).collect();
    out.sort();
    out
}

const SEASON: &[&str] = &[
    "Season 1/episode 1 - Один.mkv",
    "Season 1/episode 1 - Один.ru.srt",
    "Season 1/episode 2 - Два 🌊.mkv",
    "Season 1/episode 3 - Три.mkv",
];

fn go(w: &mut Win) {
    w.click_on("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
}

fn undo(w: &mut Win) {
    press_undo(w);
    w.wait(|m| m.toaster.toasts.iter().any(|t| t.text == "The former names are back"));
}

fn press_undo(w: &mut Win) {
    let run = w.read(|m| m.toaster.toasts.iter().rev().find_map(|t| t.action.as_ref()).unwrap().run.clone());
    w.update_model(|m, cx| run(m, cx));
}

#[gpui_kit::test]
fn it_renames_and_takes_it_back(cx: &mut TestAppContext) {
    let r = real("plain", "Маяк", SEASON);
    let mut w = window(cx, &r);
    let before = disk(&r.home);
    ask(&mut w, &r.hash);
    go(&mut w);
    let now = disk(&r.home);
    assert_eq!(now, listed(&mut w, &r.hash));
    assert!(now.iter().all(|n| n.contains("Маяк - S01E0")), "{now:#?}");
    undo(&mut w);
    assert_eq!(disk(&r.home), before);
}

/// "Undo" beside "Renamed: 4 files" takes back that rename, and nothing the person did before it.
#[gpui_kit::test]
fn undo_leaves_what_was_renamed_before(cx: &mut TestAppContext) {
    let r = real("undo", "Lamp", SEASON);
    r.rt.block_on(async {
        r.services.rename_path(&r.hash, vec!["Season 1".into()], "Season 2".into()).await.unwrap();
        let third = vec!["Season 2".into(), "episode 3 - Три.mkv".into()];
        r.services.rename_path(&r.hash, third, "episode 3 - My own title.mkv".into()).await.unwrap();
    });
    let before = disk(&r.home);
    let mut w = window(cx, &r);
    ask(&mut w, &r.hash);
    go(&mut w);
    undo(&mut w);
    assert_eq!(disk(&r.home), before, "Undo gave back something else than what was there before the rename");
}

/// A half-downloaded torrent with a file left out.
#[gpui_kit::test]
fn half_of_it_is_downloaded(cx: &mut TestAppContext) {
    let r = real("half", "Lamp", SEASON);
    fs::rename(r.home.join("Season 1/episode 2 - Два 🌊.mkv"), r.home.join("Season 1/episode 2 - Два 🌊.mkv.!qB")).unwrap();
    fs::remove_file(r.home.join("Season 1/episode 3 - Три.mkv")).unwrap();
    r.rt.block_on(r.services.set_files(&r.hash, vec![0, 1, 2])).unwrap();
    let mut w = window(cx, &r);
    let before = disk(&r.home);
    ask(&mut w, &r.hash);
    go(&mut w);
    assert!(disk(&r.home).iter().any(|n| n.ends_with("S01E02 - Два 🌊.mkv.!qB")));
    undo(&mut w);
    assert_eq!(disk(&r.home), before);
}

/// Two renames one after another: "Undo" of the second leaves the first.
#[gpui_kit::test]
fn undo_of_the_second_rename_leaves_the_first(cx: &mut TestAppContext) {
    let r = real("twice", "Lamp", SEASON);
    let mut w = window(cx, &r);
    ask(&mut w, &r.hash);
    go(&mut w);
    let first = disk(&r.home);
    ask(&mut w, &r.hash);
    w.click_on("rf-short");
    w.frames(2);
    go(&mut w);
    assert_ne!(disk(&r.home), first);
    undo(&mut w);
    assert_eq!(disk(&r.home), first);
}

/// A strange file has an old name by now: nothing is written over, and the note says what stands there.
#[gpui_kit::test]
fn undo_with_something_in_its_way(cx: &mut TestAppContext) {
    let r = real("way", "Lamp", SEASON);
    let mut w = window(cx, &r);
    ask(&mut w, &r.hash);
    go(&mut w);
    fs::write(r.home.join(SEASON[3]), b"mine").unwrap();
    let before = disk(&r.home);
    press_undo(&mut w);
    w.wait(|m| m.toaster.toasts.iter().any(|t| t.text.contains("already exists")));
    assert_eq!(disk(&r.home), before);
    assert_eq!(fs::read(r.home.join(SEASON[3])).unwrap(), b"mine");
}

/// A whole path beyond 260 characters, each name of it allowed.
#[gpui_kit::test]
fn a_path_may_be_longer_than_260_characters(cx: &mut TestAppContext) {
    // Linux has room for 255 bytes in a name, and these letters take two.
    let title = "очень длинное название серии ".repeat(if cfg!(target_os = "linux") { 4 } else { 5 });
    let folder = "f".repeat(60);
    let files: Vec<String> =
        (1..=2).map(|n| format!("Season 1/{folder}/episode {n} - {}.mkv", title.trim())).collect();
    let r = real("long", "Lamp", &files.iter().map(String::as_str).collect::<Vec<_>>());
    let mut w = window(cx, &r);
    let before = disk(&r.home);
    ask(&mut w, &r.hash);
    go(&mut w);
    let now = disk(&r.home);
    assert!(now.iter().all(|n| n.contains("Lamp - S01E0")), "{now:#?}");
    undo(&mut w);
    assert_eq!(disk(&r.home), before);
}

/// A file another program holds stops the rename: the window stays and says which file and why, and nothing has changed.
#[cfg(windows)]
#[gpui_kit::test]
fn a_held_file_is_named_in_the_window(cx: &mut TestAppContext) {
    use std::os::windows::fs::OpenOptionsExt as _;
    let r = real("held", "Lamp", SEASON);
    let mut w = window(cx, &r);
    let before = disk(&r.home);
    ask(&mut w, &r.hash);
    // As a player opens it: others may read and write it, not take its name away.
    let held = fs::OpenOptions::new().read(true).share_mode(3).open(r.home.join(SEASON[3])).unwrap();
    w.click_on("rf-go");
    w.tick_until("the refusal", |w| w.drawn("rf-refused"));
    assert!(w.read(|m| m.dialogs.rename_files.is_some()));
    assert_eq!((disk(&r.home), listed(&mut w, &r.hash)), (before.clone(), before));
    drop(held);
    go(&mut w);
    assert!(disk(&r.home).iter().all(|n| n.contains("Lamp - S01E0")));
}

/// What the engine says when it refuses begins with the file and has no folder in it. That a whole file is gone only an
/// engine with an open session knows (`engine::rename_tests`): this one is offline.
#[cfg(windows)]
#[gpui_kit::test]
fn every_refusal_is_short(cx: &mut TestAppContext) {
    use std::os::windows::fs::OpenOptionsExt as _;
    let r = real("refused", "Lamp", SEASON);
    let mut w = window(cx, &r);
    let files = w.read(|m| m.backend()).files();
    let third = r.home.join(SEASON[3]);
    let refused = |third: &str, says: &str| {
        let before = disk(&r.home);
        let names = [(0u32, "Lamp - S01E01.mkv".to_owned()), (3u32, third.to_owned())].into();
        let done = block_on(files.rename_files(&r.hash, names));
        let e = done.expect_err(says);
        let said = crate::views::dialogs::rename_files::refusal::short(&format!("{e:#}"));
        assert!(said.contains(says) && !said.contains("Season 1"), "{said:?} of {e:#}");
        assert_eq!(disk(&r.home), before, "{said}");
    };
    let held = fs::OpenOptions::new().read(true).share_mode(3).open(&third).unwrap();
    refused("Lamp - S01E03.mkv", "“episode 3 - Три.mkv”: the file is in use");
    drop(held);
    refused("CON.mkv", "“episode 3 - Три.mkv”: ");
    refused("x.", "a name cannot end with a dot");
    refused(&format!("{}.mkv", "я".repeat(300)), "the name is too long");
    refused("Lamp - S01E01.mkv", "The torrent already has “Lamp - S01E01.mkv”");
    fs::write(r.home.join("Season 1/mine.mkv"), b"mine").unwrap();
    refused("mine.mkv", "“mine.mkv” already exists");
}

/// With nothing a rule could name (a program, an image of a disc) the window does not say the names are right already.
#[gpui_kit::test]
fn a_torrent_without_episodes_is_told_so(cx: &mut TestAppContext) {
    let r = real("iso", "Editor 5.2", &["setup.exe", "readme.txt"]);
    let mut w = window(cx, &r);
    let hash = r.hash.clone();
    w.update_model(|m, cx| m.ask_rename_files(hash, Vec::new(), cx));
    w.tick_until("the names are read", |w| w.drawn("rf-rest"));
    assert!(!w.here("rf-questions") || w.here("rf-example"), "\"Everything is clear\" over a torrent nothing was read of");
    // The name of the one that matters can be corrected at once, and it alone gets it.
    let setup = listed(&mut w, &r.hash).iter().position(|n| n == "setup.exe").is_some();
    assert!(setup && w.here("rf-example") && w.here("rf-own-rule"));
}

/// The switch of the expression turned on and off again asked for no rule of a series.
#[gpui_kit::test]
fn the_switch_on_and_off_names_nothing(cx: &mut TestAppContext) {
    let r = real("switch", "Editor", &["setup.exe", "01 - readme.txt", "02 - notes.txt"]);
    let mut w = window(cx, &r);
    let before = disk(&r.home);
    ask(&mut w, &r.hash);
    for press in ["rf-by-hand", "rf-expression", "rf-expression", "rf-go"] {
        w.click_on(press);
        w.frames(2);
    }
    assert!(w.read(|m| m.dialogs.rename_files.is_some()), "there is nothing to rename");
    assert_eq!(disk(&r.home), before);
}

/// The example of a program is its largest file, not the note beside it.
#[gpui_kit::test]
fn the_example_is_the_largest_file(cx: &mut TestAppContext) {
    // `real` makes each file larger than the one before.
    let r = real("largest", "Editor", &["readme.txt", "setup.exe"]);
    let mut w = window(cx, &r);
    ask(&mut w, &r.hash);
    w.click_on("rf-example");
    let b = w.box_in_focus().unwrap();
    assert_eq!(b.value(&mut w.cx), "setup");
}

/// A torrent's own name may begin with a space.
#[gpui_kit::test]
fn undo_gives_a_name_with_a_space_before_it_back(cx: &mut TestAppContext) {
    let r = real("space", "Lamp", &[" episode 1.mkv", "episode 2.mkv"]);
    let mut w = window(cx, &r);
    let before = disk(&r.home);
    ask(&mut w, &r.hash);
    go(&mut w);
    undo(&mut w);
    assert_eq!(disk(&r.home), before);
}
