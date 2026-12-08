//! The map of pieces we have, in Tablo's dots: the torrent's pieces laid out like a page, a lit
//! dot where its share of pieces is here, a faint one where it is missing, and the count under it.

use gpui_kit::{
    AnyElement, Bounds, Hsla, IntoElement, ParentElement as _, Pixels, Styled as _, canvas, div,
    px,
};

use crate::{
    api::Haves,
    i18n::{L, Lang, lang},
    theme::Palette,
    views::dots,
};

use super::ui::note;

/// Columns and rows of the map.
const COLS: usize = 52;
const ROWS: usize = 5;
/// Height of a row of dots.
const ROW_H: f32 = 9.;

/// How many pieces are present.
pub fn present(h: &Haves) -> u32 {
    (0..h.pieces).filter(|&i| h.has(i)).count() as u32
}

/// The map (white dots; `_k` stays for a tab colour if one comes back), or the note that it
/// comes after the check.
pub fn piece_map(haves: Option<&Haves>, failed: bool, _k: Hsla, p: &Palette) -> AnyElement {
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
    let cells = haves.map_or_else(|| vec![0.; COLS * ROWS], |h| dots::cells_of(h, COLS * ROWS));
    let (on, miss) = (p.text, p.piece_miss);
    let map = canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, _| {
            let o = bounds.origin;
            let pitch = bounds.size.width.as_f32() / COLS as f32;
            for (i, c) in cells.iter().enumerate() {
                let (row, col) = (i / COLS, i % COLS);
                let x = (col as f32 + 0.5) * pitch;
                let y = (row as f32 + 0.5) * ROW_H;
                if *c >= 0.5 {
                    dots::paint_dot(window, o, x, y, ROW_H * 0.33, on);
                } else if *c > 0. {
                    dots::paint_dot(window, o, x, y, ROW_H * 0.3, on.opacity(0.45));
                } else {
                    dots::paint_dot(window, o, x, y, ROW_H * 0.2, miss);
                }
            }
        },
    )
    .w_full()
    .h(px(ROWS as f32 * ROW_H));
    let mut col = div().w_full().child(map);
    if let Some(h) = haves {
        let (n, all) = (present(h), h.pieces);
        let pct = if all > 0 {
            (n as f64 / all as f64) * 100.
        } else {
            0.
        };
        col = col.child(
            div()
                .mt(px(8.))
                .font_family(crate::theme::font_mono())
                .text_size(px(11.))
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
    fn present_counts_the_bits() {
        // 1110_0101 1 → pieces 0..3, 5, 7..9
        let h = Haves {
            bits: vec![0b1110_0101, 0b1000_0000],
            pieces: 9,
        };
        assert_eq!(present(&h), 6);
        let none = Haves {
            bits: vec![0],
            pieces: 4,
        };
        assert_eq!(present(&none), 0);
    }
}
