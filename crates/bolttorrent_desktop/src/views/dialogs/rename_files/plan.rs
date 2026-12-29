//! What the window shows of a rename, without the window: the new name of every file and the few questions that are left.
//! It is the one place that calls `bolttorrent_services::renaming`.
//!
//! `Reading` reads the names of the torrent once, `Want` is what the person chose, `work` makes an `Outcome` of the two. It is asked
//! again at each key and may run on another thread.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashMap},
};

use bolttorrent_core::disk::{NameFault, name_fault};
use bolttorrent_services::renaming::{
    At, Choice, Episode, How, Parts, PatternFault, Renaming, Span, Why,
};

use crate::{alphabet::cmp_names, api::FileRow, i18n::Lc};

/// "Short": the episode and its title.
pub const SHORT_PATTERN: &str = "S{season:2}E{episode:2} - {title}.{ext}";
/// More questions of one kind than this are not asked one by one: the table has the rest.
const ASKED: usize = 6;

pub struct File {
    pub index: u32,
    pub path: Vec<String>,
    pub length: u64,
    /// A sample, a picture, a description: not touched unless it is ticked.
    pub extra: bool,
    /// Of subtitles and sound tracks: the video they are named after, by its place in the list.
    pub video: Option<usize>,
    /// Of a video: those.
    pub mates: Vec<usize>,
}

impl File {
    pub fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }

    /// Where its ending begins, the dot included.
    pub fn stem(&self) -> usize {
        self.name().rfind('.').filter(|dot| *dot > 0).unwrap_or(self.name().len())
    }

    pub fn ending(&self) -> &str {
        &self.name()[self.stem()..]
    }

    pub fn folder(&self) -> &[String] {
        &self.path[..self.path.len() - 1]
    }
}

/// The files of a torrent (or of one of its folders), read.
pub struct Reading {
    pub files: Vec<File>,
    /// The videos, folder by folder in the order of their numbers; then what is not touched.
    pub main: Vec<usize>,
    pub extra: Vec<usize>,
    /// Nothing here is an episode: a program, books, pictures, the tracks of an album, a film.
    pub no_episodes: bool,
    /// The place of each file in those two.
    place: Vec<usize>,
    name: String,
    suffix: String,
    reader: Renaming,
}

impl Reading {
    /// `folder`: only what is under it. `suffix`: what marks unfinished files.
    pub fn new(name: &str, rows: &[FileRow], folder: &[String], suffix: &str) -> Self {
        let mut files: Vec<File> = rows
            .iter()
            .filter(|r| r.path.len() > folder.len() && r.path.starts_with(folder))
            .map(|r| File {
                index: r.index,
                path: r.path.clone(),
                length: r.length,
                extra: false,
                video: None,
                mates: Vec::new(),
            })
            .collect();
        let reader = Renaming::new(name, files.iter().map(|f| (f.index as usize, f.path.clone())), suffix);
        let base = reader.plan(&Choice::default()).unwrap_or_default();
        for (file, line) in files.iter_mut().zip(&base) {
            file.extra = line.new.is_none() && left_out(line.why);
        }
        find_videos(&reader, &mut files);
        // In a folder as they are told, one without a number last.
        let in_turn = |at: usize| match base.get(at).map(|l| l.parts.episode) {
            Some(Episode::Found { first, .. }) => first,
            _ => u32::MAX,
        };
        let sorted = |extra: bool| {
            let mut of: Vec<usize> =
                (0..files.len()).filter(|i| files[*i].extra == extra && files[*i].video.is_none()).collect();
            of.sort_by(|a, b| by_folder(&files[*a], &files[*b]).then_with(|| in_turn(*a).cmp(&in_turn(*b))).then(a.cmp(b)));
            of
        };
        let (main, extra) = (sorted(false), sorted(true));
        let mut place = vec![0; files.len()];
        for (n, i) in main.iter().chain(&extra).enumerate() {
            place[*i] = n;
            files[*i].mates.iter().for_each(|m| place[*m] = n);
        }
        // Videos without a number may be a series all the same: that is a question. One of them alone is a film, and
        // a few beside more tracks are the clips of an album.
        let none = |at: &usize| base.get(*at).is_some_and(|l| l.why == Some(Why::NoNumber));
        let mut endings: BTreeMap<String, usize> = BTreeMap::new();
        main.iter().for_each(|at| *endings.entry(files[*at].ending().to_lowercase()).or_default() += 1);
        let tracks: usize = endings.iter().filter(|(ending, _)| is_sound(ending)).map(|(_, n)| n).sum();
        let no_episodes = main.iter().all(none) && (main.len() < 2 || tracks * 2 > main.len());
        let (name, suffix) = (name.to_owned(), suffix.to_owned());
        Self { files, main, extra, no_episodes, place, name, suffix, reader }
    }

    /// The file the example shows where there are no episodes: the largest of those most alike, and not the note beside a
    /// program or the clip beside an album. Of tracks the first.
    pub fn foremost(&self) -> Option<usize> {
        if self.main.is_empty() {
            return self.extra.iter().copied().max_by_key(|at| self.files[*at].length);
        }
        let alike = |at: usize| self.main.iter().filter(|i| self.files[**i].ending().eq_ignore_ascii_case(self.files[at].ending())).count();
        let most = self.main.iter().map(|at| alike(*at)).max()?;
        self.main.iter().copied().find(|at| alike(*at) == most)
    }

    /// The files names are for: all of them where there is no episode or track among them.
    pub fn named(&self) -> &[usize] {
        if self.main.is_empty() { &self.extra } else { &self.main }
    }

    /// Whether these are the names it was read from.
    pub fn is_of(&self, rows: &[FileRow], folder: &[String]) -> bool {
        let mut now = rows.iter().filter(|r| r.path.len() > folder.len() && r.path.starts_with(folder));
        self.files.iter().all(|f| now.next().is_some_and(|r| r.index == f.index && r.path == f.path))
            && now.next().is_none()
    }

    pub fn show(&self) -> &str {
        self.reader.show()
    }

    /// The text of a part, as it stands in the old name.
    pub fn text(&self, at: usize, span: &Span) -> &str {
        let file = &self.files[at];
        let of = match span.at {
            At::Name => file.name(),
            At::Folder(depth) => file.path.get(depth as usize).map_or("", String::as_str),
            At::Torrent => &self.name,
        };
        of.get(span.range()).unwrap_or("")
    }

    /// How many characters too long `name` is for file `at`, the longest of its subtitles counted in.
    pub fn too_long(&self, at: usize, name: &str) -> usize {
        let file = &self.files[at];
        let stem = name.strip_suffix(file.ending()).unwrap_or(name);
        let tails = file.mates.iter().map(|m| self.tail(at, *m)).chain([file.ending()]);
        let longest = tails.max_by_key(|t| t.len()).unwrap_or("");
        let whole: Vec<char> = stem.chars().collect();
        let fits = |n: usize| {
            let short: String = whole[..n].iter().chain(&longest.chars().collect::<Vec<_>>()).collect();
            name_fault(&short, &self.suffix) != Some(NameFault::TooLong)
        };
        // The most characters that fit.
        let (mut low, mut high) = (0, whole.len());
        while low < high {
            let mid = (low + high).div_ceil(2);
            if fits(mid) { low = mid } else { high = mid - 1 }
        }
        whole.len() - low
    }

    /// `name` cut at a word so that it fits, without its ending.
    pub fn shortened(&self, at: usize, name: &str) -> String {
        let stem = name.strip_suffix(self.files[at].ending()).unwrap_or(name);
        let over = self.too_long(at, name);
        if over == 0 {
            return stem.to_owned();
        }
        let mut room = stem.chars().count().saturating_sub(over + 1);
        loop {
            let cut: String = stem.chars().take(room).collect();
            let word = cut.rfind(char::is_whitespace).filter(|i| *i > cut.len() / 2).unwrap_or(cut.len());
            let short = format!("{}…", cut[..word].trim_end_matches([' ', ',', '.', '-', '–']));
            // Linux counts bytes, and the sign at the end has three.
            if room == 0 || self.too_long(at, &format!("{short}{}", self.files[at].ending())) == 0 {
                return short;
            }
            room -= 1;
        }
    }

    /// What of the name of file `at` is always in sight, in the old name as in the new: its ending, with the language of
    /// subtitles (".ru.srt"). A dot in the middle of a sentence begins none.
    pub fn kept(&self, at: usize) -> &str {
        let ending = self.files[at].ending();
        let tail = self.files[at].video.map_or(ending, |video| self.tail(video, at));
        [tail, ending].into_iter().find(|t| t.chars().count() <= 20).unwrap_or("")
    }

    /// What subtitles add to the name of their video.
    fn tail(&self, video: usize, mate: usize) -> &str {
        let (video, mate) = (&self.files[video], self.files[mate].name());
        let stem = &video.name()[..video.stem()];
        match mate.get(..stem.len()) {
            Some(same) if same.eq_ignore_ascii_case(stem) => &mate[stem.len()..],
            _ => &mate[mate.rfind('.').unwrap_or(mate.len())..],
        }
    }

    /// The names of files whose numbers were told by the person: each is read as if it began with them.
    fn numbered(&self, choice: &Choice, numbers: &BTreeMap<usize, Number>, lines: &[Row]) -> Vec<(usize, String)> {
        if numbers.is_empty() {
            return Vec::new();
        }
        let read = numbers.iter().map(|(at, n)| {
            let (file, parts) = (&self.files[*at], &lines[*at].parts);
            let season = n.season.unwrap_or_else(|| season_of(choice, parts));
            let mut gone: Vec<Span> = parts.season.map(|s| s.span).into_iter().chain(parts.show).collect();
            if let Episode::Found { span, .. } = parts.episode {
                gone.push(span);
            }
            gone.retain(|s| s.at == At::Name);
            gone.sort_by_key(|s| s.range().start);
            let (mut rest, mut from) = (String::new(), 0);
            let stem = file.stem();
            for span in gone {
                let r = span.range();
                if r.start >= from && r.end <= stem {
                    rest.push_str(&file.name()[from..r.start]);
                    from = r.end;
                }
            }
            rest.push_str(&file.name()[from..stem]);
            let rest = rest.trim_matches(|c: char| c.is_whitespace() || "-–—_.,".contains(c));
            let last = if n.last > n.first { format!("-E{:02}", n.last) } else { String::new() };
            let gap = if rest.is_empty() { "" } else { " - " };
            let name = format!("S{season:02}E{:02}{last}{gap}{rest}{}", n.first, file.ending());
            (*at, file.folder().iter().cloned().chain([name]).collect::<Vec<_>>())
        });
        let same = Choice {
            how: How::Auto { pattern: pattern_of(&choice.how).to_owned() },
            show: Some(choice.show.clone().unwrap_or_else(|| self.show().to_owned())),
            season: choice.season,
            ticked: numbers.keys().map(|at| (*at, true)).collect(),
            ..Choice::default()
        };
        let made = Renaming::new(&self.name, read, &self.suffix);
        let made = made.plan(&same).unwrap_or_default();
        made.iter()
            .map(|l| (l.index, l.new.clone().unwrap_or_else(|| l.old.to_owned())))
            .collect()
    }

    fn lines(&self, choice: &Choice, numbers: &BTreeMap<usize, Number>) -> Result<Vec<Row>, PatternFault> {
        let plan = |choice: &Choice| -> Result<Vec<Row>, PatternFault> {
            let lines = self.reader.plan(choice)?;
            Ok(lines
                .into_iter()
                .map(|l| Row {
                    by_hand: choice.typed.contains_key(&l.index),
                    new: l.new,
                    why: l.why,
                    parts: l.parts,
                    number: l.number,
                    same_number: l.same_number,
                })
                .collect())
        };
        let mut rows = plan(choice)?;
        let mut all = choice.clone();
        for (at, name) in self.numbered(choice, numbers, &rows) {
            all.typed.entry(self.files[at].index as usize).or_insert(name);
        }
        // What is not as "now" says is read as it would be without it.
        if let How::Mask { becomes, .. } = &choice.how
            && rows.iter().any(|r| r.why == Some(Why::NoMatch))
            && let Ok(alone) = plan(&Choice { how: How::Auto { pattern: becomes.clone() }, ..choice.clone() })
        {
            for (at, alone) in alone.into_iter().enumerate().filter(|(at, _)| rows[*at].why == Some(Why::NoMatch)) {
                if let Some(new) = alone.new.filter(|_| self.files[at].video.is_none()) {
                    all.typed.entry(self.files[at].index as usize).or_insert(new);
                }
            }
        }
        if all.typed.len() > choice.typed.len() {
            let by_hand: Vec<bool> = rows.iter().map(|r| r.by_hand).collect();
            rows = plan(&all)?;
            rows.iter_mut().zip(by_hand).for_each(|(r, by_hand)| r.by_hand = by_hand);
            numbers.keys().for_each(|at| rows[*at].by_hand = true);
        }
        Ok(rows)
    }
}

/// Which files are named after which: the engine tells it by what becomes of them when the videos are called "<0>", "<1>".
fn find_videos(reader: &Renaming, files: &mut [File]) {
    // With a video beside it, does a file of this ending go by the video's name?
    let mut follows: HashMap<String, bool> = HashMap::new();
    for f in files.iter().filter(|f| !f.extra) {
        follows.entry(f.ending().to_lowercase()).or_insert_with_key(|ending| {
            let pair = [(0, vec!["q.mkv".to_owned()]), (1, vec![format!("q.q{ending}")])];
            let named = Choice { typed: [(0, "w.mkv".to_owned())].into(), ..Choice::default() };
            let pair = Renaming::new("q", pair, "");
            pair.plan(&named).is_ok_and(|l| l[1].new.as_deref().is_some_and(|n| n.starts_with('w')))
        });
    }
    let is_mate = |f: &File| f.extra || follows[&f.ending().to_lowercase()];
    let mut named = Choice::default();
    for (at, f) in files.iter().enumerate().filter(|(_, f)| !is_mate(f)) {
        named.typed.insert(f.index as usize, format!("<{at}>{}", f.ending()));
    }
    let Ok(lines) = reader.plan(&named) else { return };
    let of = |new: &str| new.strip_prefix('<')?.split_once('>')?.0.parse::<usize>().ok();
    let found: Vec<(usize, usize)> = (lines.iter().enumerate())
        .filter(|(at, _)| is_mate(&files[*at]) && !files[*at].extra)
        .filter_map(|(at, l)| Some((at, of(l.new.as_deref()?)?)))
        .collect();
    for (mate, video) in found {
        files[mate].video = Some(video);
        files[video].mates.push(mate);
    }
}

/// Whether files with this ending are tracks: the engine takes the numbers of an album for no episodes, those of videos it does.
fn is_sound(ending: &str) -> bool {
    let two = ["01 - a", "02 - b"].map(|name| vec![format!("{name}{ending}")]);
    let lines = Renaming::new("q", two.into_iter().enumerate(), "");
    lines.plan(&Choice::default()).is_ok_and(|l| l.iter().all(|l| l.why == Some(Why::NoNumber)))
}

fn by_folder(a: &File, b: &File) -> Ordering {
    // What lies in no folder comes after the folders, as in the list of files.
    let folders = a.folder().is_empty().cmp(&b.folder().is_empty());
    let mut both = a.folder().iter().zip(b.folder());
    folders
        .then_with(|| both.find_map(|(a, b)| Some(cmp_names(a, b)).filter(|o| o.is_ne())).unwrap_or(Ordering::Equal))
        .then(a.path.len().cmp(&b.path.len()))
}

/// The number the person told of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Number {
    pub season: Option<u32>,
    pub first: u32,
    pub last: u32,
}

/// "Write the rule yourself", as it stands in the boxes: the parts by the names the window shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByHand {
    /// None: the program reads the names by itself.
    pub now: Option<String>,
    pub becomes: String,
    pub expression: bool,
}

/// What the person chose so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Want {
    pub choice: Choice,
    /// The example as it is being typed, with its ending. It becomes a part of `choice` once another thing is done.
    pub example: Option<(usize, String)>,
    pub numbers: BTreeMap<usize, Number>,
    pub by_hand: Option<ByHand>,
    /// Videos that may have the number another one has.
    pub left: BTreeSet<usize>,
    /// The questions the person did something about: they stay in sight, folded.
    pub answered: Vec<Card>,
}

/// What becomes of one file.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub new: Option<String>,
    pub why: Option<Why>,
    pub parts: Parts,
    /// The season and the episodes of its new name, and another video that has the same.
    pub number: Option<(u32, u32, u32)>,
    pub same_number: Option<usize>,
    /// Its name or its number is the person's.
    pub by_hand: bool,
}

/// The file is not touched, for whatever reason: not one of those that are about its number or its new name.
fn left_out(why: Option<Why>) -> bool {
    let of_name = matches!(
        why,
        Some(
            Why::Unchanged
                | Why::NoNumber
                | Why::Unclear(_)
                | Why::BelowOne
                | Why::NoMatch
                | Why::Meets(_)
                | Why::TooLong
                | Why::NotAllowed
                | Why::EndingLost
        )
    );
    why.is_some() && !of_name
}

impl Row {
    /// It is not touched, unless it is ticked.
    pub fn is_left(&self) -> bool {
        left_out(self.why)
    }

    /// It gets a new name with "Rename".
    pub fn goes(&self) -> bool {
        self.new.is_some() && self.why.is_none()
    }

    pub fn stops(&self) -> bool {
        self.why.is_some_and(Why::stops)
    }

    fn asks(&self) -> bool {
        matches!(self.why, Some(Why::NoNumber | Why::Unclear(_) | Why::BelowOne | Why::NoMatch))
    }
}

/// The season a file is of in its new name.
pub fn season_of(choice: &Choice, parts: &Parts) -> u32 {
    let found = parts.season.map(|s| s.n);
    let another = choice.seasons.get(&found).and_then(|s| s.season);
    another.or(found).unwrap_or(choice.season)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// The names are without the number of the episode, and many of them meet.
    NumberLeftOut,
    /// There is nothing to number (`Reading::no_episodes`).
    NoEpisodes,
    /// No name has a number.
    NoNumbers,
    /// Which episode is it?
    Number,
    /// One number in several folders.
    Alike,
    /// One number in one folder, under names that differ.
    Twice,
    /// These would get one name.
    Same,
    Long,
    NotAllowed,
}

/// One question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub kind: Kind,
    /// By their places in the list, never empty.
    pub files: Vec<usize>,
}

impl Card {
    pub fn meets(&self, other: &[usize]) -> bool {
        self.files.iter().any(|f| other.contains(f))
    }
}

/// Which of the two boxes a mistake is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub in_now: bool,
    pub what: PatternFault,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// `Want::choice` with what the example has taught.
    pub choice: Choice,
    /// The example did not tell how to name the others.
    pub alone: bool,
    /// The example taught something: "Write the rule yourself" is out of date.
    pub learned: bool,
    /// One for each file, in the list's order. Empty with a `fault`.
    pub rows: Vec<Row>,
    pub fault: Option<Fault>,
    /// With "now" written by hand: how many names are like it.
    pub fits: Option<usize>,
    /// The questions that are open, and those that were answered.
    pub cards: Vec<(Card, bool)>,
    /// Files without a number there is no card for.
    pub more: usize,
    /// How many files get a new name.
    pub goes: usize,
}

impl Outcome {
    #[cfg(test)]
    pub fn open(&self) -> usize {
        self.cards.iter().filter(|c| c.1).count()
    }

    pub fn count(&self, kind: Kind) -> usize {
        self.cards.iter().filter(|(c, open)| *open && c.kind == kind).map(|(c, _)| c.files.len()).sum()
    }

    /// Nothing can be renamed before this is solved.
    pub fn stopped(&self) -> bool {
        self.fault.is_some() || self.rows.iter().any(Row::stops)
    }

    /// What the engine is asked for.
    pub fn names(&self, r: &Reading) -> BTreeMap<u32, String> {
        let files = r.files.iter().zip(&self.rows).filter(|(_, row)| row.goes());
        files.filter_map(|(f, row)| Some((f.index, row.new.as_deref()?.trim().to_owned()))).collect()
    }
}

pub fn pattern_of(how: &How) -> &str {
    match how {
        How::Auto { pattern } => pattern,
        How::Mask { becomes, .. } | How::Expression { becomes, .. } => becomes,
    }
}

/// The parts by the names people write in the braces. The English ones are understood in every language.
pub fn words() -> [(&'static str, &'static str); 7] {
    [
        ("show", Lc("a word in braces for a part of a file name; one word, each another", "show", "название")),
        ("season", Lc("a word in braces for a part of a file name; one word, each another", "season", "сезон")),
        ("episode", Lc("a word in braces for a part of a file name; one word, each another", "episode", "серия")),
        ("date", Lc("a word in braces for a part of a file name; one word, each another", "date", "дата")),
        ("title", Lc("a word in braces for a part of a file name; one word, each another", "title", "заголовок")),
        ("rest", Lc("a word in braces for a part of a file name; one word, each another", "rest", "остаток")),
        ("any", Lc("a word in braces for a part of a file name; one word, each another", "any", "любое")),
    ]
}

/// Every "{word…}" of `text` through `turn`.
fn braces(text: &str, turn: impl Fn(&str) -> Option<&'static str>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut left = text;
    while let Some(open) = left.find('{') {
        let Some(end) = left[open..].find('}').map(|e| e + open) else { break };
        let inside = &left[open + 1..end];
        let (word, width) = inside.split_at(inside.find(':').unwrap_or(inside.len()));
        out.push_str(&left[..=open]);
        out.push_str(turn(word.trim()).unwrap_or(word));
        out.push_str(width);
        out.push('}');
        left = &left[end + 1..];
    }
    out + left
}

/// A rule as the window writes it: the parts in its language, without the ending, which every name keeps.
pub fn shown(pattern: &str) -> String {
    let all = words();
    let pattern = pattern.strip_suffix(".{ext}").unwrap_or(pattern);
    braces(pattern, |w| all.iter().find(|(own, _)| *own == w).map(|(_, shown)| *shown))
}

/// And as the engine reads it.
fn read(text: &str, ending: bool) -> String {
    let all = words();
    let out = braces(text, |w| {
        let w = w.to_lowercase();
        all.iter().find(|(_, shown)| shown.to_lowercase() == w).map(|(own, _)| *own)
    });
    let broken = out.matches('{').count() != out.matches('}').count();
    if out.trim().is_empty() || !ending || broken || out.contains("{ext}") { out } else { out + ".{ext}" }
}

impl ByHand {
    pub fn how(&self) -> How {
        let becomes = read(&self.becomes, true);
        match &self.now {
            None => How::Auto { pattern: becomes },
            // Its braces count how often something comes: they are no parts.
            Some(now) if self.expression => How::Expression { now: now.clone(), becomes },
            Some(now) => How::Mask { now: read(now, true), becomes },
        }
    }

    /// "Now" as it could be written for file `at`: its own name with the parts for what is there.
    pub fn now_of(r: &Reading, at: usize, parts: &Parts) -> String {
        let file = &r.files[at];
        let (stem, name) = (file.stem(), file.name());
        let mut places: Vec<(std::ops::Range<usize>, &str)> = Vec::new();
        let mut put = |span: Option<Span>, word: &'static str| {
            if let Some(span) = span.filter(|s| s.at == At::Name && s.range().end <= stem) {
                places.push((span.range(), word));
            }
        };
        // Of "episode 12" the figures alone.
        let figures = |span: Span| -> Option<std::ops::Range<usize>> {
            let text = name.get(span.range())?;
            let from = text.find(|c: char| c.is_ascii_digit())?;
            let to = text.rfind(|c: char| c.is_ascii_digit())? + 1;
            Some(span.range().start + from..span.range().start + to)
        };
        put(parts.date, "date");
        put(parts.title, "title");
        put(parts.show, "show");
        for (span, word) in [
            (parts.season.map(|s| s.span), "season"),
            (if let Episode::Found { span, .. } = parts.episode { Some(span) } else { None }, "episode"),
        ] {
            if let Some(range) = span.filter(|s| s.at == At::Name).and_then(figures) {
                places.push((range, word));
            }
        }
        places.sort_by_key(|p| p.0.start);
        let (mut out, mut from) = (String::new(), 0);
        for (range, word) in places.into_iter().filter(|p| p.0.end <= stem) {
            if range.start >= from {
                out.push_str(&name[from..range.start]);
                out.push_str(&format!("{{{word}}}"));
                from = range.end;
            }
        }
        shown(&(out + &name[from..stem]))
    }
}

pub fn work(r: &Reading, want: &Want) -> Outcome {
    let mut choice = want.choice.clone();
    if let Some(by_hand) = &want.by_hand {
        choice.how = by_hand.how();
    }
    // A program, books, pictures: a rule by hand is for all of them, a corrected name for its own file.
    let untouched = r.main.is_empty();
    if want.by_hand.is_some() && untouched {
        for file in &r.files {
            choice.ticked.entry(file.index as usize).or_insert(true);
        }
    }
    let mut out = Outcome::default();
    let mut rows = r.lines(&choice, &want.numbers);
    if let Some((at, typed)) = &want.example {
        let index = r.files[*at].index as usize;
        let is_so = rows.as_ref().is_ok_and(|rows| match &rows[*at].new {
            Some(new) => new == typed,
            None => r.files[*at].name() == typed,
        });
        if !is_so {
            match r.reader.learn(&choice, index, typed).filter(|_| !untouched) {
                Some(next) => (choice, out.learned) = (next, true),
                None => {
                    if untouched {
                        choice.ticked.insert(index, true);
                    }
                    choice.typed.insert(index, typed.clone());
                    out.alone = true;
                }
            }
            rows = r.lines(&choice, &want.numbers);
        }
    }
    match rows {
        Ok(rows) => out.rows = rows,
        Err(what) => {
            let by = match &choice.how {
                How::Auto { .. } => false,
                How::Mask { becomes, .. } => {
                    r.reader.plan(&Choice { how: How::Auto { pattern: becomes.clone() }, ..Choice::default() }).is_ok()
                }
                How::Expression { now, .. } => {
                    matches!(what, PatternFault::Expression(_)) || now.trim().is_empty()
                }
            };
            out.fault = Some(Fault { in_now: by, what });
            out.choice = choice;
            return out;
        }
    }
    if let How::Mask { .. } | How::Expression { .. } = &choice.how {
        let alone = Choice { typed: BTreeMap::new(), ..choice.clone() };
        out.fits = r.reader.plan(&alone).ok().map(|lines| {
            r.named().iter().filter(|at| lines[**at].why != Some(Why::NoMatch)).count()
        });
    }
    out.goes = out.rows.iter().filter(|r| r.goes()).count();
    let (cards, more) = questions(r, want, pattern_of(&choice.how), &out.rows);
    out.more = more;
    // One that is open again is no answered one. That its number is another file's too is a question of its own.
    let again = |a: &Card, c: &Card| c.meets(&a.files) && (c.kind != Kind::Twice || a.kind == Kind::Twice);
    let answered = want.answered.iter().filter(|a| !cards.iter().any(|c| again(a, c)));
    out.cards = answered.map(|a| (a.clone(), false)).collect();
    out.cards.extend(cards.into_iter().map(|c| (c, true)));
    // They keep their places while they are answered.
    out.cards.sort_by_key(|(c, _)| (c.kind, r.place[c.files[0]]));
    out.choice = choice;
    out
}

/// What the person has to decide, and for how many files more without a number there is no question.
fn questions(r: &Reading, want: &Want, pattern: &str, rows: &[Row]) -> (Vec<Card>, usize) {
    let mut cards = Vec::new();
    let mut seen: BTreeSet<usize> = BTreeSet::new();

    // Subtitles go by their video: it is the one that is asked about.
    let of = |at: usize| r.files[at].video.filter(|_| !rows[at].by_hand).unwrap_or(at);
    let mut group: BTreeMap<usize, usize> = BTreeMap::new();
    fn root(group: &BTreeMap<usize, usize>, mut at: usize) -> usize {
        while let Some(up) = group.get(&at).filter(|up| **up != at) {
            at = *up;
        }
        at
    }
    for (at, row) in rows.iter().enumerate() {
        let Some(Why::Meets(other)) = row.why else { continue };
        let (mut a, mut b) = (of(at), of(other));
        if a == b {
            (a, b) = (at, other);
        }
        group.entry(a).or_insert(a);
        group.entry(b).or_insert(b);
        let (a, b) = (root(&group, a), root(&group, b));
        group.insert(a.max(b), a.min(b));
    }
    let mut same: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for at in group.keys() {
        same.entry(root(&group, *at)).or_default().push(*at);
    }
    seen.extend(group.keys());
    if group.len() > 4 && !pattern.contains("{episode") && !r.no_episodes {
        let mut files: Vec<usize> = group.keys().copied().collect();
        files.sort_by_key(|at| r.place[*at]);
        cards.push(Card { kind: Kind::NumberLeftOut, files });
    } else {
        for mut files in same.into_values() {
            files.sort_by_key(|at| (r.place[*at], *at));
            cards.push(Card { kind: Kind::Same, files });
        }
    }
    for (at, row) in rows.iter().enumerate() {
        let kind = match row.why {
            Some(Why::TooLong) => Kind::Long,
            Some(Why::NotAllowed | Why::EndingLost) => Kind::NotAllowed,
            _ => continue,
        };
        if seen.insert(of(at)) {
            cards.push(Card { kind, files: vec![of(at)] });
        }
    }

    if r.no_episodes {
        // Nobody is asked for numbers here, not even once some of the files have a new name.
        let nothing = want.by_hand.is_none() && rows.iter().all(|row| row.why.is_some() && !row.stops());
        if nothing && !r.named().is_empty() {
            cards.push(Card { kind: Kind::NoEpisodes, files: r.named().to_vec() });
        }
        return (cards, 0);
    }
    let asks: Vec<usize> = r.main.iter().copied().filter(|at| rows[*at].asks()).collect();
    let mut more = 0;
    if asks.len() > 1 && asks.len() == r.main.len() {
        cards.push(Card { kind: Kind::NoNumbers, files: asks });
    } else {
        // One that is being answered keeps its place among them.
        more = asks.len().saturating_sub(ASKED);
        cards.extend(asks.into_iter().take(ASKED).map(|at| Card { kind: Kind::Number, files: vec![at] }));
    }
    if pattern.contains("{episode") {
        cards.extend(alike(r, want, rows, &seen));
    }
    (cards, more)
}

/// Videos with one number, which stops nothing, but a server would take them for one: folders that count each from its
/// beginning ("Disc 1", "Disc 2"), and files side by side.
fn alike(r: &Reading, want: &Want, rows: &[Row], seen: &BTreeSet<usize>) -> Vec<Card> {
    let folder = |at: usize| r.files[at].folder();
    let twins = |at: &usize| rows[*at].same_number.filter(|_| rows[*at].goes() && !want.left.contains(at) && !seen.contains(at));
    let mut again: BTreeSet<&[String]> = BTreeSet::new();
    let mut beside: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    // The first of those that have a number in common: "E01-E02" and "E02" have, too.
    let first = |mut at: usize| {
        while let Some(before) = rows[at].same_number.filter(|other| *other < at) {
            at = before;
        }
        at
    };
    for at in &r.main {
        let Some(other) = twins(at) else { continue };
        if folder(other) == folder(*at) {
            beside.entry(first(*at)).or_default().push(*at);
        } else if r.place[other] < r.place[*at] {
            again.insert(folder(*at));
        }
    }
    let mut cards: Vec<Card> = beside.into_values().map(|files| Card { kind: Kind::Twice, files }).collect();
    // Two of one name that got a (2) are known to be of one number.
    let known = |c: &Card| {
        want.answered.iter().any(|a| a.kind == Kind::Same && c.files.iter().all(|at| a.files.contains(at)))
    };
    cards.retain(|c| c.files.len() > 1 && !known(c));
    cards.truncate(ASKED);
    let files = r.main.iter().filter(|at| again.contains(folder(**at)) && rows[**at].number.is_some());
    let files: Vec<usize> = files.copied().collect();
    if !files.is_empty() {
        cards.push(Card { kind: Kind::Alike, files });
    }
    cards
}

/// The numbers of the files of `Kind::Alike` when each folder goes on from the one before it.
pub fn counted_on(r: &Reading, rows: &[Row], files: &[usize]) -> BTreeMap<usize, Number> {
    let mut top: HashMap<u32, u32> = HashMap::new();
    for (season, _, last) in r.main.iter().filter(|at| !files.contains(at)).filter_map(|at| rows[*at].number) {
        let top = top.entry(season).or_default();
        *top = last.max(*top);
    }
    let mut out = BTreeMap::new();
    for part in files.chunk_by(|a, b| r.files[*a].folder() == r.files[*b].folder()) {
        let of: Vec<_> = part.iter().filter_map(|at| Some((*at, rows[*at].number?))).collect();
        let Some(least) = of.iter().map(|(_, n)| n.1).min() else { continue };
        let before = top.clone();
        for (at, (season, first, last)) in of {
            let begin = before.get(&season).map_or(least, |top| top + 1);
            let number = Number { season: Some(season), first: first - least + begin, last: last - least + begin };
            let top = top.entry(season).or_default();
            *top = number.last.max(*top);
            out.insert(at, number);
        }
    }
    out
}

/// The answer that is ready for a file without a number: the one that stands in its name, the one that is missing in its
/// season, or the next after the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ready {
    InName(u32),
    Missing(u32),
    Next(u32),
}

impl Ready {
    pub fn number(self) -> u32 {
        let (Ready::InName(n) | Ready::Missing(n) | Ready::Next(n)) = self;
        n
    }
}

/// `before`: how many questions before this one are of the same season and would take a number each.
pub fn ready(r: &Reading, want: &Want, out: &Outcome, at: usize, before: usize) -> Option<Ready> {
    if let Some(Why::Unclear(n)) = out.rows[at].why {
        return Some(Ready::InName(n));
    }
    let row = |at: usize| &out.rows[at];
    let told = |at: usize| {
        let of_name = || match row(at).parts.episode {
            Episode::Found { first, last, .. } => Some((season_of(&out.choice, &row(at).parts), first, last)),
            _ => None,
        };
        let by_person = want.numbers.get(&at);
        let by_person = by_person.map(|n| (n.season.unwrap_or_else(|| season_of(&out.choice, &row(at).parts)), n.first, n.last));
        by_person.or(row(at).number).or_else(of_name)
    };
    let own = season_of(&out.choice, &row(at).parts);
    let mut taken: BTreeSet<u32> = BTreeSet::new();
    for (season, first, last) in r.main.iter().filter(|o| **o != at).filter_map(|o| told(*o)) {
        if season == own {
            taken.extend(first..=last.min(first.saturating_add(50)));
        }
    }
    // Of a season that begins in the middle nothing is missing before it.
    let begin = *taken.first()?;
    let mut next = if begin <= 2 { 1 } else { begin };
    let mut before = before as u32;
    // From one number that is there to the next: what lies between may be millions.
    for n in taken.range(next..) {
        if before < n - next {
            return Some(Ready::Missing(next + before));
        }
        before -= n - next;
        next = n.saturating_add(1);
    }
    Some(Ready::Next(next.saturating_add(before)))
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
