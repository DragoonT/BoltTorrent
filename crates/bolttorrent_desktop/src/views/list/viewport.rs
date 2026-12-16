//! Fixed-height torrent rows. Spacers keep the full extent for the existing scrollbar.
use gpui_kit::{Div, Pixels, Point, ScrollHandle, Styled, Window, div, point, px};
use std::ops::Range;

const OVERSCAN: usize = 6;

pub(crate) struct Rows {
    pub range: Range<usize>,
    n: usize,
    height: f32,
}

impl Rows {
    fn layout(n: usize, height: f32, top: f32, viewport: f32) -> Self {
        let top = top.clamp(0., (n as f32 * height - viewport).max(0.));
        let start = ((top / height).floor() as usize).saturating_sub(OVERSCAN);
        let end = (((top + viewport) / height).ceil() as usize + OVERSCAN).min(n);
        Self {
            range: start..end,
            n,
            height,
        }
    }

    pub fn new(scroll: &ScrollHandle, n: usize, height: f32, window: &Window) -> Self {
        let viewport = scroll.bounds().size.height.as_f32();
        let viewport = if viewport > 0. {
            viewport
        } else {
            window.viewport_size().height.as_f32()
        };
        Self::layout(n, height, -scroll.offset().y.as_f32(), viewport)
    }

    pub fn reveal(scroll: &ScrollHandle, i: usize, height: f32) {
        let mut offset = scroll.offset();
        let viewport = scroll.bounds().size.height.as_f32().max(height);
        let top = i as f32 * height;
        let y = (-offset.y.as_f32()).clamp((top + height - viewport).max(0.), top);
        offset.y = px(-y);
        scroll.set_offset(offset);
    }

    /// Under the start of row `i`, in the window: where its menu opens from the keyboard. The
    /// list's own edge for a row scrolled out of sight.
    pub fn under(scroll: &ScrollHandle, i: usize, height: f32) -> Point<Pixels> {
        let b = scroll.bounds();
        let y = b.top() + scroll.offset().y + px((i + 1) as f32 * height);
        point(b.left() + px(40.), y.max(b.top()).min(b.bottom()))
    }

    fn spacer(&self, n: usize) -> Option<Div> {
        (n > 0).then(|| div().flex_shrink_0().h(px(n as f32 * self.height)))
    }
    pub fn before(&self) -> Option<Div> {
        self.spacer(self.range.start)
    }
    pub fn after(&self) -> Option<Div> {
        self.spacer(self.n - self.range.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolling_work_depends_on_screen_height_not_library_size() {
        for n in [0, 3, 5_000, 20_000] {
            for h in [27., 34., 52., 68.] {
                for y in [0., 500., 20130., 5_000_000.] {
                    let v = Rows::layout(n, h, y, 780.);
                    assert!(v.range.len() <= (780. / h).ceil() as usize + 1 + 2 * OVERSCAN);
                    assert!(v.range.end <= n);
                    if y > n as f32 * h {
                        assert_eq!(v.range.end, n);
                    }
                }
            }
        }
    }
}
