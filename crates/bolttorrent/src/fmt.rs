//! Russian number and time formatting for the UI.

pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} Б")
    } else {
        format!("{v:.1} {}", UNITS[i]).replace('.', ",")
    }
}

pub fn speed(bps: u64) -> String {
    format!("{}/с", bytes(bps))
}

pub fn ago(secs: u64) -> String {
    match secs {
        0..=4 => "только что".to_owned(),
        5..=59 => format!("{secs} с назад"),
        60..=3599 => format!("{} мин назад", secs / 60),
        _ => format!("{} ч назад", secs / 3600),
    }
}

pub fn percent(fraction: f32) -> String {
    format!("{:.0} %", (fraction * 100.0).clamp(0.0, 100.0))
}

/// Russian plural form for a whole number: 1 пир, 2 пира, 5 пиров.
pub fn plural<'a>(n: u64, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match (n % 10, n % 100) {
        (1, r) if r != 11 => one,
        (2..=4, r) if !(12..=14).contains(&r) => few,
        _ => many,
    }
}

/// How many full copies of the release went out: «2,3 копии». A seeder cares about this more
/// than about a ratio: once one full copy is out, the swarm can live without them.
pub fn copies(uploaded: u64, total: u64) -> Option<String> {
    if total == 0 || uploaded == 0 {
        return None;
    }
    let r = uploaded as f64 / total as f64;
    let n = if r < 1.0 {
        format!("{r:.2}")
    } else {
        format!("{r:.1}")
    };
    // A fraction takes the genitive singular in Russian: «0,35 копии», «2,3 копии».
    Some(format!("{} копии", n.replace('.', ",")))
}

/// A duration in words: «меньше минуты», «4 мин», «2 ч 05 мин».
pub fn span(secs: u64) -> String {
    match secs {
        0..=59 => "меньше минуты".to_owned(),
        60..=3599 => format!("{} мин", secs / 60),
        _ => format!("{} ч {:02} мин", secs / 3600, secs / 60 % 60),
    }
}

/// When something happens next: «через 29 мин», «скоро».
pub fn until(secs: u64) -> String {
    match secs {
        0..=59 => "скоро".to_owned(),
        _ => format!("через {}", span(secs)),
    }
}

/// «2,2 МБ/с» → («2,2», «МБ/с»): the number is drawn large, the unit small.
pub fn split_unit(text: &str) -> (String, String) {
    match text.rsplit_once(' ') {
        Some((n, u)) => (n.to_owned(), u.to_owned()),
        None => (text.to_owned(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(bytes(0), "0 Б");
        assert_eq!(bytes(1536), "1,5 КБ");
        assert_eq!(bytes(18_700_000_000), "17,4 ГБ");
        assert_eq!(speed(2 * 1024 * 1024), "2,0 МБ/с");
    }

    #[test]
    fn times() {
        assert_eq!(ago(2), "только что");
        assert_eq!(ago(40), "40 с назад");
        assert_eq!(ago(300), "5 мин назад");
        assert_eq!(ago(7300), "2 ч назад");
        assert_eq!(span(30), "меньше минуты");
        assert_eq!(span(125), "2 мин");
        assert_eq!(span(7500), "2 ч 05 мин");
        assert_eq!(until(20), "скоро");
        assert_eq!(until(1760), "через 29 мин");
    }

    #[test]
    fn words() {
        assert_eq!(plural(1, "пир", "пира", "пиров"), "пир");
        assert_eq!(plural(3, "пир", "пира", "пиров"), "пира");
        assert_eq!(plural(5, "пир", "пира", "пиров"), "пиров");
        assert_eq!(plural(11, "пир", "пира", "пиров"), "пиров");
        assert_eq!(plural(21, "пир", "пира", "пиров"), "пир");
        assert_eq!(plural(112, "пир", "пира", "пиров"), "пиров");
        assert_eq!(percent(0.43), "43 %");
        assert_eq!(
            split_unit("2,2 МБ/с"),
            ("2,2".to_owned(), "МБ/с".to_owned())
        );
    }

    #[test]
    fn copies_of_a_release() {
        let gib = 1u64 << 30;
        assert_eq!(copies(0, gib), None);
        assert_eq!(copies(gib, 0), None);
        assert_eq!(
            copies(40 * gib, 17 * gib + gib / 2),
            Some("2,3 копии".to_owned())
        );
        assert_eq!(copies(gib * 35 / 100, gib), Some("0,35 копии".to_owned()));
    }
}
