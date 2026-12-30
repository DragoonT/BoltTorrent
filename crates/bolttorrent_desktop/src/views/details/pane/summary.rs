//! «Общее» as a summary (`layout::General::Summary`): what one looks for first in big figures, the speed
//! as a graph, the facts of the swarm beside them, and all the other figures under. With nothing
//! picked it is about all torrents together. `general` is the other way to say the same.

use super::general::{Bars, RATIO, check_line, pct, ratio_words};
use super::*;
use crate::theme::Words as _;
use crate::views::classic::{self, many::Sum, ui as cl};

/// Between the parts that stand side by side.
const BETWEEN: f32 = 28.;
/// What the pane's strip, its paddings and the words round a graph take of its height.
const FRAME_H: f32 = classic::STRIP_H + 28.;
const GRAPH_WORDS: f32 = 78.;

/// How wide the big figures, the graph and the facts are. What has no room beside the figures is None and
/// stands under them.
#[derive(Debug, PartialEq)]
struct Parts {
    sum: f32,
    graph: Option<f32>,
    facts: Option<f32>,
}

/// The least the figures, the graph and one column of facts are.
const SUM: f32 = 290.;
const GRAPH: f32 = 260.;
const COLUMN: f32 = 257.;
const COLUMNS: f32 = 2. * COLUMN + facts::BETWEEN;

/// The parts of a pane with `room` px for them, at 100 % text. Where one of the two has to go under, of a
/// torrent it is the graph: its peers and its ratio stay in sight, as they always were. `all`: of all
/// torrents it is the facts, for there the graph says more.
fn parts(room: f32, all: bool) -> Parts {
    let spare = room - SUM - GRAPH - COLUMNS - 2. * BETWEEN;
    if spare >= 0. {
        let (a, b) = ((spare * 0.2).min(90.), (spare * 0.35).min(180.));
        return Parts { sum: SUM + a, graph: Some(GRAPH + spare - a - b), facts: Some(COLUMNS + b) };
    }
    let spare = room - SUM - GRAPH - BETWEEN;
    if spare < 0. {
        return Parts { sum: room, graph: None, facts: None };
    }
    let sum = SUM + (spare * 0.35).min(110.);
    let rest = Some(room - sum - BETWEEN);
    match all {
        true => Parts { sum, graph: rest, facts: None },
        false => Parts { sum, graph: None, facts: rest },
    }
}

impl DetailsView {
    /// The parts for the pane as it is, and how high a graph in it may be with its words.
    fn summary_parts(&self, all: bool, window: &Window, cx: &Context<Self>) -> (Parts, f32) {
        let s = text_scale();
        let p = parts((self.pane_width(window, cx) - 32.) / s, all);
        let l = &self.model.read(cx).prefs.layout.classic;
        let under = !self.always_docked && l.pane == crate::layout::PaneDock::Bottom;
        let high = if under { l.pane_h - l.gap() - FRAME_H } else { 190. };
        let wide = |w: Option<f32>| w.map(|w| w * s);
        (Parts { sum: p.sum * s, graph: wide(p.graph), facts: wide(p.facts) }, high.clamp(150., 270.))
    }

    /// The parts as they stand: beside the figures what has room there, the others under them.
    fn summary(parts: &Parts, sum: Div, graph: AnyElement, facts: AnyElement, body: Div) -> Div {
        let mut row = div().flex().items_start().gap(px(BETWEEN)).child(sum.flex_shrink_0().w(px(parts.sum)).min_w_0());
        let mut under = Vec::new();
        for (w, part) in [(parts.graph, graph), (parts.facts, facts)] {
            match w {
                Some(w) => row = row.child(div().w(px(w)).flex_shrink_0().child(part)),
                None => under.push(part),
            }
        }
        body.child(row).children(under)
    }

    /// The facts in as many columns as fit where they stand.
    fn summary_facts(
        &self,
        parts: &Parts,
        mut groups: Vec<Vec<Fact>>,
        ratio_of: Option<&Torrent>,
        p: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // `grid` takes its own paddings off.
        let (w, cols) = match parts.facts {
            Some(w) => (w + 32., if w >= COLUMNS * text_scale() { 2 } else { 1 }),
            None => {
                let w = self.pane_width(window, cx);
                (w, facts::columns(w, text_scale()))
            }
        };
        let label = facts::label_w(&groups, window);
        if let Some(t) = ratio_of
            && let Some(f) = groups.iter_mut().flatten().find(|f| f.id == RATIO)
        {
            f.value = ratio_words(t, facts::value_w(w, cols, label) - 4., window);
        }
        facts::grid(groups, cols, label, w, p, window, cx)
    }

    pub(super) fn render_summary(
        &mut self,
        t: &Torrent,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (parts, high) = self.summary_parts(false, window, cx);
        let sum = self.sum_of(t, p, cx);

        // The speed: both ways now, and what went lately.
        let comes = t.kind == Kind::Intake && !t.finished;
        let color = if comes { p.blue } else { p.green };
        let chart = self.lately(t, color, high - GRAPH_WORDS, p).unwrap_or_else(|| {
            // The graph is of one way: what goes the other way now stands over it.
            let moves = t.down_bps + t.up_bps > 0;
            still(if moves { "" } else { L("Nothing moves now", "Сейчас ничего не передаётся") }, high - 28., p)
        });
        let graph = div()
            .col()
            .gap(px(8.))
            .child(
                div()
                    .row(14.)
                    .h(theme::fs(20.))
                    .child(title(L("Speed", "Скорость"), p))
                    .child(div().flex_1())
                    .children(flow("arrow-down", t.down_bps, p.blue, p.blue_text))
                    .children(flow("arrow-up", t.up_bps, p.green, p.green)),
            )
            .child(chart)
            .into_any_element();

        // The swarm, and what was given; the rest under everything.
        let [download, peers, place] = self.figures(t, p, cx);
        let given = |f: &Fact| f.id == "pane-sent" || f.id == RATIO;
        // How long it was given is said once it was.
        let said = |f: &Fact| f.id != "pane-seeding" || f.value != "—";
        let file = |f: &Fact| f.id == "pane-pieces-all" || f.id == "pane-hash";
        let mut sent: Vec<Fact> = download.into_iter().filter(given).collect();
        let (file, mut place): (Vec<Fact>, Vec<Fact>) = place.into_iter().partition(file);
        // How long it is given and since when, then where it lies.
        place.reverse();
        sent.extend(place.into_iter().filter(said));
        let facts = self.summary_facts(&parts, vec![peers, sent], Some(t), p, window, cx);
        let mut rest = vec![file];
        rest.extend(self.about(t));
        let (w, label) = (self.pane_width(window, cx), facts::label_w(&rest, window));
        let rest = facts::grid(rest, facts::columns(w, text_scale()), label, w, p, window, cx);

        let body = div().px(px(16.)).pt(px(14.)).pb(px(14.)).col().gap(px(14.));
        let body = self.notices(t, body, p, cx);
        Self::summary(&parts, sum, graph, facts, body)
            .child(div().h(px(1.)).bg(p.line))
            .child(rest)
            .child(self.render_about(t, p, window, cx))
            .children(self.comment_menu_layer(window, p, cx))
            .into_any_element()
    }

    /// The name, the state, how much is here in big figures, and the pieces under them.
    fn sum_of(&self, t: &Torrent, p: &Palette, cx: &Context<Self>) -> Div {
        let Bars { pieces, avail, copies, share } = self.bars(t, p, cx);
        let m = self.model.read(cx);
        let place = m.disk.places.get(&t.info_hash);
        let look = cl::look_of(t, p);
        let state = cl::state_text(t, &look, place);
        let state = match t.eta_secs.filter(|_| t.down_bps > 0) {
            Some(s) => Lf!("{state}, {left} left", "{state}, осталось {left}", left = m.time_left().text(s)),
            None => state,
        };
        let unknown = crate::present::share_unknown(t);
        let figure = if unknown { "—".to_owned() } else { pct(share) };
        let (number, sign) = match figure.strip_suffix(percent_sign()) {
            Some(n) => (n.to_owned(), "%"),
            None => (figure, ""),
        };
        let done = (!unknown).then(|| {
            Lf!("{a} of {b}", "{a} из {b}", a = bytes(t.progress_bytes), b = bytes(t.selected_bytes))
        });
        let bar = |h: f32, bar: AnyElement| {
            div().w_full().h(px(h)).rounded(theme::r(h.min(6.) / 2.)).overflow_hidden().child(bar)
        };
        div()
            .debug_selector(|| "pane-sum".into())
            .col()
            .child(
                div()
                    .id("pane-sum-name")
                    .truncate()
                    .text(14., 20.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(t.name.clone())
                    .tooltip(ui::tip(t.name.clone())),
            )
            .child(
                // A long state goes on in a second line, and its sign stands at the first.
                div()
                    .row(6.)
                    .items_start()
                    .mt(px(3.))
                    .line_height(theme::fs(20.))
                    .text_color(if t.state == StateName::Error { p.red } else { p.text_2 })
                    .child(
                        div()
                            .flex_shrink_0()
                            .h(theme::fs(20.))
                            .flex()
                            .items_center()
                            .child(theme::svg_icon_as(look.icon, 16., look.color, cl::solid(t))),
                    )
                    .child(div().min_w_0().child(state)),
            )
            .child(
                big(number, sign, p).mt(px(8.)).mb(px(10.)).children(done.map(|d| {
                    div().ml_auto().min_w_0().truncate().font_features(theme::tnum()).text_color(p.text_2).child(d)
                })),
            )
            .child(bar(10., pieces))
            .child(bar(4., avail).mt(px(4.)))
            .child(
                div()
                    .row(2.)
                    .mt(px(8.))
                    .text_color(p.text_3)
                    .child(L("Availability", "Доступность"))
                    .child(Explain::new("pane-avail", &[Term::Availability], p))
                    .child(div().flex_1())
                    .child(div().font_features(theme::tnum()).text_color(p.text).child(two(copies))),
            )
            .children(check_line(t, place, true, p).map(|l| div().mt(px(8.)).child(l)))
    }

    /// With nothing picked: what all torrents of the list come to.
    pub(super) fn render_all(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (parts, high) = self.summary_parts(true, window, cx);
        let m = self.model.read(cx);
        let list = m.list_torrents();
        let s = Sum::of(&list);
        let day: u64 = list.iter().map(|t| classic::table::day_sent(t)).sum();
        // The faster way is the big one.
        let up = s.up >= s.down;
        let now = speed(if up { s.up } else { s.down });
        let (number, unit) = match now.split_once('\u{a0}') {
            Some((n, u)) => (n.to_owned(), u.to_owned()),
            None => ("0".to_owned(), L("B/s", "Б/с").to_owned()),
        };
        let (icon, ink) = if up { ("arrow-up", p.green) } else { ("arrow-down", p.blue) };
        let other = match up {
            true => flow("arrow-down", s.down, p.blue, p.blue_text),
            false => flow("arrow-up", s.up, p.green, p.green),
        };
        let count = crate::i18n::count(s.n as u64, ["torrent", "torrents"], ["раздача", "раздачи", "раздач"]);
        let sum = div()
            .debug_selector(|| "pane-all".into())
            .col()
            .child(div().text(14., 20.).font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(L("All torrents", "Все раздачи")))
            .child(div().mt(px(3.)).text_color(p.text_2).child(format!("{count} · {}", bytes(s.size))))
            .child(
                div()
                    .row(6.)
                    .mt(px(8.))
                    .mb(px(10.))
                    .child(theme::svg_icon(icon, 24., if s.up + s.down > 0 { ink } else { p.text_3 }))
                    .child(big(number, &unit, p))
                    .children(other.map(|o| div().ml_auto().child(o))),
            )
            .child(div().text_color(p.text_3).child(L(
                "Select a torrent to see its details",
                "Выберите раздачу, чтобы увидеть подробности",
            )));

        let some = |n: u64| if n > 0 { bytes(n) } else { "—".to_owned() };
        let facts = vec![
            vec![
                Fact::new("pane-all-left", L("Left to download", "Осталось скачать"), some(s.left)),
                Fact::new("pane-all-got", L("Received", "Скачано"), some(s.received)),
                Fact::new("pane-all-conns", L("Connections", "Соединения"), classic::grouped(s.peers)),
            ],
            vec![
                Fact::new("pane-all-sent", L("Sent", "Отдано"), some(s.sent)),
                Fact::new("pane-all-day", L("Sent in 24 hours", "Отдано за сутки"), some(day)),
                Fact::new("pane-all-ratio", L("Ratio", "Рейтинг"), two(s.ratio())),
            ],
        ];
        let facts = self.summary_facts(&parts, facts, None, p, window, cx);
        let graph = self.speed_graph(p, window, cx).h(px(high)).into_any_element();
        let body = div().px(px(16.)).pt(px(14.)).pb(px(14.)).col().gap(px(14.));
        Self::summary(&parts, sum, graph, facts, body).into_any_element()
    }
}

fn title(text: &'static str, p: &Palette) -> Div {
    div().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(text)
}

/// The first figure of the pane with what it is measured in.
fn big(number: String, unit: &str, p: &Palette) -> Div {
    div()
        .rest()
        .flex()
        .items_baseline()
        .gap(px(5.))
        .whitespace_nowrap()
        .child(
            div()
                .flex_shrink_0()
                .font_family(theme::font_display())
                .font_features(theme::tnum())
                .font_weight(FontWeight::SEMIBOLD)
                .text(34., 38.)
                .text_color(p.text)
                .child(number),
        )
        .child(div().flex_shrink_0().text(16., 20.).text_color(p.text_3).child(unit.to_owned()))
}

/// How fast it goes one way; nothing where it stands.
fn flow(icon: &'static str, bps: u64, fill: Hsla, ink: Hsla) -> Option<Div> {
    (bps > 0).then(|| {
        div()
            .row(4.)
            .flex_shrink_0()
            .font_features(theme::tnum())
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .child(theme::svg_icon(icon, 12., fill))
            .child(speed(bps))
    })
}

/// In place of a graph with nothing in it.
fn still(text: &'static str, high: f32, p: &Palette) -> AnyElement {
    div()
        .debug_selector(|| "pane-still".into())
        .h(px(high))
        .rounded(theme::r(8.))
        .bg(p.raise)
        .middle()
        .text_color(p.text_3)
        .child(text)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_fill_the_pane_and_none_is_squeezed() {
        for room in [300., 480., 577., 578., 800., 1145., 1146., 1176., 1534., 2400.] {
            for all in [false, true] {
                let p = parts(room, all);
                let beside = [p.graph, p.facts].into_iter().flatten();
                let sum = p.sum + beside.map(|w| w + BETWEEN).sum::<f32>();
                assert!((sum - room).abs() < 0.01, "{room}: {p:?}");
                assert!(p.graph.is_none_or(|w| w >= GRAPH) && p.facts.is_none_or(|w| w >= COLUMN), "{room}: {p:?}");
            }
        }
        // The pane of a window as wide as the program opens has all three side by side.
        let pane = |vw: f32| vw - 214. - 8. - 32.;
        let p = parts(pane(1430.), false);
        assert!(p.graph.is_some() && p.facts.is_some_and(|w| w >= COLUMNS));
        // In the smallest one the peers and the ratio stay in sight, and of all torrents the graph.
        let (one, all) = (parts(pane(960.), false), parts(pane(960.), true));
        assert!(one.graph.is_none() && one.facts.is_some());
        assert!(all.graph.is_some() && all.facts.is_none());
        assert_eq!(parts(448., false), Parts { sum: 448., graph: None, facts: None });
    }
}
