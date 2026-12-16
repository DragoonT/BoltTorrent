//! The add dialog's queue and "Add links".

use super::*;
use crate::{
    api::Source,
    model::{SettingsSection, ToastTone},
};

fn magnet(n: u8) -> Source {
    Source::Magnet(format!("magnet:?xt=urn:btih:{n:040x}&dn=Torrent+{n}"))
}

impl Win {
    fn texts(&mut self) -> Vec<String> {
        self.read(|m| m.toasts.iter().map(|t| t.text.clone()).collect())
    }

    fn links_box(&mut self) -> String {
        let area = self.find(&[LINKS_PLACEHOLDER]);
        area.value(&mut self.cx)
    }
}

/// The same file opened twice comes into the add dialog once: the second, equal to the first,
/// used to leave the dialog stuck with "Starting…". Several say which one this is, and all can
/// be cancelled at once.
#[gpui_kit::test]
fn a_queue_of_torrents_counts_skips_twins_and_is_cancelled_at_once(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let batch = vec![magnet(1), magnet(1), magnet(2), magnet(3)];
    w.update_model(|m, cx| m.take_sources(Kind::Intake, batch, cx));
    let gate = |w: &mut Win| w.read(|m| m.gate.clone().and_then(|g| g.source));
    assert_eq!(gate(&mut w), Some(magnet(1)));
    assert_eq!(w.read(|m| (m.gate_at, m.inbox.len())), (1, 2));
    w.update_model(|m, cx| m.receive_as(Kind::Intake, vec![magnet(1), magnet(3)], cx));
    assert_eq!(w.read(|m| m.inbox.len()), 2, "both are here already");
    // «Отмена» goes to the next one.
    assert!(w.drawn("g-cancel-all"));
    w.click_at("g-cancel");
    assert_eq!(gate(&mut w), Some(magnet(2)));
    assert_eq!(w.read(|m| (m.gate_at, m.inbox.len())), (2, 1), "2 of 3");
    w.click_at("g-cancel-all");
    assert_eq!(w.read(|m| (m.gate.is_none(), m.inbox.len())), (true, 0));
    // Alone, it has nobody to wait for it.
    w.update_model(|m, cx| m.receive_as(Kind::Intake, vec![magnet(1)], cx));
    assert!(w.drawn("g-cancel") && !w.drawn("g-cancel-all"));
    assert_eq!(w.read(|m| m.gate_at), 1);
}

/// "Add links" closed while it adds and opened again for other links: the old run neither
/// closes the new dialog nor writes over its box, and what it did not add can be had back.
#[gpui_kit::test]
fn add_links_closed_in_the_middle_leaves_the_next_one_alone(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let text = |a: u8, b: u8| {
        let key = |n| magnet(n).key().to_owned();
        format!("{}\n{}", key(a), key(b))
    };
    w.update_model(|m, cx| m.open_links(Some(text(1, 2)), cx));
    assert_eq!(w.links_box(), text(1, 2));
    w.click_at("ln-go");
    w.update_model(|m, cx| m.open_links(None, cx));
    w.frames(1);
    w.update_model(|m, cx| m.open_links(Some(text(3, 4)), cx));
    w.frames(1);
    let en = crate::i18n::lang() == crate::i18n::Lang::En;
    let said = if en { "Not added" } else { "Не добавлено" };
    w.tick_until("the first run ends", |w| w.texts().iter().any(|t| t.starts_with(said)));
    assert!(w.read(|m| m.links.is_some()), "the dialog open now stays open");
    assert_eq!(w.links_box(), text(3, 4));
    // The toast brings the link left back.
    w.update_model(|m, cx| m.open_links(None, cx));
    let run = w.read(|m| m.toasts.iter().find_map(|t| t.action.clone())).expect("a button");
    w.update_model(|m, cx| (run.run)(m, cx));
    assert!(text(1, 2).ends_with(&w.links_box()));
}

/// The window's own settings could not be written: said once, and again only after a good save.
#[gpui_kit::test]
fn an_unsaved_look_is_told_once(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let errors = |w: &mut Win| {
        w.read(|m| m.toasts.iter().filter(|t| t.tone == ToastTone::Error).count())
    };
    let save = |w: &mut Win, ok: bool| {
        let r = if ok { Ok(()) } else { Err(anyhow::anyhow!("The disk is full")) };
        w.update_model(|m, cx| m.prefs_saved(r, cx));
    };
    save(&mut w, false);
    save(&mut w, false);
    assert_eq!(errors(&mut w), 1);
    save(&mut w, true);
    save(&mut w, false);
    assert_eq!(errors(&mut w), 2);
}

/// The pencil of a category: its name becomes a box, Enter renames, Esc keeps the old name and
/// leaves Settings open, a name that is taken says so.
#[gpui_kit::test]
fn a_category_is_renamed_in_its_row(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    w.update_model(|m, cx| m.open_settings(true, Some(SettingsSection::Downloads), cx));
    let names = |w: &mut Win| -> Vec<String> {
        w.read(|m| {
            let s = m.engine_now().expect("settings");
            s.categories.into_iter().map(|c| c.name).collect()
        })
    };
    let before = names(&mut w);
    w.scroll_to("set-cat-ren-0");
    w.click_at("set-cat-ren-0");
    w.type_text("Nope");
    w.keys("escape");
    assert!(w.settings_open(), "Esc is for the box");
    assert_eq!(names(&mut w), before);
    w.click_at("set-cat-ren-0");
    w.type_text(&before[1]);
    w.keys("enter");
    assert_eq!(names(&mut w), before, "taken");
    w.keys("ctrl-a");
    w.type_text("Cinema");
    w.keys("enter");
    assert_eq!(names(&mut w)[0], "Cinema");
    w.undo_until("the old name is back", |w| names(w) == before);
}
