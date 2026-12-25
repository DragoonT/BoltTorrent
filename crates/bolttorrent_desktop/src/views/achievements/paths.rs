//! How the awards stand in their window: the steps of one thing (10, 100, 1000 copies) are one path,
//! and paths that fill a line together share it, so no line has a hole at its end. Plain lists: how
//! they are drawn is `gallery`'s.

use crate::{
    api::{AwardState, Metric},
    i18n::L,
};

/// The awards for one thing, each a step further than the one before.
#[derive(Debug, Clone)]
pub struct Path<'a> {
    pub metric: Metric,
    pub steps: Vec<&'a AwardState>,
}

impl<'a> Path<'a> {
    /// The step being walked to; None: all are behind.
    pub fn next(&self) -> Option<usize> {
        self.steps.iter().position(|s| !s.earned())
    }

    pub fn earned(&self) -> usize {
        self.steps.iter().filter(|s| s.earned()).count()
    }

    /// How much of the way to step `i` from the one before it is done, 0 to 1.
    pub fn way(&self, i: usize) -> f32 {
        let s = self.steps[i];
        if s.earned() {
            return 1.;
        }
        if self.next() != Some(i) {
            return 0.;
        }
        let from = i.checked_sub(1).map_or(0, |i| self.steps[i].target);
        let whole = s.target.saturating_sub(from).max(1);
        (s.value.saturating_sub(from) as f64 / whole as f64).clamp(0., 1.) as f32
    }
}

/// The order of the paths; those that are to share a line find each other wherever they stand.
const ORDER: [Metric; 11] = [
    Metric::BestRatio,
    Metric::Copies,
    Metric::Uploaded,
    Metric::Streak,
    Metric::Downloads,
    Metric::Downloaded,
    Metric::AirUptime,
    Metric::Age,
    Metric::Nights,
    Metric::Peers,
    Metric::Rescued,
];

/// What the path is walked with.
pub fn title(m: Metric) -> &'static str {
    match m {
        Metric::BestRatio => L("Best ratio of one torrent", "Лучший рейтинг одной раздачи"),
        Metric::Copies => L("Copies given away", "Отданные копии"),
        Metric::Uploaded => L("Sent in all", "Отдано всего"),
        Metric::Streak => L("Days in a row with uploads", "Дни подряд с отдачей"),
        Metric::Downloads => L("Finished downloads", "Законченные загрузки"),
        Metric::Downloaded => L("Received in all", "Скачано всего"),
        Metric::AirUptime => L("VPN seeding without a drop", "Раздача через VPN без обрыва"),
        Metric::Age => L("Since the first day", "С первого дня"),
        Metric::Nights => L("Nights with uploads", "Ночи с отдачей"),
        Metric::Peers => L("Peers at once", "Пиры одновременно"),
        Metric::Rescued => L("Rare torrents saved", "Спасённые раздачи"),
        _ => "",
    }
}

/// The whole list: the paths, those that are one of a kind, and the secrets.
#[derive(Debug, Default)]
pub struct Sorted<'a> {
    pub paths: Vec<Path<'a>>,
    pub single: Vec<&'a AwardState>,
    pub secret: Vec<&'a AwardState>,
}

pub fn sort(list: &[AwardState]) -> Sorted<'_> {
    let mut out = Sorted::default();
    let of = |s: &AwardState| s.award.rule().metric;
    for m in ORDER {
        let mut steps: Vec<&AwardState> = list.iter().filter(|s| !s.secret() && of(s) == m).collect();
        steps.sort_by_key(|s| s.target);
        if steps.len() > 1 {
            out.paths.push(Path { metric: m, steps });
        }
    }
    let on_a_path = |s: &AwardState| out.paths.iter().any(|p| p.metric == of(s));
    out.single = list.iter().filter(|s| !s.secret() && !on_a_path(s)).collect();
    // Those found first, the newest of them first.
    out.secret = list.iter().filter(|s| s.secret()).collect();
    out.secret.sort_by_key(|s| std::cmp::Reverse(s.earned_unix));
    out
}

/// The path an award is a step of.
pub fn path_of<'a>(list: &'a [AwardState], s: &AwardState) -> Option<Path<'a>> {
    let metric = s.award.rule().metric;
    sort(list).paths.into_iter().find(|p| p.metric == metric && !s.secret())
}

/// The steps of a full line.
pub const LINE: usize = 6;

/// Puts paths of so many steps on lines: one alone, or those that make a full line of `LINE` steps
/// together, or (`twice`: there is the width) two of four. What is left has a line to itself.
pub fn pack(sizes: &[usize], twice: bool) -> Vec<Vec<usize>> {
    let mut left: Vec<usize> = (0..sizes.len()).collect();
    let mut lines = Vec::new();
    while !left.is_empty() {
        let first = left.remove(0);
        let n = sizes[first];
        let mate = (left.iter().position(|i| n + sizes[*i] == LINE))
            .or_else(|| left.iter().position(|i| twice && n == 4 && sizes[*i] == 4));
        // Two that stand alone in the end, and are short: together all the same.
        let mate = mate.or_else(|| {
            let short = left.iter().position(|i| n + sizes[*i] < LINE);
            short.filter(|_| left.len() == 1)
        });
        lines.push(std::iter::once(first).chain(mate.map(|at| left.remove(at))).collect());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::Award;

    fn state(award: Award, value: u64, earned: bool) -> AwardState {
        let r = award.rule();
        AwardState {
            award,
            group: r.group,
            tier: r.tier,
            unit: r.metric.unit(),
            value,
            target: r.target,
            earned_unix: earned.then_some(9),
            past: false,
            seen: true,
        }
    }

    /// Every award stands somewhere, and in one place only.
    #[test]
    fn every_award_has_its_place() {
        let list: Vec<AwardState> = Award::all().map(|a| state(a, 0, false)).collect();
        let s = sort(&list);
        let mut all: Vec<Award> = (s.paths.iter().flat_map(|p| p.steps.iter()))
            .chain(&s.single)
            .chain(&s.secret)
            .map(|s| s.award)
            .collect();
        assert_eq!(all.len(), list.len());
        all.sort_by_key(|a| *a as usize);
        all.dedup();
        assert_eq!(all.len(), list.len());
        for p in &s.paths {
            assert!(!title(p.metric).is_empty(), "{:?} has no name", p.metric);
            assert!(p.steps.is_sorted_by(|a, b| a.target < b.target), "{:?}", p.metric);
        }
        // The jackpot counts the same bytes as a path, and is a secret all the same.
        assert!(s.secret.iter().any(|s| s.award == Award::Jackpot));
    }

    /// No line ends with a hole: with Air and without its paths too.
    #[test]
    fn the_lines_are_full() {
        let list: Vec<AwardState> = Award::all().map(|a| state(a, 0, false)).collect();
        for air in [true, false] {
            let s = sort(&list);
            let sizes: Vec<usize> = (s.paths.iter())
                .filter(|p| air || p.metric != Metric::AirUptime)
                .map(|p| p.steps.len())
                .collect();
            let lines = pack(&sizes, true);
            let mut all: Vec<usize> = lines.concat();
            all.sort_unstable();
            assert_eq!(all, (0..sizes.len()).collect::<Vec<_>>());
            for line in &lines {
                let n: usize = line.iter().map(|i| sizes[*i]).sum();
                assert!([4, 6, 8].contains(&n) || line.len() == 1, "{air}: {line:?} of {sizes:?}");
            }
            assert!(lines.iter().filter(|l| l.len() == 1).count() <= 2, "{air}: {lines:?}");
            assert!(pack(&sizes, false).iter().all(|l| l.iter().map(|i| sizes[*i]).sum::<usize>() <= LINE));
        }
        assert_eq!(pack(&[], true), Vec::<Vec<usize>>::new());
    }

    #[test]
    fn the_way_to_the_next_step_is_counted_from_the_last_one() {
        let list = [
            state(Award::Copies10, 5_500, true),
            state(Award::Copies100, 5_500, false),
            state(Award::Copies1000, 5_500, false),
        ];
        let p = &sort(&list).paths[0];
        assert_eq!((p.next(), p.earned()), (Some(1), 1));
        assert_eq!((p.way(0), p.way(1), p.way(2)), (1., 0.5, 0.));
    }
}
