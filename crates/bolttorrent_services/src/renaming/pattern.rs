//! `{show} - S{season:2}E{episode:2} - {rest}.{ext}`: such a pattern taken apart, a name made of it,
//! and one that reads a name instead ("what it is like now").

use std::{borrow::Cow, collections::HashMap, fmt::Write as _};

use regex::{Regex, RegexBuilder};

/// Why a pattern cannot be used. A list has no lines until it can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternFault {
    Empty,
    /// A "{" without its "}".
    Open,
    /// There is no such part, or the expression has no such group.
    Unknown(String),
    /// Read twice in "now".
    Twice(String),
    /// Files stay in their folders: a new name has no "/".
    Folder,
    /// The regular expression, as its reader says it.
    Expression(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Field {
    Show,
    Season,
    Episode,
    Rest,
    Date,
    Title,
    Ext,
    /// Anything, read and left out.
    Any,
    /// A group of a regular expression.
    Group(String),
}

impl Field {
    fn of(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "show" => Self::Show,
            "season" => Self::Season,
            "episode" => Self::Episode,
            "rest" => Self::Rest,
            "date" => Self::Date,
            "title" => Self::Title,
            "ext" => Self::Ext,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token {
    Text(String),
    /// With the figures a number is filled up to.
    Field(Field, usize),
}

/// `groups`: the names of a regular expression's groups, when there is one.
fn tokens(pattern: &str, reads: bool, groups: Option<&Regex>) -> Result<Vec<Token>, PatternFault> {
    let mut out = Vec::new();
    let mut left = pattern;
    while let Some(open) = left.find('{') {
        if open > 0 {
            out.push(Token::Text(left[..open].to_owned()));
        }
        let end = left[open..].find('}').ok_or(PatternFault::Open)? + open;
        let inside = &left[open + 1..end];
        let unknown = || PatternFault::Unknown(inside.to_owned());
        let (name, width) = match inside.split_once(':') {
            Some((name, width)) => {
                let width = width.trim().parse().ok().filter(|w| (1..=9).contains(w));
                (name.trim(), width.ok_or_else(unknown)?)
            }
            None => (inside.trim(), 0),
        };
        let group = |name: &str| {
            let re = groups?;
            let there = match name.parse::<usize>() {
                Ok(n) => n < re.captures_len(),
                Err(_) => re.capture_names().flatten().any(|n| n == name),
            };
            there.then(|| Field::Group(name.to_owned()))
        };
        let field = Field::of(name)
            .or_else(|| group(name))
            .or_else(|| (reads && name.eq_ignore_ascii_case("any")).then_some(Field::Any));
        out.push(Token::Field(field.ok_or_else(unknown)?, width));
        left = &left[end + 1..];
    }
    if !left.is_empty() {
        out.push(Token::Text(left.to_owned()));
    }
    Ok(out)
}

/// The way a new name is written.
#[derive(Debug, Clone)]
pub(super) struct Written(Vec<Token>);

impl Written {
    pub fn new(pattern: &str, groups: Option<&Regex>) -> Result<Self, PatternFault> {
        let pattern = pattern.trim();
        if pattern.is_empty() {
            return Err(PatternFault::Empty);
        }
        if pattern.contains(['/', '\\']) {
            return Err(PatternFault::Folder);
        }
        Ok(Self(tokens(pattern, false, groups)?))
    }

    pub fn has(&self, field: &Field) -> bool {
        self.0.iter().any(|t| matches!(t, Token::Field(f, _) if f == field))
    }

    /// `value`: the text of a part, with the figures a number is filled up to and what stands right
    /// before it. An empty part takes its separator with it, and the brackets around it.
    pub fn name<'v>(&self, mut value: impl FnMut(&Field, usize, &str) -> Cow<'v, str>) -> String {
        const GAPS: [char; 7] = ['-', '–', '—', '_', '.', ',', '~'];
        let gap = |c: char| c.is_whitespace() || GAPS.contains(&c);
        let mut out = String::with_capacity(96);
        // The text of the pattern `out` ends with, and what is to go from the next one's beginning.
        let (mut own, mut closes, mut first) = (0, None, true);
        for token in &self.0 {
            match token {
                Token::Text(text) => {
                    let mut text = text.as_str();
                    if let Some(close) = closes.take() {
                        text = text.strip_prefix(close).unwrap_or(text);
                    }
                    if first {
                        text = text.trim_start_matches(gap);
                    }
                    out.push_str(text);
                    own = text.len();
                    first &= text.is_empty();
                }
                Token::Field(field, width) => {
                    let text = value(field, *width, &out);
                    if !text.is_empty() {
                        out.push_str(&text);
                        (own, closes, first) = (0, None, false);
                        continue;
                    }
                    if *field == Field::Ext {
                        // A name without an ending needs no dot.
                        let end = out.strip_suffix('.').filter(|_| own > 0).map_or(out.len(), str::len);
                        out.truncate(end);
                        own = 0;
                        continue;
                    }
                    let from = out.len() - own;
                    let mut kept = out[from..].trim_end_matches(gap);
                    for (open, close) in [('(', ')'), ('[', ']'), ('{', '}')] {
                        if let Some(before) = kept.strip_suffix(open) {
                            kept = before.trim_end_matches(gap);
                            closes = Some(close);
                            break;
                        }
                    }
                    own = kept.len();
                    out.truncate(from + own);
                    first |= out.is_empty();
                }
            }
        }
        out
    }
}

/// `n` with at least `width` figures.
pub(super) fn figures(n: u32, width: usize) -> String {
    let mut out = String::with_capacity(12);
    let _ = write!(out, "{n:0width$}");
    out
}

/// Several episodes in one file: "S01E01-E02", "1x01-02".
pub(super) fn episodes(first: u32, last: u32, width: usize, before: &str) -> String {
    let mut out = figures(first, width);
    if last > first {
        out.push('-');
        out.extend(before.chars().last().filter(|c| matches!(c, 'E' | 'e')));
        let _ = write!(out, "{last:0width$}");
    }
    out
}

/// What reads the names: a mask, or an expression.
#[derive(Debug, Clone)]
pub(super) struct Reader {
    pub re: Regex,
    /// How many folders over the file it reads too.
    pub folders: usize,
    /// The group of a part.
    pub at: HashMap<Field, usize>,
}

impl Reader {
    /// "{show}/Сезон {season}/выпуск {episode} - {date} - {title}.{ext}".
    pub fn mask(now: &str) -> Result<Self, PatternFault> {
        let now = now.trim();
        if now.is_empty() {
            return Err(PatternFault::Empty);
        }
        let tokens = tokens(&now.replace('\\', "/"), true, None)?;
        let mut at = HashMap::new();
        let mut re = String::from("^");
        let mut folders = 0;
        for token in &tokens {
            let field = match token {
                Token::Text(text) => {
                    folders += text.matches('/').count();
                    let words: Vec<String> = text.split(char::is_whitespace).map(regex::escape).collect();
                    re.push_str(&words.join(r"\s+").replace(r"\s+\s+", r"\s+"));
                    continue;
                }
                Token::Field(field, _) => field,
            };
            if *field == Field::Any {
                re.push_str("[^/]*?");
                continue;
            }
            if at.insert(field.clone(), at.len() + 1).is_some() {
                return Err(PatternFault::Twice(format!("{field:?}").to_lowercase()));
            }
            re.push_str(match field {
                Field::Season => r"([0-9]{1,4})",
                Field::Episode => r"([0-9]{1,4}(?:\s?-\s?[eE]?[0-9]{1,4})?)",
                Field::Date => r"([0-9]{1,4}[. _-][0-9]{1,2}[. _-][0-9]{1,4})",
                Field::Ext => r"([^/.]+)",
                _ => "([^/]+?)",
            });
        }
        re.push('$');
        Ok(Self { re: build(&re)?, folders, at })
    }

    /// An expression has to fit a whole name, so that nothing of it is lost unseen.
    pub fn expression(now: &str) -> Result<Self, PatternFault> {
        if now.trim().is_empty() {
            return Err(PatternFault::Empty);
        }
        // Alone first: the parentheses around it could mend one that is broken.
        build(now)?;
        let re = build(&format!("^(?:{now})$"))?;
        let mut at = HashMap::new();
        for (group, name) in re.capture_names().enumerate() {
            if let Some(field) = name.and_then(Field::of) {
                at.insert(field, group);
            }
        }
        // A "/" in a set of characters is no folder.
        let (mut folders, mut set, mut skip) = (0, false, false);
        for c in now.chars() {
            match c {
                _ if std::mem::take(&mut skip) => {}
                '\\' => skip = true,
                '[' => set = true,
                ']' => set = false,
                '/' if !set => folders += 1,
                _ => {}
            }
        }
        Ok(Self { re, folders, at })
    }
}

/// Never runs away, whatever is typed: `regex` takes a time in line with the length of the name, and
/// what would take much memory is refused (`rss_match`).
fn build(pattern: &str) -> Result<Regex, PatternFault> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .size_limit(1 << 20)
        .build()
        .map_err(|e| PatternFault::Expression(e.to_string()))
}
