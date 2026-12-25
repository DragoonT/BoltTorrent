//! How many pixels a byte is in the chart. What was sent stands over the line and what was received
//! hangs under it, both on one scale, so a small download looks small.
//!
//! One day that is many times the others would flatten all of them. Such a column is cut: up to its
//! `knee` a half goes by the common scale, and what is past it is pressed into a short piece over
//! a visible gap. The labels at the side say where the cut is and how far the column really goes.

/// The least height of the piece past the cut, px, and of the whole piece.
const PAST_LEAST: f32 = 14.;
pub const PAST: f32 = 34.;
/// A column is far past the others from here on: this many times the next one.
const FAR: f64 = 2.5;
/// The room over the highest column that is not cut, as a share of it.
const AIR: f64 = 1.12;
/// This many columns are left to compare with, or nothing is cut.
const OTHERS: usize = 4;

/// One direction of the chart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Half {
    /// The busiest column.
    pub top: f64,
    /// The common scale goes up to here; the same as `top` where nothing is cut.
    pub knee: f64,
}

impl Half {
    pub fn cut(&self) -> bool {
        self.top > self.knee
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scale {
    pub up: Half,
    pub down: Half,
    /// Pixels a byte, and the height of all.
    k: f64,
    h: f32,
}

impl Scale {
    /// `values`: sent and received by each column; `h`: the height of both halves together.
    pub fn of(values: &[(f64, f64)], h: f32) -> Scale {
        let top = |of: fn(&(f64, f64)) -> f64| values.iter().map(of).fold(0., f64::max);
        let (up, down) = (top(|v| v.0), top(|v| v.1));
        let knee = knee(values);
        let half = |top: f64, of: fn(&(f64, f64)) -> f64| {
            let Some(knee) = knee.filter(|knee| top > *knee) else {
                return Half { top, knee: top };
            };
            // Up to its own busiest column that is not cut, but never so little that the cut
            // columns are only a stump.
            let own = values.iter().map(of).filter(|v| *v <= knee).fold(0., f64::max) * AIR;
            Half { top, knee: own.clamp(knee * 0.3, knee) }
        };
        let (up, down) = (half(up, |v| v.0), half(down, |v| v.1));
        let past = [up, down].iter().filter(|h| h.cut()).count() as f32 * PAST;
        let all = up.knee + down.knee;
        let k = if all > 0. { f64::from(h - past) / all } else { 0. };
        Scale { up, down, k, h }
    }

    fn tall(&self, half: Half, v: f64) -> f32 {
        let whole = (v.min(half.knee) * self.k) as f32;
        if v <= half.knee || !half.cut() {
            return whole;
        }
        let share = ((v - half.knee) / (half.top - half.knee)).clamp(0., 1.) as f32;
        whole + PAST_LEAST + (PAST - PAST_LEAST) * share
    }

    /// How high `v` stands over the line, px.
    pub fn over(&self, v: f64) -> f32 {
        self.tall(self.up, v)
    }

    /// How far `v` hangs under it.
    pub fn under(&self, v: f64) -> f32 {
        self.tall(self.down, v)
    }

    /// Where the line stands, px from the top: at the bottom when nothing hangs under it.
    pub fn line(&self) -> f32 {
        if self.up.top + self.down.top <= 0. {
            self.h
        } else {
            self.over(self.up.top)
        }
    }

    pub fn cut(&self) -> bool {
        self.up.cut() || self.down.cut()
    }
}

/// From where on columns are cut; None: they are of one kind.
fn knee(values: &[(f64, f64)]) -> Option<f64> {
    let mut all: Vec<f64> = (values.iter().flat_map(|v| [v.0, v.1])).filter(|v| *v > 0.).collect();
    all.sort_unstable_by(|a, b| b.total_cmp(a));
    // One column in eight, sent and received apart, may be out of the common.
    let most = (values.len() / 4).max(1).min(all.len().saturating_sub(OTHERS));
    (1..=most)
        .map(|m| (all[m - 1] / all[m], all[m]))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(far, _)| *far >= FAR)
        .map(|(_, next)| next * AIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f32 = 196.;

    /// Even days share one scale, and the line splits the height by what the two have.
    #[test]
    fn even_days_are_drawn_as_they_are() {
        let s = Scale::of(&[(300., 100.), (150., 60.), (200., 90.), (280., 0.)], H);
        assert!(!s.cut());
        assert_eq!(s.line(), H * 0.75);
        assert_eq!((s.over(300.), s.under(100.)), (H * 0.75, H * 0.25));
        assert_eq!(s.over(150.), s.over(300.) / 2.);
        // Nothing at all, and one direction alone: the line lies at the bottom.
        assert_eq!(Scale::of(&[], H).line(), H);
        assert_eq!(Scale::of(&[(0., 0.); 5], H).line(), H);
        assert_eq!(Scale::of(&[(5., 0.), (3., 0.)], H).line(), H);
    }

    /// The owner's December: 155 GB sent and 251 received on one day, where the others have
    /// 30. The days are readable again, the big ones are cut and still in their order.
    #[test]
    fn a_day_out_of_the_common_is_cut() {
        let days = [
            (1., 0.), (28., 0.), (14., 123.), (5., 0.), (9., 0.), (24., 0.), (36., 0.), (33., 0.), (34., 0.),
            (155., 251.), (31., 0.), (16., 0.), (21., 0.), (11., 7.), (35., 0.), (4., 0.), (32., 0.), (33., 0.),
        ];
        let s = Scale::of(&days, H);
        assert!(s.up.cut() && s.down.cut());
        let flat = 36. / (155. + 251.) * H as f64;
        assert!(f64::from(s.over(36.)) > 3. * flat, "{} instead of {flat}", s.over(36.));
        assert!(s.over(155.) > s.over(36.) + PAST_LEAST);
        assert!(s.under(251.) > s.under(123.) && s.under(123.) > s.under(7.));
        let all = s.over(155.) + s.under(251.);
        assert!((all - H).abs() < 0.01, "they fill the height: {all}");
        // The same pixels a byte on both sides of the line.
        assert!((s.over(7.) - s.under(7.)).abs() < 0.01);
    }

    #[test]
    fn a_few_days_are_not_compared() {
        // Three days have no custom to be out of.
        assert!(!Scale::of(&[(500., 0.), (3., 0.), (2., 0.)], H).cut());
        // A steady growth has no gap to cut at.
        let grows: Vec<_> = (0..20).map(|i| (1.4_f64.powi(i), 0.)).collect();
        assert!(!Scale::of(&grows, H).cut());
        // Half of the days are big: that is the custom.
        let half: Vec<_> = (0..20).map(|i| (if i % 2 == 0 { 100. } else { 3. }, 0.)).collect();
        assert!(!Scale::of(&half, H).cut());
    }
}
