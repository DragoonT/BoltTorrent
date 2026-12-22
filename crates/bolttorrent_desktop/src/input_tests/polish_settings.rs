//! The polish of Settings (2026-12-22): a refused number is told, the search answers wishes, rows
//! that moved are still led to, a state says what to do and its button does it.

use gpui_kit::{AvailableSpace, IntoElement, ParentElement as _, Render, Window, div};

use super::*;
use crate::{
    i18n::Lang,
    model::SettingsSection,
    views::settings::{self, SettingsView},
};

/// Asks Settings for its rows while it is drawn, as the palette does.
struct Finder {
    of: Entity<SettingsView>,
    q: String,
    rows: Vec<(SettingsSection, String)>,
}

impl Render for Finder {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let q = self.q.clone();
        let rows = self.of.update(cx, |v, cx| v.find_rows(&q, window, cx));
        self.rows = rows.into_iter().map(|f| (f.section, f.id.to_string())).collect();
        div()
    }
}

impl Finder {
    fn new(w: &mut Win) -> Entity<Finder> {
        let model = w.model.clone();
        let finder = w.cx.update(|_, cx| {
            let of = cx.new(|cx| SettingsView::new(model, cx));
            of.update(cx, |v, cx| v.ready_for_palette(cx));
            cx.new(|_| Finder { of, q: String::new(), rows: Vec::new() })
        });
        // What some pages show comes from the engine a moment later.
        for _ in 0..200 {
            if Finder::ask(&finder, w, "smtp").iter().any(|(_, id)| id == "set-al-mail" || id == "set-al-server")
                && !Finder::ask(&finder, w, "webui").is_empty()
                && !Finder::ask(&finder, w, "qbittorrent").is_empty()
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        finder
    }

    fn ask(this: &Entity<Finder>, w: &mut Win, q: &str) -> Vec<(SettingsSection, String)> {
        w.cx.update(|_, cx| this.update(cx, |f, _| f.q = q.to_owned()));
        let of = this.clone();
        w.cx.draw(Point::default(), AvailableSpace::min_size(), |_, _| div().child(of));
        w.settle();
        w.cx.update(|_, cx| this.read(cx).rows.clone())
    }
}

/// A refused number left with Tab, or by a press elsewhere, says why under its row, and the box
/// keeps what was typed. (A window that is not the active one, as in the films taken off screen,
/// hears of no box losing the focus.)
#[gpui_kit::test]
fn a_refused_number_left_with_tab_says_why(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.cx.update(|window, _| window.activate_window());
    w.section(SettingsSection::Speed);
    // Its first box, whatever the search box and the boxes under Settings are called.
    let limits = |(_, p): &(TextBox, String)| p == "no limit" || p == "без предела";
    let boxes: Vec<TextBox> = w.boxes_on_screen().into_iter().filter(limits).map(|(b, _)| b).collect();
    let speed = boxes[0].clone();
    w.click(&speed);
    w.keys("ctrl-a");
    w.type_text("5");
    assert!(!w.drawn("set-num-Up-error"), "not judged while it is typed");
    w.keys("tab");
    w.frames(2);
    assert!(!speed.focused(&mut w.cx), "Tab left the box");
    assert!(w.drawn("set-num-Up-error"), "the reason stands under the row");
    assert_eq!(speed.value(&mut w.cx), "5");

    w.click(&speed);
    w.keys("ctrl-a");
    w.type_text("50");
    assert!(!w.drawn("set-num-Up-error"), "the reason goes once the number is right");
    w.keys("ctrl-a");
    w.type_text("7");
    w.click(&boxes[1]);
    assert!(w.drawn("set-num-Up-error"));
}

/// What people type, and the row that must stand first. The same in both languages of the window:
/// a Russian window is asked in English too, and the other way round.
const WISHES: &[(&str, &str)] = &[
    // The walk of 2026-12-22: these found nothing, or the wrong thing first.
    ("не раздавать", "set-ratio-row"),
    ("ночью", "set-sch-on"),
    ("крупнее", "set-text-row"),
    ("автозапуск", "set-autostart"),
    ("порт", "set-in-port-row"),
    ("темная", "set-look-mode-row"),
    ("gjhn", "set-in-port-row"),
    ("звук", "set-al-show"),
    ("телефон", "set-web-on"),
    ("рейтинг 1.5", "set-ratio-row"),
    ("не спать", "set-keep-awake"),
    ("txt", "set-dl-masks"),
    ("qbittorrent", "set-qb-import"),
    ("остановить раздачу", "set-ratio-row"),
    // More of the same kind.
    ("порт закрыт", "set-in-upnp"),
    ("сменить папку", "set-dl-dir"),
    ("куда сохранять", "set-dl-dir"),
    ("язык", "set-lang-row"),
    ("тёмная тема", "set-look-mode-row"),
    ("впн", "set-in-adapter"),
    ("обновить", "set-update-mode"),
    ("файл лога", "set-log-file"),
    ("категория", "set-cat-new"),
    ("корзина", "set-dl-remove-row"),
    ("выключить уведомления", "set-al-show"),
    ("увдомления", "set-al-show"),
    ("шрфт", "set-font-row-text"),
    ("Ntvyfz ntvf", "set-look-mode-row"),
    ("как не засыпать", "set-keep-awake"),
    ("ограничить скорость", "set-num-Down"),
    ("*.txt", "set-dl-masks"),
    ("don't seed", "set-ratio-row"),
    ("stop seeding", "set-ratio-row"),
    ("at night", "set-sch-on"),
    ("bigger text", "set-text-row"),
    ("start with windows", "set-autostart"),
    ("dark mode", "set-look-mode-row"),
    ("port closed", "set-in-upnp"),
    ("phone", "set-web-on"),
    ("vpn", "set-in-adapter"),
    ("зщке", "set-in-port-row"),
    ("langage", "set-lang-row"),
    ("where to save", "set-dl-dir"),
    ("ghjrcb", "set-proxy"),
    ("сбросить всё", "set-reset-row"),
    ("reset everything", "set-reset-row"),
];

#[gpui_kit::test]
fn the_search_answers_what_people_type(cx: &mut TestAppContext) {
    let _lang = crate::i18n::TEST_LOCK.lock();
    let mut bad = Vec::new();
    for lang in [Lang::Ru, Lang::En] {
        crate::i18n::set_lang(lang);
        let mut w = open_with(cx, Look::Tablo, Scenario::Plain, Prefs::default(), StartOptions::default());
        let finder = Finder::new(&mut w);
        for (q, want) in WISHES {
            let got = Finder::ask(&finder, &mut w, q);
            if got.first().is_none_or(|(_, id)| id != want) {
                let first: Vec<_> = got.iter().take(4).map(|(_, id)| id.as_str()).collect();
                bad.push(format!("{lang:?} «{q}»: {want} is wanted first, got {first:?} of {}", got.len()));
            }
        }
        for q in ["ъъъъ", "zzzz", "   ", "", "«»"] {
            assert!(Finder::ask(&finder, &mut w, q).is_empty(), "{lang:?} «{q}» is nothing");
        }
    }
    crate::i18n::set_lang(Lang::En);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Each line of `sayings` is about a row that a page draws: a row that was renamed or left would
/// be asked for in vain.
#[gpui_kit::test]
fn every_saying_has_its_row(cx: &mut TestAppContext) {
    let mut w = open_with(cx, Look::Tablo, Scenario::Plain, Prefs::default(), StartOptions::default());
    let finder = Finder::new(&mut w);
    let lost: Vec<_> = settings::said_rows()
        .filter(|(id, wish)| !Finder::ask(&finder, &mut w, wish).iter().any(|(_, x)| x == id))
        .collect();
    assert!(lost.is_empty(), "no page draws these, or they do not answer their own first wish: {lost:?}");
}

/// The palette's pages: by their name and by what they are about, in either layout.
#[test]
fn pages_are_found_by_what_they_are_about() {
    use settings::find_pages;
    let _lang = crate::i18n::TEST_LOCK.lock();
    crate::i18n::set_lang(Lang::Ru);
    assert_eq!(find_pages("скорость").first(), Some(&SettingsSection::Speed));
    assert_eq!(find_pages("crjhjcnm").first(), Some(&SettingsSection::Speed));
    assert_eq!(find_pages("оформлние").first(), Some(&SettingsSection::Appearance));
    assert!(find_pages("").is_empty() && find_pages("ъъъъ").is_empty());
    crate::i18n::set_lang(Lang::En);
    assert_eq!(find_pages("downloads").first(), Some(&SettingsSection::Downloads));
}

/// Rows that stand on another page than before are still led to by a link made for the old one,
/// and a link to the end of a page that loads late ends there.
#[gpui_kit::test]
fn a_link_leads_to_its_row_wherever_it_stands_now(cx: &mut TestAppContext) {
    use SettingsSection::*;
    let mut w = open_with(cx, Look::Tablo, Scenario::Plain, Prefs::default(), StartOptions::default());
    for (asked, id, now) in [
        (Connections, "set-num-PeersGlobal", Network),
        (Connections, "set-peer-countries", Network),
        (Downloads, "set-qb-import", General),
        (General, "set-motw", Downloads),
        (Downloads, "set-dl-merge", Downloads),
        (Access, "set-api", Access),
        (Network, "set-i2p-on", Network),
    ] {
        w.update_model(|m, cx| m.open_settings_at(asked, id, cx));
        w.tick_until(&format!("{id} is in sight"), |w| {
            w.frames(1);
            let vp = w.cx.update(|window, _| window.viewport_size());
            w.cx.debug_bounds(id).is_some_and(|b| b.top() > px(60.) && b.top() < vp.height - px(20.))
        });
        assert_eq!(w.read(|m| m.settings_section), now, "{id}");
        w.update_model(|m, cx| m.open_settings(false, None, cx));
        w.frames(2);
    }
}
