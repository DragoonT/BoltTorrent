//! What a walk through the window as somebody who only wants a film stumbled over (2026-12-22,
//! `docs/internal/polish-2026-12-22/review-person.md`).

use super::{polish_settings::Finder, *};
use crate::{
    api::StateName,
    i18n::Lang,
};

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

/// Every download as its state is now, by name.
fn states(w: &mut Win) -> Vec<(String, StateName)> {
    w.read(|m| {
        let all = &m.snap.as_ref().unwrap().torrents;
        all.iter().map(|t| (t.info_hash.clone(), t.state)).collect()
    })
}

/// «Возобновить все» undoes «Приостановить все»: a download paused by itself before that stays
/// paused, a note tells of it and can start it too. With nothing paused so, all are meant.
#[gpui_kit::test]
fn resume_all_leaves_what_was_paused_by_hand(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        let mut w = plain(cx, look);
        let by_hand = |w: &mut Win| {
            w.read(|m| {
                let all = &m.snap.as_ref().unwrap().torrents;
                all.iter().filter(|t| t.state == StateName::Paused).count()
            })
        };
        // The one paused on purpose.
        let mine = states(&mut w).into_iter().find(|(_, s)| *s == StateName::Downloading).unwrap().0;
        let others = by_hand(&mut w);
        let call = w.read(|m| m.backend().set_paused(vec![mine.clone()], true));
        w.update_model(|m, cx| m.act("", call, cx).detach());
        w.wait(|m| m.torrent(&mine).unwrap().state == StateName::Paused);
        w.keys("ctrl-alt-p");
        w.tick_until("all stand", |w| {
            states(w).iter().all(|(_, s)| !matches!(s, StateName::Downloading | StateName::Seeding))
        });
        w.keys("ctrl-alt-r");
        w.tick_until("the others go on", |w| by_hand(w) == others + 1);
        assert_eq!(w.read(|m| m.torrent(&mine).unwrap().state), StateName::Paused, "{look:?}");
        let note = w.read(|m| m.toasts.iter().find(|t| t.action.is_some()).map(|t| t.text.clone()));
        assert!(note.is_some_and(|t| t.ends_with(&format!(": {}", others + 1))), "{look:?}");
        // Pressed again there is nothing of «Приостановить все» left: those that wait are meant.
        w.keys("ctrl-alt-r");
        w.tick_until("all go on", |w| by_hand(w) == 0);
    }
}
