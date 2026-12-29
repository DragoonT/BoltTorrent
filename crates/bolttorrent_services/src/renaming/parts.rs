//! What the name of a file says: which season and episode it is, its date, its title, and what is left.
//! The patterns are those of `release` as far as it has them. A number that could be something else
//! (a part, a year, "12 Monkeys") is `Episode::Unclear` and never a guess.

use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    sync::LazyLock,
};

use regex::{Captures, Regex};

use super::{At, Episode, Kind, Parts, Season, Span};
use crate::release::{
    self, CROSS, DATE, ENDS, EPISODE, EPISODES, L, NUMBER, R, SEASON, SEASON_WORD, number, re, words,
};

/// "episode 5", «серии 5-6». `release::EPISODE_WORD` reads this and the other way round as one, and takes
/// what comes first: «Метод 2 серия 5» is its episode 2. The rules people have made for RSS stand on that.
static WORD_FIRST: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}({EPISODES}[^\p{{L}}\p{{N}}]{{0,3}}([0-9]{{1,4}})(?:\s?-\s?([0-9]{{1,4}}))?(?:v[0-9])?){R}"
    ))
});
/// «5 серия», "5-6 episodes".
static NUMBER_FIRST: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}(([0-9]{{1,4}})(?:\s?-\s?([0-9]{{1,4}}))?((?:-?[яй])?)\s{EPISODES}){R}"
    ))
});
/// More episodes behind the first one: "S01E09+E10", "S09E23-S09E24".
static MORE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"(?i)^(?:\s?[+&,]\s?|[ ._-]{{1,3}}s([0-9]{{1,4}}))e([0-9]{{1,4}}){R}"))
});
/// Behind the season: "S02 - 06", "Season 2, 08 - Title", "S01-07".
static AFTER_SEASON: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:\s?[-–—]\s?|\s?,\s?)([0-9]{2,3})(?:v[0-9])?(?:\s*$|\s*[\[(]|\s+[-–—]\s)")
});
/// "24-03-05", "05.03.24": a date when it can be one.
static SHORT_DATE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"{L}(([0-9][0-9])(?:-([0-9][0-9])-|\.([0-9][0-9])\.)([0-9][0-9])){R}"))
});
/// "Name - 1 - Title", "Name 001 - Title", behind the show's own name only.
static BEHIND_SHOW: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\s+[-–—]\s([0-9])|\s([0-9]{2,4}))\s[-–—]\s"));
/// The year of a film, right behind its title.
static FILM: LazyLock<Regex> = LazyLock::new(|| re(r"\p{L}[^()\[\]]*\((?:19|20)[0-9][0-9]\)"));
/// The folder of a season as the British name it.
static SERIES: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}(series[ ._-]?([0-9]{{1,2}}))\s*$")));

/// «23 серия 2 сезона», «2 сезона 5 серия»: beside an episode only. «2 сезона» alone is how many there are.
static OF_SEASON: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?i){L}(([0-9]{{1,2}})(?:-?го)?\sсезона){R}")));
static BEHIND_EPISODE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"(?i){L}{EPISODES}[^\p{{L}}\p{{N}}]{{0,3}}(?:[0-9]{{1,4}}[^\p{{L}}\p{{N}}]{{1,3}})?$"))
});
static BEFORE_EPISODE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"(?i)^[^\p{{L}}\p{{N}}]{{0,3}}(?:[0-9]{{1,4}}(?:-?[яй])?\s)?{EPISODES}{R}"))
});
/// "Series 2 Episode 1", as the British name them.
static SERIES_EPISODE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}(series[^\p{{L}}\p{{N}}]{{0,2}}([0-9]{{1,2}}))[^\p{{L}}\p{{N}}]{{1,3}}(?:episode|ep|e)[^\p{{L}}\p{{N}}]{{0,3}}[0-9]"
    ))
});
/// A season goes on as a sentence does: «Сезон 5 на носу». The word for an episode is no such word.
static GOES_ON: LazyLock<Regex> = LazyLock::new(|| re(r"^[ .](\p{L}+)"));
static EPISODE_NEXT: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?i)^(?:{EPISODES}|eps?|e|эп|сер|вып)$")));

/// «ТВ-2», "TV-2": the season of an anime in Russian releases. "TV-14" is for whom it is.
static SEASON_TV: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}((?:ТВ|TV)-([1-6])){R}")));

/// "ep 5", "E05", "эп. 5", "#5": the short words.
static SHORT: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}((e|(?:eps?|эп|сер|вып)[^\p{{L}}\p{{N}}]{{0,2}}|[#№]\s?)([0-9]{{1,4}})(?:(?:-|-?ep?)([0-9]{{1,4}}))?(?:v[0-9])?){R}"
    ))
});
/// "Special 2", «Спецвыпуск 2».
static SPECIAL: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"(?i){L}((?:specials?|спецвыпуски?|спешлы?|спэшлы?)[^\p{{L}}\p{{N}}]{{0,3}}([0-9]{{1,3}})){R}"))
});
/// "S2" and "S02" as a whole word; `SEASON` reads two figures and more.
static SEASON_SHORT: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}(s([0-9])){R}")));
/// "5 of 12", «05 из 12».
static OF: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?i){L}(([0-9]{{1,3}})\s?(?:из|of)\s?([0-9]{{1,3}})){R}")));
/// "Name - 05 - Title".
static BETWEEN: LazyLock<Regex> = LazyLock::new(|| re(r"\s[-–—]\s([0-9]{2,4})(?:v[0-9])?\s[-–—]\s"));
/// "[Group][Name][05][1080p]".
static BRACKET: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\[([0-9]{2,3})(?:v[0-9])?(?:\s?(?:end|fin))?\]"));
/// A number the name begins with, and what follows it.
static LEAD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*([0-9]{1,4})(?:v[0-9])?(\s*$|\s+[-–—]\s|\s*\)|\.\s|\.\p{L}|\s*_|-\p{L}|\s)"));
/// One it ends with, before the brackets.
static TRAIL: LazyLock<Regex> = LazyLock::new(|| re(r"[^\p{L}\p{N}]([0-9]{1,4})(?:v[0-9])?\s*(?:$|[\[(])"));
/// A word before a number that makes it a part or a volume.
static PART: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}(?:part|pt|vol|volume|cd|dis[ck]|chapter|book|act|часть|ч|том|диск|глава|книга|акт)[^\p{{L}}\p{{N}}]*$"
    ))
});
/// A word right before a number that is its own, so the number does not belong to what follows.
static COUNTED: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"(?i){L}(?:episodes?|сери[яию]|эпизоды?|выпуски?)[^\p{{L}}\p{{N}}]{{0,3}}$"))
});
/// Several episodes are meant by this word: "episode 5-10 best" is no 5 to 10.
static SEVERAL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:episodes|сери[ий]|эпизоды|выпуски)"));
/// How many there are, and not which: «10 серий», "8 episodes".
static COUNT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^[0-9]+\s?(?:серий|серии|эпизоды|выпуски|episodes)$"));
/// Marks of the quality that end a name by themselves.
static QUALITY: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}({}){R}", ENDS.join("|"))));
static SPECIALS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^\s*(?:specials?|special episodes?|спецвыпуски?|спешлы?|спэшлы?|season 0+|s0+)\s*$")
});
static EXTRAS: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}(?:extras?|bonus(?:es)?|featurettes?|trailers?|behind the scenes|interviews?|deleted scenes|ova|oad|nc ?op[0-9]*|nc ?ed[0-9]*|creditless|бонусы?|дополнительн\p{{L}}*|трейлеры?|интервью){R}"
    ))
});
static SAMPLE: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}(?:sample|proof|сэмпл){R}")));
/// How many episodes a torrent has, behind the name: "(01-28)".
static SPAN: LazyLock<Regex> =
    LazyLock::new(|| re(r"\s*[\[(]\s*[0-9]{1,3}\s?[-–~]\s?[0-9]{1,4}\s*[\])]\s*$"));
/// The same with a number of any length, in brackets or not.
static RANGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\s[\[(]?\s*([0-9]{1,4})\s?[-–~]\s?([0-9]{1,4})\s*[\])]?\s*$"));
/// The end of a companion's name that says what it is: ".ru", ".eng.forced".
static LANGUAGE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)(?:[._ ](?:ru|rus|en|eng|uk|ukr|de|ger|deu|fr|fre|fra|es|spa|it|ita|pt|por|pt-br|pl|pol|ja|jp|jpn|zh|chi|zho|ko|kor|be|kk|kz|tr|tur|hu|hun|cs|cze|nl|dut|sv|swe|ar|ara|he|heb|forced|full|sdh|cc|signs|songs|default|надписи|полные|форсированные))+$")
});

const VIDEO: &[&str] = &[
    "mkv", "mp4", "avi", "m4v", "mov", "webm", "ts", "m2ts", "mts", "wmv", "mpg", "mpeg", "flv", "ogv",
    "vob", "divx", "3gp",
];
const AUDIO: &[&str] = &["mp3", "m4a", "m4b", "flac", "ogg", "opus", "aac", "wav", "wma"];
const COMPANION: &[&str] = &[
    "srt", "ass", "ssa", "sub", "idx", "sup", "vtt", "smi", "ttml", "mka", "mks", "ac3", "eac3", "dts",
    "aac", "flac",
];
const PICTURE: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "bmp", "tbn", "tif", "tiff"];

/// Where the ending of a name begins, its dot included; its end when it has none.
pub(super) fn ending_at(name: &str) -> usize {
    name.rfind('.').filter(|dot| *dot > 0).unwrap_or(name.len())
}

fn has_ending(name: &str, of: &[&str]) -> bool {
    let ending = name[ending_at(name)..].trim_start_matches('.');
    of.iter().any(|e| e.eq_ignore_ascii_case(ending))
}

pub(super) fn is_video(name: &str) -> bool {
    has_ending(name, VIDEO)
}

/// What music comes in. The others that sound are tracks of films: ".mka", ".ac3".
pub(super) fn is_music(name: &str) -> bool {
    has_ending(name, AUDIO) || has_ending(name, &["dts"])
}

pub(super) fn is_sound(name: &str) -> bool {
    is_music(name) || has_ending(name, &["mka", "ac3", "eac3"])
}

/// `with_video`: the torrent is of its videos. In one that is not, what sounds may be the episodes.
pub(super) fn kind(path: &[String], with_video: bool) -> Kind {
    let Some((name, folders)) = path.split_last() else { return Kind::Other };
    let sample = |s: &String| SAMPLE.is_match(s);
    if has_ending(name, PICTURE) {
        Kind::Picture
    } else if (has_ending(name, VIDEO) || has_ending(name, COMPANION))
        && (sample(name) || folders.last().is_some_and(sample))
    {
        Kind::Sample
    } else if has_ending(name, VIDEO) || !with_video && is_sound(name) {
        Kind::Episode
    } else if has_ending(name, COMPANION) {
        Kind::Companion
    } else {
        Kind::Other
    }
}

/// Where the ending of a companion begins that has no video to follow: ".ru.srt".
pub(super) fn companion_ending(name: &str) -> usize {
    let stem = ending_at(name);
    LANGUAGE.find(&name[..stem]).map_or(stem, |m| m.start())
}

/// No episode stands in it: "Bonus", "OVA", "NCOP".
fn is_extra(text: &str) -> bool {
    EXTRAS.is_match(text)
}

/// What stands before a number says that it counts something else.
fn is_no_episode(before: &str) -> bool {
    PART.is_match(before) || is_extra(before)
}

/// The season `text` names, and where. Several of them are the season of no file: "Season 1-3".
/// `is_file`: what follows in the name of a file is its episode, "S02 - 06".
pub(super) fn season_in(text: &str, is_file: bool) -> Option<(u32, Range<usize>)> {
    let one = |whole: Range<usize>, n: u32| {
        let after = text[whole.end..].trim_start();
        let gap: &[char] = if is_file { &['+', '&'] } else { &['-', '–', '+', '&', ','] };
        let many = after.strip_prefix(gap).is_some_and(|a| {
            a.trim_start().trim_start_matches(['s', 'S']).starts_with(|c: char| c.is_ascii_digit())
        });
        (!many).then_some((n, whole))
    };
    let mut from = 0;
    while let Some(c) = SEASON_WORD.captures_at(text, from) {
        // «серия 3 сезон 2»: the 3 is the episode's.
        if let Some(figures) = c.get(3)
            && COUNTED.is_match(&text[..figures.start()])
        {
            from = figures.end();
            continue;
        }
        return one(c.get(1)?.range(), number(&c, 2).or_else(|| number(&c, 3))?);
    }
    if is_file {
        if let Some(c) = OF_SEASON.captures(text) {
            let whole = c.get(1)?.range();
            if BEHIND_EPISODE.is_match(&text[..whole.start]) || BEFORE_EPISODE.is_match(&text[whole.end..]) {
                return Some((number(&c, 2)?, whole));
            }
        }
        if let Some(c) = SERIES_EPISODE.captures(text) {
            return Some((number(&c, 2)?, c.get(1)?.range()));
        }
    }
    if let Some(c) = SEASON.captures(text) {
        let (whole, first) = (c.get(1)?, c.get(2)?);
        if let Some(last) = c.get(3) {
            let said = text[first.end()..last.start()].contains(['s', 'S']);
            if said || !is_file {
                return None;
            }
        }
        return Some((number(&c, 2)?, whole.start()..first.end()));
    }
    let c = SEASON_SHORT.captures(text).or_else(|| SEASON_TV.captures(text))?;
    one(c.get(1)?.range(), number(&c, 2)?)
}

/// The season of a folder: the specials are 0.
pub(super) fn season_of_folder(name: &str) -> Option<(u32, Range<usize>)> {
    if SPECIALS.is_match(name) {
        return Some((0, 0..name.len()));
    }
    season_in(name, false).or_else(|| {
        let c = SERIES.captures(name)?;
        Some((number(&c, 2)?, c.get(1)?.range()))
    })
}

/// A folder that sorts the files of a show, so not named after it.
pub(super) fn is_sorting(folder: &str) -> bool {
    season_of_folder(folder).is_some() || is_extra(folder) || SAMPLE.is_match(folder)
}

/// Spaces in the place of what was read already, so that every other place stays.
fn blank(text: &mut String, range: Range<usize>) {
    let spaces = " ".repeat(range.len());
    text.replace_range(range, &spaces);
}

fn is_year(n: u32) -> bool {
    (1900..=2099).contains(&n)
}

fn is_resolution(n: u32) -> bool {
    matches!(n, 360 | 480 | 540 | 576 | 720 | 1080 | 1440 | 2160 | 4320)
}

/// What one name says, before it is compared with the others.
#[derive(Default)]
pub(super) struct Read {
    pub season: Option<(u32, Range<usize>)>,
    /// The season stands among the words of a title: «08. Сезон 5 на носу».
    pub season_in_title: bool,
    pub episode: Option<(u32, u32, Range<usize>)>,
    pub unclear: Option<Doubt>,
    pub date: Option<Range<usize>>,
    /// The quality's marks begin here.
    pub quality: Option<usize>,
    /// The episode's number stands there alone, without a word that says what it counts.
    pub bare: bool,
    pub said: Said,
}

/// How plainly a name says that it is of a series.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Said {
    /// By a number at most.
    #[default]
    Not,
    /// By a word for a season or an episode: "episode 3", «выпуск 4». A song may have one in its title.
    InWords,
    /// "S01E02".
    Exactly,
}

/// A number that may be the episode's: the names beside it can say so.
pub(super) struct Doubt {
    n: u32,
    at: Range<usize>,
    /// The name begins with it.
    leads: bool,
    padded: bool,
    /// It belongs to another number: "13.5", "17-18". No other name makes it clear.
    joined: bool,
}

/// Several numbers of episodes that are not the same: none is taken.
fn only<'t>(re: &Regex, text: &'t str, group: usize) -> Option<Captures<'t>> {
    let mut all = re.captures_iter(text);
    let first = all.next()?;
    let same = |c: &Captures| c.get(group).map(|m| m.as_str().parse::<u32>().ok());
    let n = same(&first);
    all.all(|c| same(&c) == n).then_some(first)
}

/// Every date of a name: "2024-03-01", "24.03.05".
pub(super) fn dates(text: &str) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut from = 0;
    while let Some(m) = DATE.captures_at(text, from).and_then(|c| c.get(1)) {
        from = m.end();
        out.push(m.range());
    }
    from = 0;
    while let Some(c) = SHORT_DATE.captures_at(text, from) {
        let Some(whole) = c.get(1) else { break };
        from = whole.end();
        let n = |i| number(&c, i).unwrap_or(0);
        let (a, month, b) = (n(2), n(3).max(n(4)), n(5));
        let day = |d: u32| (1..=31).contains(&d);
        if (1..=12).contains(&month) && (day(a) || day(b)) && out.iter().all(|d| whole.end() <= d.start || whole.start() >= d.end) {
            out.push(whole.range());
        }
    }
    out.sort_by_key(|d| d.start);
    out
}

/// "S01E01-E02" is two of them, and "S01E08-100 Days" one and a title. `said`: the last has a letter or a
/// word that says so. `ends`: nothing follows that it could be the beginning of.
fn is_range(first: u32, last: u32, said: bool, ends: bool) -> bool {
    last > first && last - first <= if said { 30 } else if ends { 4 } else { 1 }
}

/// What a second number behind the first one says.
enum Until {
    /// It is none of an episode: the first one is alone.
    One,
    Last(u32),
    /// The file has many of them, and which is not to be guessed: "S01E01-10".
    Pack,
}

/// `is_range`, with `after`: what follows the last number.
fn until(first: u32, last: u32, said: bool, after: &str) -> Until {
    let ends = ends(after);
    if is_range(first, last, said, ends) {
        Until::Last(last)
    } else if last > first && ends && !is_year(last) && !is_resolution(last) {
        Until::Pack
    } else {
        Until::One
    }
}

/// What follows is no word that the number before it could belong to.
fn ends(after: &str) -> bool {
    let after = after.trim_start_matches([' ', '.']);
    !after.starts_with(char::is_alphanumeric) || QUALITY.captures(after).and_then(|c| c.get(1)).is_some_and(|m| m.start() == 0)
}

/// `stem`: a name without its ending. `show`: the words of the show's name.
pub(super) fn read(stem: &str, show: &[String]) -> Read {
    let mut out = Read::default();
    let mut text = stem.replace('_', " ");
    // What has no figure has no number, and needs none of the patterns.
    if !stem.bytes().any(|b| b.is_ascii_digit()) {
        return out;
    }
    for date in dates(&text) {
        out.date.get_or_insert(date.clone());
        blank(&mut text, date);
    }
    out.quality = QUALITY.captures(&text).and_then(|c| c.get(1)).map(|m| m.start());

    if let Some(c) = EPISODE.captures(&text) {
        let (whole, first) = (c.get(1).unwrap(), number(&c, 3).unwrap_or(0));
        out.said = Said::Exactly;
        let mut end = whole.end();
        let mut last = None;
        if let Some((m, l)) = c.get(4).zip(number(&c, 4)) {
            let said = text[..m.start()].ends_with(['e', 'E']);
            match until(first, l, said, &text[whole.end()..]) {
                Until::Last(l) => last = Some(l),
                Until::Pack => {
                    out.season = number(&c, 2).map(|s| (s, whole.range()));
                    out.pack(first, whole.range());
                    return out;
                }
                // "S01E05-2024": the year is no episode.
                Until::One => end = c.get(3).unwrap().end(),
            }
        }
        while let Some(m) = MORE.captures(&text[end..]) {
            let next = number(&m, 2).unwrap_or(0);
            if number(&m, 1).is_some_and(|s| Some(s) != number(&c, 2)) || next != last.unwrap_or(first) + 1 {
                break;
            }
            last = Some(next);
            end += m.get(2).unwrap().end();
        }
        out.season = number(&c, 2).map(|s| (s, whole.start()..end));
        out.episode = Some((first, last.unwrap_or(first), whole.start()..end));
        return out;
    }
    if let Some(c) = CROSS.captures(&text) {
        out.said = Said::InWords;
        let (whole, first) = (c.get(1).unwrap(), number(&c, 3).unwrap_or(0));
        let (last, end) = match number(&c, 4).map(|l| until(first, l, false, &text[whole.end()..])) {
            None => (first, whole.end()),
            Some(Until::Last(last)) => (last, whole.end()),
            Some(Until::One) => (first, c.get(3).unwrap().end()),
            Some(Until::Pack) => {
                out.season = number(&c, 2).map(|s| (s, whole.range()));
                out.pack(first, whole.range());
                return out;
            }
        };
        out.season = number(&c, 2).map(|s| (s, whole.start()..end));
        out.episode = Some((first, last, whole.start()..end));
        return out;
    }
    if let Some(c) = only(&SPECIAL, &text, 2) {
        let (whole, n) = (c.get(1).unwrap().range(), number(&c, 2).unwrap_or(0));
        out.said = Said::InWords;
        out.season = Some((0, whole.clone()));
        out.episode = Some((n, n, whole));
        return out;
    }
    // "Name.02.серия": for the words a dot is a space.
    let dotted = !stem.contains(' ');
    let worded = |text: &str| if dotted { text.replace('.', " ") } else { text.to_owned() };
    out.season = season_in(&worded(&text), true);
    if let Some((_, at)) = &out.season {
        out.said = Said::InWords;
        let next = GOES_ON.captures(&text[at.end..]).and_then(|c| c.get(1));
        out.season_in_title = next.is_some_and(|word| !EPISODE_NEXT.is_match(word.as_str()));
        blank(&mut text, at.clone());
    }
    match by_word(&worded(&text), show) {
        ByWord::None => {}
        ByWord::Episode(first, last, at) => {
            out.said = Said::InWords;
            out.episode = Some((first, last, at));
            return out;
        }
        ByWord::Unclear(n, at) => {
            out.said = Said::InWords;
            out.unclear = Some(Doubt { n, at, leads: false, padded: false, joined: true });
            return out;
        }
        ByWord::Count => return out,
    }
    if let Some(c) = only(&SHORT, &text, 3).filter(|c| !is_extra(&text[..c.get(1).unwrap().start()])) {
        let (whole, first) = (c.get(1).unwrap(), c.get(3).unwrap());
        // "Plan E 5", "e2": a letter alone needs two figures.
        if !(c[2].eq_ignore_ascii_case("e") && first.len() < 2)
            && let Some(n) = number(&c, 3)
        {
            // "#101 - Guest" is an episode, and "Nocturne #2" is a nocturne.
            if !c[2].starts_with(['#', '№']) || whole.start() == 0 {
                out.said = Said::InWords;
            }
            let said = c.get(4).is_some_and(|m| !text[first.end()..m.start()].ends_with('-'));
            let (last, end) = match number(&c, 4).map(|l| until(n, l, said, &text[whole.end()..])) {
                None => (n, whole.end()),
                Some(Until::Last(last)) => (last, whole.end()),
                Some(Until::One) => (n, first.end()),
                Some(Until::Pack) => {
                    out.pack(n, whole.range());
                    return out;
                }
            };
            out.episode = Some((n, last, whole.start()..end));
            return out;
        }
    }
    if let Some(c) = OF.captures(&text)
        && let (Some(n), Some(all)) = (number(&c, 2), number(&c, 3))
        && (1..=all).contains(&n)
        && !text[..c.get(1).unwrap().start()].ends_with(['-', '–'])
    {
        out.episode = Some((n, n, c.get(1).unwrap().range()));
        return out;
    }
    // Behind the marks of the quality no number is an episode's.
    let end = out.quality.unwrap_or(text.len());
    let text = &text[..end];
    if let Some((_, season)) = &out.season
        && season.end < text.len()
        && let Some(m) = AFTER_SEASON.captures(&text[season.end..]).and_then(|c| c.get(1))
        && let Ok(n) = m.as_str().parse()
    {
        out.episode = Some((n, n, season.end + m.start()..season.end + m.end()));
        return out;
    }
    let plain = |re: &Regex| {
        let c = re.captures_iter(text).find(|c| number(c, 1).is_some_and(|n| !is_year(n)))?;
        let (n, m) = (number(&c, 1)?, c.get(1)?);
        // "05v2": the second try at it.
        let more = text[m.end()..].strip_prefix(['v', 'V']).is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()));
        let end = m.end() + if more { 2 } else { 0 };
        (!is_no_episode(&text[..m.start()])).then(|| (n, n, m.start()..end))
    };
    out.episode = plain(&NUMBER)
        .or_else(|| plain(&BETWEEN))
        .or_else(|| plain(&BRACKET).filter(|(n, ..)| !is_resolution(*n)));
    if out.episode.is_some() {
        out.bare = true;
        return out;
    }
    let group = if text.starts_with('[') { text.find(']').map_or(0, |end| end + 1) } else { 0 };
    if let Some(end) = names_show(&text[group..], show).map(|end| group + end)
        && let Some(c) = BEHIND_SHOW.captures(&text[end..])
        && let Some(m) = c.get(1).or(c.get(2))
        && let Ok(n) = m.as_str().parse::<u32>()
        && !is_year(n)
    {
        let at = end + m.start()..end + m.end();
        let padded = m.len() > 1 && m.as_str().starts_with('0');
        if c.get(1).is_some() {
            out.episode = Some((n, n, at));
            out.bare = true;
        } else {
            out.unclear = Some(Doubt { n, at, leads: false, padded, joined: false });
        }
        return out;
    }
    let lead = LEAD.captures(text).and_then(|c| Some((c.get(1)?, c.get(2)?)));
    if let Some((m, after)) = lead
        && let Ok(n) = m.as_str().parse::<u32>()
        && !is_year(n)
    {
        let padded = m.len() > 1 && m.as_str().starts_with('0');
        let alone = after.as_str().trim().is_empty();
        // "01 - Title", "01. Title", "01" and nothing more; "12 Monkeys" is a name.
        let clear = !alone && !after.as_str().starts_with('-') || padded || after.end() == text.len();
        if clear && m.len() < 4 {
            out.episode = Some((n, n, m.range()));
            out.bare = true;
        } else {
            out.unclear = Some(Doubt { n, at: m.range(), leads: true, padded, joined: false });
        }
        return out;
    }
    if let Some(m) = TRAIL.captures(text).and_then(|c| c.get(1))
        && let Ok(n) = m.as_str().parse::<u32>()
        && !is_year(n)
        && !is_no_episode(&text[..m.start()])
    {
        let padded = m.len() > 1 && m.as_str().starts_with('0');
        let figure = |b: &str| b.ends_with(|c: char| c.is_ascii_digit());
        let before = &text[..m.start()];
        let joined = before.strip_suffix(['.', ',']).is_some_and(figure)
            || before.trim_end().strip_suffix(['-', '–', '~', '+', '&']).is_some_and(|b| figure(b.trim_end()));
        out.unclear = Some(Doubt { n, at: m.range(), leads: false, padded, joined });
    }
    out
}

/// What the words for an episode say.
enum ByWord {
    None,
    Episode(u32, u32, Range<usize>),
    Unclear(u32, Range<usize>),
    /// How many there are, or several that are not one after another: none of this file.
    Count,
}

/// "episode 5", «серии 5-6», «5 серия» in a text without its season. With a number on both sides of the
/// word («Метод 2 серия 5», «5 серия 10 негритят») the one is taken that can only be the episode's.
fn by_word(text: &str, show: &[String]) -> ByWord {
    let several = |re: &Regex| re.is_match(text) && only(re, text, 2).is_none();
    if several(&WORD_FIRST) || several(&NUMBER_FIRST) {
        return ByWord::Count;
    }
    let after = only(&WORD_FIRST, text, 2).and_then(|c| {
        let (whole, a) = (c.get(1)?.range(), c.get(2)?);
        let first = a.as_str().parse().ok()?;
        let one = (first, first, whole.start..a.end());
        let Some(b) = c.get(3) else { return Some((one, a, false)) };
        let last: u32 = b.as_str().parse().ok()?;
        let rest = &text[whole.end..];
        let said = SEVERAL.is_match(c.get(1)?.as_str());
        let spaced = text[a.end()..b.start()].contains(' ');
        if (said || !spaced) && is_range(first, last, said, ends(rest)) {
            return Some(((first, last, whole), a, false));
        }
        // "episode 5 - 10" may be six of them, or the title is "10". «выпуск 201-210» is a pack.
        let doubt = match spaced {
            true => last > first && !rest.contains(char::is_alphanumeric),
            false => matches!(until(first, last, said, rest), Until::Pack),
        };
        Some((one, a, doubt))
    });
    // «201-210 выпуск»: many in one file.
    let mut is_pack = false;
    let before = only(&NUMBER_FIRST, text, 2).and_then(|c| {
        let whole = c.get(1)?.range();
        let (a, b) = (c.get(2)?, c.get(3));
        let first: u32 = a.as_str().parse().ok()?;
        let count = COUNT.is_match(&text[whole.clone()]);
        let Some(b) = b else { return (!count).then_some(((first, first, whole), a, !c[4].is_empty())) };
        let last: u32 = b.as_str().parse().ok()?;
        let spaced = text[a.end()..b.start()].contains(' ');
        let said = SEVERAL.is_match(&text[whole.clone()]);
        if (said || !spaced) && is_range(first, last, said, true) {
            return Some(((first, last, whole), a, true));
        }
        if last > first && (said || !spaced) {
            is_pack = true;
            return Some(((first, last, whole), a, true));
        }
        // "Name 2 - 05 серия": the 2 is the name's.
        Some(((last, last, b.start()..whole.end), b, !c[4].is_empty()))
    });
    if is_pack && let Some(((first, _, at), ..)) = before {
        return ByWord::Unclear(first, at);
    }
    let padded = |m: &regex::Match| m.len() > 1 && m.as_str().starts_with('0');
    // «05 серия (2020)»: the year is nobody's number.
    let after = match after {
        Some(((n, ..), ..)) if is_year(n) && before.is_some() => None,
        Some(((n, _, at), a, _)) if is_year(n) => Some(((n, n, at), a, true)),
        after => after,
    };
    match (before, after) {
        (None, None) if NUMBER_FIRST.is_match(text) => ByWord::Count,
        (None, None) => ByWord::None,
        (Some(((first, last, at), ..)), None) => ByWord::Episode(first, last, at),
        (None, Some(((first, last, at), _, doubt))) => match doubt {
            true => ByWord::Unclear(first, at),
            false => ByWord::Episode(first, last, at),
        },
        (Some((b, number, ordinal)), Some((a, other, _))) => {
            let front = &text[..number.start()];
            let named = names_show(text, show).is_some_and(|end| end >= number.end());
            let alone = !front.contains(char::is_alphanumeric) || front.trim_end().ends_with([',', '(', '[']);
            let is_before = !named && (alone || ordinal || padded(&number));
            let is_after = named || padded(&other) || ends_after(&text[a.2.end..]);
            match (is_before, is_after) {
                (true, false) => ByWord::Episode(b.0, b.1, b.2),
                (false, true) => ByWord::Episode(a.0, a.1, a.2),
                _ => ByWord::Unclear(a.0, a.2),
            }
        }
    }
}

/// Behind the number is the end, a bracket or a separator (a dot is one too), and not the word it counts.
fn ends_after(after: &str) -> bool {
    let after = after.trim_start_matches(' ');
    !after.starts_with(char::is_alphanumeric) || QUALITY.captures(after).and_then(|c| c.get(1)).is_some_and(|m| m.start() == 0)
}

/// What the names of one folder say together: "Name 01" to "Name 12", "1 Title" to "9 Title".
/// `reads`: of its episodes. Films are not numbered with a 0,
/// nor one by one from the front.
pub(super) fn agree(reads: &mut [(&str, &mut Read)]) {
    let mut groups: HashMap<Option<String>, Vec<usize>> = HashMap::new();
    for (i, (stem, read)) in reads.iter().enumerate() {
        if let Some(d) = read.unclear.as_ref().filter(|d| !d.joined) {
            let key = (!d.leads).then(|| stem[..d.at.start].to_lowercase());
            groups.entry(key).or_default().push(i);
        }
    }
    for (key, list) in groups {
        let doubts = || list.iter().filter_map(|i| reads[*i].1.unclear.as_ref());
        let mut numbers: Vec<u32> = doubts().map(|d| d.n).collect();
        numbers.sort_unstable();
        let apart = numbers.windows(2).all(|w| w[0] != w[1]);
        let in_a_row = numbers.windows(2).all(|w| w[0] + 1 == w[1]);
        let clear = match key {
            Some(_) => apart && numbers.len() > 1 && doubts().any(|d| d.padded),
            None => {
                let all = list.len() == reads.len() || doubts().any(|d| d.padded);
                in_a_row && numbers.len() > 2 && all
            }
        };
        if clear {
            for i in list {
                let read = &mut *reads[i].1;
                read.episode = read.unclear.take().map(|d| (d.n, d.n, d.at));
                read.bare = true;
            }
        }
    }

    // "01. Alien (1979)": the places of films in a box, or on a list.
    let is_film = |(stem, read): &(&str, &mut Read)| {
        read.bare && read.episode.as_ref().is_some_and(|(.., at)| FILM.is_match(&stem[at.end..]))
    };
    let films = reads.iter().filter(|r| is_film(r)).count();
    if films * 2 > reads.len() {
        reads.iter_mut().filter(|(_, read)| read.bare).for_each(|(_, read)| read.doubt());
    }
}

/// The episodes of one folder, by the season it says (else the torrent's).
pub(super) type OfSeason<'a, 'b> = (Option<u32>, Vec<(&'a str, &'b mut Read)>);

/// "Season 1/101 - Pilot" is the first of the first, or the hundred and first. The whole torrent is
/// numbered in one way: every number of every season has to begin with that season, else none is taken so.
pub(super) fn three_figures(folders: &mut [OfSeason]) {
    let bare = |r: &Read| r.episode.as_ref().filter(|(a, b, _)| r.bare && a == b).map(|(n, ..)| *n);
    let begins = |season: u32, n: u32| n / 100 == season && !n.is_multiple_of(100);
    let mut seasons: Vec<(u32, &mut Vec<(&str, &mut Read)>)> =
        folders.iter_mut().filter_map(|(season, reads)| Some(((*season).filter(|s| *s > 0)?, reads))).collect();
    let (mut fit, mut others, mut unnumbered) = (0, Vec::<u32>::new(), false);
    for (season, reads) in &seasons {
        let begun = reads.iter().any(|(_, r)| bare(r).is_some_and(|n| begins(*season, n)));
        for (_, read) in reads.iter() {
            match bare(read) {
                Some(n) if begins(*season, n) => fit += 1,
                Some(n) => others.push(n),
                // Beside such numbers only; elsewhere it says nothing of them.
                None => unnumbered |= begun,
            }
        }
    }
    if fit == 0 {
        return;
    }
    let all = others.is_empty() && !unnumbered && fit > 1;
    // Counted through: "099, 100, 101" in one season, or season 2 goes on where season 1 ends ("101, 102" and "103").
    let mut last: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    for (season, reads) in &seasons {
        for n in reads.iter().filter_map(|(_, r)| bare(r)) {
            let (from, to) = last.entry(*season).or_insert((n, n));
            (*from, *to) = ((*from).min(n), (*to).max(n));
        }
    }
    let ends: Vec<(u32, u32)> = last.into_values().collect();
    let goes_on = others.iter().any(|n| *n >= 100) && ends.len() > 1 && ends.windows(2).all(|w| w[0].1 < w[1].0);
    for (season, reads) in &mut seasons {
        let from_the_front = reads.iter().any(|(_, r)| bare(r).is_some_and(|n| n < 100));
        for (_, read) in reads.iter_mut() {
            let Some(n) = bare(read).filter(|n| begins(*season, *n)) else { continue };
            if all {
                read.episode = read.episode.take().map(|(.., at)| (n % 100, n % 100, at));
            } else if !goes_on && !from_the_front {
                read.doubt();
            }
        }
    }
}

/// The files of one folder, in a torrent that is of no videos. "01 - Intro" is a track and not the first episode:
/// only a name that says so itself is of one, whatever lies beside it and whatever its folder is called. A
/// word is not enough where most of the names have none: a song may be called "Episode 3".
pub(super) fn tracks(reads: &mut [&mut Read]) {
    let said = reads.iter().filter(|r| r.said != Said::Not).count();
    let least = if said * 2 >= reads.len() { Said::InWords } else { Said::Exactly };
    for read in reads.iter_mut().filter(|r| r.said < least) {
        read.forget_number();
    }
}

impl Read {
    pub(super) fn forget_number(&mut self) {
        (self.season, self.episode, self.unclear, self.bare) = (None, None, None, false);
    }

    /// The first and the last number that is its episode's, or may be.
    pub(super) fn numbers(&self) -> Option<(u32, u32)> {
        let found = self.episode.as_ref().map(|(first, last, _)| (*first, *last));
        found.or(self.unclear.as_ref().map(|d| (d.n, d.n)))
    }

    fn pack(&mut self, n: u32, at: Range<usize>) {
        self.unclear = Some(Doubt { n, at, leads: false, padded: false, joined: true });
    }

    /// Its number may be something else after all.
    fn doubt(&mut self) {
        if let Some((n, _, at)) = self.episode.take() {
            self.unclear = Some(Doubt { n, at, leads: false, padded: false, joined: true });
        }
    }
}

/// The words of `text` and where each stands.
fn places(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut from = 0;
    std::iter::from_fn(move || {
        let start = from + text[from..].find(char::is_alphanumeric)?;
        let end = text[start..].find(|c: char| !c.is_alphanumeric()).map_or(text.len(), |e| start + e);
        from = end;
        Some(start..end)
    })
}

/// How far `text` goes on with the words of the show; None when it begins otherwise.
fn names_show(text: &str, show: &[String]) -> Option<usize> {
    let mut at = places(text);
    let mut end = 0;
    for word in show {
        let place = at.next()?;
        if text[place.clone()].to_lowercase() != *word {
            return None;
        }
        end = place.end;
    }
    (end > 0).then_some(end)
}

const GAPS: [char; 6] = ['-', '–', '—', '_', ',', ';'];

/// Without the separators around it, what closes a bracket opened before it and what opens one that
/// ends behind it. None when nothing of a name is left.
fn trim(text: &str, range: Range<usize>, dotted: bool) -> Option<Range<usize>> {
    let part = &text[range.clone()];
    if !part.contains(char::is_alphanumeric) {
        return None;
    }
    let gap = |c: char| c.is_whitespace() || GAPS.contains(&c);
    let left = part.trim_start_matches(|c| gap(c) || matches!(c, '.' | ':' | ')' | ']' | '}'));
    let mut end = left.trim_end_matches(|c| gap(c) || matches!(c, '(' | '[' | '{') || dotted && c == '.');
    if !end.ends_with("..") {
        end = end.strip_suffix('.').unwrap_or(end);
    }
    for (open, close) in [('(', ')'), ('[', ']')] {
        if !end.contains(open) {
            end = end.strip_suffix(close).unwrap_or(end);
        }
    }
    let start = range.end - left.len();
    Some(start..start + end.len())
}

/// The parts of a file: `read` of its name, whose ending begins at `stem`, and what its folders, or
/// the torrent, say of the season. `show`: its words. `shared`: the names of several episodes begin
/// like this one up to its number.
pub(super) fn parts(path: &[String], stem: usize, read: &Read, show: &[String], shared: bool) -> Parts {
    let name = path.last().map_or("", String::as_str);
    let stem_text = &name[..stem];
    let folders = &path[..path.len().saturating_sub(1)];
    let span = |r: Range<usize>| Span::new(At::Name, r);
    let mut out = Parts { date: read.date.clone().map(span), ..Parts::default() };
    out.season = match &read.season {
        Some((n, at)) => Some(Season { n: *n, span: span(at.clone()) }),
        None => folders.iter().enumerate().rev().find_map(|(depth, folder)| {
            let (n, at) = season_of_folder(folder)?;
            Some(Season { n, span: Span::new(At::Folder(depth as u16), at) })
        }),
    };
    let explicit = read.season.is_some() && read.episode.is_some();
    out.episode = match (&read.episode, &read.unclear) {
        _ if !explicit && folders.iter().any(|f| is_extra(f)) => Episode::None,
        (Some((first, last, at)), _) => Episode::Found { first: *first, last: *last, span: span(at.clone()) },
        (None, Some(d)) => Episode::Unclear { n: d.n, span: span(d.at.clone()) },
        (None, None) => Episode::None,
    };

    // What is not a part is the rest.
    let dotted = !stem_text.contains(' ');
    let mut taken: Vec<Range<usize>> = Vec::new();
    taken.extend(read.season.iter().map(|(_, at)| at.clone()));
    taken.extend(read.episode.iter().map(|(.., at)| at.clone()));
    let first = taken.iter().map(|t| t.start).min();
    let before = &stem_text[..first.unwrap_or(stem)];
    // Who made it stands before the name.
    let group = match before.starts_with('[') {
        true => before.find(']').map_or(0, |end| end + 1),
        false => 0,
    };
    let named = names_show(&before[group..], show).map(|end| group + end);
    if first.is_some() && shared {
        taken.push(0..before.len());
        let whole = named.map_or(0..before.len(), |end| group..end);
        out.show = trim(stem_text, whole, dotted).map(span);
    } else if let Some(end) = named {
        taken.push(0..end);
        out.show = trim(stem_text, group..end, dotted).map(span);
    }
    // "01 - Name - Title".
    let last = taken.iter().map(|t| t.end).max().unwrap_or(0);
    if out.show.is_none()
        && let Some(end) = names_show(&stem_text[last..], show)
        && let after = stem_text[last + end..].trim_start()
        && (after.is_empty() || after.starts_with(GAPS))
    {
        out.show = trim(stem_text, last..last + end, dotted).map(span);
        taken.push(last..last + end);
    }
    taken.sort_by_key(|t| t.start);
    let mut from = 0;
    let mut gaps = Vec::new();
    for t in taken.iter().cloned().chain(std::iter::once(stem..stem)) {
        if t.start > from {
            gaps.extend(trim(stem_text, from..t.start, dotted));
        }
        from = from.max(t.end);
    }
    let main = first.and_then(|f| gaps.iter().find(|g| g.start > f)).or(gaps.first()).cloned();
    out.title = main.and_then(|gap| title(stem_text, gap, read, dotted)).map(span);
    for (place, gap) in out.rest.iter_mut().zip(gaps) {
        *place = Some(span(gap));
    }
    out
}

/// The rest without the date at one of its ends and without the marks of the quality.
fn title(stem: &str, gap: Range<usize>, read: &Read, dotted: bool) -> Option<Range<usize>> {
    let (mut start, mut end) = (gap.start, gap.end);
    if let Some(date) = read.date.as_ref().filter(|d| d.start >= start && d.end <= end) {
        match stem[start..date.start].contains(char::is_alphanumeric) {
            true => end = date.start,
            false => start = date.end,
        }
    }
    if let Some(quality) = read.quality {
        end = end.min(quality);
    }
    trim(stem, start..end.max(start), dotted)
}

/// The name of the show in the name of a torrent or a folder.
pub(super) fn show_of(name: &str) -> String {
    let ending = if has_ending(name, VIDEO) { ending_at(name) } else { name.len() };
    let name = &name[..ending];
    let release = release::parse(name);
    // "Area 51" is no version of a program.
    let show = match release.kind {
        release::Kind::Version => release::tidy(name),
        _ if release.name.is_empty() => release::tidy(name),
        _ => release.name,
    };
    clean(&SPAN.replace(&show, ""))
}

/// "One Piece 1001-1003": how many the torrent has. `numbers`: the first and the last episode of its files,
/// for a name may end so by itself. Two years are none.
pub(super) fn without_range(show: &str, numbers: impl FnOnce(&str) -> Option<(u32, u32)>) -> &str {
    let Some(c) = RANGE.captures(show) else { return show };
    let (Some(first), Some(last)) = (number(&c, 1), number(&c, 2)) else { return show };
    let name = &show[..c.get(0).map_or(show.len(), |m| m.start())];
    let is_name = name.contains(char::is_alphanumeric) && first < last && !(is_year(first) && is_year(last));
    match is_name && numbers(name) == Some((first, last)) {
        true => name.trim_end_matches(|c: char| c.is_whitespace() || GAPS.contains(&c)),
        false => show,
    }
}

/// "Kaze no Umi S2" is the second season of "Kaze no Umi": the season has its own place in a name.
pub(super) fn without_season(show: &str) -> &str {
    let is_word = |text: &str| text.contains(char::is_alphanumeric);
    match season_in(show, false) {
        Some((_, at)) if is_word(&show[..at.start]) && !is_word(&show[at.end..]) => {
            show[..at.start].trim_end_matches(|c: char| c.is_whitespace() || "-–—,.:/([".contains(c))
        }
        _ => show,
    }
}

/// Without what no name of a file can have.
fn clean(name: &str) -> String {
    let name = name.replace(|c: char| "\\/:*?\"<>|".contains(c) || c.is_control(), " ");
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.trim_end_matches(['.', ' ']).to_owned()
}

pub(super) fn show_words(show: &str) -> Vec<String> {
    words(show)
}
