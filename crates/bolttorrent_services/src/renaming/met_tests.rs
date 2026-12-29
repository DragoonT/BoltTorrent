//! Names as torrents have them, and what becomes of each: a wrong number that looks right is the worst of
//! all. "= 2" behind a name: the file at that place of the list has the same number.

pub(super) type Torrent = (&'static str, &'static [(&'static str, &'static str)]);

pub(super) const MET: &[Torrent] = &[
    ("Show", &[
        ("Show.S01E01E02.1080p.mkv", "Show - S01E01-E02 - 1080p.mkv"),
        ("Show.S01E03.mkv", "Show - S01E03.mkv"),
    ]),
    ("Show", &[
        ("Show.S01E01E02E03.1080p.mkv", "Show - S01E01-E03 - 1080p.mkv"),
        ("Show S01E04-E05-E06.mkv", "Show - S01E04-E06.mkv"),
        ("Show.S01E07-08.mkv", "Show - S01E07-E08.mkv"),
        ("Show.S01E09+E10.mkv", "Show - S01E09-E10.mkv"),
        ("Show S01 E11.mkv", "Show - S01E11.mkv"),
        ("Show S01E12 & E13.mkv", "Show - S01E12-E13.mkv"),
        ("Show S01E14, E15.mkv", "Show - S01E14-E15.mkv"),
    ]),
    // Figures of other alphabets are read by nobody: no number, and never a 0.
    ("Show", &[
        ("Show 1x０３ a.mkv", "NoNumber"),
        ("Show S01E٠٥ b.mkv", "NoNumber"),
        ("Show.S01E07.mkv", "Show - S01E07.mkv"),
    ]),
    ("Show.S01.2160p.WEB-DL", &[
        ("Show.S01E01.10bit.2160p.WEB-DL.mkv", "Show - S01E01 - 10bit 2160p WEB-DL.mkv"),
    ]),
    ("Breaking Bad", &[
        ("Season 1/101 - Pilot.mkv", "Breaking Bad - S01E01 - Pilot.mkv"),
        ("Season 1/102 - Cat's in the Bag.mkv", "Breaking Bad - S01E02 - Cat's in the Bag.mkv"),
        ("Season 1/103 - And the Bag's in the River.mkv", "Breaking Bad - S01E03 - And the Bag's in the River.mkv"),
    ]),
    ("Friends", &[
        ("Season 2/Friends - 201 - The One.mkv", "Friends - S02E01 - The One.mkv"),
        ("Season 2/Friends - 202 - The Two.mkv", "Friends - S02E02 - The Two.mkv"),
    ]),
    ("Friends", &[
        ("Friends.201.The.One.mkv", "NoNumber"),
        ("Friends.202.The.Two.mkv", "NoNumber"),
        ("Friends.210.The.Ten.mkv", "NoNumber"),
    ]),
    ("Films", &[
        ("01. Alien (1979).mkv", "Unclear(1)"),
        ("02. Aliens (1986).mkv", "Unclear(2)"),
        ("03. Alien 3 (1992).mkv", "Unclear(3)"),
    ]),
    ("Гарри Поттер", &[
        ("1. Гарри Поттер и философский камень (2001).mkv", "Unclear(1)"),
        ("2. Гарри Поттер и Тайная комната (2002).mkv", "Unclear(2)"),
    ]),
    ("Кинокомпания", &[
        ("Часть 1. Начало.mkv", "NoNumber"),
        ("Часть 2. Конец.mkv", "NoNumber"),
    ]),
    ("The Daily Show", &[
        ("The.Daily.Show.2024.03.05.Guest.Name.720p.WEB.mkv", "NoNumber"),
        ("The.Daily.Show.2024.03.06.720p.WEB.mkv", "NoNumber"),
    ]),
    ("The Late Show", &[
        ("the.late.show.2024-03-05.john.1080p.mkv", "NoNumber"),
    ]),
    ("Вечерний Ургант", &[
        ("Вечерний Ургант - выпуск 1234 (05.03.2020).mkv", "Вечерний Ургант - S01E1234 - (05.03.2020).mkv"),
        ("Вечерний Ургант. 1235 выпуск от 06.03.2020.mp4", "Вечерний Ургант - S01E1235 - от 06.03.2020.mp4"),
    ]),
    ("Вечерний Ургант", &[
        ("Вечерний Ургант 05.03.2020.mkv", "NoNumber"),
        ("Вечерний Ургант 20-03-05.mkv", "NoNumber"),
        ("Вечерний Ургант 5 марта 2020.mkv", "NoNumber"),
        ("2020.03.05 - Гость 7.mkv", "Unclear(7)"),
    ]),
    ("Что было дальше", &[
        ("Что было дальше_ - 3 сезон, 5 выпуск. Гость.mp4", "Что было дальше - S03E05 - Гость.mp4"),
        ("ЧБД s3e06.mp4", "Что было дальше - S03E06 - ЧБД.mp4"),
        ("ЧБД 3.07.mp4", "Unclear(7)"),
    ]),
    ("Comedy Club", &[
        ("Comedy Club 19 сезон 12 выпуск (2023-05-05).mp4", "Comedy Club - S19E12 - (2023-05-05).mp4"),
    ]),
    ("One Piece", &[
        ("[SubsPlease] One Piece - 1071 (1080p) [ABCD1234].mkv", "One Piece - S01E1071 - (1080p) [ABCD1234].mkv"),
        ("[SubsPlease] One Piece - 1072v2 (1080p) [ABCD1235].mkv", "One Piece - S01E1072 - (1080p) [ABCD1235].mkv"),
    ]),
    ("Naruto Shippuuden", &[
        ("Naruto Shippuuden 001.mkv", "Naruto Shippuuden - S01E01.mkv"),
        ("Naruto Shippuuden 100.mkv", "Naruto Shippuuden - S01E100.mkv"),
        ("Naruto Shippuuden 500.mkv", "Naruto Shippuuden - S01E500.mkv"),
    ]),
    ("86", &[
        ("[Grp] 86 - 01 [1080p].mkv", "86 - S01E01 - [1080p].mkv"),
        ("[Grp] 86 - 02 [1080p].mkv", "86 - S01E02 - [1080p].mkv"),
    ]),
    ("86 Eighty-Six", &[
        ("86 Eighty-Six - 05.mkv", "86 Eighty-Six - S01E05.mkv"),
    ]),
    ("Mob Psycho 100", &[
        ("[Grp] Mob Psycho 100 - 05 [1080p].mkv", "Mob Psycho 100 - S01E05 - [1080p].mkv"),
        ("Mob Psycho 100 S2 - 06.mkv", "Mob Psycho 100 - S02E06.mkv"),
        ("[Grp] Mob Psycho 100 [07].mkv", "Mob Psycho 100 - S01E07.mkv"),
        ("Mob Psycho 100.mkv", "Unclear(100)"),
    ]),
    ("Mob Psycho 100", &[
        ("[Grp] Mob Psycho 100 II - 06.mkv", "Mob Psycho 100 - S01E06 - II.mkv"),
    ]),
    ("Re Zero", &[
        ("[Grp] Re Zero kara Hajimeru 2nd Season - 05 [1080p].mkv", "Re Zero - S02E05 - kara Hajimeru [1080p].mkv = 1"),
        ("[Grp] Re Zero 2nd Season Part 2 - 05 [1080p].mkv", "Re Zero - S02E05 - Part 2 [1080p].mkv = 0"),
        ("[Grp] Re Zero S2 Part 2 - 06.mkv", "Re Zero - S02E06 - Part 2.mkv"),
    ]),
    ("Attack on Titan", &[
        ("[Grp] Attack on Titan - The Final Season - 60 [1080p].mkv", "NoNumber"),
        ("[Grp] Attack on Titan - S04E17 (76) [1080p].mkv", "Attack on Titan - S04E17 - (76) [1080p].mkv"),
        ("[Grp] Attack on Titan - 13.5 [1080p].mkv", "Unclear(5)"),
        ("[Grp] Attack on Titan - 25.5 (Recap).mkv", "Unclear(5)"),
    ]),
    ("Kaguya", &[
        ("[Grp] Kaguya - 01-02 [1080p].mkv", "Unclear(2)"),
        ("[Grp] Kaguya - 03 ~ 04.mkv", "Unclear(4)"),
        ("[Grp] Kaguya - 05 END.mkv", "NoNumber"),
    ]),
    ("24", &[
        ("24 S01E01 - 12-00 A.M.mkv", "24 - S01E01 - 12-00 A.M.mkv"),
        ("24 - 1x02.mkv", "24 - S01E02.mkv"),
        ("24.S01E03.mkv", "24 - S01E03.mkv"),
    ]),
    ("24", &[
        ("Season 1/24 - 01.mkv", "24 - S01E01.mkv"),
        ("Season 1/24 - 02.mkv", "24 - S01E02.mkv"),
    ]),
    ("Area 51", &[
        ("Area 51 01.mkv", "Area 51 - S01E01.mkv"),
        ("Area 51 02.mkv", "Area 51 - S01E02.mkv"),
    ]),
    ("1883", &[
        ("1883.S01E01.1080p.mkv", "1883 - S01E01 - 1080p.mkv"),
        ("1883 - 02 - Title.mkv", "1883 - S01E02 - Title.mkv"),
    ]),
    ("The 100", &[
        ("The 100 - 1x01.mkv", "The 100 - S01E01.mkv"),
        ("The.100.S02E03.mkv", "The 100 - S02E03.mkv"),
        ("The 100 104.mkv", "Unclear(104)"),
    ]),
    ("Warehouse 13", &[
        ("Warehouse 13 - Pilot.mkv", "NoNumber"),
        ("Warehouse.13.1x02.mkv", "Warehouse 13 - S01E02.mkv"),
    ]),
    ("Метод", &[
        ("Метод (01 серия).avi", "Метод - S01E01.avi"),
        ("Метод (02 серия).avi", "Метод - S01E02.avi"),
    ]),
    ("Метод 2", &[
        ("Метод 2. 01 серия.avi", "Метод 2 - S01E01.avi"),
        ("Метод-2 - серия 02.avi", "Метод 2 - S01E02.avi"),
        ("Метод 2 (3 серия).avi", "Метод 2 - S01E03.avi"),
        ("Метод 2 04.avi", "Unclear(4)"),
    ]),
    ("Кухня", &[
        ("Kuhnya.S01.E05.2012.avi", "Кухня - S01E05 - Kuhnya - 2012.avi = 4"),
        ("Kuhnya.(01.seriya.iz.20).2012.avi", "NoNumber"),
        ("Кухня_01x07.avi", "Кухня - S01E07.avi"),
        ("Кухня.02.серия.avi", "Кухня - S01E02.avi"),
        ("Кухня.(05.серия.из.20).avi", "Кухня - S01E05 - из 20.avi = 0"),
    ]),
    ("Склифосовский (сезон 1-3)", &[
        ("1 сезон/01.avi", "Склифосовский - S01E01.avi"),
        ("2 сезон/01.avi", "Склифосовский - S02E01.avi"),
        ("3 сезон/Склиф 3 - 01.avi", "Склифосовский - S03E01 - Склиф 3.avi"),
    ]),
    ("Склифосовский. Сезон 3", &[
        ("Склифосовский-3. 01.avi", "Склифосовский - S03E01.avi"),
        ("Склифосовский-3. 02.avi", "Склифосовский - S03E02.avi"),
        ("Склифосовский 3 (03).avi", "Unclear(3)"),
    ]),
    ("Место встречи", &[
        ("1-я серия - Начало.avi", "Место встречи - S01E01 - Начало.avi"),
        ("Серия вторая.avi", "NoNumber"),
        ("Фильм 1. Серия 2.avi", "Место встречи - S01E02 - Фильм 1.avi = 3"),
        ("Фильм 2 Серия 2.avi", "Место встречи - S01E02 - Фильм 2.avi = 2"),
    ]),
    ("Шерлок Холмс", &[
        ("Фильм 1/Серия 1.avi", "Шерлок Холмс - S01E01.avi = 2"),
        ("Фильм 1/Серия 2.avi", "Шерлок Холмс - S01E02.avi = 3"),
        ("Фильм 2/Серия 1.avi", "Шерлок Холмс - S01E01.avi = 0"),
        ("Фильм 2/Серия 2.avi", "Шерлок Холмс - S01E02.avi = 1"),
    ]),
    ("Show", &[
        ("Disc 1/episode 1.mkv", "Show - S01E01.mkv = 1"),
        ("Disc 2/episode 1.mkv", "Show - S01E01.mkv = 0"),
        ("Disc 2/episode 1.srt", "Show - S01E01.srt"),
    ]),
    ("Show Complete", &[
        ("Show S01/Show S01E01.mkv", "Show Complete - S01E01 - Show.mkv"),
        ("Show S01/Subs/Show S01E01/2_English.srt", "Show Complete - S01E01 - Show.2_English.srt"),
        ("Show S01/Subs/Show S01E01/3_French.srt", "Show Complete - S01E01 - Show.3_French.srt"),
    ]),
    ("Show", &[
        ("Show.S01E01.mkv", "Show - S01E01.mkv"),
        ("Show.S01E02.mkv", "Show - S01E02.mkv"),
        ("Subs/Show.S01E01/2_English.srt", "Show - S01E01.2_English.srt"),
        ("Subs/Show.S01E02/2_English.srt", "Show - S01E02.2_English.srt"),
        ("Subs/3_English.srt", "Other"),
    ]),
    ("Show", &[
        ("Show.S01E01.mkv", "Show - S01E01.mkv"),
        ("Subs/Show.S01E01.rus.srt", "Meets(2) Show - S01E01.rus.srt"),
        ("Subs/01 rus.srt", "Meets(1) Show - S01E01.rus.srt"),
        ("Rus Sound/Show.S01E01.mka", "Show - S01E01.mka"),
        ("Show.S01E01.720p.srt", "Show - S01E01.720p.srt"),
    ]),
    ("Show", &[
        ("S01E01.mkv", "Show - S01E01.mkv = 1"),
        ("S01E01.mp4", "Show - S01E01.mp4 = 0"),
        ("S01E01.srt", "Show - S01E01.srt"),
    ]),
    ("Show", &[
        ("S01E01.mkv", "Show - S01E01.mkv = 1"),
        ("S01E01.commentary.mkv", "Show - S01E01 - commentary.mkv = 0"),
        ("S01E01.commentary.srt", "Show - S01E01 - commentary.srt"),
    ]),
    ("Show", &[
        ("Season 1/S01E01 - A.mkv", "Show - S01E01 - A.mkv = 1"),
        ("Season 1/S01E01 - A.mp4", "Show - S01E01 - A.mp4 = 0"),
        ("Season 1/S01E01 - B.mkv", "Show - S01E01 - B.mkv = 0"),
    ]),
    ("Film", &[
        ("Film.2020.1080p.mkv", "NoNumber"),
        ("Film.2020.1080p.srt", "NoNumber"),
    ]),
    ("Blade Runner 2049", &[
        ("Blade.Runner.2049.2017.1080p.mkv", "NoNumber"),
        ("Blade Runner 2049.mkv", "NoNumber"),
    ]),
    ("Ocean's Eleven Trilogy", &[
        ("Ocean's 11 (2001).mkv", "Unclear(11)"),
        ("Ocean's 12 (2004).mkv", "Unclear(12)"),
        ("Ocean's 13 (2007).mkv", "Unclear(13)"),
    ]),
    ("Film - 13", &[
        ("Apollo 13.mkv", "Unclear(13)"),
        ("Apollo 13 (1995).mkv", "Unclear(13)"),
        ("Fahrenheit 451 - 02 - x.mkv", "Film - S01E02 - Fahrenheit 451 - x.mkv"),
    ]),
    ("Course", &[
        ("01 Intro/01 Welcome.mp4", "Course - S01E01 - Welcome.mp4 = 2"),
        ("01 Intro/02 Setup.mp4", "Course - S01E02 - Setup.mp4 = 3"),
        ("02 Basics/01 Types.mp4", "Course - S01E01 - Types.mp4 = 0"),
        ("02 Basics/02 Loops.mp4", "Course - S01E02 - Loops.mp4 = 1"),
    ]),
    ("Course", &[
        ("1. Intro/1.1 Welcome.mp4", "NoNumber"),
        ("1. Intro/1.2 Setup.mp4", "NoNumber"),
        ("2. Basics/2.1 Types.mp4", "NoNumber"),
    ]),
    ("Course", &[
        ("Module 1/Lesson 1.mp4", "Unclear(1)"),
        ("Module 1/Lesson 2.mp4", "Unclear(2)"),
        ("Module 2/Lesson 1.mp4", "Unclear(1)"),
    ]),
    ("Урок", &[
        ("Урок 1. Начало.mp4", "NoNumber"),
        ("Урок 2. Конец.mp4", "NoNumber"),
        ("Урок 03.mp4", "Unclear(3)"),
    ]),
    ("Doctor Who", &[
        ("Doctor Who - Season 00/Doctor Who - s00e05.mkv", "Doctor Who - S00E05.mkv"),
        ("Series 4/Doctor Who - 4x05.mkv", "Doctor Who - S04E05.mkv"),
        ("Series 4/06 - Name.mkv", "Doctor Who - S04E06 - Name.mkv"),
        ("Doctor Who (2005) - 2x00 - Christmas.mkv", "Doctor Who - S02E00 - (2005) - Christmas.mkv"),
    ]),
    ("Show", &[
        ("Season 01/Episode 05 Part 2.mkv", "Show - S01E05 - Part 2.mkv = 1"),
        ("Season 01/Episode 05 Part 1.mkv", "Show - S01E05 - Part 1.mkv = 0"),
        ("Season 1/Show S01E07 Part 1.mkv", "Show - S01E07 - Part 1.mkv"),
        ("Season 1/Show S01E07a.mkv", "NoNumber"),
    ]),
    ("Show", &[
        ("Show 2x5.mkv", "NoNumber"),
        ("Show 1920x1080 05.mkv", "Unclear(5)"),
        ("Show 10 of 12.mkv", "Show - S01E10.mkv"),
        ("Show Ep. 3 (of 8).mkv", "Show - S01E03 - (of 8).mkv"),
        ("Show e4.mkv", "NoNumber"),
        ("Show #5.mkv", "Show - S01E05.mkv"),
        ("Show No. 6.mkv", "Unclear(6)"),
    ]),
    ("Show", &[
        ("Season 1/Show - 12.05.2020.mkv", "NoNumber"),
        ("Season 1/Show - 05.12.mkv", "Unclear(12)"),
        ("Season 1/Show 20200512.mkv", "NoNumber"),
        ("Season 1/Show 240305 Guest.mkv", "NoNumber"),
        ("Season 1/240306 Guest.mkv", "NoNumber"),
    ]),
    ("Top Gear", &[
        ("Top_Gear_-_07x03_-_2005.11.27_[HDTV].mkv", "Top Gear - S07E03 - 2005.11.27 [HDTV].mkv"),
        ("Top Gear [07x04].mkv", "Top Gear - S07E04.mkv"),
        ("Top.Gear.S07.E05.mkv", "Top Gear - S07E05.mkv"),
    ]),
    ("Стендап", &[
        ("Стендап 5 сезон 1 выпуск.mp4", "Стендап - S05E01.mp4"),
        ("Стендап 5 сезон выпуск 2.mp4", "Стендап - S05E02.mp4"),
        ("Стендап сезон 5 выпуск 3.mp4", "Стендап - S05E03.mp4"),
        ("Стендап 5-й сезон, 4-й выпуск.mp4", "Стендап - S05E04.mp4"),
        ("Стендап сезон 5 - 5.mp4", "Unclear(5)"),
    ]),
    ("Маша и Медведь", &[
        ("Маша и Медведь - 01 - Первая встреча.avi", "Маша и Медведь - S01E01 - Первая встреча.avi"),
        ("Маша и Медведь. 02. До весны не будить.avi", "NoNumber"),
        ("003. Раз, два, три.avi", "Маша и Медведь - S01E03 - Раз, два, три.avi"),
    ]),
    ("Ну погоди", &[
        ("Ну, погоди! (выпуск 01) (1969).avi", "Ну погоди - S01E01 - (1969).avi"),
        ("Ну, погоди! (выпуск 02) (1970).avi", "Ну погоди - S01E02 - (1970).avi"),
        ("Ну погоди 17-18.avi", "Unclear(18)"),
    ]),
    ("Смешарики", &[
        ("Смешарики - 1 - Скамейка.avi", "Смешарики - S01E01 - Скамейка.avi"),
        ("Смешарики - 2 - Клад.avi", "Смешарики - S01E02 - Клад.avi"),
        ("Смешарики - 12 - Туман.avi", "Смешарики - S01E12 - Туман.avi"),
    ]),
    ("Show", &[
        ("Season 1/1.mkv", "Show - S01E01.mkv = 3"),
        ("Season 1/2.mkv", "Show - S01E02.mkv"),
        ("Season 1/10.mkv", "Show - S01E10.mkv"),
        ("Season 1/1 - a.mkv", "Show - S01E01 - a.mkv = 0"),
    ]),
    ("Show", &[
        ("Season 1/Show 1080 01.mkv", "Unclear(1)"),
        ("Season 1/Show H.264 02.mkv", "NoNumber"),
        ("Season 1/Show 5.1 03.mkv", "Unclear(3)"),
    ]),
    ("Show", &[
        ("Season 1/Show - s1 - 05.mkv", "Show - S01E05.mkv"),
        ("S01/Show S01 - 06 - Title.mkv", "Show - S01E06 - Title.mkv"),
        ("S01/Show S01-07.mkv", "Show - S01E07.mkv"),
    ]),
    ("Show", &[
        ("Show Season 1 Episode 3.mkv", "Show - S01E03.mkv"),
        ("Show Season 1, Ep 4.mkv", "Show - S01E04.mkv"),
        ("Show.Season.1.Episode.05.mkv", "Show - S01E05.mkv"),
        ("Show Season 1 - 06.mkv", "Show - S01E06.mkv"),
    ]),
    ("Seinfeld", &[
        ("Seinfeld.S09E21E22.The.Clip.Show.mkv", "Seinfeld - S09E21-E22 - The Clip Show.mkv"),
        ("Seinfeld.S09E23.S09E24.The.Finale.mkv", "Seinfeld - S09E23-E24 - The Finale.mkv = 2"),
        ("Seinfeld S09E23-S09E24.mkv", "Seinfeld - S09E23-E24.mkv = 1"),
    ]),
    ("Show", &[
        ("S01E01 - 10 Things.mkv", "Show - S01E01 - 10 Things.mkv"),
        ("S01E02-03 Things.mkv", "Show - S01E02-E03 - Things.mkv"),
        ("S01E04 - 05.mkv", "Show - S01E04 - 05.mkv"),
        ("S01E05-720p.mkv", "Show - S01E05 - 720p.mkv"),
        ("Show.S01E06-1080p.mkv", "Show - S01E06 - 1080p.mkv"),
        ("Show.S01E07-10bit.mkv", "Show - S01E07 - 10bit.mkv"),
        ("Show S01E08-100 Days.mkv", "Show - S01E08 - 100 Days.mkv"),
        ("Show S01E09-12 Angry Men.mkv", "Show - S01E09 - 12 Angry Men.mkv"),
    ]),
    ("Show", &[
        ("1x01-02.mkv", "Show - S01E01-E02.mkv"),
        ("1x03-13 Ghosts.mkv", "Meets(2) Show - S01E03 - 13 Ghosts.mkv = 2"),
        ("episode 3-13 ghosts.mkv", "Meets(1) Show - S01E03 - 13 ghosts.mkv = 1"),
        ("серия 5-10 негритят.mkv", "Show - S01E05 - 10 негритят.mkv"),
    ]),
    ("Show", &[
        ("Show [s01e01-10].avi", "Unclear(1)"),
        ("Show S02E01-10 1080p.mkv", "Unclear(1)"),
        ("Show 3x01-12.mkv", "Unclear(1)"),
        ("Show выпуск 201-210.avi", "Unclear(201)"),
        ("Show 301-310 выпуск.avi", "Unclear(301)"),
        ("Show ep 1-10.mkv", "Unclear(1)"),
        ("Show 1-40 серии.avi", "Unclear(1)"),
        ("Show S04E01-E05.mkv", "Show - S04E01-E05.mkv"),
        ("Show ep 5-10 негритят.mkv", "Show - S01E05 - 10 негритят.mkv"),
        ("Show S05E05-2160.mkv", "Show - S05E05 - 2160.mkv"),
    ]),
    ("Show", &[
        ("23 серия 2 сезона.avi", "Show - S02E23.avi"),
        ("Show - 2 сезона 5 серия.avi", "Show - S02E05.avi"),
        ("Show - 3-го сезона 6-я серия.avi", "Show - S03E06.avi"),
        ("Show - Series 2 Episode 1.mkv", "Show - S02E01.mkv"),
        ("Show Series 2, Ep. 3 - Title.mkv", "Show - S02E03 - Title.mkv"),
        ("Show 2 сезона.avi", "NoNumber"),
        ("Show - Episode 7 - World Series 2.mkv", "Show - S01E07 - World Series 2.mkv"),
    ]),
    ("Show", &[
        ("4 сезон/08. Сезон 5 на носу.avi", "Show - S04E08 - Сезон 5 на носу.avi"),
        ("4 сезон/09. Сезон охоты.avi", "Show - S04E09 - Сезон охоты.avi"),
        ("4 сезон/Show 5 сезон 1 серия.avi", "Show - S05E01.avi"),
        ("4 сезон/Show Season 5 Episode 2.avi", "Show - S05E02.avi"),
    ]),
    ("One Piece", &[
        ("Season 1/101 - A.mkv", "One Piece - S01E101 - A.mkv"),
        ("Season 1/102 - B.mkv", "One Piece - S01E102 - B.mkv"),
        ("Season 2/103 - C.mkv", "One Piece - S02E103 - C.mkv"),
    ]),
    ("Show", &[
        ("Season 1/01 - A.mkv", "Show - S01E01 - A.mkv"),
        ("Season 1/02 - B.mkv", "Show - S01E02 - B.mkv"),
        ("Season 2/201 - C.mkv", "Unclear(201)"),
        ("Season 2/202 - D.mkv", "Unclear(202)"),
    ]),
    ("Show", &[
        ("Season 1/101 - A.mkv", "Show - S01E01 - A.mkv"),
        ("Season 1/102 - B.mkv", "Show - S01E02 - B.mkv"),
        ("Season 2/201 - C.mkv", "Show - S02E01 - C.mkv"),
        ("Season 2/202 - D.mkv", "Show - S02E02 - D.mkv"),
        ("Specials/01 - E.mkv", "Show - S00E01 - E.mkv"),
        ("Extras/Interview.mkv", "NoNumber"),
    ]),
    ("Pokemon", &[
        ("Pokemon 001 - I Choose You.mkv", "Pokemon - S01E01 - I Choose You.mkv"),
        ("Pokemon 002 - Emergency.mkv", "Pokemon - S01E02 - Emergency.mkv"),
    ]),
    ("Тайны следствия", &[
        ("Тайны следствия 10/Фильм 1 Серия 1.avi", "Тайны следствия - S01E01 - Фильм 1.avi = 1"),
        ("Тайны следствия-11/01 серия.avi", "Тайны следствия - S01E01.avi = 0"),
        ("Тайны следствия-12/01 серия.avi", "Тайны следствия - S01E01.avi = 0"),
    ]),
    ("Show", &[
        ("Bonus 1.mkv", "NoNumber"),
        ("Season 1/Behind the Scenes.mkv", "NoNumber"),
        ("Season 1/S01E01 - The Interview.mkv", "Show - S01E01 - The Interview.mkv"),
        ("Season 1/02 - The Interview.mkv", "Show - S01E02 - The Interview.mkv"),
        ("Season 1/03 - Trailer Park.mkv", "Show - S01E03 - Trailer Park.mkv"),
        ("Interview with a Vampire - 04.mkv", "NoNumber"),
    ]),
    ("Death Note", &[
        ("Ep 1 - Rebirth.mkv", "Death Note - S01E01 - Rebirth.mkv"),
        ("Ep 2.mkv", "Death Note - S01E02.mkv"),
        ("Death Note 03 VOSTFR.mkv", "NoNumber"),
        ("Death Note E04 VF.mkv", "Death Note - S01E04 - VF.mkv"),
    ]),
    ("Dark (Season 1-3) 2017", &[
        ("Dark/Season 3/Dark - Episode 08 - Paradise.mkv", "Dark - S03E08 - Paradise.mkv"),
        ("Dark.S1/Dark - Episode 01.mkv", "Dark - S01E01.mkv"),
    ]),
    ("Season of the Witch", &[
        ("Season of the Witch (2011).mkv", "NoNumber"),
    ]),
    ("Show", &[
        ("Show Vol. 2 Episode 3.mkv", "Show - S01E03 - Vol. 2.mkv"),
        ("Book 1/Chapter 03 - Air.mkv", "NoNumber"),
        ("Book 2/Chapter 03 - Earth.mkv", "NoNumber"),
    ]),
    ("Метод 2", &[
        ("Метод 2 серия 5.avi", "Метод 2 - S01E05.avi"),
        ("Метод 2 серия 6.avi", "Метод 2 - S01E06.avi"),
    ]),
    ("Сваты 4", &[
        ("Сваты 4 серия 1.avi", "Сваты 4 - S01E01.avi"),
        ("Сваты 4 серия 2.avi", "Сваты 4 - S01E02.avi"),
        ("Сваты 4 серия 3.avi", "Сваты 4 - S01E03.avi"),
    ]),
    ("Сваты", &[
        ("Сваты 4 серия 07.avi", "Сваты - S01E07 - 4.avi"),
    ]),
    ("Тайны следствия", &[
        ("Фильм 1 Серия 1.avi", "Тайны следствия - S01E01.avi = 2"),
        ("Фильм 1 Серия 2.avi", "Тайны следствия - S01E02.avi"),
        ("Фильм 2 Серия 1.avi", "Тайны следствия - S01E01 - Фильм 2.avi = 0"),
    ]),
    ("Area 51", &[
        ("Area 51 Episode 3.mkv", "Area 51 - S01E03.mkv"),
        ("Area 51 Episode 4.mkv", "Area 51 - S01E04.mkv"),
    ]),
    ("Show", &[
        ("Show 2 - Episode 3.mkv", "Meets(1) Show - S01E03 - 2.mkv = 1"),
        ("Show 2. Episode 3.mkv", "Meets(0) Show - S01E03 - 2.mkv = 0"),
        ("Show Part 2 Episode 3.mkv", "Show - S01E03 - Part 2.mkv = 0"),
    ]),
    ("Show", &[
        ("Show S02 - 06.mkv", "Show - S02E06.mkv"),
        ("[Grp] Show S02 - 07 [1080p].mkv", "Show - S02E07 - [1080p].mkv"),
        ("Show S02 - 08 - Title.mkv", "Show - S02E08 - Title.mkv"),
    ]),
    ("Show", &[
        ("Show, 2 сезон, 05 серия.mkv", "Show - S02E05.mkv"),
        ("Сезон 2, 06 серия.mkv", "Show - S02E06.mkv"),
        ("Сезон 2, серия 7.mkv", "Show - S02E07.mkv"),
        ("Season 2, 08 - T.mkv", "Show - S02E08 - T.mkv"),
        ("Season 2 - 09 - T.mkv", "Show - S02E09 - T.mkv"),
        ("Season 2, Episode 10.mkv", "Show - S02E10.mkv"),
    ]),
    ("Show", &[
        ("Show 24-03-05.mkv", "NoNumber"),
        ("Show 24-03-06.mkv", "NoNumber"),
        ("Show 24-03-07.mkv", "NoNumber"),
    ]),
    ("Show", &[
        ("Show 24.03.05.mkv", "NoNumber"),
        ("Show 24.03.06.mkv", "NoNumber"),
        ("Show 24.03.07.mkv", "NoNumber"),
    ]),
    ("Show", &[
        ("05.03.24.mkv", "NoNumber"),
        ("06.03.24.mkv", "NoNumber"),
        ("07.03.24.mkv", "NoNumber"),
    ]),
    ("Show", &[
        ("05.03 Guest.mkv", "NoNumber"),
        ("06.03 Host.mkv", "NoNumber"),
        ("07.03 Other.mkv", "NoNumber"),
    ]),
    ("Show", &[
        ("Season 1/101.mkv", "Show - S01E01.mkv"),
        ("Season 1/102.mkv", "Show - S01E02.mkv"),
        ("Season 2/201.mkv", "Show - S02E01.mkv"),
    ]),
    ("Show", &[
        ("101 - A.mkv", "Show - S01E101 - A.mkv"),
        ("102 - B.mkv", "Show - S01E102 - B.mkv"),
        ("201 - C.mkv", "Show - S01E201 - C.mkv"),
    ]),
    ("Show", &[
        ("Season 1/Show - 101 - A.mkv", "Unclear(101)"),
    ]),
    ("Matrix Collection", &[
        ("01 The Matrix 1999.mkv", "Matrix Collection - S01E01 - The Matrix 1999.mkv"),
        ("02 The Matrix Reloaded 2003.mkv", "Matrix Collection - S01E02 - The Matrix Reloaded 2003.mkv"),
        ("Matrix - 03 - Revolutions (2003).mkv", "Matrix Collection - S01E03 - Matrix - Revolutions (2003).mkv"),
    ]),
    ("Film 2 of 3", &[
        ("Film 2 of 3.mkv", "Film 2 of 3 - S01E02.mkv"),
        ("Film 1 of 3.mkv", "Film 2 of 3 - S01E01.mkv"),
    ]),
    ("Season 1", &[
        ("01.mkv", "Season 1 - S01E01.mkv"),
        ("02.mkv", "Season 1 - S01E02.mkv"),
    ]),
    ("Show/2", &[
        ("S01E01.mkv", "Show 2 - S01E01.mkv"),
    ]),
];
