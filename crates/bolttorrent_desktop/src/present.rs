//! How a torrent reads in the list: its colour and its one-line story (ui/src/app/present.ts).

use crate::{
    api::{ContentHint, EngineEvent, EventKind, Kind, StateName, Torrent},
    format::{bytes, count, duration, percent, ratio},
    i18n::{L, Lang, lang},
    theme::glyph,
};

/// green: giving away; blue: busy (checking, downloading); gray: resting; red: needs a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Green,
    Blue,
    Gray,
    Red,
}

pub fn tone(t: &Torrent) -> Tone {
    match t.state {
        StateName::Seeding => Tone::Green,
        StateName::Checking | StateName::Downloading => Tone::Blue,
        StateName::Error => Tone::Red,
        // Waiting for the adapter is not the torrent's fault: the title bar and the graph say
        // it once.
        _ => Tone::Gray,
    }
}

pub fn state_word(t: &Torrent) -> &'static str {
    match t.state {
        StateName::Seeding if t.kind == Kind::Intake => L("seeding", "раздаётся"),
        StateName::Seeding => L("sharing", "отдаёт"),
        StateName::Checking => L("checking", "проверка"),
        StateName::Downloading => L("downloading", "качается"),
        StateName::Queued => L("queued", "в очереди"),
        StateName::Paused => L("paused", "пауза"),
        StateName::Done => L("done", "готово"),
        StateName::Error => L("error", "ошибка"),
        StateName::WaitingAdapter => L("waiting for adapter", "ждёт адаптер"),
        StateName::WaitingNetwork => L("waiting for network", "ждёт сеть"),
    }
}

/// How many full copies were given away (uploaded / chosen size).
pub fn copies(t: &Torrent) -> f64 {
    if t.selected_bytes > 0 {
        t.uploaded_bytes as f64 / t.selected_bytes as f64
    } else {
        0.0
    }
}

fn tracker_host(t: &Torrent) -> Option<&str> {
    t.trackers
        .iter()
        .find(|x| x.error.is_none() && x.contacted)
        .or_else(|| t.trackers.first())
        .map(|x| x.host.as_str())
}

fn peers(t: &Torrent) -> String {
    if t.peers_connected > 0 {
        count(
            t.peers_connected as u64,
            ["peer", "peers"],
            ["пир", "пира", "пиров"],
        )
    } else {
        L("no peers yet", "пиров пока нет").to_owned()
    }
}

fn ordinal(n: u32) -> String {
    let suffix = if (11..=13).contains(&(n % 100)) {
        "th"
    } else {
        ["th", "st", "nd", "rd"]
            .get((n % 10) as usize)
            .unwrap_or(&"th")
    };
    format!("{n}{suffix}")
}

/// "queued, 2nd in line".
fn queued_text(n: Option<u32>) -> String {
    match n {
        Some(n) if n > 0 => match lang() {
            Lang::En => format!("queued, {} in line", ordinal(n)),
            Lang::Ru => format!("в очереди, {n}-я"),
        },
        _ => L("queued", "в очереди").to_owned(),
    }
}

/// Two texts with the same values; picks the one of the current language.
fn l2(en: String, ru: String) -> String {
    match lang() {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

/// The second line of a list row. `queue_no` is the place in line among queued torrents.
pub fn line(t: &Torrent, queue_no: Option<u32>) -> String {
    match t.state {
        StateName::Error => {
            return t
                .error
                .clone()
                .unwrap_or_else(|| L("error", "ошибка").to_owned());
        }
        StateName::Checking => {
            let p = percent(t.check_fraction.unwrap_or(0.0) as f64);
            return l2(
                format!("checking files · {p}"),
                format!("проверка файлов · {p}"),
            );
        }
        _ => {}
    }
    let mut parts: Vec<String> = Vec::new();
    if t.kind == Kind::Air {
        let sent = bytes(t.uploaded_bytes);
        parts.push(l2(format!("{sent} sent"), format!("отдано {sent}")));
        if t.state == StateName::Paused {
            parts.insert(0, L("paused", "пауза").to_owned());
        } else if t.state != StateName::WaitingAdapter {
            parts.push(peers(t));
        }
        if let Some(host) = tracker_host(t) {
            parts.push(host.to_owned());
        }
        return parts.join(" · ");
    }
    let of = |a: u64, b: u64| {
        let (a, b) = (bytes(a), bytes(b));
        l2(format!("{a} of {b}"), format!("{a} из {b}"))
    };
    let c = ratio(copies(t));
    match t.state {
        StateName::Downloading => {
            parts.push(of(t.progress_bytes, t.selected_bytes));
            if let Some(eta) = t.eta_secs.filter(|_| t.down_bps > 0) {
                let d = duration(eta);
                parts.push(l2(format!("{d} left"), format!("ещё {d}")));
            }
            parts.push(peers(t));
        }
        StateName::Queued => {
            parts.push(queued_text(queue_no));
            parts.push(bytes(t.selected_bytes));
        }
        StateName::Paused => {
            parts.push(L("paused", "пауза").to_owned());
            parts.push(if t.finished {
                l2(
                    format!("downloaded, shared {c}"),
                    format!("скачано, роздано {c}"),
                )
            } else {
                let p = percent(t.progress_bytes as f64 / t.selected_bytes.max(1) as f64);
                let size = bytes(t.selected_bytes);
                l2(format!("{p} of {size}"), format!("{p} из {size}"))
            });
        }
        StateName::Seeding => {
            parts.push(match t.ratio_limit {
                Some(limit) => {
                    let limit = ratio(limit as f64);
                    l2(
                        format!("downloaded · seeding to {limit}, now {c}"),
                        format!("скачано · раздаём до {limit}, сейчас {c}"),
                    )
                }
                None => l2(
                    format!("downloaded · seeding with no limit, {c}"),
                    format!("скачано · раздаём без предела, {c}"),
                ),
            });
            if t.peers_connected > 0 {
                parts.push(peers(t));
            }
        }
        StateName::Done => parts.push(l2(
            format!("done · shared {c}, seeding stopped"),
            format!("готово · роздано {c}, раздача остановлена"),
        )),
        // The chip says what is going on; the line keeps the numbers.
        StateName::WaitingAdapter | StateName::WaitingNetwork => parts.push(if t.finished {
            l2(
                format!("downloaded · shared {c}"),
                format!("скачано · роздано {c}"),
            )
        } else {
            of(t.progress_bytes, t.selected_bytes)
        }),
        StateName::Error | StateName::Checking => {}
    }
    parts.join(" · ")
}

/// Network errors come from the OS in its own wording; the common ones read better in plain
/// words. The original text stays in the tooltip.
pub fn human_error(text: &str) -> String {
    let host = text
        .split_once(" · ")
        .map(|(h, _)| h)
        .filter(|h| !h.is_empty() && !h.contains(char::is_whitespace) && !h.contains('·'));
    let say = |s: &str| match host {
        Some(h) => format!("{h}: {s}"),
        None => s.to_owned(),
    };
    let t = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    if has(&["actively refused", "10061", "connection refused"]) {
        return say(L(
            "the tracker refuses connections",
            "трекер не принимает соединения",
        ));
    }
    if has(&["timed out", "timedout", "time out", "timeout", "10060"]) {
        return say(L(
            "the tracker did not answer in time",
            "трекер не ответил вовремя",
        ));
    }
    if has(&[
        "no such host",
        "failed to lookup",
        "dns",
        "name resolution",
        "11001",
    ]) {
        return say(L(
            "the tracker's address was not found",
            "не найден адрес трекера",
        ));
    }
    if has(&["certificate", "tls", "ssl"]) {
        return say(L(
            "secure connection failed",
            "ошибка защищённого соединения",
        ));
    }
    if has(&["unreachable", "10051", "10065"]) {
        return say(L("the tracker can't be reached", "трекер недоступен"));
    }
    if has(&["reset by peer", "10054", "broken pipe"]) {
        return say(L(
            "the tracker dropped the connection",
            "трекер оборвал соединение",
        ));
    }
    text.to_owned()
}

/// What an engine event says. The engine writes English; in Russian the plain events get their
/// own words, and the ones that carry a detail (a tracker's error, a port) keep it.
/// "5 full copies given away" / "Отдано 5 полных копий"; one copy is the first.
pub fn copies_given(n: u32) -> String {
    if n <= 1 {
        return L("First full copy given away", "Ушла первая полная копия").to_owned();
    }
    let w = crate::i18n::plural(
        u64::from(n),
        ["full copy", "full copies"],
        ["полная копия", "полные копии", "полных копий"],
    );
    match lang() {
        Lang::En => format!("{n} {w} given away"),
        Lang::Ru => format!("Отдано {n} {w}"),
    }
}

/// A spell of uploading: "Sent 41 GB in 6 h 22 min, up to 9 peers".
pub fn spell_text(s: &crate::api::UploadSpell) -> String {
    let (b, d) = (bytes(s.bytes), duration(s.secs.max(1)));
    let peers = if s.peers > 0 {
        let n = count(
            u64::from(s.peers),
            ["peer", "peers"],
            ["пира", "пиров", "пиров"],
        );
        match lang() {
            Lang::En => format!(", up to {n}"),
            Lang::Ru => format!(", до {n}"),
        }
    } else {
        String::new()
    };
    match lang() {
        Lang::En => format!("Sent {b} in {d}{peers}"),
        Lang::Ru => format!("Отдано {b} за {d}{peers}"),
    }
}

pub fn event_text(e: &EngineEvent) -> String {
    match e.kind {
        EventKind::Copies => {
            return copies_given(e.text.trim().parse().unwrap_or(2));
        }
        EventKind::Upload => {
            if let Some(s) = crate::api::UploadSpell::parse(&e.text) {
                return spell_text(&s);
            }
        }
        _ => {}
    }
    if lang() == Lang::Ru {
        let plain = match e.kind {
            EventKind::AdapterBack => Some("Адаптер снова на месте"),
            EventKind::CheckDone => Some("Файлы проверены"),
            EventKind::DownloadDone => Some("Скачано"),
            EventKind::FirstCopy => Some("Отдана первая полная копия"),
            EventKind::RatioReached => Some("Роздано до предела"),
            EventKind::Added => Some("Добавлено"),
            EventKind::Removed => Some("Убрано"),
            _ => None,
        };
        if let Some(p) = plain {
            return p.to_owned();
        }
    }
    match e.kind {
        EventKind::AdapterLost => l2(e.text.clone(), format!("Адаптер пропал: {}", e.text)),
        EventKind::SessionError => l2(e.text.clone(), format!("Сессия не запустилась: {}", e.text)),
        _ => human_error(&e.text),
    }
}

/// Which events belong on the graph and the journal of a tab.
pub fn event_for(e: &EngineEvent, kind: Kind, kind_of: impl Fn(&str) -> Option<Kind>) -> bool {
    // The adapter is Air's alone, so its comings and goings stay off Intake's graph and journal.
    let Some(hash) = &e.info_hash else {
        return match e.scope {
            Some(scope) => scope == kind,
            None => !e.kind.is_adapter() || kind == Kind::Air,
        };
    };
    match kind_of(hash) {
        Some(k) => k == kind,
        None => matches!(e.kind, EventKind::Removed | EventKind::Added),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventTone {
    Red,
    Gray,
    Green,
    Blue,
    Amber,
}

pub fn event_tone(e: &EngineEvent) -> EventTone {
    match e.kind {
        EventKind::AdapterLost | EventKind::TorrentError | EventKind::SessionError => {
            EventTone::Red
        }
        EventKind::TrackerError => EventTone::Amber,
        EventKind::FirstCopy
        | EventKind::Copies
        | EventKind::AdapterBack
        | EventKind::CheckDone => EventTone::Green,
        EventKind::DownloadDone | EventKind::Added => EventTone::Blue,
        _ => EventTone::Gray,
    }
}

/// The file type icon of a library tile.
pub fn content_glyph(c: ContentHint) -> char {
    match c {
        ContentHint::Video => glyph::VIDEO,
        ContentHint::Audio => glyph::MUSIC,
        ContentHint::Image => glyph::PHOTO,
        ContentHint::Archive => glyph::ZIP,
        ContentHint::Disk => glyph::DRIVE,
        ContentHint::Book => glyph::DOCUMENT,
        ContentHint::App => glyph::CODE,
        ContentHint::Other => glyph::PAGE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::{Backend, demo::DemoBackend},
        i18n::{TEST_LOCK, set_lang},
    };

    #[test]
    fn rows_tell_their_story() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let demo = DemoBackend::without_clock(Default::default());
        let snap = futures::executor::block_on(demo.snapshot()).unwrap();
        let by = |name: &str| {
            snap.torrents
                .iter()
                .find(|t| t.name.starts_with(name))
                .unwrap()
        };
        let blender = by("Blender");
        assert_eq!(tone(blender), Tone::Green);
        assert_eq!(state_word(blender), "sharing");
        let l = line(blender, None);
        assert!(l.ends_with(" · 5 peers · tracker.opentrackr.org"), "{l}");
        assert_eq!(
            line(by("Shareware"), None),
            by("Shareware").error.clone().unwrap()
        );
        assert_eq!(line(by("Live recordings"), None), "checking files · 42%");
        assert!(line(by("Fedora"), Some(2)).starts_with("queued, 2nd in line · "));
        assert_eq!(ordinal(11), "11th");
        assert_eq!(ordinal(22), "22nd");
    }

    #[test]
    fn errors_read_in_plain_words() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        assert_eq!(
            human_error("bt.t-example.org · tracker timed out after 20 s"),
            "bt.t-example.org: the tracker did not answer in time"
        );
        assert_eq!(human_error("something else"), "something else");
    }
}
