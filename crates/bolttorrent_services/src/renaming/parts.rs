//! What the name of a file says: which season and episode it is, its date, its title, and what is left.
//! The patterns are those of `release` as far as it has them. A number that could be something else
//! (a part, a year, "12 Monkeys") is `Episode::Unclear` and never a guess.

use std::{collections::HashMap, ops::Range, sync::LazyLock};

use regex::{Captures, Regex};

use super::{At, Episode, Kind, Parts, Season, Span};
use crate::release::{
    self, CROSS, DATE, ENDS, EPISODE, EPISODE_WORD, L, NUMBER, R, SEASON, SEASON_WORD, number, re, words,
};

/// "ep 5", "E05", "эп. 5", "#5": what `EPISODE_WORD` has no word for.
static SHORT: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}((e|(?:eps?|эп|сер|вып)[^\p{{L}}\p{{N}}]{{0,2}}|[#№]\s?)(\d{{1,4}})(?:(?:-|-?ep?)(\d{{1,4}}))?(?:v\d)?){R}"
    ))
});
/// "Special 2", «Спецвыпуск 2».
static SPECIAL: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(r"(?i){L}((?:specials?|спецвыпуски?|спешлы?|спэшлы?)[^\p{{L}}\p{{N}}]{{0,3}}(\d{{1,3}})){R}"))
});
/// "S2" and "S02" as a whole word; `SEASON` reads two figures and more.
static SEASON_SHORT: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}(s(\d)){R}")));
/// "5 of 12", «05 из 12».
static OF: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"(?i){L}((\d{{1,3}})\s?(?:из|of)\s?(\d{{1,3}})){R}")));
/// "Name - 05 - Title".
static BETWEEN: LazyLock<Regex> = LazyLock::new(|| re(r"\s[-–—]\s(\d{2,4})(?:v\d)?\s[-–—]\s"));
/// "[Group][Name][05][1080p]".
static BRACKET: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\[(\d{2,3})(?:v\d)?(?:\s?(?:end|fin))?\]"));
/// A number the name begins with, and what follows it.
static LEAD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(\d{1,4})(?:v\d)?(\s*$|\s+[-–—]\s|\s*\)|\.\s|\.\p{L}|\s*_|-\p{L}|\s)"));
/// One it ends with, before the brackets.
static TRAIL: LazyLock<Regex> = LazyLock::new(|| re(r"[^\p{L}\p{N}](\d{1,4})(?:v\d)?\s*(?:$|[\[(])"));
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
/// One episode is meant by this word, not several: "episode 5 - 10 best" is no 5 to 10.
static ONE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:episode|сери[яю]|эпизод|выпуск)(?:[^\p{L}]|$)"));
/// How many there are, and not which: «10 серий», "8 episodes".
static COUNT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^\d+\s?(?:серий|серии|эпизоды|выпуски|episodes)$"));
/// Marks of the quality that end a name by themselves.
static QUALITY: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}({}){R}", ENDS.join("|"))));
static SPECIALS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^\s*(?:specials?|special episodes?|спецвыпуски?|спешлы?|спэшлы?|season 0+|s0+)\s*$")
});
static EXTRAS: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i){L}(?:extras?|bonus(?:es)?|featurettes?|trailers?|behind the scenes|interviews?|deleted scenes|ova|oad|nc ?op\d*|nc ?ed\d*|creditless|бонусы?|дополнительн\p{{L}}*|трейлеры?|интервью){R}"
    ))
});
static SAMPLE: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"(?i){L}(?:sample|proof|сэмпл){R}")));
/// How many episodes a torrent has, behind the name: "(01-28)".
static SPAN: LazyLock<Regex> =
    LazyLock::new(|| re(r"\s*[\[(]\s*\d{1,3}\s?[-–~]\s?\d{1,4}\s*[\])]\s*$"));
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

/// `with_video`: the torrent has a video. In one without, what sounds is the episodes.
pub(super) fn kind(path: &[String], with_video: bool) -> Kind {
    let Some((name, folders)) = path.split_last() else { return Kind::Other };
    let sample = |s: &String| SAMPLE.is_match(s);
    if has_ending(name, PICTURE) {
        Kind::Picture
    } else if (has_ending(name, VIDEO) || has_ending(name, COMPANION))
        && (sample(name) || folders.last().is_some_and(sample))
    {
        Kind::Sample
    } else if has_ending(name, VIDEO) || !with_video && has_ending(name, AUDIO) {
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

/// The figures of a range behind the season make it no season of one file: "Season 1-3".
fn one_season(text: &str, c: &Captures) -> Option<(u32, Range<usize>)> {
    let whole = c.get(1)?;
    let after = text[whole.end()..].trim_start();
    let many = after.strip_prefix(['-', '–', '+', ',']).is_some_and(|a| {
        a.trim_start().trim_start_matches(['s', 'S']).starts_with(|c: char| c.is_ascii_digit())
    });
    let n = number(c, 2).or_else(|| number(c, 3))?;
    (!many || !text[whole.end()..].starts_with(['-', '–', '+', ','])).then_some((n, whole.range()))
}

/// The season `text` names, and where.
pub(super) fn season_in(text: &str) -> Option<(u32, Range<usize>)> {
    let mut from = 0;
    while let Some(c) = SEASON_WORD.captures_at(text, from) {
        // «серия 3 сезон 2»: the 3 is the episode's.
        if let Some(figures) = c.get(3)
            && COUNTED.is_match(&text[..figures.start()])
        {
            from = figures.end();
            continue;
        }
        return one_season(text, &c);
    }
    if let Some(c) = SEASON.captures(text) {
        if c.get(3).is_some() {
            return None;
        }
        return Some((number(&c, 2)?, c.get(1)?.range()));
    }
    let c = SEASON_SHORT.captures(text)?;
    Some((number(&c, 2)?, c.get(1)?.range()))
}

/// The season of a folder: the specials are 0.
pub(super) fn season_of_folder(name: &str) -> Option<(u32, Range<usize>)> {
    if SPECIALS.is_match(name) { Some((0, 0..name.len())) } else { season_in(name) }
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

/// What one name says, before it is compared with the others.
#[derive(Default)]
pub(super) struct Read {
    pub season: Option<(u32, Range<usize>)>,
    pub episode: Option<(u32, u32, Range<usize>)>,
    pub unclear: Option<Doubt>,
    pub date: Option<Range<usize>>,
    /// The quality's marks begin here.
    pub quality: Option<usize>,
}

/// A number that may be the episode's: the names beside it can say so.
pub(super) struct Doubt {
    n: u32,
    at: Range<usize>,
    /// The name begins with it.
    leads: bool,
    padded: bool,
}

/// Several numbers of episodes that are not the same: none is taken.
fn only<'t>(re: &Regex, text: &'t str, group: usize) -> Option<Captures<'t>> {
    let mut all = re.captures_iter(text);
    let first = all.next()?;
    let same = |c: &Captures| c.get(group).map(|m| m.as_str().parse::<u32>().ok());
    let n = same(&first);
    all.all(|c| same(&c) == n).then_some(first)
}

/// `stem`: a name without its ending.
pub(super) fn read(stem: &str) -> Read {
    let mut out = Read::default();
    let mut text = stem.replace('_', " ");
    // What has no figure has no number, and needs none of the patterns.
    if !stem.bytes().any(|b| b.is_ascii_digit()) {
        return out;
    }
    let mut from = 0;
    while let Some(m) = DATE.captures_at(&text, from).and_then(|c| c.get(1)) {
        let range = m.range();
        from = range.end;
        out.date.get_or_insert(range.clone());
        blank(&mut text, range);
    }
    out.quality = QUALITY.captures(&text).and_then(|c| c.get(1)).map(|m| m.start());

    if let Some(c) = EPISODE.captures(&text) {
        let (whole, first) = (c.get(1).unwrap(), number(&c, 3).unwrap_or(0));
        let last = number(&c, 4).filter(|l| *l > first && *l < first + 200);
        // "S01E05-2024": the year is no episode.
        let end = if last.is_none() && c.get(4).is_some() { c.get(3).unwrap().end() } else { whole.end() };
        out.season = number(&c, 2).map(|s| (s, whole.start()..end));
        out.episode = Some((first, last.unwrap_or(first), whole.start()..end));
        return out;
    }
    if let Some(c) = CROSS.captures(&text) {
        let (whole, first) = (c.get(1).unwrap(), number(&c, 3).unwrap_or(0));
        let last = number(&c, 4).filter(|l| *l > first).unwrap_or(first);
        out.season = number(&c, 2).map(|s| (s, whole.range()));
        out.episode = Some((first, last, whole.range()));
        return out;
    }
    if let Some(c) = only(&SPECIAL, &text, 2) {
        let (whole, n) = (c.get(1).unwrap().range(), number(&c, 2).unwrap_or(0));
        out.season = Some((0, whole.clone()));
        out.episode = Some((n, n, whole));
        return out;
    }
    out.season = season_in(&text);
    if let Some((_, at)) = &out.season {
        blank(&mut text, at.clone());
    }
    if EPISODE_WORD.is_match(&text) {
        out.episode = by_word(&text);
        return out;
    }
    if let Some(c) = only(&SHORT, &text, 3).filter(|c| !is_extra(&text[..c.get(1).unwrap().start()])) {
        let (whole, first) = (c.get(1).unwrap(), c.get(3).unwrap());
        // "Plan E 5", "e2": a letter alone needs two figures.
        if !(c[2].eq_ignore_ascii_case("e") && first.len() < 2)
            && let Some(n) = number(&c, 3)
        {
            let last = number(&c, 4).filter(|l| *l > n && *l < n + 200).unwrap_or(n);
            out.episode = Some((n, last, whole.range()));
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
    let plain = |re: &Regex| {
        let c = re.captures_iter(text).find(|c| number(c, 1).is_some_and(|n| !is_year(n)))?;
        let (n, m) = (number(&c, 1)?, c.get(1)?);
        // "05v2": the second try at it.
        let more = text[m.end()..].strip_prefix(['v', 'V']).is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()));
        let end = m.end() + if more { 2 } else { 0 };
        (!is_no_episode(&text[..m.start()])).then(|| (n, n, m.start()..end))
    };
    let resolution = |n: u32| matches!(n, 360 | 480 | 540 | 576 | 720);
    out.episode = plain(&NUMBER)
        .or_else(|| plain(&BETWEEN))
        .or_else(|| plain(&BRACKET).filter(|(n, ..)| !resolution(*n)));
    if out.episode.is_some() {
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
        } else {
            out.unclear = Some(Doubt { n, at: m.range(), leads: true, padded });
        }
        return out;
    }
    if let Some(m) = TRAIL.captures(text).and_then(|c| c.get(1))
        && let Ok(n) = m.as_str().parse::<u32>()
        && !is_year(n)
        && !is_no_episode(&text[..m.start()])
    {
        let padded = m.len() > 1 && m.as_str().starts_with('0');
        out.unclear = Some(Doubt { n, at: m.range(), leads: false, padded });
    }
    out
}

/// "episode 5", "серии 5-6", "5 серия" in a text without its season.
fn by_word(text: &str) -> Option<(u32, u32, Range<usize>)> {
    let c = only(&EPISODE_WORD, text, 2)?;
    let whole = c.get(1)?;
    if COUNT.is_match(whole.as_str()) {
        return None;
    }
    let (a, b) = match c.get(2) {
        Some(a) => (a, c.get(3)),
        None => (c.get(4)?, c.get(5)),
    };
    let before = c.get(2).is_none();
    let first = a.as_str().parse().ok()?;
    let Some(b) = b else { return Some((first, first, whole.range())) };
    let last: u32 = b.as_str().parse().ok()?;
    let spaced = text[a.end()..b.start()].contains(' ');
    if spaced && ONE.is_match(whole.as_str()) {
        // "Name 2 - 05 серия": the 2 is the name's.
        if before {
            return Some((last, last, b.start()..whole.end()));
        }
        // "episode 5 - 10 best" names one; "episode 5 - 10" may mean six of them.
        let more = text[whole.end()..].chars().any(char::is_alphanumeric);
        return more.then(|| (first, first, whole.start()..a.end()));
    }
    if last > first && last < first + 200 {
        return Some((first, last, whole.range()));
    }
    Some((first, first, if before { whole.range() } else { whole.start()..a.end() }))
}

/// What the names of one folder say together: "Name 01" to "Name 12", "1 Title" to "9 Title".
/// `reads`: of its episodes. Films are not numbered with a 0, nor one by one from the front.
pub(super) fn agree(reads: &mut [(&str, &mut Read)]) {
    let mut groups: HashMap<Option<String>, Vec<usize>> = HashMap::new();
    for (i, (stem, read)) in reads.iter().enumerate() {
        if let Some(d) = &read.unclear {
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
            }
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
    let end = left.trim_end_matches(|c| gap(c) || matches!(c, '(' | '[' | '{') || dotted && c == '.');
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

/// Without what no name of a file can have.
fn clean(name: &str) -> String {
    let name = name.replace(|c: char| "\\/:*?\"<>|".contains(c) || c.is_control(), " ");
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.trim_end_matches(['.', ' ']).to_owned()
}

pub(super) fn show_words(show: &str) -> Vec<String> {
    words(show)
}
