use super::*;
use crate::{
    api::Priority,
    i18n::{Lang, own_lang, set_lang},
};

fn rows(paths: &[&str]) -> Vec<FileRow> {
    let of = |(i, p): (usize, &&str)| FileRow {
        index: i as u32,
        path: p.split('/').map(str::to_owned).collect(),
        length: 100,
        have_bytes: 0,
        included: true,
        priority: Priority::Normal,
        folder: None,
        check: None,
        deleted: false,
        apart: false,
        found: None,
    };
    paths.iter().enumerate().map(of).collect()
}

fn reading(paths: &[&str]) -> Reading {
    Reading::new("Show", &rows(paths), &[], ".!qB")
}

fn new_names(out: &Outcome) -> Vec<&str> {
    out.rows.iter().map(|r| r.new.as_deref().unwrap_or("-")).collect()
}

fn open_cards(out: &Outcome) -> Vec<(Kind, Vec<usize>)> {
    out.cards.iter().filter(|c| c.1).map(|(c, _)| (c.kind, c.files.clone())).collect()
}

const SEASON: [&str; 8] = [
    "Season 1/episode 2 - Two.mkv",
    "Season 1/episode 1 - One.mkv",
    "Season 1/episode 1 - One.ru.srt",
    "Season 1/episode 1 - One.mka",
    "Season 1/ep 2 - Two.mkv",
    "Season 1/episode 4 - Four.mkv",
    "Season 1/finale - Five.mkv",
    "sample.mkv",
];

#[test]
fn files_stand_by_their_folders_and_subtitles_by_their_video() {
    let r = reading(&SEASON);
    assert_eq!((&r.main[..], &r.extra[..]), (&[1, 0, 4, 5, 6][..], &[7][..]));
    assert_eq!(r.files[1].mates, [2, 3]);
    assert_eq!((r.files[2].video, r.files[3].video, r.files[0].video), (Some(1), Some(1), None));
    // Without a video what sounds is the episodes.
    let r = reading(&["01 - One.mp3", "02 - Two.mp3", "cover.jpg"]);
    assert_eq!((&r.main[..], &r.extra[..]), (&[0, 1][..], &[2][..]));
    // Of a folder only what is under it.
    let all = rows(&SEASON);
    let folder = ["Season 1".to_owned()];
    let r = Reading::new("Show", &all, &folder, ".!qB");
    assert!(r.files.len() == 7 && r.is_of(&all, &folder) && !r.is_of(&all, &[]));
    let mut renamed = all.clone();
    renamed[0].path[1] = "other.mkv".into();
    assert!(!r.is_of(&renamed, &folder));
}

#[test]
fn only_what_is_unclear_is_asked_and_answers_are_kept() {
    let r = reading(&SEASON);
    let mut want = Want::default();
    let out = work(&r, &want);
    assert_eq!(open_cards(&out), [(Kind::Number, vec![6]), (Kind::Same, vec![0, 4])]);
    assert!(out.stopped());
    assert_eq!(ready(&r, &want, &out, 6, 0), Some(Ready::Missing(3)));
    assert_eq!(ready(&r, &want, &out, 6, 1), Some(Ready::Next(5)));

    want.numbers.insert(6, Number { season: None, first: 5, last: 5 });
    want.choice.typed.insert(0, "Two again.mkv".into());
    want.answered = vec![Card { kind: Kind::Same, files: vec![0, 4] }, Card { kind: Kind::Number, files: vec![6] }];
    let out = work(&r, &want);
    assert!(!out.stopped() && out.open() == 0 && out.cards.len() == 2);
    assert_eq!(
        new_names(&out),
        [
            "Two again.mkv",
            "Show - S01E01 - One.mkv",
            "Show - S01E01 - One.ru.srt",
            "Show - S01E01 - One.mka",
            "Show - S01E02 - Two.mkv",
            "Show - S01E04 - Four.mkv",
            "Show - S01E05 - finale - Five.mkv",
            "-"
        ]
    );
    assert_eq!((out.goes, out.names(&r).len()), (7, 7));

    // The number that was told goes with every kind of name.
    want.choice.how = How::Auto { pattern: SHORT_PATTERN.into() };
    let out = work(&r, &want);
    assert_eq!(out.rows[6].new.as_deref(), Some("S01E05 - finale - Five.mkv"));
    // Taken back, the question is there again.
    want.numbers.clear();
    assert_eq!(open_cards(&work(&r, &want)), [(Kind::Number, vec![6])]);
}

#[test]
fn a_corrected_example_teaches_or_stays_alone() {
    let r = reading(&SEASON);
    let mut want = Want { example: Some((5, "Show 1x04.mkv".into())), ..Want::default() };
    let out = work(&r, &want);
    assert!(out.learned && !out.alone);
    assert_eq!(out.rows[1].new.as_deref(), Some("Show 1x01.mkv"));
    assert_eq!(out.rows[2].new.as_deref(), Some("Show 1x01.ru.srt"));
    want.example = Some((5, "Something else.mkv".into()));
    let out = work(&r, &want);
    assert!(out.alone && !out.learned);
    assert_eq!(out.rows[5].new.as_deref(), Some("Something else.mkv"));
    assert_eq!(out.rows[1].new.as_deref(), Some("Show - S01E01 - One.mkv"));
    // Another season, counted from another number: all of the season go on from there.
    want.example = Some((5, "Show - S02E14 - Four.mkv".into()));
    let out = work(&r, &want);
    assert!(out.learned);
    assert_eq!(out.rows[1].new.as_deref(), Some("Show - S02E11 - One.mkv"));
    assert_eq!(ready(&r, &want, &out, 6, 0), Some(Ready::Missing(13)));
    // What it would be called anyway is nothing new.
    want.example = Some((5, "Show - S01E04 - Four.mkv".into()));
    let out = work(&r, &want);
    assert!(!out.alone && !out.learned && out.choice == Choice::default());
}

#[test]
fn a_name_that_is_too_long_is_shortened_with_its_subtitles() {
    let long = "word ".repeat(47);
    let video = format!("Season 1/episode 1 - {}.mkv", long.trim());
    let r = reading(&[&video, &video.replace(".mkv", ".ru.forced.srt"), "Season 1/episode 2.mkv"]);
    let out = work(&r, &Want::default());
    assert_eq!(open_cards(&out), [(Kind::Long, vec![0])]);
    let new = out.rows[0].new.clone().unwrap();
    assert!(r.too_long(0, &new) > 0);
    let short = r.shortened(0, &new);
    assert!(short.ends_with("word…"), "{short}");
    assert_eq!(r.too_long(0, &format!("{short}.mkv")), 0);
    let mut want = Want::default();
    want.choice.typed.insert(0, format!("{short}.mkv"));
    let out = work(&r, &want);
    assert!(!out.stopped());
    assert_eq!(out.rows[1].new.clone().unwrap(), format!("{short}.ru.forced.srt"));
}

/// Letters of two bytes, and names whose end is nowhere near a space: it fits by the drive's own count.
#[test]
fn a_shortened_name_fits_whatever_its_letters_are() {
    for long in ["слово ".repeat(60), "щ".repeat(300), "話".repeat(300), "a".repeat(300)] {
        let r = reading(&["episode 1.mkv", "episode 2.mkv"]);
        let short = r.shortened(0, &format!("{}.mkv", long.trim()));
        assert!(short.ends_with('…') && short.len() > 60, "{short}");
        assert_eq!(r.too_long(0, &format!("{short}.mkv")), 0, "{short}");
    }
}

#[test]
fn folders_that_count_alike_are_asked_about_and_counted_on() {
    let r = reading(&["Disc 1/episode 1.mkv", "Disc 1/episode 2.mkv", "Disc 2/episode 1.mkv", "Disc 2/episode 2-3.mkv"]);
    let mut want = Want::default();
    let out = work(&r, &want);
    assert_eq!(open_cards(&out), [(Kind::Alike, vec![2, 3])]);
    assert!(!out.stopped(), "it is a question, not a mistake");
    want.numbers = counted_on(&r, &out.rows, &[2, 3]);
    let out = work(&r, &want);
    assert_eq!(new_names(&out)[2..], ["Show - S01E03.mkv", "Show - S01E04-E05.mkv"]);
    assert_eq!(out.open(), 0);
    let left = Want { left: [2, 3].into(), ..Want::default() };
    assert_eq!(work(&r, &left).open(), 0);
    // Two files side by side with one number, but not one name.
    let r = reading(&["episode 1 - One.mkv", "episode 1 - Other.mkv", "episode 2.mkv"]);
    let out = work(&r, &Want::default());
    assert_eq!(open_cards(&out), [(Kind::Twice, vec![0, 1])]);
    assert!(!out.stopped());
    // Seasons have the same numbers, as they should.
    let r = reading(&["Season 1/episode 1.mkv", "Season 2/episode 1.mkv"]);
    assert_eq!(work(&r, &Want::default()).open(), 0);
}

#[test]
fn many_troubles_of_one_kind_are_one_question() {
    let films = ["Alien.mkv", "Brazil.mkv", "Contact.mkv"];
    let out = work(&reading(&films), &Want::default());
    assert_eq!(open_cards(&out), [(Kind::NoNumbers, vec![0, 1, 2])]);

    let names: Vec<String> = (1..=9).map(|n| format!("episode {n}.mkv")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut want = Want::default();
    want.choice.how = How::Auto { pattern: "{show}.{ext}".into() };
    let out = work(&reading(&names), &want);
    assert_eq!(open_cards(&out), [(Kind::NumberLeftOut, (0..9).collect())]);

    let mut some = names.clone();
    let extras: Vec<String> = (0..10).map(|n| format!("extra {}.mkv", "x".repeat(n + 1))).collect();
    some.extend(extras.iter().map(String::as_str));
    let out = work(&reading(&some), &Want::default());
    assert_eq!((out.open(), out.more), (ASKED, 10 - ASKED));
}

#[test]
fn a_rule_by_hand_speaks_the_language_of_the_window() {
    let _g = own_lang();
    let r = reading(&["Season 1/episode 1 - One.mkv", "Season 1/episode 2 - Two.mkv", "Season 1/E03.mkv"]);
    let parts = work(&r, &Want::default()).rows[0].parts;
    for (lang, now, becomes) in [
        (Lang::En, "episode {episode} - {title}", "{show} {episode:3} {title}"),
        (Lang::Ru, "episode {серия} - {заголовок}", "{название} {серия:3} {заголовок}"),
    ] {
        set_lang(lang);
        assert_eq!(ByHand::now_of(&r, 0, &parts), now);
        assert_eq!(shown("{show} {episode:3} {title}.{ext}"), becomes);
        let by_hand = ByHand { now: Some(now.into()), becomes: becomes.into(), expression: false };
        let out = work(&r, &Want { by_hand: Some(by_hand), ..Want::default() });
        assert_eq!(out.fits, Some(2));
        // One that is not like it is read by the program itself.
        assert_eq!(new_names(&out), ["Show 001 One.mkv", "Show 002 Two.mkv", "Show 003.mkv"]);
    }
    set_lang(Lang::Ru);
    let fault = |now: Option<&str>, becomes: &str, expression| {
        let by_hand = ByHand { now: now.map(str::to_owned), becomes: becomes.into(), expression };
        let out = work(&r, &Want { by_hand: Some(by_hand), ..Want::default() });
        assert!(out.stopped() && out.goes == 0);
        out.fault.unwrap()
    };
    assert_eq!(fault(None, "{show} {час}", false), Fault { in_now: false, what: PatternFault::Unknown("час".into()) });
    assert_eq!(fault(Some("{час}"), "{серия}", false), Fault { in_now: true, what: PatternFault::Unknown("час".into()) });
    assert_eq!(fault(Some("{серия"), "{серия}", false), Fault { in_now: true, what: PatternFault::Open });
    assert_eq!(fault(Some("{серия}"), "", false), Fault { in_now: false, what: PatternFault::Empty });
    assert!(fault(Some("("), "{1}", true).in_now);
    assert!(!fault(Some("(a)"), "{2}", true).in_now);
    let by_hand = ByHand { now: Some(r"episode (\d+) - (.+)\.mkv".into()), becomes: "{2} {1:2}".into(), expression: true };
    let out = work(&r, &Want { by_hand: Some(by_hand), ..Want::default() });
    assert_eq!((new_names(&out), out.fits), (vec!["One 01.mkv", "Two 02.mkv", "-"], Some(2)));
    set_lang(Lang::En);
}

/// It is asked at each key. The numbers of a release build are printed with `--nocapture`.
#[test]
fn thousands_of_files_are_planned_quickly() {
    let names: Vec<String> = (0..5000)
        .map(|i| format!("Season {}/episode {} - 2024-03-01 - something else.mkv", i / 100 + 1, i % 100 + 1))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let rows = rows(&names);
    let at = std::time::Instant::now();
    let r = Reading::new("Show", &rows, &[], ".!qB");
    let read = at.elapsed();
    for example in [None, Some((0, "Show 1x01 something else.mkv".to_owned())), Some((0, "x.mkv".to_owned()))] {
        let at = std::time::Instant::now();
        let out = work(&r, &Want { example, ..Want::default() });
        println!("5000 files: read in {read:?}, planned in {:?}", at.elapsed());
        assert_eq!(out.goes, 5000);
        assert!(at.elapsed().as_secs() < 20);
    }
}

/// What a name that is cut keeps in sight.
#[test]
fn the_ending_stays_with_the_language_of_subtitles() {
    let names = [
        "Season 1/episode 1.mkv",
        "Season 1/episode 1.ru.srt",
        "Season 1/episode 1.mka",
        "Season 1/episode 1.commentary of the director.srt",
        "Season 1/Mr. Somebody and a name that never ends",
    ];
    let r = Reading::new("Show", &rows(&names), &[], ".!qB");
    let kept: Vec<&str> = (0..names.len()).map(|at| r.kept(at)).collect();
    assert_eq!(kept, [".mkv", ".ru.srt", ".mka", ".srt", ""]);
    let out = work(&r, &Want::default());
    assert!((0..4).all(|at| out.rows[at].new.as_ref().is_some_and(|new| new.ends_with(kept[at]))));
}

/// A program, books, pictures, an album, a film: nobody is asked for an episode, and nothing is renamed by itself.
#[test]
fn where_there_are_no_episodes_it_is_said_once() {
    let album = ["01 - Intro.flac", "02 - Song.flac", "03 - Outro.flac", "cover.jpg"];
    for files in [
        &["arch.iso"][..],
        &["setup.exe", "readme.txt", "data/file1.bin", "data/file2.bin"],
        &["Book One.epub", "Book Two.epub", "Vol 3.pdf"],
        &["IMG_0001.jpg", "IMG_0002.jpg"],
        &["CD1/01 - Intro.mp3", "CD1/02 - Song.mp3", "CD2/01 - Live.mp3"],
        &["Film.2021.1080p.mkv", "Film.2021.1080p.srt"],
        &["Film.2021.1080p.mkv", "Subs/English.srt", "Subs/French.srt"],
        &["01 - Intro.flac", "02 - Song.flac", "03 - End.flac", "Bonus/Making of.mkv"],
        &["01 - Intro.dts", "02 - Song.dts"],
        &album,
    ] {
        let r = reading(files);
        let out = work(&r, &Want::default());
        assert!(r.no_episodes, "{files:?}");
        assert_eq!(open_cards(&out), [(Kind::NoEpisodes, r.named().to_vec())], "{files:?}");
        assert_eq!((out.goes, out.more, out.stopped()), (0, 0, false), "{files:?}");
    }
    // Of a film whose name is corrected nobody asks which episode its subtitles are.
    let film = reading(&["Film.2021.1080p.mkv", "Subs/English.srt"]);
    let out = work(&film, &Want { example: Some((0, "Film (2021).mkv".into())), ..Want::default() });
    assert_eq!((new_names(&out), out.open()), (vec!["Film (2021).mkv", "-"], 0));
    // A series whose numbers are missing is asked about.
    assert!(!reading(&["Alien.mkv", "Brazil.mkv"]).no_episodes && !reading(&SEASON).no_episodes);

    // The example is one of the tracks and not the clip, whose folder comes first.
    assert_eq!(reading(&["Bonus/Making of.mkv", "01 - Intro.flac", "02 - Song.flac"]).foremost(), Some(1));

    // One corrected name teaches the other tracks, and stays alone where it tells nothing.
    let r = reading(&album);
    let out = work(&r, &Want { example: Some((0, "Band - 01 - Intro.flac".into())), ..Want::default() });
    assert_eq!(new_names(&out), ["Band - 01 - Intro.flac", "Band - 02 - Song.flac", "Band - 03 - Outro.flac", "-"]);
    assert_eq!(out.open(), 0);
    let out = work(&r, &Want { example: Some((0, "Prelude.flac".into())), ..Want::default() });
    assert_eq!((new_names(&out)[..2].to_vec(), out.open()), (vec!["Prelude.flac", "-"], 0), "the others are not asked about");
    // Two discs with the same tracks are as they should be.
    let discs = reading(&["CD1/01 - A.mp3", "CD2/01 - B.mp3"]);
    let out = work(&discs, &Want { example: Some((0, "Band - 01 - A.mp3".into())), ..Want::default() });
    assert_eq!((new_names(&out), out.open()), (vec!["Band - 01 - A.mp3", "Band - 01 - B.mp3"], 0));

    // Files that are never touched by themselves: only what was named.
    let r = reading(&["setup.exe", "readme.txt"]);
    let out = work(&r, &Want { example: Some((0, "Editor.exe".into())), ..Want::default() });
    assert_eq!((new_names(&out), out.goes), (vec!["Editor.exe", "-"], 1));
    let r = reading(&["IMG_0001.jpg", "IMG_0002.jpg", "notes.txt"]);
    let out = work(&r, &Want { example: Some((0, "Holiday 0001.jpg".into())), ..Want::default() });
    assert_eq!(new_names(&out), ["Holiday 0001.jpg", "-", "-"]);
    // A rule by hand is for all of them.
    let rule = ByHand { now: Some(r"IMG_(\d+)\.\w+".into()), becomes: "Sea {1}".into(), expression: true };
    let out = work(&r, &Want { by_hand: Some(rule), ..Want::default() });
    assert_eq!((new_names(&out), out.fits), (vec!["Sea 0001.jpg", "Sea 0002.jpg", "-"], Some(2)));
}

/// The rule of one's own may read a number of ten figures: what is missing before it is not counted one by one.
#[test]
fn a_huge_number_is_no_long_way() {
    let r = reading(&["cam 1.mkv", "cam 4.mkv", "cam 4294967295.mkv", "finale.mkv"]);
    let rule = ByHand { now: Some(r"cam (?<episode>\d+)\.mkv".into()), becomes: "Cam {episode}".into(), expression: true };
    let want = Want { by_hand: Some(rule), ..Want::default() };
    let out = work(&r, &want);
    assert_eq!(out.rows[2].number, Some((1, u32::MAX, u32::MAX)));
    let ready = |before| ready(&r, &want, &out, 3, before);
    assert_eq!([0, 1, 2].map(ready), [2, 3, 5].map(|n| Some(Ready::Missing(n))));
    let r = reading(&["episode 1 - One.mkv", "episode 3 - Three.mkv", "finale.mkv"]);
    let (want, out) = (Want::default(), work(&r, &Want::default()));
    let ready = |before| super::ready(&r, &want, &out, 2, before);
    assert_eq!([0, 1, 2].map(ready), [Some(Ready::Missing(2)), Some(Ready::Next(4)), Some(Ready::Next(5))]);
}
