//! What Classic gained in round 23: rows in groups, categories and tags made and filled in the
//! sidebar, the search's conditions, the buttons over a row, the summary of several rows.

use gpui_kit::point;

use super::*;
use crate::{
    api::StateName,
    layout::{ClassicLayout, General, GroupBy, PaneDock, RowOpen},
    model::PaneTab,
};

fn place(w: &mut Win, selector: &str) -> gpui_kit::Bounds<Pixels> {
    let s: &'static str = selector.to_owned().leak();
    w.cx.debug_bounds(s).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn at(w: &mut Win, selector: &str) -> Point<Pixels> {
    place(w, selector).center()
}

fn row(hash: &str) -> String {
    format!("torrent-row-{hash}")
}

fn state(w: &mut Win, hash: &str) -> StateName {
    let h = hash.to_owned();
    w.read(move |m| m.torrent(&h).unwrap().state)
}

#[gpui_kit::test]
fn a_group_folds_under_its_heading_and_the_keys_skip_it(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    w.update_model(|m, cx| m.edit_layout(|l| l.classic.group = GroupBy::Category, cx));
    w.frames(2);
    let linux: Vec<String> = w.read(|m| {
        let of = |t: &&crate::api::Torrent| t.category.as_deref() == Some("Linux");
        m.list_torrents().into_iter().filter(of).map(|t| t.info_hash.clone()).collect()
    });
    assert!(!linux.is_empty());
    assert!(w.drawn(row(&linux[0]).leak()));
    w.click_at("cl-group-Linux");
    w.frames(2);
    for h in &linux {
        assert!(!w.drawn(row(h).leak()), "a folded group shows no rows");
    }
    // Every row the keys can pick is one that shows.
    w.keys("ctrl-a");
    let picked = w.read(|m| m.list.picked.clone());
    assert!(!picked.is_empty() && linux.iter().all(|h| !picked.contains(h)));
    w.click_at("cl-group-Linux");
    w.frames(2);
    assert!(w.drawn(row(&linux[0]).leak()), "a second click unfolds it");
    // A torrent shown from elsewhere opens its group.
    w.click_at("cl-group-Linux");
    let h = linux[0].clone();
    w.update_model(|m, cx| m.show_in_list(h, cx));
    w.frames(3);
    assert!(w.drawn(row(&linux[0]).leak()));
}

#[gpui_kit::test]
fn a_category_is_made_renamed_and_filled_in_the_sidebar(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    click_first_row(&mut w, Look::Classic);
    w.click_at("cl-side-add-cat");
    w.frames(3);
    assert!(w.drawn("cl-naming"));
    assert!(w.box_in_focus().is_some(), "the name can be typed at once");
    w.type_text("Books");
    w.keys("enter");
    let has = |m: &AppModel, n: &str| {
        m.engine_now()
            .is_some_and(|s| s.categories.iter().any(|c| c.name == n))
    };
    w.wait(move |m| has(m, "Books"));
    assert!(!w.drawn("cl-naming"));
    // Esc leaves everything as it was.
    w.click_at("cl-side-add-cat");
    w.frames(3);
    w.type_text("Nothing");
    w.keys("escape");
    w.frames(1);
    assert!(!w.drawn("cl-naming"));
    assert!(!w.read(move |m| has(m, "Nothing")));

    // A row dropped on the new category is filed there.
    let hash = w.download("Kdenlive");
    let n = w.read(|m| {
        let s = m.engine_now().unwrap();
        s.categories.iter().position(|c| c.name == "Books").unwrap()
    });
    w.frames(2);
    let (from, to) = (at(&mut w, &row(&hash)), at(&mut w, &format!("cl-side-cat-{n}")));
    let none = Modifiers::none();
    w.cx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, none);
    for k in 1..=4 {
        let f = k as f32 / 4.;
        let p = point(from.x + (to.x - from.x) * f, from.y + (to.y - from.y) * f);
        w.cx.simulate_mouse_move(p, Some(gpui_kit::MouseButton::Left), none);
        w.frames(1);
    }
    w.cx.simulate_mouse_up(to, gpui_kit::MouseButton::Left, none);
    let h = hash.clone();
    w.wait(move |m| m.torrent(&h).unwrap().category.as_deref() == Some("Books"));
}

#[gpui_kit::test]
fn the_search_box_offers_its_conditions(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    w.click_at("cl-find-help");
    w.frames(3);
    assert!(w.drawn("row-menu"), "the list of conditions opens");
    w.keys("down enter");
    w.frames(4);
    let q = w.read(|m| m.list.search.clone());
    assert!(q.contains(':') && q.ends_with(' '), "{q:?}");
    // More can be typed right after it.
    w.type_text("arch");
    assert_eq!(w.read(|m| m.list.search.clone()), format!("{q}arch"));
}

#[gpui_kit::test]
fn several_rows_are_summed_up_and_paused_together(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    click_first_row(&mut w, Look::Classic);
    w.update_model(|m, cx| m.set_pane_tab(PaneTab::General, cx));
    assert!(!w.drawn("cl-many"));
    w.keys("ctrl-a");
    w.frames(2);
    assert!(w.drawn("cl-many"));
    w.click_at("cl-many-pause");
    let starts = crate::views::list::sort::starts;
    w.wait(move |m| m.list_torrents().iter().all(|t| starts(t)));
    w.keys("escape");
    w.frames(2);
    assert!(!w.drawn("cl-many"));
}

#[gpui_kit::test]
fn the_buttons_over_a_row_are_that_rows_alone(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    let hash = w.download("Kdenlive");
    click_first_row(&mut w, Look::Classic);
    let before = w.read(|m| m.list.selected.get(m.mode).clone());
    let p = at(&mut w, &row(&hash));
    w.cx.simulate_mouse_move(p, None, Modifiers::none());
    w.frames(2);
    assert!(w.drawn("row-tool-go"));
    w.click_at("row-tool-go");
    let h = hash.clone();
    w.wait(move |m| m.torrent(&h).unwrap().state == StateName::Paused);
    assert_eq!(w.read(|m| m.list.selected.get(m.mode).clone()), before, "the selection stays");
}

#[gpui_kit::test]
fn a_double_click_does_what_was_chosen_for_it(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    let hash = w.download("Kdenlive");
    w.update_model(|m, cx| m.edit_layout(|l| l.classic.open_active = RowOpen::Toggle, cx));
    w.frames(2);
    assert_ne!(state(&mut w, &hash), StateName::Paused);
    let p = at(&mut w, &row(&hash));
    for count in 1..=2 {
        let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::none());
        w.cx.simulate_event(gpui_kit::MouseDownEvent {
            button,
            position: p,
            modifiers,
            click_count: count,
            first_mouse: false,
        });
        w.cx.simulate_event(gpui_kit::MouseUpEvent {
            button,
            position: p,
            modifiers,
            click_count: count,
        });
    }
    let h = hash.clone();
    w.wait(move |m| m.torrent(&h).unwrap().state == StateName::Paused);
}

/// A download waiting to be loaded or for its check, and one whose check was paused, say so in
/// full in the Status column as it comes: in Russian, the longer words of the two.
#[gpui_kit::test]
fn the_waiting_words_read_whole_in_the_status_column(cx: &mut TestAppContext) {
    use crate::{api::Torrent, i18n::Lang};
    let _lang = crate::i18n::own_lang();
    crate::i18n::set_lang(Lang::Ru);
    let loads = |t: &Torrent| t.state == StateName::Loading;
    let waits = |t: &Torrent| t.check_waits();
    let reserves = |t: &Torrent| t.state == StateName::Reserving;
    for (scenario, like, word) in [
        (Scenario::Loading, loads as fn(&Torrent) -> bool, "Ещё не открыта"),
        (Scenario::Checks, waits, "Ждёт проверки"),
        (Scenario::Checks, crate::present::check_paused, "Пауза проверки"),
        (Scenario::Reserving, reserves, "Занимает место"),
    ] {
        let mut w = open_with(cx, Look::Classic, scenario, Prefs::default(), StartOptions::default());
        w.cx.simulate_resize(gpui_kit::size(px(1480.), px(1000.)));
        w.frames(2);
        let hash = w.read(|m| {
            let t = m.list_torrents().into_iter().find(|t| like(t));
            t.map(|t| t.info_hash.clone())
        });
        let sel: &'static str = format!("cl-state-{}", hash.expect(word)).leak();
        w.tick_until(&format!("«{word}» is drawn"), |w| w.drawn(sel));
        let drawn = w.cx.debug_bounds(sel).unwrap().size.width;
        let whole = w.cx.update(|window, _| {
            let size = crate::theme::fs(12.5);
            crate::views::tablo::text_width(window, word, size, gpui_kit::FontWeight::NORMAL)
        });
        // As wide as the whole word: neither cut nor another word.
        assert!((drawn - px(whole)).abs() <= px(1.), "«{word}» is cut: {drawn:?} of {whole}");
    }
    crate::i18n::set_lang(Lang::En);
}

/// Issue #12: a long start's words and bar in the status bar make the other parts step aside,
/// not the free space at its right edge, in both languages and from the narrowest window up;
/// the words themselves stay.
#[gpui_kit::test]
fn a_start_keeps_the_free_space_in_the_status_bar(cx: &mut TestAppContext) {
    use crate::i18n::Lang;
    let _lang = crate::i18n::own_lang();
    for lang in [Lang::Ru, Lang::En] {
        crate::i18n::set_lang(lang);
        let start = StartOptions::default();
        let mut w = open_with(cx, Look::Classic, Scenario::Loading, Prefs::default(), start);
        w.tick_until("the start is under way", |w| {
            w.read(|m| m.snap.as_ref().is_some_and(|s| s.startup.is_some()))
        });
        for width in [960., 1060., 1200., 1480.] {
            let at = format!("{lang:?}, {width} wide");
            w.cx.simulate_resize(gpui_kit::size(px(width), px(1000.)));
            w.frames(2);
            w.tick_until("the free space is drawn", |w| w.drawn("cl-sb-free"));
            let bar = w.cx.debug_bounds("cl-sb").unwrap();
            let free = w.cx.debug_bounds("cl-sb-free").unwrap();
            let conn = w.cx.debug_bounds("cl-sb-conn").unwrap();
            // Its words end at the bar's padding; the place that takes the click is 6 px wider.
            assert!(free.right() <= bar.right() - px(5.), "{at}: {free:?} in {bar:?}");
            assert!(conn.right() < free.left(), "{at}: {conn:?} before {free:?}");
            let st = w.read(|m| m.snap.as_ref().and_then(|s| s.startup.clone())).unwrap();
            let words = crate::present::startup_text(&st);
            let words = w.cx.update(|window, _| {
                let size = crate::theme::fs(11.5);
                crate::views::tablo::text_width(window, &words, size, gpui_kit::FontWeight::NORMAL)
            });
            assert!(conn.size.width > px(words), "{at}: the words are whole in {conn:?}");
        }
    }
    crate::i18n::set_lang(Lang::En);
}

/// The table with its rows has the same height in both ways to draw the window: the ground over the pane
/// is taken of the pane.
#[gpui_kit::test]
fn sheets_take_no_row_from_the_table(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    w.frames(2);
    let now = place(&mut w, "cl-table");
    w.update_model(|m, cx| m.edit_layout(|l| l.classic.sheets = false, cx));
    w.frames(2);
    let before = place(&mut w, "cl-table");
    assert!((now.size.height - before.size.height).abs() <= px(1.), "{now:?} {before:?}");
    // On sheets there is ground at the window's right edge, and at the left one without the sidebar.
    let vw = w.cx.update(|window, _| window.viewport_size().width);
    assert_eq!(before.right(), vw);
    w.update_model(|m, cx| m.edit_layout(|l| (l.classic.sheets, l.classic.side) = (true, false), cx));
    w.frames(2);
    let alone = place(&mut w, "cl-table");
    let gap = px(ClassicLayout::default().gap());
    assert_eq!((alone.left(), alone.right()), (gap, vw - gap));
    // Beside the table the pane keeps the same distance.
    w.update_model(|m, cx| m.edit_layout(|l| l.classic.pane = PaneDock::Right, cx));
    w.frames(2);
    let (table, strip) = (place(&mut w, "cl-table"), place(&mut w, "cl-strip"));
    assert_eq!(strip.left() - table.right(), gap);
    assert_eq!(strip.right(), vw - gap);
}

/// The two ways of «Общее»: their switch stands at the end of the tabs, and either says the torrent's figures.
#[gpui_kit::test]
fn the_general_tab_goes_back_to_its_old_order(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    w.update_model(|m, cx| {
        m.set_pane_tab(PaneTab::General, cx);
        m.select(None, cx);
    });
    w.frames(2);
    assert!(w.drawn("pane-all") && !w.drawn("pane-sum"), "nothing picked: all torrents together");
    click_first_row(&mut w, Look::Classic);
    w.frames(2);
    assert!(w.drawn("pane-sum") && !w.drawn("pane-all"));
    let every = ["pane-swarm-seeds", "pane-swarm-peers", "pane-conns", "pane-tracker", "pane-next", "pane-sent", "pane-ratio-now",
        "pane-added", "pane-folder", "pane-pieces-all", "pane-hash", "pane-category", "pane-tags"];
    for id in every {
        assert!(w.drawn(id), "the summary has {id}");
    }
    w.click_at("cl-general-figures");
    w.frames(2);
    assert_eq!(w.read(|m| m.prefs.layout.classic.general), General::Figures);
    assert!(!w.drawn("pane-sum"));
    for id in every.into_iter().chain(["pane-left", "pane-done", "pane-speed"]) {
        assert!(w.drawn(id), "the figures have {id}");
    }
    // The switch is this tab's alone.
    w.update_model(|m, cx| m.set_pane_tab(PaneTab::Peers, cx));
    w.frames(2);
    assert!(!w.drawn("cl-general-summary"));
    w.update_model(|m, cx| m.set_pane_tab(PaneTab::General, cx));
    w.frames(2);
    w.click_at("cl-general-summary");
    w.frames(2);
    assert!(w.drawn("pane-sum"));
}

/// The switch of «Общее» gives way to the names of the tabs, and stands where it has something to switch.
#[gpui_kit::test]
fn the_switch_of_the_general_tab_takes_no_name_from_the_tabs(cx: &mut TestAppContext) {
    let _lang = crate::i18n::own_lang();
    crate::i18n::set_lang(crate::i18n::Lang::Ru);
    let mut w = open(cx, Look::Classic);
    let shown = |w: &mut Win, width: f32| {
        w.cx.simulate_resize(gpui_kit::size(px(width), px(760.)));
        w.frames(4);
        w.drawn("cl-general-summary")
    };
    w.update_model(|m, cx| m.set_pane_tab(PaneTab::General, cx));
    click_first_row(&mut w, Look::Classic);
    assert!(shown(&mut w, 1400.) && !shown(&mut w, 1100.) && shown(&mut w, 1400.));
    let two: Vec<String> = w.read(|m| m.list_torrents().iter().take(2).map(|t| t.info_hash.clone()).collect());
    w.update_model(|m, cx| m.set_picked(two, cx));
    assert!(!shown(&mut w, 1400.), "several picked are shown one way");
    w.update_model(|m, cx| m.set_picked(Vec::new(), cx));
    assert!(shown(&mut w, 1400.));
    w.cx.dispatch_action(crate::views::classic::ClassicBefore);
    assert!(!shown(&mut w, 1400.), "as it was");
    crate::i18n::set_lang(crate::i18n::Lang::En);
}

/// «Классика как раньше» puts everything back at once, and a second time returns the new look; a
/// theme somebody chose stays as it is.
#[gpui_kit::test]
fn classic_as_before_is_one_press_there_and_one_back(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    let now = |w: &mut Win| {
        w.read(|m| {
            let l = &m.prefs.layout.classic;
            (l.sheets, l.general, m.prefs.appearance.classic_dark.clone(), m.prefs.appearance.classic_light.clone())
        })
    };
    let new = (true, General::Summary, "classic-dark".to_owned(), "classic-light".to_owned());
    assert_eq!(now(&mut w), new);
    let turn = |w: &mut Win| {
        w.cx.dispatch_action(crate::views::classic::ClassicBefore);
        w.frames(2);
    };
    turn(&mut w);
    let old = (false, General::Figures, "classic-blue".to_owned(), "classic-blue-light".to_owned());
    assert_eq!(now(&mut w), old);
    turn(&mut w);
    assert_eq!(now(&mut w), new);
    w.update_model(|m, cx| {
        let mut a = m.prefs.appearance.clone();
        a.set_preset(Look::Classic, true, "fjord");
        m.set_appearance(a, cx);
    });
    turn(&mut w);
    assert_eq!(now(&mut w).2, "fjord");
    // What was chosen in the new look comes back with it, over a restart too.
    turn(&mut w);
    let own = (true, General::Figures, "classic-blue".to_owned(), "classic-light".to_owned());
    w.update_model(|m, cx| {
        let mut a = m.prefs.appearance.clone();
        a.set_preset(Look::Classic, true, "classic-blue");
        m.set_appearance(a, cx);
        m.edit_layout(|l| l.classic.general = General::Figures, cx);
    });
    assert_eq!(now(&mut w), own);
    turn(&mut w);
    assert_eq!(now(&mut w), old);
    w.update_model(|m, cx| {
        let saved = serde_json::to_string(&m.prefs.layout).unwrap();
        m.set_layout(serde_json::from_str(&saved).unwrap(), cx);
    });
    turn(&mut w);
    assert_eq!(now(&mut w), own);
}
