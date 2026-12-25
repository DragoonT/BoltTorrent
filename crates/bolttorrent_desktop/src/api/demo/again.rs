//! `--scenario again`: two finished downloads and nothing else, one of them refused by its trackers every
//! few minutes for hours (round 44: how the owner's Downloads look). The log says the same three
//! things over and over.

use super::{ContentHint, EngineEvent, EventKind, GB, Kind, MB, PauseReason, Seed, State, StateName};

const REFUSED: &str = "Trackspacer";

pub(super) fn seeds() -> Vec<Seed> {
    let done = |name, size, state, pause, finished_ago| Seed {
        state: Some(state),
        pause,
        peers: Some(0),
        finished_ago: Some(finished_ago),
        ..Seed::new(name, Kind::Intake, size, ContentHint::App, 1.0)
    };
    vec![
        done("Trackspacer.v2.5.10.Portable.and.Presets-FREEWARE", 17. * MB, StateName::Seeding, None, 4 * 3600),
        done(
            "Filter Bundle — Total v2026.05.21 [Free Edition]",
            0.4 * GB,
            StateName::Done,
            Some(PauseReason::Ratio),
            5 * 86_400,
        ),
    ]
}

/// The journal, newest first: a check and two refusals each time BoltTorrent asked again.
pub(super) fn set(st: &mut State) {
    let Some((hash, name)) = (st.torrents.iter())
        .find(|t| t.t.name.starts_with(REFUSED))
        .map(|t| (t.t.info_hash.clone(), t.t.name.clone()))
    else {
        return;
    };
    st.log.retain(|e| e.info_hash.is_some() && e.kind != EventKind::Upload);
    let says = [
        (EventKind::CheckDone, "File check complete"),
        (EventKind::TrackerError, "retracker.example · error looking up retracker.example"),
        (
            EventKind::TrackerError,
            "bt2.tracker.example · tracker returned failure. Failure reason: Torrent not registered",
        ),
    ];
    for i in 0..18u64 {
        for (k, (kind, text)) in says.iter().enumerate() {
            st.events_rev += 1;
            st.log.push(EngineEvent {
                id: st.events_rev,
                at_unix: st.now - (47 + i * 11) * 60 + k as u64,
                kind: *kind,
                info_hash: Some(hash.clone()),
                name: Some(name.clone()),
                text: (*text).to_owned(),
                scope: Some(Kind::Intake),
                hidden: false,
            });
        }
    }
    // The other one was downloaded and shared to its limit long before.
    let other = (st.torrents.iter()).find(|t| t.t.info_hash != hash).map(|t| (t.t.info_hash.clone(), t.t.name.clone()));
    for (kind, text, ago) in [
        (EventKind::RatioReached, "Ratio limit reached", 3 * 86_400),
        (EventKind::DownloadDone, "Download complete", 5 * 86_400),
    ] {
        st.events_rev += 1;
        st.log.push(EngineEvent {
            id: st.events_rev,
            at_unix: st.now - ago,
            kind,
            info_hash: other.as_ref().map(|o| o.0.clone()),
            name: other.as_ref().map(|o| o.1.clone()),
            text: text.to_owned(),
            scope: Some(Kind::Intake),
            hidden: false,
        });
    }
    st.log.sort_by_key(|e| std::cmp::Reverse((e.at_unix, e.id)));
}
