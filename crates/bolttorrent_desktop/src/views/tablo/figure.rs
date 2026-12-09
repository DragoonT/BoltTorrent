//! The numbers of Tablo: Inter Display with tabular figures and the unit small beside them on
//! the same baseline. When a number changes, every character that changed ticks: the new one
//! slides in from a third of its height below (from above when the number fell) and fades in,
//! while the old one leaves the other way.

use std::time::{Duration, Instant};

use gpui_kit::{
    App, Div, ElementId, FontWeight, Hsla, ParentElement as _, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};

use crate::{motion, theme};

/// A digit's tick: a small thing on screen moving into a new place.
const TICK: Duration = motion::MOVE;

/// Where the baseline sits above the bottom of a line box as tall as the type: Inter's
/// ascender and descender (0.969 and 0.241 of the size) centred in the box.
const BASE: f32 = 0.136;

/// The text a figure showed before, when it changed and which way, kept between frames.
struct Tick {
    text: String,
    prev: String,
    at: Instant,
    rise: bool,
}

/// A figure's text as a number, to tell which way it moved: "8,3" and "8.3" alike, "1:05"
/// as 105 (still ordered).
fn value(s: &str) -> Option<f64> {
    let t: String = s
        .chars()
        .filter_map(|c| match c {
            '0'..='9' | '.' => Some(c),
            ',' => Some('.'),
            _ => None,
        })
        .collect();
    t.parse().ok()
}

/// The characters of `now`, each with the one that stood in its place in `before` (matched
/// from the right, so the units stay the units when a number grows a digit).
fn places(before: &str, now: &str) -> Vec<(char, Option<char>)> {
    let old: Vec<char> = before.chars().collect();
    let new: Vec<char> = now.chars().collect();
    new.iter()
        .enumerate()
        .map(|(i, &c)| {
            let from_right = new.len() - i;
            (c, old.len().checked_sub(from_right).map(|j| old[j]))
        })
        .collect()
}

/// A number in Inter Display SemiBold, `size` px, its line box as tall as the type. `id` keeps
/// what it showed last, for the tick.
pub fn figure(
    id: impl Into<ElementId>,
    text: &str,
    size: f32,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let tick = motion::d(TICK);
    // A figure that first shows is simply there: nothing ticks on the first frame.
    let state = window.use_keyed_state(id, cx, |_, _| Tick {
        text: text.to_owned(),
        prev: text.to_owned(),
        at: Instant::now() - tick,
        rise: true,
    });
    if state.read(cx).text != text {
        state.update(cx, |s, _| {
            s.rise = match (value(&s.text), value(text)) {
                (Some(a), Some(b)) => b >= a,
                _ => true,
            };
            s.prev = std::mem::replace(&mut s.text, text.to_owned());
            s.at = Instant::now();
        });
    }
    let (prev, rise, t) = {
        let s = state.read(cx);
        let t = (s.at.elapsed().as_secs_f32() / tick.as_secs_f32()).min(1.);
        (s.prev.clone(), s.rise, t)
    };
    let t = if cx.reduce_motion() { 1. } else { t };
    if t < 1. {
        window.request_animation_frame();
    }
    // The new digit comes in and the old one goes: both ease out.
    let e = motion::ease_out(t);
    let shift = (size * 0.32).round() * if rise { 1. } else { -1. };

    let mut row = div()
        .flex()
        .flex_shrink_0()
        .font_family(theme::font_display())
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(theme::fs(size))
        .line_height(theme::fs(size))
        .text_color(color)
        .whitespace_nowrap();
    for (c, was) in places(&prev, text) {
        let glyph = SharedString::from(c.to_string());
        if t >= 1. || was == Some(c) {
            row = row.child(div().child(glyph));
            continue;
        }
        row = row.child(
            div()
                .relative()
                .child(
                    div()
                        .relative()
                        .top(px(shift * (1. - e)))
                        .opacity(e)
                        .child(glyph),
                )
                .when_some(was, |d, w| {
                    d.child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(-shift * e))
                            .opacity(1. - e)
                            .child(SharedString::from(w.to_string())),
                    )
                }),
        );
    }
    row
}

/// A figure `size` px high with its unit beside it: `unit_size` px, medium, in `color`, on the
/// figure's baseline. A sign (× or %) is half the figure's size and closer, so it reads as part
/// of the number. An empty unit leaves the figure alone.
pub fn with_unit(
    figure: Div,
    size: f32,
    unit: impl Into<SharedString>,
    unit_size: f32,
    color: Hsla,
) -> Div {
    let unit: SharedString = unit.into();
    let sign = matches!(unit.as_ref(), "×" | "%");
    let (us, gap) = if sign {
        (
            (size * 0.5).round().max(unit_size),
            (size * 0.05).round().max(2.),
        )
    } else {
        (unit_size, (size * 0.13).round().max(3.))
    };
    div()
        .flex()
        .items_end()
        .flex_shrink_0()
        .child(figure)
        .when(!unit.is_empty(), |d| {
            d.child(
                div()
                    .ml(px(gap))
                    .mb(px((BASE * (size - us)).round()))
                    .text_size(theme::fs(us))
                    .line_height(theme::fs(us))
                    .font_weight(if sign {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(color)
                    .whitespace_nowrap()
                    .child(unit),
            )
        })
}

/// "3.6×" as ("3.6", "×") and "64 %" as ("64", "%"): the sign goes beside the figure as its
/// unit.
pub fn split_sign(s: &str) -> (String, String) {
    for sign in ['×', '%'] {
        if let Some(n) = s.strip_suffix(sign) {
            return (n.trim_end().to_owned(), sign.to_string());
        }
    }
    (s.to_owned(), String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_both_decimal_marks() {
        assert_eq!(value("8,3"), Some(8.3));
        assert_eq!(value("8.3"), Some(8.3));
        assert_eq!(value("1:05"), Some(105.));
        assert_eq!(value("-"), None);
    }

    #[test]
    fn places_match_from_the_right() {
        assert_eq!(
            places("9,8", "10,2"),
            vec![
                ('1', None),
                ('0', Some('9')),
                (',', Some(',')),
                ('2', Some('8'))
            ]
        );
        assert_eq!(places("12", "7"), vec![('7', Some('2'))]);
        assert_eq!(places("", "5"), vec![('5', None)]);
    }

    #[test]
    fn signs_split_off_as_units() {
        assert_eq!(split_sign("3,6×"), ("3,6".into(), "×".into()));
        assert_eq!(split_sign("64 %"), ("64".into(), "%".into()));
        assert_eq!(split_sign("64%"), ("64".into(), "%".into()));
        assert_eq!(split_sign("—"), ("—".into(), String::new()));
    }
}
