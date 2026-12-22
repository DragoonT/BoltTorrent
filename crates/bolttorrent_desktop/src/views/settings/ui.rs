//! The pieces every Settings page is built from.
//!
//! # «Группы» (round 11): how to build a page
//!
//! The «Группы» look. A page
//! is a column of **groups**. A group is a plain semibold heading (15.5 px, no caps, no dot), with
//! an optional scope tag such as «↓ Обычная сеть», over **one rounded card** that holds the group's
//! **rows**, one under another with hairlines between them. A row is a title (14 px medium), an
//! optional hint under it (12.5 px, quiet) and its control on the right. There is one row system for
//! everything: switches, numbers, folders, choices, lists, text areas.
//!
//! Everything saves the moment it changes. The frame (`mod.rs`) then shows «Сохранено: <title of
//! the row> · Отменить» at the bottom for 6 s; «Отменить» puts back what was there before.
//!
//! ## A page, step by step
//!
//! ```ignore
//! use super::{Key, Num, SettingsView, ui};
//!
//! pub(super) fn my_page(&mut self, s: &EngineSettings, p: &Palette, window: &mut Window,
//!                       cx: &mut Context<Self>) -> Div {
//!     let a = s.adding.clone();
//!     // The REAL defaults (bolttorrent_core / bolttorrent_services, see `defaults.rs`), never a
//!     // derive(Default) of a UI struct: they decide the «changed» marks.
//!     let d = AddingSettings::default();
//!
//!     // A switch: the whole row is the button.
//!     let paused = ui::switch_row("set-dl-paused", a.start_paused,
//!             L("Don't start downloads automatically", "Не начинать загрузку сразу"), p, window, cx)
//!         .hint(L("New downloads are added paused.", "Новые загрузки добавляются на паузе."))
//!         .on_click(cx.listener(|this, _, _, cx| {
//!             this.save_adding(cx, |a| a.start_paused = !a.start_paused)
//!         }))
//!         // Changed against the default: a dot after the title and «Вернуть как было».
//!         .changed(a.start_paused != d.start_paused, cx.listener(move |this, _, _, cx| {
//!             this.save_adding(cx, move |a| a.start_paused = d.start_paused)
//!         }));
//!
//!     // A number: «без предела» (or what empty means) and the unit sit inside the box; the
//!     // error replaces the hint in red; a click on the title puts the caret in the box.
//!     let queue = self.num_row(
//!         Num::new(Key::Downloads, L("Downloads at once", "Качать одновременно"),
//!                  Some(s.max_active_downloads))
//!             .hint(L("The rest wait in the queue.", "Остальные ждут в очереди."))
//!             .empty("3")
//!             .default(Some(3)),
//!         p, window, cx);
//!
//!     div().flex().flex_col()
//!         .child(ui::Group::new(L("When adding", "При добавлении")).row(paused).build(p))
//!         .child(ui::Group::new(L("Download queue", "Очередь загрузок")).intake(air)
//!             .row(queue).build(p))
//! }
//! ```
//!
//! ## The blocks
//!
//! * [`Group::new`]`(title)` → `.scope(tag)` / `.intake(air)` (the «↓ Обычная сеть» tag, only
//!   while Air is on; never write it into a heading), `.icon(name)` (16 px before the heading; never on rows),
//!   `.about(text)` (round 12, «Подписи»: one quiet line under the heading saying what the group
//!   is for, in plain words, no full stop; search finds it too), `.row(r)`, `.rows(iter)`,
//!   `.row_if(cond, || r)`, then `.build(p)`. Put the groups in order of how often they are
//!   needed. Nothing is folded away (round 26, the owner: «зачем какие-то разделы скрывать, если
//!   и так места достаточно?»): the rare rows come last in their group, the dependents of a
//!   switch that is off are dimmed (`.sub(false)`). A page that draws a group without [`Group`]
//!   uses [`group_frame`] inside [`part`] and, if a «Часто нужно» link points into it,
//!   [`jump_anchor`].
//! * [`part`]: every group is a part of its page, listed beside it («На этой странице», drawn by
//!   the frame where there is room): the part being read is lit there, a press goes to one.
//! * [`Row::new`]`(id, title)` → `.hint(..)`, `.error(Some(..))` (red, instead of the hint),
//!   `.warn(Some(..))` (amber, instead of the hint: a state to watch out for), `.control(el)`
//!   (right side), `.lead(el)` (before the title: a square check box),
//!   `.below(el)` (under the hint: a line of options), `.wide()` (the control under the text, the
//!   whole width: lists, text areas, grids, long choices), `.sub(parent_on)` (a dependent row:
//!   indented 40 px with a ⌐ connector; dimmed and inert while `parent_on` is false — keep it
//!   drawn, do not hide it), `.on_click(..)` (the whole row is a button), `.changed(is, reset)`,
//!   `.keywords("…")` (more words search finds it by), `.focus_on_label(handle)`, `.mono()` (a
//!   path as the title), `.link()` (a row that goes somewhere: hover shade), `.help(term)`
//!   (round 12, «Справка рядом»: a «?» after the title for a word people may not know; it opens a
//!   card with what it is, an example and when to change it, from `help.rs`; several terms in one
//!   card. A row with a «?» shows only the first sentence of its hint; the rest goes to the card).
//! * Ready rows: [`switch_row`] (on/off), [`check_row`] (a SQUARE tick box before the title, for
//!   items of a list: which notifications, which columns), `SettingsView::num_row`
//!   ([`super::Num`]: a number box with its unit and «без предела» inside), and
//!   `SettingsView::folder_row` (the one folder control: a path field with a folder icon, × inside
//!   it while there is a folder that may be cleared, and «Обзор…»; empty it reads «Не выбрана»).
//!   A control never keeps room for a button that is not there: the last thing of every row ends
//!   on the card's one right edge ([`acts`] for a row of quiet icon buttons).
//! * Controls for `.control(..)`: [`choice`] (segmented, content-sized), [`button`] (`.c-btn`),
//!   [`x_btn`] (a quiet × or other icon), [`folder_control`] ([`folder_control_open`]: one that
//!   is always set, opened by its tail), [`file_control`] (the same for a file: a python.exe),
//!   [`num_box`], [`text_box`] ([`text_box_inert`] in a dependent row), [`text_area`] (the frame
//!   of a `Textarea`), [`check_square`], [`switch_at`].
//!
//! ## Search
//!
//! The settings search finds **rows**, not sections. While it is active, `found.rs` builds every
//! page listed in `row_search()` in a search pass: [`Group::build`] then hands over all its rows
//! ([`Family`]: a row with its dependents) instead of drawing them, and `ask` says which answer
//! what was typed and how well: a wish of `sayings`, the title, the keywords, what stands over the
//! row, its hint. The best are shown first, live, under a crumb («Передача › Загрузки»), counted in
//! the menu; the sections without hits are dimmed. So: build the whole page from groups and rows
//! (what is not in a group is not searchable), and once it is, add its section to `row_search()` in
//! `mod.rs`. A page that needs data loaded on entry must load it in `load_for_search()` too. When
//! people call a row something its title does not say, give it a line in `sayings.rs`.
//! Pages not yet listed are found by section (a link row to the section).
//!
//! ## «Изменено вами» and «Часто нужно»
//!
//! The menu item «Изменено вами» runs a changed pass over the same pages: [`Group::build`] hands
//! over every row given a reset by `.changed(true, reset)`, and the frame lists them by section,
//! each with «Вернуть», plus «Вернуть всё» (undone by the toast). So `.changed(..)` is all a row
//! needs to be listed. «Часто нужно» (`section_often` in `mod.rs`) names 2–4 row ids a page
//! shows first as links; a link scrolls to the row and flashes it once.
//!
//! ## The toast and «Отменить»
//!
//! A saver calls `self.saved(undo, cx)` after it sent a change: `undo` puts the struct from
//! before the change back (only the fields that changed; `carry` / `carry_app` do that). The
//! central savers do it already: `edit_app`, `save_engine`, `save_adding`, `save_share`,
//! `save_rules`, the disk options, categories, the queue size, the ratio, the speed limits. A row
//! records its title when it is pressed (and `num_row` for its box), so the toast can name it.
//!
//! ## Rules
//!
//! Texts as `L("English", "Русский")`; sizes via `theme::fs(..)`, radii via `theme::r(..)`,
//! colours from the palette. No animation besides the switch knob, the toast's entrance, the
//! help card's short fade and the flash of a row «Часто нужно» brought into view. Pages are drawn
//! in both looks (Tablo, Classic), light and dark, 960×640 at 125 % text.
//!
//! # The older pieces
//!
//! The functions below the «Группы» section that are marked *Deprecated* (`row`, `group`,
//! `label`, `title`, `seg_item`, `chip`, …) draw the round-10 cards (`.set-row`, …). Every
//! page is on the blocks above now; the few still used here and there go when their last use
//! does. Do not use them in new code.

use crate::theme::KeyStop as _;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    Anchor, AnyElement, App, Bounds, ClickEvent, Div, Entity, FocusHandle, FontWeight,
    HighlightStyle, Hsla, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Pixels, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, StyledText,
    Window, anchored, canvas, deferred, div,
    prelude::FluentBuilder,
    px,
};

use super::{
    ask::{ABOUT_IT, Ask, Said},
    help::Term,
};
use crate::{
    i18n::L,
    motion,
    theme::{self, Palette},
    views::dialogs::{glyph_el, tip},
};

fn card_surface(d: Div, p: &Palette) -> Div {
    let d = d
        .rounded(theme::r(12.))
        .bg(p.raise)
        .border_1()
        .border_color(p.line);
    if p.dark {
        d
    } else {
        d.shadow(vec![gpui_kit::BoxShadow {
            color: gpui_kit::black().opacity(0.035),
            offset: gpui_kit::point(px(0.), px(1.)),
            blur_radius: px(3.),
            spread_radius: px(0.),
            inset: false,
        }])
    }
}

/// What a pass over a page is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The page is shown.
    Page,
    /// The page is searched, not shown.
    Search,
    /// The page's changed rows are collected for «Изменено вами», not shown; while such rows
    /// are drawn, «Вернуть» is a button of its own on each of them.
    Changed,
}

/// Where a row was laid out in the last frame (none until it is drawn).
pub type Spot = Rc<Cell<Option<Bounds<Pixels>>>>;

/// How a page of Settings is being built (`mod.rs` sets it around each page it builds).
///
/// * A page pass: the page is shown. `ask` is the search that led to it (empty: none); the words
///   of it are marked. `jump` is the row a «Часто нужно» link, a search or a link from elsewhere
///   in the window asked for: it tells its own cell where it was laid out.
/// * A search pass: the page is not shown. Groups hand over all their rows (`families`); which of
///   them answer, and in what order they stand, is the frame's business (`Family`, `ask`).
/// * A changed pass: groups hand the rows whose value differs from the default to `found`.
struct Pass {
    ask: Rc<Ask>,
    mode: Mode,
    /// The changed rows of a changed pass.
    found: Vec<Row>,
    /// Every row of a search pass.
    families: Vec<Family>,
    jump: Option<(SharedString, Spot)>,
}

impl Pass {
    fn new(ask: Rc<Ask>, mode: Mode) -> Self {
        Pass {
            ask,
            mode,
            found: Vec::new(),
            families: Vec::new(),
            jump: None,
        }
    }
}

/// A row with its dependents, as a search pass hands it over, and what stands over them.
pub struct Family {
    group: SharedString,
    about: SharedString,
    rows: Vec<Row>,
}

impl Family {
    /// What the row says for itself in the section called `section`, and what stands over it.
    fn said<'a>(&'a self, r: &'a Row, section: &'a str) -> Said<'a> {
        Said {
            title: &r.title,
            keywords: r.keywords,
            hint: r.hint.as_deref().unwrap_or_default(),
            wishes: super::sayings::of(&r.id),
            group: &self.group,
            about: &self.about,
            section,
        }
    }

    /// Shows `see` what each of its rows says.
    pub fn each_said(&self, section: &str, see: &mut dyn FnMut(&Said)) {
        self.rows.iter().for_each(|r| see(&self.said(r, section)));
    }

    /// How well one of its rows answers `ask` in the section called `section`.
    fn row_score(&self, i: usize, ask: &Ask, section: &str) -> Option<u16> {
        ask.score(&self.said(&self.rows[i], section))
    }

    /// Whether any of its rows answers.
    pub fn answers(&self, ask: &Ask, section: &str) -> bool {
        (0..self.rows.len()).any(|i| self.row_score(i, ask, section).is_some())
    }

    /// The family as an answer to `ask`; none when none of its rows is one.
    pub fn hit(self, ask: &Ask, section: &str) -> Option<Hit> {
        let scores: Vec<Option<u16>> =
            (0..self.rows.len()).map(|i| self.row_score(i, ask, section)).collect();
        let best = scores.iter().flatten().max().copied()?;
        Some(Hit { best, scores, rows: self.rows })
    }

    /// Each of its rows that answers, with how well.
    pub fn each(&self, ask: &Ask, section: &str) -> Vec<(u16, &Row)> {
        let at = |i| self.row_score(i, ask, section).map(|s| (s, &self.rows[i]));
        (0..self.rows.len()).filter_map(at).collect()
    }

    /// Its rows that say a word that starts with `q` (small letters), or all when what stands
    /// over them does, by id.
    #[cfg(test)]
    pub fn saying(&self, q: &str) -> Vec<String> {
        let over = [&self.group, &self.about].iter().any(|t| word_at(t, q).is_some());
        let says = |r: &&Row| {
            over || word_at(&r.title, q).is_some()
                || r.hint.as_ref().is_some_and(|h| word_at(h, q).is_some())
                || word_at(r.keywords, q).is_some()
        };
        self.rows.iter().filter(says).map(|r| r.id.to_string()).collect()
    }
}

/// A family that answers the search: how well its best row does, and each of them.
pub struct Hit {
    pub best: u16,
    scores: Vec<Option<u16>>,
    rows: Vec<Row>,
}

impl Hit {
    /// Its best row; of two alike the first, the one the others hang on.
    pub fn id(&self) -> SharedString {
        let i = self.scores.iter().position(|s| *s == Some(self.best)).unwrap_or(0);
        self.rows[i].id.clone()
    }

    /// The rows to show: the first one, and the dependents that answer with `least` or more; all
    /// of them when the first is what was asked for.
    pub fn rows(self, least: u16) -> Vec<Row> {
        let all = self.scores[0].is_some_and(|s| s >= ABOUT_IT);
        let keep = |(i, s): (usize, &Option<u16>)| i == 0 || all || s.is_some_and(|s| s >= least);
        let keep: Vec<bool> = self.scores.iter().enumerate().map(keep).collect();
        self.rows.into_iter().zip(keep).filter(|(_, k)| *k).map(|(r, _)| r).collect()
    }
}

/// `rows` in families: each row that hangs on none begins one.
fn families(group: &SharedString, about: &Option<SharedString>, rows: Vec<Row>) -> Vec<Family> {
    let mut out: Vec<Family> = Vec::new();
    for r in rows {
        match out.last_mut() {
            Some(f) if r.sub.is_some() => f.rows.push(r),
            _ => out.push(Family {
                group: group.clone(),
                about: about.clone().unwrap_or_default(),
                rows: vec![r],
            }),
        }
    }
    out
}

thread_local! {
    static PASS: RefCell<Option<Pass>> = const { RefCell::new(None) };
    /// The title of the row last pressed, and when: the toast «Сохранено: …» names it.
    static TOUCHED: RefCell<Option<(SharedString, Instant)>> = const { RefCell::new(None) };
    /// What the «?» of the rows need from the frame (`help_begin`).
    static HELP: RefCell<Option<HelpCtx>> = const { RefCell::new(None) };
    /// The row a «Часто нужно» link brought into view, and how strongly it is lit (1 → 0).
    static FLASH: RefCell<Option<(SharedString, f32)>> = const { RefCell::new(None) };
    /// The parts of the page being built, for its table of contents (`parts_begin`).
    static PARTS: RefCell<Option<Vec<Part>>> = const { RefCell::new(None) };
}

/// A part of a page, as the table of contents beside it lists it: its name, and where it was laid
/// out.
#[derive(Clone)]
pub struct Part {
    pub name: SharedString,
    /// Air's part where the regular network has one of the same name.
    pub air: bool,
    pub at: Spot,
}

/// From here on the parts of the page are written down ([`part`]).
pub fn parts_begin() {
    PARTS.with(|f| *f.borrow_mut() = Some(Vec::new()));
}

/// The parts of the page built since [`parts_begin`], from its top to its end.
pub fn parts_end() -> Vec<Part> {
    PARTS.with(|f| f.borrow_mut().take().unwrap_or_default())
}

/// The id [`flash`] takes for the whole part `nth` of the page.
pub fn part_id(nth: usize) -> SharedString {
    format!("part:{nth}").into()
}

/// `frame` ([`group_frame`]) as a part of its page: the table of contents lists it by `name`,
/// and a press there lights it for a moment.
pub fn part(name: impl Into<SharedString>, air: bool, frame: Div, p: &Palette) -> Div {
    let Some((at, nth)) = PARTS.with(|f| {
        let mut f = f.borrow_mut();
        let parts = f.as_mut()?;
        let (at, nth) = (Spot::default(), parts.len());
        parts.push(Part {
            name: name.into(),
            air,
            at: at.clone(),
        });
        Some((at, nth))
    }) else {
        return frame;
    };
    let id = part_id(nth);
    let lit = FLASH.with(|f| {
        (f.borrow().as_ref()).filter(|(i, v)| *i == id && *v > 0.001).map(|(_, v)| *v)
    });
    // The wash lies under the heading and the card, a little wider than both: a large area, so
    // half as strong as a row's.
    let tint = theme::mix(p.k, p.surface, if p.dark { 0.06 } else { 0.05 });
    div()
        .debug_selector(move || format!("set-part-at-{nth}"))
        .relative()
        .flex_shrink_0()
        .child(
            canvas(move |b, _, _| at.set(Some(b)), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .when_some(lit, |d, v| {
            d.child(
                div()
                    .absolute()
                    .top(px(GROUP_GAP - 10.))
                    .left(px(-12.))
                    .right(px(-12.))
                    .bottom(px(-12.))
                    .rounded(theme::r(18.))
                    .bg(tint.opacity(v)),
            )
        })
        .child(frame)
}

/// The page about to be built is shown; the words of `ask` (empty: none) are marked in it.
pub fn page_begin(ask: Rc<Ask>) {
    PASS.with(|f| *f.borrow_mut() = Some(Pass::new(ask, Mode::Page)));
}

/// On the page being built, the row `id` tells `at` where it was laid out (a «Часто нужно»
/// link scrolls to it).
pub fn page_jump(id: SharedString, at: Spot) {
    PASS.with(|f| {
        if let Some(f) = f.borrow_mut().as_mut() {
            f.jump = Some((id, at));
        }
    });
}

/// The page is built.
pub fn page_end() {
    PASS.with(|f| f.borrow_mut().take());
}

/// The page about to be built is searched, not shown.
pub fn search_begin() {
    PASS.with(|f| *f.borrow_mut() = Some(Pass::new(Rc::default(), Mode::Search)));
}

/// Every row of the page built since [`search_begin`], in order.
pub fn search_end() -> Vec<Family> {
    PASS.with(|f| f.borrow_mut().take().map(|f| f.families).unwrap_or_default())
}

/// The page about to be built gives up its changed rows (not shown).
pub fn changed_begin() {
    PASS.with(|f| *f.borrow_mut() = Some(Pass::new(Rc::default(), Mode::Changed)));
}

/// The page's rows whose value differs from the default, in order (not drawn yet: see
/// [`draw_changed`]).
pub fn changed_end() -> Vec<Row> {
    PASS.with(|f| f.borrow_mut().take().map(|f| f.found).unwrap_or_default())
}

/// A quiet text of the pages as it is shown, so that all of them end alike whoever wrote them: one
/// sentence has no full stop, several have each their own. The no-break spaces of `help::nb` too.
pub fn said(text: &str) -> SharedString {
    let text = text.trim_end();
    let bare = text.strip_suffix(crate::i18n::STOPS).filter(|t| !t.ends_with('.')).unwrap_or(text);
    let several = {
        let mut rest = bare.char_indices().peekable();
        let mut found = false;
        while let Some((i, c)) = rest.next() {
            let next = bare[i + c.len_utf8()..].trim_start();
            let gap = rest.peek().is_some_and(|(_, n)| n.is_whitespace());
            // Chinese writes no space between sentences.
            if matches!(c, '.' | '!' | '?' | '…') && gap && begins(next) || "。！？".contains(c) && !next.is_empty() {
                found = true;
                break;
            }
        }
        found
    };
    // An address or a folder at the end is not to be read with a stop in it.
    let last = bare.rsplit(char::is_whitespace).next().unwrap_or_default();
    let closed = bare.ends_with(['!', '?', '…', ':', '/', '\\', '！', '？', '：']) || last.contains("://") || last.contains(":\\");
    let stop = if bare.contains('。') { '。' } else { '.' };
    let text = if several && !closed { format!("{bare}{stop}") } else { bare.to_owned() };
    super::help::nb(&text).into()
}

/// Whether a sentence may begin so: with a capital, a figure or a sign that opens one.
fn begins(text: &str) -> bool {
    text.chars().next().is_some_and(|c| c.is_uppercase() || c.is_ascii_digit() || "«“\"∞".contains(c))
}

/// Changed rows drawn as one card for «Изменено вами»: each with «Вернуть» on view, a
/// dependent one as a row of its own (it can be put back even while its switch is off).
pub fn draw_changed(rows: Vec<Row>, p: &Palette) -> Vec<AnyElement> {
    changed_begin();
    let rows: Vec<Row> = rows
        .into_iter()
        .map(|mut r| {
            r.sub = None;
            r
        })
        .collect();
    let drawn = in_card(rows, p);
    PASS.with(|f| f.borrow_mut().take());
    drawn
}

// ---- «Справка рядом»: the «?» of a row and its card --------------------------------------------

/// A press on a row's «?» (`at`: where the mouse went down; None from the keyboard), or a
/// press beside its open card.
pub struct HelpPress {
    pub id: SharedString,
    pub at: Option<gpui_kit::Point<Pixels>>,
}

/// What a page's «?» do, from the frame.
pub type OnHelp = Rc<dyn Fn(&HelpPress, &mut Window, &mut App)>;

/// The focus handles of the «?» of the rows, one per row (Tab reaches them): made ahead by the
/// frame, which has the context to make them, and handed out as rows are drawn.
#[derive(Default)]
pub struct FocusPool {
    by_id: std::collections::HashMap<SharedString, FocusHandle>,
    spare: Vec<FocusHandle>,
}

impl FocusPool {
    /// At least `n` handles ready for rows not seen yet.
    pub fn top_up(&mut self, n: usize, mut make: impl FnMut() -> FocusHandle) {
        while self.spare.len() < n {
            self.spare.push(make());
        }
    }

    fn get(&mut self, id: &SharedString) -> Option<FocusHandle> {
        if let Some(h) = self.by_id.get(id) {
            return Some(h.clone());
        }
        let h = self.spare.pop()?;
        self.by_id.insert(id.clone(), h.clone());
        Some(h)
    }

}

/// What the «?» of the rows need while a frame is built: which card is out (`shown`: the row
/// and how far it is in, 0 → 1; `leaving`: on its way out, it takes no presses), what a press
/// on a «?» and a press beside the card do, and the focus handles.
pub struct HelpCtx {
    pub shown: Option<(SharedString, f32)>,
    pub leaving: bool,
    pub toggle: OnHelp,
    pub outside: OnHelp,
    pub focus: Rc<RefCell<FocusPool>>,
}

/// The frame about to be built: how the «?» of its rows work (None: they are drawn but do
/// nothing, as in a unit test).
pub fn help_begin(ctx: Option<HelpCtx>) {
    HELP.with(|h| *h.borrow_mut() = ctx);
}

/// The row a «Часто нужно» link brought into view is lit at `v` (1 → 0), or none is.
pub fn flash(row: Option<(SharedString, f32)>) {
    FLASH.with(|f| *f.borrow_mut() = row);
}

/// `rows` found for `ask`, drawn as one card's rows with its words marked.
pub fn draw_found(ask: Rc<Ask>, rows: Vec<Row>, p: &Palette) -> Vec<AnyElement> {
    page_begin(ask);
    let drawn = in_card(rows, p);
    page_end();
    drawn
}

/// Rows drawn for one card: the first and the last know they sit in its rounded corners.
fn in_card(rows: Vec<Row>, p: &Palette) -> Vec<AnyElement> {
    let n = rows.len();
    rows.into_iter()
        .enumerate()
        .map(|(i, r)| r.ends(i == 0, i + 1 == n).draw(p))
        .collect()
}

/// Whether the page being built is only searched or combed for changed rows (nothing of it
/// will be shown but the rows picked). A page can skip work that matters only on screen.
#[allow(dead_code)] // for the pages still to move
pub fn searching() -> bool {
    PASS.with(|f| f.borrow().as_ref().is_some_and(|f| f.mode != Mode::Page))
}

/// The search of the pass under way (empty: none) and what the pass is for.
fn pass_ask() -> (Rc<Ask>, Mode) {
    PASS.with(|f| f.borrow().as_ref().map_or((Rc::default(), Mode::Page), |f| (f.ask.clone(), f.mode)))
}

/// A row with `title` was pressed: a change saved soon after is named after it.
pub fn touch(title: SharedString) {
    TOUCHED.with(|t| *t.borrow_mut() = Some((title, Instant::now())));
}

/// The row pressed last, if it was pressed in the last few seconds; it is forgotten. (A folder
/// picker takes longer: `pick_path` keeps the name across it.)
pub fn take_touched() -> Option<SharedString> {
    TOUCHED.with(|t| {
        t.borrow_mut()
            .take()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(10))
            .map(|(name, _)| name)
    })
}

/// The row pressed last, kept (for a save that comes later, after a folder picker).
pub fn touched() -> Option<SharedString> {
    TOUCHED.with(|t| t.borrow().as_ref().map(|(name, _)| name.clone()))
}

/// Forgets the row pressed last (a press beside the rows).
pub fn untouch() {
    TOUCHED.with(|t| *t.borrow_mut() = None);
}

#[cfg(test)]
use crate::text_match::word_at;

/// Animated 38×22 pill toggle switch keyed by `id`: slides smoothly over `motion::TOGGLE`
/// (160ms ease-out) and jumps under reduced motion.
pub fn switch_at(
    id: impl Into<SharedString>,
    on: bool,
    p: &Palette,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let key = SharedString::from(format!("sw-{}", id.into()));
    let t = motion::tween(window, cx, key, if on { 1. } else { 0. }, motion::TOGGLE);
    switch_with_t(t, p)
}

/// `.c-sw`: a 38×22 track with a 16 px knob; off, a hairline ring inside the track (a shadow,
/// so it takes no room), on, the tab colour.
fn switch_with_t(t: f32, p: &Palette) -> Div {
    let t = t.clamp(0., 1.);
    let off_knob = if p.dark { p.text_2 } else { gpui_kit::white() };
    let off_track = if p.dark { p.raise_3 } else { p.line_2 };
    let knob = theme::mix(p.k_ink, off_knob, t);
    let track = theme::mix(p.k, off_track, t);
    div()
        .flex_shrink_0()
        .w(px(38.))
        .h(px(22.))
        .p(px(3.))
        .rounded_full()
        .bg(track)
        .shadow(vec![gpui_kit::BoxShadow {
            color: p.line_2.opacity(1. - t),
            offset: gpui_kit::point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
            inset: true,
        }])
        .flex()
        .items_center()
        .child(
            div()
                .ml(px(t * 16.))
                .size(px(16.))
                .rounded_full()
                .bg(knob)
                .shadow(vec![gpui_kit::BoxShadow {
                    color: gpui_kit::black().opacity(0.28),
                    offset: gpui_kit::point(px(0.), px(1.)),
                    blur_radius: px(2.),
                    spread_radius: px(0.),
                    inset: false,
                }]),
        )
}

/// How much the user's text size enlarges body text: 1 at 100 %, 1.25 at 125 %.
pub fn text_scale() -> f32 {
    f32::from(theme::fs(13.)) / 13.
}

/// *Deprecated: use the «Группы» blocks.* `.seg > button`; attach the click.
#[allow(dead_code)] // kept while pages move; no page of this branch uses it any more
pub fn seg_item(
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    seg_item_inner(id, None, text, on, p)
}

fn seg_item_inner(
    id: impl Into<SharedString>,
    svg: Option<&'static str>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let on_bg = if p.dark { p.raise_3 } else { gpui_kit::white() };
    let hover = p.text;
    // A press shows a hint of the picked segment's panel.
    let press = on_bg.opacity(0.5);
    div()
        .id(id.into())
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .py(px(5.))
        .px(px(8.))
        .rounded(theme::r(5.))
        .whitespace_nowrap()
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .key_stop()
        .map(|this| {
            if on {
                this.bg(on_bg)
                    .text_color(p.text)
                    .shadow(vec![gpui_kit::BoxShadow {
                        color: gpui_kit::black().opacity(if p.dark { 0.2 } else { 0.12 }),
                        offset: gpui_kit::point(px(0.), px(1.)),
                        blur_radius: px(2.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
            } else {
                this.text_color(p.text_2)
                    .hover(move |s| s.text_color(hover))
                    .active(move |s| s.text_color(hover).bg(press))
            }
        })
        .when_some(svg, |this, icon| {
            this.child(crate::theme::svg_icon_inherit(icon, 16.))
        })
        .child(text.into())
}

/// `.ibtn`: a 30 px glyph button with its label as a tooltip; attach the click.
#[allow(dead_code)] // kept while pages move; no page of this branch uses it any more
pub fn icon_btn(
    id: impl Into<SharedString>,
    g: char,
    label: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    div()
        .id(id.into())
        .flex_shrink_0()
        .size(px(30.))
        .rounded(theme::r(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .cursor_pointer()
        .key_stop()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .child(glyph_el(g, 16.))
        .tooltip(tip(label.into()))
}

/// *Deprecated: use the «Группы» blocks.* `.chip` (`.sch-days .chip`: at least 42 px, centred); attach the click.
pub fn chip(
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    div()
        .id(id.into())
        .flex_shrink_0()
        .h(px(26.))
        .min_w(px(42.))
        .px(px(10.))
        .rounded(theme::r(13.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .text_size(theme::fs(12.))
        .line_height(theme::fs(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .key_stop()
        .map(|this| {
            if on {
                this.bg(p.raise_3)
                    .text_color(p.text)
                    .border_color(gpui_kit::transparent_black())
            } else {
                this.text_color(p.text_2)
                    .border_color(p.line_2)
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            }
        })
        .child(text.into())
}

/// *Deprecated: use the «Группы» blocks.* `.cs`: a quiet paragraph (`lead`: `.set-lead`, 4 px above and under).
pub fn cs(text: impl Into<SharedString>, lead: bool, p: &Palette) -> Div {
    div()
        .mt(px(if lead { 4. } else { 8. }))
        .when(lead, |this| this.mb(px(4.)))
        .text_size(theme::fs(12.))
        .line_height(theme::fs(17.))
        .text_color(p.text_3)
        .child(text.into())
}

/// *Deprecated: use the «Группы» blocks.* `.set-group`: an elevated card holding a list of its own.
#[allow(dead_code)] // kept while pages move; no page uses it any more
pub fn group(p: &Palette) -> Div {
    card_surface(
        div()
            .flex()
            .flex_col()
            .px(px(16.))
            .py(px(13.))
            .mb(px(8.)),
        p,
    )
}

/// *Deprecated: use the «Группы» blocks.* `.set-none`: the line of an empty list.
pub fn none(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .px(px(12.))
        .py(px(10.))
        .text_size(theme::fs(12.))
        .line_height(theme::fs(16.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `.set-empty`: a dashed box with a glyph in the tab colour and a line.
pub fn empty(g: char, text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .mt(px(12.))
        .p(px(14.))
        .flex()
        .items_center()
        .gap(px(10.))
        .border_1()
        .border_dashed()
        .border_color(p.line_2)
        .rounded(theme::r(10.))
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
        .text_color(p.text_2)
        .child(theme::icon(g, 16., p.k))
        .child(div().flex_1().min_w_0().child(text.into()))
}

/// *Deprecated: use the «Группы» blocks.* `.set-bar`: a line of buttons under a list (`indent`: under a tick box).
#[allow(dead_code)] // kept while pages move; no page of this branch uses it any more
pub fn bar(indent: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(12.))
        .when(indent, |this| this.pl(px(28.)))
}

/// Keys as rounded `<kbd>` keycaps: "Ctrl+Shift+O" is one chord, ", " separates keys that do
/// things in turn ("Tab, ← / →"), " / " alternatives ("Ctrl+O / Ctrl+N"). A bare "," or "/" is
/// a key ("Ctrl+,").
pub fn kbd_chord(keys: &str, p: &Palette) -> Div {
    let keys = &crate::keys::chord(keys);
    let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
    for (gi, group) in keys.split(", ").enumerate() {
        if gi > 0 {
            row = row.child(
                div()
                    .text_size(theme::fs(11.))
                    .text_color(p.text_3)
                    .child(","),
            );
        }
        let mut g_div = div().flex().items_center().gap(px(4.));
        for (ai, alt) in group.split(" / ").enumerate() {
            if ai > 0 {
                g_div = g_div.child(
                    div()
                        .text_size(theme::fs(11.))
                        .text_color(p.text_3)
                        .child("/"),
                );
            }
            let mut chord = div().flex().items_center().gap(px(3.));
            for (ki, key) in alt.trim().split('+').enumerate() {
                if ki > 0 {
                    chord = chord.child(
                        div()
                            .text_size(theme::fs(10.))
                            .text_color(p.text_3)
                            .child("+"),
                    );
                }
                chord = chord.child(
                    div()
                        .px(px(7.))
                        .py(px(3.))
                        .rounded(theme::r(6.))
                        .bg(p.raise_2)
                        .border_1()
                        .border_color(p.line_2)
                        .shadow(vec![gpui_kit::BoxShadow {
                            color: gpui_kit::black().opacity(if p.dark { 0.35 } else { 0.10 }),
                            offset: gpui_kit::point(px(0.), px(1.)),
                            blur_radius: px(0.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                        .font_family(theme::font_mono())
                        .text_size(theme::fs(11.))
                        .line_height(theme::fs(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(key.trim().to_owned()),
                );
            }
            g_div = g_div.child(chord);
        }
        row = row.child(g_div);
    }
    row
}

// ==== «Группы»: the blocks of every page (round 11) ============================================

/// What a press on a row or on one of its buttons does: a page's `cx.listener(…)`.
pub type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// The room between a card's edge and what is in its rows.
pub const ROW_X: f32 = 20.;

/// The width a hint wraps at: about 85 characters, so most of them take one line.
pub fn hint_width() -> Pixels {
    px(47. * f32::from(theme::fs(12.5)))
}

/// `--field`: the background of a box (a number, a path, a text area).
pub fn field_bg(p: &Palette) -> Hsla {
    if p.dark {
        p.raise_2
    } else if p.look == crate::prefs::Look::Classic {
        gpui_kit::white()
    } else {
        p.raise
    }
}

/// A group of a page: a plain semibold heading (with an optional scope tag) over one card that
/// holds its rows. See the module's documentation.
pub struct Group {
    title: SharedString,
    scope: Option<(&'static str, SharedString)>,
    icon: Option<&'static str>,
    about: Option<SharedString>,
    rows: Vec<Row>,
}

impl FluentBuilder for Group {}

impl Group {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Group {
            title: title.into(),
            scope: None,
            icon: None,
            about: None,
            rows: Vec::new(),
        }
    }

    /// The icon before the heading (16 px, quiet): what the group is about at a glance.
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// «Что здесь»: one quiet line under the heading that says what the group holds, in plain
    /// words. The search finds it too (then the whole group answers).
    pub fn about(mut self, about: impl Into<SharedString>) -> Self {
        self.about = Some(said(&about.into()));
        self
    }

    /// A tag after the heading: a Lucide icon and a word (`.c-scope`).
    pub fn scope(mut self, icon: &'static str, text: impl Into<SharedString>) -> Self {
        self.scope = Some((icon, text.into()));
        self
    }

    /// «↓ Обычная сеть»: the group is about the regular network (Intake) only. Said while Air is
    /// on (`air`): alone, the network needs no name.
    pub fn intake(self, air: bool) -> Self {
        if air {
            self.scope("inbox", L("Regular network", "Обычная сеть"))
        } else {
            self
        }
    }

    /// «↑ Эфир»: the group is about Air only.
    pub fn air(self) -> Self {
        self.scope(AIR_ICON, L("Air", "Эфир"))
    }

    pub fn row(mut self, row: Row) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = Row>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// A row only when `cond` holds (it is made only then).
    #[allow(dead_code)] // for the pages still to move
    pub fn row_if(self, cond: bool, row: impl FnOnce() -> Row) -> Self {
        if cond { self.row(row()) } else { self }
    }

    /// The heading and the card; in a search pass, nothing: the rows go to the frame. In a
    /// changed pass those whose value is not the default do.
    pub fn build(self, p: &Palette) -> AnyElement {
        match pass_ask().1 {
            Mode::Search => {
                let found = families(&self.title, &self.about, self.rows);
                PASS.with(|f| {
                    if let Some(f) = f.borrow_mut().as_mut() {
                        f.families.extend(found);
                    }
                });
                return div().into_any_element();
            }
            Mode::Changed => {
                let rows = self.rows.into_iter().filter(|r| r.reset.is_some());
                PASS.with(|f| {
                    if let Some(f) = f.borrow_mut().as_mut() {
                        f.found.extend(rows);
                    }
                });
                return div().into_any_element();
            }
            Mode::Page => {}
        }
        if self.rows.is_empty() {
            return div().into_any_element();
        }
        let air = self.scope.as_ref().is_some_and(|(icon, _)| *icon == AIR_ICON);
        let rows = card(in_card(self.rows, p), p);
        let frame = group_frame(self.icon, self.title.clone(), self.scope, self.about, rows, p);
        part(self.title, air, frame, p).into_any_element()
    }
}

/// The icon of the tag «↑ Эфир».
const AIR_ICON: &str = "radio-tower";

/// The room over a group: more than anything inside one takes, so a page reads as a few blocks.
pub const GROUP_GAP: f32 = 36.;

/// A group on its page: its heading (the icon, the words, the scope tag), the «что здесь» line
/// and `content` (its card) under them.
pub fn group_frame(
    icon: Option<&'static str>,
    title: impl IntoElement,
    scope: Option<(&'static str, SharedString)>,
    about: Option<SharedString>,
    content: impl IntoElement,
    p: &Palette,
) -> Div {
    let iconed = icon.is_some();
    div()
        .pt(px(GROUP_GAP))
        .flex()
        .flex_col()
        .child(heading_with(icon, title, scope, p))
        .when_some(about, |d, a| d.child(about_line(a, iconed, p)))
        .child(div().mt(px(12.)).child(content))
}

/// A quiet line of the page that is no group («Часто нужно»).
pub fn line_frame(label: &'static str, content: Div, p: &Palette) -> Div {
    div()
        .mt(px(20.))
        .flex()
        .items_start()
        .text_size(theme::fs(12.5))
        .line_height(theme::fs(18.))
        .child(
            div()
                .flex_shrink_0()
                .ml(px(2.))
                .mr(px(14.))
                .text_color(p.text_3)
                .child(label),
        )
        .child(content.flex_1().min_w_0())
}

/// The room a group's icon takes before its heading: the «что здесь» line starts under the
/// heading's words.
const ICON_ROOM: f32 = 26.;

/// `.g-about`: the quiet line under a group's heading (under its words when it has an icon).
fn about_line(text: SharedString, iconed: bool, p: &Palette) -> Div {
    div()
        .mt(px(3.))
        .ml(px(2. + if iconed { ICON_ROOM } else { 0. }))
        .mr(px(2.))
        .max_w(hint_width())
        .text_size(theme::fs(13.))
        .line_height(theme::fs(19.))
        .text_color(p.text_2)
        .child(text)
}

/// The icon before a group's heading: 16 px, in the second text colour, in a place as wide for
/// every group.
fn heading_icon(i: &'static str, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .w(px(ICON_ROOM - 8.))
        .mr(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .child(theme::svg_icon_inherit(i, 16.))
}

/// [`heading`] with an icon before the words.
fn heading_with(
    icon: Option<&'static str>,
    title: impl IntoElement,
    scope: Option<(&'static str, SharedString)>,
    p: &Palette,
) -> Div {
    let lead = icon.map(|i| heading_icon(i, p));
    heading(div().flex().items_center().children(lead).child(title), scope, p)
}

/// `.g-gh`: the heading of a group (15.5 px semibold, the scope tag after it).
pub fn heading(
    title: impl IntoElement,
    scope: Option<(&'static str, SharedString)>,
    p: &Palette,
) -> Div {
    div()
        .flex()
        .items_center()
        .mx(px(2.))
        .text_size(theme::fs(15.5))
        .line_height(theme::fs(22.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text)
        .child(title)
        .when_some(scope, |d, (icon, text)| d.child(scope_tag(icon, text, p)))
}

/// The heading of a section's rows among search results and «Изменено вами»: «Передача ›»
/// quiet, then the section.
pub fn crumb_words(group: &str, section: &str, p: &Palette) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .child(
            div()
                .mr(px(5.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_3)
                .child(format!("{group} ›")),
        )
        .child(section.to_owned())
}

/// `.g-card`: one rounded card (radius 12, `raise`, a hairline; light themes add a faint
/// shadow) with hairlines between its rows.
pub fn card(rows: Vec<AnyElement>, p: &Palette) -> Div {
    let line = p.line;
    let mut c = div()
        .flex()
        .flex_col()
        .rounded(theme::r(12.))
        .bg(p.raise)
        .border_1()
        .border_color(p.line)
        .overflow_hidden();
    if !p.dark {
        c = c.shadow(vec![gpui_kit::BoxShadow {
            color: gpui_kit::black().opacity(0.04),
            offset: gpui_kit::point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
            inset: false,
        }]);
    }
    for (i, r) in rows.into_iter().enumerate() {
        c = c.child(div().when(i > 0, |d| d.border_t_1().border_color(line)).child(r));
    }
    c
}

/// `.c-scope`: «↓ Обычная сеть» after a group's heading.
pub fn scope_tag(icon: &'static str, text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(4.))
        .h(px(20.))
        .pl(px(5.))
        .pr(px(7.))
        .ml(px(8.))
        .rounded(theme::r(10.))
        .bg(p.raise_2)
        .text_color(p.text_2)
        .text_size(theme::fs(11.))
        .line_height(theme::fs(14.))
        .font_weight(FontWeight::MEDIUM)
        .child(theme::svg_icon(icon, 12., p.text_2))
        .child(text.into())
}

/// One setting: a row of a group's card. See the module's documentation.
pub struct Row {
    id: SharedString,
    title: SharedString,
    hint: Option<SharedString>,
    error: Option<SharedString>,
    warn: Option<SharedString>,
    control: Option<AnyElement>,
    lead: Option<AnyElement>,
    below: Option<AnyElement>,
    sub: Option<bool>,
    wide: bool,
    mono: bool,
    link: bool,
    on_click: Option<OnClick>,
    reset: Option<Reset>,
    keywords: &'static str,
    label_focus: Option<FocusHandle>,
    /// First and last in its card: its shade on hover takes the card's round corners.
    ends: (bool, bool),
    slim: bool,
    /// The terms its «?» explains (none: no «?»).
    help: Vec<Term>,
}

/// What «Вернуть как было» of a row runs (kept so «Изменено вами» can run it too).
pub type Reset = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

impl FluentBuilder for Row {}

impl Row {
    /// `id`: unique in the window (`set-…`); `title`: what the setting is.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Row {
            id: id.into(),
            title: title.into(),
            hint: None,
            error: None,
            warn: None,
            control: None,
            lead: None,
            below: None,
            sub: None,
            wide: false,
            mono: false,
            link: false,
            on_click: None,
            reset: None,
            keywords: "",
            label_focus: None,
            ends: (false, false),
            slim: false,
            help: Vec::new(),
        }
    }

    /// The row's id (`set-…`).
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// What the setting is called.
    pub fn title(&self) -> &SharedString {
        &self.title
    }

    /// What «Вернуть как было» runs, while the value is not the default.
    pub fn reset(&self) -> Option<Reset> {
        self.reset.clone()
    }

    /// A «?» after the title that explains `term` in plain words (call again for a second
    /// term). The row then shows the first sentence of its hint; the rest closes the card.
    pub fn help(mut self, term: Term) -> Self {
        self.help.push(term);
        self
    }

    /// A row of a list that is only read (a shortcut and its keys): as low as a line of a table.
    pub fn slim(mut self) -> Self {
        self.slim = true;
        self
    }

    /// The row is the first (`top`) or the last (`bottom`) of its card. [`Group`] says it; a
    /// row drawn alone into a card of its own says `ends(true, true)`.
    pub fn ends(mut self, top: bool, bottom: bool) -> Self {
        self.ends = (top, bottom);
        self
    }

    /// The quiet line under the title: what it does, what empty means. Only what the title does
    /// not already say; an empty one is none.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        let hint = hint.into();
        self.hint = (!hint.is_empty()).then(|| said(&hint));
        self
    }

    /// What is wrong with the typed value: in red, instead of the hint (None: the hint).
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(|e| said(&e.into()));
        self
    }

    /// Something to watch out for in the current state (a VPN that Intake goes through, a port
    /// no one reaches): in amber, instead of the hint (None: the hint). An error wins over it.
    /// Search still looks in the hint.
    pub fn warn(mut self, warn: Option<impl Into<SharedString>>) -> Self {
        self.warn = warn.map(|w| said(&w.into()));
        self
    }

    /// The control on the right (under the text in a wide row).
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    /// Something before the title: the square tick box of a list item, an icon.
    #[allow(dead_code)] // for the pages still to move (`check_row`)
    pub fn lead(mut self, lead: impl IntoElement) -> Self {
        self.lead = Some(lead.into_any_element());
        self
    }

    /// Something under the title and hint, in the text's column: a line of options.
    pub fn below(mut self, below: impl IntoElement) -> Self {
        self.below = Some(below.into_any_element());
        self
    }

    /// [`Row::below`] with nothing when there is nothing to say (`advice::advices`).
    pub fn below_all(mut self, below: Option<impl IntoElement>) -> Self {
        self.below = below.map(IntoElement::into_any_element).or(self.below);
        self
    }

    /// A dependent row: indented 40 px with a ⌐ connector; dimmed and inert while `parent_on`
    /// is false. Put it right after its parent in the group.
    pub fn sub(mut self, parent_on: bool) -> Self {
        self.sub = Some(parent_on);
        self
    }

    /// The control under the text, the whole width (lists, text areas, grids, long choices).
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// The title in the mono font (a path, an address).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// A row that leads somewhere (a search result of a page without rows): a hover shade.
    pub fn link(mut self) -> Self {
        self.link = true;
        self
    }

    /// The whole row is a button (a switch row, a list item, a link).
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// `changed`: the value differs from its REAL default. The row then shows a dot after its
    /// title and «Вернуть как было», which runs `reset` (it saves the default).
    pub fn changed(
        mut self,
        changed: bool,
        reset: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.reset = changed.then(|| Rc::new(reset) as Reset);
        self
    }

    /// More words the settings search finds this row by (it always looks in the title and
    /// the hint).
    pub fn keywords(mut self, words: &'static str) -> Self {
        self.keywords = words;
        self
    }

    /// A press on the title or the hint puts the caret in this box (`<label for>`).
    pub fn focus_on_label(mut self, focus: FocusHandle) -> Self {
        self.label_focus = Some(focus);
        self
    }

    /// The row as the card shows it (`.g-row`).
    pub fn draw(self, p: &Palette) -> AnyElement {
        let (ask, mode) = pass_ask();
        // The row a link or the search asked for says where it is.
        let jumped = PASS.with(|f| {
            f.borrow()
                .as_ref()
                .filter(|f| f.mode == Mode::Page)
                .and_then(|f| f.jump.as_ref())
                .filter(|(id, _)| *id == self.id)
                .map(|(_, at)| at.clone())
        });
        let lit = FLASH.with(|f| {
            f.borrow()
                .as_ref()
                .filter(|(id, _)| *id == self.id)
                .map(|(_, v)| *v)
        });
        let Row {
            id,
            title,
            hint,
            error,
            warn,
            control,
            lead,
            below,
            sub,
            wide,
            mono,
            link,
            on_click,
            reset,
            keywords: _,
            label_focus,
            ends,
            slim,
            help,
        } = self;
        let indent = sub.is_some();
        let inert = sub == Some(false);
        let changed = reset.is_some();
        // A row with a «?» shows the first sentence of its hint; the card says the rest.
        let (hint, rest) = match hint {
            Some(h) if !help.is_empty() => {
                let (first, rest) = super::help::split_first(&h);
                (Some(SharedString::from(first)), rest)
            }
            h => (h, None),
        };
        let help_btn = (!help.is_empty()).then(|| help_button(&id, help, rest, inert, p));
        let group = SharedString::from(format!("{id}-g"));
        let mark = p.k.opacity(if p.dark { 0.30 } else { 0.24 });
        let marked = |t: SharedString| -> AnyElement {
            let style = HighlightStyle { background_color: Some(mark), ..Default::default() };
            let at: Vec<_> = ask.marks(&t).into_iter().map(|r| (r, style)).collect();
            if at.is_empty() { t.into_any_element() } else { StyledText::new(t).with_highlights(at).into_any_element() }
        };

        // «Вернуть как было», quiet and only under the pointer, follows the title and the dot it
        // answers: at the control it would keep an empty place beside every changed one. In
        // «Изменено вами» it is a button before the control, in view on every row.
        let listed = mode == Mode::Changed;
        let reset_btn = reset.filter(|_| !inert).map(|f| {
            let reset_id = SharedString::from(format!("{id}-reset"));
            let btn = if listed {
                button(reset_id, Some("undo-2"), L("Reset", "Вернуть"), p)
            } else {
                x_btn(reset_id, "undo-2", L("Reset to default", "Вернуть как было"), p)
                    // No higher than the title's line.
                    .my(px(-5.))
                    .ml(px(4.))
                    .opacity(0.)
                    .group_hover(group.clone(), |s| s.opacity(1.))
                    .focus(|s| s.opacity(1.))
            };
            btn.on_click(move |e, window, cx| {
                cx.stop_propagation();
                f(e, window, cx)
            })
            .into_any_element()
        });
        let (in_title, reset_btn) = if listed { (None, reset_btn) } else { (reset_btn, None) };

        let size = if indent { 13.5 } else { 14. };
        let title_line = div()
            .flex()
            .items_center()
            .min_w_0()
            .child(
                div()
                    .min_w_0()
                    .text_size(theme::fs(size))
                    .line_height(theme::fs(size + 6.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if inert { p.text_3 } else { p.text })
                    .when(mono, |d| {
                        d.font_family(theme::font_mono())
                            .text_size(theme::fs(12.5))
                    })
                    .child(marked(title.clone())),
            )
            .when(changed, |d| {
                d.child(
                    div()
                        .flex_shrink_0()
                        .ml(px(7.))
                        .size(px(6.))
                        .rounded_full()
                        .bg(p.k),
                )
            })
            .children(help_btn)
            .children(in_title);
        let line = match (error, warn, hint) {
            (Some(e), _, _) => Some(
                div()
                    .debug_selector(|| format!("{id}-error"))
                    .text_color(p.red)
                    .child(e),
            ),
            (None, Some(w), _) => Some(
                div()
                    .debug_selector(|| format!("{id}-warn"))
                    .text_color(warn_color(p))
                    .child(w),
            ),
            (None, None, Some(h)) => {
                let quiet = if inert { p.text_3 } else { p.text_2 };
                Some(div().text_color(quiet).child(marked(h)))
            }
            _ => None,
        }
        .map(|d| {
            d.mt(px(3.))
                .max_w(hint_width())
                .text_size(theme::fs(12.5))
                .line_height(theme::fs(18.))
        });

        // The text takes the room the control leaves, and never less than about 220 px: a
        // control that would leave less (a long choice, a folder in a narrow window) goes
        // under the text instead.
        let basis = px(220. * text_scale());
        let column = |d: Div| -> Div {
            if wide {
                d.flex_1().min_w_0()
            } else {
                d.flex_grow_1().flex_shrink_1().flex_basis(basis).min_w_0()
            }
        };
        let mut text = div()
            .flex()
            .flex_col()
            .child(title_line)
            .children(line)
            .when_some(below, |d, b| {
                d.child(div().mt(px(8.)).when(inert, |d| d.opacity(0.5)).child(b))
            });
        if let Some(f) = label_focus.filter(|_| !inert) {
            text = text.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                // A press on the «?» after the title keeps the focus on the «?».
                if window.default_prevented() {
                    return;
                }
                cx.stop_propagation();
                window.focus(&f, cx);
            });
        }
        let text = match lead {
            Some(l) => column(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(div().flex_shrink_0().when(inert, |d| d.opacity(0.5)).child(l))
                    .child(text.flex_1().min_w_0()),
            ),
            None => column(text),
        };

        let cover = |d: Div| -> Div { if inert { d.opacity(0.5) } else { d } };

        let raise_2 = p.raise_2;
        let mut row = div()
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .group(group)
            .relative()
            .w_full()
            .flex()
            .min_h(px(if slim {
                40.
            } else if indent {
                54.
            } else {
                60.
            }))
            .py(px(if slim { 7. } else { 14. }))
            .pr(px(ROW_X))
            .pl(px(if indent { ROW_X + 24. } else { ROW_X }))
            .when(ends.0, |d| d.rounded_t(theme::r_in(12., 1.)))
            .when(ends.1, |d| d.rounded_b(theme::r_in(12., 1.)))
            // Brought into view by «Часто нужно»: a soft wash of the tab colour that fades.
            .when_some(lit.filter(|v| *v > 0.001), |d, v| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .when(ends.0, |d| d.rounded_t(theme::r_in(12., 1.)))
                        .when(ends.1, |d| d.rounded_b(theme::r_in(12., 1.)))
                        .bg(theme::mix(p.k, p.raise, if p.dark { 0.16 } else { 0.14 }).opacity(v)),
                )
            })
            .when(indent, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(ROW_X + 6.))
                        .top_0()
                        .h(gpui_kit::relative(0.5))
                        .w(px(10.))
                        .border_l(px(1.5))
                        .border_b(px(1.5))
                        .border_color(p.line_2)
                        .rounded_bl(theme::r(6.)),
                )
            });
        if !inert {
            let t = title.clone();
            let by_key = title.clone();
            row = row
                .on_mouse_down(MouseButton::Left, move |_, _, _| touch(t.clone()))
                .capture_key_down(move |e, _, _| {
                    if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                        touch(by_key.clone())
                    }
                });
            if let Some(f) = on_click {
                row = row.cursor_pointer().key_stop().on_click(f);
            }
            if link {
                row = row.hover(move |s| s.bg(raise_2));
            }
        }
        if wide {
            row = row
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_start()
                        .gap(px(18.))
                        .child(text)
                        .children(reset_btn),
                )
                .children(control.map(|c| cover(div().relative().w_full().child(c))));
        } else {
            // «Вернуть» comes before the control, so the controls of a card stay in one line at
            // its right edge.
            let controls = (control.is_some() || reset_btn.is_some()).then(|| {
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(reset_btn)
                    .children(control.map(|c| cover(div().relative().child(c))))
            });
            row = row
                .flex_wrap()
                .items_center()
                .gap_x(px(24.))
                .gap_y(px(12.))
                .child(text)
                .children(controls);
        }
        // A dependent row whose switch is off takes no press at all (the wheel still scrolls
        // the page over it).
        if inert {
            row = row.child(
                div()
                    .id(SharedString::from(format!("{id}-inert")))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .block_mouse_except_scroll(),
            );
        }
        if let Some(at) = jumped {
            row = row.child(
                canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            );
        }
        row.into_any_element()
    }
}

/// For a block a page draws without a [`Row`] (Appearance's look tiles) under the id its row
/// has in a search pass: when a «Часто нужно» link asked for `id`, a layer that says where the
/// block is (so the page scrolls to it), and the flash around it. Put it before the block.
pub fn jump_anchor(id: &str, p: &Palette) -> Option<AnyElement> {
    let at = PASS.with(|f| {
        f.borrow()
            .as_ref()
            .filter(|f| f.mode == Mode::Page)
            .and_then(|f| f.jump.as_ref())
            .filter(|(j, _)| j.as_ref() == id)
            .map(|(_, at)| at.clone())
    });
    let lit = FLASH.with(|f| {
        f.borrow()
            .as_ref()
            .filter(|(j, _)| j.as_ref() == id)
            .map(|(_, v)| *v)
    });
    if at.is_none() && lit.is_none() {
        return None;
    }
    let tint = theme::mix(p.k, p.raise, if p.dark { 0.16 } else { 0.14 });
    // Put first, under the block: the wash shows as a halo 6 px around it and between its parts.
    Some(
        div()
            .absolute()
            .top(px(-6.))
            .left(px(-6.))
            .right(px(-6.))
            .bottom(px(-6.))
            .when_some(lit.filter(|v| *v > 0.001), |d, v| {
                d.rounded(theme::r(14.)).bg(tint.opacity(v))
            })
            .when_some(at, |d, at| {
                d.child(
                    canvas(move |bounds, _, _| at.set(Some(bounds)), |_, _, _, _| {})
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                )
            })
            .into_any_element(),
    )
}

/// `.g-q`: the «?» after a row's title. A press, or Enter / Space while it has the focus
/// (Tab reaches it), opens the card of its terms under it; a second press, Esc or a press
/// beside the card closes it.
fn help_button(
    id: &SharedString,
    terms: Vec<Term>,
    rest: Option<String>,
    inert: bool,
    p: &Palette,
) -> AnyElement {
    let ctx = HELP.with(|h| {
        h.borrow().as_ref().map(|c| {
            let shown = c
                .shown
                .as_ref()
                .filter(|(row, _)| row == id)
                .map(|(_, v)| *v);
            let focus = c.focus.borrow_mut().get(id);
            (shown, c.leaving, c.toggle.clone(), c.outside.clone(), focus)
        })
    });
    let open = ctx
        .as_ref()
        .is_some_and(|(shown, leaving, ..)| shown.is_some() && !leaving);
    let (raise_2, text) = (p.raise_2, p.text);
    let btn_id = SharedString::from(format!("{id}-help"));
    let mut b = div()
        .id(btn_id.clone())
        .debug_selector(|| btn_id.to_string())
        .relative()
        .flex_shrink_0()
        .ml(px(6.))
        .size(px(20.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(if open { p.text } else { p.text_3 })
        .when(open, |d| d.bg(p.raise_2))
        .child(theme::svg_icon_inherit("circle-question-mark", 16.));
    let Some((shown, leaving, toggle, outside, focus)) = ctx.filter(|_| !inert) else {
        return b.into_any_element();
    };
    if let Some(f) = &focus {
        b = b.track_focus(f);
    }
    let press = id.clone();
    b = b
        .cursor_pointer()
        .hover(move |s| s.bg(raise_2).text_color(text))
        .key_spot()
        .focus_visible(theme::key_wash)
        .on_click(move |e, window, cx| {
            cx.stop_propagation();
            let at = match e {
                ClickEvent::Mouse(m) => Some(m.down.position),
                _ => None,
            };
            toggle(
                &HelpPress {
                    id: press.clone(),
                    at,
                },
                window,
                cx,
            );
        });
    if let Some(v) = shown {
        let helps: Vec<_> = terms.iter().map(|t| super::help::help(*t)).collect();
        b = b.child(help_card(id, &helps, rest, v, leaving, outside, p));
    }
    b.into_any_element()
}

/// `.g-help`: the card of a row's terms under its «?»: for each term what it is, an example
/// and when to change it; then what the row's hint said beyond its first sentence. It fades in
/// dropping a few px (`POP_IN`), takes no presses on its way out, and a press beside it closes
/// it.
pub(in crate::views) fn help_card(
    id: &SharedString,
    helps: &[super::help::Help],
    rest: Option<String>,
    v: f32,
    leaving: bool,
    outside: OnHelp,
    p: &Palette,
) -> AnyElement {
    let fs = |x: f32| theme::fs(x);
    let para = |label: Option<&str>, text: &str, color: Hsla| -> AnyElement {
        let text = super::help::nb(text);
        let el = div()
            .mt(px(5.))
            .text_size(fs(12.))
            .line_height(fs(17.))
            .text_color(color);
        match label {
            Some(l) => {
                let l = super::help::nb(l);
                let full = format!("{l} {text}");
                el.child(StyledText::new(full).with_highlights([(
                    0..l.len(),
                    HighlightStyle {
                        color: Some(p.text),
                        font_weight: Some(FontWeight::MEDIUM),
                        ..Default::default()
                    },
                )]))
                .into_any_element()
            }
            None => el.child(text).into_any_element(),
        }
    };
    let mut card = div()
        .id(SharedString::from(format!("{id}-help-card")))
        .debug_selector(|| "set-help-card".to_owned())
        // Not what the line it hangs from says of its own text (a fact's label never wraps).
        .whitespace_normal()
        .font_weight(FontWeight::NORMAL)
        .w(px(300. * text_scale()))
        .flex()
        .flex_col()
        .px(px(14.))
        .pt(px(10.))
        .pb(px(12.))
        .bg(p.menu)
        .border_1()
        .border_color(p.line_2)
        .rounded(theme::r(10.))
        .shadow(p.shadow_sm())
        .cursor_default()
        .block_mouse_except_scroll()
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            // A press inside keeps the card (and the focus on its «?»).
            window.prevent_default();
            cx.stop_propagation();
        });
    if !leaving {
        let row = id.clone();
        card = card.on_mouse_down_out(move |e, window, cx| {
            outside(
                &HelpPress {
                    id: row.clone(),
                    at: Some(e.position),
                },
                window,
                cx,
            );
        });
    }
    for (i, h) in helps.iter().enumerate() {
        card = card
            .child(
                div()
                    .when(i > 0, |d| d.mt(px(10.)))
                    .text_size(fs(12.5))
                    .line_height(fs(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(super::help::nb(h.title)),
            )
            .child(para(None, h.what, p.text_2))
            .when_some(h.example, |d, x| {
                d.child(para(Some(L("For example:", "Например:")), x, p.text_2))
            })
            .when_some(h.when, |d, x| {
                d.child(para(Some(L("When to change:", "Когда менять:")), x, p.text_2))
            });
    }
    if let Some(r) = rest {
        card = card.child(
            div()
                .mt(px(10.))
                .pt(px(8.))
                .border_t_1()
                .border_color(p.line)
                .child(para(None, &r, p.text_3)),
        );
    }
    // Under the «?», or above it when the window has no room below (never over it: a second
    // press on the «?» must reach it).
    let q = Bounds::new(gpui_kit::point(px(0.), px(0.)), gpui_kit::size(px(20.), px(20.)));
    let list = anchored()
        .position_mode(gpui_kit::AnchoredPositionMode::Local)
        .attach(q, Anchor::BottomLeft)
        .anchor(Anchor::TopLeft)
        .offset(gpui_kit::point(px(-8.), px(4.)))
        .snap_to_window_with_margin(px(8.))
        .child(div().child(motion::drop(card, v, false)));
    div()
        .absolute()
        .top_0()
        .left_0()
        .size(px(20.))
        .child(deferred(list).with_priority(3))
        .into_any_element()
}

/// A hint, and after it what it says of Air (`more`) while that is on: a window without Air
/// does not mention it.
pub fn and_air(air: bool, hint: &str, more: &str) -> String {
    if !air {
        return hint.to_owned();
    }
    if hint.is_empty() {
        return more.to_owned();
    }
    let ended = hint.ends_with(['.', '!', '?', '。', '！', '？']);
    let stop = crate::i18n::stop();
    let between = if ended { stop.trim_start_matches(crate::i18n::STOPS) } else { stop };
    format!("{hint}{between}{more}")
}

/// An on/off setting: the switch on the right, the whole row is the button (attach
/// `.on_click`).
pub fn switch_row(
    id: impl Into<SharedString>,
    on: bool,
    title: impl Into<SharedString>,
    p: &Palette,
    window: &mut Window,
    cx: &mut App,
) -> Row {
    let id: SharedString = id.into();
    Row::new(id.clone(), title).control(switch_at(id, on, p, window, cx))
}

/// An item of a list (which notifications, which columns): a square tick box before the title,
/// the whole row is the button (attach `.on_click`).
#[allow(dead_code)] // for the pages still to move (Notifications, Layout)
pub fn check_row(
    id: impl Into<SharedString>,
    on: bool,
    title: impl Into<SharedString>,
    p: &Palette,
) -> Row {
    Row::new(id, title).lead(check_square(on, p))
}

/// `.c-chk`: the square 18 px tick box of Settings (both looks); ticked, the tab colour and a
/// check.
pub fn check_square(on: bool, p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .size(px(18.))
        .rounded(theme::r(5.))
        .flex()
        .items_center()
        .justify_center()
        .map(|d| {
            if on {
                d.bg(p.k).child(theme::svg_icon("check", 12., p.k_ink))
            } else {
                d.bg(field_bg(p)).border(px(1.5)).border_color(p.text_3)
            }
        })
}

/// `.c-seg`: a segmented choice, each item as wide as its words; a press on another item runs
/// `on_pick(value)` (a page's `cx.listener`).
pub fn choice<T: Copy + PartialEq + 'static>(
    id: &str,
    items: &[(T, &str)],
    now: T,
    p: &Palette,
    on_pick: impl Fn(T) -> OnClick,
) -> Div {
    let mut d = segmented(p);
    for (i, (v, label)) in items.iter().enumerate() {
        let on = *v == now;
        let item = segment(SharedString::from(format!("{id}-{i}")), *label, on, p);
        d = d.child(if on { item } else { item.on_click(on_pick(*v)) });
    }
    d
}

/// The frame of `.c-seg` (for a choice built by hand: put [`segment`]s in it).
pub fn segmented(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .flex()
        .gap(px(2.))
        .p(px(3.))
        .rounded(theme::r(9.))
        .bg(p.raise_2)
}

/// `.c-seg button`: one item of a segmented choice; attach the click to the others.
pub fn segment(
    id: impl Into<SharedString>,
    text: impl Into<SharedString>,
    on: bool,
    p: &Palette,
) -> Stateful<Div> {
    let on_bg = if p.dark { p.raise_3 } else { gpui_kit::white() };
    let hover = p.text;
    let id: SharedString = id.into();
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .flex_shrink_0()
        .min_h(px(26.))
        .py(px(4.))
        .px(px(11.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::r(6.))
        .whitespace_nowrap()
        .text_size(theme::fs(12.5))
        .line_height(theme::fs(17.))
        .font_weight(FontWeight::MEDIUM)
        .map(|d| {
            if on {
                d.bg(on_bg).text_color(p.text).shadow(vec![
                    gpui_kit::BoxShadow {
                        color: gpui_kit::black().opacity(0.14),
                        offset: gpui_kit::point(px(0.), px(1.)),
                        blur_radius: px(2.),
                        spread_radius: px(0.),
                        inset: false,
                    },
                    gpui_kit::BoxShadow {
                        color: p.line,
                        offset: gpui_kit::point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(1.),
                        inset: false,
                    },
                ])
            } else {
                d.text_color(p.text_2)
                    .cursor_pointer()
                    .key_stop()
                    .hover(move |s| s.text_color(hover))
            }
        })
        .child(text.into())
}

/// `.c-btn`: a quiet 30 px button with an optional Lucide icon; attach the click.
pub fn button(
    id: impl Into<SharedString>,
    icon: Option<&'static str>,
    text: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    button_if(id, icon, text, true, p)
}

/// [`button`], half seen and without pointer or hover when there is nothing to do (no port
/// typed, nothing listening yet); attach the click only when `enabled`.
pub fn button_if(
    id: impl Into<SharedString>,
    icon: Option<&'static str>,
    text: impl Into<SharedString>,
    enabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (bg, hover) = (p.raise_2, p.raise_3);
    let press = crate::views::dialogs::press_shade(bg, hover, p);
    let id: SharedString = id.into();
    div()
        .id(id.clone())
        .debug_selector(|| id.to_string())
        .flex_shrink_0()
        .h(px(30.))
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded(theme::r(7.))
        .bg(bg)
        .border_1()
        .border_color(p.line_2)
        .whitespace_nowrap()
        .text_size(theme::fs(12.5))
        .line_height(theme::fs(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text)
        .map(|d| {
            if enabled {
                d.cursor_pointer().key_stop()
                    .hover(move |s| s.bg(hover))
                    .active(move |s| s.bg(press))
            } else {
                d.opacity(0.5)
            }
        })
        .when_some(icon, |d, i| d.child(theme::svg_icon_inherit(i, 16.)))
        .child(text.into())
}

/// `.c-x`: a quiet 28 px icon button (×, a bin, «Вернуть как было») with its label as a
/// tooltip; attach the click.
pub fn x_btn(
    id: impl Into<SharedString>,
    icon: &'static str,
    label: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    let id: SharedString = id.into();
    div()
        .id(id.clone())
        .debug_selector(|| id.to_string())
        .flex_shrink_0()
        .size(px(28.))
        .rounded(theme::r(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_3)
        .cursor_pointer()
        .key_stop()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .child(theme::svg_icon_inherit(icon, 16.))
        .tooltip(tip(label.into()))
}

/// The quiet icon buttons ([`x_btn`]) at the end of a row: the last icon, not the empty part of
/// its button, ends on the line of the other rows' controls.
pub fn acts() -> Div {
    div().flex().items_center().gap(px(2.)).mr(px(-6.))
}

/// A quiet icon button inside a field, at its right end: × that empties it, or open.
pub fn field_btn(
    id: impl Into<SharedString>,
    glyph: &'static str,
    label: &str,
    p: &Palette,
) -> gpui_kit::Stateful<Div> {
    let id: SharedString = id.into();
    crate::views::dialogs::icon_button(
        id.clone(),
        theme::svg_icon_inherit(glyph, if glyph == "x" { 12. } else { 16. }),
        22.,
        28.,
        6.,
        p.text_3,
        p.text,
        p,
    )
    .debug_selector(move || id.to_string())
    .tooltip(tip(label.to_owned()))
}

/// A text box with a button of its own ([`field_btn`]) at its right end, over the box.
pub fn with_btn(boxed: Div, btn: Option<impl IntoElement>) -> Div {
    div().relative().flex_shrink_0().child(boxed).when_some(btn, |d, b| {
        d.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(4.))
                .flex()
                .items_center()
                .child(b),
        )
    })
}

/// `.c-path`: the one folder control: the folder in a field with a folder icon («Не выбрана»
/// when there is none) and «Обзор…» (`browse`); where the folder may be empty, × inside the
/// field while there is one (`clear`). Use it through `SettingsView::folder_row`.
pub fn folder_control(
    id: &str,
    path: Option<&str>,
    browse: OnClick,
    clear: Option<OnClick>,
    p: &Palette,
) -> Div {
    path_control(
        id,
        "folder",
        path,
        L("Not chosen", "Не выбрана"),
        browse,
        clear
            .filter(|_| path.is_some())
            .map(|f| (f, "x", L("Turn off", "Выключить"))),
        p,
    )
}

/// [`folder_control`] for a folder that is always there (the log's): the button inside the field
/// opens it in Explorer (`open`) instead of clearing it.
pub fn folder_control_open(
    id: &str,
    path: &str,
    browse: OnClick,
    open: OnClick,
    p: &Palette,
) -> Div {
    path_control(
        id,
        "folder",
        Some(path),
        "",
        browse,
        Some((open, "folder-open", L("Open the folder", "Открыть папку"))),
        p,
    )
}

/// The file sibling of [`folder_control`] (a program, a python.exe): the file in a field with a
/// file icon (`empty` says what no file means: «Находится сам») and «Обзор…» (`browse`); where no
/// file is allowed, × inside the field while there is one (`clear`, with its tooltip).
pub fn file_control(
    id: &str,
    path: Option<&str>,
    empty: &str,
    browse: OnClick,
    clear: Option<(OnClick, &str)>,
    p: &Palette,
) -> Div {
    let clear = clear
        .filter(|_| path.is_some())
        .map(|(f, label)| (f, "x", label));
    path_control(id, "file", path, empty, browse, clear, p)
}

/// The width of a field that holds a path, with the button after it.
const PATH_W: f32 = 360.;

/// `.c-path` with its icon, what an empty one says and its tail: a quiet icon button (×, or
/// open) inside the field, only when there is one. So the button always ends the row, and the
/// paths of a card line up.
fn path_control(
    id: &str,
    icon: &'static str,
    path: Option<&str>,
    empty: &str,
    browse: OnClick,
    tail: Option<(OnClick, &'static str, &str)>,
    p: &Palette,
) -> Div {
    let tail = tail.map(|(f, glyph, label)| {
        let which = if glyph == "x" { "clear" } else { glyph };
        field_btn(format!("{id}-{which}"), glyph, label, p).on_click(f)
    });
    let pick = if icon == "file" {
        L("Choose file…", "Выбрать файл…")
    } else {
        L("Choose folder…", "Выбрать папку…")
    };
    // What an empty field says may be a path too (the Python that was found).
    let whole = path.or(Some(empty).filter(|e| e.contains(['\\', '/'])));
    let value = div()
        .id(SharedString::from(format!("{id}-path")))
        .flex_1()
        .min_w_0()
        .h(px(30.))
        .flex()
        .items_center()
        .gap(px(8.))
        .pl(px(10.))
        .pr(px(if tail.is_some() { 4. } else { 10. }))
        .rounded(theme::r(7.))
        .border_1()
        .border_color(p.line_2)
        .text_size(theme::fs(12.5))
        .map(|d| match path {
            Some(_) => d.bg(field_bg(p)).text_color(p.text),
            None => d.border_dashed().text_color(p.text_3),
        })
        .child(theme::svg_icon(icon, 16., p.text_3))
        .child(
            div()
                .id(SharedString::from(format!("{id}-path-text")))
                .flex_1()
                .min_w_0()
                .truncate()
                .child(path.map_or_else(|| empty.to_owned(), str::to_owned))
                .when_some(whole, |d, f| d.tooltip(tip(f.to_owned()))),
        )
        .children(tail);
    div()
        .flex_shrink_0()
        .w(px(PATH_W))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(value)
        .child(
            button(SharedString::from(format!("{id}-pick")), None, pick, p)
                .on_click(browse),
        )
}

/// The room a [`num_box`] keeps for the number, whatever its unit: seven digits.
pub const NUM_ROOM: f32 = 64.;

/// `.c-num`: a number box at least 140 px wide (more at a larger text size) with its unit inside
/// on the right; what empty means («без предела») is the box's placeholder. A long unit makes the
/// box wider, never the number narrower (issue #23: «торрентов сразу» left room for less than
/// one digit). A press anywhere in it puts the caret in it. Use it through
/// `SettingsView::num_row`.
pub fn num_box(
    state: &Entity<InputState>,
    focus: FocusHandle,
    focused: bool,
    bad: bool,
    unit: &str,
    disabled: bool,
    p: &Palette,
) -> Div {
    num_box_saying(state, focus, focused, bad, unit, "", disabled, p)
}

/// [`num_box`] that also makes room for `empty`, its placeholder («без предела», "as long as it
/// takes"), so it reads whole beside the unit.
#[allow(clippy::too_many_arguments)]
pub fn num_box_saying(
    state: &Entity<InputState>,
    focus: FocusHandle,
    focused: bool,
    bad: bool,
    unit: &str,
    empty: &str,
    disabled: bool,
    p: &Palette,
) -> Div {
    let h = (f32::from(theme::fs(13.)) + 17.).max(30.);
    let scale = text_scale();
    let id = state.entity_id();
    let input = Input::new(state)
        .appearance(false)
        .bordered(false)
        .disabled(disabled)
        .h(px(h - 2.))
        .px_0()
        .text_size(theme::fs(13.));
    div()
        .debug_selector(move || format!("set-num-box-{id}"))
        .flex_shrink_0()
        .min_w(px(140. * scale))
        .h(px(h))
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(theme::r(7.))
        .bg(field_bg(p))
        .border_1()
        .border_color(if bad {
            p.red
        } else if focused {
            p.text_3
        } else {
            p.line_2
        })
        .text_size(theme::fs(13.))
        .text_color(p.text)
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if !disabled {
                window.focus(&focus, cx);
            }
        })
        .child(
            div()
                .flex_1()
                .min_w(px(NUM_ROOM * scale))
                .flex()
                .flex_col()
                .child(input)
                // The placeholder again, unseen and no higher than nothing: the box takes its
                // width.
                .when(!empty.is_empty(), |d| {
                    d.child(
                        div()
                            .h_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_size(theme::fs(13.))
                            .child(empty.to_owned()),
                    )
                }),
        )
        .when(!unit.is_empty(), |d| {
            d.child(
                div()
                    .debug_selector(move || format!("set-num-unit-{id}"))
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_size(theme::fs(12.))
                    .text_color(p.text_3)
                    .child(unit.to_owned()),
            )
        })
}

/// The colour of a row's warning ([`Row::warn`]): amber, a shade darker on light themes so 12 px
/// text stays readable.
pub fn warn_color(p: &Palette) -> Hsla {
    if p.dark {
        p.amber
    } else {
        theme::mix(p.amber, gpui_kit::black(), 0.72)
    }
}

/// A one-line text box in the look of [`num_box`] (a name, an address): `width` px, or the room
/// left (None). A press anywhere in it puts the caret in it.
pub fn text_box(
    state: &Entity<InputState>,
    focus: FocusHandle,
    focused: bool,
    bad: bool,
    width: Option<f32>,
    p: &Palette,
) -> Div {
    text_box_inert(state, focus, focused, bad, width, false, p)
}

/// [`text_box`] that takes no text while `inert` (the box of a dependent row whose switch is
/// off: [`Row::sub`] dims it, this keeps the caret out).
pub fn text_box_inert(
    state: &Entity<InputState>,
    focus: FocusHandle,
    focused: bool,
    bad: bool,
    width: Option<f32>,
    inert: bool,
    p: &Palette,
) -> Div {
    let h = (f32::from(theme::fs(13.)) + 17.).max(30.);
    div()
        .map(|d| match width {
            Some(w) => d.flex_shrink_0().w(px(w * text_scale())),
            None => d.flex_1().min_w(px(120.)),
        })
        .h(px(h))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(theme::r(7.))
        .bg(field_bg(p))
        .border_1()
        .border_color(if bad {
            p.red
        } else if focused {
            p.text_3
        } else {
            p.line_2
        })
        .text_size(theme::fs(13.))
        .text_color(p.text)
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if !inert {
                window.focus(&focus, cx);
            }
        })
        .child(
            div().flex_1().min_w_0().child(
                Input::new(state)
                    .appearance(false)
                    .bordered(false)
                    .disabled(inert)
                    .h(px(h - 2.))
                    .px_0()
                    .text_size(theme::fs(13.)),
            ),
        )
}

/// `.c-ta`: the frame of a `Textarea` in a wide row (the field's colour, mono 12 px).
pub fn text_area(focused: bool, bad: bool, p: &Palette) -> Div {
    div()
        .w_full()
        .rounded(theme::r(7.))
        .bg(field_bg(p))
        .border_1()
        .border_color(if bad {
            p.red
        } else if focused {
            p.text_3
        } else {
            p.line_2
        })
        // The text editor has 10 px of its own.
        .px(px(1.))
        .py(px(4.))
        .text_size(theme::fs(12.))
        .text_color(p.text)
        .font_family(theme::font_mono())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// The chevron of a row that leads to a page.
pub fn chevron(p: &Palette) -> Div {
    theme::svg_icon("chevron-right", 16., p.text_3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_family_comes_with_its_parent_or_its_dependents() {
        let ids = |q: &str| -> Vec<String> {
            let rows = vec![
                Row::new("a", "Защита от нехватки места"),
                Row::new("b", "Минимум свободного места").sub(true),
                Row::new("b2", "Проверять каждые").hint("Защита смотрит на диск").sub(true),
                Row::new("c", "Папка загрузок"),
            ];
            let ask = Ask::new(q);
            families(&"Группа".into(), &None, rows)
                .into_iter()
                .filter_map(|f| f.hit(&ask, "Раздел"))
                .flat_map(|h| h.rows(0))
                .map(|r| r.id.to_string())
                .collect()
        };
        assert_eq!(ids("минимум"), ["a", "b"], "a dependent brings the row it hangs on");
        assert_eq!(ids("защита"), ["a", "b", "b2"], "asked for by name, it brings them all");
        assert_eq!(ids("папк"), ["c"]);
        assert!(ids("порт").is_empty());
    }

    #[test]
    fn quiet_texts_end_alike() {
        let end = |t: &str| said(t).replace('\u{a0}', " ");
        assert_eq!(end("Остальные ждут в очереди."), "Остальные ждут в очереди");
        assert_eq!(end("Off: files stay."), "Off: files stay");
        assert_eq!(end("Да. Подключений с запуска: 37"), "Да. Подключений с запуска: 37.");
        assert_eq!(end("Пусто: 10 с. Действует после перезапуска."), "Пусто: 10 с. Действует после перезапуска.");
        // A stop inside a name, a number or an ending of a file ends no sentence.
        assert_eq!(end("Файлы .torrent и config.toml, версия 2.5.0"), "Файлы .torrent и config.toml, версия 2.5.0");
        assert_eq!(end("Например, .part или .!bt"), "Например, .part или .!bt");
        assert_eq!(end("Спрашиваем роутер…"), "Спрашиваем роутер…");
        assert_eq!(end("Работает. Адрес: http://127.0.0.1:8080/"), "Работает. Адрес: http://127.0.0.1:8080/");
        assert_eq!(end("Здесь. D:\\Downloads"), "Здесь. D:\\Downloads");
        assert_eq!(end("其余的在队列中等待。"), "其余的在队列中等待");
        assert_eq!(end("已关闭。重启后生效"), "已关闭。重启后生效。");
        assert_eq!(end(""), "");
    }

    #[test]
    fn the_icons_of_the_blocks_exist() {
        for name in [
            "inbox",
            "radio-tower",
            "check",
            "chevron-right",
            "folder",
            "folder-open",
            "file",
            "undo-2",
            "x",
            "search",
            "plus",
            "trash",
            "folder-plus",
            "circle-check",
        ] {
            let path = format!("icons/{name}.svg");
            let bytes = gpui_kit::AssetSource::load(&gpui_kit::assets::AllAssets, &path)
                .expect("AllAssets load error");
            assert!(bytes.is_some_and(|b| !b.is_empty()), "missing {path}");
        }
    }
}
