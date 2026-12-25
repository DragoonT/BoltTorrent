//! Where the main window opens, and how big: where it was left, as big as it was then; the first
//! time in the middle of the main screen.
//!
//! What is kept is the window's normal place (`prefs::MainPlacement`): a window snapped to half of
//! the screen, or maximised, keeps the one it had before that, and opens at it again.

use gpui_kit::{App, Bounds, DisplayId, Pixels, WindowBounds, point, px, size};

use crate::prefs::MainPlacement;

/// A screen as a place is chosen on it.
#[derive(Clone, Debug)]
pub struct Screen {
    pub id: DisplayId,
    pub uuid: Option<String>,
    /// All of it, and the part no taskbar takes.
    pub all: Bounds<Pixels>,
    pub free: Bounds<Pixels>,
}

/// The screens there are, the main one first.
pub fn screens(cx: &App) -> Vec<Screen> {
    let main = cx.primary_display().map(|d| d.id());
    let mut out: Vec<Screen> = cx
        .displays()
        .into_iter()
        .map(|d| Screen {
            id: d.id(),
            uuid: d.uuid().ok().map(|u| u.to_string()),
            all: d.bounds(),
            free: d.visible_bounds(),
        })
        .collect();
    out.sort_by_key(|s| Some(s.id) != main);
    out
}

/// The screen and the place on it: `saved`, while its screen is still there and it lies on it, else
/// as big in the middle of the main one; `first` with nothing saved. Never more than the main
/// screen has room for, nor less than `least`.
pub fn opens_at(
    saved: Option<&MainPlacement>,
    screens: &[Screen],
    first: (f32, f32),
    least: (f32, f32),
) -> (Option<DisplayId>, WindowBounds) {
    let saved = saved.filter(|p| !(cfg!(windows) && nobody_chose(p, screens)));
    let state = |b| match saved {
        Some(p) if p.maximized => WindowBounds::Maximized(b),
        _ => WindowBounds::Windowed(b),
    };
    if let Some(p) = saved
        && let Some(screen) = screen_of(p, screens)
    {
        let [x, y, w, h] = p.bounds;
        let big = size(px(w.max(least.0)), px(h.max(least.1)));
        let b = Bounds::new(point(px(x), px(y)), big);
        // GPUI puts a window whose middle is elsewhere at a size of its own.
        if screen.all.contains(&b.center()) {
            return (Some(screen.id), state(b));
        }
    }
    let (w, h) = saved.map_or(first, |p| (p.bounds[2], p.bounds[3]));
    let want = size(px(w.max(least.0)), px(h.max(least.1)));
    match screens.first() {
        Some(main) => {
            let b = Bounds::centered_at(main.free.center(), want.min(&main.free.size));
            (Some(main.id), state(b))
        }
        None => (None, state(Bounds::new(point(px(0.), px(0.)), want))),
    }
}

fn screen_of<'a>(p: &MainPlacement, screens: &'a [Screen]) -> Option<&'a Screen> {
    let want = p.display.as_deref()?;
    screens.iter().find(|s| s.uuid.as_deref() == Some(want))
}

/// Windows' own size for a window that says none, three quarters of its screen each way less the
/// frame. Up to 2.8 a window that started minimised came up like that, and it was saved over the
/// place its user had left it at.
fn nobody_chose(p: &MainPlacement, screens: &[Screen]) -> bool {
    let Some(screen) = screen_of(p, screens) else { return false };
    let [_, _, w, h] = p.bounds;
    let frame = |whole: Pixels, inner: f32| whole.as_f32() * 0.75 - inner;
    (4. ..=24.).contains(&frame(screen.all.size.width, w))
        && (4. ..=44.).contains(&frame(screen.free.size.height, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: (f32, f32) = (1430., 766.);
    const LEAST: (f32, f32) = (960., 640.);

    fn screen(id: u64, uuid: &str, [x, y, w, h]: [f32; 4], taskbar: f32) -> Screen {
        let b = |h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        Screen { id: DisplayId::new(id), uuid: Some(uuid.into()), all: b(h), free: b(h - taskbar) }
    }

    /// 3840 × 2160 at 125 %, and a second one standing beside it.
    fn two() -> Vec<Screen> {
        vec![
            screen(1, "main", [0., 0., 3072., 1728.], 48.),
            screen(2, "beside", [3072., -108., 1152., 2048.], 48.),
        ]
    }

    fn place(bounds: [f32; 4], maximized: bool, display: &str) -> MainPlacement {
        MainPlacement { bounds, maximized, display: Some(display.into()) }
    }

    fn numbers(at: &WindowBounds) -> [f32; 4] {
        let b = at.get_bounds();
        [b.origin.x, b.origin.y, b.size.width, b.size.height].map(|v| v.as_f32())
    }

    #[test]
    fn the_first_time_it_opens_in_the_middle() {
        let (id, at) = opens_at(None, &two(), FIRST, LEAST);
        assert_eq!(id, Some(DisplayId::new(1)));
        assert_eq!(numbers(&at), [821., 457., 1430., 766.]);
        // A laptop of 1366 × 768: as much as there is.
        let small = [screen(1, "main", [0., 0., 1366., 768.], 40.)];
        let (_, at) = opens_at(None, &small, FIRST, LEAST);
        assert_eq!(numbers(&at), [0., 0., 1366., 728.]);
    }

    #[test]
    fn it_opens_where_it_was_left() {
        let left = place([3100., 200., 1000., 1400.], false, "beside");
        let (id, at) = opens_at(Some(&left), &two(), FIRST, LEAST);
        assert_eq!((id, numbers(&at)), (Some(DisplayId::new(2)), left.bounds));
        assert!(matches!(at, WindowBounds::Windowed(_)));
        let max = place([100., 100., 1500., 900.], true, "main");
        let (_, at) = opens_at(Some(&max), &two(), FIRST, LEAST);
        assert!(matches!(at, WindowBounds::Maximized(_)));
        assert_eq!(numbers(&at), max.bounds, "and goes back to that size");
    }

    #[test]
    fn a_screen_that_is_gone_leaves_the_size() {
        let only = &two()[..1];
        for lost in [
            place([3100., 200., 1000., 1400.], false, "beside"),
            // The same screen has less room now.
            place([9000., 200., 1000., 1400.], false, "main"),
        ] {
            let (id, at) = opens_at(Some(&lost), only, FIRST, LEAST);
            assert_eq!(id, Some(DisplayId::new(1)));
            assert_eq!(numbers(&at), [1036., 140., 1000., 1400.]);
        }
    }

    /// The very numbers the owner's window.json had: 2862 × 1541 pixels of 3840 × 2160.
    #[test]
    fn the_size_windows_gave_is_not_taken_for_the_users() {
        let windows_own = place([237.6, 233.6, 2289.6, 1232.8], false, "main");
        assert!(nobody_chose(&windows_own, &two()));
        for chosen in [
            [237.6, 233.6, 1430., 766.],
            [237.6, 233.6, 2289.6, 1000.],
            [237.6, 233.6, 2304., 1260.],
            [0., 0., 1536., 1680.],
        ] {
            assert!(!nobody_chose(&place(chosen, false, "main"), &two()), "{chosen:?}");
        }
        assert!(!nobody_chose(&place(windows_own.bounds, false, "beside"), &two()));
        #[cfg(windows)]
        {
            let (_, at) = opens_at(Some(&windows_own), &two(), FIRST, LEAST);
            assert_eq!(numbers(&at), [821., 457., 1430., 766.]);
        }
    }
}
