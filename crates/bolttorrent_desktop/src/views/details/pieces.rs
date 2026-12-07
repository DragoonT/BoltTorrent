//! The map of pieces we have (components/Pieces.tsx): runs of present pieces painted over the
//! missing colour, the way rqbit's PiecesCanvas draws them, and the count under it.

use gpui_kit::{
    AnyElement, Bounds, Corners, Hsla, IntoElement, ParentElement as _, Styled as _, canvas, div,
    fill, point, px, size,
};

use crate::{
    api::Haves,
    i18n::{L, Lang, lang},
    theme::Palette,
};

use super::ui::note;

const HEIGHT: f32 = 10.;
const RADIUS: f32 = 5.;

/// How many pieces are present.
pub fn present(h: &Haves) -> u32 {
    (0..h.pieces).filter(|&i| h.has(i)).count() as u32
}

/// The runs of present pieces as (first, end) piece numbers, end not included.
pub fn runs(h: &Haves) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut run: Option<u32> = None;
    for i in 0..=h.pieces {
        let on = i < h.pieces && h.has(i);
        match (on, run) {
            (true, None) => run = Some(i),
            (false, Some(r)) => {
                out.push((r, i));
                run = None;
            }
            _ => {}
        }
    }
    out
}

/// How much of each device pixel column the present pieces cover, 0..1, the way the React
/// canvas draws them: each run from `first * step`, at least one CSS pixel wide, edges
/// anti-aliased. `width` is in logical pixels, `scale` device pixels per logical one.
pub fn coverage(spans: &[(u32, u32)], pieces: u32, width: f32, scale: f32) -> Vec<f32> {
    let n = (width * scale).round().max(0.) as usize;
    let mut cov = vec![0f32; n];
    if pieces == 0 || n == 0 {
        return cov;
    }
    let step = width * scale / pieces as f32;
    for &(a, b) in spans {
        let x0 = a as f32 * step;
        let x1 = (b as f32 * step).max(x0 + scale);
        let (first, end) = (x0.floor() as usize, (x1.ceil() as usize).min(n));
        for (c, v) in cov.iter_mut().enumerate().take(end).skip(first) {
            let cf = c as f32;
            *v += (x1.min(cf + 1.) - x0.max(cf)).max(0.);
        }
    }
    for v in &mut cov {
        *v = v.min(1.);
    }
    cov
}

/// The map in the tab colour `k`, or the note that it comes after the check.
pub fn piece_map(haves: Option<&Haves>, failed: bool, k: Hsla, p: &Palette) -> AnyElement {
    if failed && haves.is_none() {
        return note(
            L(
                "The piece map appears once the files are checked.",
                "Карта кусков появится после проверки файлов.",
            ),
            p,
        )
        .mt_0()
        .into_any_element();
    }
    let miss = p.piece_miss;
    let (pieces, spans) = match haves {
        Some(h) => (h.pieces, runs(h)),
        None => (0, Vec::new()),
    };
    let map = canvas(
        |_, _, _| (),
        move |bounds: Bounds<gpui_kit::Pixels>, (), window, _| {
            let w = bounds.size.width.as_f32();
            let o = bounds.origin;
            window.paint_quad(fill(bounds, miss).corner_radii(px(RADIUS)));
            if pieces == 0 || w <= 0. {
                return;
            }
            let scale = window.scale_factor().max(0.5);
            let cols = coverage(&spans, pieces, w, scale);
            let dx = 1. / scale;
            let last = cols.len();
            let mut c = 0;
            while c < last {
                let a = cols[c];
                // Columns of the same shade go as one quad.
                let mut e = c + 1;
                while e < last && (cols[e] - a).abs() < 1. / 64. {
                    e += 1;
                }
                if a > 1. / 128. {
                    let left = if c == 0 { px(RADIUS) } else { px(0.) };
                    let right = if e == last { px(RADIUS) } else { px(0.) };
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(o.x + px(c as f32 * dx), o.y),
                                size(px((e - c) as f32 * dx), px(HEIGHT)),
                            ),
                            k.opacity(a),
                        )
                        .corner_radii(Corners {
                            top_left: left,
                            bottom_left: left,
                            top_right: right,
                            bottom_right: right,
                        }),
                    );
                }
                c = e;
            }
        },
    )
    .w_full()
    .h(px(HEIGHT));
    let mut col = div().w_full().child(
        div()
            .w_full()
            .rounded(px(RADIUS))
            .border_1()
            .border_color(p.line)
            .overflow_hidden()
            .child(map),
    );
    if let Some(h) = haves {
        let (n, all) = (present(h), h.pieces);
        let pct = if all > 0 {
            (n as f64 / all as f64) * 100.
        } else {
            0.
        };
        col = col.child(
            div()
                .mt(px(6.))
                .text_size(px(11.5))
                .text_color(p.text_3)
                .child(match lang() {
                    Lang::En => format!("{pct:.1}% · {n} of {all} pieces present"),
                    Lang::Ru => format!("{pct:.1}% · {n} из {all} кусков"),
                }),
        );
    }
    col.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_follow_the_bits() {
        // 1110_0101 1 → pieces 0..3, 5, 7..9
        let h = Haves {
            bits: vec![0b1110_0101, 0b1000_0000],
            pieces: 9,
        };
        assert_eq!(runs(&h), vec![(0, 3), (5, 6), (7, 9)]);
        assert_eq!(present(&h), 6);
        let none = Haves {
            bits: vec![0],
            pieces: 4,
        };
        assert!(runs(&none).is_empty());
        // 4 pieces over 8 px: piece 1 present covers columns 2 and 3 fully.
        let c = coverage(&[(1, 2)], 4, 8., 1.);
        assert_eq!(c, vec![0., 0., 1., 1., 0., 0., 0., 0.]);
        // A gap of a tenth of a pixel leaves that column a little lighter.
        let c = coverage(&[(0, 15), (16, 30)], 30, 3., 1.);
        assert!(c[1] > 0.85 && c[1] < 0.95, "{c:?}");
        // A lone piece still shows one pixel's worth.
        let c = coverage(&[(5, 6)], 1000, 10., 1.);
        assert!((c.iter().sum::<f32>() - 1.).abs() < 1e-4, "{c:?}");
    }
}
