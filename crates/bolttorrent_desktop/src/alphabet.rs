//! Names in the order of the alphabet (issue #168), not of the letters' codes: "ё" beside "е", "č" beside "c", and
//! numbers by their value. One order for every language, close to what each of them has; nothing is allocated,
//! for thousands of names are sorted at once.

use std::cmp::Ordering;

/// How two names follow one another in every list: by their letters without marks and case, digits by value;
/// of equal ones the letter without a mark is first, then the small one.
pub fn cmp_names(a: &str, b: &str) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let lower = |s: &str, t: &str| {
        s.chars().flat_map(char::to_lowercase).cmp(t.chars().flat_map(char::to_lowercase))
    };
    Parts::of(a).cmp(Parts::of(b)).then_with(|| lower(a, b)).then_with(|| b.cmp(a))
}

/// A letter's place in the alphabet, or a number.
#[derive(Clone, Copy, Debug)]
enum Part<'a> {
    Letter(u32),
    /// Its digits, without the zeros before them.
    Number(&'a str),
}

impl Ord for Part<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Beside a letter any number stands where the digits do.
        let place = |p: &Self| match p {
            Part::Letter(l) => *l,
            Part::Number(_) => place_of('0'),
        };
        match (self, other) {
            (Part::Number(a), Part::Number(b)) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (a, b) => place(a).cmp(&place(b)),
        }
    }
}

impl PartialOrd for Part<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Part<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Part<'_> {}

struct Parts<'a> {
    rest: &'a str,
    /// The second of two letters written as one: "æ".
    second: Option<char>,
}

impl<'a> Parts<'a> {
    fn of(rest: &'a str) -> Self {
        Self { rest, second: None }
    }
}

impl<'a> Iterator for Parts<'a> {
    type Item = Part<'a>;

    fn next(&mut self) -> Option<Part<'a>> {
        if let Some(c) = self.second.take() {
            return Some(Part::Letter(place_of(c)));
        }
        loop {
            let c = self.rest.chars().next()?;
            if c.is_ascii_digit() {
                let end = self.rest.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(self.rest.len());
                let (digits, rest) = self.rest.split_at(end);
                self.rest = rest;
                return Some(Part::Number(digits.trim_start_matches('0')));
            }
            self.rest = &self.rest[c.len_utf8()..];
            if c.is_ascii() {
                return Some(Part::Letter(u32::from(c.to_ascii_lowercase()) * 4));
            }
            let c = match c {
                // The other alphabet most names are in, without the tables of all the others.
                'а'..='я' => c,
                'А'..='Я' => char::from_u32(c as u32 + 0x20).unwrap_or(c),
                c => c.to_lowercase().next().unwrap_or(c),
            };
            if matches!(c, 'а'..='я') && c != 'и' {
                return Some(Part::Letter(u32::from(c) * 4));
            }
            // A Mac's names have the mark as a character of its own, after the letter.
            if ('\u{300}'..='\u{36f}').contains(&c) {
                continue;
            }
            // Of those only "й" is a letter of its own.
            if c == 'и' && self.rest.starts_with('\u{306}') {
                return Some(Part::Letter(place_of('й')));
            }
            let (first, second) = plain(c);
            self.second = second;
            return Some(Part::Letter(place_of(first)));
        }
    }
}

/// By the code, but for the Cyrillic letters that have theirs after "я" and their place before it.
fn place_of(c: char) -> u32 {
    let (after, step) = match c {
        'ђ' | 'ѓ' => ('д', 1),
        'є' => ('е', 1),
        'ѕ' => ('з', 1),
        'і' => ('и', 1),
        'ї' => ('и', 2),
        'ј' => ('и', 3),
        'љ' => ('л', 1),
        'њ' => ('н', 1),
        'ћ' | 'ќ' => ('т', 1),
        'ў' => ('у', 1),
        'џ' => ('ч', 1),
        c => (c, 0),
    };
    u32::from(after) * 4 + step
}

/// A small letter without its mark; two where it is two in one.
fn plain(c: char) -> (char, Option<char>) {
    let one = match c {
        'ё' | 'ѐ' => 'е',
        'ґ' => 'г',
        'ѝ' => 'и',
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ǎ' | 'ạ'..='ặ' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' | 'ð' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' | 'ẹ'..='ệ' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' | 'ǧ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' | 'ǐ' | 'ỉ' | 'ị' => 'i',
        'ĵ' => 'j',
        'ķ' | 'ǩ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ơ' | 'ǒ' | 'ọ'..='ợ' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ư' | 'ǔ' | 'ụ'..='ự' => 'u',
        'ŵ' | 'ẁ' | 'ẃ' | 'ẅ' => 'w',
        'ý' | 'ÿ' | 'ŷ' | 'ỳ'..='ỹ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        'ά' => 'α',
        'έ' => 'ε',
        'ή' => 'η',
        'ί' | 'ϊ' | 'ΐ' => 'ι',
        'ό' => 'ο',
        'ύ' | 'ϋ' | 'ΰ' => 'υ',
        'ώ' => 'ω',
        'ς' => 'σ',
        'ß' => return ('s', Some('s')),
        'æ' => return ('a', Some('e')),
        'œ' => return ('o', Some('e')),
        c => c,
    };
    (one, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_order(names: &[&str]) {
        let mut v: Vec<&str> = names.iter().rev().copied().collect();
        v.sort_by(|a, b| cmp_names(a, b));
        assert_eq!(v, names);
        for (i, a) in names.iter().enumerate() {
            for (j, b) in names.iter().enumerate() {
                assert_eq!(cmp_names(a, b), i.cmp(&j), "{a} {b}");
            }
        }
    }

    #[test]
    fn letters_with_marks_stand_beside_those_without() {
        in_order(&["Ежи", "Ёлка", "Ель", "ель и ёлка", "Жук", "Иней", "Йод", "Кот", "Яблоко"]);
        in_order(&["Cable", "Čapek", "Cz", "Zebra"]);
        in_order(&["Apfel", "Äpfel", "Etat", "État", "Strasse", "straße", "Zug"]);
        in_order(&["Біла", "Ґанок", "Дім", "Ера", "Єва", "Жаба", "Зима", "Ирій", "Ім'я", "Їжак", "Йти", "Яр"]);
        // As a Mac writes them, the mark apart.
        in_order(&["Е\u{308}лка", "Ель", "Иней", "И\u{306}од", "Кот"]);
    }

    #[test]
    fn numbers_go_by_their_value() {
        in_order(&["Alpha", "part 2", "Part 3", "part 10", "part 10 b", "part 100"]);
        in_order(&["S01E02", "S1E3", "S01E10", "S2E1"]);
        in_order(&["", " ", "007", "7", "8", "a"]);
        assert_eq!(cmp_names("a", "A"), Ordering::Less);
        assert_eq!(cmp_names("a", "a"), Ordering::Equal);
    }

    /// With `--nocapture` it tells how long they take.
    #[test]
    fn three_thousand_names_have_one_order() {
        let names: Vec<String> = (0..3000u32)
            .map(|i| {
                let n = i.wrapping_mul(2_654_435_761) >> 8;
                let word = ["The.Paper.Boats", "Ёлки и сосны", "ubuntu", "Čapek", "Гарри"][n as usize % 5];
                format!("{word} S{:02}E{} [1080p] {}", n % 9, n % 40, n % 1000)
            })
            .collect();
        let at = std::time::Instant::now();
        let mut a = names.clone();
        a.sort_by(|x, y| cmp_names(x, y));
        println!("3000 names: {:?}", at.elapsed());
        let mut b: Vec<String> = names.into_iter().rev().collect();
        b.sort_by(|x, y| cmp_names(x, y));
        assert_eq!(a, b, "the same whatever order they came in");
    }
}
