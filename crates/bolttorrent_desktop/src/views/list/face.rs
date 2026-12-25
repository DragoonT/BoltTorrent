//! The face of a torrent in its row (round 44): what is in it as a drawn picture on a small tile, its
//! state as a sign at the tile's corner. The tile of one that moves data has the accent, as the dot of
//! «Sharing» in the details; the others are grey, so what moves is seen at once in a list that stands.

use gpui_kit::{
    AnyElement, Hsla, IntoElement as _, ParentElement as _, Styled as _, div, px,
};

use crate::{
    api::{StateName, Torrent},
    present::content_glyph,
    theme::{self, Palette, TINT, Words as _},
    views::tablo::torrent_icon,
};

/// The width of the tile in a row `row_h` high.
pub(super) fn tile(row_h: f32) -> f32 {
    // Whole device pixels at every usual scale.
    ((row_h * 0.6 / 4.).round() * 4.).clamp(28., 44.)
}

/// The sign at the corner stands out of the tile by this much.
const OUT: f32 = 5.;
const SIGN: f32 = 16.;
/// The ring of the row's own ground around it.
const RING: f32 = 2.;

/// Whether it moves data, or its files are read or moved.
pub(super) fn moves(t: &Torrent) -> bool {
    match t.state {
        StateName::Seeding => t.up_bps > 0,
        StateName::Downloading => t.down_bps > 0 || t.up_bps > 0,
        s => s.on_files() && !t.check_waits(),
    }
}

/// The face `side` wide on `ground`, the row's own colour. `sign` stands in the place of the state
/// (what troubles the torrent).
pub(super) fn face(t: &Torrent, side: f32, ground: Hsla, sign: Option<AnyElement>, p: &Palette) -> gpui_kit::Div {
    let (runs, bad) = (moves(t), t.state == StateName::Error);
    let stands = matches!(t.state, StateName::Paused | StateName::Queued | StateName::Done);
    let (tile, ink) = if bad {
        (p.red.opacity(TINT), p.red)
    } else if runs {
        (p.k.opacity(if p.dark { TINT } else { 0.2 }), p.k_text())
    } else {
        (p.raise_2, if stands { p.text_3 } else { p.text_2 })
    };
    let state = match sign {
        Some(sign) => sign,
        None => {
            let ink = if bad {
                p.red
            } else if runs {
                p.k_text()
            } else {
                p.text_3
            };
            torrent_icon(t, SIGN, ink).into_any_element()
        }
    };
    let picture = if side >= 36. { 20. } else { 16. };
    div()
        .relative()
        .flex_shrink_0()
        .size(px(side))
        .child(
            div()
                .size_full()
                .middle()
                .rounded(theme::r(10.))
                .bg(tile)
                .child(theme::icon(content_glyph(t.content), picture, ink)),
        )
        .child(
            div()
                .absolute()
                .right(px(-OUT - RING))
                .bottom(px(-OUT - RING))
                .size(px(SIGN + 2. * RING))
                .middle()
                .rounded_full()
                .bg(ground)
                .child(state),
        )
}
