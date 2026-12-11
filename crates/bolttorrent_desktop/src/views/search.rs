//! Search (components/Search.tsx): a query to the owner's Torznab indexers (Jackett, Prowlarr);
//! what is picked downloads to Intake. `AppModel::search_query` (`--q`) is the demo's query, run
//! once when the window opens.

use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, FontWeight,
    InteractiveElement as _, InteractiveText, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, StyledText, Subscription, TextRun,
    UnderlineStyle, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Indexer, Kind, SearchResponse, SearchResult},
    format::{bytes, when},
    i18n::{L, count},
    model::{AppModel, Gate, SettingsSection},
    theme::{self, Palette, glyph},
    views::{
        dialogs::{
            Btn, DIALOG_EDGE, DIALOG_TOP, DialogFocus, Frame, Shown, Size, btn, dialog, glyph_el,
            spinner, tinted, tip, wait,
        },
        rss::{
            cell, empty_state, full_date, fx_title, l2, source_of, th, thead, tint_btn, trow,
            unix_now,
        },
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortKey {
    Seeders,
    Size,
    Date,
}

impl SortKey {
    fn of(self, r: &SearchResult) -> i128 {
        match self {
            SortKey::Seeders => r.seeders.map_or(-1, i128::from),
            SortKey::Size => r.size.map_or(-1, i128::from),
            SortKey::Date => r.pub_unix.map_or(-1, i128::from),
        }
    }
}

/// Biggest, most seeded or newest first; unknown values last; ties keep the indexers' order.
pub fn sorted(results: &[SearchResult], key: SortKey) -> Vec<SearchResult> {
    let mut v = results.to_vec();
    v.sort_by_key(|r| std::cmp::Reverse(key.of(r)));
    v
}

pub struct SearchView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    presence: Shown<()>,
    query: Option<Entity<InputState>>,
    _subs: Vec<Subscription>,
    shown: bool,
    /// Bumped when the window closes: a late list of indexers is dropped.
    era: u64,
    indexers: Option<Vec<Indexer>>,
    failed: bool,
    /// The query that was asked, for the footer and "nothing found".
    asked: String,
    busy: bool,
    res: Option<SearchResponse>,
    sort: SortKey,
    /// Counts searches: an older one that answers late doesn't replace a newer one.
    seq: u64,
    demo_ran: bool,
    focus_query: bool,
    /// The demo's query, typed into the box on the next frame.
    pending_text: Option<String>,
}

impl SearchView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            presence: Shown::default(),
            query: None,
            _subs: Vec::new(),
            shown: false,
            era: 0,
            indexers: None,
            failed: false,
            asked: String::new(),
            busy: false,
            res: None,
            sort: SortKey::Seeders,
            seq: 0,
            demo_ran: false,
            focus_query: false,
            pending_text: None,
        }
    }

    fn ensure_query(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(q) = &self.query {
            return q.clone();
        }
        let q = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L(
                "Name of a release, such as ubuntu 24.04",
                "Название раздачи, например ubuntu 24.04",
            ))
        });
        self._subs
            .push(cx.subscribe(&q, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.run(None, cx),
                _ => {}
            }));
        self.query = Some(q.clone());
        q
    }

    fn text(&self, cx: &Context<Self>) -> String {
        self.query
            .as_ref()
            .map(|q| q.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.open_search(false, cx));
    }

    fn open_search_settings(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            m.open_search(false, cx);
            m.open_settings(true, Some(SettingsSection::Search), cx);
        });
    }

    fn download(&mut self, link: String, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            m.open_search(false, cx);
            m.open_gate(
                Some(Gate {
                    kind: Kind::Intake,
                    source: Some(source_of(&link)),
                }),
                cx,
            );
        });
    }

    /// Asks the indexers (`text`: the demo's query; else what is typed).
    fn run(&mut self, text: Option<String>, cx: &mut Context<Self>) {
        let query = text.unwrap_or_else(|| self.text(cx)).trim().to_owned();
        if query.is_empty() || self.busy && query == self.asked {
            return;
        }
        self.seq += 1;
        let id = self.seq;
        self.busy = true;
        self.asked = query.clone();
        let call = self.model.read(cx).backend().search(query, None);
        let task = self.model.update(cx, |m, cx| {
            m.act(L("Couldn't search", "Не удалось выполнить поиск"), call, cx)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = task.await;
            let _ = this.update(cx, |this, cx| {
                if id != this.seq {
                    return;
                }
                this.busy = false;
                if let Some(r) = r {
                    this.res = Some(r);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let era = self.era;
        let call = self.model.read(cx).backend().indexers();
        let task = self.model.update(cx, |m, cx| {
            m.act(
                L(
                    "Couldn't read the indexers",
                    "Не удалось прочитать индексаторы",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.era != era {
                    return;
                }
                let Some(list) = r else {
                    this.failed = true;
                    cx.notify();
                    return;
                };
                let any_on = list.iter().any(|x| x.enabled);
                this.indexers = Some(list);
                this.focus_query = any_on;
                // The demo starts with a query (`--q ubuntu`): type it and search, once.
                let (demo, q) = {
                    let m = this.model.read(cx);
                    (m.is_demo(), m.search_query.trim().to_owned())
                };
                if demo && !this.demo_ran && any_on && !q.is_empty() {
                    this.demo_ran = true;
                    this.pending_text = Some(q.clone());
                    this.run(Some(q), cx);
                }
                this.demo_ran = true;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SearchView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.model.read(cx).search_open;
        let opened = self.focus.sync(open, window, cx);
        let query = self.ensure_query(window, cx);
        if !open && self.shown {
            self.shown = false;
            self.era += 1;
        }
        // The results stay as they were while the dialog leaves.
        let Some(at) = self.presence.tick_open(open, window, cx) else {
            return div().into_any_element();
        };
        if open && (opened || !self.shown) {
            self.shown = true;
            self.failed = false;
            self.load(cx);
        }
        if let Some(t) = self.pending_text.take() {
            query.update(cx, |s, cx| s.set_value(t, window, cx));
        }
        if open && std::mem::take(&mut self.focus_query) {
            let h = query.clone();
            window.defer(cx, move |window, cx| {
                h.update(cx, |s, cx| s.focus(window, cx))
            });
        }

        let p = tinted(&theme::colors(cx), Kind::Intake);
        // The window's height less the dialog's header, footer and its room around it.
        let body_h = (window.viewport_size().height.as_f32() - 202. - DIALOG_TOP - DIALOG_EDGE)
            .clamp(340., 560.);
        let enabled: Vec<String> = self
            .indexers
            .iter()
            .flatten()
            .filter(|x| x.enabled)
            .map(|x| x.name.clone())
            .collect();
        let rows = self
            .res
            .as_ref()
            .map(|r| sorted(&r.results, self.sort))
            .unwrap_or_default();

        let body: AnyElement = match &self.indexers {
            None if self.failed => empty_state(
                glyph::WARNING,
                L(
                    "Couldn't read the indexers",
                    "Не удалось прочитать индексаторы",
                ),
                L(
                    "BoltTorrent's engine didn't answer. Try again in a moment.",
                    "Движок BoltTorrent не ответил. Повторите через минуту.",
                ),
                Some(
                    btn(
                        "sx-retry",
                        Btn::Primary,
                        Size::Md,
                        Some(glyph::REFRESH),
                        L("Try again", "Повторить"),
                        false,
                        &p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.failed = false;
                        this.load(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
                ),
                &p,
            )
            .into_any_element(),
            None => wait(
                "sx-wait",
                L("Reading the indexers\u{2026}", "Читаем индексаторы\u{2026}"),
                &p,
            )
            .into_any_element(),
            Some(list) if enabled.is_empty() => {
                let none = list.is_empty();
                empty_state(
                    glyph::SEARCH,
                    if none {
                        L("No indexers yet", "Индексаторов пока нет")
                    } else {
                        L("All indexers are off", "Все индексаторы выключены")
                    },
                    if none {
                        L(
                            "Add a Torznab indexer (Jackett or Prowlarr) in Settings \u{2192} Search. Then search here and download what you pick to Intake.",
                            "Добавьте индексатор Torznab (Jackett или Prowlarr) в настройках, раздел «Поиск». Потом ищите здесь и скачивайте выбранное в Приёмную.",
                        )
                    } else {
                        L(
                            "Turn one on in Settings \u{2192} Search to search here.",
                            "Включите хотя бы один в настройках, раздел «Поиск», чтобы искать здесь.",
                        )
                    },
                    Some(
                        btn(
                            "sx-settings",
                            Btn::Primary,
                            Size::Md,
                            Some(glyph::SETTINGS),
                            if none {
                                L("Add an indexer", "Добавить индексатор")
                            } else {
                                L("Open search settings", "Открыть настройки поиска")
                            },
                            false,
                            &p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.open_search_settings(cx)))
                        .into_any_element(),
                    ),
                    &p,
                )
                .into_any_element()
            }
            Some(_) => self.render_results(&query, &enabled, &rows, window, &p, cx),
        };

        let mut footer = vec![
            div()
                .flex_1()
                .text_size(theme::fs(13.))
                .text_color(p.text_2)
                .when(self.res.is_some() && !rows.is_empty(), |d| {
                    let n = count(
                        rows.len() as u64,
                        ["result", "results"],
                        ["результат", "результата", "результатов"],
                    );
                    let asked = &self.asked;
                    d.child(l2(
                        format!("{n} for \u{201c}{asked}\u{201d}"),
                        format!("{n} по запросу «{asked}»"),
                    ))
                })
                .into_any_element(),
        ];
        if self.indexers.as_ref().is_some_and(|l| !l.is_empty()) {
            footer.push(
                btn(
                    "sx-edit",
                    Btn::Quiet,
                    Size::Md,
                    Some(glyph::SETTINGS),
                    L("Edit indexers", "Изменить индексаторы"),
                    false,
                    &p,
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_search_settings(cx)))
                .into_any_element(),
            );
        }
        footer.push(
            btn(
                "sx-close",
                Btn::Ghost,
                Size::Md,
                None,
                L("Close", "Закрыть"),
                false,
                &p,
            )
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .into_any_element(),
        );

        dialog(
            Frame {
                id: "search",
                width: 1060.,
                title: L("Search", "Поиск").into(),
                sub: Some(
                    L(
                        "In your Torznab indexers, such as Jackett or Prowlarr. What you pick downloads to Intake; Air never searches.",
                        "По вашим индексаторам Torznab, например Jackett или Prowlarr. Выбранное качается в Приёмную; Эфир в поиске не участвует.",
                    )
                    .into(),
                ),
                body: div()
                    .h(px(body_h))
                    .flex()
                    .flex_col()
                    .child(body)
                    .into_any_element(),
                footer: Some(footer),
                at,
                body_scrolls: false,
            },
            &self.focus.handle,
            &p,
            window,
            cx,
            Rc::new(|this: &mut Self, window, cx| this.close(window, cx)),
        )
    }
}

impl SearchView {
    /// The query bar, the indexers' errors, then the hint, "nothing found" or the table.
    fn render_results(
        &self,
        query: &Entity<InputState>,
        enabled: &[String],
        rows: &[SearchResult],
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = query.focus_handle(cx).contains_focused(window, cx);
        let typed = !self.text(cx).trim().is_empty();
        let off = self.busy || !typed;
        let submit = if self.busy {
            // The spinner goes before the label, as in Search.tsx.
            btn("sx-go", Btn::Primary, Size::Md, None, "", true, p)
                .gap(px(6.))
                .child(spinner("sx-busy", 14., p))
                .child(L("Searching\u{2026}", "Ищем\u{2026}"))
        } else {
            btn(
                "sx-go",
                Btn::Primary,
                Size::Md,
                Some(glyph::SEARCH),
                L("Search", "Найти"),
                off,
                p,
            )
        }
        .h(px(36.));
        let bar = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .mb(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(36.))
                    .rounded(theme::r(6.))
                    .bg(p.raise_2)
                    .border_1()
                    .border_color(if focused {
                        p.k
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(p.text_3)
                    .child(glyph_el(glyph::SEARCH, 12.))
                    .child(
                        div().flex_1().min_w_0().text_color(p.text).child(
                            Input::new(query)
                                .appearance(false)
                                .bordered(false)
                                .h(px(32.))
                                .px_0()
                                .text_size(theme::fs(14.)),
                        ),
                    ),
            )
            .child(submit.when(!off, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.run(None, cx)))
            }));

        let mut out = div().flex_1().min_h_0().flex().flex_col().child(bar);

        if let Some(res) = &self.res
            && !res.errors.is_empty()
        {
            let mut errs = div().flex_shrink_0().flex().flex_col();
            for (i, e) in res.errors.iter().enumerate() {
                errs = errs.child(self.error_line(i, &e.indexer, &e.error, p));
            }
            out = out.child(errs);
        }

        let hint = |title: String, text: String, action: Option<AnyElement>| {
            empty_state(glyph::SEARCH, title, text, action, p).into_any_element()
        };
        let rest = match &self.res {
            None => {
                let n = count(
                    enabled.len() as u64,
                    ["indexer", "indexers"],
                    ["индексатор", "индексатора", "индексаторов"],
                );
                let names = enabled.join(", ");
                let ru_n = if enabled.len() == 1 {
                    "индексатор".to_owned()
                } else {
                    n.clone()
                };
                hint(
                    L("What are you looking for?", "Что ищем?").to_owned(),
                    l2(
                        format!("Type a name and press Enter. BoltTorrent asks {n}: {names}."),
                        format!(
                            "Введите название и нажмите Enter. BoltTorrent спросит {ru_n}: {names}."
                        ),
                    ),
                    None,
                )
            }
            Some(res) if rows.is_empty() => {
                let asked = &self.asked;
                // The way on: back to the box, its words ready to change.
                let q = query.clone();
                let again = btn(
                    "sx-again",
                    Btn::Ghost,
                    Size::Md,
                    Some(glyph::SEARCH),
                    L("Change the query", "Изменить запрос"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |_, _, window, cx| {
                    q.update(cx, |s, cx| s.focus(window, cx));
                }))
                .into_any_element();
                hint(
                    l2(
                        format!("Nothing found for \u{201c}{asked}\u{201d}"),
                        format!("По запросу «{asked}» ничего нет"),
                    ),
                    if res.errors.is_empty() {
                        L("Try fewer or other words.", "Попробуйте меньше слов или другие.")
                    } else {
                        L(
                            "Try fewer or other words. Some indexers didn't answer: see above.",
                            "Попробуйте меньше слов или другие. Часть индексаторов не ответила — см. выше.",
                        )
                    }
                    .to_owned(),
                    Some(again),
                )
            }
            Some(_) => self.render_table(rows, p, cx),
        };
        out.child(rest).into_any_element()
    }

    /// `.g-err`: an indexer that didn't answer, with a link to its settings.
    fn error_line(&self, i: usize, indexer: &str, error: &str, p: &Palette) -> Div {
        let lead = format!("{indexer}: ");
        let mid = format!(
            "{}. {}",
            error.trim_end_matches('.'),
            L(
                "Check that it's running, and its address and API key in ",
                "Проверьте, что он запущен, и его адрес и API-ключ в ",
            )
        );
        let link = L("Settings \u{2192} Search", "настройках поиска");
        let text = format!("{lead}{mid}{link}.");
        let font = gpui_kit::font(theme::font_text());
        let run = |len: usize, color, weight, underline: bool| TextRun {
            len,
            font: gpui_kit::Font {
                weight,
                ..font.clone()
            },
            color,
            background_color: None,
            underline: underline.then_some(UnderlineStyle {
                thickness: px(1.),
                color: Some(p.k),
                wavy: false,
            }),
            strikethrough: None,
        };
        let start = lead.len() + mid.len();
        let runs = vec![
            run(indexer.len(), p.text, FontWeight::SEMIBOLD, false),
            run(
                lead.len() - indexer.len(),
                p.text,
                FontWeight::NORMAL,
                false,
            ),
            run(mid.len(), p.text, FontWeight::NORMAL, false),
            run(link.len(), p.k, FontWeight::NORMAL, true),
            run(1, p.text, FontWeight::NORMAL, false),
        ];
        let model = self.model.clone();
        let styled = StyledText::new(text).with_runs(runs);
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .mb(px(8.))
            .rounded(theme::r(8.))
            .bg(p.red.opacity(0.12))
            .text_size(theme::fs(12.))
            .line_height(theme::fs(17.))
            .text_color(p.red)
            .child(glyph_el(glyph::WARNING, 14.))
            .child(div().flex_1().min_w_0().child(
                InteractiveText::new(SharedString::from(format!("sx-err-{i}")), styled).on_click(
                    std::iter::once(start..start + link.len()).collect(),
                    move |_, _, cx| {
                        model.update(cx, |m, cx| {
                            m.open_search(false, cx);
                            m.open_settings(true, Some(SettingsSection::Search), cx);
                        });
                    },
                ),
            ))
    }

    fn render_table(
        &self,
        rows: &[SearchResult],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The fixed columns as wide as their longest header or value, so the names take the
        // rest and wrap less; a long indexer name is cut (its whole name on hover).
        const W_SIZE: f32 = 84.;
        const W_SEED: f32 = 80.;
        const W_LEECH: f32 = 72.;
        const W_IX: f32 = 180.;
        const W_DATE: f32 = 88.;
        const W_ACT: f32 = 116.;
        let now = unix_now();
        let sort_head = |label: &str, key: SortKey, w: f32, right: bool, cx: &mut Context<Self>| {
            let on = self.sort == key;
            let hover = p.text;
            div()
                .id(SharedString::from(format!("sx-th-{key:?}")))
                .w(px(w))
                .flex_shrink_0()
                .px(px(8.))
                .py(px(7.))
                .flex()
                .items_center()
                .gap(px(4.))
                .when(right, |d| d.justify_end())
                .cursor_pointer()
                .text_color(if on { p.text } else { p.text_3 })
                .hover(move |s| s.text_color(hover))
                .child(label.to_owned())
                .when(on, |d| d.child(glyph_el(glyph::CHEVRON_DOWN, 9.)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sort = key;
                    cx.notify();
                }))
        };
        let head = thead(p)
            .child(th(L("Title", "Название"), None, false))
            .child(sort_head(
                L("Size", "Размер"),
                SortKey::Size,
                W_SIZE,
                true,
                cx,
            ))
            .child(sort_head(
                L("Seeders", "Сиды"),
                SortKey::Seeders,
                W_SEED,
                true,
                cx,
            ))
            .child(th(L("Leechers", "Личи"), Some(W_LEECH), true))
            .child(th(L("Indexer", "Индексатор"), Some(W_IX), false))
            .child(sort_head(
                L("Date", "Дата"),
                SortKey::Date,
                W_DATE,
                false,
                cx,
            ))
            .child(div().w(px(W_ACT)).flex_shrink_0());
        let dash = || "\u{2014}".to_owned();
        let mut body = div()
            .id("sx-rows")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col();
        for (i, r) in rows.iter().enumerate() {
            let link = r.link.clone();
            let date = match r.pub_unix {
                Some(t) => div()
                    .id(("sx-date", i))
                    .whitespace_nowrap()
                    .child(when(t, now))
                    .tooltip(tip(full_date(t)))
                    .into_any_element(),
                None => div().child(dash()).into_any_element(),
            };
            body = body.child(
                trow(("sx-r", i), p)
                    .child(cell(None, false).child(fx_title(r.title.clone(), false, p)))
                    .child(
                        cell(Some(W_SIZE), true)
                            .whitespace_nowrap()
                            .child(r.size.map(bytes).unwrap_or_else(dash)),
                    )
                    .child(cell(Some(W_SEED), true).child(match r.seeders {
                        Some(n) => {
                            let (fg, bg) = if n >= 50 {
                                (p.green, p.green.opacity(0.14))
                            } else if n > 0 {
                                (p.text_2, p.raise_2)
                            } else {
                                (p.amber, p.amber.opacity(0.14))
                            };
                            div()
                                .px(px(7.))
                                .py(px(2.))
                                .rounded_full()
                                .bg(bg)
                                .border_1()
                                .border_color(fg.opacity(0.25))
                                .text_size(theme::fs(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(n.to_string())
                                .into_any_element()
                        }
                        None => div().text_color(p.text_3).child(dash()).into_any_element(),
                    }))
                    .child(
                        cell(Some(W_LEECH), true)
                            .child(r.leechers.map_or_else(dash, |n| n.to_string())),
                    )
                    .child(
                        cell(Some(W_IX), false).child(
                            div()
                                .id(("sx-ix", i))
                                .truncate()
                                .text_color(p.text_2)
                                .child(r.indexer.clone())
                                .tooltip(tip(r.indexer.clone())),
                        ),
                    )
                    .child(cell(Some(W_DATE), false).child(date))
                    .child(
                        cell(Some(W_ACT), true).child(
                            tint_btn(
                                SharedString::from(format!("sx-dl-{i}")),
                                Size::Sm,
                                Some(glyph::DOWNLOAD),
                                L("Download", "Скачать"),
                                false,
                                p,
                            )
                            .tooltip(tip(l2(
                                format!("Download {}", r.title),
                                format!("Скачать {}", r.title),
                            )))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.download(link.clone(), cx)),
                            ),
                        ),
                    ),
            );
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(self.busy, |d| d.opacity(0.55))
            .child(head)
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(title: &str, size: Option<u64>, seeders: Option<u32>, date: Option<u64>) -> SearchResult {
        SearchResult {
            title: title.into(),
            size,
            seeders,
            leechers: None,
            link: format!("magnet:?dn={title}"),
            indexer: "Jackett".into(),
            pub_unix: date,
            info_url: None,
        }
    }

    #[test]
    fn sorts_biggest_first_and_unknown_last() {
        let list = vec![
            r("a", Some(5), None, Some(30)),
            r("b", None, Some(9), Some(10)),
            r("c", Some(7), Some(2), None),
        ];
        let titles = |k| {
            sorted(&list, k)
                .into_iter()
                .map(|x| x.title)
                .collect::<Vec<_>>()
        };
        assert_eq!(titles(SortKey::Seeders), ["b", "c", "a"]);
        assert_eq!(titles(SortKey::Size), ["c", "a", "b"]);
        assert_eq!(titles(SortKey::Date), ["a", "b", "c"]);
    }

    #[test]
    fn zero_seeders_sort_above_unknown() {
        let list = vec![r("x", None, None, None), r("y", None, Some(0), None)];
        let s = sorted(&list, SortKey::Seeders);
        assert_eq!(s[0].title, "y");
    }
}
