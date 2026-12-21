//! Why a torrent stands (issue #39): the word of each cause and the whole of it for a hint. The two
//! looks, the details and the palette take their words here, so that one cause reads the same
//! everywhere and no two causes read alike. «Завершены» / "Completed" is no word of a state: only the filters have it,
//! for what is downloaded.

use crate::{
    api::{Origin, PauseReason, StateName, Torrent},
    format::duration,
    i18n::{L, Lang, lang},
    views::classic::two,
};

/// What a torrent whose state is `Paused` or `Done` stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stop {
    /// Paused by its person: at this computer, by the Web API, or added paused.
    ByHand,
    /// Paused together with all the others ("Pause all").
    All,
    /// The whole session is paused.
    Session,
    /// The disk guard: too little space left on the disk.
    LowDisk,
    /// Only a part of its files was found in the folder chosen for it (issue #14).
    PartFound,
    /// Seeding stopped at a share limit.
    Limit,
}

impl Stop {
    #[cfg(test)]
    pub const EVERY: [Stop; 6] =
        [Stop::ByHand, Stop::All, Stop::Session, Stop::LowDisk, Stop::PartFound, Stop::Limit];

    pub fn of(t: &Torrent) -> Option<Self> {
        match t.state {
            StateName::Done => Some(Stop::Limit),
            StateName::Paused => Some(match t.pause_reason {
                _ if t.found_part.is_some() => Stop::PartFound,
                Some(PauseReason::DiskGuard) => Stop::LowDisk,
                Some(PauseReason::Session) => Stop::Session,
                _ if t.paused_with_all => Stop::All,
                _ => Stop::ByHand,
            }),
            _ => None,
        }
    }

    /// Its word in a status column. Short: Classic's column is narrow.
    pub fn word(self) -> &'static str {
        match self {
            Stop::ByHand => L("Paused", "Пауза"),
            Stop::All => L("All paused", "Всё на паузе"),
            Stop::Session => L("Session paused", "Сессия на паузе"),
            Stop::LowDisk => L("Low disk space", "Мало места"),
            Stop::PartFound => L("Not all files", "Не все файлы"),
            Stop::Limit => L("Limit reached", "Лимит достигнут"),
        }
    }

    /// The same word inside a line.
    pub fn low(self) -> &'static str {
        match self {
            Stop::ByHand => L("paused", "пауза"),
            Stop::All => L("all paused", "всё на паузе"),
            Stop::Session => L("session paused", "сессия на паузе"),
            Stop::LowDisk => L("low disk space", "мало места"),
            Stop::PartFound => L("not all files", "не все файлы"),
            Stop::Limit => L("limit reached", "лимит достигнут"),
        }
    }

    /// What goes after the word in the details: the numbers of a limit, or how it goes on.
    pub fn aside(self, t: &Torrent) -> String {
        match self {
            Stop::ByHand if t.kind == crate::api::Kind::Air || t.finished => {
                L("not announced to the trackers", "трекерам не сообщает").to_owned()
            }
            Stop::ByHand => String::new(),
            Stop::All => L("with all the others", "вместе с остальными").to_owned(),
            Stop::Session => L("goes on with the session", "продолжится вместе с ней").to_owned(),
            Stop::LowDisk => {
                L("goes on once there is room", "продолжится, когда будет место").to_owned()
            }
            Stop::PartFound => {
                L("the rest waits for your choice", "остальное ждёт вашего решения").to_owned()
            }
            Stop::Limit => limit_facts(t).unwrap_or_else(changed_since),
        }
    }
}

fn l2(en: String, ru: String) -> String {
    match lang() {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

fn changed_since() -> String {
    L("the limit has changed since", "лимит с тех пор изменился").to_owned()
}

/// The share limits a torrent has reached, each with its numbers and the category it comes from:
/// "ratio 3.00 of 3.00", "seeded 7 d of 7 d (category “Series”)". None when none is reached: it
/// was raised or taken off after the stop.
pub fn limit_facts(t: &Torrent) -> Option<String> {
    facts(t, true)
}

/// The same for a row of the list, which has no room for the category (its hint names it).
pub fn limit_facts_short(t: &Torrent) -> Option<String> {
    facts(t, false)
}

fn facts(t: &Torrent, origin: bool) -> Option<String> {
    let mut facts = Vec::new();
    let mut add = |fact: String, from: Origin| {
        let category = t.category.as_deref().filter(|_| origin && from == Origin::Category);
        facts.push(match category {
            Some(c) => l2(format!("{fact} (category “{c}”)"), format!("{fact} (категория «{c}»)")),
            None => fact,
        });
    };
    let mins = |m: u32| duration(u64::from(m) * 60);
    if let Some(limit) = t.ratio_limit.filter(|_| t.limits_hit.ratio) {
        let (a, b) = (two(crate::present::copies(t)), two(f64::from(limit)));
        add(l2(format!("ratio {a} of {b}"), format!("рейтинг {a} из {b}")), t.share_from.ratio);
    }
    if let Some(limit) = t.seed_time_limit_mins.filter(|_| t.limits_hit.seed_time) {
        let (a, b) = (duration(t.seeding_secs), mins(limit));
        let fact = l2(format!("seeded {a} of {b}"), format!("раздача шла {a} из {b}"));
        add(fact, t.share_from.seed_time);
    }
    if let Some(limit) = t.inactive_limit_mins.filter(|_| t.limits_hit.inactive) {
        let (a, b) = (duration(t.idle_secs), mins(limit));
        let fact = l2(format!("nothing sent for {a} of {b}"), format!("без отдачи {a} из {b}"));
        add(fact, t.share_from.inactive);
    }
    (!facts.is_empty()).then(|| facts.join(", "))
}

/// The whole reason of a state for the pointer: which limit with its numbers, what paused it and
/// how it goes on, what a queued one waits for. None for one at work, and where the words beside
/// the pointer say all there is.
pub fn hint(t: &Torrent) -> Option<String> {
    if t.state == StateName::Queued {
        return Some(
            L(
                "Waiting its turn: only so many run at once (Settings → Connections). Force start skips the queue.",
                "Ждёт своей очереди: одновременно работают не все (Настройки → Соединения). «Запустить вне очереди» начнёт сразу.",
            )
            .to_owned(),
        );
    }
    if crate::present::check_paused(t) {
        return None;
    }
    let text = match Stop::of(t)? {
        Stop::ByHand => L(
            "Paused by hand, or added paused.",
            "Поставлена на паузу вручную или добавлена на паузе.",
        ),
        Stop::All => L(
            "Paused together with all the others. Resume it alone, or all of them at once.",
            "На паузе вместе с остальными. Продолжить можно её одну или сразу все.",
        ),
        Stop::Session => L(
            "The whole session is paused. This one goes on when the session is resumed.",
            "На паузе вся сессия. Раздача продолжится вместе с ней.",
        ),
        Stop::LowDisk => {
            let disk = crate::views::fixes::disk_of(&t.folder);
            return Some(l2(
                format!("Too little space left on disk {disk}. The download goes on by itself once there is room."),
                format!("На диске {disk} мало места. Загрузка продолжится сама, когда место освободится."),
            ));
        }
        Stop::PartFound => L(
            "Only a part of its files is in the folder you chose. Download the rest there, or choose another folder.",
            "В выбранной папке только часть её файлов. Докачайте остальное туда или выберите другую папку.",
        ),
        Stop::Limit => {
            return Some(match limit_facts(t) {
                Some(facts) => l2(
                    format!("Seeding stopped at its limit: {facts}."),
                    format!("Раздача остановлена на своём лимите: {facts}."),
                ),
                None => L(
                    "Seeding stopped at a limit that has changed since. You can resume it.",
                    "Раздача остановилась на лимите, который с тех пор изменился. Её можно продолжить.",
                )
                .to_owned(),
            });
        }
    };
    Some(text.to_owned())
}

#[cfg(test)]
#[path = "stops_tests.rs"]
mod tests;
