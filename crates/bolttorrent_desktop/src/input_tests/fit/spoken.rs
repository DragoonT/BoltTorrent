//! Every text of the window can be translated: it comes through `L`, `Lf!`, `plural` or the like. The
//! window is laid out in a made-up language that says each text it is asked for in ‹marks›
//! (`bolttorrent_lang::marked`), and what stands on screen without them never asked.

use super::*;
use crate::input_tests::fit::sources::Dictionary;

/// Names made of the same letters as the window's own words: a folder and an RSS folder of the demo, a
/// country's code, a site cut short.
const NAMES: &[&str] = &["Downloads", "Series", "GB", "Internet Archive — 19…"];

/// A name, a path, a key (a Mac's has its signs before it), or a page that is not translated: what a
/// version brought is in English and Russian.
fn a_name(text: &str, scene: &Scene) -> bool {
    let version = |v: &str| v.trim().chars().all(|c| c.is_ascii_digit() || c == '.');
    NAMES.contains(&text)
        || text.strip_prefix("BoltTorrent").is_some_and(version)
        || text.trim_start_matches(['⌘', '⇧', '⌥', '⌃']).chars().count() == 1
        || text.contains(":\\")
        || text.ends_with(':') && text.len() == 2
        || matches!(scene.open(), "news" | "whatsnew")
}

/// `text` without what stands in the marks. A sentence that is shown in parts has lost one of them.
fn past_the_marks(text: &str) -> String {
    let mut out = String::new();
    let mut deep = 0;
    for c in text.chars() {
        match c {
            '‹' => deep += 1,
            '›' if deep == 0 => out.clear(),
            '›' => deep -= 1,
            c if deep == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn every_text_asks_the_languages() {
    let scenes = scenes::asked();
    let jobs = shared(&scenes, 12, &[bolttorrent_lang::marked()]);
    let english = Dictionary::of(Lang::En);
    let past = Mutex::new(BTreeMap::<String, String>::new());
    let marked = AtomicUsize::new(0);
    on_all_cores(&jobs, |(lang, some), letters| {
        let mut g = Glass::new(&scenes[some[0]], *lang, letters.clone());
        for &n in some {
            g.show(&scenes[n]);
            g.resize(Pane::of(&scenes[n]).sizes()[0]);
            for t in &g.frame().texts {
                let rest = past_the_marks(&t.text);
                marked.fetch_add(usize::from(rest.len() < t.text.len()), Ordering::Relaxed);
                let rest = rest.trim();
                // What is not made of the window's words is a name, a path or what somebody typed.
                if rest.chars().any(char::is_alphabetic) && !a_name(rest, &scenes[n]) && english.makes(rest) {
                    let place = || format!("{} | «{}»", scenes[n].0, t.text);
                    past.lock().unwrap().entry(rest.to_owned()).or_insert_with(place);
                }
            }
        }
    });
    let past = past.into_inner().unwrap();
    assert!(marked.into_inner() > 1000 || scenes::ask().is_some(), "the texts are marked");
    let told: Vec<String> = past.iter().map(|(text, place)| format!("«{text}»: {place}")).collect();
    assert!(
        told.is_empty(),
        "{} texts are the same in every language; give them to `L` or `Lf!`, or to `NAMES` if they are names\n{}",
        told.len(),
        told.join("\n"),
    );
}
