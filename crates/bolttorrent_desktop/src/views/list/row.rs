//! The rows view (`Row` of List.tsx, Tablo; round 44): the view for few torrents, where each has a face.
//! A line is, from the left: the face (`face.rs`: what is in it, its state), the name with its rank and
//! tags over a line of facts (`facts.rs`), the strip (the road to the next milestone with the last day
//! growing from it, `bar::strip`), the figure with what it is of, and what goes on now over how it was
//! lately. What comes under the pointer is no part of it: `over.rs` lays it over the row, so that the
//! hand moves through the list without the list being drawn anew.
//!
//! A narrow list gives way in this order: the strip gets shorter, the facts go one by one, the strip goes
//! (its way is said by the facts), the face becomes the sign of the state alone; the name is cut last.

use std::collections::HashSet;

use gpui_kit::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Kind, StateName, Torrent},
    format::{bytes, percent, ratio},
    i18n::{L, Lf},
    present::{Tone, copies, line, share_unknown, tone},
    theme::{self, Palette, Words as _, glyph},
    views::{health_mark::sign, tablo::torrent_icon},
};

use super::{
    Frame, ListView, Shown,
    bar, face,
    facts::{self, Ink, Side, Story},
    menu::{RowAct, pause_label, playable},
    queue_drag::QueueList as _,
    sort::{rests, share_of, starts},
    ui::{
        Variant, button, icon_button, mix_over, quiet_icon, state_pill, tag_pill, text_width, tip,
    },
};

/// The look of a row or table line from its marks, in the order app.css settles them.
pub(super) struct Marks {
    pub selected: bool,
    pub picked: bool,
    pub hl: bool,
    pub dim: bool,
}

impl Marks {
    /// The colour a row lies on: the panel's, a shade lighter where it is selected, tinted where it is
    /// picked or in the chosen stretch of the chart. A selection and a pick land at once: rows are
    /// picked all day long.
    pub fn ground(&self, p: &Palette) -> Hsla {
        if self.picked {
            mix_over(p.k, p.bg_2, 0.11)
        } else if self.hl {
            mix_over(p.k, p.bg_2, 0.08)
        } else if self.selected {
            p.menu
        } else {
            p.bg_2
        }
    }
}

impl ListView {
    /// Click, double click and the right-click menu of a row or a table line. What is under the
    /// pointer `over.rs` tells.
    pub(super) fn row_events(
        &self,
        el: Stateful<gpui_kit::Div>,
        hash: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui_kit::Div> {
        let (h1, h2) = (hash.to_owned(), hash.to_owned());
        let el = el.debug_selector(|| format!("torrent-row-{hash}"));
        el.on_click(cx.listener(move |this, ev, window, cx| this.click_row(&h1, ev, window, cx)))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                this.kbd = false;
                this.select(Some(h2.clone()), cx);
                // The ground of the list has a menu too.
                cx.stop_propagation();
                this.open_row_menu(h2.clone(), ev.position, window, cx);
                // The list around the row takes the focus on any mouse down unless told not
                // to: the menu keeps it, so ↑ ↓ Enter Esc work in the menu.
                window.prevent_default();
            }),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_rows(
        &mut self,
        f: &Frame,
        picked: &HashSet<&str>,
        extra: Option<AnyElement>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut list = div()
            .id("list-scroll")
            .debug_selector(|| "list-scroll".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .flex()
            .flex_col();
        let n = f.rows.len();
        let row_h = super::row_height();
        let shown = super::viewport::Rows::new(&self.scroll, n, row_h, window);
        self.ask_lately(&f.rows[shown.range.clone()], cx);
        let told: Vec<Told> = {
            let given = self.model.read(cx).given.clone();
            f.rows[shown.range.clone()].iter().map(|t| self.tell(t, f, &given)).collect()
        };
        // One plan for every row, so the figures stand in columns.
        let plan = self.plan_rows(&f.rows[shown.range.clone()], &told, window);
        self.plan = plan;
        self.shown.clear();
        list = list.children(shown.before());
        for (i, told) in shown.range.clone().zip(&told) {
            let t = f.rows[i];
            let share = f.shares.as_ref().and_then(|s| s.get(&t.info_hash));
            let marks = Marks {
                selected: f.selected.as_deref() == Some(t.info_hash.as_str()),
                picked: picked.contains(t.info_hash.as_str()),
                hl: f.brush && share.is_some(),
                dim: f.brush && share.is_none(),
            };
            let amount = share
                .map(|s| if t.kind == Kind::Air { s.up } else { s.down })
                .unwrap_or(0);
            let edge = (i == 0, i + 1 == n);
            self.shown.push(Shown {
                hash: t.info_hash.clone(),
                line: i,
                ground: marks.ground(p),
                selected: marks.selected,
                edge,
            });
            list = list.child(self.row(t, &marks, amount, told, edge, &plan, p, window, cx));
        }
        // Tablo: one panel for all the rows, a hairline between them.
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .rounded(crate::theme::r(16.))
            .border_1()
            .border_color(p.line)
            .bg(p.bg_2)
            .overflow_hidden()
            .child(list.children(shown.after()).children(extra))
            .children(self.landing(p.k))
            .children(crate::views::dialogs::scroll_thumb(&self.scroll, p.line_2))
            // A row scrolled half under a corner keeps it round.
            .child(crate::views::dialogs::round_corners(
                crate::theme::r(16.),
                1.,
                Some(p.line),
                p.window_bg(),
            ))
            .into_any_element()
    }

    /// What a row says of its torrent now.
    fn tell(&self, t: &Torrent, f: &Frame, given: &crate::api::GivenBy) -> Told {
        let week = given.days[1].by.get(&t.info_hash).copied().unwrap_or(0);
        let place = f.queue.get(&t.info_hash).copied();
        Told {
            story: Story::of(t, f.now),
            side: Side::of(t, week, self.lately.last(t, f.now), place, f.now),
            figure: row_figure(t),
            goal: facts::goal(t),
            now: f.now,
        }
    }

    /// Where the parts of every row of the list stand now ([`Plan::of`]), with the widest name and
    /// figures seen so far. So far, and not in sight: the strips of a long list grew and shrank as it
    /// was scrolled.
    fn plan_rows(&mut self, rows: &[&Torrent], told: &[Told], window: &mut Window) -> Plan {
        use std::hash::{BuildHasher as _, BuildHasherDefault, DefaultHasher};
        let width = self.scroll.bounds().size.width.as_f32();
        // Not laid out yet: the first frame draws it as wide as the window lets it.
        let width = if width > 0. { width } else { crate::chrome::room(window).width.as_f32() };
        let list = BuildHasherDefault::<DefaultHasher>::default().hash_one((
            self.order_for.map(|x| (x.asked.0, x.set)),
            width.to_bits(),
            theme::fs(1.).as_f32().to_bits(),
        ));
        if self.needs.list != list {
            self.needs = Needs { list, ..Needs::default() };
        }
        // Figures change all the time: their room goes by whole steps.
        let step = |w: f32, by: f32| (w / by).ceil() * by;
        let w = |s: &str, size: f32, weight| text_width(window, s, theme::fs(size), weight);
        let (mut figure, mut side) = (self.needs.figure, self.needs.side);
        for x in told {
            figure = figure.max(step(w(&x.figure, FIGURE, FontWeight::SEMIBOLD), 4.));
            figure = figure.max(x.goal.as_deref().map_or(0., |s| step(w(s, UNDER, FontWeight::NORMAL), 4.)));
            side = side.max(x.side.now.as_deref().map_or(0., |s| step(w(s, NOW, FontWeight::MEDIUM), 8.)));
            side = side.max(x.side.under.as_deref().map_or(0., |s| step(w(s, UNDER, FontWeight::NORMAL), 8.)));
        }
        (self.needs.figure, self.needs.side) = (figure, side);
        let mut plan = Plan::bare(width, figure, side);
        let least = theme::fs(TEXT_LEAST).as_f32();
        let name = widest(rows.iter().map(|t| name_need(window, t)), plan.text(false), least);
        let lines = rows.iter().zip(told).filter(|(t, _)| t.state != StateName::Error);
        let lines = lines.map(|(t, x)| step(x.story.need(window) + facts::dots_room(t), LINE_STEP));
        let line = widest(lines, plan.text(false), least);
        self.needs.name = self.needs.name.max(name);
        self.needs.line = self.needs.line.max(line);
        plan.strip = strip_for(plan.text(false), self.needs.name, self.needs.line, strip_most(width));
        plan
    }

    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        t: &Torrent,
        marks: &Marks,
        amount: u64,
        told: &Told,
        (first, last): (bool, bool),
        plan: &Plan,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        #[cfg(test)]
        super::DRAWN.set(super::DRAWN.get() + 1);
        let h = t.info_hash.clone();
        let key = |what: &str| SharedString::from(format!("row-{what}-{h}"));
        // A menu opens under the pointer, right on the row: a row's hint would cover it.
        let tips = !self.menu_open();
        let ground = marks.ground(p);
        let radius = theme::r_in(16., 1.);
        let error = t.state == StateName::Error;

        // What troubles it stands in the state's place, as in the table; a press leads to it. Tab goes
        // to the signs and buttons of the selected row alone: the arrows bring the selection to any.
        let health = crate::mark::mark(t).map(|m| {
            let hk = h.clone();
            sign(key("health"), m, tips, marks.selected, p).on_click(cx.listener(
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.select(Some(hk.clone()), cx);
                    this.model
                        .update(cx, |x, cx| x.open_details(Some(hk.clone()), Some(m.tab()), cx));
                },
            ))
        });
        let who = match plan.tile {
            Some(side) => face::face(t, side, ground, health.map(IntoElement::into_any_element), p),
            None => div().w(px(MARK_W)).flex().justify_center().flex_shrink_0().child(match health {
                Some(sign) => sign.into_any_element(),
                None => {
                    let ink = if tone(t) == Tone::Red {
                        p.red
                    } else if face::moves(t) {
                        p.text
                    } else {
                        p.text_3
                    };
                    torrent_icon(t, 16., ink).into_any_element()
                }
            }),
        };

        // The sentence of an error has the strip's room too.
        let room = plan.text(!error && plan.strip.is_some());
        let text = self.words(t, marks, amount, told, room, tips, p, window);

        let strip = plan.strip.filter(|_| !error).map(|w| {
            let words = [Some(bar_words(t)), facts::day_words(t, told.now)];
            let words = words.into_iter().flatten().collect::<Vec<_>>().join("\n");
            bar::strip(t, w, self.lately.minutes(t), p)
                .debug_selector(|| format!("row-bar-{h}"))
                .child(
                    // The buttons come over the columns; the road under them keeps its hint.
                    div()
                        .id(key("bar"))
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(bar::ROAD_ZONE))
                        .when(tips, |d| d.tooltip(tip(words))),
                )
        });

        let runs = !matches!(t.state, StateName::Paused | StateName::Queued | StateName::Done);
        let figure = div()
            .id(key("figure"))
            .debug_selector(|| format!("row-figure-{h}"))
            .when(tips, |d| d.tooltip(tip(bar_words(t))))
            .w(px(plan.figure))
            .flex_shrink_0()
            .col()
            .items_end()
            .whitespace_nowrap()
            .font_features(theme::tnum())
            .child(
                div()
                    .text(FIGURE, NAME_LINE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if runs { p.text } else { p.text_2 })
                    .child(told.figure.clone()),
            )
            .children(told.goal.clone().map(|s| under(s, p)));

        let side = &told.side;
        let end = if error {
            // An error has no speed: the way to mend it stands there.
            button(key("fix"), Variant::Ghost, true, None, L("Fix", "Починить"), p)
                .debug_selector(|| format!("row-fix-{h}"))
                .tab_stop(marks.selected)
                .when(tips, |d| {
                    d.tooltip(tip(L(
                        "What is wrong and what mends it",
                        "Что не так и чем это починить",
                    )))
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.model.update(cx, |m, cx| m.open_fixes(true, cx));
                }))
                .into_any_element()
        } else {
            div()
                .id(key("now"))
                .debug_selector(|| format!("row-speed-{h}"))
                .col()
                .items_end()
                .whitespace_nowrap()
                .font_features(theme::tnum())
                .when_some(side.hint.clone().filter(|_| tips), |d, s| d.tooltip(tip(s)))
                .children(side.now.clone().map(|s| {
                    div()
                        .text(NOW, NAME_LINE)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(match side.ink {
                            Ink::Moves => p.text,
                            Ink::Word => p.text_2,
                            Ink::Quiet => p.text_3,
                        })
                        .child(s)
                }))
                .children(side.under.clone().map(|s| under(s, p)))
                .into_any_element()
        };

        // The height follows the density (theme::row_h); the selection mark stays centred.
        let row_h = super::row_height();
        let el = div()
            .id(SharedString::from(format!("row-{h}")))
            .relative()
            .flex_shrink_0()
            .h(px(row_h))
            .row(ROW_GAP)
            .pl(px(PAD_L))
            .pr(px(PAD_R))
            .bg(ground)
            .when(!last, |s| s.border_b_1().border_color(p.line))
            .when(first, |s| s.rounded_t(radius))
            .when(last, |s| s.rounded_b(radius))
            .when(marks.dim, |s| s.opacity(0.45))
            .when(marks.selected || marks.picked, |s| {
                s.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px((row_h - MARK_H) / 2.))
                        .w(px(3.))
                        .h(px(MARK_H))
                        .rounded_r(theme::r(3.))
                        .bg(p.k),
                )
            })
            .child(who)
            .child(text)
            .children(strip)
            .child(figure)
            .child(
                div().w(px(plan.side)).flex_shrink_0().flex().justify_end().child(end),
            );
        self.row_events(self.queue_row(el, t, cx), &h, cx).into_any_element()
    }

    /// The name with its rank and tags, and the line under it, in `room` px.
    #[allow(clippy::too_many_arguments)]
    fn words(
        &self,
        t: &Torrent,
        marks: &Marks,
        amount: u64,
        told: &Told,
        room: f32,
        tips: bool,
        p: &Palette,
        window: &mut Window,
    ) -> gpui_kit::Div {
        let h = &t.info_hash;
        let key = |what: &str| SharedString::from(format!("row-{what}-{h}"));
        // The pills beside the name, and the room they leave it: a name cut short shows in
        // full on hover.
        let mut pills: Vec<AnyElement> = Vec::new();
        let mut pill_texts: Vec<String> = Vec::new();
        if marks.hl && amount > 0 {
            let what = if t.kind == Kind::Air {
                L("sent", "ушло")
            } else {
                L("received", "пришло")
            };
            let text = format!("{what} {}", bytes(amount));
            pill_texts.push(text.clone());
            pills.push(
                div()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .px(px(7.))
                    .rounded(theme::r(5.))
                    .text(10.5, 17.)
                    .text_color(p.k_ink)
                    .bg(p.k)
                    .child(text)
                    .into_any_element(),
            );
        }
        for (i, (text, what)) in labels(t).into_iter().enumerate() {
            let cut = tips && matches!(&what, Pill::Rest(_))
                || pill_text_w(window, &text) > PILL_MOST - PILL_PAD;
            let pill = match &what {
                Pill::Forced => state_pill(&text, Tone::Blue, p),
                Pill::Category => tag_pill(&text, true, p),
                Pill::Tag | Pill::Rest(_) => tag_pill(&text, false, p),
            };
            let full = match what {
                Pill::Rest(all) => all,
                _ => text.clone(),
            };
            pill_texts.push(text);
            pills.push(match cut && tips {
                true => pill
                    .max_w(px(PILL_MOST))
                    .id(key(&format!("pill-{i}")))
                    .tooltip(tip(full))
                    .into_any_element(),
                false => pill.max_w(px(PILL_MOST)).into_any_element(),
            });
        }
        let taken: f32 = bar::rank_w(t)
            + pill_texts
                .iter()
                .map(|s| 7. + (PILL_PAD + pill_text_w(window, s)).min(PILL_MOST))
                .sum::<f32>();
        // In the middle, as in the table: names often differ at the end alone.
        // The table's letters are a little wider (its figures are all of one width), so whether it fits
        // is asked with the row's own.
        let left = room - taken;
        let whole = text_width(window, &t.name, theme::fs(NAME), FontWeight::SEMIBOLD) <= left;
        let cut = (!whole).then(|| self.table.cut_as(window, &t.name, NAME, left.max(0.))).flatten();
        let name_line = div()
            .row(bar::RANK_GAP)
            .min_w_0()
            .child(
                div()
                    .id(key("name"))
                    .debug_selector(|| format!("row-name-{}{h}", if whole { "whole-" } else { "" }))
                    .min_w_0()
                    .truncate()
                    .text(NAME, NAME_LINE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(cut.unwrap_or_else(|| t.name.clone().into()))
                    .when(!whole && tips, |d| d.tooltip(tip(t.name.clone()))),
            )
            .children(bar::rank_mark(key("rank"), t, tips, p))
            .children(pills);

        let story = &told.story;
        let facts = story.fitting(room, window);
        let facts_w = facts::width(&facts, window);
        let words_room = room - if facts.is_empty() { 0. } else { facts_w + facts::GAP };
        let shown = match t.error.as_deref().filter(|_| t.state == StateName::Error) {
            Some(e) => fit_error(window, &story.words, e, words_room),
            None => fit_story(window, &story.words, words_room),
        };
        // A tooltip says what the row could not: never the words that stand under the pointer.
        // Why one stands, the hint says in full (issue #39).
        let story_cut = shown != story.words;
        let story_tip = match (story_cut, crate::stops::hint(t)) {
            (true, Some(why)) => Some(format!("{}\n{why}", story.words)),
            (true, None) => Some(story.whole()),
            (false, why) => why.or_else(|| (facts.len() < story.facts.len()).then(|| story.whole())),
        };
        // The dots of the peers come last, where they fit.
        let dots = facts
            .iter()
            .any(|f| f.what == facts::What::Peers)
            .then(|| facts::dots(t, p))
            .flatten()
            .filter(|_| facts_w + facts::dots_room(t) + if shown.is_empty() { 0. } else { words_w(window, &shown) + facts::GAP } <= room);
        let mut dots = dots;
        let red = tone(t) == Tone::Red;
        let line = div()
            .id(key("l"))
            .row(facts::GAP)
            .min_w_0()
            .text(12., 16.)
            // The second line says what the torrent does: words to read, in the second grey (the
            // third is for captions).
            .text_color(if red { p.red } else { p.text_2 })
            .when(!shown.is_empty(), |d| d.child(div().min_w_0().truncate().child(shown)))
            .children(facts.iter().map(|f| {
                let el = f.draw(t, tips, p);
                match f.what {
                    facts::What::Peers => el.children(dots.take().map(|d| d.ml(px(8. - facts::INNER)))),
                    _ => el,
                }
            }))
            .when_some(story_tip.filter(|_| tips), |d, s| d.tooltip(tip(s)));
        div().rest().col().gap(px(1.)).child(name_line).child(line)
    }

    /// The buttons of a row under the pointer: pause or resume, play what can be played, the
    /// folder, the menu. Over the strip (`beside`) without grounds of their own, or where the
    /// speed is in a list too narrow for a strip; there «play» stays in the menu.
    pub(super) fn row_tools(
        &self,
        t: &Torrent,
        beside: bool,
        stop: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        let tips = !self.menu_open();
        let h = &t.info_hash;
        let one = |what: &str, g: char, title: &'static str| {
            let id = SharedString::from(format!("row-{what}-{h}"));
            let name = id.to_string();
            let b = if beside { quiet_icon(id, g, p) } else { icon_button(id, g, p) };
            b.debug_selector(move || name)
                .tab_stop(stop)
                .when(tips, |d| d.tooltip(tip(title)))
        };
        let (hp, hv, hf, hm) = (h.clone(), h.clone(), h.clone(), h.clone());
        let go = if starts(t) { glyph::PLAY } else { glyph::PAUSE };
        div()
            .row(if beside { 6. } else { 4. })
            .children((!rests(t)).then(|| {
                one("pause", go, pause_label(t)).on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.select(Some(hp.clone()), cx);
                    if let Some(t) = this.model.read(cx).torrent(&hp).cloned() {
                        this.toggle_pause(&t, cx);
                    }
                }))
            }))
            .children((beside && playable(t)).then(|| {
                one("play", glyph::PLAYER, L("Play in your player", "Смотреть в плеере")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.select(Some(hv.clone()), cx);
                        this.run_row(RowAct::Play, &hv, cx);
                    }),
                )
            }))
            .child(
                one("folder", glyph::FOLDER_OPEN, L("Open folder", "Открыть папку")).on_click(
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.select(Some(hf.clone()), cx);
                        if let Some(t) = this.model.read(cx).torrent(&hf).cloned() {
                            this.reveal(&t, cx);
                        }
                    }),
                ),
            )
            .child(one("more", glyph::MORE, L("More", "Ещё")).on_click(cx.listener(
                move |this, ev: &gpui_kit::ClickEvent, window, cx| {
                    cx.stop_propagation();
                    // A second click on «⋯» closes the menu it opened.
                    if crate::views::popup::pressed_again(ev, window, cx) {
                        return;
                    }
                    this.select(Some(hm.clone()), cx);
                    let at = ev.position();
                    let at = gpui_kit::point(at.x, at.y + px(8.));
                    this.open_row_menu(hm.clone(), at, window, cx);
                },
            )))
    }
}

/// What a row says, worked out once a frame: how wide it wants to be goes into the plan of all rows.
pub(super) struct Told {
    story: Story,
    side: Side,
    figure: String,
    goal: Option<String>,
    now: u64,
}

/// The widest things of the list so far, which `list` it is.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Needs {
    list: u64,
    name: f32,
    line: f32,
    figure: f32,
    side: f32,
}

/// Where the parts of the rows stand: one for every row of a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Plan {
    width: f32,
    /// The face; None: a narrow list has the sign of the state alone.
    pub tile: Option<f32>,
    /// The strip; None: it gave its place to the names.
    pub strip: Option<f32>,
    pub figure: f32,
    pub side: f32,
}

impl Plan {
    /// Without a strip yet.
    fn bare(width: f32, figure: f32, side: f32) -> Plan {
        Plan {
            width,
            tile: (width >= FACE_FROM).then(|| face::tile(super::row_height())),
            strip: None,
            figure: figure.max(FIGURE_LEAST),
            side: side.max(SIDE_LEAST),
        }
    }

    /// The room of a row's text, with the strip beside it or without.
    fn text(&self, with_strip: bool) -> f32 {
        let strip = self.strip.filter(|_| with_strip).map_or(0., |w| w + ROW_GAP);
        self.width - PAD_L - self.tile.unwrap_or(MARK_W) - self.figure - self.side - PAD_R - 3. * ROW_GAP - strip
    }

    /// Whether the buttons have room over the strip; else they come where the speed is.
    pub fn beside(&self) -> bool {
        self.strip.is_some_and(|w| w >= TOOLS_W + bar::TAIL)
    }

    /// From the row's right edge to the end of the road, or of what stands at the end.
    pub fn tools_right(&self) -> f32 {
        if self.beside() { PAD_R + self.side + self.figure + 2. * ROW_GAP + bar::TAIL } else { PAD_R }
    }
}

/// The row's buttons: four of 28 px and three gaps.
pub(super) const TOOLS_W: f32 = 4. * 28. + 3. * 6.;
/// The strip, at most in a list so wide and at least.
fn strip_most(width: f32) -> f32 {
    (width * 0.24).clamp(190., 320.).floor()
}
const STRIP_MIN: f32 = 64.;
/// A list as wide as this has faces; under it a row has the sign of its state.
const FACE_FROM: f32 = 640.;
const MARK_W: f32 = 18.;
/// The mark on the selected row's left edge.
const MARK_H: f32 = 28.;
/// The gap between a row's parts, and the paddings of its ends.
const ROW_GAP: f32 = 16.;
const PAD_L: f32 = 14.;
const PAD_R: f32 = 14.;
/// The figure and what goes on now, at least so wide.
const FIGURE_LEAST: f32 = 48.;
const SIDE_LEAST: f32 = 88.;
/// The letters of a name, of these two, and of the line under both.
const NAME: f32 = 13.5;
const FIGURE: f32 = 14.;
const NOW: f32 = 12.5;
const UNDER: f32 = 11.5;
/// The first line of every column, so that they stand on one line; the second is 16.
const NAME_LINE: f32 = 20.;

/// The quiet line under a figure.
fn under(s: String, p: &Palette) -> gpui_kit::Div {
    div().text(UNDER, 16.).text_color(p.text_3).child(s)
}

fn words_w(window: &Window, s: &str) -> f32 {
    text_width(window, s, theme::fs(12.), FontWeight::NORMAL)
}

/// A pill's padding and hairline, beyond its text.
const PILL_PAD: f32 = 14.;

/// No pill is wider: a long category would leave its torrent no name.
const PILL_MOST: f32 = 132.;
/// So many tags are written out; the rest are counted.
const TAGS: usize = 2;

/// What stands in small frames after a name.
enum Pill {
    Forced,
    Category,
    Tag,
    /// How many tags more, and which.
    Rest(String),
}

fn labels(t: &Torrent) -> Vec<(String, Pill)> {
    let mut v = Vec::new();
    if t.forced {
        v.push((L("forced", "вне очереди").to_owned(), Pill::Forced));
    }
    v.extend(t.category.iter().map(|c| (c.clone(), Pill::Category)));
    // One more than fits is written out rather than counted.
    let n = if t.tags.len() == TAGS + 1 { TAGS + 1 } else { TAGS.min(t.tags.len()) };
    v.extend(t.tags[..n].iter().map(|x| (x.clone(), Pill::Tag)));
    let rest = &t.tags[n..];
    if !rest.is_empty() {
        v.push((format!("+{}", rest.len()), Pill::Rest(rest.join(", "))));
    }
    v
}

fn pill_text_w(window: &Window, s: &str) -> f32 {
    text_width(window, s, crate::theme::fs(10.5), FontWeight::NORMAL)
}

/// The strip's width when a row's text may have `room` px without it, the widest name (with its
/// pills) needs `name` and the longest second line `line`: the whole of `most` while both fit beside
/// it, else what they leave down to 64 px. For a name it goes altogether (None), and only then is
/// the name cut; a line has the strip at its shortest, which says the same as its figure.
fn strip_for(room: f32, name: f32, line: f32, most: f32) -> Option<f32> {
    let left = room - ROW_GAP - name;
    (left >= STRIP_MIN).then(|| {
        let beside = (room - ROW_GAP - line).max(STRIP_MIN);
        most.min(left).min(beside).floor()
    })
}

/// So the room of a line that grows by a figure does not move the bars.
const LINE_STEP: f32 = 24.;

/// A row's second line. The place in the queue stands at the right, with the speeds; a running
/// torrent no tracker answers says so (issue #36).
pub(super) fn story(t: &Torrent) -> String {
    let story = match t.state {
        StateName::Queued => crate::present::what_is_here(t),
        _ => line(t, None),
    };
    crate::present::with_tracker_fact(story, t)
}

/// What a row's text keeps beside the bar when it is cut anyway.
const TEXT_LEAST: f32 = 150.;

/// The most any name needs, of those that `room` can hold: one that is cut without the bar too gets
/// nothing from its going, and one such name took the bars of the whole list. It keeps `least`: in a
/// narrow list of long names the bars took all but «fiel…».
fn widest(needs: impl Iterator<Item = f32>, room: f32, least: f32) -> f32 {
    needs.map(|n| if n <= room { n } else { least.min(room) }).fold(0., f32::max)
}

/// How wide a row's name line is in full: the name and its pills (the state, the category,
/// the tags; not the brush's passing «sent …»).
fn name_need(window: &mut Window, t: &Torrent) -> f32 {
    let name = text_width(
        window,
        &t.name,
        crate::theme::fs(NAME),
        FontWeight::SEMIBOLD,
    );
    let pills: f32 = labels(t)
        .iter()
        .map(|(s, _)| 7. + (PILL_PAD + pill_text_w(window, s)).min(PILL_MOST))
        .sum();
    name + bar::rank_w(t) + pills
}

/// A row's second line in `room`: whole facts from the start (they are split by «·», their
/// halves by a comma) and «…» for the rest, rather than a fact cut in the middle. A line whose
/// first fact does not fit is left to be cut with "…" as it is; the tooltip has it all.
fn fit_story(window: &mut Window, story: &str, room: f32) -> String {
    let w = |window: &mut Window, s: &str| {
        text_width(window, s, crate::theme::fs(12.), FontWeight::NORMAL)
    };
    if room <= 0. || w(window, story) <= room {
        return story.to_owned();
    }
    story_cuts(story)
        .into_iter()
        .find(|short| w(window, short) <= room)
        .unwrap_or_else(|| story.to_owned())
}

/// An error in `room`: the whole of it, its first sentence, or what went wrong and no more. Never
/// the beginning of a sentence whose end says what to do.
fn fit_error(window: &mut Window, story: &str, error: &str, room: f32) -> String {
    let fits = |window: &mut Window, s: &str| {
        room <= 0. || text_width(window, s, crate::theme::fs(12.), FontWeight::NORMAL) <= room
    };
    let first = story.split_once(". ").map(|(first, _)| first);
    [Some(story), first]
        .into_iter()
        .flatten()
        .find(|s| fits(window, s))
        .map_or_else(|| crate::present::error_brief(error), str::to_owned)
}

/// The ways to shorten a line for [`fit_story`], the longest first.
fn story_cuts(story: &str) -> Vec<String> {
    let mut ends: Vec<usize> = [" · ", ", "]
        .iter()
        .flat_map(|sep| story.match_indices(sep).map(|(i, sep)| i + sep.len()))
        .collect();
    ends.sort_unstable_by(|a, b| b.cmp(a));
    ends.into_iter().map(|i| format!("{}…", &story[..i])).collect()
}

/// The number of a row: the copies given away of what is whole, else how much is here (or how far
/// its check is). A dash while its files wait for a check: the percent would be the one it had
/// before, or 0 %.
fn row_figure(t: &Torrent) -> String {
    let (share, seed) = share_of(t);
    let shares_now = bar::whole(t) || !t.state.on_files() && seed.is_some();
    if shares_now {
        ratio(copies(t))
    } else if share_unknown(t) {
        "—".to_owned()
    } else {
        percent(share)
    }
}

/// What the bar and the number beside it say in words.
pub(super) fn bar_words(t: &Torrent) -> String {
    if bar::whole(t) && t.state != StateName::Error {
        crate::miles::title(t, crate::model::unix_now())
    } else {
        progress_title(t)
    }
}

/// How much of a download is here, or what its check or its error says.
fn progress_title(t: &Torrent) -> String {
    // A check is no share of the pieces here: its line says how far it is, or why it waits.
    if t.state.on_files() || share_unknown(t) {
        return line(t, None);
    }
    let share = percent(share_of(t).0);
    Lf!("{share} of it is here", "Скачано {share}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_shortened_by_whole_facts_and_at_commas() {
        assert_eq!(
            story_cuts("скачано · проверка файлов, 34 % · 2 пира"),
            [
                "скачано · проверка файлов, 34 % · …",
                "скачано · проверка файлов, …",
                "скачано · …",
            ]
        );
        assert!(story_cuts("на паузе").is_empty());
    }

    #[test]
    fn a_dozen_tags_are_counted() {
        let of = |tags: &[&str]| {
            let mut t = crate::views::list::sort::tests::torrent("t", Kind::Intake, StateName::Paused);
            t.category = Some("Films".into());
            t.tags = tags.iter().map(|s| s.to_string()).collect();
            labels(&t).into_iter().map(|(s, _)| s).collect::<Vec<_>>()
        };
        assert_eq!(of(&["a", "b", "c"]), ["Films", "a", "b", "c"], "no «+1» in the room of a tag");
        assert_eq!(of(&["a", "b", "c", "d", "e"]), ["Films", "a", "b", "+3"]);
        assert_eq!(of(&[]), ["Films"]);
    }

    /// Round 13, «Полоса уступает»: the strip shrinks to 64 px as the names need, then goes;
    /// only then is a name cut.
    #[test]
    fn the_strip_gives_way_before_a_name_is_cut() {
        const MOST: f32 = 190.;
        let strip = |room, name, line| strip_for(room, name, line, MOST);
        assert_eq!(strip(800., 300., 0.), Some(MOST), "room for both");
        assert_eq!(strip(400., 250., 0.), Some(400. - ROW_GAP - 250.), "what the name leaves");
        let edge = 250. + ROW_GAP + STRIP_MIN;
        assert_eq!(strip(edge, 250., 0.), Some(STRIP_MIN));
        assert_eq!(strip(edge - 1., 250., 0.), None, "narrower than 64 px: gone");
        assert_eq!(strip(0., 0., 0.), None);
        // The second line shortens it, and never takes it away.
        assert_eq!(strip(420., 200., 264.), Some(420. - ROW_GAP - 264.));
        assert_eq!(strip(420., 200., 600.), Some(STRIP_MIN));
        // Tablo at 960×640 with the details open leaves the list about 560 px: a sign for the face,
        // and names up to 220 px keep a short strip.
        let plan = Plan::bare(560., 0., 0.);
        assert!(plan.tile.is_none() && strip(plan.text(false), 220., 0.).is_some(), "{}", plan.text(false));
        assert!(Plan::bare(995., 0., 0.).tile.is_some());
        // A name that is cut with the strip and without it does not take the others' strips.
        assert_eq!(widest([240., 900.].into_iter(), 400., TEXT_LEAST), 240.);
        // All of them too long, in a Mac's smallest window with the panel: the names keep some room.
        let room = Plan::bare(516., 0., 0.).text(false);
        let need = widest([400., 900.].into_iter(), room, TEXT_LEAST);
        assert!(need == TEXT_LEAST);
        if let Some(bar) = strip(room, need, need) {
            assert!(bar >= STRIP_MIN && room - ROW_GAP - bar >= TEXT_LEAST, "{bar}");
        }
    }

    #[test]
    fn the_buttons_stand_over_the_strip_or_where_the_speed_is() {
        let mut plan = Plan { width: 995., tile: Some(40.), strip: Some(230.), figure: 56., side: 104. };
        assert!(plan.beside());
        assert_eq!(plan.tools_right(), PAD_R + 104. + 56. + 2. * ROW_GAP + bar::TAIL);
        assert_eq!(plan.text(false) - plan.text(true), 230. + ROW_GAP);
        plan.strip = Some(TOOLS_W + bar::TAIL - 1.);
        assert_eq!((plan.beside(), plan.tools_right()), (false, PAD_R));
    }
}
