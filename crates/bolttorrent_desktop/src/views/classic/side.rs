//! The sidebar (`.t-side`, 214 px): the status groups, the two networks (the tab switch),
//! categories and trackers, each with its count. The chosen item of a section sits in a framed
//! highlight that slides from item to item.

use std::{collections::BTreeMap, rc::Rc};

use gpui_kit::{
    AnyElement, Context, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Kind, Link},
    i18n::L,
    model::SettingsSection,
    theme::{self, Palette},
    views::list::sort,
};

use super::{
    ClassicView, Frame, SIDE_W, Status, anim, site,
    ui::{self, cat_color, tok},
};

/// Height of an item and the step between items (`.t-f` and the 1 px gap of `.t-side`).
const ITEM_H: f32 = 29.;
const PITCH: f32 = 30.;

/// What an item shows on its left.
enum Mark {
    Icon(&'static str, Hsla),
    Dot(Hsla),
    Tag(Hsla),
}

type OnClick = Rc<dyn Fn(&mut ClassicView, &mut Context<ClassicView>)>;

struct Item {
    mark: Mark,
    label: String,
    count: usize,
    on: bool,
    click: OnClick,
}

fn status_mark(s: Status, p: &Palette) -> Mark {
    match s {
        Status::All => Mark::Icon("layers", p.text),
        Status::Downloading => Mark::Icon("arrow-down", p.blue),
        Status::Seeding => Mark::Icon("arrow-up", p.green),
        Status::Completed => Mark::Icon("check", p.green),
        Status::Paused => Mark::Icon("pause", p.gray),
        Status::Queued => Mark::Icon("clock", p.gray),
        Status::Checking => Mark::Icon("refresh-cw", p.amber),
        Status::Errors => Mark::Icon("triangle-alert", p.red),
    }
}

/// `.t-lab`: a section's small upper-case name, with something on its right.
fn label(text: &str, right: Option<AnyElement>, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .pt(px(12.))
        .pb(px(5.))
        .px(px(10.))
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_3)
        .child(text.to_uppercase())
        .children(right)
}

impl ClassicView {
    /// One section: its items over the highlight, which eases to the chosen one.
    fn section(
        &self,
        id: &str,
        items: Vec<Item>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let tk = tok(p);
        let on = items.iter().position(|i| i.on);
        let key = |what: &str| SharedString::from(format!("cl-side-{id}-{what}"));
        let y = anim::ease(
            window,
            cx,
            key("y"),
            on.unwrap_or(0) as f32 * PITCH,
            anim::SLIDE,
        );
        let shown = anim::fade(window, cx, key("a"), on.is_some(), anim::FADE);
        let mut list = div().relative().flex().flex_col().gap(px(1.)).child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(y))
                .h(px(ITEM_H))
                .rounded(px(7.))
                .bg(tk.card2.opacity(shown))
                .border_1()
                .border_color(p.line_2.opacity(shown))
                .when(!p.dark, |d| {
                    d.shadow(vec![gpui_kit::BoxShadow {
                        color: gpui_kit::black().opacity(0.04 * shown),
                        offset: gpui_kit::point(px(0.), px(1.)),
                        blur_radius: px(2.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
                }),
        );
        for (i, it) in items.into_iter().enumerate() {
            let hover_bg = p.raise_2;
            let fg = if it.on { p.text } else { p.text_2 };
            let mark = match it.mark {
                Mark::Icon(name, c) => theme::svg_icon(name, 14., c).into_any_element(),
                Mark::Dot(c) => div()
                    .flex_shrink_0()
                    .mx(px(3.))
                    .size(px(8.))
                    .rounded_full()
                    .bg(c)
                    .into_any_element(),
                Mark::Tag(c) => div()
                    .flex_shrink_0()
                    .mx(px(2.5))
                    .size(px(9.))
                    .rounded(px(3.))
                    .bg(c)
                    .into_any_element(),
            };
            let click = it.click.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("cl-side-{id}-{i}")))
                    .relative()
                    .h(px(ITEM_H))
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(10.))
                    .rounded(px(7.))
                    .text_color(fg)
                    .cursor_pointer()
                    .when(!it.on, |d| d.hover(move |s| s.bg(hover_bg)))
                    .active(|s| s.opacity(0.8))
                    .child(mark)
                    .child(div().flex_1().min_w_0().truncate().child(it.label))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.5))
                            .text_color(p.text_3)
                            .child(it.count.to_string()),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| click(this, cx))),
            );
        }
        list
    }

    pub(super) fn render_side(
        &self,
        f: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let stats = f.stats_open;

        // Status.
        let statuses: Vec<Item> = Status::ALL
            .into_iter()
            .map(|s| Item {
                mark: status_mark(s, &p),
                label: s.label().to_owned(),
                count: f.all.iter().filter(|t| s.passes(t)).count(),
                on: !stats && self.status == s,
                click: Rc::new(
                    move |this: &mut ClassicView, cx: &mut Context<ClassicView>| {
                        this.status = s;
                        this.model.update(cx, |m, cx| {
                            m.close_stats(cx);
                            m.set_picked(Vec::new(), cx);
                        });
                        cx.notify();
                    },
                ),
            })
            .collect();

        // Networks: the tab switch.
        let vpn = match m.snap.as_deref().map(|s| &s.link) {
            Some(Link::Up { adapter, .. }) => adapter.clone(),
            _ => m
                .app
                .as_ref()
                .map(|a| a.interface.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "TorrentVPN".to_owned()),
        };
        let nets: Vec<Item> = [Kind::Intake, Kind::Air]
            .into_iter()
            .map(|k| Item {
                mark: Mark::Dot(if k == Kind::Intake { p.blue } else { p.green }),
                label: match k {
                    Kind::Intake => ui::net_name(k).to_owned(),
                    Kind::Air => format!("{} · {vpn}", ui::net_name(k)),
                },
                count: m.torrents_of(k).len(),
                on: !stats && f.mode == k,
                click: Rc::new(
                    move |this: &mut ClassicView, cx: &mut Context<ClassicView>| {
                        this.model.update(cx, |m, cx| m.set_mode(k, cx));
                        cx.notify();
                    },
                ),
            })
            .collect();

        // Categories: those of Settings, then those only torrents have.
        let mut cats: Vec<String> = m
            .snap
            .as_deref()
            .map(|s| {
                s.settings
                    .categories
                    .iter()
                    .map(|c| c.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        for t in &f.all {
            if let Some(c) = &t.category
                && !cats.contains(c)
            {
                cats.push(c.clone());
            }
        }
        let cat_items: Vec<Item> = cats
            .into_iter()
            .map(|c| {
                let count = f
                    .all
                    .iter()
                    .filter(|t| t.category.as_deref() == Some(c.as_str()))
                    .count();
                let name = c.clone();
                Item {
                    mark: Mark::Tag(cat_color(&c, &p)),
                    on: self.category.as_deref() == Some(c.as_str()),
                    label: c,
                    count,
                    click: Rc::new(
                        move |this: &mut ClassicView, cx: &mut Context<ClassicView>| {
                            this.category = if this.category.as_deref() == Some(name.as_str()) {
                                None
                            } else {
                                Some(name.clone())
                            };
                            this.model.update(cx, |m, cx| m.close_stats(cx));
                            cx.notify();
                        },
                    ),
                }
            })
            .collect();

        // Trackers, by site, the busiest first.
        let mut sites: BTreeMap<String, usize> = BTreeMap::new();
        for t in &f.all {
            let mut mine: Vec<String> = t.trackers.iter().map(|x| site(&x.host)).collect();
            mine.sort();
            mine.dedup();
            for s in mine {
                *sites.entry(s).or_default() += 1;
            }
        }
        let mut sites: Vec<(String, usize)> = sites.into_iter().collect();
        sites.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| sort::cmp_names(&a.0, &b.0, false))
        });
        let tracker_items: Vec<Item> = sites
            .into_iter()
            .take(8)
            .map(|(s, count)| {
                let name = s.clone();
                Item {
                    mark: Mark::Icon("globe", p.text_3),
                    on: self.tracker.as_deref() == Some(s.as_str()),
                    label: s,
                    count,
                    click: Rc::new(
                        move |this: &mut ClassicView, cx: &mut Context<ClassicView>| {
                            this.tracker = if this.tracker.as_deref() == Some(name.as_str()) {
                                None
                            } else {
                                Some(name.clone())
                            };
                            this.model.update(cx, |m, cx| m.close_stats(cx));
                            cx.notify();
                        },
                    ),
                }
            })
            .collect();

        let hover = p.text;
        let add_cat = div()
            .id("cl-side-add-cat")
            .px(px(4.))
            .rounded(px(4.))
            .cursor_pointer()
            .hover(move |s| s.text_color(hover))
            .child("+")
            .tooltip(ui::tip(L(
                "Categories are in Settings → Folders",
                "Категории — в настройках, раздел «Папки»",
            )))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_settings(true, Some(SettingsSection::Folders), cx)
                });
            }))
            .into_any_element();

        let has_cats = !cat_items.is_empty();
        let has_trackers = !tracker_items.is_empty();
        let mut side = div()
            .id("cl-side")
            .flex_shrink_0()
            .w(px(SIDE_W))
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.side_scroll)
            .bg(p.bg_2)
            .border_r_1()
            .border_color(p.line)
            .px(px(8.))
            .pt(px(0.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .child(label(L("Status", "Статус"), None, &p))
            .child(self.section("status", statuses, &p, window, cx))
            .child(label(L("Network", "Сеть"), None, &p))
            .child(self.section("net", nets, &p, window, cx))
            .child(label(L("Categories", "Категории"), Some(add_cat), &p));
        if has_cats {
            side = side.child(self.section("cat", cat_items, &p, window, cx));
        } else {
            side = side.child(
                div()
                    .px(px(10.))
                    .py(px(4.))
                    .text_size(px(11.5))
                    .text_color(p.text_3)
                    .child(L("None yet", "Пока нет")),
            );
        }
        if has_trackers {
            side = side
                .child(label(L("Trackers", "Трекеры"), None, &p))
                .child(self.section("trk", tracker_items, &p, window, cx));
        }
        side.into_any_element()
    }
}
