use super::*;

fn path(s: &str) -> Vec<String> {
    s.split('/').map(str::to_owned).collect()
}

fn of(name: &str, files: &[&str]) -> Renaming {
    Renaming::new(name, files.iter().enumerate().map(|(i, f)| (i, path(f))), ".!qB")
}

/// What becomes of each file: its new name, or why not.
fn told(lines: &[Line]) -> Vec<String> {
    let one = |l: &Line| match (&l.new, l.why) {
        (Some(new), None) => new.clone(),
        (Some(new), Some(why)) => format!("{why:?} {new}"),
        (None, why) => format!("{:?}", why.unwrap()),
    };
    lines.iter().map(one).collect()
}

fn auto(name: &str, files: &[&str]) -> Vec<String> {
    told(&of(name, files).plan(&Choice::default()).unwrap())
}

fn mask(now: &str, becomes: &str) -> Choice {
    Choice { how: How::Mask { now: now.into(), becomes: becomes.into() }, ..Choice::default() }
}

fn pattern(p: &str) -> Choice {
    Choice { how: How::Auto { pattern: p.into() }, ..Choice::default() }
}

#[test]
fn the_example_of_the_issue_in_both_languages() {
    assert_eq!(
        auto("Show name", &["Season 1/episode 1 - 2024-03-01 - something else.mkv"]),
        ["Show name - S01E01 - 2024-03-01 - something else.mkv"]
    );
    assert_eq!(
        auto("Название шоу", &["Сезон 1/выпуск 1 - 01.03.2024 - что-то ещё.mkv"]),
        ["Название шоу - S01E01 - 01.03.2024 - что-то ещё.mkv"]
    );
    // The show's folder inside a torrent of another name.
    assert_eq!(
        auto("Раздача 5", &["Название шоу/Сезон 2/выпуск 12.mkv", "Название шоу/Сезон 2/выпуск 13.mkv"]),
        ["Название шоу - S02E12.mkv", "Название шоу - S02E13.mkv"]
    );
    let by_hand = mask(
        "{show}/Сезон {season}/выпуск {episode} - {date} - {title}.{ext}",
        "{show} - S{season:2}E{episode:2} - {date} - {title}.{ext}",
    );
    let files = of("Название шоу", &["Сезон 1/выпуск 1 - 01.03.2024 - что-то ещё.mkv", "Сезон 1/анонс.mkv"]);
    assert_eq!(
        told(&files.plan(&by_hand).unwrap()),
        ["Название шоу - S01E01 - 01.03.2024 - что-то ещё.mkv", "NoMatch"]
    );
}

/// One file each: the torrent, the file, the name it gets.
#[test]
fn names_as_they_are_met() {
    let table = [
        ("Show", "Show.S01E02.The.Title.1080p.WEB-DL.H.264.mkv", "Show - S01E02 - The Title 1080p WEB-DL H 264.mkv"),
        ("The.Show.S03.1080p.WEB-DL-GRP", "The.Show.S03E04.1080p.WEB-DL.DDP5.1-GRP.mkv", "The Show - S03E04 - 1080p WEB-DL DDP5.1-GRP.mkv"),
        ("Show (2019)", "Show (2019) - 1x05 - Pilot.mkv", "Show (2019) - S01E05 - Pilot.mkv"),
        ("Show", "S01E01-E02 - Both.mkv", "Show - S01E01-E02 - Both.mkv"),
        ("Show", "Season 1/episodes 1-2.mkv", "Show - S01E01-E02.mkv"),
        ("Шоу", "Сезон 1/Серии 1 - 2.mkv", "Шоу - S01E01-E02.mkv"),
        ("Шоу", "Сезон 1/серия 5 - 10 лучших.mkv", "Шоу - S01E05 - 10 лучших.mkv"),
        ("Шоу", "2 сезон 7 серия.avi", "Шоу - S02E07.avi"),
        ("Шоу", "Сезон 2 серия 7.avi", "Шоу - S02E07.avi"),
        ("Шоу", "серия 3 сезон 2 Финал.avi", "Шоу - S02E03 - Финал.avi"),
        ("Шоу", "Шоу (3 сезон) 05 серия (2020) WEB-DLRip.avi", "Шоу - S03E05 - (2020) WEB-DLRip.avi"),
        ("Шоу (Сезон 4) WEBRip 1080p", "1-я серия.mkv", "Шоу - S04E01.mkv"),
        ("Шоу", "Сезон 1/05 из 12. Имя.mkv", "Шоу - S01E05 - Имя.mkv"),
        ("Шоу", "Спецвыпуски/выпуск 2 - Новый год.mkv", "Шоу - S00E02 - Новый год.mkv"),
        ("Show", "Specials/03. Behind.mkv", "Show - S00E03 - Behind.mkv"),
        ("Show", "Show Special 2.mkv", "Show - S00E02.mkv"),
        ("Шоу", "Выпуск №7.mkv", "Шоу - S01E07.mkv"),
        ("Шоу", "эп. 07.mkv", "Шоу - S01E07.mkv"),
        ("Show", "Season 1/01 - 2024-03-01 - Title.mkv", "Show - S01E01 - 2024-03-01 - Title.mkv"),
        ("Show", "S02/01. Title.mkv", "Show - S02E01 - Title.mkv"),
        ("Show", "S2/E05.mkv", "Show - S02E05.mkv"),
        ("Show", "07.mkv", "Show - S01E07.mkv"),
        ("Show", "Show_-_05_[720p].mkv", "Show - S01E05 - [720p].mkv"),
        ("Show", "Show - 05 - The Title.mkv", "Show - S01E05 - The Title.mkv"),
        // Counted through all seasons: the number stays.
        ("[Grp] Aniname [BDRip 1080p]", "[Grp] Aniname - 27 [1080p][A1B2C3D4].mkv", "Aniname - S01E27 - [1080p][A1B2C3D4].mkv"),
        ("[Grp] Aniname (01-28) (1080p) [Batch]", "[Grp] Aniname - 01 (1080p).mkv", "Aniname - S01E01 - (1080p).mkv"),
        ("Имя / Name / Сезон 1 / Серии 1-24 из 24 [2001, WEB-DL]", "01. Мой день.mkv", "Имя - S01E01 - Мой день.mkv"),
        ("Aniname", "[Grp][Aniname][1071][1080p].mkv", "NoNumber"),
        ("Aniname", "[Grp] Aniname - 1071 [1080p].mkv", "Aniname - S01E1071 - [1080p].mkv"),
        ("Aniname", "[Grp][Aniname][05][720p].mkv", "Aniname - S01E05 - [720p].mkv"),
        ("Aniname", "[Grp] Aniname - 05v2.mkv", "Aniname - S01E05.mkv"),
        // No episodes.
        ("Film", "Film.2019.1080p.x265.mkv", "NoNumber"),
        ("Film", "Film Part 2.mkv", "NoNumber"),
        ("Фильм", "Фильм Часть 2 (2020).mkv", "NoNumber"),
        ("Films", "12 Monkeys.mkv", "Unclear(12)"),
        ("Films", "1917.mkv", "NoNumber"),
        ("Films", "2012.mkv", "NoNumber"),
        ("Films", "Rocky 2.mkv", "Unclear(2)"),
        ("Show", "2024-03-01 - Title.mkv", "NoNumber"),
        ("Show", "01.03.2024.mkv", "NoNumber"),
        ("Show", "Show.101.mkv", "Unclear(101)"),
        ("Шоу", "Все 10 серий.mkv", "NoNumber"),
        ("Show", "Season 1/Trailer.mkv", "NoNumber"),
        ("Show", "Bonus/01 - Making of.mkv", "NoNumber"),
        ("Aniname", "NCOP 1.mkv", "NoNumber"),
        ("Show", "episode 1 - episode 5.mkv", "NoNumber"),
        // Other files.
        ("Show", "Sample/show.s01e01.sample.mkv", "Sample"),
        ("Show", "Screens/01.png", "Picture"),
        ("Show", "show.s01e01.nfo", "Other"),
        ("Show", "Show - S01E01.mkv", "Unchanged"),
    ];
    let wrong: Vec<_> = table
        .iter()
        .map(|(name, file, new)| (name, file, new, auto(name, &[file])))
        .filter(|(_, _, new, made)| made[0] != **new)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn torrents_as_they_are_met() {
    let mut wrong = Vec::new();
    for (name, files) in met_tests::MET {
        let torrent = of(name, &files.iter().map(|(file, _)| *file).collect::<Vec<_>>());
        let lines = torrent.plan(&Choice::default()).unwrap();
        for (((file, want), told), line) in files.iter().zip(told(&lines)).zip(&lines) {
            let same = line.same_number.map(|at| format!(" = {at}")).unwrap_or_default();
            if format!("{told}{same}") != *want {
                wrong.push(format!("{name} / {file}\n   got {told}{same}\n  want {want}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// Tracks of an album are no episodes: their names stay. What says that it is a series is one, by sound too.
#[test]
fn an_album_is_no_series() {
    let same = |name: &str, files: &[&str]| assert_eq!(auto(name, files), vec!["NoNumber"; files.len()], "{name}");
    same("Band - Album (2020)", &["01 - Intro.flac", "02 - Song.flac", "03. Third.flac", "cd2/01 - Other.flac"]);
    same("Band - Discography", &["1999 - First/Band - 01 - One.mp3", "2001 - Second/Band - 02 - Two.mp3"]);
    same("Книга", &["01.mp3", "02.mp3", "Глава 03.mp3"]);
    same("Band", &["1 One.mp3", "2 Two.mp3", "3 Three.mp3", "CD 1 of 2.mp3", "Nocturne #2.mp3"]);
    // Songs with the word in their titles, in an album all the same.
    same("Album", &["01 - Intro.mp3", "02 - Episode 3.mp3", "03 - Season 2.mp3", "04 - A.mp3", "05 - B.mp3"]);

    assert_eq!(
        auto("Audio", &["Show S01E02.mp3", "01 - Theme.mp3", "02 - Theme.mp3"]),
        ["Audio - S01E02 - Show.mp3", "NoNumber", "NoNumber"]
    );
    assert_eq!(auto("Audio", &["episode 3.mp3", "intro.mp3"]), ["Audio - S01E03.mp3", "NoNumber"]);
    assert_eq!(auto("Радио", &["Выпуск 4 - Гость.mp3", "выпуск 5.ogg"]), ["Радио - S01E04 - Гость.mp3", "Радио - S01E05.ogg"]);
    assert_eq!(auto("Podcast", &["#101 - Guest.mp3", "#102 - Other.mp3"])[1], "Podcast - S01E102 - Other.mp3");
    // Neither the folder nor the torrent says it for them: a soundtrack has the name of its film.
    same("Drama", &["Season 2/01 - Fire.mp3"]);
    same("Star Wars Episode IV - A New Hope (Soundtrack)", &["01 - Main Title.flac", "02 - Imperial Attack.flac"]);
    same("Show Season 2 OST", &["01 - Theme.flac", "02 - Rain.flac"]);
    same("Show S02 (Soundtrack)", &["101 - Theme.mp3", "102 - Rain.mp3"]);
    same("Band - Album DTS", &["01 - Intro.dts", "02 - Song.dts"]);
    same("Band - Album 5.1", &["01 - Intro.ac3", "02 - Song.ac3"]);
    // A clip or two beside it, numbered or not.
    same("Band - Album", &["01 - Intro.flac", "02 - Song.flac", "Bonus/Making of.mkv"]);
    same("Band - Album", &["01 - A.mp3", "02 - B.mp3", "03 - C.mp3", "DVD/01 - Clip.vob", "DVD/02 - Other.vob"]);
    // A series with its music keeps both apart.
    assert_eq!(
        auto("Show", &["episode 1 - Pilot.mkv", "episode 2.mkv", "OST/01 - Theme.flac", "OST/02 - Rain.flac", "OST/03 - End.flac"])[..3],
        ["Show - S01E01 - Pilot.mkv", "Show - S01E02.mkv", "Other"]
    );
    // The sound of a video goes with it, by its name, its title or its number alone.
    assert_eq!(
        auto("Show", &["Show - 01.mkv", "Show - 02.mkv", "Sound/Show - 01 [Studio].dts", "Sound/02.flac", "Rus/01.mka"])[2..],
        ["Show - S01E01 [Studio].dts", "Show - S01E02.flac", "Show - S01E01.mka"]
    );
    same("Film (2020)", &["Film.2020.mkv", "Film.2020.rus.ac3", "Film.2020.eng.dts", "Film.2020.jpn.flac"]);
    // Beside a video the same names are its sound, or nobody's.
    assert_eq!(
        auto("Show", &["01 - One.mkv", "01 - One.flac", "Music/02 - Theme.mp3"]),
        ["Show - S01E01 - One.mkv", "Show - S01E01 - One.flac", "Other"]
    );

    // A corrected name is the rule of the others all the same.
    let album = ["01 - Intro.flac", "02 - Song.flac"];
    assert_eq!(
        learned("Band", &album, "Band - S01E01 - Intro.flac").unwrap(),
        ["Band - S01E01 - Intro.flac", "Band - S01E02 - Song.flac"]
    );
    assert_eq!(
        learned("Band - Album", &album, "Band - 01 - Intro.flac").unwrap(),
        ["Band - 01 - Intro.flac", "Band - 02 - Song.flac"]
    );
}

/// The season at the end of the show's name has its own place in the new one.
#[test]
fn the_season_is_no_part_of_the_name_of_the_show() {
    let table = [
        ("[Group] Kaze no Umi S2", "[Group] Kaze no Umi S2 - 01.mkv", "Kaze no Umi - S02E01.mkv"),
        ("[Group] Kaze no Umi S2 - 01.mkv", "[Group] Kaze no Umi S2 - 01.mkv", "Kaze no Umi - S02E01.mkv"),
        ("Kaze.no.Umi.S2.1080p", "Kaze.no.Umi.S2.E03.mkv", "Kaze no Umi - S02E03.mkv"),
        ("Kaze no Umi (S2)", "04.mkv", "Kaze no Umi - S02E04.mkv"),
        ("Kaze no Umi Season 2", "Kaze no Umi - 01.mkv", "Kaze no Umi - S02E01.mkv"),
        ("Kaze no Umi 2nd Season", "Kaze no Umi 2nd Season - 01.mkv", "Kaze no Umi - S02E01.mkv"),
        ("Море ветра 2 сезон", "01.mkv", "Море ветра - S02E01.mkv"),
        ("Море ветра ТВ-2", "Море ветра ТВ-2 - 01.mkv", "Море ветра - S02E01.mkv"),
        ("Море ветра (ТВ-2) [1080p]", "Море ветра (ТВ-2) - 05.mkv", "Море ветра - S02E05.mkv"),
        ("Mob Psycho 100 S2", "Mob Psycho 100 S2 - 06.mkv", "Mob Psycho 100 - S02E06.mkv"),
        ("86 S2", "86 S2 - 03.mkv", "86 - S02E03.mkv"),
        // A number is no season, and a name is never left empty.
        ("Mob Psycho 100", "Mob Psycho 100 - 05.mkv", "Mob Psycho 100 - S01E05.mkv"),
        ("Area 51", "Area 51 - 05.mkv", "Area 51 - S01E05.mkv"),
        ("Studio 60", "Studio 60 - 05.mkv", "Studio 60 - S01E05.mkv"),
        ("Метод 2", "Метод 2 - 05.mkv", "Метод 2 - S01E05.mkv"),
        ("S2", "05.mkv", "S2 - S02E05.mkv"),
        // Several seasons are the season of no file.
        ("Kaze no Umi S1-S2", "Kaze no Umi S1 - 01.mkv", "Kaze no Umi S1-S2 - S01E01 - Kaze no Umi.mkv"),
        ("Reality TV-14", "Reality TV-14 - 05.mkv", "Reality TV-14 - S01E05.mkv"),
    ];
    for (torrent, file, new) in table {
        assert_eq!(auto(torrent, &[file]), [new], "{torrent}");
    }
    // With its folder in it, as torrents mostly have one.
    let both = ["Kaze no Umi S2/01.mkv", "Kaze no Umi S2/02.mkv"];
    assert_eq!(auto("Kaze no Umi S2", &both)[1], "Kaze no Umi - S02E02.mkv");
}

/// How many episodes a torrent has is no part of the show's name, when its files say the same.
#[test]
fn the_range_of_the_episodes_is_no_part_of_the_name_of_the_show() {
    let piece = ["One Piece - 1001.mkv", "One Piece - 1002.mkv", "One Piece - 1003.mkv"];
    for name in ["One Piece 1001-1003", "One Piece (1001-1003)", "[Grp] One Piece - 1001-1003 [1080p]", "One Piece 1001 ~ 1003"] {
        assert_eq!(auto(name, &piece)[0], "One Piece - S01E1001.mkv", "{name}");
    }
    assert_eq!(auto("Show 01-02", &["01.mkv", "02.mkv"]), ["Show - S01E01.mkv", "Show - S01E02.mkv"]);
    assert_eq!(auto("Show S2 01-02", &["01.mkv", "02.mkv"]), ["Show - S02E01.mkv", "Show - S02E02.mkv"]);
    assert_eq!(auto("Area 51 1-2", &["Area 51 - 01.mkv", "Area 51 - 02.mkv"])[1], "Area 51 - S01E02.mkv");
    // Its files say another thing: it belongs to the name.
    assert_eq!(auto("Apollo 11-13", &["01.mkv", "02.mkv"])[0], "Apollo 11-13 - S01E01.mkv");
    // Years, and a name that is nothing else.
    let years = ["1917 - episode 1.mkv", "1918 - episode 2.mkv"];
    assert_eq!(of("War 1917-1918", &years).show(), "War 1917-1918");
    assert_eq!(of("War 1917-1918", &["1917.mkv", "1918.mkv"]).show(), "War 1917-1918");
    assert_eq!(of("1917-1918", &["1917.mkv", "1918.mkv"]).show(), "1917-1918");
    assert_eq!(of("7-8", &["7.mkv", "8.mkv"]).show(), "7-8");
}

/// Subtitles that go with no video, and have no number, are no episode anybody has to be asked about.
#[test]
fn loose_subtitles_are_left_alone() {
    assert_eq!(auto("Film (2021)", &["Film.2021.1080p.mkv", "Subs/English.srt", "Subs/2_English.srt"]), ["NoNumber", "Other", "Other"]);
    let files = ["episode 1.mkv", "episode 2.mkv", "Subs/episode 2.srt", "Subs/English.srt"];
    let new = ["Show - S01E01.mkv", "Show - S01E02.mkv", "Show - S01E02.srt", "Other"];
    assert_eq!(auto("Show", &files), new);
    // Ticked by the person it is one of the files, and asks for its number.
    let ticked = Choice { ticked: [(3, true)].into(), ..Choice::default() };
    assert_eq!(told(&of("Show", &files).plan(&ticked).unwrap())[3], "NoNumber");
}

/// What one name leaves open the others of its folder may say.
#[test]
fn a_folder_says_more_than_a_name() {
    assert_eq!(auto("Name", &["Name 09.mkv", "Name 10.mkv"]), ["Name - S01E09.mkv", "Name - S01E10.mkv"]);
    assert_eq!(
        auto("Name", &["1 One.mkv", "2 Two.mkv", "3 Three.mkv"]),
        ["Name - S01E01 - One.mkv", "Name - S01E02 - Two.mkv", "Name - S01E03 - Three.mkv"]
    );
    // Films: neither a 0 before a number nor one after another.
    assert_eq!(auto("Box", &["Rocky 1.mkv", "Rocky 2.mkv", "Rocky 3.mkv"]), ["Unclear(1)", "Unclear(2)", "Unclear(3)"]);
    assert_eq!(auto("Box", &["7 Samurai.mkv", "12 Men.mkv", "300 Men.mkv"]), ["Unclear(7)", "Unclear(12)", "Unclear(300)"]);
    // What all begin with is the show's name as this torrent writes it.
    assert_eq!(
        auto("Shou", &["[G] Other name s01e01 One.mkv", "[G] Other name s01e02 Two.mkv"]),
        ["Shou - S01E01 - One.mkv", "Shou - S01E02 - Two.mkv"]
    );
}

#[test]
fn companions_follow_their_video_and_keep_their_endings() {
    let files = [
        "Season 1/episode 1.mkv",
        "Season 1/episode 1.srt",
        "Season 1/episode 1.ru.srt",
        "Season 1/episode 1.mka",
        "Season 1/Subs/episode 1.ass",
        "Season 2/episode 1.mkv",
        "Season 2/Subs/Episode 1 [Studio].eng.ass",
        // Of no video by its name, of one by its number.
        "Season 1/Sound/01.rus.mka",
        // Of none at all.
        "Season 3/episode 9.en.srt",
    ];
    let want = [
        "Show - S01E01.mkv",
        "Show - S01E01.srt",
        "Show - S01E01.ru.srt",
        "Show - S01E01.mka",
        "Show - S01E01.ass",
        "Show - S02E01.mkv",
        "Show - S02E01 [Studio].eng.ass",
        "Show - S01E01.rus.mka",
        "Show - S03E09.en.srt",
    ];
    let show = of("Show", &files);
    assert_eq!(told(&show.plan(&Choice::default()).unwrap()), want);

    // A name typed for the video, a video left out, and a companion with a name of its own.
    let mut choice = Choice::default();
    choice.typed.insert(0, " Pilot.mkv ".into());
    choice.typed.insert(3, "sound.mka".into());
    choice.ticked.insert(5, false);
    let now = told(&show.plan(&choice).unwrap());
    assert_eq!(now[..7], ["Pilot.mkv", "Pilot.srt", "Pilot.ru.srt", "sound.mka", "Pilot.ass", "LeftOut", "LeftOut"]);

    // By hand too.
    let by_hand = mask("Season {season}/episode {episode}.{ext}", "{episode:3}.{ext}");
    let now = told(&show.plan(&by_hand).unwrap());
    assert_eq!(now[..4], ["001.mkv", "001.srt", "001.ru.srt", "001.mka"]);
    assert_eq!(auto("Show", &["Show.mkv", "Show S01E02.srt"])[1], "Show - S01E02.srt");
}

#[test]
fn the_choice_corrects_what_was_found() {
    let files = of("Shou.S02.1080p", &["E13.mkv", "E14-E15.mkv", "E12.mkv", "sample.mkv", "info.txt"]);
    assert_eq!(files.show(), "Shou");
    let mut choice = Choice { show: Some("Show".into()), subtract: 12, ..Choice::default() };
    choice.ticked.insert(4, true);
    assert_eq!(
        told(&files.plan(&choice).unwrap()),
        ["Show - S02E01.mkv", "Show - S02E02-E03.mkv", "BelowOne", "Sample", "NoNumber"]
    );
    // A season for files without one only.
    let files = of("Show", &["episode 1.mkv", "Season 2/episode 1.mkv"]);
    let choice = Choice { season: 5, ..Choice::default() };
    assert_eq!(told(&files.plan(&choice).unwrap()), ["Show - S05E01.mkv", "Show - S02E01.mkv"]);
}

#[test]
fn problems_are_told_apart() {
    let files = of("Show", &["s01e01 a.mkv", "s01e01 b.mkv", "s01e02.mkv", "Show - S01E02.mkv", "s01e03.mkv"]);
    let mut choice = pattern("{show} - S{season:2}E{episode:2}.{ext}");
    assert_eq!(
        told(&files.plan(&choice).unwrap()),
        [
            "Meets(1) Show - S01E01.mkv",
            "Meets(0) Show - S01E01.mkv",
            "Meets(3) Show - S01E02.mkv",
            "Unchanged",
            "Show - S01E03.mkv"
        ]
    );
    assert_eq!(names(&files.plan(&choice).unwrap()), None);
    // Windows takes one letter in two cases for one.
    choice.typed.insert(1, "SHOW - s01e03.MKV".into());
    choice.typed.insert(2, "a?.mkv".into());
    choice.typed.insert(0, "x".repeat(260));
    let now: Vec<_> = files.plan(&choice).unwrap().iter().map(|l| l.why).collect();
    assert_eq!(
        now,
        [Some(Why::TooLong), Some(Why::Meets(4)), Some(Why::NotAllowed), Some(Why::Unchanged), Some(Why::Meets(1))]
    );
    choice.typed = [(0, "1.mkv".into()), (1, "2.mkv".into()), (2, "3".into())].into();
    let lines = files.plan(&choice).unwrap();
    let want = [(0, "1.mkv"), (1, "2.mkv"), (2, "3"), (4, "Show - S01E03.mkv")];
    assert_eq!(names(&lines), Some(want.map(|(i, n)| (i, n.to_owned())).into()));

    let bare = files.plan(&pattern("{show} {episode}")).unwrap();
    assert_eq!(bare[4].why, Some(Why::EndingLost));
    // A file where a folder is.
    let files = of("Show", &["s01e01.mkv", "One.mkv/b.txt"]);
    let mut choice = Choice::default();
    choice.typed.insert(0, "one.MKV".into());
    assert_eq!(files.plan(&choice).unwrap()[0].why, Some(Why::Meets(1)));
    // Names that change places meet nobody.
    let files = of("Show", &["a.mkv", "b.mkv"]);
    choice.typed = [(0, "b.mkv".into()), (1, "a.mkv".into())].into();
    assert_eq!(told(&files.plan(&choice).unwrap()), ["b.mkv", "a.mkv"]);
}

#[test]
fn an_empty_part_takes_its_separator_along() {
    let files = of("Show", &["s01e01.mkv", "s01e02 - 2024-03-01 - Title.mkv", "s01e03 - Title 1080p.mkv"]);
    let p = pattern("{show} - {date} - S{season:2}E{episode:2} ({title}).{ext}");
    assert_eq!(
        told(&files.plan(&p).unwrap()),
        ["Show - S01E01.mkv", "Show - 2024-03-01 - S01E02 (Title).mkv", "Show - S01E03 (Title).mkv"]
    );
    let p = pattern("[{date}] {season}x{episode:2} - {title} - {rest}.{ext}");
    assert_eq!(told(&files.plan(&p).unwrap())[0], "1x01.mkv");
    let mut p = pattern("{show} - S{season:2}E{episode:2}.{ext}");
    p.show = Some(String::new());
    assert_eq!(told(&files.plan(&p).unwrap())[0], "S01E01.mkv");
    let two = of("Show", &["s01e01e02.mkv"]);
    assert_eq!(told(&two.plan(&pattern("{season}x{episode:2}.{ext}")).unwrap()), ["1x01-02.mkv"]);
}

#[test]
fn an_expression_reads_whole_names_and_never_runs_away() {
    let how = |now: &str, becomes: &str| Choice {
        how: How::Expression { now: now.into(), becomes: becomes.into() },
        ..Choice::default()
    };
    let files = of("Show", &["Day/part-7 of it.mkv", "Day/other.mkv"]);
    let choice = how(r"part-(\d+) of (?<title>.+)\.(\w+)", "{show} E{1:3} {title}.{3}");
    assert_eq!(told(&files.plan(&choice).unwrap()), ["Day E007 it.mkv", "NoMatch"]);
    // The folder, and a "/" in a set that is none.
    let choice = how(r"Day/part-(?<episode>\d+)[^/]*", "S{season:2}E{episode:2}.{ext}");
    assert_eq!(told(&files.plan(&choice).unwrap()), ["S01E07.mkv", "NoMatch"]);
    // A part of the name is not enough: the rest would be lost unseen.
    assert_eq!(told(&files.plan(&how(r"part-(\d+)", "{1}.{ext}")).unwrap())[0], "NoMatch");

    assert!(matches!(files.plan(&how("(", "{1}")), Err(PatternFault::Expression(_))));
    assert!(matches!(files.plan(&how(")|(", "{1}")), Err(PatternFault::Expression(_))));
    assert!(matches!(files.plan(&how(r"(\w{1000}){1000}", "{1}")), Err(PatternFault::Expression(_))));
    assert_eq!(files.plan(&how("(a)", "{2}")), Err(PatternFault::Unknown("2".into())));
    let slow = of("Show", &[&format!("{}.mkv", "a".repeat(240))]);
    let begun = std::time::Instant::now();
    assert_eq!(told(&slow.plan(&how("(a+)+(a+)+b", "{1}.{ext}")).unwrap()), ["NoMatch"]);
    assert!(begun.elapsed().as_secs() < 2);
}

#[test]
fn a_pattern_that_says_nothing_is_refused_as_a_whole() {
    let files = of("Show", &["s01e01.mkv"]);
    let fault = |c: &Choice| files.plan(c).unwrap_err();
    assert_eq!(fault(&pattern(" ")), PatternFault::Empty);
    assert_eq!(fault(&pattern("{show")), PatternFault::Open);
    assert_eq!(fault(&pattern("{shows}.{ext}")), PatternFault::Unknown("shows".into()));
    assert_eq!(fault(&pattern("{season:x}.{ext}")), PatternFault::Unknown("season:x".into()));
    assert_eq!(fault(&pattern("{show}/{episode}.{ext}")), PatternFault::Folder);
    assert_eq!(fault(&mask("{show}{show}", "{show}.{ext}")), PatternFault::Twice("show".into()));
    assert_eq!(fault(&mask("{any}", "{any}.{ext}")), PatternFault::Unknown("any".into()));
}

/// Every concept of the window shows the parts in the old name.
#[test]
fn the_parts_have_their_places() {
    let files = of("Шоу", &["Сезон 3/Шоу - выпуск 7 - 01.03.2024 - Имя.mkv"]);
    let lines = files.plan(&Choice::default()).unwrap();
    let (line, parts) = (&lines[0], lines[0].parts);
    let text = |s: Span| match s.at {
        At::Name => &line.old[s.range()],
        At::Folder(d) => &line.folders[d as usize][s.range()],
        At::Torrent => unreachable!(),
    };
    let season = parts.season.unwrap();
    assert_eq!((season.n, text(season.span)), (3, "Сезон 3"));
    let Episode::Found { first: 7, last: 7, span } = parts.episode else { panic!("{parts:?}") };
    assert_eq!(text(span), "выпуск 7");
    assert_eq!(text(parts.show.unwrap()), "Шоу");
    assert_eq!(text(parts.date.unwrap()), "01.03.2024");
    assert_eq!(text(parts.title.unwrap()), "Имя");
    assert_eq!(parts.rest.map(|r| r.map(text)), [Some("01.03.2024 - Имя"), None, None, None]);

    let by_hand = mask("{show}/{any} {season}/{any} {episode} - {rest}.{ext}", "{episode} {rest}.{ext}");
    let lines = files.plan(&by_hand).unwrap();
    assert_eq!(lines[0].new.as_deref(), Some("7 01.03.2024 - Имя.mkv"));
    assert_eq!(lines[0].parts.show.unwrap(), Span::new(At::Torrent, 0.."Шоу".len()));
    assert_eq!(lines[0].parts.season.unwrap().span.at, At::Folder(0));
}

/// It is asked at each key. The numbers of a release build are printed with `--nocapture`.
#[test]
fn thousands_of_files_take_no_time() {
    let files: Vec<(usize, Vec<String>)> = (0..5000)
        .map(|i| (i, path(&format!("Сезон {}/выпуск {} - 01.03.2024 - что-то ещё.mkv", i / 100 + 1, i % 100 + 1))))
        .collect();
    let at = std::time::Instant::now();
    let show = Renaming::new("Название шоу", files, ".!qB");
    let read = at.elapsed();
    let by_hand = mask(
        "{show}/Сезон {season}/выпуск {episode} - {date} - {title}.{ext}",
        "{show} - S{season:2}E{episode:2} - {date} - {title}.{ext}",
    );
    for choice in [Choice::default(), by_hand] {
        let at = std::time::Instant::now();
        let lines = show.plan(&choice).unwrap();
        println!("5000 files: read in {read:?}, planned in {:?}", at.elapsed());
        assert_eq!(names(&lines).unwrap().len(), 5000);
        assert!(at.elapsed().as_secs() < 5);
    }
}

/// What the others get after the first file's name was corrected; None when one name does not tell.
fn learned(name: &str, files: &[&str], typed: &str) -> Option<Vec<String>> {
    let files = of(name, files);
    let next = files.learn(&Choice::default(), 0, typed)?;
    Some(told(&files.plan(&next).unwrap()))
}

#[test]
fn one_corrected_name_teaches_the_others() {
    let shows = ["Сезон 1/выпуск 1 - 01.03.2024 - Имя 1080p.mkv", "Сезон 1/выпуск 12 - 02.03.2024 - Два.mkv"];
    let table: &[(&str, &str)] = &[
        ("Шоу - S01E01 - 01.03.2024 - Имя 1080p.mkv", "Шоу - S01E12 - 02.03.2024 - Два.mkv"),
        ("Шоу S01E01.mkv", "Шоу S01E12.mkv"),
        ("Шоу - 1x01 - Имя.mkv", "Шоу - 1x12 - Два.mkv"),
        ("Шоу - S1E1 (Имя).mkv", "Шоу - S1E12 (Два).mkv"),
        ("S01E001 01.03.2024.mkv", "S01E012 02.03.2024.mkv"),
        // The show under another name: the title says which part is which.
        ("The Show! - S01E01 - Имя.mkv", "The Show! - S01E12 - Два.mkv"),
        // Only a word all of them have.
        ("Серия 1.mkv", "Серия 12.mkv"),
    ];
    for (typed, other) in table {
        assert_eq!(learned("Шоу", &shows, typed).unwrap(), [*typed, *other], "{typed}");
    }

    // Season 2 counted from the first episode of all, and one its files do not name.
    assert_eq!(
        learned("Show", &["E13 One.mkv", "E14 Two.mkv"], "Show - S02E01 - One.mkv").unwrap(),
        ["Show - S02E01 - One.mkv", "Show - S02E02 - Two.mkv"]
    );
    // Numbers nobody could be sure of: a mask is made around them.
    assert_eq!(
        learned("Show", &["Tape 1 Hello.mkv", "Tape 2 World.mkv", "Other.mkv"], "Show - S01E01 - Hello.mkv").unwrap(),
        ["Show - S01E01 - Hello.mkv", "Show - S01E02 - World.mkv", "NoMatch"]
    );
    let files = of("Show", &["Tape 1.mkv", "Tape 2.mkv"]);
    let next = files.learn(&Choice::default(), 0, "Show S01E01.mkv").unwrap();
    assert_eq!(
        next.how,
        How::Mask { now: "Tape {episode}.{ext}".into(), becomes: "{show} S{season:2}E{episode:2}.{ext}".into() }
    );
    // A companion teaches as its video does.
    let files = of("Show", &["episode 1.mkv", "episode 1.ru.srt", "episode 2.mkv"]);
    let next = files.learn(&Choice::default(), 1, "Show 1x01.ru.srt").unwrap();
    assert_eq!(told(&files.plan(&next).unwrap()), ["Show 1x01.mkv", "Show 1x01.ru.srt", "Show 1x02.mkv"]);
}

#[test]
fn one_name_does_not_tell_everything() {
    let files = ["Season 1/episode 5 - Name 2.mkv", "Season 1/episode 6 - Two.mkv"];
    for typed in [
        // No number of an episode.
        "Name.mkv",
        // A title that is not in the old name: whose is it?
        "Show - S01E05 - Another title.mkv",
        // The 2 of its title, or three episodes less?
        "Show - S01E02.mkv",
        // A new title of this one, or the show?
        "The First One - S01E05.mkv",
        // Another ending.
        "Show - S01E05.avi",
        "Show {x} S01E05.mkv",
        // Its own title before the number would become the show of all.
        "Name 2 - S01E05x.mkv",
    ] {
        assert_eq!(learned("Show", &files, typed), None, "{typed}");
    }
    // The number stands there twice, or nothing else is like it.
    assert_eq!(learned("Show", &["Tape 1 of 1.mkv", "Tape 2.mkv"], "Show S01E01.mkv").map(|_| ()), Some(()));
    assert_eq!(learned("Show", &["Tape 3 3.mkv", "Tape 2 3.mkv"], "Show S01E03.mkv"), None);
    assert_eq!(learned("Show", &["Tape 1.mkv", "Other.mkv"], "Show S01E01.mkv"), None);
}

/// A season counted anew: its files go on from the number typed, up or down, in this season or in another
/// one. The files of the other seasons keep their numbers, and so do the specials.
#[test]
fn a_season_is_counted_anew_and_the_others_are_not() {
    let files = [
        "Season 1/ep 1 - One.mkv",
        "Season 1/ep 2 - Two.mkv",
        "Season 2/ep 1 - Uno.mkv",
        "Specials/ep 1 - Extra.mkv",
    ];
    let show = of("Show", &files);
    let next = show.learn(&Choice::default(), 0, "Show - S02E13 - One.mkv").unwrap();
    assert_eq!(next.seasons, [(Some(1), Shift { season: Some(2), by: 12 })].into());
    let lines = show.plan(&next).unwrap();
    assert_eq!(
        told(&lines),
        ["Show - S02E13 - One.mkv", "Show - S02E14 - Two.mkv", "Show - S02E01 - Uno.mkv", "Show - S00E01 - Extra.mkv"]
    );
    // And back, from the choice as it is now.
    let back = show.learn(&next, 1, "Show - S01E02 - Two.mkv").unwrap();
    assert_eq!(told(&show.plan(&back).unwrap()), told(&show.plan(&Choice::default()).unwrap()));
    // The specials are no season's.
    assert_eq!(show.learn(&next, 3, "Show - S01E05 - Extra.mkv"), None);
    assert_eq!(show.learn(&next, 0, "Show - S00E01 - One.mkv"), None);

    // One number taken off for all leaves the specials alone too.
    let all = Choice { subtract: 1, ..Choice::default() };
    let lines = show.plan(&all).unwrap();
    assert_eq!(told(&lines)[1..], ["Show - S01E01 - Two.mkv", "BelowOne", "Show - S00E01 - Extra.mkv"]);
}

/// One name that cannot be the rule of the others: it stays the name of that file.
#[test]
fn a_new_season_is_not_learnt_from_what_stands_apart() {
    // Counted through: where the second season begins, the first one ends.
    let files: Vec<String> = (1..=36).map(|n| format!("ep {n:02} - T.mkv")).collect();
    let show = of("Show", &files.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(show.learn(&Choice::default(), 12, "Show - S02E01 - T.mkv"), None);
    // The first ones left out, it is a rule for the rest.
    let rest = Choice { ticked: (0..12).map(|i| (i, false)).collect(), ..Choice::default() };
    let next = show.learn(&rest, 12, "Show - S02E01 - T.mkv").unwrap();
    assert_eq!(told(&show.plan(&next).unwrap())[35], "Show - S02E24 - T.mkv");
    // The folder says which files are of that season, and all of them have a place.
    let files = ["Season 1/ep 12 - A.mkv", "Season 2/ep 13 - B.mkv", "Season 2/ep 14 - C.mkv"];
    let next = of("Show", &files).learn(&Choice::default(), 1, "Show - S02E01 - B.mkv").unwrap();
    assert_eq!(told(&of("Show", &files).plan(&next).unwrap())[2], "Show - S02E02 - C.mkv");

    let zero = ["ep 0 - Pilot.mkv", "ep 1 - A.mkv", "ep 2 - B.mkv"];
    assert_eq!(learned("Show", &zero, "Show - S00E00 - Pilot.mkv"), None);
    assert_eq!(learned("Show", &zero, "Show - S00E01 - Pilot.mkv"), None);
    assert_eq!(learned("Show", &zero, "Show - S02E00 - Pilot.mkv"), None);
    assert_eq!(learned("Show", &zero[1..], "Show - S00E01 - A.mkv"), None);
    assert_eq!(learned("Show", &["Tape 0 x.mkv", "Tape 1 y.mkv", "Tape 2 z.mkv"], "Show S00E00 x.mkv"), None);
    // The season is the one they have: only the looks are learnt, or a count that begins with 0.
    assert_eq!(learned("Show", &zero, "Show 1x00 Pilot.mkv").unwrap()[1], "Show 1x01 A.mkv");
    assert_eq!(learned("Show", &zero, "Show - S01E01 - Pilot.mkv").unwrap()[2], "Show - S01E03 - B.mkv");
    // Nobody else is there to be taken along.
    assert_eq!(learned("Show", &zero[..1], "Show - S00E01 - Pilot.mkv").unwrap(), ["Show - S00E01 - Pilot.mkv"]);
}

#[test]
fn a_date_has_no_number_of_an_episode() {
    let files = ["2024-03-05 Guest.mkv", "2024-03-06 Host.mkv", "2024-04-05 Other.mkv"];
    for typed in ["Show S01E05 Guest.mkv", "Show S03E05 Guest.mkv", "Show S01E03 Guest.mkv"] {
        assert_eq!(learned("Show", &files, typed), None, "{typed}");
    }
    // Nor does one stand in the way of a new count.
    assert_eq!(
        learned("Show", &["E13 2024-03-01 One.mkv", "E14 2024-03-08 Two.mkv"], "Show - S01E01 - 2024-03-01 One.mkv").unwrap(),
        ["Show - S01E01 - 2024-03-01 One.mkv", "Show - S01E02 - 2024-03-08 Two.mkv"]
    );
}

/// The same number twice stops nothing, and the window can ask: `Disc 1` and `Disc 2` may be one season.
#[test]
fn one_number_in_two_folders_is_said() {
    let files = of("Show", &["Disc 1/episode 1.mkv", "Disc 1/episode 2.mkv", "Disc 2/episode 1.mkv", "Disc 2/episode 1.srt"]);
    let lines = files.plan(&Choice::default()).unwrap();
    assert_eq!(lines.iter().map(|l| l.same_number).collect::<Vec<_>>(), [Some(2), None, Some(0), None]);
    assert_eq!(lines[1].number, Some((1, 2, 2)));
    assert!(names(&lines).is_some());
    let apart = Choice { ticked: [(2, false)].into(), ..Choice::default() };
    assert_eq!(files.plan(&apart).unwrap()[0].same_number, None);
}

/// It is the new names that are compared, however they came about.
#[test]
fn one_number_is_said_by_what_the_new_names_say() {
    let same = |files: &[&str], choice: &Choice| -> Vec<Option<usize>> {
        of("Show", files).plan(choice).unwrap().iter().map(|l| l.same_number).collect()
    };
    let typed = |names: &[(usize, &str)], choice: Choice| Choice {
        typed: names.iter().map(|(at, name)| (*at, (*name).to_owned())).collect(),
        ..choice
    };
    let two = ["ep 1 - A.mkv", "ep 2 - B.mkv"];
    // Typed for one, made for the other; the show under any name.
    assert_eq!(same(&two, &typed(&[(0, "Show - S01E02 - A.mkv")], Choice::default())), [Some(1), Some(0)]);
    assert_eq!(same(&two, &typed(&[(0, "S01E03.mkv"), (1, "Other 1x03.mkv")], Choice::default())), [Some(1), Some(0)]);
    assert_eq!(same(&two, &typed(&[(0, "Show - S02E02 - A.mkv")], Choice::default())), [None, None]);
    // Two episodes in one file, and one of the two beside it.
    assert_eq!(
        same(&["S01E01-E02 - A.mkv", "S01E02 - B.mkv", "S01E02-E03 - C.mkv", "S01E04.mkv"], &Choice::default()),
        [Some(1), Some(0), Some(0), None]
    );
    // A pattern without the season: two seasons become one. With the season in letters of its own it says one.
    let seasons = ["Season 1/ep 1.mkv", "Season 2/ep 1.mkv", "Season 2/ep 2.mkv"];
    assert_eq!(same(&seasons, &pattern("{show} E{episode}.{ext}")), [Some(1), Some(0), None]);
    assert_eq!(same(&seasons, &pattern("{show} S05E{episode}.{ext}")), [Some(1), Some(0), None]);
    assert_eq!(same(&seasons, &Choice::default()), [None; 3]);
    // One without a season beside one that has it: the folder says the rest.
    assert_eq!(same(&seasons, &typed(&[(2, "Show E01 again.mkv")], Choice::default())), [None, Some(2), Some(1)]);
    // No number in the new names, none to compare.
    assert_eq!(same(&seasons, &pattern("{show} {rest}.{ext}")), [None; 3]);
    let lines = of("Show", &two);
    let lines = lines.plan(&typed(&[(1, "Show S03E07-E08.mkv")], Choice::default())).unwrap();
    assert_eq!(lines[1].number, Some((3, 7, 8)));
}
