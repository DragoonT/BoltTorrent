use super::*;
use crate::rss::{PreviewItem, RssOptions, rule_preview};

/// The kind in a few letters: "s1e4", "s1e4-6", "S1", "S1-3", "w1:1-8", "n5", "date", "version", "-".
fn short(k: Kind) -> String {
    let span = |a: u32, b: u32| if a == b { a.to_string() } else { format!("{a}-{b}") };
    match k {
        Kind::Episodes { season, first, last, cross } => {
            format!("{}{season}e{}", if cross { "x" } else { "s" }, span(first, last))
        }
        Kind::Season { first, last } => format!("S{}", span(first, last)),
        Kind::Words { season, episodes } => format!(
            "w{}:{}",
            season.map_or("-".into(), |s| s.to_string()),
            episodes.map_or("-".into(), |(a, b)| span(a, b))
        ),
        Kind::Number(n) => format!("n{n}"),
        Kind::Date => "date".into(),
        Kind::Version => "version".into(),
        Kind::Plain => "-".into(),
    }
}

/// Title, its name, its kind, its marks.
const SHAPES: &[(&str, &str, &str, &str)] = &[
    // The usual ones, with spaces, dots and underscores.
    ("Open Movie S01E04 1080p WEB", "Open Movie", "s1e4", "1080p WEB"),
    ("Open.Movie.S01E04.1080p.WEB-DL.x265-GROUP", "Open Movie", "s1e4", "1080p WEB-DL x265 GROUP"),
    ("open_movie_s1e4_720p_hdtv", "open movie", "s1e4", "720p hdtv"),
    ("Open.Movie.S01E04.The.One.With.a.Name.2160p.WEBRip.H.265-NTb.mkv", "Open Movie", "s1e4", "2160p WEBRip H.265 NTb"),
    ("Open Movie S01.E04 1080p", "Open Movie", "s1e4", "1080p"),
    ("Open Movie - S01E04 - Pilot [1080p] [HEVC]", "Open Movie", "s1e4", "1080p HEVC"),
    ("Open.Movie.S01E04E05.1080p.BluRay.x264-GRP", "Open Movie", "s1e4-5", "1080p BluRay x264 GRP"),
    ("Open.Movie.S01E04-E06.1080p", "Open Movie", "s1e4-6", "1080p"),
    ("Open Movie S01E04-06 WEB-DL", "Open Movie", "s1e4-6", "WEB-DL"),
    ("Open.Movie.S01E04v2.1080p", "Open Movie", "s1e4", "1080p"),
    ("Open.Movie.S01E04.PROPER.REPACK.720p.HDTV.x264-AAA", "Open Movie", "s1e4", "720p HDTV x264 AAA"),
    ("Open Movie S12E104 480p", "Open Movie", "s12e104", "480p"),
    ("Open Movie S2024E05 1080p", "Open Movie", "s2024e5", "1080p"),
    ("Open Movie 1x04 HDTV XviD", "Open Movie", "x1e4", "HDTV XviD"),
    ("Open.Movie.10x04.720p", "Open Movie", "x10e4", "720p"),
    // Seasons.
    ("Open.Movie.S01.1080p.WEB-DL.DDP5.1.H.264-GRP", "Open Movie", "S1", "1080p WEB-DL H.264 GRP"),
    ("Open Movie S01-S03 COMPLETE 720p", "Open Movie", "S1-3", "720p"),
    ("Open Movie Season 1 Complete 1080p", "Open Movie", "w1:-", "1080p"),
    ("Open Movie Season 2 Episode 7 720p", "Open Movie", "w2:7", "720p"),
    // Russian trackers.
    (
        "Открытое кино / Open Movie / Сезон: 1 / Серии: 1-8 из 10 (Иван Иванов) [2024, драма, WEB-DL 1080p] MVO (LostFilm)",
        "Открытое кино",
        "w1:1-8",
        "1080p WEB-DL MVO LostFilm",
    ),
    ("Открытое кино (Сезон 1 / Серии 1-8) WEBRip", "Открытое кино", "w1:1-8", "WEBRip"),
    ("Открытое кино 2 сезон 3 серия 1080p", "Открытое кино", "w2:3", "1080p"),
    ("Открытое кино [S02] серия 3 WEB-DLRip", "Открытое кино", "w2:3", "WEB-DLRip"),
    ("Открытое кино (Open Movie) S01E04 HDRip Кураж-Бамбей", "Открытое кино (Open Movie)", "s1e4", "HDRip Кураж-Бамбей"),
    ("Ёлки.S01E04.1080p.WEB-DL.Rus.Eng", "Ёлки", "s1e4", "1080p WEB-DL Rus Eng"),
    ("Открытое кино. Выпуск 12 (2026) HDTV", "Открытое кино", "w-:12", "HDTV"),
    // Dates.
    ("The.Daily.Thing.2026.12.11.Some.Guest.1080p.WEB.h264-EDITH", "The Daily Thing", "date", "1080p WEB h264 EDITH"),
    ("The Daily Thing 2026-12-11 720p", "The Daily Thing", "date", "720p"),
    ("Вечерний разговор 11.12.2026 HDTV", "Вечерний разговор", "date", "HDTV"),
    ("Arch Linux 2026.12.01 x86_64", "Arch Linux", "date", ""),
    // The number alone, and who made it in front.
    ("[SubGroup] Open Movie - 05 [1080p][HEVC].mkv", "Open Movie", "n5", "1080p HEVC SubGroup"),
    ("[SubGroup] Open Movie - 12v2 (720p)", "Open Movie", "n12", "720p SubGroup"),
    // Years: of the release, of the name, of both.
    ("The Flash 2014 S01E04 720p", "The Flash 2014", "s1e4", "720p"),
    ("The Flash (2014) S01E04 720p", "The Flash (2014)", "s1e4", "720p"),
    ("Night of the Living Dead (1968) 1080p BDRip", "Night of the Living Dead (1968)", "-", "1080p BDRip"),
    ("Nosferatu (1922), restored", "Nosferatu (1922)", "-", ""),
    ("Blade.Runner.2049.2017.2160p.UHD.BluRay.x265-GRP", "Blade Runner 2049 2017", "-", "2160p UHD BluRay x265 GRP"),
    ("1917 2019 1080p WEB-DL", "1917 2019", "-", "1080p WEB-DL"),
    ("2012 1080p BluRay", "2012", "-", "1080p BluRay"),
    // Names that hold a word of a mark, a number, a point, an apostrophe.
    ("Charlotte's Web 1080p BluRay", "Charlotte's Web", "-", "1080p BluRay"),
    ("Mr. Robot S01E04 1080p", "Mr. Robot", "s1e4", "1080p"),
    ("9-1-1 S02E03 720p WEB", "9-1-1", "s2e3", "720p WEB"),
    ("Spider-Man S01E04 DVDRip", "Spider-Man", "s1e4", "DVDRip"),
    ("Big Buck Bunny 4K", "Big Buck Bunny", "-", "4K"),
    // 1920x1080 is no episode.
    ("Open Movie 1920x1080 x264", "Open Movie 1920x1080", "-", "x264"),
    // No series: a system, a program.
    ("Fedora Workstation 43 Live x86_64", "Fedora Workstation", "version", "Live x86_64"),
    ("ubuntu-24.04.1-desktop-amd64.iso", "ubuntu", "version", "desktop amd64"),
    ("Debian 12.9 DVD amd64", "Debian", "version", "DVD amd64"),
    ("openSUSE Tumbleweed 20261205", "openSUSE Tumbleweed", "version", ""),
    ("Fedora-Workstation-Live-x86_64-43", "Fedora-Workstation-Live-x86 64", "version", ""),
    // The number first, and nothing to read at all.
    ("S01E04 Open Movie 1080p", "Open Movie", "s1e4", "1080p"),
    ("Blender Open Movies collection", "Blender Open Movies collection", "-", ""),
    ("1080p", "1080p", "-", ""),
    ("", "", "-", ""),
    ("???", "", "-", ""),
];

#[test]
fn titles_are_taken_apart() {
    let mut wrong = Vec::new();
    for (title, name, kind, marks) in SHAPES {
        let r = parse(title);
        let said = r.marks.iter().map(|m| m.text.as_str()).collect::<Vec<_>>().join(" ");
        let got = (r.name.as_str(), short(r.kind), said.as_str());
        if got != (*name, (*kind).to_owned(), *marks) {
            wrong.push(format!("{title:?}\n   got {got:?}\n  want {:?}", (name, kind, marks)));
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

fn takes(rule: &Rule, title: &str) -> bool {
    let item = PreviewItem { id: "1", feed_id: "f", title, when: 1 };
    !rule_preview(rule, &RssOptions::default(), &[item]).expect("a rule that reads").is_empty()
}

/// A rule made of a title takes that title, with all of its marks and with none, from wherever
/// it starts.
#[test]
fn a_rule_takes_the_title_it_was_made_of() {
    let mut wrong = Vec::new();
    for (title, ..) in SHAPES {
        let r = parse(title);
        for on in [true, false] {
            for from in r.starts().into_iter().filter(|s| *s != Start::Next) {
                let rule = r.rule(&r.name, &vec![on; r.marks.len()], from);
                if rule.must_contain.is_empty() {
                    continue;
                }
                if !takes(&rule, title) {
                    wrong.push(format!("{title:?}, {from:?}, marks {on}: {:?} {:?}", rule.must_contain, rule.episode_filter));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// What comes next in the feed is taken; other shows, qualities and what came before are not.
#[test]
fn a_rule_takes_the_next_ones_and_nothing_else() {
    let check = |title: &str, from: Start, yes: &[&str], no: &[&str]| {
        let r = parse(title);
        let rule = r.rule(&r.name, &r.usual_marks(&[]), from);
        for t in yes {
            assert!(takes(&rule, t), "{title:?} takes {t:?}: {:?} {:?}", rule.must_contain, rule.episode_filter);
        }
        for t in no {
            assert!(!takes(&rule, t), "{title:?} leaves {t:?}: {:?} {:?}", rule.must_contain, rule.episode_filter);
        }
    };
    check(
        "House.S01E04.1080p.WEB",
        Start::This,
        &["House.S01E04.1080p.BluRay", "House S01E05 1080p", "House.S02E01.1080p.WEB"],
        &["House.of.the.Dragon.S01E05.1080p", "House.S01E03.1080p", "House.S01E05.720p", "House.S01.1080p.WEB"],
    );
    check(
        "House.S01E04E05.1080p",
        Start::Next,
        &["House.S01E06.1080p", "House.S02E01.1080p"],
        &["House.S01E04E05.1080p", "House.S01E05.1080p"],
    );
    check("House S02E04", Start::Season, &["House S02E01", "House S03E01"], &["House S01E09"]);
    check("House S02E04", Start::All, &["House S01E01", "House S03E01"], &["House S01"]);
    check("Open Movie 1x04 720p", Start::This, &["Open Movie 1x05 720p", "Open.Movie.2x01.720p"], &["Open Movie 1x03 720p"]);
    check(
        "Mr. Robot S01E04 1080p",
        Start::This,
        &["Mr.Robot.S01E05.1080p", "Mr Robot S01E05 1080p"],
        &["I Robot S01E05 1080p"],
    );
    check("Open.Movie.S01.1080p", Start::All, &["Open.Movie.S02.1080p.WEB"], &["Open.Movie.S02E01.1080p"]);
    check(
        "Открытое кино / Open Movie / Сезон: 1 / Серии: 1-8 из 10 [2024, WEB-DL 1080p]",
        Start::Season,
        &["Открытое кино / Open Movie / Сезон: 1 / Серии: 1-9 из 10 [2024, WEB-DL 1080p]"],
        &[
            "Открытое кино / Open Movie / Сезон: 2 / Серии: 1 из 10 [2025, WEB-DL 1080p]",
            "Открытое кино / Open Movie / Сезон: 11 / Серии: 1 из 10 [2035, WEB-DL 1080p]",
            "Закрытое кино / Closed Movie / Сезон: 1 / Серии: 1-9 из 10 [2024, WEB-DL 1080p]",
        ],
    );
    check(
        "Открытое кино / Сезон: 1 / Серии: 1-8 [WEB-DL 1080p]",
        Start::All,
        &["Открытое кино / Сезон: 2 / Серии: 1 [WEB-DL 1080p]"],
        &["Открытое кино / Сезон: 2 / Серии: 1 [WEB-DL 720p]"],
    );
    check(
        "Fedora Workstation 43 Live x86_64",
        Start::All,
        &["Fedora Workstation 44 Live x86_64", "Fedora-Workstation-44-Live-x86_64"],
        &["Fedora Server 44 Live x86_64", "Fedora Workstation 44 Live aarch64"],
    );
    check("[SubGroup] Open Movie - 05 [1080p]", Start::All, &["[SubGroup] Open Movie - 06 [1080p]"], &["[SubGroup] Open Movie Two - 06 [1080p]"]);
}

/// Each day of a daily show once, whatever quality comes later.
#[test]
fn an_episode_is_taken_once() {
    let options = RssOptions::default();
    for (a, b) in [
        ("Open Movie S01E04 1080p WEB", "Open Movie S01E04 1080p x265"),
        ("The Daily Thing 2026.12.11 1080p WEB", "The Daily Thing 2026.12.11 1080p HDTV"),
    ] {
        let r = parse(a);
        let rule = r.rule(&r.name, &r.usual_marks(&[]), Start::This);
        assert!(rule.smart_filter);
        let item = |id, title, when| PreviewItem { id, feed_id: "f", title, when };
        let got = rule_preview(&rule, &options, &[item("1", a, 1), item("2", b, 2)]).unwrap();
        assert_eq!(got, ["1"], "{a}");
    }
    assert!(!parse("Open Movie 1920x1080 x264").rule("Open Movie", &[], Start::All).smart_filter);
}

/// A mark counts from the start when the feed gives the same episode with it and without it.
#[test]
fn marks_that_tell_twins_apart_are_on() {
    let feed = [
        "Open Movie S01E03 1080p WEB",
        "Open Movie S01E03 1080p x265",
        "Open Movie S01E02 720p WEB",
        "Other Show S01E03 1080p HDTV",
    ];
    let all: Vec<Release> = feed.iter().map(|t| parse(t)).collect();
    let on = |i: usize| {
        let picked = all[i].usual_marks(&all);
        let names = all[i].marks.iter().zip(picked).filter(|(_, on)| *on).map(|(m, _)| m.text.clone());
        names.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(on(0), "1080p WEB", "x265 stands beside it");
    assert_eq!(on(1), "1080p x265");
    assert_eq!(on(2), "720p", "no other of its size");
    assert_eq!(on(3), "1080p");
}

#[test]
fn a_name_changed_by_hand_is_looked_for_as_typed() {
    let r = parse("Open Movie S01E04 1080p WEB");
    let rule = r.rule(" Open ", &[true, false], Start::Next);
    assert_eq!((rule.name.as_str(), rule.must_contain.as_str()), ("Open", "Open?S??E 1080p"));
    assert_eq!(rule.episode_filter, "1x5-;");
    // Without a name the marks alone are left.
    let rule = r.rule("", &[true, false], Start::This);
    assert_eq!(rule.must_contain, "S??E 1080p");
    assert_eq!(rule.name, "Open Movie");
    assert_eq!(r.episode(Start::This).as_deref(), Some("S01E04"));
    assert_eq!(r.episode(Start::Next).as_deref(), Some("S01E05"));
    assert_eq!(parse("Open Movie 1x09").episode(Start::Next).as_deref(), Some("1x10"));
}

/// Titles come from outside: nothing in them may stop the window.
#[test]
fn odd_titles_do_no_harm() {
    let long = "а".repeat(5000);
    let odd = [
        "[", "[]", "[a]", "S01E", "сезон", "Сезон 1", "1 сезон", "\u{202e}abc", "- 05", " - 05", "()", "2024", "x265",
        "ё-é-ß S01E01 -", "a - 9999999999", "S9999E9999", "99999999999999999999 x", "Name 1x", "[S01E01]", "[1080p] Name",
        "Name S01E01 -", "Name (", "Name [", "/ / /", "a / / b", "🎬 S01E01 🎬", &long,
    ];
    for t in odd {
        let r = parse(t);
        for from in r.starts() {
            let rule = r.rule(&r.name, &vec![true; r.marks.len()], from);
            let _ = takes(&rule, t);
        }
        r.usual_marks(std::slice::from_ref(&r));
    }
}
