//! What the column tells, read from the model: words and numbers, nothing drawn. It is read with every
//! snapshot and drawn again only when it says something else.

use super::*;
use crate::{
    format::{clock, day_month_whole, local, weekday_short},
    i18n::Lang,
    miles::{Pace, Place, Rank, about, left_to, mile, pace},
    present::{all_done_in, copies},
    views::{classic::drive_of, dialogs::space, fixes::{self, disk_of}},
};

/// Troubles told at once; the rest are behind «Show all».
const TROUBLES: usize = 2;
/// Things to come told at once.
const COMING: usize = 4;
/// «Готово» names this many of the latest finished downloads.
const LATEST: usize = 3;
/// A guess longer than this says nothing.
const FAR: u64 = 30 * 86_400;

/// Something is wrong, and a press shows what helps.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Trouble {
    pub red: bool,
    pub icon: &'static str,
    pub title: String,
}

/// A torrent something is about to happen to: `then` says what and when.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Next {
    pub hash: String,
    pub name: String,
    pub icon: &'static str,
    pub then: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Finished {
    pub hash: String,
    pub name: String,
    pub folder: String,
    pub content: ContentHint,
    pub size: String,
    pub when: String,
}

/// Where new downloads land.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Room {
    pub folder: String,
    pub disk: String,
    /// "412 GB free", or how much the queue lacks (`short`).
    pub left: String,
    pub short: bool,
    /// How full it is, in hundredths; None where its size is not known.
    pub full: Option<u8>,
}

/// The rules new downloads go by.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rules {
    pub at_once: u32,
    pub ratio: Option<f32>,
    pub disk: Option<Room>,
}

/// What comes when all is downloaded, for a window whose tiles have no room for that choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct After {
    choice: Option<AfterDone>,
    pub aside: String,
}

impl After {
    pub(super) fn choice(&self) -> AfterDone {
        self.choice.unwrap_or(AfterDone::Nothing)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Facts {
    pub mode: Kind,
    /// The words are of this language.
    pub lang: Lang,
    pub troubles: Vec<Trouble>,
    pub all_troubles: usize,
    pub next: Vec<Next>,
    /// "all by 04:25".
    pub all_by: Option<String>,
    pub done: Vec<Finished>,
    pub all_done: Option<String>,
    pub rules: Option<Rules>,
    pub after: After,
    /// Whether the tiles have that choice depends on these.
    tiles: (Vec<crate::layout::Tile>, bool, bool),
    speed: Option<SpeedMode>,
    pub quiet: String,
    pub log: Vec<super::log::Group>,
}

impl Facts {
    pub(super) fn speed(&self) -> SpeedMode {
        self.speed.unwrap_or(SpeedMode::Full)
    }

    pub(super) fn of(m: &AppModel, room: Option<&(String, DiskRoom)>, log: Vec<super::log::Group>, now: u64) -> Facts {
        let mode = m.mode;
        let settings = m.snap.as_deref().map(|s| &s.settings);
        let l = &m.prefs.layout.tablo;
        let mut f = Facts {
            mode,
            lang: crate::i18n::lang(),
            tiles: (l.tiles_of(mode), l.hero, m.hero_compact()),
            speed: settings.map(|s| s.speed_mode),
            quiet: speed(settings.map_or(0, |s| u64::from(s.quiet_up_kib()) * 1024)),
            log,
            ..Facts::default()
        };
        let wrong = fixes::of(m);
        let here: Vec<_> = wrong.iter().filter(|x| m.merged() || x.net == mode).collect();
        f.all_troubles = here.len();
        f.troubles = (here.into_iter().take(TROUBLES))
            .map(|x| Trouble { red: x.red, icon: x.icon, title: x.title.clone() })
            .collect();
        let list = m.torrents_of(mode);
        match mode {
            Kind::Air => f.next = nearest_marks(&list, now),
            Kind::Intake => {
                (f.next, f.all_by) = coming(&list, now);
                (f.done, f.all_done) = finished(&list, now);
                f.after = after(m, &list);
                f.rules = settings.map(|s| Rules {
                    at_once: s.max_active_downloads,
                    ratio: s.default_ratio_limit,
                    disk: m.app.as_ref().map(|a| disk(m, &a.download_dir, room)),
                });
            }
        }
        f
    }
}

/// A moment to come, as a clock says it. The further off the rounder: a guess that changes with every
/// second would not hold still.
fn by_clock(secs: u64, now: u64) -> String {
    let step = match secs {
        0..600 => 60,
        600..7200 => 300,
        _ => 900,
    };
    let at = (now + secs).div_ceil(step) * step;
    let time = clock(at, false);
    let day = local(at).date_naive();
    match (day - local(now).date_naive()).num_days() {
        0 => time,
        1 => Lf!("tomorrow {time}", "завтра в\u{a0}{time}"),
        2..=6 => {
            use chrono::Datelike as _;
            let weekday = weekday_short(day.weekday().num_days_from_sunday() as usize);
            Lf!("{weekday} at {time}", "{weekday} в\u{a0}{time}")
        }
        _ => day_month_whole(day),
    }
}

/// What finishes next and when, what starts after it, and what will have been shared enough; and when
/// everything is here.
fn coming(list: &[&Torrent], now: u64) -> (Vec<Next>, Option<String>) {
    let next = |t: &Torrent, icon, then| Next { hash: t.info_hash.clone(), name: t.name.clone(), icon, then };
    let mut due: Vec<(&Torrent, u64)> = (list.iter())
        .filter(|t| !t.finished && t.state == StateName::Downloading && t.down_bps > 0)
        .filter_map(|t| Some((*t, t.eta_secs.filter(|s| *s < FAR)?)))
        .collect();
    due.sort_by_key(|(t, secs)| (*secs, t.queue_pos));
    let mut line: Vec<&&Torrent> =
        list.iter().filter(|t| !t.finished && t.state == StateName::Queued).collect();
    line.sort_by_key(|t| t.queue_pos.unwrap_or(u32::MAX));
    // One of the line is told even when much is under way.
    let running = COMING - usize::from(!line.is_empty());
    let all = due.len() + line.len();
    let mut out: Vec<Next> = (due.iter().take(running))
        .map(|(t, secs)| next(t, "circle-arrow-down", by_clock(*secs, now)))
        .collect();
    let room = COMING - out.len();
    out.extend(line.iter().take(room).enumerate().map(|(i, t)| {
        let then = if i == 0 { L("starts next", "следующая") } else { L("waits", "ждёт") };
        next(t, "clock", then.to_owned())
    }));
    let mut shared: Vec<(&Torrent, f64, u64)> = (list.iter())
        .filter(|t| t.finished && t.state == StateName::Seeding && t.up_bps > 0)
        .filter_map(|t| {
            let limit = f64::from(t.ratio_limit.filter(|r| *r > 0.)?);
            let left = (limit * t.selected_bytes as f64 - t.uploaded_bytes as f64).max(0.);
            Some((*t, limit, (left / t.up_bps as f64) as u64))
        })
        .filter(|(_, _, secs)| *secs < FAR)
        .collect();
    shared.sort_by_key(|x| x.2);
    let room = COMING - out.len();
    out.extend(shared.into_iter().take(room).map(|(t, limit, secs)| {
        let (goal, time) = (ratio(limit), about(secs));
        next(t, "circle-arrow-up", Lf!("{goal} in {time}", "{goal}, {time}"))
    }));
    // For one download its own line has said it.
    let by = all_done_in(list.iter().copied()).filter(|secs| all > 1 && *secs < FAR);
    (out, by.map(|secs| Lf!("all by {time}", "всё к\u{a0}{time}", time = by_clock(secs, now))))
}

/// Air's next milestones: the soonest first at the pace of the last day, then the nearest of the
/// torrents nobody takes now.
fn nearest_marks(list: &[&Torrent], now: u64) -> Vec<Next> {
    let mut near: Vec<(&Torrent, u32, u64, Option<u64>)> = (list.iter())
        .filter(|t| t.state == StateName::Seeding)
        .filter_map(|t| {
            let goal = Place::of(copies(t)).next?;
            let left = left_to(goal, t.selected_bytes, t.uploaded_bytes);
            match pace(t, goal, left, now) {
                Pace::About(secs) if secs < FAR => Some((*t, goal, left, Some(secs))),
                Pace::About(_) | Pace::Quiet(_) => Some((*t, goal, left, None)),
                _ => None,
            }
        })
        .collect();
    near.sort_by_key(|x| (x.3.is_none(), x.3.unwrap_or(x.2)));
    near.into_iter()
        .take(LATEST)
        .map(|(t, goal, left, secs)| Next {
            hash: t.info_hash.clone(),
            name: t.name.clone(),
            icon: Rank::opened_by(goal).map_or("flag", Rank::icon),
            then: match secs.map(about) {
                Some(time) => Lf!("{goal} in {time}", "{goal}, {time}", goal = mile(goal)),
                None => Lf!("{left} to {goal}", "{left} до\u{a0}{goal}", left = bytes(left), goal = mile(goal)),
            },
        })
        .collect()
}

fn finished(list: &[&Torrent], now: u64) -> (Vec<Finished>, Option<String>) {
    let mut done: Vec<&&Torrent> = list.iter().filter(|t| t.finished).collect();
    let (n, size) = (done.len(), done.iter().map(|t| t.selected_bytes).sum());
    done.sort_by_key(|t| std::cmp::Reverse(t.finished_unix.unwrap_or(0)));
    let latest = (done.into_iter().take(LATEST))
        .map(|t| Finished {
            hash: t.info_hash.clone(),
            name: t.name.clone(),
            folder: t.folder.clone(),
            content: t.content,
            size: bytes(t.selected_bytes),
            when: t.finished_unix.map(|at| ago(at, now)).unwrap_or_default(),
        })
        .collect();
    (latest, (n > 0).then(|| format!("{n} · {}", bytes(size))))
}

fn after(m: &AppModel, list: &[&Torrent]) -> After {
    let waiting = (list.iter())
        .filter(|t| {
            matches!(
                t.state,
                StateName::Downloading | StateName::Queued | StateName::Checking | StateName::Reserving
            )
                || (t.state == StateName::Moving && !t.finished)
        })
        .count();
    let stands = list.iter().filter(|t| t.state == StateName::Paused && !t.finished).count();
    After {
        choice: m.app.as_ref().map(|a| a.after_done),
        aside: if waiting == 0 && stands > 0 {
            Lf!("{stands} paused", "на паузе {stands}")
        } else if waiting > 0 {
            Lf!("{waiting} to go", "ждём ещё {waiting}")
        } else {
            L("all downloaded", "всё скачано").to_owned()
        },
    }
}

/// `room`: what the disk of a folder answered last.
fn disk(m: &AppModel, folder: &str, room: Option<&(String, DiskRoom)>) -> Room {
    let room = room.filter(|(of, _)| of == folder).map(|(_, r)| *r);
    let lacks = room.map_or(0, |r| space::lacking(m, &disk_of(folder), r.free));
    let drive = drive_of(folder);
    let left = match (room, lacks > 0) {
        (None, _) => String::new(),
        (Some(r), false) => Lf!("{n} free", "свободно {n}", n = bytes(r.free)),
        (Some(_), true) => Lf!("{n} short", "не хватает {n}", n = bytes(lacks)),
    };
    Room {
        folder: folder.to_owned(),
        disk: drive,
        left,
        short: lacks > 0,
        full: (room.filter(|r| r.total > 0))
            .map(|r| (r.total.saturating_sub(r.free) as f64 / r.total as f64 * 100.).round() as u8),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{i18n::{own_lang, set_lang}, views::list::sort::tests::torrent};

    fn noon() -> u64 {
        use chrono::TimeZone as _;
        chrono::Local.with_ymd_and_hms(2026, 12, 24, 12, 0, 0).unwrap().timestamp() as u64
    }

    #[test]
    fn a_guess_is_rounder_the_further_off_it_is() {
        let _g = own_lang();
        set_lang(Lang::En);
        let at = |secs| by_clock(secs, noon());
        assert_eq!((at(61), at(119)), ("12:02".into(), "12:02".into()));
        assert_eq!((at(1201), at(1499)), ("12:25".into(), "12:25".into()));
        assert_eq!(at(3 * 3600 + 1), "15:15");
        assert_eq!(at(13 * 3600), "tomorrow 01:00");
        assert_eq!(at(3 * 86_400), "Sun at 12:00");
    }

    #[test]
    fn what_comes_is_told_in_its_order() {
        let _g = own_lang();
        set_lang(Lang::En);
        let of = |hash: &str, state, eta: Option<u64>, pos| {
            let mut t = torrent(hash, Kind::Intake, state);
            (t.finished, t.eta_secs, t.queue_pos) = (false, eta, Some(pos));
            t.down_bps = u64::from(eta.is_some()) << 20;
            (t.selected_bytes, t.progress_bytes) = (eta.unwrap_or(60) << 20, 0);
            t
        };
        use StateName::{Downloading, Queued};
        let list = [
            of("slow", Downloading, Some(1800), 1),
            of("no-peers", Downloading, None, 2),
            of("fast", Downloading, Some(60), 3),
            of("second", Queued, None, 5),
            of("first", Queued, None, 4),
        ];
        let (next, by) = coming(&list.iter().collect::<Vec<_>>(), noon());
        let told: Vec<_> = next.iter().map(|n| (n.hash.as_str(), n.then.as_str())).collect();
        assert_eq!(
            told,
            [("fast", "12:01"), ("slow", "12:30"), ("first", "starts next"), ("second", "waits")]
        );
        assert!(by.is_some());
        // One alone needs no second word about it.
        let (next, by) = coming(&[&list[0]], noon());
        assert_eq!((next.len(), by), (1, None));
        // Much under way leaves a place for what starts next.
        let many: Vec<_> = (1..=6).map(|i| of(&format!("t{i}"), Downloading, Some(i * 60), i as u32)).collect();
        let list: Vec<&Torrent> = many.iter().chain([&list[4]]).collect();
        let (next, _) = coming(&list, noon());
        assert_eq!(next.iter().map(|n| n.hash.as_str()).collect::<Vec<_>>(), ["t1", "t2", "t3", "first"]);
    }
}
