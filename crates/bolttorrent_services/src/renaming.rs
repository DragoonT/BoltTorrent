//! "Rename files" (issue #170): the new names of many files of a torrent at once, so that a media
//! server knows the episodes: «выпуск 1 - что-то ещё.mkv» becomes «Название шоу - S01E01 - что-то
//! ещё.mkv». Only names: no disk and no window here, and files stay in their folders.
//!
//! `Renaming` reads the names once; `plan` makes the new ones of what the person chose and is asked
//! again at each key. `Engine::rename_files` takes what `names` gives.

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    ops::Range,
};

use bolttorrent_core::{
    disk::{NameFault, name_fault},
    names::{Meeting, compared, meetings},
};

mod learn;
mod parts;
mod pattern;

pub use pattern::PatternFault;
use pattern::{Field, Reader, Written};

pub const DEFAULT_PATTERN: &str = "{show} - S{season:2}E{episode:2} - {rest}.{ext}";

/// Which name of a path a part stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// The file's own.
    Name,
    /// The folder at this depth of its path.
    Folder(u16),
    /// The torrent's.
    Torrent,
}

/// Where a part stands: bytes of that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub at: At,
    start: u32,
    end: u32,
}

impl Span {
    fn new(at: At, range: Range<usize>) -> Self {
        Self { at, start: range.start as u32, end: range.end as u32 }
    }

    pub fn range(&self) -> Range<usize> {
        self.start as usize..self.end as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Season {
    pub n: u32,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Episode {
    #[default]
    None,
    /// `last` is `first` but for a file with several of them.
    Found { first: u32, last: u32, span: Span },
    /// A number that may be the episode's and may be something else.
    Unclear { n: u32, span: Span },
}

/// What was found in the old name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Parts {
    /// The name of the show in the file's own.
    pub show: Option<Span>,
    /// 0: the specials. None: it says none, and `Choice::season` is taken.
    pub season: Option<Season>,
    pub episode: Episode,
    pub date: Option<Span>,
    /// The rest without the date and the marks of the quality.
    pub title: Option<Span>,
    /// All that is no other part, in its order; the date is in it.
    pub rest: [Option<Span>; 4],
}

/// Why a file keeps its name, or why its new one cannot be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// No number of an episode in it, or it is a track of an album.
    NoNumber,
    /// This number may be something else than the episode's.
    Unclear(u32),
    /// Less is left of the number than 1 (`Choice::subtract`).
    BelowOne,
    /// It is not as "now" says.
    NoMatch,
    /// No episode, and not ticked.
    Sample,
    Picture,
    Other,
    LeftOut,
    /// It has this name already.
    Unchanged,
    /// These have to be solved first (`stops`). The place of the other file in the list.
    Meets(usize),
    NotAllowed,
    TooLong,
    /// The new name has not the ending of the old one, and no program would open it.
    EndingLost,
}

impl Why {
    /// Nothing can be renamed while a line says this.
    pub fn stops(self) -> bool {
        matches!(self, Self::Meets(_) | Self::NotAllowed | Self::TooLong | Self::EndingLost)
    }
}

/// One file of the list, in the torrent's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<'a> {
    /// The torrent's own number of the file.
    pub index: usize,
    /// The folders over it, and its name as it is now.
    pub folders: &'a [String],
    pub old: &'a str,
    /// Also there when `why` stops it, to be shown.
    pub new: Option<String>,
    pub why: Option<Why>,
    /// As they were read for this name: by the mask, where that reads them.
    pub parts: Parts,
    /// The season and the episodes, first and last, as the new name has them; the season its files are given
    /// where the name says none.
    pub number: Option<(u32, u32, u32)>,
    /// The new name of another video says the same episode, or one of the same, by its place in the list:
    /// `Disc 1/episode 1` and `Disc 2/episode 1`, two parts of one episode, "E01-E02" and "E02". It is all one
    /// how the names came about. Nothing stops for it, but a media server takes the two for one.
    pub same_number: Option<usize>,
}

/// The new names, once nothing stops them; None while something does.
pub fn names(lines: &[Line]) -> Option<BTreeMap<usize, String>> {
    let stopped = lines.iter().any(|l| l.why.is_some_and(Why::stops));
    (!stopped).then(|| lines.iter().filter_map(|l| Some((l.index, l.new.clone()?))).collect())
}

/// How the names are read and written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// The parts are found by themselves.
    Auto { pattern: String },
    /// "Now" says where they stand, with as many folders over the file as it has "/"; the first may
    /// be the torrent's name. A part it does not read is the one found by itself.
    Mask { now: String, becomes: String },
    /// The same by a regular expression that fits the whole name. Its groups are `{1}` or `{name}` in "becomes".
    Expression { now: String, becomes: String },
}

/// What the person chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub how: How,
    /// Instead of the name found (`Renaming::show`).
    pub show: Option<String>,
    /// Of the files that say none.
    pub season: u32,
    /// Taken off every episode but the specials: season 2 begins with 13.
    pub subtract: u32,
    /// What becomes of the numbers of one season, instead of `subtract`. By the season the files say, None for
    /// those that say none.
    pub seasons: BTreeMap<Option<u32>, Shift>,
    /// Names typed for single files.
    pub typed: BTreeMap<usize, String>,
    /// Ticks set by hand: a file left out, or a sample taken along.
    pub ticked: BTreeMap<usize, bool>,
}

/// Another number for the episodes of a season.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shift {
    /// The season they are in, when it is another one.
    pub season: Option<u32>,
    /// Added to each episode; taken off when it is less than 0.
    pub by: i32,
}

impl Choice {
    /// The season of a file that says this one, and what is added to its episodes.
    fn numbers(&self, found: Option<u32>) -> (u32, i32) {
        let season = found.unwrap_or(self.season);
        match self.seasons.get(&found) {
            Some(shift) => (shift.season.unwrap_or(season), shift.by),
            None if found == Some(0) => (season, 0),
            None => (season, -i32::try_from(self.subtract).unwrap_or(i32::MAX)),
        }
    }
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            how: How::Auto { pattern: DEFAULT_PATTERN.to_owned() },
            show: None,
            season: 1,
            subtract: 0,
            seasons: BTreeMap::new(),
            typed: BTreeMap::new(),
            ticked: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Episode,
    Companion,
    Sample,
    Picture,
    Other,
}

struct FileOf {
    index: usize,
    path: Vec<String>,
    /// The torrent's name and the path with "/" between: what a mask reads, and where each begins.
    whole: String,
    begins: Vec<usize>,
    kind: Kind,
    /// Where its ending begins, the dot included.
    ending: usize,
    parts: Parts,
    /// Its own name says that it is an episode, with more than a number.
    is_said: bool,
    /// `compared` of its path, and how much of that is its folder.
    key: String,
    folder_key: usize,
    /// A companion: its video, by its place in the list, and where what it adds to the video's name begins.
    follows: Option<(usize, usize)>,
}

impl FileOf {
    /// Subtitles or sound with no video to go with, and with no number.
    fn is_loose(&self) -> bool {
        self.kind == Kind::Companion && self.follows.is_none() && !matches!(self.parts.episode, Episode::Found { .. })
    }

    fn name(&self) -> &str {
        self.path.last().map_or("", String::as_str)
    }

    /// Where a piece of `whole` stands.
    fn span(&self, range: Range<usize>) -> Span {
        let part = self.begins.partition_point(|b| *b <= range.start).max(1) - 1;
        let at = match part {
            0 => At::Torrent,
            _ if part == self.path.len() => At::Name,
            _ => At::Folder(part as u16 - 1),
        };
        let begin = self.begins[part];
        Span::new(at, range.start - begin..range.end - begin)
    }

    fn text(&self, span: &Span) -> &str {
        let part = match span.at {
            At::Torrent => 0,
            At::Folder(depth) => depth as usize + 1,
            At::Name => self.path.len(),
        };
        let begin = self.begins[part];
        &self.whole[begin + span.start as usize..begin + span.end as usize]
    }

    /// The text of a part, for a new name.
    fn shown(&self, span: &Span) -> Cow<'_, str> {
        spaced(self.text(span), !self.name()[..self.ending].contains(' '))
    }

    fn rest(&self, parts: &Parts) -> Cow<'_, str> {
        let mut out = Cow::Borrowed("");
        for span in parts.rest.iter().flatten() {
            let more = self.shown(span);
            if out.is_empty() {
                out = more;
            } else {
                let gap = if more.starts_with(['[', '(']) { " " } else { " - " };
                out = format!("{out}{gap}{more}").into();
            }
        }
        out
    }
}

/// "The.Title.H.264" as people write it. A dot between figures stays: "5.1", "01.03.2024".
fn spaced(text: &str, dotted: bool) -> Cow<'_, str> {
    if !text.contains('_') && !(dotted && text.contains('.')) {
        return text.into();
    }
    let figure = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut last = None;
    while let Some(c) = chars.next() {
        let gap = c == '_' || c == '.' && dotted && !(figure(last) && figure(chars.peek().copied()));
        match gap || c == ' ' {
            true if out.ends_with(' ') => {}
            true => out.push(' '),
            false => out.push(c),
        }
        last = Some(c);
    }
    out.into()
}

/// The files of a torrent, their names read.
pub struct Renaming {
    files: Vec<FileOf>,
    show: String,
    /// What marks unfinished files: no name ends in it.
    suffix: String,
}

impl Renaming {
    /// `name`: the torrent's own. `files`: the index and the path of each as they are now, in the
    /// torrent's order. `suffix`: what marks its unfinished files.
    pub fn new(name: &str, files: impl IntoIterator<Item = (usize, Vec<String>)>, suffix: &str) -> Self {
        let paths: Vec<(usize, Vec<String>)> =
            files.into_iter().filter(|(_, path)| !path.is_empty()).collect();
        let with_video = is_of_videos(name, &paths);
        let mut files: Vec<FileOf> = paths
            .into_iter()
            .map(|(index, path)| {
                let mut begins = vec![0];
                let mut whole = name.replace('/', " ");
                for part in &path {
                    whole.push('/');
                    begins.push(whole.len());
                    whole.push_str(part);
                }
                let kind = parts::kind(&path, with_video);
                let own = path.last().unwrap();
                let ending = match kind {
                    Kind::Companion => parts::companion_ending(own),
                    _ => parts::ending_at(own),
                };
                let key = compared(&path);
                let folder_key = key.rfind('\\').map_or(0, |at| at + 1);
                let parts = Parts::default();
                FileOf { index, path, whole, begins, kind, ending, parts, is_said: false, key, folder_key, follows: None }
            })
            .collect();
        let show = show(name, &files);
        read_all(name, &show, &mut files, with_video);
        follow(&mut files);
        Self { files, show, suffix: suffix.to_owned() }
    }

    /// The name of the show as it was found, for the box that corrects it.
    pub fn show(&self) -> &str {
        &self.show
    }

    /// The new name of every file, or why it has none.
    pub fn plan(&self, choice: &Choice) -> Result<Vec<Line<'_>>, PatternFault> {
        let (reader, written) = match &choice.how {
            How::Auto { pattern } => (None, Written::new(pattern, None)?),
            How::Mask { now, becomes } => (Some(Reader::mask(now)?), Written::new(becomes, None)?),
            How::Expression { now, becomes } => {
                let reader = Reader::expression(now)?;
                let written = Written::new(becomes, Some(&reader.re))?;
                (Some(reader), written)
            }
        };
        let words = parts::show_words(choice.show.as_deref().unwrap_or(&self.show));
        // Whether the new name says a season.
        let mut says_season = vec![written.has(&Field::Season); self.files.len()];
        let mut lines: Vec<Line> = self
            .files
            .iter()
            .zip(&mut says_season)
            .map(|(file, says_season)| {
                let (folders, old) = (&file.path[..file.path.len() - 1], file.name());
                let mut line = Line {
                    index: file.index,
                    folders,
                    old,
                    new: None,
                    why: None,
                    parts: file.parts,
                    number: None,
                    same_number: None,
                };
                let ticked = choice.ticked.get(&file.index);
                let left_out = match file.kind {
                    _ if ticked == Some(&true) => None,
                    _ if ticked == Some(&false) => Some(Why::LeftOut),
                    Kind::Sample => Some(Why::Sample),
                    Kind::Picture => Some(Why::Picture),
                    Kind::Other => Some(Why::Other),
                    // "Subs/English.srt": nobody can tell what it goes with, and it is no episode of its own.
                    Kind::Companion if reader.is_none() && file.is_loose() => Some(Why::Other),
                    Kind::Episode | Kind::Companion => None,
                };
                if let Some(why) = left_out {
                    line.why = Some(why);
                } else if let Some(typed) = choice.typed.get(&file.index) {
                    let typed = typed.trim();
                    let said = parts::read(&typed[..parts::ending_at(typed)], &words);
                    let season = said.season.map(|(n, _)| n);
                    *says_season = season.is_some();
                    line.number = said.episode.map(|(first, last, _)| {
                        let own = || choice.numbers(file.parts.season.map(|s| s.n)).0;
                        (season.unwrap_or_else(own), first, last)
                    });
                    line.new = Some(typed.to_owned());
                } else if file.follows.is_none() {
                    match self.made(file, choice, reader.as_ref(), &written, &mut line) {
                        Ok(new) => line.new = Some(new),
                        Err(why) => line.why = Some(why),
                    }
                    if !written.has(&Field::Episode) {
                        line.number = None;
                    }
                    // The pattern may have the season in letters of its own: "S02E{episode}".
                    if let (false, Some(number), Some(new)) = (*says_season, &mut line.number, &line.new)
                        && let Some((n, _)) = parts::read(&new[..parts::ending_at(new)], &words).season
                    {
                        (number.0, *says_season) = (n, true);
                    }
                }
                line
            })
            .collect();
        for (at, file) in self.files.iter().enumerate() {
            if let Some((video, ending)) = file.follows
                && lines[at].new.is_none()
                && lines[at].why.is_none()
            {
                let other = &lines[video];
                match &other.new {
                    Some(new) => {
                        let ending_of_video = &other.old[self.files[video].ending..];
                        // Only its folder names the video: its own name goes behind.
                        let gap = if ending == 0 { "." } else { "" };
                        let stem = new
                            .strip_suffix(ending_of_video)
                            .unwrap_or(&new[..parts::ending_at(new)]);
                        lines[at].new = Some(format!("{stem}{gap}{}", &file.name()[ending..]));
                    }
                    None => lines[at].why = other.why,
                }
            }
        }
        self.judge(&mut lines, choice);
        self.tell_same_numbers(&mut lines, &says_season);
        Ok(lines)
    }

    /// The new name of one file by the pattern.
    fn made(
        &self,
        file: &FileOf,
        choice: &Choice,
        reader: Option<&Reader>,
        written: &Written,
        line: &mut Line,
    ) -> Result<String, Why> {
        let parts = &mut line.parts;
        let read = match reader {
            None => None,
            Some(reader) => {
                let first = file.path.len().checked_sub(reader.folders).ok_or(Why::NoMatch)?;
                let begin = file.begins[first];
                let caps = reader.re.captures(&file.whole[begin..]).ok_or(Why::NoMatch)?;
                let span = |field: &Field| {
                    let range = caps.get(*reader.at.get(field)?)?.range();
                    Some(file.span(range.start + begin..range.end + begin))
                };
                let number = |span: &Span| file.text(span).trim().parse::<u32>().ok();
                if let Some(span) = span(&Field::Season) {
                    parts.season = Some(Season { n: number(&span).ok_or(Why::NoNumber)?, span });
                }
                if let Some(span) = span(&Field::Episode) {
                    let text = file.text(&span);
                    let mut numbers = text
                        .split(|c: char| !c.is_ascii_digit())
                        .filter(|n| !n.is_empty())
                        .map(str::parse::<u32>);
                    let Some(Ok(first)) = numbers.next() else { return Err(Why::NoNumber) };
                    let last = numbers.next().and_then(Result::ok).unwrap_or(first).max(first);
                    parts.episode = Episode::Found { first, last, span };
                }
                parts.show = span(&Field::Show).or(parts.show);
                parts.date = span(&Field::Date).or(parts.date);
                parts.title = span(&Field::Title).or(parts.title);
                if let Some(rest) = span(&Field::Rest) {
                    parts.rest = [Some(rest), None, None, None];
                }
                Some((caps, reader))
            }
        };
        let parts = &*parts;
        let (season, by) = choice.numbers(parts.season.map(|s| s.n));
        let (first, last) = match parts.episode {
            Episode::Found { first, last, .. } => match (first.checked_add_signed(by), last.checked_add_signed(by)) {
                (Some(first), Some(last)) if first > 0 || by == 0 => {
                    line.number = Some((season, first, last));
                    (first, last)
                }
                _ if !written.has(&Field::Episode) => (first, last),
                _ => return Err(Why::BelowOne),
            },
            // A pattern without an episode has no need of it.
            _ if !written.has(&Field::Episode) => (0, 0),
            Episode::Unclear { n, .. } => return Err(Why::Unclear(n)),
            Episode::None => return Err(Why::NoNumber),
        };
        let shown = |span: &Option<Span>| span.as_ref().map_or(Cow::Borrowed(""), |s| file.shown(s));
        let new = written.name(|field, width, before| match field {
            Field::Show => match (&choice.show, &read) {
                (Some(show), _) => show.trim().into(),
                (None, Some((_, reader))) if reader.at.contains_key(&Field::Show) => shown(&parts.show),
                _ => self.show.as_str().into(),
            },
            Field::Season => pattern::figures(season, width).into(),
            Field::Episode => pattern::episodes(first, last, width, before).into(),
            Field::Rest => file.rest(parts),
            Field::Date => shown(&parts.date),
            Field::Title => shown(&parts.title),
            Field::Ext => match &read {
                Some((caps, reader)) if reader.at.contains_key(&Field::Ext) && file.kind != Kind::Companion => {
                    let text = caps.get(reader.at[&Field::Ext]).map_or("", |m| m.as_str());
                    text.to_owned().into()
                }
                _ => file.name()[file.ending..].trim_start_matches(['.', ' ', '_']).into(),
            },
            Field::Group(name) => {
                let Some((caps, _)) = &read else { return "".into() };
                let text = match name.parse::<usize>() {
                    Ok(n) => caps.get(n),
                    Err(_) => caps.name(name),
                };
                let text = text.map_or("", |m| m.as_str());
                match text.parse::<u32>() {
                    Ok(n) if width > 0 => pattern::figures(n, width).into(),
                    _ => text.to_owned().into(),
                }
            }
            Field::Any => "".into(),
        });
        Ok(new)
    }

    /// Marks what cannot be, and what stays as it is.
    fn judge(&self, lines: &mut [Line], choice: &Choice) {
        for (line, file) in lines.iter_mut().zip(&self.files) {
            let Some(new) = &line.new else { continue };
            if new == line.old {
                (line.new, line.why) = (None, Some(Why::Unchanged));
                continue;
            }
            let ending = &line.old[parts::ending_at(line.old)..];
            let kept = new.len() > ending.len()
                && new
                    .get(new.len() - ending.len()..)
                    .is_some_and(|e| e.eq_ignore_ascii_case(ending));
            line.why = match name_fault(new, &self.suffix) {
                Some(NameFault::TooLong) => Some(Why::TooLong),
                Some(NameFault::NotAllowed) => Some(Why::NotAllowed),
                None if !kept && !choice.typed.contains_key(&file.index) => Some(Why::EndingLost),
                None => None,
            };
        }
        // All files of the torrent, as they will be.
        let keys: Vec<Cow<str>> = lines
            .iter()
            .zip(&self.files)
            .map(|(line, file)| match &line.new {
                None => file.key.as_str().into(),
                Some(new) => format!("{}{}", &file.key[..file.folder_key], new.to_lowercase()).into(),
            })
            .collect();
        for Meeting { first, second, .. } in meetings(&keys) {
            for (one, other) in [(first, second), (second, first)] {
                let line = &mut lines[one];
                if line.new.is_some() && line.why.is_none() {
                    line.why = Some(Why::Meets(other));
                }
            }
        }
    }
}

impl Renaming {
    /// Marks the videos whose new names say one episode. Two names without a season may be of any two; one
    /// without and one with it are compared by the season the file is in.
    fn tell_same_numbers(&self, lines: &mut [Line], says_season: &[bool]) {
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        enum Said {
            Season(u32),
            Nothing,
            NothingIn(u32),
        }
        let mut seen: HashMap<(Said, u32), usize> = HashMap::new();
        for at in 0..lines.len() {
            let Some((season, first, last)) = lines[at].number.filter(|_| self.files[at].kind == Kind::Episode)
            else {
                continue;
            };
            let (own, others) = match says_season[at] {
                true => ([Said::Season(season); 2], [Said::Season(season), Said::NothingIn(season)]),
                false => ([Said::Nothing, Said::NothingIn(season)], [Said::Nothing, Said::Season(season)]),
            };
            // Nobody means a thousand of them in one file.
            for episode in first..=last.min(first.saturating_add(999)) {
                let other = others.iter().find_map(|said| seen.get(&(*said, episode)).copied());
                if let Some(other) = other.filter(|other| *other != at) {
                    lines[at].same_number.get_or_insert(other);
                    lines[other].same_number.get_or_insert(at);
                }
                for said in own {
                    seen.entry((said, episode)).or_insert(at);
                }
            }
        }
    }
}

/// The torrent's top folder, else its name, without its season, the range of its episodes and the marks of the
/// quality.
fn show(name: &str, files: &[FileOf]) -> String {
    let mut tops = files.iter().filter(|f| f.kind == Kind::Episode).map(|f| &f.path);
    let top = tops.next().filter(|p| p.len() > 1).map(|p| &p[0]);
    let is_shared = |top: &&String| !parts::is_sorting(top) && tops.all(|p| p.len() > 1 && p[0] == **top);
    let show = parts::show_of(top.filter(is_shared).map_or(name, String::as_str));
    let show = parts::without_range(&show, |name| {
        let words = parts::show_words(name);
        let episodes = files.iter().filter(|f| f.kind == Kind::Episode);
        let numbers = episodes.filter_map(|f| parts::read(&f.name()[..f.ending], &words).numbers());
        numbers.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    });
    parts::without_season(show).to_owned()
}

/// Reads every name, then takes the parts with what the names beside each say.
fn read_all(name: &str, show: &str, files: &mut [FileOf], with_video: bool) {
    let words = parts::show_words(show);
    let of_torrent = parts::season_in(name, false).map(|(n, at)| Season { n, span: Span::new(At::Torrent, at) });
    let mut reads: Vec<parts::Read> =
        files.iter().map(|f| parts::read(&f.name()[..f.ending], &words)).collect();
    let season_over = |folders: &[String]| {
        let folder = folders.iter().rev().find_map(|f| parts::season_of_folder(f));
        folder.map(|(n, _)| n).or(of_torrent.map(|s| s.n))
    };
    if !with_video && files.iter().any(|f| f.kind == Kind::Episode && parts::is_sound(f.name())) {
        let mut folders: HashMap<&[String], Vec<&mut parts::Read>> = HashMap::new();
        for (file, read) in files.iter().zip(&mut reads).filter(|(f, _)| f.kind == Kind::Episode) {
            folders.entry(&file.path[..file.path.len() - 1]).or_default().push(read);
        }
        folders.into_values().for_each(|mut reads| parts::tracks(&mut reads));
    }
    for (file, read) in files.iter().zip(&mut reads).filter(|(_, read)| read.season_in_title) {
        // «4 сезон/08. Сезон 5 на носу»: the folder says it, and in the name it is a title.
        let said = read.season.as_ref().map(|(n, _)| *n);
        if season_over(&file.path[..file.path.len() - 1]).is_some_and(|n| said != Some(n)) {
            read.season = None;
        }
    }
    {
        let mut folders: HashMap<&[String], Vec<(&str, &mut parts::Read)>> = HashMap::new();
        for (file, read) in files.iter().zip(&mut reads) {
            if file.kind == Kind::Episode {
                let folder = &file.path[..file.path.len() - 1];
                folders.entry(folder).or_default().push((&file.name()[..file.ending], read));
            }
        }
        let mut folders: Vec<parts::OfSeason> = folders
            .into_iter()
            .map(|(folders, mut reads)| {
                parts::agree(&mut reads);
                (season_over(folders), reads)
            })
            .collect();
        parts::three_figures(&mut folders);
    }
    let begin = |f: &FileOf, read: &parts::Read| {
        let season = read.season.as_ref().map(|(_, at)| at.start);
        let episode = read.episode.as_ref().map(|(.., at)| at.start)?;
        let begin = f.name()[..season.map_or(episode, |s| s.min(episode))].to_lowercase();
        begin.contains(char::is_alphanumeric).then_some(begin)
    };
    // How many episodes begin alike.
    let mut alike: HashMap<String, usize> = HashMap::new();
    for (file, read) in files.iter().zip(&reads).filter(|(f, _)| f.kind == Kind::Episode) {
        if let Some(begin) = begin(file, read) {
            *alike.entry(begin).or_default() += 1;
        }
    }
    for (file, read) in files.iter_mut().zip(&reads) {
        file.is_said = read.said != parts::Said::Not;
        let shared = begin(file, read).is_some_and(|b| alike.get(&b).is_some_and(|n| *n > 1));
        file.parts = parts::parts(&file.path, file.ending, read, &words, shared);
        file.parts.season = file.parts.season.or(of_torrent);
    }
}

/// Whether the videos are what the torrent is about. An album with a clip beside it is one of music.
fn is_of_videos(name: &str, paths: &[(usize, Vec<String>)]) -> bool {
    let words = parts::show_words(name);
    let stem = |p: &Vec<String>| {
        let name = p.last().unwrap();
        name[..parts::ending_at(name)].to_lowercase()
    };
    let videos: Vec<String> = (paths.iter().map(|(_, p)| p))
        .filter(|p| parts::is_video(p.last().unwrap()) && parts::kind(p, true) == Kind::Episode)
        .map(stem)
        .collect();
    // The sound of a video begins with its name.
    let music = (paths.iter().map(|(_, p)| p))
        .filter(|p| parts::is_music(p.last().unwrap()) && parts::kind(p, true) != Kind::Sample)
        .filter(|p| !videos.iter().any(|v| stem(p).starts_with(v.as_str())))
        .count();
    if music <= videos.len() {
        return !videos.is_empty();
    }
    // More music than videos: they have to be a series.
    let reads: Vec<parts::Read> = videos.iter().map(|v| parts::read(v, &words)).collect();
    let numbered = reads.iter().filter(|r| r.numbers().is_some()).count();
    reads.iter().any(|r| r.said != parts::Said::Not && r.numbers().is_some()) || numbered > 2
}

/// Finds the video of each companion: one that begins with its whole name, the nearest; else the
/// only one of the same episode.
fn follow(files: &mut [FileOf]) {
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_number: HashMap<(Option<u32>, u32, u32), Vec<usize>> = HashMap::new();
    let number = |f: &FileOf| match f.parts.episode {
        Episode::Found { first, last, .. } => Some((f.parts.season.map(|s| s.n), first, last)),
        _ => None,
    };
    for (at, file) in files.iter().enumerate().filter(|(_, f)| f.kind == Kind::Episode) {
        by_name.entry(file.name()[..file.ending].to_lowercase()).or_default().push(at);
        if let Some(number) = number(file) {
            by_number.entry(number).or_default().push(at);
        }
    }
    let found: Vec<Option<(usize, usize)>> = files
        .iter()
        .map(|file| {
            if file.kind != Kind::Companion {
                return None;
            }
            let name = file.name();
            let near = |list: &Vec<usize>| {
                let common = |at: &usize| {
                    let other = &files[*at].path;
                    file.path.iter().zip(other).take_while(|(a, b)| a == b).count()
                };
                let best = list.iter().map(common).max()?;
                let mut list = list.iter().filter(|at| common(at) == best);
                list.next().filter(|_| list.next().is_none()).copied()
            };
            let mut end = parts::ending_at(name);
            while end > 0 {
                if let Some(list) = by_name.get(&name[..end].to_lowercase()) {
                    // "Show.mkv" is not the video of "Show S01E02.srt".
                    let more = parts::read(&name[end..parts::ending_at(name)], &[]);
                    if more.episode.is_none() || more.bare {
                        return Some((near(list)?, end));
                    }
                }
                end = name[..end].rfind(['.', ' ', '_', '-', '[', '(']).unwrap_or(0);
            }
            // "Subs/Show.S01E01/2_English.srt": the folder has the name of the video, or its number.
            for folder in file.path.iter().rev().skip(1) {
                if let Some(list) = by_name.get(&folder.to_lowercase()) {
                    return Some((near(list)?, 0));
                }
                let read = parts::read(folder, &[]);
                if let (Some((season, _)), Some((first, last, _))) = (read.season, read.episode) {
                    return Some((near(by_number.get(&(Some(season), first, last))?)?, 0));
                }
            }
            let video = near(by_number.get(&number(file)?)?)?;
            (!is_song(file, &files[video])).then_some((video, file.ending))
        })
        .collect();
    for (file, follows) in files.iter_mut().zip(found) {
        file.follows = follows;
        // Sound that goes with no video is no episode by a number alone.
        if follows.is_none() && file.kind == Kind::Companion && !file.is_said && parts::is_sound(file.name()) {
            file.parts.episode = Episode::None;
        }
    }
}

/// Music that has no more in common with this video than the number of a track: "OST/01 - Theme.flac" and
/// "episode 1 - Pilot.mkv".
fn is_song(file: &FileOf, video: &FileOf) -> bool {
    if file.is_said || !parts::is_music(file.name()) {
        return false;
    }
    let part = |f: &FileOf, span: Option<Span>| span.map(|s| f.shown(&s).to_lowercase()).filter(|s| !s.is_empty());
    let before = |f: &FileOf| match f.parts.episode {
        Episode::Found { span, .. } if span.at == At::Name => f.name()[..span.range().start].to_lowercase(),
        _ => String::new(),
    };
    let title = part(file, file.parts.title);
    let named_alike = !before(file).is_empty() && before(file) == before(video);
    title.is_some() && title != part(video, video.parts.title) && !named_alike
}

#[cfg(test)]
mod met_tests;
#[cfg(test)]
mod tests;
