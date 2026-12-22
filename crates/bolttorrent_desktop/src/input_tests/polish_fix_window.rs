//! What the review of the polished window found (2026-12-22): which dialog is over which, Classic's
//! list under the hand and in the queue, thousands picked.

use gpui_kit::{Context, TestAppContext};

use super::{Win, click_first_row, open_with, selected};
use crate::{
    api::demo::Scenario,
    model::{AppModel, StartOptions},
    prefs::{Look, Prefs},
};

const MAGNET: &str = "magnet:?xt=urn:btih:5a8062c076fa85e8056451c0d9aa04349ae27909&dn=Some+Film";

fn plain(cx: &mut TestAppContext, look: Look) -> Win {
    let mut w = open_with(cx, look, Scenario::Plain, Prefs::default(), StartOptions::default());
    w.frames(2);
    w
}

type Open = fn(&mut AppModel, &mut Context<AppModel>);

fn first(m: &AppModel) -> Vec<String> {
    vec![m.snap.as_ref().unwrap().torrents[0].info_hash.clone()]
}

/// Every dialog a torrent can come in over, opened in Explorer or dropped.
const DIALOGS: [(&str, Open); 19] = [
    ("free up space", |m, cx| m.open_space(None, cx)),
    ("the month's picture", |m, cx| {
        m.open_month_picture(chrono::NaiveDate::from_ymd_opt(2026, 11, 1), cx)
    }),
    ("awards", |m, cx| m.open_achievements(true, None, cx)),
    ("palette", |m, cx| m.open_palette(true, cx)),
    ("the card of shortcuts", |m, cx| m.open_keys(true, cx)),
    ("search", |m, cx| m.open_search(true, cx)),
    ("rss", |m, cx| m.open_rss(true, cx)),
    ("settings", |m, cx| m.open_settings(true, None, cx)),
    ("log", |m, cx| m.open_logs(true, cx)),
    ("create", |m, cx| m.open_create(true, cx)),
    ("session statistics", |m, cx| m.open_session_stats(true, cx)),
    ("plugins", |m, cx| m.open_plugins(true, cx)),
    ("edit", |m, cx| m.ask_edit(Some(first(m)), cx)),
    ("remove", |m, cx| m.ask_remove(Some(first(m)), cx)),
    ("add peers", |m, cx| m.ask_add_peers(first(m).pop(), cx)),
    ("replace trackers", |m, cx| m.ask_replace_trackers(Some(first(m)), cx)),
    ("settings file", |m, cx| m.open_settings_file(Some(crate::model::SettingsFile::Export), cx)),
    ("what to fix", |m, cx| m.open_fixes(true, cx)),
    ("remote", |m, cx| m.open_remote(true, cx)),
];

/// A torrent that comes in over any dialog is asked about in sight: nothing lies over the add
/// dialog, the keys are its own, and Esc closes it alone.
#[gpui_kit::test]
fn an_incoming_torrent_is_asked_about_in_sight(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        for (name, open) in DIALOGS {
            let what = format!("{look:?}, {name}");
            let mut w = plain(cx, look);
            click_first_row(&mut w, look);
            w.update_model(open);
            w.frames(3);
            assert!(!w.drawn("g-start"), "{what}");
            w.update_model(|m, cx| m.take_incoming(&[MAGNET.to_owned()], cx));
            w.frames(3);
            assert!(w.drawn("g-start"), "{what}");
            assert!(w.read(|m| m.gate.is_some() && !m.gate_covered() && !m.keys_open), "{what}");
            w.keys("escape");
            w.frames(3);
            assert!(w.read(|m| m.gate.is_none()), "{what}: Esc is the add dialog's");
            // Whatever is under it goes by Esc too, and the arrows are the list's again.
            for _ in 0..3 {
                if w.read(|m| m.modal_open() || m.fixes_open) {
                    w.keys("escape");
                    w.frames(2);
                }
            }
            assert!(!w.read(|m| m.modal_open()), "{what}");
            let was = selected(&mut w);
            w.keys("down");
            assert_ne!(selected(&mut w), was, "{what}: the arrows move the list");
        }
    }
}

/// A question keeps the keys when a torrent comes in under it, and hands them over once answered.
#[gpui_kit::test]
fn a_question_is_answered_before_an_incoming_torrent(cx: &mut TestAppContext) {
    let mut w = plain(cx, Look::Tablo);
    let n = w.read(|m| m.snap.as_ref().unwrap().torrents.len());
    w.update_model(|m, cx| {
        let run: crate::model::ToastRun =
            std::rc::Rc::new(|m: &mut AppModel, cx: &mut Context<AppModel>| m.set_search("answered".into(), cx));
        crate::views::session_ctl::ask(m, crate::views::session_ctl::exit_question(3, run), cx)
    });
    w.frames(3);
    w.update_model(|m, cx| m.take_incoming(&[MAGNET.to_owned()], cx));
    w.frames(3);
    w.keys("enter");
    w.frames(3);
    assert!(w.read(|m| m.win.confirm.is_none() && m.search == "answered" && m.gate.is_some()));
    assert_eq!(w.read(|m| m.snap.as_ref().unwrap().torrents.len()), n);
    w.keys("escape");
    assert!(w.read(|m| m.gate.is_none()), "then the keys are the add dialog's");
}
