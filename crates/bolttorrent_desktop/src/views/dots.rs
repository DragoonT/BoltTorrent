//! The dot parts of Tablo, all painted on canvases: the 5×7 dot-matrix numbers, the 5×5 state
//! icons, piece strips, dot columns, the 24-hour strip and dotted meters.
//!
//! A dot number fades dot by dot when its text changes (the dots that light up fade in, the
//! ones that go dark fade out), so a speed that ticks every second reads like a scoreboard. A
//! piece strip flashes a dot lime when its piece arrives and cools it to white.

use std::time::{Duration, Instant};

use gpui_kit::{
    App, Bounds, ElementId, Hsla, Pixels, Styled as _, Window, canvas, fill, point, px, size,
};

use crate::motion;

/// Paints one round dot of radius `r` centred at (`x`, `y`) of `o`.
pub fn paint_dot(window: &mut Window, o: gpui_kit::Point<Pixels>, x: f32, y: f32, r: f32, c: Hsla) {
    if c.a <= 0.001 || r <= 0. {
        return;
    }
    window.paint_quad(
        fill(
            Bounds::new(point(o.x + px(x - r), o.y + px(y - r)), size(px(2. * r), px(2. * r))),
            c,
        )
        .corner_radii(px(r)),
    );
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


/// A dot-matrix text of `text`, sized to fit; changes fade dot by dot. `id` keeps its memory.
pub fn dot_text(
    id: impl Into<ElementId>,
    text: &str,
    st: DotStyle,
    window: &mut Window,
    cx: &mut App,
) -> gpui_kit::Canvas<()> {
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
    let (was_lit, was_cols) = layout(&prev);
    let span = cols.max(if t < 1. { was_cols } else { 0 });
    let ease = motion::ease_out_cubic(t);
    let r = st.pitch * 0.36;
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            let at = |c: u16, r: u8| {
                (
                    (c as f32 + 0.5) * st.pitch,
                    (r as f32 + 0.5) * st.pitch,
                )
            };
            if let Some(off) = st.off {
                for col in 0..span {
                    for row in 0..7u8 {
                        if !now_lit.contains(&(col, row)) {
                            let (x, y) = at(col, row);
                            paint_dot(window, o, x, y, r, off);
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
                paint_dot(window, o, x, y, r, st.on.opacity(st.on.a * a));
            }
            if t < 1. {
                for &(col, row) in &was_lit {
                    if !now_lit.contains(&(col, row)) {
                        let (x, y) = at(col, row);
                        paint_dot(window, o, x, y, r, st.on.opacity(st.on.a * (1. - ease)));
                    }
                }
            }
        },
    )
    .w(px(cols as f32 * st.pitch))
    .h(px(7. * st.pitch))
    .flex_shrink_0()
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
pub fn dot_icon(icon: DotIcon, pitch: f32, c: Hsla) -> gpui_kit::Canvas<()> {
    let rows = icon.rows();
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            for (r, bits) in rows.iter().enumerate() {
                for k in 0..5u8 {
                    if bits & (1 << (4 - k)) != 0 {
                        let x = (k as f32 + 0.5) * pitch;
                        let y = (r as f32 + 0.5) * pitch;
                        paint_dot(window, o, x, y, pitch * 0.42, c);
                    }
                }
            }
        },
    )
    .size(px(5. * pitch))
    .flex_shrink_0()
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
    (0..n)
        .map(|i| (lit - i as f32).clamp(0., 1.))
        .collect()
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
) -> gpui_kit::Canvas<()> {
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
    let (rows, pitch) = (st.rows, st.pitch);
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            for (i, &share) in shares.iter().enumerate() {
                let (col, row) = (i / rows, i % rows);
                let x = (col as f32 + 0.5) * pitch;
                let y = (row as f32 + 0.5) * pitch;
                if share <= 0. {
                    paint_dot(window, o, x, y, pitch * 0.2, st.miss);
                    continue;
                }
                if share < 0.5 {
                    // Some of the cell's pieces are here: a dimmer, smaller dot, so a torrent
                    // that fetches pieces all over still shows how far it got.
                    let c = st.on.opacity(st.on.a * (0.3 + share));
                    paint_dot(window, o, x, y, pitch * 0.27, c);
                    continue;
                }
                let t = flash_t[i];
                let (c, r) = match st.flash {
                    Some(hot) if t < 1. => {
                        let e = motion::ease_out_cubic(t);
                        (
                            crate::theme::mix(st.on, hot, e),
                            pitch * (0.42 - 0.09 * e),
                        )
                    }
                    _ => (st.on, pitch * 0.33),
                };
                paint_dot(window, o, x, y, r, c);
            }
        },
    )
    .w(px(st.cols as f32 * pitch))
    .h(px(st.rows as f32 * pitch))
    .flex_shrink_0()
}

// ---- meters and small charts ---------------------------------------------------------------

pub fn meter(n: usize, pitch: f32, frac: f64, on: Hsla, miss: Hsla) -> gpui_kit::Canvas<()> {
    let lit = (frac.clamp(0., 1.) * n as f64).round() as usize;
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            for i in 0..n {
                let color = if i < lit { on } else { miss };
                paint_dot(
                    window,
                    bounds.origin,
                    (i as f32 + 0.5) * pitch,
                    pitch * 0.5,
                    pitch * 0.3,
                    color,
                );
            }
        },
    )
    .w(px(n as f32 * pitch))
    .h(px(pitch))
    .flex_shrink_0()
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
) -> gpui_kit::Canvas<()> {
    let gap = 1usize;
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            for k in 0..groups {
                let f = (copies - k as f32).clamp(0., 1.);
                let lit = (f * cols as f32).round() as usize;
                for y in 0..rows {
                    for x in 0..cols {
                        let cx = ((k * (cols + gap) + x) as f32 + 0.5) * pitch;
                        let cy = (y as f32 + 0.5) * pitch;
                        if x < lit {
                            paint_dot(window, o, cx, cy, pitch * 0.33, on);
                        } else {
                            paint_dot(window, o, cx, cy, pitch * 0.2, miss);
                        }
                    }
                }
            }
        },
    )
    .w(px((groups * (cols + gap) - gap) as f32 * pitch))
    .h(px(rows as f32 * pitch))
    .flex_shrink_0()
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
) -> gpui_kit::Canvas<()> {
    let n = heights.len();
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            for (x, h) in heights.iter().enumerate() {
                let lit = if *h > 0. {
                    ((h.clamp(0., 1.) * rows as f32).round() as usize).max(1)
                } else {
                    0
                };
                for y in 0..rows {
                    let cx = (x as f32 + 0.5) * pitch;
                    let cy = (y as f32 + 0.5) * pitch;
                    let c = if rows - y <= lit {
                        if Some(x) == hot {
                            on
                        } else {
                            on.opacity(on.a * 0.72)
                        }
                    } else {
                        off
                    };
                    paint_dot(window, o, cx, cy, pitch * 0.28, c);
                }
            }
        },
    )
    .w(px(n as f32 * pitch))
    .h(px(rows as f32 * pitch))
    .flex_shrink_0()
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
                        Bounds::new(
                            point(o.x + px(i as f32 * 17.), o.y),
                            size(px(13.), px(20.)),
                        ),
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
