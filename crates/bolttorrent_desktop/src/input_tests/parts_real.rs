//! Issue #180: where the parts of unchosen files go is chosen in Settings, over the real engine and real files.

use std::{
    fs,
    sync::Arc,
    time::{Duration, Instant},
};

use bolttorrent_core::{self as core, PartsIn, engine::AddRequest};
use futures::executor::block_on;
use gpui_kit::{TestAppContext, px};

use super::{
    Win,
    rename_real::{Real, disk, real_by, window},
};
use crate::model::SettingsSection;

const HIDDEN: &str = ".bolttorrent-parts";

/// With a session for the downloads, which goes no further than this computer.
fn on_loopback(config: core::Config, rt: tokio::runtime::Handle) -> core::Engine {
    let adapter = match std::env::consts::OS {
        "windows" => "Loopback Pseudo-Interface 1",
        "macos" => "lo0",
        _ => "lo",
    };
    let adapter = adapter.to_owned();
    let mut store = core::store::Store::load(config.data_dir().join("seeds.json")).unwrap();
    let s = &mut store.settings;
    (s.intake_dht, s.intake_lsd, s.intake_upnp, s.intake_adapter) = (false, false, false, Some(adapter.clone()));
    // By that ending b is known for an unfinished file, also where a file has no holes.
    s.incomplete_ext = true;
    store.save().unwrap();
    drop(store);
    let config = core::Config { interface: adapter.clone(), listen_port: 0, ..config };
    let engine = core::Engine::start(config, Arc::new(core::SystemProbe::new(adapter)), rt).unwrap();
    for _ in 0..400 {
        if matches!(engine.snapshot().intake_link, core::IntakeLink::Up { .. }) {
            return engine;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("no session: {:?}", engine.snapshot().intake_link);
}

/// A download from before the hidden folders: b is not chosen, and its ends, in the pieces of a and c, lie among the files.
fn an_old_download(name: &str) -> Real {
    let mut r = real_by(name, "Pack", &[("a.bin", 20_000), ("b.bin", 60_000), ("c.bin", 20_000)], on_loopback);
    let hash = r.hash.clone();
    r.hash = r.rt.block_on(async {
        r.services.remove(&hash, false).await.unwrap();
        let mut b = fs::read(r.home.join("b.bin")).unwrap();
        b[2 * 16384 - 20_000..4 * 16384 - 20_000].fill(0);
        fs::remove_file(r.home.join("b.bin")).unwrap();
        fs::write(r.home.join("b.bin.!qB"), b).unwrap();
        r.services.set_parts_in(Some(PartsIn::Among)).await.unwrap();
        let add = AddRequest {
            source: core::Source::File(r.root.join("made.torrent")),
            kind: core::Kind::Intake,
            folder: r.root.join("dl"),
            only_files: Some(vec![0, 2]),
            start_paused: false,
            ratio_limit: None,
            opts: Default::default(),
        };
        let hash = r.services.add(add).await.unwrap();
        r.services.set_parts_in(None).await.unwrap();
        hash
    });
    r
}

fn chosen(w: &mut Win) -> Option<PartsIn> {
    block_on(w.read(|m| m.backend()).snapshot()).unwrap().settings.parts_in
}

fn press(w: &mut Win, item: &'static str, place: PartsIn) {
    // Not from the list of what was changed, which stays open.
    w.update_model(|m, cx| m.open_settings(false, None, cx));
    w.frames(2);
    w.section(SettingsSection::Downloads);
    click_until(w, item, |w| chosen(w) == Some(place.clone()));
}

/// The note of the awards for what the list has already comes in its own time, and may lie over the row.
fn click_until(w: &mut Win, item: &'static str, done: impl Fn(&mut Win) -> bool) {
    let mut n = 0;
    w.tick_until(item, |w| {
        if n % 100 == 0 && !done(w) {
            w.update_model(|m, cx| {
                m.toaster.toasts.clear();
                cx.notify();
            });
            w.frames(3);
            w.scroll_to(item);
            w.click_at(item);
        }
        n += 1;
        done(w)
    });
}

/// "Among the torrent's files" and then Undo, or the mark that puts the row back: nobody has chosen anything then, and the
/// downloads that were in the list stay as they are. A press on "Beside the download" is a choice, and brings them in line.
#[gpui_kit::test]
fn what_is_taken_back_moves_nothing(cx: &mut TestAppContext) {
    let r = an_old_download("parts-undo");
    let before = disk(&r.root.join("dl"));
    assert_eq!(before, ["Pack/a.bin", "Pack/b.bin.!qB", "Pack/c.bin"]);
    let mut w = window(cx, &r);
    assert_eq!(chosen(&mut w), None);
    // As high as the card of the settings: what is below it on a higher window is scrolled out of sight.
    w.cx.simulate_resize(gpui_kit::size(px(1200.), px(800.)));
    for with_undo in [true, false] {
        press(&mut w, "set-parts-place-2", PartsIn::Among);
        if with_undo {
            w.undo_until("Undo brings back that nobody chose", |w| chosen(w).is_none());
        } else {
            w.click_at("set-nav-changed");
            click_until(&mut w, "set-parts-folder-reset", |w| chosen(w).is_none());
        }
        // The engine looks every 5 seconds.
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(7) {
            assert_eq!(disk(&r.root.join("dl")), before, "with Undo: {with_undo}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    press(&mut w, "set-parts-place-2", PartsIn::Among);
    press(&mut w, "set-parts-place-0", PartsIn::Beside);
    let part = format!("{HIDDEN}/{}/1.part", r.hash);
    w.tick_until("the parts are beside it", |_| disk(&r.root.join("dl")) == [part.as_str(), "Pack/a.bin", "Pack/c.bin"]);
}
