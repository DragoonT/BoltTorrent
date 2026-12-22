//! What a walk through the window as somebody who only wants a film stumbled over (2026-12-22,
//! `docs/internal/polish-2026-12-22/review-person.md`).

use super::{polish_settings::Finder, *};
use crate::i18n::Lang;

/// A window with what most people have.
fn plain(cx: &mut TestAppContext, look: Look) -> Win {
    open_with(cx, look, Scenario::Plain, Prefs::default(), StartOptions::default())
}

/// People say more than a row does, and the row must be first all the same.
const SAID_FULLY: &[(&str, &str)] = &[
    ("ночью медленнее", "set-sch-on"),
    ("крупнее буквы", "set-text-row"),
    ("куда качать фильмы", "set-dl-dir"),
    #[cfg(not(target_os = "macos"))]
    ("звук когда скачалось", "set-al-sound"),
    ("не раздавать после скачивания", "set-ratio-row"),
    ("скорость ночью", "set-sch-on"),
    ("чтобы ночью качало медленнее", "set-sch-on"),
    ("телефон управлять", "set-web-on"),
    ("не спать пока качается", "set-keep-awake"),
    ("тёмная тема вечером", "set-look-mode-row"),
    ("slower at night please", "set-sch-on"),
    ("bigger letters", "set-text-row"),
    ("where to save movies", "set-dl-dir"),
    ("don't seed after the download", "set-ratio-row"),
];

#[gpui_kit::test]
fn a_word_too_many_does_not_empty_the_search(cx: &mut TestAppContext) {
    let _lang = crate::i18n::TEST_LOCK.lock();
    let mut bad = Vec::new();
    for lang in [Lang::Ru, Lang::En] {
        crate::i18n::set_lang(lang);
        let mut w = plain(cx, Look::Tablo);
        let finder = Finder::new(&mut w);
        for (q, want) in SAID_FULLY {
            let got = Finder::ask(&finder, &mut w, q);
            let first: Vec<_> = got.iter().take(6).map(|(_, id)| id.as_str()).collect();
            if first.first() != Some(want) || got.len() > 12 {
                bad.push(format!("{lang:?} «{q}»: {want} is wanted first, got {first:?} of {}", got.len()));
            }
        }
        assert!(Finder::ask(&finder, &mut w, "синий трактор").is_empty(), "{lang:?}: nothing is made up");
    }
    crate::i18n::set_lang(Lang::En);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
