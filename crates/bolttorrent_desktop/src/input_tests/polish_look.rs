//! What a design review of the whole window found (December 2026): the same thing said and done
//! the same way everywhere.

use gpui_kit::Bounds;

use super::*;
use crate::{api::Source, i18n::Lang};

fn plain(cx: &mut TestAppContext, look: Look) -> Win {
    open_with(cx, look, Scenario::Plain, Prefs::default(), StartOptions::default())
}

fn at(w: &mut Win, selector: &'static str) -> Bounds<Pixels> {
    w.settle();
    w.cx.debug_bounds(selector).unwrap_or_else(|| panic!("nothing drawn as {selector}"))
}

/// «Скачать» is pressed while a link's files are looked for: when they are found it is where it was,
/// however many they are and whatever the window's height.
#[gpui_kit::test]
fn the_buttons_stay_when_a_links_files_come(cx: &mut TestAppContext) {
    for look in [Look::Tablo, Look::Classic] {
        for (w_px, h_px) in [(1300., 820.), (960., 640.)] {
            let mut w = plain(cx, look);
            w.cx.simulate_resize(gpui_kit::size(px(w_px), px(h_px)));
            let link = Source::Magnet(format!("magnet:?xt=urn:btih:{}&dn=Lectures", "7".repeat(40)));
            w.update_model(|m, cx| {
                m.open_gate(Some(Gate { kind: Kind::Intake, source: Some(link) }), cx)
            });
            w.frames(3);
            assert!(!w.drawn("g-file-0"), "the demo takes a while to find them");
            let before = at(&mut w, "g-start");
            w.tick_until("the files are found", |w| w.drawn("g-file-0"));
            w.frames(2);
            let what = format!("{look:?} {w_px}x{h_px}");
            assert_eq!(at(&mut w, "g-start"), before, "{what}");
            let title = px(crate::theme::size::title_bar());
            assert!(at(&mut w, "gate-close").top() > title, "{what}: the window's own buttons are free");
        }
    }
}
