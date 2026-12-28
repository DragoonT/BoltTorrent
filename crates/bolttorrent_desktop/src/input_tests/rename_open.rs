//! Issue #170: "Rename files" from the window over an engine whose session is open, as the third review tried it. Two engines
//! seed and download on the loopback alone.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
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

/// The loopback by its name on each system.
const LOOP: &str = if cfg!(windows) {
    "Loopback Pseudo-Interface 1"
} else if cfg!(target_os = "macos") {
    "lo0"
} else {
    "lo"
};

/// The files with their lengths, long enough to be renamed while they are downloaded.
const FILES: &[(&str, usize)] = &[
    ("Season 1/episode 1 - One.mkv", 3_000_000),
    ("Season 1/episode 1 - One.ru.srt", 9_000),
    ("Season 1/episode 2 - Two.mkv", 3_100_000),
    ("Season 1/episode 3 - Три.mkv", 2_900_000),
    ("Season 1/episode 4 - Four.mkv", 3_300_000),
];

fn noise(seed: u64, len: usize) -> Vec<u8> {
    let mut x = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let next = |_| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 24) as u8
    };
    (0..len).map(next).collect()
}

/// The engines of a test, and the torrent they share.
struct Net {
    root: PathBuf,
    rt: &'static tokio::runtime::Runtime,
    torrent: PathBuf,
    sides: Vec<Services>,
}

impl Drop for Net {
    fn drop(&mut self) {
        for s in &self.sides {
            self.rt.block_on(s.shutdown());
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Net {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("bolt-open-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().unwrap();
        let rt: &'static _ = Box::leak(Box::new(rt));
        put(&root.join("source/Lamp"));
        let mut net = Self { torrent: root.join("made.torrent"), root, rt, sides: vec![] };
        let s = net.engine("source-state");
        let (path, output) = (net.root.join("source/Lamp"), net.torrent.clone());
        let torrent = core::CreateRequest {
            path,
            name: None,
            trackers: vec![],
            private: false,
            piece_length: Some(65536),
            comment: None,
            output,
            seed: None,
            format: Default::default(),
            tracker_tiers: vec![],
            web_seeds: vec![],
            source: None,
            ignore_dotfiles: false,
            align_files_from: None,
        };
        rt.block_on(s.create_torrent(torrent)).unwrap();
        net
    }

    fn engine(&mut self, state: &str) -> Services {
        let data = self.root.join(state);
        fs::create_dir_all(&data).unwrap();
        let config = core::Config {
            interface: LOOP.into(),
            data_dir: Some(data.clone()),
            check_interval_ms: 100,
            ..core::Config::default()
        };
        if !data.join("seeds.json").exists() {
            let mut store = core::store::Store::load(data.join("seeds.json")).unwrap();
            let s = &mut store.settings;
            (s.intake_dht, s.intake_lsd, s.intake_upnp, s.intake_adapter) = (false, false, false, Some(LOOP.into()));
            s.incomplete_ext = state == "state-ext";
            store.save().unwrap();
        }
        let _in = self.rt.enter();
        let probe = Arc::new(core::SystemProbe::new(LOOP));
        let engine = Arc::new(core::Engine::start(config, probe, self.rt.handle().clone()).unwrap());
        let s = Services::new(engine, self.rt.handle().clone(), &data.join("config.toml"), Logging::install("warn"), RunMode::Check);
        self.sides.push(s.clone());
        until("the network", || matches!(s.snapshot().intake_link, core::IntakeLink::Up { .. }));
        s
    }

    fn stop(&mut self, s: &Services) {
        self.rt.block_on(s.shutdown());
        self.sides.clear();
    }

    fn add(&self, s: &Services, folder: &str) -> String {
        let add = AddRequest {
            source: core::Source::File(self.torrent.clone()),
            kind: core::Kind::Intake,
            folder: self.root.join(folder),
            only_files: None,
            start_paused: false,
            ratio_limit: None,
            opts: Default::default(),
        };
        self.rt.block_on(s.add(add)).unwrap()
    }

    fn join(&self, s: &Services, to: &Services, hash: &str) {
        let core::IntakeLink::Up { listen_port: Some(port) } = to.snapshot().intake_link else {
            panic!("no port")
        };
        let peer = vec![format!("127.0.0.1:{port}")];
        until("a peer is taken", || self.rt.block_on(s.add_peers(hash, peer.clone())).is_ok());
    }
}

fn put(home: &Path) {
    for (i, (f, len)) in FILES.iter().enumerate() {
        let at = home.join(f);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, noise(i as u64 + 1, *len)).unwrap();
    }
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    while !done() {
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn row(s: &Services) -> core::TorrentRow {
    s.snapshot().torrents[0].clone()
}

fn seeds(s: &Services) -> bool {
    row(s).finished && row(s).state == core::SeedState::Seeding
}

fn window(cx: &mut TestAppContext, net: &Net, s: &Services) -> Win {
    let (tx, _rx) = async_channel::unbounded();
    let backend = LiveBackend::new(s.clone(), net.rt.handle().clone(), tx);
    let mut w = open_on(cx, Look::Tablo, backend, Prefs::default(), StartOptions::default());
    w.cx.simulate_resize(gpui_kit::size(px(1200.), px(1500.)));
    w.cx.update(|window, _| window.activate_window());
    w.frames(2);
    w
}

fn rename(w: &mut Win, hash: &str, short: bool) {
    let hash = hash.to_owned();
    w.update_model(|m, cx| m.ask_rename_files(hash, Vec::new(), cx));
    w.tick_until("the names are read", |w| w.drawn("rf-example"));
    if short {
        w.click_on("rf-short");
        w.frames(2);
    }
    w.click_on("rf-go");
    w.wait(|m| m.dialogs.rename_files.is_none());
}

fn toast(w: &mut Win, text: &'static str) {
    w.wait(move |m| m.toaster.toasts.iter().any(|t| t.text.contains(text)));
}

fn undo(w: &mut Win) {
    let run = w.read(|m| m.toaster.toasts.iter().rev().find_map(|t| t.action.as_ref()).unwrap().run.clone());
    w.update_model(|m, cx| run(m, cx));
    toast(w, "The former names are back");
}

fn listed(s: &Services, hash: &str) -> Vec<String> {
    s.files(hash).unwrap().iter().map(|f| f.path.join("/")).collect()
}

/// The files on the disk, each without the ending of unfinished ones and whether it has that.
fn disk(home: &Path) -> Vec<(String, bool)> {
    fn walk(at: &Path, home: &Path, out: &mut Vec<(String, bool)>) {
        for e in fs::read_dir(at).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, home, out);
                continue;
            }
            let n = p.strip_prefix(home).unwrap().to_string_lossy().replace('\\', "/");
            out.push(match n.strip_suffix(".!qB") {
                Some(n) => (n.to_owned(), true),
                None => (n, false),
            });
        }
    }
    let mut out = vec![];
    walk(home, home, &mut out);
    out.sort();
    out
}

/// Every file on the disk is one of the list.
fn agree(s: &Services, hash: &str, home: &Path) {
    let names = listed(s, hash);
    let strange: Vec<_> = disk(home).into_iter().filter(|(n, _)| !names.contains(n)).collect();
    assert!(strange.is_empty(), "on the disk and not in the list: {strange:?}, list {names:?}");
}

/// All files are there under the names of the list, byte for byte.
fn whole(s: &Services, hash: &str, home: &Path) {
    until("all endings are off", || disk(home).iter().all(|(_, part)| !part) && disk(home).len() == FILES.len());
    for (i, (name, (_, len))) in listed(s, hash).iter().zip(FILES).enumerate() {
        assert!(fs::read(home.join(name)).unwrap() == noise(i as u64 + 1, *len), "{name} is damaged");
    }
    agree(s, hash, home);
}

/// A torrent somebody downloads from is renamed twice, taken back, started again and given its own names.
#[gpui_kit::test]
fn a_seeding_torrent(cx: &mut TestAppContext) {
    let mut net = Net::new("seeding");
    let mut s = net.engine("state");
    let home = net.root.join("dl/Lamp");
    put(&home);
    let hash = net.add(&s, "dl");
    until("it seeds", || seeds(&s));
    let own = listed(&s, &hash);
    let peer = net.engine("peer-state");
    net.add(&peer, "peer");
    net.rt.block_on(s.set_limits(Some(2000), None)).unwrap();
    net.join(&peer, &s, &hash);
    until("somebody downloads from it", || row(&peer).progress_bytes > 1_000_000);

    let mut w = window(cx, &net, &s);
    rename(&mut w, &hash, false);
    let long = listed(&s, &hash);
    assert!(long.iter().all(|n| n.contains("Lamp - S01E0")));
    assert!(seeds(&s) && !row(&peer).finished);
    whole(&s, &hash, &home);
    rename(&mut w, &hash, true);
    let short = listed(&s, &hash);
    whole(&s, &hash, &home);
    undo(&mut w);
    assert_eq!(listed(&s, &hash), long);
    whole(&s, &hash, &home);
    assert!(seeds(&s));
    net.rt.block_on(s.set_limits(None, None)).unwrap();
    until("the peer has it all from the renamed files", || row(&peer).finished);
    whole(&peer, &hash, &net.root.join("peer/Lamp"));

    drop(w);
    net.stop(&s);
    s = net.engine("state");
    until("it seeds after the restart", || seeds(&s));
    assert_eq!(listed(&s, &hash), long);
    whole(&s, &hash, &home);
    assert_ne!(long, short);
    let mut w = window(cx, &net, &s);
    let h = hash.clone();
    w.update_model(|m, cx| m.put_names_back(h, cx));
    toast(&mut w, "The torrent's own names are back");
    assert_eq!(listed(&s, &hash), own);
    whole(&s, &hash, &home);
    assert!(seeds(&s) && !s.has_new_names(&hash));
}

#[gpui_kit::test]
fn a_torrent_that_is_being_downloaded(cx: &mut TestAppContext) {
    loading(cx, "state");
}

/// With the ending of unfinished files, and one left out while the names change.
#[gpui_kit::test]
fn with_the_ending_of_unfinished_files(cx: &mut TestAppContext) {
    loading(cx, "state-ext");
}

fn loading(cx: &mut TestAppContext, state: &str) {
    let mut net = Net::new(state);
    let source = net.sides[0].clone();
    net.add(&source, "source");
    until("the source seeds", || seeds(&source));
    let mut s = net.engine(state);
    net.rt.block_on(s.set_limits(None, Some(1200))).unwrap();
    let home = net.root.join("dl/Lamp");
    let hash = net.add(&s, "dl");
    net.join(&s, &source, &hash);
    until("it has begun", || row(&s).progress_bytes > 1_000_000);
    let own = listed(&s, &hash);
    let ext = state == "state-ext";
    if ext {
        net.rt.block_on(s.set_files(&hash, vec![0, 1, 2, 3])).unwrap();
    }
    let mut w = window(cx, &net, &s);
    rename(&mut w, &hash, false);
    let long = listed(&s, &hash);
    assert!(!row(&s).finished);
    assert_eq!(disk(&home).iter().any(|(_, part)| *part), ext);
    agree(&s, &hash, &home);
    undo(&mut w);
    assert_eq!(listed(&s, &hash), own);
    agree(&s, &hash, &home);
    rename(&mut w, &hash, false);
    let had = row(&s).progress_bytes;
    until("it goes on", || row(&s).progress_bytes > had + 1_000_000);
    if ext {
        net.rt.block_on(s.set_files(&hash, vec![0, 1, 2, 3, 4])).unwrap();
    }
    assert!(!row(&s).finished);
    drop(w);

    net.rt.block_on(s.shutdown());
    net.sides.pop();
    agree(&s, &hash, &home);
    s = net.engine(state);
    assert_eq!(listed(&s, &hash), long);
    until("it is live again", || row(&s).state == core::SeedState::Downloading);
    assert!(row(&s).progress_bytes + 500_000 > had, "what was there is not read as lost: {} of {had}", row(&s).progress_bytes);
    net.join(&s, &source, &hash);
    // The names change all the time while pieces are written.
    let files = window(cx, &net, &s).read(|m| m.backend()).files();
    let mut n = 0;
    while !row(&s).finished && n < 200 {
        let to = if n % 2 == 0 { &own } else { &long };
        let names = to.iter().enumerate().map(|(i, p)| (i as u32, p.rsplit('/').next().unwrap().to_owned())).collect();
        block_on(files.rename_files(&hash, names)).unwrap();
        agree(&s, &hash, &home);
        n += 1;
        std::thread::sleep(Duration::from_millis(40));
    }
    until("it is finished", || row(&s).finished);
    whole(&s, &hash, &home);
}
