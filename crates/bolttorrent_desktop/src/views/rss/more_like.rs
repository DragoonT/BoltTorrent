//! «Качать новые серии» / "Download new episodes": from one item to a rule that takes the next
//! ones, without a mask to write. The title is taken apart (`services::release`), its parts are
//! shown as chips to switch, and what comes of it is an ordinary rule. What is no series has new
//! releases (`next_words`).

use bolttorrent_services::release::{self, Kind, MarkKind, Release, Start};
use gpui_kit::{
    AnyElement, Context, Focusable as _, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use std::rc::Rc;

use super::{Field, RssView, ed_field, l2, new_rule, rules::Draft, rules::note, text_box};
use crate::{
    api::RssRule,
    i18n::L,
    model::NewFeed,
    theme::{self, KeyStop as _, Palette, glyph},
    views::dialogs::{Btn, Size, btn, glyph_el, select, tip},
};

/// What the step is called, in the menu, over its page and on its button; `series`: the title has
/// episodes.
pub(super) fn next_words(series: bool) -> &'static str {
    match series {
        true => L("Download new episodes", "Качать новые серии"),
        false => L("Download new releases", "Качать новые выпуски"),
    }
}

/// The parts of a title and what is chosen of them.
pub(super) struct Like {
    pub release: Release,
    /// The name as it stands in the box.
    pub name: String,
    pub picked: Vec<bool>,
    pub from: Start,
    /// A daily show: only what comes from now on. Its days stand in the rule's memory.
    pub only_new: bool,
    /// What `only_new` puts there.
    days: Vec<String>,
    /// Something was changed on the page.
    pub touched: bool,
    /// The rule that takes this item already.
    known: Option<(String, String)>,
}

impl RssView {
    /// Opens the page for the item `id`.
    pub(super) fn more_like(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(x) = self.items.iter().find(|x| x.id == id).cloned() else {
            return;
        };
        let had = x.downloaded || self.here(&x, cx).is_some();
        self.more_like_title(&x.title, vec![x.feed_id.clone()], had, None, cx);
        self.mark_item_read(id, cx);
    }

    /// The page for a title, its rule keeping to `feeds`. `had`: it is in the list, or was.
    /// `search`: none has it, and the search it was found with becomes one.
    pub(super) fn more_like_title(
        &mut self,
        title: &str,
        feeds: Vec<String>,
        had: bool,
        search: Option<NewFeed>,
        cx: &mut Context<Self>,
    ) {
        let r = super::rules::release(title);
        let items = search.as_ref().map_or(&self.items, |s| &s.items);
        // The feed's other releases of the same name tell which marks matter.
        let first = r.name.split_whitespace().next().unwrap_or_default().to_lowercase();
        let near: Vec<&str> = items
            .iter()
            .filter(|x| (search.is_some() || feeds.contains(&x.feed_id)) && x.title.to_lowercase().contains(&first))
            .map(|x| x.title.as_str())
            .take(200)
            .collect();
        let others: Vec<Release> = near.iter().filter(|t| **t != title).map(|t| super::rules::release(t)).collect();
        let starts = r.starts();
        let from = match had && starts.contains(&Start::Next) {
            true => Start::Next,
            false => starts[0],
        };
        // Those of its name in the feed now; this one is still wanted when it is not had yet.
        let days = match r.kind {
            Kind::Date => near
                .iter()
                .filter(|t| had || **t != title)
                .filter(|t| super::rules::release(t).name == r.name)
                .filter_map(|t| release::memory(t))
                .collect(),
            _ => Vec::new(),
        };
        let last = self.rules.iter().flatten().rev().find(|k| k.feeds.iter().any(|f| feeds.contains(f)));
        let base = RssRule {
            feeds,
            category: last.and_then(|k| k.category.clone()),
            folder: last.and_then(|k| k.folder.clone()),
            ..new_rule(None)
        };
        let known = self.rules.iter().flatten().filter(|k| k.enabled).find(|k| takes(k, title, &base.feeds));
        let like = Like {
            name: r.name.clone(),
            picked: r.usual_marks(&others),
            from,
            only_new: r.kind == Kind::Date,
            days,
            touched: false,
            known: known.map(|k| (k.id.clone(), k.name.clone())),
            release: r,
        };
        let empty = like.name.is_empty();
        let mut d = Draft::new(like.rule(base), None);
        d.like = Some(like);
        d.search = search;
        self.open_draft(d, empty.then_some(Field::Like), cx);
    }

    /// The box of the name was typed in.
    pub(super) fn like_changed(&mut self, cx: &mut Context<Self>) {
        if self.filled != self.page {
            return;
        }
        let Some(v) = self.inputs.as_ref().map(|i| i.like.read(cx).value().to_string()) else {
            return;
        };
        self.change_like(cx, |l| l.name = v);
    }

    fn change_like(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Like)) {
        let Some(d) = self.draft.as_mut() else { return };
        let Some(l) = d.like.as_mut() else { return };
        f(l);
        l.touched = true;
        d.rule = l.rule(d.rule.clone());
        self.ask_matches(false, cx);
        cx.notify();
    }

    /// The parts as chips, the start, where it goes; on the left of what fits.
    pub(super) fn like_form(&mut self, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let (Some(d), Some(i)) = (&self.draft, &self.inputs) else {
            return div().into_any_element();
        };
        let Some(l) = &d.like else {
            return div().into_any_element();
        };
        let focused = i.like.focus_handle(cx).contains_focused(window, cx);
        let known = l.known.clone().map(|(id, name)| {
            note(
                p.k,
                glyph::INFO,
                l2(
                    format!("The rule \u{201c}{name}\u{201d} takes this already."),
                    format!("Это уже качает правило «{name}»."),
                ),
                p,
            )
            .debug_selector(|| "rl-known".into())
            .child(
                btn("rl-open", Btn::Ghost, Size::Sm, None, L("Open the rule", "Открыть правило"), false, p).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Some(r) = this.rule_by(&id) {
                            this.open_draft(Draft::new(r.clone(), Some(r)), None, cx);
                        }
                    }),
                ),
            )
        });
        let name = ed_field(
            if l.release.is_series() { L("Series", "Сериал") } else { L("Name", "Название") },
            text_box(&i.like, focused, false, false, p),
            p,
        )
        .mt_0();

        // Where it starts.
        let (starts, from) = (l.release.starts(), l.from);
        let choices: Vec<(String, Start, bool)> = match l.release.kind {
            Kind::Date => vec![
                (L("From now on", "Только новые").to_owned(), Start::All, true),
                (L("Everything there is too", "И всё, что уже есть в ленте").to_owned(), Start::All, false),
            ],
            _ => starts.iter().map(|s| (start_words(&l.release, *s), *s, false)).collect(),
        };
        let chosen = choices.iter().position(|c| c.1 == from && c.2 == l.only_new).unwrap_or(0);
        let start = (choices.len() > 1).then(|| {
            let labels: Vec<String> = choices.iter().map(|c| c.0.clone()).collect();
            let picks: Vec<(Start, bool)> = choices.iter().map(|c| (c.1, c.2)).collect();
            let sel = select(
                "rl-from",
                &labels,
                chosen,
                32.,
                p,
                window,
                cx,
                |this: &mut Self| &mut this.menus,
                Rc::new(move |this: &mut Self, n, _, cx| {
                    let (from, only_new) = picks[n];
                    this.change_like(cx, |l| (l.from, l.only_new) = (from, only_new));
                }),
                self.menus.open == Some("rl-from"),
            );
            ed_field(L("Which episodes", "Какие серии"), div().flex().child(sel), p)
        });

        let (Some(d), Some(_)) = (&self.draft, &self.inputs) else {
            return div().into_any_element();
        };
        let Some(l) = &d.like else {
            return div().into_any_element();
        };
        let mut chips = div().flex().flex_wrap().gap(px(6.));
        for (n, m) in l.release.marks.iter().enumerate() {
            let on = l.picked.get(n).copied().unwrap_or(false);
            let said = match (m.kind, on) {
                (MarkKind::Group, _) => L("Who made the release", "Кто сделал релиз"),
                (_, true) => L("Only with this: press to take any", "Только с этим. Нажмите, чтобы брать любые"),
                (_, false) => L("Any: press to take only these", "Любые. Нажмите, чтобы брать только такие"),
            };
            let (bg, hover) = if on { (p.k.opacity(0.15), p.k.opacity(0.24)) } else { (gpui_kit::transparent_black(), p.raise) };
            chips = chips.child(
                div()
                    .id(("rl-chip", n))
                    .debug_selector(move || format!("rl-chip-{n}"))
                    .h(px(28.))
                    .px(px(10.))
                    .rounded(theme::r(6.))
                    .border_1()
                    .border_color(if on { gpui_kit::transparent_black() } else { p.line_2 })
                    .bg(bg)
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(theme::fs(12.))
                    .font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(if on { p.text } else { p.text_2 })
                    .cursor_pointer()
                    .key_stop()
                    .hover(move |s| s.bg(hover))
                    // As wide on as off.
                    .child(match on {
                        true => div().w(px(12.)).text_color(p.k).child(glyph_el(glyph::CHECK, 12.)),
                        false => div().w(px(12.)).text_color(p.text_3).child(glyph_el(glyph::ADD, 12.)),
                    })
                    .child(m.text.clone())
                    .tooltip(tip(said))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_like(cx, |l| {
                            if let Some(on) = l.picked.get_mut(n) {
                                *on = !*on;
                            }
                        })
                    })),
            );
        }
        let marks = (!l.release.marks.is_empty()).then(|| {
            let words = l.release.marks.iter().all(|m| m.kind == MarkKind::Word);
            ed_field(
                if words { L("Only with", "Только с пометкой") } else { L("Only in this quality", "Только такого качества") },
                chips,
                p,
            )
        });
        let place = self.place_fields(window, p, cx);
        let all = btn("rl-all", Btn::Quiet, Size::Sm, Some(glyph::FILTER), L("All conditions\u{2026}", "Все условия\u{2026}"), false, p)
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(d) = this.draft.as_mut() {
                    d.like = None;
                    d.series = super::rules::Series::of(&d.rule.episode_filter);
                    this.page += 1;
                    this.ed_scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
                }
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .children(known)
            .child(name)
            .children(start)
            .children(marks)
            .child(place)
            .child(div().mt(px(14.)).flex().child(all))
            .into_any_element()
    }
}

impl Like {
    /// The rule of what is chosen; where it goes and which feeds it reads stay as in `base`.
    fn rule(&self, base: RssRule) -> RssRule {
        let made = self.release.rule(&self.name, &self.picked, self.from);
        RssRule {
            name: made.name,
            must_contain: made.must_contain,
            must_not_contain: made.must_not_contain,
            episode_filter: made.episode_filter,
            smart_filter: made.smart_filter,
            previously_matched: if self.only_new { self.days.clone() } else { Vec::new() },
            take_state: true,
            ..base
        }
    }
}

fn start_words(r: &Release, s: Start) -> String {
    let e = r.episode(s).unwrap_or_default();
    let season = r.season_number().unwrap_or(1);
    match s {
        Start::This => l2(format!("From this one, {e}"), format!("С этой, {e}")),
        Start::Next => l2(format!("From the next one, {e}"), format!("Со следующей, {e}")),
        Start::Season => match r.kind {
            Kind::Words { .. } => l2(format!("Only season {season}"), format!("Только сезон {season}")),
            _ => l2(format!("From the start of season {season}"), format!("С начала сезона {season}")),
        },
        Start::All => L("All seasons", "Все сезоны").to_owned(),
    }
}

/// Whether a rule takes such a title from one of these feeds, whatever it has taken before.
pub(super) fn takes(rule: &RssRule, title: &str, feeds: &[String]) -> bool {
    let fresh = RssRule {
        previously_matched: Vec::new(),
        last_match: None,
        ignore_days: 0,
        episode_filter: String::new(),
        ..rule.clone()
    };
    feeds.iter().any(|feed_id| {
        let item = bolttorrent_services::PreviewItem { id: "x", feed_id, title, when: 1 };
        bolttorrent_services::rule_preview(&fresh, &Default::default(), &[item]).is_ok_and(|ids| !ids.is_empty())
    })
}
