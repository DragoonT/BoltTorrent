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
    api::{Backend, live::LiveBackend},
    model::StartOptions,
    prefs::{Look, Prefs},
};

/// A torrent of real files in a folder of the test's own, all there.
struct Real {
    root: PathBuf,
    home: PathBuf,
    services: Services,
    hash: String,
    rt: &'static tokio::runtime::Runtime,
}

impl Drop for Real {
    fn drop(&mut self) {
        self.rt.block_on(self.services.shutdown());
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn real(name: &str, torrent: &str, files: &[&str]) -> Real {
    let root = std::env::temp_dir().join(format!("bolt-rename-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let home = root.join("dl").join(torrent);
    for (i, f) in files.iter().enumerate() {
        let at = home.join(f);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, vec![i as u8 + 1; 20_000 + i * 700]).unwrap();
    }
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(3).enable_all().build().unwrap();
    let rt: &'static _ = Box::leak(Box::new(rt));
    let data = root.join("state");
    fs::create_dir_all(&data).unwrap();
    let config = core::Config { data_dir: Some(data.clone()), ..core::Config::default() };
    let probe = Arc::new(core::SystemProbe::new(config.interface.clone()));
    let engine = Arc::new(core::Engine::start_offline(config, probe, rt.handle().clone()).unwrap());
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

fn window(cx: &mut TestAppContext, r: &Real) -> Win {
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

fn disk(home: &Path) -> Vec<String> {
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
    let title = "очень длинное название серии ".repeat(5);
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

