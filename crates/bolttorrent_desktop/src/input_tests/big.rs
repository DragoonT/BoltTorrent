//! Round 21: big lists (the files of one torrent, peers, articles, search results) draw only the
//! rows in sight. `cargo test big::numbers -- --ignored --nocapture` prints what a frame costs.

use std::{sync::Arc, time::Instant};

use gpui_kit::TestAppContext;

use super::{Win, open_on};
use crate::{
    api::{
        Kind,
        demo::{DemoBackend, DemoOptions},
    },
    model::{DetailsTab, StartOptions},
    prefs::{Look, Prefs},
};

fn demo() -> Arc<DemoBackend> {
    Arc::new(DemoBackend::without_clock(DemoOptions::default()))
}

/// Milliseconds one frame takes, over ten drawn anew.
fn frame_ms(w: &mut Win) -> f64 {
    w.frames(3);
    let t = Instant::now();
    w.frames(10);
    t.elapsed().as_secs_f64() * 100.
}

/// The first download with its details open on `tab`.
fn details(w: &mut Win, hash: &str, tab: DetailsTab) {
    let h = hash.to_owned();
    w.update_model(|m, cx| {
        m.set_mode(Kind::Intake, cx);
        m.open_details(Some(h), Some(tab), cx);
    });
    w.frames(2);
}

#[gpui_kit::test]
#[ignore = "a measurement, not a check"]
fn numbers(cx: &mut TestAppContext) {
    for n in [100, 20_000] {
        let b = demo();
        let hash = b.big_torrent(n, 0);
        let mut w = open_on(cx, Look::Tablo, b, Prefs::default(), StartOptions::default());
        details(&mut w, &hash, DetailsTab::Overview);
        let base = frame_ms(&mut w);
        details(&mut w, &hash, DetailsTab::Files);
        let ms = frame_ms(&mut w);
        println!("files {n}: {ms:.1} ms a frame (Overview: {base:.1} ms)");
    }
    for n in [30, 3_000] {
        let b = demo();
        let hash = b.big_torrent(3, n);
        let mut w = open_on(cx, Look::Tablo, b, Prefs::default(), StartOptions::default());
        details(&mut w, &hash, DetailsTab::Peers);
        println!("peers {n}: {:.1} ms a frame", frame_ms(&mut w));
    }
    for n in [50, 5_000] {
        let b = demo();
        b.big_feed(n);
        let mut w = open_on(cx, Look::Tablo, b, Prefs::default(), StartOptions::default());
        w.update_model(|m, cx| m.open_rss(true, cx));
        w.frames(3);
        println!("articles {n}: {:.1} ms a frame", frame_ms(&mut w));
    }
}
