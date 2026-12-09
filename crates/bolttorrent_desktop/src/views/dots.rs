//! The dot parts of Tablo, all painted on canvases: the 5×7 dot-matrix numbers, the 5×5 state
//! icons, piece strips, dot columns, the 24-hour strip and dotted meters.
//!
//! Every grid of dots is laid on whole device pixels: its pitch is rounded to the screen's
//! pixels and its corner snapped to one, so at 125 % or 150 % every dot of a grid has the same
//! size and sharpness instead of a smeared, uneven mix.
//!
//! A dot number fades dot by dot when its text changes (the dots that light up fade in, the
//! ones that go dark fade out), so a speed that ticks every second reads like a scoreboard. A
//! piece strip flashes a dot lime when its piece arrives and cools it to white.

use std::time::{Duration, Instant};

use gpui_kit::{
    App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels,
    Refineable as _, Style, StyleRefinement, Styled, Window, canvas, fill, point, px, size,
};

use crate::motion;

/// `pitch` (logical px) rounded to a whole number of device pixels at `scale`.
pub fn snap(pitch: f32, scale: f32) -> f32 {
    (pitch * scale).round().max(2.) / scale
}

/// Paints a dot `d` device pixels wide whose top left corner is at device (`x`, `y`).
fn paint_device_dot(window: &mut Window, x: f32, y: f32, d: f32, c: Hsla) {
    let s = window.scale_factor();
    window.paint_quad(
        fill(
            Bounds::new(point(px(x / s), px(y / s)), size(px(d / s), px(d / s))),
            c,
        )
        .corner_radii(px(d / 2. / s)),
    );
}

/// Paints one round dot of radius `r` centred at (`x`, `y`) of `o`, on whole device pixels.
pub fn paint_dot(window: &mut Window, o: gpui_kit::Point<Pixels>, x: f32, y: f32, r: f32, c: Hsla) {
    if c.a <= 0.001 || r <= 0. {
        return;
    }
    let s = window.scale_factor();
    let d = (2. * r * s).round().max(1.);
    let left = ((o.x.as_f32() + x) * s - d / 2.).round();
    let top = ((o.y.as_f32() + y) * s - d / 2.).round();
    paint_device_dot(window, left, top, d, c);
}

// ---- the grid element ------------------------------------------------------------------------

/// Where a grid of dots is on the screen, in device pixels: its corner and its whole pitch.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    x: f32,
    y: f32,
    p: f32,
}

impl Grid {
    /// The grid at `origin` with `pitch` logical px rounded to device pixels.
    pub fn new(origin: gpui_kit::Point<Pixels>, pitch: f32, window: &Window) -> Grid {
        let s = window.scale_factor();
        Grid {
            x: (origin.x.as_f32() * s).round(),
            y: (origin.y.as_f32() * s).round(),
            p: (pitch * s).round().max(2.),
        }
    }

    /// A dot centred on (`gx`, `gy`) pitches from the corner, `r` pitches in radius.
    pub fn dot(&self, window: &mut Window, gx: f32, gy: f32, r: f32, c: Hsla) {
        if c.a <= 0.001 || r <= 0. {
            return;
        }
        // At most a pixel less than the pitch, so neighbours never melt together.
        let d = (2. * r * self.p).round().clamp(1., (self.p - 1.).max(1.));
        let left = self.x + (gx * self.p - d / 2. + 0.001).floor();
        let top = self.y + (gy * self.p - d / 2. + 0.001).floor();
        paint_device_dot(window, left, top, d, c);
    }
}

type PaintDots = Box<dyn FnOnce(Grid, &mut Window, &mut App)>;

/// A grid of dots `cols × rows` pitches large. Its size is taken at layout from the pitch
/// rounded to device pixels, so what is painted is exactly as large as the place it got.
pub struct Dots {
    cols: f32,
    rows: f32,
    pitch: f32,
    paint: Option<PaintDots>,
    style: StyleRefinement,
}

/// A dot grid; `paint` gets the grid and draws on it with [`Grid::dot`].
pub fn dots(
    cols: f32,
    rows: f32,
    pitch: f32,
    paint: impl FnOnce(Grid, &mut Window, &mut App) + 'static,
) -> Dots {
    Dots {
        cols,
        rows,
        pitch,
        paint: Some(Box::new(paint)),
        style: StyleRefinement::default(),
    }
}

impl Element for Dots {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let p = snap(self.pitch, window.scale_factor());
        let mut style = Style {
            flex_shrink: 0.,
            ..Default::default()
        };
        style.size.width = px(self.cols * p).into();
        style.size.height = px(self.rows * p).into();
        style.refine(&self.style);
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let grid = Grid::new(bounds.origin, self.pitch, window);
        if let Some(paint) = self.paint.take() {
            paint(grid, window, cx);
        }
    }
}

impl Styled for Dots {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// ---- dot-matrix text -------------------------------------------------------------------------

/// Rows of a glyph, top first; the highest used bit is the left column.
struct Glyph {
    cols: u8,
    rows: [u8; 7],
}

const fn g(cols: u8, rows: [u8; 7]) -> Glyph {
    Glyph { cols, rows }
}

fn glyph(c: char) -> Glyph {
    match c {
        '0' => g(5, [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e]),
        '1' => g(5, [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e]),
        '2' => g(5, [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f]),
        '3' => g(5, [0x1f, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0e]),
        '4' => g(5, [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02]),
        '5' => g(5, [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e]),
        '6' => g(5, [0x06, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e]),
        '7' => g(5, [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
        '8' => g(5, [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e]),
        '9' => g(5, [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x0c]),
        '.' | ',' => g(1, [0, 0, 0, 0, 0, 0, 1]),
        ':' => g(1, [0, 1, 0, 0, 0, 1, 0]),
        '-' | '−' | '—' => g(3, [0, 0, 0, 7, 0, 0, 0]),
        '%' => g(5, [0x19, 0x1a, 0x02, 0x04, 0x08, 0x0b, 0x13]),
        '×' | 'x' => g(5, [0, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0]),
        '/' => g(5, [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10]),
        '~' => g(5, [0, 0, 0x08, 0x15, 0x02, 0, 0]),
        '∞' => g(5, [0, 0, 0x0a, 0x15, 0x0a, 0, 0]),
        _ => g(2, [0; 7]),
    }
}

/// Where the lit dots of `text` are, as (column, row), and how many columns it spans.
fn layout(text: &str) -> (Vec<(u16, u8)>, u16) {
    let mut lit = Vec::new();
    let mut x: u16 = 0;
    for (i, c) in text.chars().enumerate() {
        if i > 0 {
            x += 1;
        }
        let gl = glyph(c);
        for (r, bits) in gl.rows.iter().enumerate() {
            for col in 0..gl.cols {
                if bits & (1 << (gl.cols - 1 - col)) != 0 {
                    lit.push((x + col as u16, r as u8));
                }
            }
        }
        x += gl.cols as u16;
    }
    (lit, x)
}

/// How a dot-matrix text looks.
#[derive(Clone, Copy, Debug)]
pub struct DotStyle {
    /// Distance between dot centres.
    pub pitch: f32,
    pub on: Hsla,
    /// The unlit dots of the glyph boxes, like an LED panel; `None` leaves them out.
    pub off: Option<Hsla>,
}

impl DotStyle {
    pub fn new(pitch: f32, on: Hsla) -> Self {
        DotStyle {
            pitch,
            on,
            off: None,
        }
    }

    /// Shows the unlit dots too, in `c` (the panel look of the big numbers).
    pub fn panel(mut self, c: Hsla) -> Self {
        self.off = Some(c);
        self
    }
}

/// The text a dot number showed before and when it changed, kept between frames.
struct Shown {
    text: String,
    prev: String,
    at: Instant,
}

const FADE: Duration = Duration::from_millis(260);

/// The radius of a digit's dot, in pitches: small digits get rounder dots, or at a few
/// pixels a pitch they read as a thin dotted outline.
fn digit_r(pitch: f32) -> f32 {
    if pitch < 5.5 { 0.41 } else { 0.36 }
}

/// A dot-matrix text of `text`, sized to fit; changes fade dot by dot. `id` keeps its memory.
pub fn dot_text(
    id: impl Into<ElementId>,
    text: &str,
    st: DotStyle,
    window: &mut Window,
    cx: &mut App,
) -> Dots {
    let state = window.use_keyed_state(id, cx, |_, _| Shown {
        text: text.to_owned(),
        prev: text.to_owned(),
        at: Instant::now() - FADE,
    });
    if state.read(cx).text != text {
        state.update(cx, |s, _| {
            s.prev = std::mem::replace(&mut s.text, text.to_owned());
            s.at = Instant::now();
        });
    }
    let (prev, t) = {
        let s = state.read(cx);
        (
            s.prev.clone(),
            (s.at.elapsed().as_secs_f32() / FADE.as_secs_f32()).min(1.),
        )
    };
    let still = cx.reduce_motion();
    if t < 1. && !still {
        window.request_animation_frame();
    }
    let t = if still { 1. } else { t };

    let (now_lit, cols) = layout(text);
    // The dots going dark, within the new width: the old text may have been wider, and what
    // lies past the new width belongs to whatever stands next to the number.
    let going: Vec<(u16, u8)> = if t < 1. {
        layout(&prev)
            .0
            .into_iter()
            .filter(|&(col, row)| col < cols && !now_lit.contains(&(col, row)))
            .collect()
    } else {
        Vec::new()
    };
    let was_lit = if t < 1. { layout(&prev).0 } else { Vec::new() };
    let ease = motion::ease_out_cubic(t);
    let r = digit_r(st.pitch);
    dots(cols as f32, 7., st.pitch, move |g, window, _| {
        let at = |c: u16, r: u8| (c as f32 + 0.5, r as f32 + 0.5);
        if let Some(off) = st.off {
            for col in 0..cols {
                for row in 0..7u8 {
                    if !now_lit.contains(&(col, row)) {
                        let (x, y) = at(col, row);
                        g.dot(window, x, y, r, off);
                    }
                }
            }
        }
        for &(col, row) in &now_lit {
            let a = if t >= 1. || was_lit.contains(&(col, row)) {
                1.
            } else {
                ease
            };
            let (x, y) = at(col, row);
            g.dot(window, x, y, r, st.on.opacity(st.on.a * a));
        }
        for &(col, row) in &going {
            let (x, y) = at(col, row);
            g.dot(window, x, y, r, st.on.opacity(st.on.a * (1. - ease)));
        }
    })
}

// ---- 5×5 state icons --------------------------------------------------------------------------

/// The state of a torrent as a 5×5 dot icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DotIcon {
    Down,
    Up,
    Pause,
    Wait,
    Done,
    Error,
    Check,
}

impl DotIcon {
    fn rows(self) -> [u8; 5] {
        match self {
            DotIcon::Down => [0, 17, 10, 4, 0],
            DotIcon::Up => [0, 4, 10, 17, 0],
            DotIcon::Pause => [27, 27, 27, 27, 27],
            DotIcon::Wait => [0, 0, 21, 0, 0],
            DotIcon::Done => [0, 1, 2, 20, 8],
            DotIcon::Error => [17, 10, 4, 10, 17],
            DotIcon::Check => [14, 17, 17, 17, 14],
        }
    }
}

/// A 5×5 dot icon, `5 × pitch` square.
pub fn dot_icon(icon: DotIcon, pitch: f32, c: Hsla) -> Dots {
    let rows = icon.rows();
    dots(5., 5., pitch, move |g, window, _| {
        for (r, bits) in rows.iter().enumerate() {
            for k in 0..5u8 {
                if bits & (1 << (4 - k)) != 0 {
                    g.dot(window, k as f32 + 0.5, r as f32 + 0.5, 0.42, c);
                }
            }
        }
    })
}

// ---- piece strips ---------------------------------------------------------------------------

/// What a strip of dots shows per cell, 0..1: how much of the cell's pieces we have.
pub fn cells_of(haves: &crate::api::Haves, n: usize) -> Vec<f32> {
    let pieces = haves.pieces as usize;
    if pieces == 0 || n == 0 {
        return vec![0.; n];
    }
    (0..n)
        .map(|i| {
            let a = i * pieces / n;
            let b = ((i + 1) * pieces / n).max(a + 1).min(pieces);
            let have = (a..b).filter(|&p| haves.has(p as u32)).count();
            have as f32 / (b - a) as f32
        })
        .collect()
}

/// Cells for a torrent whose map is not loaded: the share `frac` lit from the left.
pub fn cells_from_left(frac: f32, n: usize) -> Vec<f32> {
    let lit = frac.clamp(0., 1.) * n as f32;
    (0..n).map(|i| (lit - i as f32).clamp(0., 1.)).collect()
}

/// The cells a strip showed last, and when each lit up, kept between frames.
struct Flashes {
    cells: Vec<f32>,
    at: Vec<Option<Instant>>,
}

const FLASH: Duration = Duration::from_millis(600);

/// How a piece strip looks.
#[derive(Clone, Copy, Debug)]
pub struct StripStyle {
    pub cols: usize,
    pub rows: usize,
    pub pitch: f32,
    pub on: Hsla,
    pub miss: Hsla,
    /// The flash of a newly arrived piece; `None` paints changes at once.
    pub flash: Option<Hsla>,
}

/// A strip of `cols × rows` dots filled column by column (top to bottom, then right), one cell
/// of `cells` per dot: lit when the cell is at least half there, dim when some of it is.
pub fn piece_strip(
    id: impl Into<ElementId>,
    cells: Vec<f32>,
    st: StripStyle,
    window: &mut Window,
    cx: &mut App,
) -> Dots {
    let n = st.cols * st.rows;
    let shares: Vec<f32> = (0..n)
        .map(|i| cells.get(i).copied().unwrap_or(0.).clamp(0., 1.))
        .collect();
    let mut flash_t: Vec<f32> = vec![1.; n];
    if st.flash.is_some() && !cx.reduce_motion() {
        let state = window.use_keyed_state(id, cx, |_, _| Flashes {
            cells: cells.clone(),
            at: vec![None; n],
        });
        let changed = state.read(cx).cells != cells;
        if changed {
            state.update(cx, |s, _| {
                let now = Instant::now();
                s.at.resize(n, None);
                for (i, &c) in cells.iter().enumerate().take(n) {
                    let before = s.cells.get(i).copied().unwrap_or(1.);
                    if c >= 0.5 && before < 0.5 {
                        s.at[i] = Some(now);
                    }
                }
                s.cells = cells.clone();
            });
        }
        let s = state.read(cx);
        let mut busy = false;
        for (i, at) in s.at.iter().enumerate().take(n) {
            if let Some(at) = at {
                let t = (at.elapsed().as_secs_f32() / FLASH.as_secs_f32()).min(1.);
                flash_t[i] = t;
                busy |= t < 1.;
            }
        }
        if busy {
            window.request_animation_frame();
        }
    }
    let rows = st.rows;
    dots(
        st.cols as f32,
        st.rows as f32,
        st.pitch,
        move |g, window, _| {
            for (i, &share) in shares.iter().enumerate() {
                let (col, row) = (i / rows, i % rows);
                let x = col as f32 + 0.5;
                let y = row as f32 + 0.5;
                if share <= 0. {
                    g.dot(window, x, y, 0.2, st.miss);
                    continue;
                }
                if share < 0.5 {
                    // Some of the cell's pieces are here: a dimmer, smaller dot, so a torrent
                    // that fetches pieces all over still shows how far it got.
                    let c = st.on.opacity(st.on.a * (0.3 + share));
                    g.dot(window, x, y, 0.27, c);
                    continue;
                }
                let t = flash_t[i];
                let (c, r) = match st.flash {
                    Some(hot) if t < 1. => {
                        let e = motion::ease_out_cubic(t);
                        (crate::theme::mix(st.on, hot, e), 0.42 - 0.09 * e)
                    }
                    _ => (st.on, 0.33),
                };
                g.dot(window, x, y, r, c);
            }
        },
    )
}

// ---- meters and small charts ---------------------------------------------------------------

/// A row of `n` dots lit from the left by `frac`.
pub fn meter(n: usize, pitch: f32, frac: f64, on: Hsla, miss: Hsla) -> Dots {
    let lit = (frac.clamp(0., 1.) * n as f64).round() as usize;
    dots(n as f32, 1., pitch, move |g, window, _| {
        for i in 0..n {
            let color = if i < lit { on } else { miss };
            g.dot(window, i as f32 + 0.5, 0.5, 0.3, color);
        }
    })
}

/// Copies given away, as `groups` blocks of `cols × rows` dots: one block per full copy, the
/// last one lit by its share (Air rows and the inspector).
pub fn copies(
    copies: f32,
    groups: usize,
    cols: usize,
    rows: usize,
    pitch: f32,
    on: Hsla,
    miss: Hsla,
) -> Dots {
    let gap = 1usize;
    let width = (groups * (cols + gap) - gap) as f32;
    dots(width, rows as f32, pitch, move |g, window, _| {
        for k in 0..groups {
            let f = (copies - k as f32).clamp(0., 1.);
            let lit = (f * cols as f32).round() as usize;
            for y in 0..rows {
                for x in 0..cols {
                    let cx = (k * (cols + gap) + x) as f32 + 0.5;
                    let cy = y as f32 + 0.5;
                    if x < lit {
                        g.dot(window, cx, cy, 0.33, on);
                    } else {
                        g.dot(window, cx, cy, 0.2, miss);
                    }
                }
            }
        }
    })
}

/// Columns of dots, `heights` 0..1 each, `rows` high, lit from the bottom; `hot` is the
/// column drawn at full strength (the others a little softer). The 24 hours of "Today".
pub fn columns(
    heights: Vec<f32>,
    rows: usize,
    pitch: f32,
    hot: Option<usize>,
    on: Hsla,
    off: Hsla,
) -> Dots {
    let n = heights.len();
    dots(n as f32, rows as f32, pitch, move |g, window, _| {
        for (x, h) in heights.iter().enumerate() {
            let lit = if *h > 0. {
                ((h.clamp(0., 1.) * rows as f32).round() as usize).max(1)
            } else {
                0
            };
            for y in 0..rows {
                let c = if rows - y <= lit {
                    if Some(x) == hot {
                        on
                    } else {
                        on.opacity(on.a * 0.72)
                    }
                } else {
                    off
                };
                g.dot(window, x as f32 + 0.5, y as f32 + 0.5, 0.28, c);
            }
        }
    })
}

/// Blocks of a queue: `n` rounded bars, the first `hot` solid, up to `on` half lit.
pub fn blocks(n: usize, on: usize, hot: usize, solid: Hsla, rest: Hsla) -> gpui_kit::Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            for i in 0..n {
                let c = if i < hot {
                    solid
                } else if i < on {
                    solid.opacity(solid.a * 0.45)
                } else {
                    rest
                };
                window.paint_quad(
                    fill(
                        Bounds::new(point(o.x + px(i as f32 * 17.), o.y), size(px(13.), px(20.))),
                        c,
                    )
                    .corner_radii(px(5.)),
                );
            }
        },
    )
    .w(px((n as f32 * 17. - 4.).max(0.)))
    .h(px(20.))
    .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Haves;

    #[test]
    fn digits_are_five_wide_with_a_gap() {
        assert_eq!(layout("88").1, 11);
        assert_eq!(layout("8.8").1, 5 + 1 + 1 + 1 + 5);
    }

    #[test]
    fn the_zero_is_slashed() {
        let (lit, _) = layout("0");
        assert!(lit.contains(&(2, 3)), "the middle dot of the slash");
        assert!(lit.contains(&(3, 2)));
    }

    #[test]
    fn unknown_characters_are_blank_space() {
        let (lit, w) = layout("?");
        assert!(lit.is_empty());
        assert_eq!(w, 2);
    }

    #[test]
    fn pitches_snap_to_whole_device_pixels() {
        // 7 px at 125 % would be 8.75 device px: the grid takes 9.
        assert!((snap(7., 1.25) * 1.25 - 9.).abs() < 1e-4);
        assert!((snap(4.4, 1.25) * 1.25 - 6.).abs() < 1e-4);
        assert!((snap(7., 1.) - 7.).abs() < 1e-4);
        // Never under two pixels, so a dot and a gap always fit.
        assert!((snap(0.5, 1.) - 2.).abs() < 1e-4);
    }

    #[test]
    fn cells_average_their_pieces() {
        // Pieces 0..8 of 8: the first four present.
        let h = Haves {
            bits: vec![0xf0],
            pieces: 8,
        };
        assert_eq!(cells_of(&h, 4), vec![1., 1., 0., 0.]);
        assert_eq!(cells_of(&h, 2), vec![1., 0.]);
        // More cells than pieces: every cell still maps to a piece.
        let c = cells_of(&h, 16);
        assert_eq!(c.len(), 16);
        assert!(c[..8].iter().all(|&v| v == 1.));
    }

    #[test]
    fn cells_from_the_left_split_the_last_one() {
        assert_eq!(cells_from_left(0.5, 4), vec![1., 1., 0., 0.]);
        let c = cells_from_left(0.3, 10);
        assert_eq!(c[2], 1.);
        assert!(c[3] < 0.01);
    }
}
