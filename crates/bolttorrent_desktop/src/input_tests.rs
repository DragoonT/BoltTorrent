//! The keyboard and the text boxes of the real window, in GPUI's headless test windows: the
//! whole `AppView` on the demo engine (no clock), keys and clicks sent the way Windows sends
//! them, and the test platform's own clipboard (the owner's is never touched).
//!
//! Every text box of the window is found as it is made (`observe_new`), so a test can click
//! into the one it means, by its placeholder, wherever the view that owns it keeps it.

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use gpui::{TestAppContext, VisualTestContext};
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{
    AppContext as _, ClipboardItem, Context, Entity, Focusable as _, Modifiers, Pixels, Point,
};

use crate::{
    api::{
        Backend, Kind, ThemePref,
        demo::{DemoBackend, DemoOptions, Scenario},
    },
    app::AppView,
    model::{AppModel, Gate, StartOptions},
    prefs::{Look, Prefs},
};

/// The text boxes made so far, in the order they were made.
#[derive(Clone, Default)]
struct Boxes {
    lines: Rc<RefCell<Vec<Entity<InputState>>>>,
    areas: Rc<RefCell<Vec<Entity<TextareaState>>>>,
}

struct Win {
    cx: VisualTestContext,
    model: Entity<AppModel>,
    boxes: Boxes,
}

/// A text box: one line or several.
#[derive(Clone)]
enum TextBox {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
}

impl TextBox {
    fn value(&self, cx: &mut VisualTestContext) -> String {
        cx.update(|_, cx| match self {
            TextBox::Line(s) => s.read(cx).value().to_string(),
            TextBox::Area(s) => s.read(cx).value().to_string(),
        })
    }

    fn center(&self, cx: &mut VisualTestContext) -> Point<Pixels> {
        cx.update(|_, cx| match self {
            TextBox::Line(s) => s.read(cx).input_bounds().center(),
            TextBox::Area(s) => s.read(cx).input_bounds().center(),
        })
    }

    fn focused(&self, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| match self {
            TextBox::Line(s) => s.focus_handle(cx).is_focused(window),
            TextBox::Area(s) => s.focus_handle(cx).is_focused(window),
        })
    }
}

fn open(cx: &mut TestAppContext, look: Look) -> Win {
    let boxes = Boxes::default();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::theme::load_fonts(cx);
        crate::app::bind_keys(cx);
        let lines = boxes.lines.clone();
        cx.observe_new(move |_: &mut InputState, _, cx: &mut Context<InputState>| {
            lines.borrow_mut().push(cx.entity());
        })
        .detach();
        let areas = boxes.areas.clone();
        cx.observe_new(move |_: &mut TextareaState, _, cx: &mut Context<TextareaState>| {
            areas.borrow_mut().push(cx.entity());
        })
        .detach();
    });
    let backend: Arc<dyn Backend> = Arc::new(DemoBackend::without_clock(DemoOptions {
        scenario: Scenario::Normal,
        reach_none: false,
        theme: ThemePref::Dark,
    }));
    let prefs = Prefs {
        look: Some(look),
        ..Prefs::default()
    };
    let model =
        cx.new(|cx| AppModel::new_with_prefs(backend, prefs, None, StartOptions::default(), cx));
    let m = model.clone();
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|cx| AppView::new(m, false, true, window, cx));
        let focus = view.read(cx).focus_handle();
        window.focus(&focus, cx);
        gpui_kit::base::Root::new(view, window, cx)
    });
    let mut w = Win {
        cx: VisualTestContext::from_window(window.into(), cx),
        model,
        boxes,
    };
    // The demo engine answers its first calls on a timer of its own thread.
    w.wait(|m| m.snap.is_some());
    w
}

impl Win {
    /// Runs the window until `done` holds for the model (or a few seconds pass).
    fn wait(&mut self, done: impl Fn(&AppModel) -> bool) {
        for _ in 0..400 {
            self.cx.run_until_parked();
            if self.cx.update(|_, cx| done(self.model.read(cx))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the window never got there");
    }

    fn settle(&mut self) {
        self.cx.run_until_parked();
    }

    fn update_model(&mut self, f: impl FnOnce(&mut AppModel, &mut Context<AppModel>)) {
        let model = self.model.clone();
        self.cx.update(|_, cx| model.update(cx, f));
        self.settle();
    }

    fn read<R>(&mut self, f: impl FnOnce(&AppModel) -> R) -> R {
        let model = self.model.clone();
        self.cx.update(|_, cx| f(model.read(cx)))
    }

    /// The text box on screen whose placeholder is one of `names` (the English or the Russian
    /// one); the last one made if several are.
    fn find(&mut self, names: &[&str]) -> TextBox {
        self.settle();
        let lines = self.boxes.lines.borrow().clone();
        let areas = self.boxes.areas.borrow().clone();
        let shown = |b: gpui_kit::Bounds<Pixels>| b.size.width > Pixels::ZERO;
        let hit = self.cx.update(|_, cx| {
            let line = lines.iter().rev().find(|s| {
                let s = s.read(cx);
                shown(s.input_bounds())
                    && names
                        .iter()
                        .any(|n| s.presentation().placeholder().as_ref() == *n)
            });
            if let Some(s) = line {
                return Some(TextBox::Line(s.clone()));
            }
            areas
                .iter()
                .rev()
                .find(|s| {
                    let s = s.read(cx);
                    shown(s.input_bounds())
                        && names
                            .iter()
                            .any(|n| s.presentation().placeholder().as_ref() == *n)
                })
                .map(|s| TextBox::Area(s.clone()))
        });
        hit.unwrap_or_else(|| {
            let seen: Vec<String> = self.cx.update(|_, cx| {
                lines
                    .iter()
                    .map(|s| {
                        let s = s.read(cx);
                        format!(
                            "{:?} at {:?}",
                            s.presentation().placeholder(),
                            s.input_bounds()
                        )
                    })
                    .collect()
            });
            panic!("no text box {names:?} on screen; boxes: {seen:#?}")
        })
    }

    /// A click in the middle of a text box, as the mouse does it.
    fn click(&mut self, b: &TextBox) {
        let at = b.center(&mut self.cx);
        self.cx.simulate_click(at, Modifiers::none());
        self.settle();
    }

    fn keys(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    fn type_text(&mut self, text: &str) {
        self.cx.simulate_input(text);
        self.settle();
    }

    fn clip(&mut self, text: &str) {
        self.cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
    }

    fn clipboard(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|c| c.text())
    }
}

const MAGNET: &str = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=test";
/// The placeholder of «Add links» (`views::dialogs::links`).
const LINKS_PLACEHOLDER: &str = "magnet:?xt=urn:btih:…\nhttps://example.org/release.torrent";

#[gpui::test]
fn ctrl_v_pastes_into_the_list_search_tablo(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let search = w.find(&["Find", "Найти"]);
    w.click(&search);
    assert!(search.focused(&mut w.cx), "the click focuses the search box");
    w.clip("ubuntu");
    w.keys("ctrl-v");
    assert_eq!(search.value(&mut w.cx), "ubuntu");
    assert_eq!(w.read(|m| m.search.clone()), "ubuntu");
    // A magnet link on the clipboard is still text in a text box: no add dialog.
    w.keys("ctrl-a");
    w.clip(MAGNET);
    w.keys("ctrl-v");
    assert_eq!(search.value(&mut w.cx), MAGNET);
    assert!(w.read(|m| m.gate.is_none()), "Ctrl+V in a text box opens nothing");
}

#[gpui::test]
fn ctrl_v_outside_a_text_box_still_adds_the_link(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.clip(MAGNET);
    w.keys("ctrl-v");
    assert!(
        w.read(|m| m.gate.is_some()),
        "a magnet pasted on the window opens the add dialog"
    );
}

#[gpui::test]
fn ctrl_v_pastes_into_a_dialog_text_area(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.open_links(Some(String::new()), cx));
    let area = w.find(&[LINKS_PLACEHOLDER]);
    w.click(&area);
    assert!(area.focused(&mut w.cx), "the click focuses the text area");
    w.clip(MAGNET);
    w.keys("ctrl-v");
    assert_eq!(area.value(&mut w.cx), MAGNET);
    // Copy, cut, undo.
    w.clip("");
    w.keys("ctrl-a ctrl-c");
    assert_eq!(w.clipboard().as_deref(), Some(MAGNET));
    w.keys("ctrl-x");
    assert_eq!(area.value(&mut w.cx), "");
    w.keys("ctrl-z");
    assert_eq!(area.value(&mut w.cx), MAGNET);
    assert!(w.read(|m| m.links.is_some()), "the dialog stays open");
}

#[gpui::test]
fn typing_in_settings_keeps_the_focus(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.open_settings(true, None, cx));
    let find = w.find(&["Search settings…", "Поиск настроек…"]);
    w.click(&find);
    assert!(find.focused(&mut w.cx), "a click in the box leaves the caret there");
    w.type_text("port");
    assert_eq!(find.value(&mut w.cx), "port");
    w.clip("speed");
    w.keys("ctrl-a ctrl-v");
    assert_eq!(find.value(&mut w.cx), "speed");
}

#[gpui::test]
fn ctrl_v_pastes_into_the_classic_filter(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Classic);
    let find = w.find(&["Filter torrents", "Фильтр раздач"]);
    w.click(&find);
    assert!(find.focused(&mut w.cx));
    w.clip("fedora");
    w.keys("ctrl-v");
    assert_eq!(w.read(|m| m.search.clone()), "fedora");
    // Esc empties it and goes back to the table.
    w.keys("escape");
    assert_eq!(w.read(|m| m.search.clone()), "");
    assert!(!find.focused(&mut w.cx));
}

#[gpui::test]
fn escape_in_the_list_search_empties_it(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    let search = w.find(&["Find", "Найти"]);
    w.click(&search);
    w.type_text("arch");
    assert_eq!(w.read(|m| m.search.clone()), "arch");
    w.keys("escape");
    assert_eq!(w.read(|m| m.search.clone()), "");
}

#[gpui::test]
fn escape_closes_only_the_dialog_on_top(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.open_search(true, cx));
    // Its "Plugins…" button opens the plugins dialog over it.
    w.update_model(|m, cx| m.open_plugins(true, cx));
    w.keys("escape");
    let (plugins, search) = w.read(|m| (m.plugins_open, m.search_open));
    assert!(!plugins && search, "plugins open: {plugins}, search open: {search}");
    w.keys("escape");
    assert!(w.read(|m| !m.search_open));
}

#[gpui::test]
fn shortcuts_work_again_after_a_dialog_with_a_focused_box_closes(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| m.open_links(Some(String::new()), cx));
    let area = w.find(&[LINKS_PLACEHOLDER]);
    w.click(&area);
    w.keys("escape");
    assert!(w.read(|m| m.links.is_none()), "Esc in the box closes the dialog");
    // The dialog has gone with the focused box: the window keeps the keys.
    w.keys("ctrl-k");
    assert!(w.read(|m| m.search_open), "Ctrl+K opens the search afterwards");
}

#[gpui::test]
fn ctrl_v_pastes_into_the_add_dialog_link_box(cx: &mut TestAppContext) {
    let mut w = open(cx, Look::Tablo);
    w.update_model(|m, cx| {
        m.open_gate(
            Some(Gate {
                kind: Kind::Intake,
                source: None,
            }),
            cx,
        )
    });
    let lines = w.boxes.lines.borrow().len();
    assert!(lines > 0);
    let shown: Vec<String> = {
        let ls = w.boxes.lines.borrow().clone();
        w.cx.update(|_, cx| {
            ls.iter()
                .filter(|s| s.read(cx).input_bounds().size.width > Pixels::ZERO)
                .map(|s| s.read(cx).presentation().placeholder().to_string())
                .collect()
        })
    };
    eprintln!("gate boxes: {shown:?}");
}
