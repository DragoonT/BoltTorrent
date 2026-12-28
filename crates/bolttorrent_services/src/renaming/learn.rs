//! The rule behind one corrected name: the person writes for one file what it should be called, and
//! the others follow. Only what the two names prove is taken; where one name would do for two rules,
//! or a word stands in the new one that nobody can place, there is no rule.

use std::ops::Range;

use super::{Choice, Episode, FileOf, How, Kind, Renaming, Shift, Why, parts};

/// Places in the typed name that are told already, with what stands there in a pattern.
#[derive(Default)]
struct Told {
    /// What a pattern writes there, None: the letters as they are.
    pieces: Vec<(Range<usize>, Option<String>)>,
}

impl Told {
    fn is_free(&self, range: &Range<usize>) -> bool {
        self.pieces.iter().all(|(r, _)| range.end <= r.start || range.start >= r.end)
    }

    /// Finds `part` as whole words, where nothing is told yet.
    fn take(&mut self, typed: &str, part: &str, field: &str) -> bool {
        if !part.contains(char::is_alphanumeric) {
            return false;
        }
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let place = typed.match_indices(part).map(|(at, _)| at..at + part.len()).find(|r| {
            self.is_free(r)
                && !(word(typed[..r.start].chars().last()) && word(part.chars().next()))
                && !(word(typed[r.end..].chars().next()) && word(part.chars().last()))
        });
        let found = place.is_some();
        self.pieces.extend(place.map(|r| (r, Some(field.to_owned()))));
        found
    }

    fn sort(&mut self) {
        self.pieces.sort_by_key(|(r, _)| (r.start, r.end));
    }

    /// The stretches nothing is told of.
    fn free(&mut self, len: usize) -> Vec<Range<usize>> {
        self.sort();
        let mut from = 0;
        let mut out = Vec::new();
        for (r, _) in &self.pieces {
            if r.start > from {
                out.push(from..r.start);
            }
            from = from.max(r.end);
        }
        if from < len {
            out.push(from..len);
        }
        out
    }

    fn pattern(&mut self, typed: &str) -> String {
        self.sort();
        let mut out = String::new();
        let mut from = 0;
        for (r, field) in &self.pieces {
            out.push_str(&typed[from..r.start]);
            out.push_str(field.as_deref().unwrap_or(&typed[r.clone()]));
            from = r.end;
        }
        out + &typed[from..] + ".{ext}"
    }
}

/// The numbers in a piece of a name, each with its place.
fn numbers(text: &str, within: Range<usize>) -> Vec<(Range<usize>, u32)> {
    let mut out: Vec<Range<usize>> = Vec::new();
    for (at, c) in text[within.clone()].char_indices().filter(|(_, c)| c.is_ascii_digit()) {
        let at = within.start + at;
        match out.last_mut() {
            Some(last) if last.end == at => last.end += c.len_utf8(),
            _ => out.push(at..at + 1),
        }
    }
    out.into_iter().filter_map(|r| Some((r.clone(), text[r].parse().ok()?))).collect()
}

/// "{episode:2}" for a number written like this one. Two figures are taken for filled up: "12"
/// stands beside "01" far more often than beside "1".
fn field(name: &str, written: &str) -> String {
    match written.len() {
        1 => format!("{{{name}}}"),
        n if written.starts_with('0') => format!("{{{name}:{n}}}"),
        _ => format!("{{{name}:2}}"),
    }
}

impl Renaming {
    /// What `choice` has to become so that file `index` gets the name `typed` and the others are named
    /// in the same way. None: one name does not tell.
    pub fn learn(&self, choice: &Choice, index: usize, typed: &str) -> Option<Choice> {
        let mut file = self.files.iter().find(|f| f.index == index)?;
        let typed = typed.trim();
        let mut ending = &file.name()[file.ending..];
        if let Some((video, own)) = file.follows {
            ending = &file.name()[own..];
            file = &self.files[video];
        }
        let cut = typed.len().checked_sub(ending.len())?;
        if !typed.get(cut..)?.eq_ignore_ascii_case(ending) || typed.contains(['{', '}']) {
            return None;
        }
        let stem = &typed[..cut];
        let read = parts::read(stem, &parts::show_words(choice.show.as_deref().unwrap_or(&self.show)));
        let (first, last, at) = read.episode.clone()?;
        let mut told = Told::default();
        let mut next = Choice { typed: choice.typed.clone(), ..choice.clone() };
        next.typed.remove(&index);
        next.typed.remove(&file.index);

        // The numbers of the new name.
        let mut season = None;
        let mut in_episode = numbers(stem, at.clone());
        if let Some((n, place)) = &read.season {
            let written = match *place == at {
                true if in_episode.is_empty() => return None,
                true => in_episode.remove(0),
                false => numbers(stem, place.clone()).into_iter().find(|(_, m)| m == n)?,
            };
            if written.1 != *n {
                return None;
            }
            told.pieces.push((written.0.clone(), Some(field("season", &stem[written.0]))));
            match file.parts.season {
                // The files of one season are another one's. The specials are none of them.
                Some(found) if found.n != *n && (found.n == 0 || *n == 0) => return None,
                Some(found) => season = (found.n != *n).then_some(*n),
                None => next.season = *n,
            }
        }
        let (from, to) = (in_episode.first()?.0.clone(), in_episode.last()?.0.clone());
        told.pieces.push((from.start..to.end, Some(field("episode", &stem[from]))));
        for place in read.season.iter().map(|(_, p)| p).chain([&at]) {
            // The letters of "S01E02" and «Сезон 1» are the same for all.
            for c in place.clone().filter(|i| stem.is_char_boundary(*i)) {
                let one = c..c + stem[c..].chars().next().map_or(1, char::len_utf8);
                if told.is_free(&one) {
                    told.pieces.push((one, None));
                }
            }
        }

        let found = file.parts.season.map(|s| s.n);
        // The files that get their numbers by the same rule.
        let is_with = |f: &&FileOf| {
            f.index != file.index
                && f.kind == Kind::Episode
                && f.parts.season.map(|s| s.n) == found
                && choice.ticked.get(&f.index) != Some(&false)
                && !choice.typed.contains_key(&f.index)
        };
        // «Episode 0» and the specials stand apart: the others are not in that season for it.
        let is_apart = first == 0
            || read.season.as_ref().is_some_and(|(n, _)| *n == 0)
            || matches!(file.parts.episode, Episode::Found { first: 0, .. } | Episode::Unclear { n: 0, .. });
        let is_another = season.is_some() || found.is_none() && next.season != choice.season;
        if is_apart && is_another && self.files.iter().any(|f| is_with(&f)) {
            return None;
        }
        let by_hand = match file.parts.episode {
            Episode::Found { first: had, last: until, span } => {
                let by = shift(file, (had, until), (first, last), span.range())?;
                // Where the first ones would fall below 1, the season typed is not the season of all.
                let falls = |f: &FileOf| {
                    matches!(f.parts.episode, Episode::Found { first, .. }
                        if first > 0 && first.checked_add_signed(by).is_none_or(|n| n == 0))
                };
                if by < 0 && self.files.iter().filter(is_with).any(falls) {
                    return None;
                }
                // Of this season's files only: the others may be counted otherwise.
                let shift = Shift { season, by };
                let had_one = choice.numbers(found).1 != 0 || next.seasons.contains_key(&found);
                if shift != Shift::default() || had_one {
                    next.seasons.insert(found, shift);
                }
                None
            }
            _ if first != last => return None,
            _ => Some(self.around(file, first)?),
        };
        match &by_hand {
            None => {
                let shown = |s: &Option<super::Span>| s.map(|s| file.shown(&s).into_owned()).unwrap_or_default();
                // All of the rest has the date in it.
                if !told.take(stem, &file.rest(&file.parts), "{rest}") {
                    told.take(stem, &shown(&file.parts.title), "{title}");
                    told.take(stem, &shown(&file.parts.date), "{date}");
                }
            }
            Some((_, rest)) => {
                told.take(stem, rest, "{rest}");
            }
        }
        // What stands before them is the show.
        let show = choice.show.as_deref().unwrap_or(&self.show);
        let named = told.take(stem, show, "{show}");
        let words = |r: &Range<usize>| stem[r.clone()].contains(char::is_alphanumeric);
        let left: Vec<Range<usize>> = told.free(stem.len()).into_iter().filter(words).collect();
        match left.as_slice() {
            [] => {}
            [one] if !named && one.start == 0 => {
                let text = stem[one.clone()].trim_end_matches(|c: char| !c.is_alphanumeric() && !")]!?".contains(c));
                // A word of this file's own name would be given to all, and so would a new title of its own:
                // the old one has to be there still, else it may be what was changed.
                let titled = file.parts.title.is_some() || by_hand.as_ref().is_some_and(|(_, rest)| !rest.is_empty());
                let kept = told.pieces.iter().any(|(_, f)| matches!(f.as_deref(), Some("{rest}" | "{title}")));
                if titled && !kept {
                    return None;
                }
                if file.name()[..file.ending].to_lowercase().contains(&text.to_lowercase()) {
                    return None;
                }
                next.show = Some(text.to_owned());
                told.pieces.push((0..text.len(), Some("{show}".into())));
            }
            _ => return None,
        }

        let becomes = told.pattern(stem);
        next.how = match by_hand {
            None => How::Auto { pattern: becomes },
            Some((now, _)) => How::Mask { now, becomes },
        };
        self.proves(&next, file, stem).then_some(next)
    }

    /// The rule gives this file the typed name, and a mask reads one more at least.
    fn proves(&self, next: &Choice, file: &FileOf, stem: &str) -> bool {
        let Ok(lines) = self.plan(next) else { return false };
        let name = format!("{stem}{}", &file.name()[file.ending..]);
        let is_right = |l: &super::Line| match &l.new {
            Some(new) => *new == name,
            None => l.why == Some(Why::Unchanged) && l.old == name,
        };
        let others = || {
            let both = lines.iter().zip(&self.files);
            both.filter(|(l, f)| f.index != file.index && f.kind == Kind::Episode && l.why != Some(Why::NoMatch))
                .count()
        };
        lines.iter().any(|l| l.index == file.index && is_right(l))
            && (matches!(next.how, How::Auto { .. }) || others() > 0)
    }

    /// A mask around the number `n` of the old name, when it stands there once, and what is behind it.
    fn around(&self, file: &FileOf, n: u32) -> Option<(String, String)> {
        let name = &file.name()[..file.ending];
        let dates = parts::dates(name);
        let mut places = numbers(name, 0..name.len())
            .into_iter()
            .filter(|(r, m)| *m == n && dates.iter().all(|d| r.end <= d.start || r.start >= d.end));
        let (place, _) = places.next()?;
        if places.next().is_some() || name.contains(['{', '}']) {
            return None;
        }
        let (before, after) = (&name[..place.start], &name[place.end..]);
        let begins = before.to_lowercase();
        let alike = self.files.iter().any(|f| {
            f.index != file.index
                && f.kind == Kind::Episode
                && f.name().to_lowercase().strip_prefix(&begins).is_some_and(|a| a.starts_with(|c: char| c.is_ascii_digit()))
        });
        let mut now = if alike {
            before.to_owned()
        } else {
            // The others begin otherwise: only the marks right before the number are kept.
            let end = before.trim_end_matches(|c: char| !c.is_alphanumeric()).len();
            format!("{{any}}{}", &before[end..])
        };
        let rest = after.trim_start_matches(|c: char| !c.is_alphanumeric() && !"([".contains(c));
        now += "{episode}";
        now += &after[..after.len() - rest.len()];
        if !rest.is_empty() {
            now += "{rest}";
        }
        now += ".{ext}";
        Some((now, super::spaced(rest, !name.contains(' ')).into_owned()))
    }
}

/// What is added to the numbers. None when the typed one stands somewhere else in the old name: then either
/// the wrong number was found, or the episodes are counted anew. A date has no numbers of episodes.
fn shift(file: &FileOf, had: (u32, u32), now: (u32, u32), place: Range<usize>) -> Option<i32> {
    let by = i32::try_from(i64::from(now.0) - i64::from(had.0)).ok()?;
    if had.1.checked_add_signed(by) != Some(now.1) {
        return None;
    }
    if by == 0 {
        return Some(0);
    }
    let dates = parts::dates(&file.name()[..file.ending]);
    let elsewhere = numbers(file.name(), 0..file.ending).into_iter().any(|(r, n)| {
        let apart = |other: &Range<usize>| r.end <= other.start || r.start >= other.end;
        n == now.0 && apart(&place) && dates.iter().all(apart)
    });
    (!elsewhere).then_some(by)
}
