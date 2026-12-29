//! Where the main window opens, and how big: where it was left, as big as it was then; the first
//! time in the middle of the main screen.
//!
//! What is kept is the window's normal place (`prefs::MainPlacement`): a window snapped to half of
//! the screen, or maximised, keeps the one it had before that, and opens at it again.

use gpui_kit::{App, Bounds, DisplayId, Pixels, Size, WindowBounds, point, px, size};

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

/// How a window opens: on this screen, there, and never smaller than `least`.
pub struct Opens {
    pub screen: Option<DisplayId>,
    pub bounds: WindowBounds,
    pub least: Size<Pixels>,
}

/// The smallest size of a window on a screen with so much room free: `least`, or all there is where
/// that is less, for a window whose edges cannot be seen cannot be made to fit (issue #166).
pub fn least_on(free: Size<Pixels>, least: (f32, f32)) -> Size<Pixels> {
    size(px(least.0), px(least.1)).min(&free)
}

/// A side of a window that is as long as the screen's `free` one or longer takes that one's place.
pub fn cut_to(mut b: Bounds<Pixels>, free: Bounds<Pixels>) -> Bounds<Pixels> {
    if b.size.width >= free.size.width {
        (b.origin.x, b.size.width) = (free.origin.x, free.size.width);
    }
    if b.size.height >= free.size.height {
        (b.origin.y, b.size.height) = (free.origin.y, free.size.height);
    }
    b
}

/// The screen and the place on it: `saved`, while its screen is still there and it lies on it, else
/// as big in the middle of the main one; `first` with nothing saved. Never more than the screen has
/// room for, nor less than `least` where it has that much.
pub fn opens_at(
    saved: Option<&MainPlacement>,
    screens: &[Screen],
    first: (f32, f32),
    least: (f32, f32),
) -> Opens {
    let saved = saved.filter(|p| !(cfg!(windows) && nobody_chose(p, screens)));
    let state = |b| match saved {
        Some(p) if p.maximized => WindowBounds::Maximized(b),
        _ => WindowBounds::Windowed(b),
    };
    if let Some(p) = saved
        && let Some(screen) = screen_of(p, screens)
    {
        let [x, y, w, h] = p.bounds;
        let least = least_on(screen.free.size, least);
        let mut b = Bounds::new(point(px(x), px(y)), size(px(w), px(h)).max(&least));
        // As big as its screen or bigger, as the smallest window once was on a small one. One that lies
        // over two screens is meant to be.
        if !screens.iter().any(|s| s.id != screen.id && s.all.intersects(&b)) {
            b = cut_to(b, screen.free);
        }
        // GPUI puts a window whose middle is elsewhere at a size of its own.
        if screen.all.contains(&b.center()) {
            return Opens { screen: Some(screen.id), bounds: state(b), least };
        }
    }
    let (w, h) = saved.map_or(first, |p| (p.bounds[2], p.bounds[3]));
    let want = size(px(w), px(h));
    match screens.first() {
        Some(main) => {
            let least = least_on(main.free.size, least);
            let b = Bounds::centered_at(main.free.center(), want.max(&least).min(&main.free.size));
            Opens { screen: Some(main.id), bounds: state(b), least }
        }
        None => {
            let least = size(px(least.0), px(least.1));
            let b = Bounds::new(point(px(0.), px(0.)), want.max(&least));
            Opens { screen: None, bounds: state(b), least }
        }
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

    /// `super::opens_at` without the smallest size.
    fn opens_at(
        saved: Option<&MainPlacement>,
        screens: &[Screen],
        first: (f32, f32),
        least: (f32, f32),
    ) -> (Option<DisplayId>, WindowBounds) {
        let at = super::opens_at(saved, screens, first, least);
        (at.screen, at.bounds)
    }

    /// Issue #166: 1366 × 768 at 150 %, with a taskbar. The design's 960 × 640 do not go there.
    #[test]
    fn on_a_small_screen_the_window_fits_and_can_be_made_to() {
        let small = [screen(1, "main", [0., 0., 911., 512.], 32.)];
        // The size its old smallest one left behind, one that fits, and none.
        let left = place([20., 10., 960., 640.], false, "main");
        let fits = place([20., 10., 800., 300.], false, "main");
        for (saved, want) in [
            (None, [0., 0., 911., 480.]),
            (Some(&left), [0., 0., 911., 480.]),
            (Some(&fits), [0., 0., 911., 480.]),
        ] {
            let at = super::opens_at(saved, &small, FIRST, LEAST);
            let [_, _, w, h] = numbers(&at.bounds);
            assert_eq!([w, h], [want[2], want[3]], "{saved:?}");
            assert_eq!(at.least, size(px(911.), px(480.)));
        }
        let at = super::opens_at(Some(&left), &small, FIRST, LEAST);
        assert_eq!(numbers(&at.bounds), [0., 0., 911., 480.]);
        // A panel's window, which keeps the place of its other side.
        let panel = Bounds::new(point(px(300.), px(20.)), size(px(960.), px(400.)));
        assert_eq!(cut_to(panel, small[0].free), Bounds::new(point(px(0.), px(20.)), size(px(911.), px(400.))));
        // Where there is room it is the design's, as ever.
        assert_eq!(super::opens_at(None, &two(), FIRST, LEAST).least, size(px(960.), px(640.)));
        // A window over two screens keeps its size, though neither has room for it.
        let wide = place([2000., 100., 2100., 900.], false, "main");
        let (_, at) = opens_at(Some(&wide), &two(), FIRST, LEAST);
        assert_eq!(numbers(&at), wide.bounds);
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

    /// The right display is at 150%, the main one at 100%. In logical pixels the
    /// centre of the window lies on both, so its saved display decides where it opens.
    #[test]
    fn overlapping_logical_bounds_keep_the_saved_display() {
        let screens = [
            screen(1, "main", [0., 0., 3440., 1440.], 0.),
            screen(2, "right", [3440. / 1.5, -526. / 1.5, 1600. / 1.5, 2560. / 1.5], 48.),
        ];
        let saved = place([2293., 481., 1068., 830.], false, "right");
        let (id, at) = opens_at(Some(&saved), &screens, FIRST, LEAST);
        assert!(screens.iter().all(|s| s.all.contains(&at.get_bounds().center())));
        assert_eq!(id, Some(screens[1].id));
        assert_eq!(numbers(&at), saved.bounds);
    }

    /// A tray reopen starts from the saved logical size each time. The Windows
    /// backend needs the same device pixels at creation and at final placement.
    #[test]
    fn repeated_restores_preserve_the_size_at_150_percent() {
        let scale = 1.5;
        let screens = [
            screen(1, "main", [0., 0., 3440., 1440.], 0.),
            screen(2, "right", [3440. / scale, -526. / scale, 1600. / scale, 2560. / scale], 48.),
        ];
        let mut saved = place([2293., 481., 1068., 830.], false, "right");
        for _ in 0..3 {
            let (id, at) = opens_at(Some(&saved), &screens, FIRST, LEAST);
            assert_eq!(id, Some(screens[1].id));
            let size = at.get_bounds().to_device_pixels(scale).size;
            assert_eq!((size.width.0, size.height.0), (1602, 1245));
            let logical = size.to_pixels(scale);
            saved.bounds[2] = logical.width.as_f32();
            saved.bounds[3] = logical.height.as_f32();
        }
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
