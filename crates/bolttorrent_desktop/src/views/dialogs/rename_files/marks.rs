//! The parts of a name (the show, the season, the episode, the date, the title), marked alike in the old name and in the new
//! one, with their words under them.

use std::ops::Range;

use bolttorrent_services::renaming::{At, Episode, Parts, Span};
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Entity, FontWeight, IntoElement as _, ParentElement as _, Pixels, SharedString,
    Styled as _, TextAlign, TextRun, Window, canvas, component::input::InputState, div, fill, point, px, size,
};

use super::plan::{Reading, words};
use crate::theme::Words as _;
use crate::{
    theme::{self, Palette},
    views::{dialogs::rich, tablo::text_width},
};

/// A part, by its bytes in the text it is marked in.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub range: Range<usize>,
    /// Its place in `words`.
    pub word: usize,
}

const SHOW: usize = 0;
const SEASON: usize = 1;
const EPISODE: usize = 2;
const DATE: usize = 3;
const TITLE: usize = 4;

/// The size of the letters, and the height of the line they stand in; the words under them take the rest.
pub const LETTERS: f32 = 14.;
const LINE: f32 = 24.;
const UNDER: f32 = 15.;

pub fn height() -> f32 {
    theme::fs(LINE).as_f32() + theme::fs(UNDER).as_f32()
}

/// The old name of file `at`, from the folder that tells its season on, with its parts; and where its own name begins and ends.
pub fn of_old(r: &Reading, at: usize, parts: &Parts) -> (String, Vec<Mark>, Range<usize>) {
    let file = &r.files[at];
    let from = match parts.season.map(|s| s.span.at) {
        Some(At::Folder(depth)) => depth as usize,
        _ => file.path.len() - 1,
    };
    let mut text = String::new();
    let mut begins = Vec::new();
    for (i, part) in file.path[from..].iter().enumerate() {
        if i > 0 {
            text.push_str(" / ");
        }
        begins.push(text.len());
        text.push_str(part);
    }
    let own = *begins.last().unwrap_or(&0);
    let place = |span: Span| {
        let begin = match span.at {
            At::Name => own,
            At::Folder(depth) => *begins.get((depth as usize).checked_sub(from)?)?,
            At::Torrent => return None,
        };
        Some(begin + span.range().start..begin + span.range().end)
    };
    let episode = match parts.episode {
        Episode::Found { span, .. } | Episode::Unclear { span, .. } => Some(span),
        Episode::None => None,
    };
    let all = [
        (parts.show, SHOW),
        (parts.season.map(|s| s.span), SEASON),
        (episode, EPISODE),
        (parts.date, DATE),
        (parts.title, TITLE),
    ];
    let marks = all.into_iter().filter_map(|(span, word)| Some(Mark { range: place(span?)?, word })).collect();
    let ends = own + file.stem();
    (text, tidy(marks), own..ends)
}

/// The same parts where they stand in the new name `text`.
pub fn of_new(r: &Reading, at: usize, parts: &Parts, show: &str, text: &str) -> Vec<Mark> {
    let mut marks: Vec<Mark> = Vec::new();
    let mut put = |range: Range<usize>, word: usize| {
        let free = marks.iter().all(|m| range.end <= m.range.start || range.start >= m.range.end);
        if free && !range.is_empty() {
            marks.push(Mark { range, word });
        }
    };
    let spaced = |s: &str| s.replace(['.', '_'], " ");
    for (part, word) in [(parts.title, TITLE), (parts.date, DATE)] {
        let Some(part) = part.map(|s| r.text(at, &s)).filter(|s| !s.is_empty()) else { continue };
        if let Some((from, found)) =
            text.rfind(part).map(|i| (i, part.len())).or_else(|| text.rfind(&spaced(part)).map(|i| (i, part.len())))
        {
            put(from..from + found, word);
        }
    }
    if let Some(from) = text.find(show).filter(|_| !show.is_empty()) {
        put(from..from + show.len(), SHOW);
    }
    if let Some((season, episode)) = numbers(text, parts) {
        season.into_iter().for_each(|s| put(s, SEASON));
        put(episode, EPISODE);
    }
    tidy(marks)
}

/// "S01" and "E02", "1" and "02" of "1x02", «Серия 2»; else the number itself.
fn numbers(text: &str, parts: &Parts) -> Option<(Option<Range<usize>>, Range<usize>)> {
    use std::sync::LazyLock;
    static PAIR: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?i)\b(s\d{1,4})\s?(e\d{1,4}(?:-?e?\d{1,4})?)\b|\b(\d{1,3})x(\d{2,4}(?:-\d{2,4})?)\b").unwrap()
    });
    static WORD: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)\b(?:episodes?|ep\.?|e|серия|серии|выпуски?|эпизоды?)\s?\d{1,4}(?:\s?-\s?\d{1,4})?\b|\b\d{1,4}-?[йя]?\s(?:серия|выпуск)\b",
        )
        .unwrap()
    });
    if let Some(c) = PAIR.captures(text) {
        let group = |a: usize, b: usize| c.get(a).or(c.get(b)).map(|m| m.range());
        return Some((group(1, 3), group(2, 4)?));
    }
    if let Some(m) = WORD.find(text) {
        return Some((None, m.range()));
    }
    let Episode::Found { first, .. } = parts.episode else { return None };
    let figures = |c: char| c.is_ascii_digit();
    let mut from = 0;
    for part in text.split(|c: char| !figures(c)) {
        let range = from..from + part.len();
        // One byte or more of what parted them.
        from = range.end + text[range.end..].chars().next().map_or(0, char::len_utf8);
        if part.parse() == Ok(first) {
            return Some((None, range));
        }
    }
    None
}

fn tidy(mut marks: Vec<Mark>) -> Vec<Mark> {
    marks.retain(|m| !m.range.is_empty());
    marks.sort_by_key(|m| m.range.start);
    marks
}

/// Paints the marks at `places` (what `from` and `to` of each are, in the window) over the line that begins at `top` in `b`,
/// and the words under them.
fn paint(places: &[(Pixels, Pixels, usize)], top: Pixels, b: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
    let all = words();
    let line = theme::fs(LINE);
    let mut end = b.left();
    for (i, (from, to, word)) in places.iter().enumerate() {
        // A little air round the letters; two parts that touch ("S01E01") share a hairline instead.
        let touches = |other: Option<&(Pixels, Pixels, usize)>, side: fn(&(Pixels, Pixels, usize)) -> Pixels, own: Pixels| {
            other.is_some_and(|o| (side(o) - own).abs() < px(1.))
        };
        let before = if touches(i.checked_sub(1).and_then(|i| places.get(i)), |o| o.1, *from) { px(-0.5) } else { px(2.) };
        let after = if touches(places.get(i + 1), |o| o.0, *to) { px(-0.5) } else { px(2.) };
        let at = Bounds::new(point(*from - before, top), size(*to - *from + before + after, line));
        let at = at.intersect(&b);
        if at.size.width <= px(0.) {
            continue;
        }
        window.paint_quad(fill(at, p.text.opacity(0.1)).corner_radii(theme::r(4.)));
        let text: SharedString = all[*word].1.into();
        let run = TextRun {
            len: text.len(),
            font: theme::font_of(theme::font_text()),
            color: p.text_3,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window.text_system().shape_line(text, theme::fs(11.), &[run], None);
        let wide = shaped.width();
        let middle = (*from + *to) / 2.;
        let left = (middle - wide / 2.).max(end);
        // Pushed aside by the word before it, it would stand under another part.
        if left > *to || left + wide > b.right() {
            continue;
        }
        let _ = shaped.paint(point(left, top + line), theme::fs(UNDER), TextAlign::Left, None, window, cx);
        end = left + wide + px(6.);
    }
}

/// The old name as a line of text; one that is too long ends in «…».
pub fn old_line(r: &Reading, at: usize, parts: &Parts, p: &Palette) -> AnyElement {
    let (text, marks, own) = of_old(r, at, parts);
    let (folder, rest) = text.split_at(own.start);
    let (stem, ending) = rest.split_at(own.end - own.start);
    let medium = FontWeight::MEDIUM;
    let words = rich(
        &[
            (folder, Some((p.text_2, medium))),
            (stem, Some((p.text, medium))),
            (ending, Some((p.text_3, medium))),
        ],
        p.text,
    );
    let own_p = *p;
    let over = canvas(
        |b, _, _| b,
        move |b, _, window, cx| {
            let to = |i: usize, window: &Window| {
                b.left() + px(text_width(window, &text[..i], theme::fs(LETTERS), medium))
            };
            let places: Vec<_> =
                marks.iter().map(|m| (to(m.range.start, window), to(m.range.end, window), m.word)).collect();
            window.with_content_mask(Some(ContentMask { bounds: b.dilate(px(2.)) }), |window| {
                paint(&places, b.top(), b, &own_p, window, cx)
            });
        },
    );
    div()
        .relative()
        .w_full()
        .h(px(height()))
        .child(div().w_full().truncate().text(LETTERS, LINE).child(words))
        // Over the letters, as in the box of the new name.
        .child(over.cover())
        .into_any_element()
}

/// What lies over the text box of the new name: its marks, where the box has its letters now, and its ending after them.
pub fn over_box(state: &Entity<InputState>, marks: Vec<Mark>, ending: String, p: &Palette) -> AnyElement {
    let (state, p) = (state.clone(), *p);
    canvas(
        |b, _, _| b,
        move |b, _, window, cx| {
            let s = state.read(cx);
            let len = s.value().len();
            let of = |range: Range<usize>| s.range_to_bounds(&range).filter(|_| range.end <= len);
            let places: Vec<_> =
                marks.iter().filter_map(|m| of(m.range.clone()).map(|at| (at.left(), at.right(), m.word))).collect();
            // The letters stand where the box has put them.
            let line = theme::fs(LINE);
            let end = of(len..len);
            let top = end.map_or(b.top(), |at| at.center().y - line / 2.).max(b.top());
            let end = end.map(|at| at.right());
            window.with_content_mask(Some(ContentMask { bounds: b.dilate(px(2.)) }), |window| {
                paint(&places, top, b, &p, window, cx);
                let Some(end) = end else { return };
                let run = TextRun {
                    len: ending.len(),
                    font: theme::font_of(theme::font_text()),
                    color: p.text_3,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window.text_system().shape_line(ending.into(), theme::fs(LETTERS), &[run], None);
                if end + shaped.width() <= b.right() {
                    let _ = shaped.paint(point(end + px(3.), top), line, TextAlign::Left, None, window, cx);
                }
            });
        },
    )
    .cover()
    .into_any_element()
}

/// The line the letters of the box stand in.
pub fn line() -> Pixels {
    theme::fs(LINE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::{FileRow, Priority},
        views::dialogs::rename_files::plan::{Want, work},
    };

    #[test]
    fn a_part_is_marked_in_both_names() {
        let row = FileRow {
            index: 0,
            path: vec!["Сезон 1".into(), "выпуск 1 - 01.03.2024 - Первый огонь.mkv".into()],
            length: 1,
            have_bytes: 0,
            included: true,
            priority: Priority::Normal,
            folder: None,
            check: None,
            deleted: false,
            apart: false,
            found: None,
        };
        let r = Reading::new("Шоу", &[row], &[], ".!qB");
        let parts = work(&r, &Want::default()).rows[0].parts;
        let told = |text: &str, marks: &[Mark]| -> Vec<(String, usize)> {
            marks.iter().map(|m| (text[m.range.clone()].to_owned(), m.word)).collect()
        };
        let of = |list: &[(&str, usize)]| list.iter().map(|(t, w)| (t.to_string(), *w)).collect::<Vec<_>>();
        let (text, marks, own) = of_old(&r, 0, &parts);
        assert_eq!(text, "Сезон 1 / выпуск 1 - 01.03.2024 - Первый огонь.mkv");
        assert_eq!(&text[own], "выпуск 1 - 01.03.2024 - Первый огонь");
        let rest = [("01.03.2024", DATE), ("Первый огонь", TITLE)];
        assert_eq!(told(&text, &marks), of(&[&[("Сезон 1", SEASON), ("выпуск 1", EPISODE)][..], &rest].concat()));
        for (new, first) in [
            ("Шоу - S01E01 - 01.03.2024 - Первый огонь", vec![("Шоу", SHOW), ("S01", SEASON), ("E01", EPISODE)]),
            ("1x01 01.03.2024 Первый огонь", vec![("1", SEASON), ("01", EPISODE)]),
            ("Серия 1 01.03.2024 Первый огонь", vec![("Серия 1", EPISODE)]),
            ("№1 01.03.2024 Первый огонь", vec![("1", EPISODE)]),
        ] {
            let marks = of_new(&r, 0, &parts, "Шоу", new);
            assert_eq!(told(new, &marks), of(&[&first[..], &rest].concat()), "{new}");
        }
        assert_eq!(of_new(&r, 0, &parts, "Шоу", "Ё"), []);
    }
}
