//! Why the engine did not rename, short enough for the foot of the window and for a note: the name of the file and the
//! reason. The engine's own sentence has whole paths, two of them at times, and its reason stands behind them.

use crate::{
    i18n::{L, Lf},
    present::{engine_text, error_brief},
};

/// So much of a name is shown; the middle of a longer one is left out.
const NAME: usize = 44;

/// The last part of a path, `NAME` characters of it with its ending.
fn file(path: &str) -> String {
    let path = path.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    let name: Vec<char> = path.rsplit(['\\', '/']).next().unwrap_or(path).chars().collect();
    if name.len() <= NAME {
        return name.into_iter().collect();
    }
    let tail = NAME / 3;
    let head: String = name[..NAME - tail - 1].iter().collect();
    let tail: String = name[name.len() - tail..].iter().collect();
    format!("{}…{}", head.trim_end(), tail.trim_start())
}

/// Where a whole path begins behind " to ": a name may have that word in it.
fn is_path(text: &str) -> bool {
    text.starts_with(['/', '\\']) || text.get(1..3) == Some(":\\")
}

/// The engine's sentence `raw` in a few words, in the language of the window.
pub fn short(raw: &str) -> String {
    known(raw.trim()).unwrap_or_else(|| engine_text(raw))
}

fn known(raw: &str) -> Option<String> {
    let because = |path: &str, why: &str| {
        let why = error_brief(why);
        // "A name cannot …" behind the colon.
        let why = why.strip_prefix("A ").map_or(why.clone(), |rest| format!("a {rest}"));
        Some(Lf!("“{name}”: {why}", "«{name}»: {why}", name = file(path)))
    };
    if raw.contains("Is its drive connected?") || raw.contains("Is the drive of ") {
        return Some(
            L(
                "The drive with the files does not answer. Is it connected?",
                "Диск с\u{a0}файлами не отвечает. Он подключён?",
            )
            .to_owned(),
        );
    }
    if let Some(rest) = raw.strip_prefix("Could not rename ") {
        let (paths, why) = rest.rsplit_once(": ")?;
        let to = paths.match_indices(" to ").find(|(at, to)| is_path(&paths[at + to.len()..]))?.0;
        return because(&paths[..to], why);
    }
    if let Some((path, _)) = raw.split_once(" already exists") {
        return Some(Lf!(
            "“{name}” already exists in this folder, and it is another file",
            "«{name}» уже есть в\u{a0}этой папке, и\u{a0}это другой файл",
            name = file(path),
        ));
    }
    if let Some((path, _)) = raw.split_once(" is gone from the disk") {
        return Some(Lf!(
            "“{name}” is gone from the disk. Check the files again",
            "«{name}» пропал с\u{a0}диска. Проверьте файлы заново",
            name = file(path),
        ));
    }
    if let Some((path, why)) = raw.strip_prefix('"').and_then(|r| r.split_once("\" cannot be renamed: ")) {
        return because(path, why);
    }
    if let Some(path) = raw.strip_prefix("The torrent already has a file named ") {
        return Some(Lf!("The torrent already has “{name}”", "В\u{a0}торренте уже есть «{name}»", name = file(path)));
    }
    for begins in ["Could not open ", "Could not create "] {
        if let Some((path, why)) = raw.strip_prefix(begins).and_then(|r| r.rsplit_once(": ")) {
            return because(path, why);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, own_lang, set_lang};

    /// The sentences of `bolttorrent_core::engine::rename` and `names`, with paths as long as they come.
    #[test]
    fn the_file_and_the_reason_come_first() {
        let _g = own_lang();
        let folder = r"C:\Users\Marina\Downloads\Keeper of the North Spit\Season 1";
        let long = format!("episode 3 - {}.mkv", "a road to nowhere ".repeat(12).trim());
        let held = "The process cannot access the file because it is being used by another process. (os error 32)";
        let there = [
            (
                format!(r"Could not rename {folder}\{long} to {folder}\Keeper - S01E03.mkv: {held}"),
                "“episode 3 - a road to nowhere…to nowhere.mkv”: ",
                "«episode 3 - a road to nowhere…to nowhere.mkv»: файл занят другой программой",
            ),
            (
                format!(r"{folder}\Keeper - S01E03.mkv already exists. Choose a different name"),
                "“Keeper - S01E03.mkv” already exists in this folder, and it is another file",
                "«Keeper - S01E03.mkv» уже есть в\u{a0}этой папке, и\u{a0}это другой файл",
            ),
            (
                format!(r"{folder}\a.mkv is gone from the disk. Check the files again to download it once more"),
                "“a.mkv” is gone from the disk. Check the files again",
                "«a.mkv» пропал с\u{a0}диска. Проверьте файлы заново",
            ),
            (
                r#""Season 1\a.mkv" cannot be renamed: A name cannot end with a dot or a space"#.to_owned(),
                "“a.mkv”: a name cannot end with a dot or a space",
                "«a.mkv»: имя не может кончаться точкой или пробелом",
            ),
            (
                r#""Season 1\a.mkv" cannot be renamed: The name is too long"#.to_owned(),
                "“a.mkv”: the name is too long",
                "«a.mkv»: слишком длинное имя",
            ),
            (
                r#"The torrent already has a file named "Season 1\b.mkv""#.to_owned(),
                "The torrent already has “b.mkv”",
                "В\u{a0}торренте уже есть «b.mkv»",
            ),
            (
                format!("Could not open {folder}. Is its drive connected?: The device is not ready. (os error 21)"),
                "The drive with the files does not answer. Is it connected?",
                "Диск с\u{a0}файлами не отвечает. Он подключён?",
            ),
        ];
        for (raw, en, ru) in &there {
            set_lang(Lang::En);
            assert!(short(raw).starts_with(en), "{}", short(raw));
            set_lang(Lang::Ru);
            // The numbers of the system's own reasons are those of Windows, and only their words are known by them.
            if !cfg!(windows) && raw.contains("(os error 32)") {
                continue;
            }
            assert_eq!(short(raw), *ru);
            assert!(short(raw).chars().count() < 110, "{}", short(raw));
        }
        // What it does not know is told whole.
        set_lang(Lang::En);
        assert_eq!(short("Its files are being moved"), "Its files are being moved");
    }
}
