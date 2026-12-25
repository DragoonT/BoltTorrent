//! What happened to a torrent lately, for the rows: whether anybody took it today and this week, and
//! when it was taken last. The hours of the day come with every torrent and the week's sums with the
//! statistics; only two things are asked of the engine for the rows, and rarely: when each torrent
//! gave last (one answer for all of them, every half hour) and what the downloads in sight received
//! by the minute.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use gpui_kit::Context;

use crate::{
    api::{Kind, LastUploads, StateName, Torrent},
    i18n::{L, Lf},
};

use super::ListView;

/// The answer about everybody is good for so long.
const LAST_FOR: Duration = Duration::from_secs(30 * 60);
/// A download's minutes are asked for again after so long.
const MINUTES_FOR: Duration = Duration::from_secs(30);
/// No more downloads than this are asked about: the rows of one screen.
const MOST: usize = 24;

#[derive(Default)]
pub(super) struct Lately {
    last: LastUploads,
    asked: Option<Instant>,
    /// What came in each of the last 30 minutes, by torrent, and when it was asked for.
    minutes: HashMap<String, (Instant, Vec<u64>)>,
}

impl Lately {
    /// When somebody took it last, as far as it is known.
    pub fn last(&self, t: &Torrent, now: u64) -> Option<Last> {
        Last::of(t, self.last.at_unix.get(&t.info_hash).copied(), now)
    }

    pub fn minutes(&self, t: &Torrent) -> Option<&[u64]> {
        let m = &self.minutes.get(&t.info_hash)?.1;
        m.iter().any(|v| *v > 0).then_some(&m[..])
    }
}

/// When a torrent was taken last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Last {
    /// In the hour that runs.
    Hour,
    /// So many hours ago, up to a day.
    Hours(u64),
    /// So many days ago.
    Days(u64),
}

impl Last {
    /// By the hours of the last day, else by the day the engine remembers.
    pub fn of(t: &Torrent, at: Option<u64>, now: u64) -> Option<Last> {
        if t.uploaded_bytes == 0 {
            return None;
        }
        if let Some(back) = t.up_hours.iter().rev().position(|v| *v > 0) {
            return Some(if back == 0 { Last::Hour } else { Last::Hours(back as u64) });
        }
        let ago = now.saturating_sub(at?);
        // The hours above say that it was not in the last day.
        Some(Last::Days((ago / 86_400).max(1)))
    }

    /// In the room of a speed: "taken 3 h ago".
    pub fn words(self) -> String {
        match self {
            Last::Hour => L("taken this hour", "качали в этот час").to_owned(),
            Last::Hours(n) => Lf!("taken {n} h ago", "качали {n} ч назад"),
            Last::Days(n) => Lf!("taken {n} d ago", "качали {n} дн. назад"),
        }
    }
}

impl ListView {
    /// Asks what the rows in sight want to know and nobody has told yet. A frame that has it all
    /// asks for nothing, and no clock runs for it: the list is drawn anew by the engine's news.
    pub(super) fn ask_lately(&mut self, rows: &[&Torrent], cx: &mut Context<Self>) {
        let now = Instant::now();
        let old = |at: Instant, dur| now.duration_since(at) >= dur;
        if self.lately.asked.is_none_or(|at| old(at, LAST_FOR)) {
            self.lately.asked = Some(now);
            let call = self.model.read(cx).backend().last_uploads();
            cx.spawn(async move |this, cx| {
                if let Ok(last) = call.await {
                    let _ = this.update(cx, |v, cx| {
                        v.lately.last = last;
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        let running = |t: &&&Torrent| {
            t.kind == Kind::Intake && t.state == StateName::Downloading && t.direct.is_none()
        };
        for t in rows.iter().filter(running).take(MOST) {
            if self.lately.minutes.get(&t.info_hash).is_some_and(|m| !old(m.0, MINUTES_FOR)) {
                continue;
            }
            // What is there stays until the answer comes.
            let was = self.lately.minutes.remove(&t.info_hash).map_or_else(Vec::new, |m| m.1);
            self.lately.minutes.insert(t.info_hash.clone(), (now, was));
            let hash = t.info_hash.clone();
            let call = self.model.read(cx).backend().received(&hash);
            cx.spawn(async move |this, cx| {
                if let Ok(got) = call.await {
                    let _ = this.update(cx, |v, cx| {
                        v.lately.minutes.insert(hash, (Instant::now(), got.minutes));
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        if self.lately.minutes.len() > 4 * MOST {
            self.lately.minutes.retain(|_, m| !old(m.0, 4 * MINUTES_FOR));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::list::sort::tests::torrent;

    #[test]
    fn the_last_time_comes_from_the_hours_then_from_the_days() {
        let now = 100 * 86_400;
        let mut t = torrent("t", Kind::Air, StateName::Seeding);
        t.uploaded_bytes = 5;
        t.up_hours = vec![0; 24];
        assert_eq!(Last::of(&t, None, now), None, "nobody knows");
        assert_eq!(Last::of(&t, Some(now - 3 * 86_400 - 50), now), Some(Last::Days(3)));
        // The day it remembers is a quarter of one wide: never «0 d ago».
        assert_eq!(Last::of(&t, Some(now - 7200), now), Some(Last::Days(1)));
        t.up_hours[20] = 9;
        assert_eq!(Last::of(&t, Some(now - 3 * 86_400), now), Some(Last::Hours(3)));
        t.up_hours[23] = 1;
        assert_eq!(Last::of(&t, None, now), Some(Last::Hour));
        t.uploaded_bytes = 0;
        assert_eq!(Last::of(&t, None, now), None, "nothing went out of it yet");
    }
}
