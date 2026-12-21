//! Issue #36: the tracker column in Classic and in Tablo's table, sorted with the broken first.

use super::*;
use crate::{layout::Column, model::ViewMode};

/// Both tables show the tracker column, Classic's sorted by it.
fn with_the_column() -> Prefs {
    let mut prefs = Prefs::default();
    prefs.layout.classic.hidden.retain(|c| *c != Column::TrackerStatus);
    // Beside the state, in sight without scrolling the table sideways.
    let cols = &mut prefs.layout.classic.columns;
    cols.retain(|c| *c != Column::TrackerStatus);
    let at = cols.iter().position(|c| *c == Column::Status).unwrap() + 1;
    cols.insert(at, Column::TrackerStatus);
    prefs.layout.classic.sort = (Column::TrackerStatus, false);
    prefs.layout.tablo.table.hidden.retain(|c| *c != Column::TrackerStatus);
    prefs.layout.tablo.view = ViewMode::Table;
    prefs
}

fn cell(hash: &str) -> &'static str {
    Box::leak(format!("tracker-status-{hash}").into_boxed_str())
}

/// The torrent none of whose trackers answers (`--scenario trackers`).
fn broken(w: &mut Win) -> String {
    w.read(|m| {
        let s = m.snap.as_ref().unwrap();
        s.torrents
            .iter()
            .find(|t| t.trackers.iter().any(|x| x.host == "plab.example"))
            .map(|t| t.info_hash.clone())
            .unwrap()
    })
}

#[gpui_kit::test]
fn the_tracker_column_shows_in_both_looks(cx: &mut TestAppContext) {
    for look in [Look::Classic, Look::Tablo] {
        let mut w = open_with(cx, look, Scenario::Trackers, with_the_column(), StartOptions::default());
        let bad = broken(&mut w);
        let summary = w.read(|m| {
            let t = m.torrent(&bad).unwrap();
            crate::present::tracker_status(t).1
        });
        assert!(summary.starts_with("Not working") || summary.starts_with("Не работает"), "{summary}");
        w.frames(2);
        // Classic is sorted by it: the broken one is in sight at the top.
        if look == Look::Classic {
            let sel = cell(&bad);
            w.tick_until("the broken torrent's tracker cell", |w| w.drawn(sel));
        }
        let hashes: Vec<String> =
            w.read(|m| m.snap.as_ref().unwrap().torrents.iter().map(|t| t.info_hash.clone()).collect());
        let shown = hashes.iter().filter(|h| w.drawn(cell(h))).count();
        assert!(shown > 3, "{look:?}: {shown} tracker cells");
    }
}
