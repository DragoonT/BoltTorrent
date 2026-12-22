//! RSS (components/Rss.tsx): feeds, their items and the rules that add matching items to
//! Intake. Feeds and items are read again when `AppModel::rss_rev` changes; unsaved rule edits
//! survive closing the window.
//!
//! The parts it shares with Search (`.fx-*`, `.empty`, `.btn-tint`) are here too.

use std::{
    collections::HashMap,
    rc::Rc,
    time::UNIX_EPOCH,
};

use chrono::{Datelike as _, Timelike as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, ClipboardItem, Context, Div, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Subscription, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Call, Category, ContentLayout, FeedOp, Kind, RssFeed, RssItem, RssRule, Source},
    format::local,
    i18n::{L, Lang, lang},
    model::{AppModel, Gate, ToastAction, ToastTone},
    theme::{self, KeyStop as _, Palette},
    views::{
        dialogs::{DialogFocus, Menus, Shown, glyph_el, input_frame, tip},
        have::Have,
        list::viewport::Lines,
        offers::Walk,
        popup::Popup,
    },
};

// ---- shared with Search ---------------------------------------------------------------------

pub(crate) fn unix_now() -> u64 {
    crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The text in the current language, when both are made at run time.
pub(crate) fn l2(en: String, ru: String) -> String {
    match lang() {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

/// Whether `link` starts with `scheme`, in any case.
fn has_scheme(link: &str, scheme: &str) -> bool {
    link.get(..scheme.len())
        .is_some_and(|s| s.eq_ignore_ascii_case(scheme))
}

/// A magnet link or a web link to a .torrent (`sourceOf`). Links come from feeds and search
/// engines: anything else (a file, another program's scheme) is none.
pub(crate) fn source_of(link: &str) -> Option<Source> {
    let l = link.trim();
    if has_scheme(l, "magnet:") {
        Some(Source::Magnet(l.to_owned()))
    } else {
        is_web(l).then(|| Source::Url(l.to_owned()))
    }
}

/// The longest web address that is opened, in bytes: no page anybody links to needs more, and
/// a longer one is a way to hide what follows its start.
const WEB_MAX: usize = 2048;

/// Letters that show nothing or turn the text round (bidi marks and isolates, zero width ones,
/// the BOM). `char::is_control` lets them through, and with them the address that is read is
/// not the one that is opened.
pub(crate) fn is_hidden(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{61c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}'
            | '\u{feff}'
    )
}

/// Whether an address from a feed, a search engine or a torrent's comment is a web page.
/// Windows opens an address with whatever program its scheme names, so nothing else is ever
/// handed to it.
pub(crate) fn is_web(url: &str) -> bool {
    let rest = ["https://", "http://"]
        .into_iter()
        .find(|s| has_scheme(url, s))
        .map(|s| &url[s.len()..]);
    url.len() <= WEB_MAX
        && rest.is_some_and(|r| {
            !r.is_empty()
                && !r.contains(|c: char| {
                    c.is_whitespace() || c.is_control() || is_hidden(c) || c == '"'
                })
        })
}

/// Opens a page in the browser, if it is one.
pub(crate) fn open_web(url: &str, cx: &mut gpui_kit::App) {
    if is_web(url) {
        cx.open_url(url);
    }
}

/// What is said of a result or an article with no usable link.
pub(crate) fn no_source() -> &'static str {
    L(
        "The link is neither a magnet link nor a web address, so there is nothing to download.",
        "Это не magnet-ссылка и не веб-адрес, скачивать по ней нечего.",
    )
}

/// "7 Dec 2026, 12:50" / "7 дек. 2026 г., 12:50": the `title` of a date cell
/// (`toLocaleString` with `dateStyle: medium, timeStyle: short`).
pub(crate) fn full_date(unix: u64) -> String {
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec",
    ];
    const RU: [&str; 12] = [
        "янв.",
        "февр.",
        "мар.",
        "апр.",
        "мая",
        "июн.",
        "июл.",
        "авг.",
        "сент.",
        "окт.",
        "нояб.",
        "дек.",
    ];
    let d = local(unix);
    let (day, m, y) = (d.day(), d.month0() as usize, d.year());
    let (h, min) = (d.hour(), d.minute());
    match lang() {
        Lang::En => format!("{day} {} {y}, {h:02}:{min:02}", EN[m]),
        Lang::Ru => format!("{day} {} {y} г., {h:02}:{min:02}", RU[m]),
    }
}

/// `.ibtn`: a square button with a glyph and a tooltip (`size` 30, or 28 in a feed's row).
pub(crate) fn ibtn(
    id: impl Into<gpui_kit::ElementId>,
    g: char,
    size: f32,
    label: impl Into<SharedString>,
    disabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let (hover_bg, hover_fg, press_bg) = (p.raise_2, p.text, p.raise_3);
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex_shrink_0()
        .size(px(size))
        .rounded(theme::r(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .child(glyph_el(g, if size < 30. { 12. } else { 16. }))
        .tooltip(tip(label))
        .map(|this| {
            if disabled {
                this.opacity(0.35)
            } else {
                this.cursor_pointer().key_stop()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                    .active(move |s| s.bg(press_bg).text_color(hover_fg))
            }
        })
}

/// `.empty`: a dashed box with an icon, a heading, a line and maybe a button.
pub(crate) fn empty_state(
    g: char,
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    button: Option<AnyElement>,
    p: &Palette,
) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .p(px(24.))
        .border_1()
        .border_dashed()
        .border_color(p.line_2)
        .rounded(theme::r(12.))
        // Still: it shows up with its dialog or a tab, which are motion enough.
        .child(
            div()
                .size(px(60.))
                .rounded(theme::r(16.))
                .bg(p.k.opacity(0.08))
                .border_1()
                .border_color(p.k.opacity(0.18))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(44.))
                        .rounded(theme::r(11.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(p.k.opacity(0.15))
                        .text_color(p.k)
                        .child(glyph_el(g, 20.)),
                ),
        )
        .child(
            div()
                .font_family(theme::font_text())
                .text_size(theme::fs(18.))
                .line_height(theme::fs(24.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .text_center()
                .child(title.into()),
        )
        .child(
            div()
                .max_w(px(440.))
                .mb(px(6.))
                .text_size(theme::fs(13.))
                .line_height(theme::fs(19.))
                .text_color(p.text_2)
                .text_center()
                .child(text.into()),
        )
        .children(button)
}

/// A cell of `.tbl.fx-tbl` (`w`: a fixed column, else the one that takes the rest).
pub(crate) fn cell(w: Option<f32>, right: bool) -> Div {
    div()
        .px(px(8.))
        .py(px(7.))
        .flex()
        .flex_col()
        .justify_center()
        .map(|d| match w {
            Some(w) => d.w(px(w)).flex_shrink_0(),
            None => d.flex_1().min_w_0(),
        })
        .when(right, |d| d.items_end())
}

/// The header row of `.tbl.fx-tbl`: 12 px, quiet, a line under it; it stays while the rows
/// scroll.
pub(crate) fn thead(p: &Palette) -> Div {
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .border_b_1()
        .border_color(p.line)
        .text_size(theme::fs(12.))
        .line_height(theme::fs(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_3)
        .whitespace_nowrap()
}

/// A plain header cell (`th > .th`).
pub(crate) fn th(label: impl Into<SharedString>, w: Option<f32>, right: bool) -> Div {
    div()
        .px(px(8.))
        .py(px(7.))
        .flex()
        .map(|d| match w {
            Some(w) => d.w(px(w)).flex_shrink_0(),
            None => d.flex_1().min_w_0(),
        })
        .when(right, |d| d.justify_end())
        .child(label.into())
}

/// A row of `.tbl.fx-tbl`: a line under it, `--raise` under the pointer.
pub(crate) fn trow(id: impl Into<gpui_kit::ElementId>, p: &Palette) -> Stateful<Div> {
    let hover = p.raise;
    div()
        .id(id)
        .flex()
        .items_center()
        .border_b_1()
        .border_color(p.line)
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
        .font_features(theme::tnum())
        .hover(move |s| s.bg(hover))
}

/// `.fx-tabs`: a tab with its count; the open one is underlined in the tab colour.
fn fx_tab(id: &'static str, label: &str, n: usize, on: bool, p: &Palette) -> Stateful<Div> {
    let hover = p.text_2;
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .pt(px(8.))
        .px(px(10.))
        .pb(px(10.))
        .mb(px(-1.))
        .border_b_2()
        .border_color(if on {
            p.k
        } else {
            gpui_kit::transparent_black()
        })
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if on { p.text } else { p.text_3 })
        .cursor_pointer()
        .key_stop()
        .when(!on, |d| d.hover(move |s| s.text_color(hover)))
        .child(label.to_owned())
        .child(
            div()
                .text_size(theme::fs(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_3)
                .child(n.to_string()),
        )
}

/// How much the user's text size (90–125 %) grows the body text: columns sized for 13 px
/// text grow by as much.
pub(crate) fn text_scale() -> f32 {
    theme::fs(13.).as_f32() / 13.
}

/// A text box in the frame of `.input` (`mono`: `.input-m`).
pub(crate) fn text_box(
    state: &Entity<InputState>,
    focused: bool,
    bad: bool,
    mono: bool,
    p: &Palette,
) -> Div {
    input_frame(focused, bad, p)
        .w_full()
        .h(px(32.))
        .px(px(10.))
        .flex()
        .items_center()
        .when(mono, |d| d.font_family(theme::font_mono()))
        .child(
            Input::new(state)
                .appearance(false)
                .bordered(false)
                .h(px(30.))
                .px_0()
                .text_size(theme::fs(if mono { 12. } else { 13. })),
        )
}

// ---- the rules ----------------------------------------------------------------------------

/// What is wrong with a "/regex/" pattern, or None for plain words and a valid pattern.
#[cfg(test)]
pub fn pattern_error(p: &str) -> Option<String> {
    expr_error(p, false)
}

/// What is wrong with a box of a rule as the rule reads it (`use_regex`: one expression).
pub fn expr_error(p: &str, use_regex: bool) -> Option<String> {
    let err = bolttorrent_services::validate_expr(p, use_regex, "pattern").err()?;
    let why = match err.chain().find_map(|c| c.downcast_ref::<regex::Error>()) {
        Some(regex::Error::Syntax(s)) => s
            .lines()
            .rev()
            .find_map(|l| l.trim().strip_prefix("error: "))
            .unwrap_or("invalid pattern")
            .to_owned(),
        Some(other) => other.to_string(),
        None => err.root_cause().to_string(),
    };
    Some(if use_regex {
        l2(
            format!("This regular expression has an error: {why}."),
            format!("В регулярном выражении ошибка: {why}."),
        )
    } else {
        l2(
            format!("This /regex/ has an error: {why}. Fix it or use plain words."),
            format!("В этом /выражении/ ошибка: {why}. Исправьте его или напишите просто слова."),
        )
    })
}

/// What is wrong with an episode filter, or None.
pub fn episode_error(f: &str) -> Option<String> {
    (!bolttorrent_services::valid_episode_filter(f)).then(|| {
        L(
            "Write the season, x, then episodes each ending with ; like 1x2;8-15;5;30-;",
            "Напишите сезон, x и эпизоды, каждый с ; на конце, например 1x2;8-15;5;30-;",
        )
        .to_owned()
    })
}

/// The second line of a rule in the list: what it looks for, and why it takes nothing.
fn rule_line(r: &RssRule) -> String {
    let mut parts = Vec::new();
    if !r.enabled {
        parts.push(L("off", "выключено"));
    }
    if r.has_no_feeds() {
        parts.push(L("no feeds chosen", "ленты не выбраны"));
    }
    parts.push(match r.must_contain.trim() {
        "" => L("every item", "все записи"),
        w => w,
    });
    parts.join(" \u{b7} ")
}

/// Why a rule with chosen feeds takes nothing: none is chosen, or none of them is in the list.
fn feeds_note(r: &RssRule, feeds: &[RssFeed]) -> Option<&'static str> {
    if r.has_no_feeds() {
        return Some(L(
            "No feeds are chosen, so this rule takes nothing. Choose a feed or pick All feeds.",
            "Ленты не выбраны, поэтому правило ничего не берёт. Отметьте ленту или выберите «Все ленты».",
        ));
    }
    (!r.feeds.iter().any(|id| feeds.iter().any(|f| &f.id == id))).then(|| {
        L(
            "None of the selected feeds are available. Add one back or choose another feed.",
            "Выбранных лент нет в списке. Верните ленту или выберите другую.",
        )
    })
}

/// A copy of a rule under a new name and id, for "Clone rule".
pub fn clone_rule(r: &RssRule, taken: &[RssRule]) -> RssRule {
    let base = match lang() {
        Lang::En => format!("{} (copy)", r.name.trim()),
        Lang::Ru => format!("{} (копия)", r.name.trim()),
    };
    let mut name = base.clone();
    let mut n = 2;
    while taken.iter().any(|x| x.name == name) {
        name = format!("{base} {n}");
        n += 1;
    }
    let fresh = new_rule(None);
    RssRule {
        id: format!("{}-{}", fresh.id, taken.len()),
        name,
        take_state: true,
        ..r.clone()
    }
}

/// Imported rules laid over the list: one of the same name is replaced (keeping its id), the
/// others are added at the end.
pub fn merge_imported(list: &mut Vec<RssRule>, imported: Vec<RssRule>) -> usize {
    let n = imported.len();
    for mut r in imported {
        match list.iter_mut().find(|x| x.name == r.name) {
            Some(old) => {
                r.id = old.id.clone();
                *old = r;
            }
            None => list.push(r),
        }
    }
    n
}

fn bad_address() -> &'static str {
    L(
        "Paste the feed address: it starts with http:// or https://.",
        "Вставьте адрес ленты: он начинается с http:// или https://.",
    )
}

/// A feed address as `AddFeed` accepts it: http(s)://, no spaces.
pub fn is_feed_url(u: &str) -> bool {
    let l = u.to_ascii_lowercase();
    let rest = l
        .strip_prefix("http://")
        .or_else(|| l.strip_prefix("https://"));
    rest.is_some_and(|r| !r.is_empty() && !r.chars().any(char::is_whitespace))
}

fn base36(mut n: u128) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(D[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

fn new_rule(feed: Option<&str>) -> RssRule {
    let ms = crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    RssRule {
        id: format!("r-{}", base36(ms)),
        name: String::new(),
        enabled: true,
        feeds: feed.map(|f| vec![f.to_owned()]).unwrap_or_default(),
        syntax: 1,
        ..Default::default()
    }
}

/// What a rule's fields say is wrong (the red lines under them).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct RuleErr {
    pub name: Option<String>,
    pub must: Option<String>,
    pub not: Option<String>,
    pub episodes: Option<String>,
}

impl RuleErr {
    fn any(&self) -> bool {
        self.name.is_some() || self.must.is_some() || self.not.is_some() || self.episodes.is_some()
    }
}

/// The errors of every rule, by id (`saveRules`).
///
/// A rule that is off may keep an expression that cannot be read here (it came from
/// qBittorrent): its box says so, and it does not hold up the other rules.
pub fn validate(rules: &[RssRule]) -> HashMap<String, RuleErr> {
    let mut out = HashMap::new();
    for r in rules {
        let e = RuleErr {
            name: r.name.trim().is_empty().then(|| {
                L(
                    "Name the rule, for example \u{201c}Fedora releases\u{201d}.",
                    "Назовите правило, например «Выпуски Fedora».",
                )
                .to_owned()
            }),
            must: expr_error(&r.must_contain, r.use_regex).filter(|_| r.enabled),
            not: expr_error(&r.must_not_contain, r.use_regex).filter(|_| r.enabled),
            episodes: episode_error(&r.episode_filter).filter(|_| r.enabled),
        };
        if e.any() {
            out.insert(r.id.clone(), e);
        }
    }
    out
}

/// An expression or an episode filter of the rule cannot be read here.
fn unreadable(r: &RssRule) -> bool {
    expr_error(&r.must_contain, r.use_regex).is_some()
        || expr_error(&r.must_not_contain, r.use_regex).is_some()
        || episode_error(&r.episode_filter).is_some()
}

/// The refresh intervals of the footer, in minutes; the current one is always among them.
pub fn intervals(mins: u32) -> Vec<u32> {
    let mut every = vec![5, 15, 30, 60, 120, 360, 1440];
    if !every.contains(&mins) {
        every.push(mins);
    }
    every.sort_unstable();
    every
}

// ---- the view -----------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Items,
    Rules,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Field {
    AddUrl,
    Name,
    Must,
    Not,
    Episodes,
    Rename,
    NewFolder,
}

/// What is being changed in place in the feed list.
#[derive(Clone, Debug, PartialEq)]
enum Renaming {
    Feed(String),
    Folder(String),
    /// A feed's address (a new passkey, a site that moved).
    Address(String),
}

/// What the open menu is of.
#[derive(Clone, Debug, PartialEq)]
enum Menu {
    /// An article, by its key.
    Item(u64),
    Feed(String),
    Folder(String),
    /// The folders a feed can go to.
    MoveFeed(String),
}

/// The articles shown, by their places in `items`, and the key of each: worked out again when the
/// articles, the choice or the filter change.
#[derive(Default)]
struct Order {
    of: Option<(u64, Option<String>, Option<String>, String)>,
    rows: Rc<Vec<usize>>,
    keys: Rc<Vec<u64>>,
    unread: usize,
}

/// A line of the feed list: a folder or a feed, how deep.
#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Folder { path: String, depth: usize },
    Feed { index: usize, depth: usize },
}

/// The feed list as a tree: at each level its folders (in the user's order), then its feeds.
fn tree(folders: &[String], feeds: &[RssFeed]) -> Vec<Entry> {
    fn level(at: &str, depth: usize, folders: &[String], feeds: &[RssFeed], out: &mut Vec<Entry>) {
        for f in folders {
            let parent = f
                .rsplit_once(bolttorrent_services::FOLDER_SEP)
                .map_or("", |(p, _)| p);
            if parent == at {
                out.push(Entry::Folder {
                    path: f.clone(),
                    depth,
                });
                level(f, depth + 1, folders, feeds, out);
            }
        }
        for (index, feed) in feeds.iter().enumerate() {
            // a feed in a folder that is gone shows at the top
            let here = if folders.contains(&feed.folder) {
                feed.folder.as_str()
            } else {
                ""
            };
            if here == at {
                out.push(Entry::Feed { index, depth });
            }
        }
    }
    let mut out = Vec::new();
    level("", 0, folders, feeds, &mut out);
    out
}

/// The last level of a folder path.
fn folder_name(path: &str) -> &str {
    path.rsplit(bolttorrent_services::FOLDER_SEP)
        .next()
        .unwrap_or(path)
}

/// `path` is `folder` or inside it.
fn in_folder(path: &str, folder: &str) -> bool {
    path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|r| r.starts_with(bolttorrent_services::FOLDER_SEP))
}

struct Inputs {
    add_url: Entity<InputState>,
    /// A part of an article's title.
    filter: Entity<InputState>,
    name: Entity<InputState>,
    must: Entity<InputState>,
    not: Entity<InputState>,
    episodes: Entity<InputState>,
    days: Entity<InputState>,
    tags: Entity<InputState>,
    rename: Entity<InputState>,
    new_folder: Entity<InputState>,
    _subs: Vec<Subscription>,
}

pub struct RssView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    presence: Shown<()>,
    inputs: Option<Inputs>,
    shown: bool,
    /// Bumped when the window closes: late answers to an earlier opening are dropped.
    era: u64,
    /// The `rss_rev` the feeds were last read at.
    rev: u64,
    feeds: Option<Vec<RssFeed>>,
    items: Vec<RssItem>,
    rules: Option<Vec<RssRule>>,
    /// The rules as the engine has them: different from `rules` means unsaved edits.
    saved: Vec<RssRule>,
    /// The feed whose items are shown; None: all.
    feed: Option<String>,
    tab: Tab,
    rule_id: Option<String>,
    /// The rule whose words are in the editor's boxes.
    editing: Option<String>,
    /// A refresh under way: Some(None) for all feeds.
    refreshing: Option<Option<String>>,
    /// The feed whose removal is being confirmed.
    confirm: Option<String>,
    /// The last test: the rule as tested and the ids it took.
    test: Option<(RssRule, Vec<String>)>,
    testing: bool,
    /// The test answer just came: the editor scrolls to it.
    show_test: bool,
    rule_err: HashMap<String, RuleErr>,
    failed: bool,
    add_err: Option<String>,
    adding: bool,
    /// The box for a new feed's address is open.
    add_open: bool,
    /// What the box starts with, put in on the next frame.
    pending_url: Option<String>,
    /// A feed was added: its box is emptied on the next frame.
    clear_add: bool,
    focus_next: Option<Field>,
    menus: Menus,
    ed_scroll: ScrollHandle,
    rules_scroll: ScrollHandle,
    feeds_scroll: ScrollHandle,
    items_scroll: ScrollHandle,
    item_lines: Lines,
    /// Every folder of the feed list, in the user's order.
    folders: Vec<String>,
    /// The folder whose items are shown (then `feed` is None).
    folder: Option<String>,
    renaming: Option<Renaming>,
    /// The box for a new folder is open.
    adding_folder: bool,
    /// The name the rename box starts with, put in on the next frame.
    pending_rename: Option<String>,
    /// A folder was made: its box is emptied on the next frame.
    clear_folder_box: bool,
    /// A box in the feed list went away (renamed, made, cancelled): the dialog takes the focus
    /// back on the next frame, so Esc and the keys keep reaching it.
    focus_dialog: bool,
    /// A folder «Убрать папку» was pressed on: drawn as gone (its feeds a level up), removed
    /// when its toast's «Вернуть» has had its time, and the number of that press.
    folder_going: Option<(String, u64)>,
    goings: u64,
    /// The feed or folder under the pointer: it shows the button of its menu.
    hovered_feed: Option<String>,
    /// The chosen article and the one under the pointer.
    walk: Walk,
    popup: Option<Popup>,
    menu: Menu,
    /// The torrents of the list, to tell what is there already.
    have: Have,
    order: Order,
    /// Counts the readings of `items`.
    items_rev: u64,
    /// The window has just opened: once the feeds are read, the articles get the keys.
    greet: bool,
}

/// How long «Вернуть» is offered after a folder is removed.
const UNDO_FOR: u32 = 6;

/// The feed list as it is once `path` is removed: its folders and feeds a level up (as
/// `bolttorrent_services::rss` does it), for the moments «Вернуть» is offered.
fn without_folder(folders: &[String], feeds: &[RssFeed], path: &str) -> (Vec<String>, Vec<RssFeed>) {
    let sep = bolttorrent_services::FOLDER_SEP;
    let parent = path.rsplit_once(sep).map_or("", |(a, _)| a).to_owned();
    let up = |p: &str| -> String {
        let rest = p[path.len()..].trim_start_matches(sep);
        match (parent.is_empty(), rest.is_empty()) {
            (true, _) => rest.to_owned(),
            (false, true) => parent.clone(),
            (false, false) => format!("{parent}{sep}{rest}"),
        }
    };
    let mut out: Vec<String> = Vec::new();
    for p in folders {
        if p == path {
            continue;
        }
        let n = if in_folder(p, path) { up(p) } else { p.clone() };
        if !n.is_empty() && !out.contains(&n) {
            out.push(n);
        }
    }
    let feeds = feeds
        .iter()
        .cloned()
        .map(|mut f| {
            if in_folder(&f.folder, path) {
                f.folder = up(&f.folder);
            }
            f
        })
        .collect();
    (out, feeds)
}

/// The feeds a rule names follow the list: one that was removed is named by its address (as
/// the engine keeps it, so the rule never widens to every feed), and one that is in the list
/// (again) by its id. Rules being edited keep their edits.
fn follow_feeds(rules: &mut [RssRule], old: &[RssFeed], new: &[RssFeed]) {
    for f in rules.iter_mut().flat_map(|r| &mut r.feeds) {
        if let Some(n) = new.iter().find(|n| n.url == *f) {
            f.clone_from(&n.id);
        } else if !new.iter().any(|n| n.id == *f)
            && let Some(gone) = old.iter().find(|o| o.id == *f)
        {
            f.clone_from(&gone.url);
        }
    }
}

mod rule_editor;

impl RssView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        // A folder that only waits for its «Undo» to pass goes before the app does.
        cx.on_app_quit(|this, cx| {
            let call = this.folder_going.take().map(|(path, _)| {
                let b = this.model.read(cx).backend();
                b.rss_feed_op(FeedOp::RemoveFolder(path))
            });
            async move {
                if let Some(call) = call {
                    let _ = call.await;
                }
            }
        })
        .detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            presence: Shown::default(),
            inputs: None,
            shown: false,
            era: 0,
            rev: 0,
            feeds: None,
            items: Vec::new(),
            rules: None,
            saved: Vec::new(),
            feed: None,
            tab: Tab::Items,
            rule_id: None,
            editing: None,
            refreshing: None,
            confirm: None,
            test: None,
            testing: false,
            show_test: false,
            rule_err: HashMap::new(),
            failed: false,
            add_err: None,
            adding: false,
            add_open: false,
            pending_url: None,
            clear_add: false,
            focus_next: None,
            menus: Menus::default(),
            ed_scroll: ScrollHandle::new(),
            rules_scroll: ScrollHandle::new(),
            feeds_scroll: ScrollHandle::new(),
            items_scroll: ScrollHandle::new(),
            item_lines: Lines::default(),
            folders: Vec::new(),
            folder: None,
            renaming: None,
            adding_folder: false,
            pending_rename: None,
            clear_folder_box: false,
            focus_dialog: false,
            folder_going: None,
            goings: 0,
            hovered_feed: None,
            walk: Walk::new(cx),
            popup: None,
            menu: Menu::Item(0),
            have: Have::default(),
            order: Order::default(),
            items_rev: 0,
            greet: false,
        }
    }

    /// «Убрать папку»: the folder goes from the list at once and «Вернуть» is offered in a
    /// toast; it is removed for good when the toast has had its time. One at a time: a second
    /// folder removes the first now.
    fn remove_folder(&mut self, path: String, cx: &mut Context<Self>) {
        if let Some((before, _)) = self.folder_going.take() {
            self.feed_op(FeedOp::RemoveFolder(before), cx);
        }
        self.goings += 1;
        let n = self.goings;
        let name = folder_name(&path).to_owned();
        self.folder_going = Some((path, n));
        let weak = cx.entity().downgrade();
        let back = ToastAction {
            label: L("Undo", "Вернуть").to_owned(),
            run: Rc::new(move |_: &mut AppModel, cx: &mut Context<AppModel>| {
                let _ = weak.update(cx, |this, cx| {
                    if this.folder_going.as_ref().is_some_and(|(_, k)| *k == n) {
                        this.folder_going = None;
                        cx.notify();
                    }
                });
            }),
        };
        self.model.update(cx, |m, cx| {
            m.toast(
                l2(
                    format!("Folder \u{201c}{name}\u{201d} removed; its feeds moved up"),
                    format!("Папка «{name}» убрана, её ленты поднялись выше"),
                ),
                ToastTone::Info,
                Some(UNDO_FOR),
                Some(back),
                cx,
            );
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(u64::from(UNDO_FOR)))
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some((path, _)) = this.folder_going.take_if(|(_, k)| *k == n) {
                    this.feed_op(FeedOp::RemoveFolder(path), cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn ensure_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inputs.is_some() {
            return;
        }
        let add_url = cx.new(|cx| InputState::new(window, cx).placeholder("https://\u{2026}/rss"));
        let filter = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L("Filter by name", "Фильтр по названию"))
        });
        let name = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L(
                "For example, Fedora releases",
                "Например, выпуски Fedora",
            ))
        });
        let must = cx.new(|cx| InputState::new(window, cx).placeholder("fedora workstation"));
        let not = cx.new(|cx| InputState::new(window, cx).placeholder("beta|rc"));
        let episodes = cx.new(|cx| InputState::new(window, cx).placeholder("1x2;8-15;5;30-;"));
        // Whole days only: a letter typed or pasted here is refused instead of reading as 0.
        let days = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("0")
                .validate(|s, _| s.len() <= 5 && s.chars().all(|c| c.is_ascii_digit()))
        });
        let tags =
            cx.new(|cx| InputState::new(window, cx).placeholder(L("series, hd", "сериал, hd")));
        let rename = cx.new(|cx| InputState::new(window, cx));
        let new_folder = cx
            .new(|cx| InputState::new(window, cx).placeholder(L("Folder name", "Название папки")));
        let subs = vec![
            cx.subscribe(&episodes, |this, s, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    let v = s.read(cx).value().to_string();
                    this.edit_rule(cx, move |r| {
                        let changed = r.episode_filter != v;
                        r.episode_filter = v;
                        changed
                    });
                }
            }),
            cx.subscribe(&days, |this, s, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    let v = s.read(cx).value().trim().parse::<u32>().unwrap_or(0);
                    this.edit_rule(cx, move |r| {
                        let changed = r.ignore_days != v;
                        r.ignore_days = v;
                        changed
                    });
                }
            }),
            cx.subscribe(&tags, |this, s, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    let v: Vec<String> = s
                        .read(cx)
                        .value()
                        .split(',')
                        .map(|t| t.trim().to_owned())
                        .filter(|t| !t.is_empty())
                        .collect();
                    this.edit_rule(cx, move |r| {
                        let changed = r.tags != v;
                        r.tags = v;
                        changed
                    });
                }
            }),
            cx.subscribe(&rename, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::PressEnter { .. } => {
                    this.commit_rename(cx);
                    this.focus_dialog = true;
                }
                InputEvent::Blur => {
                    this.renaming = None;
                    cx.notify();
                }
                _ => {}
            }),
            cx.subscribe(&new_folder, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::PressEnter { .. } => {
                    this.commit_new_folder(cx);
                    this.focus_dialog = true;
                }
                InputEvent::Blur => {
                    this.adding_folder = false;
                    cx.notify();
                }
                _ => {}
            }),
            cx.subscribe(&add_url, |this, s, ev: &InputEvent, cx| match ev {
                InputEvent::PressEnter { .. } => this.submit_feed(cx),
                InputEvent::Change if this.add_err.take().is_some() => cx.notify(),
                // Left empty, the box goes back to its button.
                InputEvent::Blur if !this.adding && s.read(cx).value().trim().is_empty() => {
                    this.add_open = false;
                    this.add_err = None;
                    cx.notify();
                }
                _ => {}
            }),
            cx.subscribe(&filter, |_, _, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    cx.notify();
                }
            }),
            cx.subscribe(&name, |this, s, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    let v = s.read(cx).value().to_string();
                    this.edit_rule(cx, move |r| {
                        let changed = r.name != v;
                        r.name = v;
                        changed
                    });
                }
            }),
            cx.subscribe(&must, |this, s, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    let v = s.read(cx).value().to_string();
                    this.edit_rule(cx, move |r| {
                        let changed = r.must_contain != v;
                        r.must_contain = v;
                        changed
                    });
                }
            }),
            cx.subscribe(&not, |this, s, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    let v = s.read(cx).value().to_string();
                    this.edit_rule(cx, move |r| {
                        let changed = r.must_not_contain != v;
                        r.must_not_contain = v;
                        changed
                    });
                }
            }),
        ];
        self.inputs = Some(Inputs {
            add_url,
            filter,
            name,
            must,
            not,
            episodes,
            days,
            tags,
            rename,
            new_folder,
            _subs: subs,
        });
    }

    /// Runs an engine call; a failure is the model's toast. `then` gets the answer (None when
    /// it failed).
    fn run<T: Send + 'static>(
        &mut self,
        what: impl Into<String>,
        call: Call<T>,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Option<T>, &mut Context<Self>) + 'static,
    ) {
        let what = what.into();
        let task = self.model.update(cx, |m, cx| m.act(what, call, cx));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = task.await;
            let _ = this.update(cx, |this, cx| {
                then(this, r, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn toast(&self, text: String, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            m.toast(text, ToastTone::Ok, None, None, cx);
        });
    }

    fn dirty(&self) -> bool {
        self.rules.as_ref().is_some_and(|r| *r != self.saved)
    }

    fn rule(&self) -> Option<&RssRule> {
        let id = self.rule_id.as_deref()?;
        self.rules.as_ref()?.iter().find(|r| r.id == id)
    }

    // ---- reading ------------------------------------------------------------------------

    fn load(&mut self, cx: &mut Context<Self>) {
        let b = self.model.read(cx).backend();
        let era = self.era;
        let call: Call<(Vec<RssFeed>, Vec<RssItem>, Vec<String>)> = Box::pin(
            futures::future::try_join3(b.rss_feeds(), b.rss_items(None), b.rss_folders()),
        );
        self.run(
            L("Couldn't read the feeds", "Не удалось прочитать ленты"),
            call,
            cx,
            move |this, r, _| {
                if this.era != era {
                    return;
                }
                match r {
                    Some((feeds, items, folders)) => {
                        this.failed = false;
                        if this.folder.as_ref().is_some_and(|f| !folders.contains(f)) {
                            this.folder = None;
                        }
                        let old = this.feeds.replace(feeds).unwrap_or_default();
                        let new = this.feeds.as_deref().unwrap_or_default();
                        follow_feeds(&mut this.saved, &old, new);
                        if let Some(rules) = &mut this.rules {
                            follow_feeds(rules, &old, new);
                        }
                        this.items = items;
                        this.items_rev += 1;
                        this.folders = folders;
                    }
                    None => this.failed = true,
                }
            },
        );
    }

    fn load_rules(&mut self, cx: &mut Context<Self>) {
        let start = self.model.update(cx, |m, _| m.rss_start.take());
        let call = self.model.read(cx).backend().rss_rules();
        let era = self.era;
        self.run(
            L("Couldn't read the rules", "Не удалось прочитать правила"),
            call,
            cx,
            move |this, r, cx| {
                let Some(r) = r else { return };
                if this.era != era {
                    return;
                }
                this.saved = r.clone();
                this.rule_err.clear();
                this.rule_id = match this.rule_id.take() {
                    Some(cur) if r.iter().any(|x| x.id == cur) => Some(cur),
                    _ => r.first().map(|x| x.id.clone()),
                };
                this.editing = None;
                let first = r.first().cloned();
                this.rules = Some(r);
                // The demo opens on the rules (`--rss rules`), or tests the first (`--rss test`).
                if matches!(start.as_deref(), Some("rules" | "test")) {
                    this.tab = Tab::Rules;
                }
                if start.as_deref() == Some("test")
                    && let Some(first) = first
                {
                    this.run_test(first, cx);
                }
            },
        );
    }

    // ---- feeds --------------------------------------------------------------------------

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.menus.close() || self.popup.take().is_some() {
            cx.notify();
            return;
        }
        self.confirm = None;
        self.model.update(cx, |m, cx| m.open_rss(false, cx));
    }

    /// To Intake: through the add dialog, which opens over this window, or at once (`now`, or when
    /// Settings → Downloads switched the dialog off).
    fn download(&mut self, link: String, now: bool, cx: &mut Context<Self>) {
        self.confirm = None;
        let Some(source) = source_of(&link) else {
            self.model.update(cx, |m, cx| {
                m.toast(no_source(), ToastTone::Error, None, None, cx);
            });
            return;
        };
        self.model.update(cx, |m, cx| {
            let direct = now
                || m.snap
                    .as_deref()
                    .is_some_and(|s| !s.settings.adding.show_dialog);
            if direct {
                crate::views::dialogs::quick::add_now(m, vec![source], cx);
            } else {
                // Over this window: closed, it gives the feeds back.
                m.open_gate(
                    Some(Gate {
                        kind: Kind::Intake,
                        source: Some(source),
                    }),
                    cx,
                );
            }
        });
    }

    fn refresh(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.refreshing = Some(id.clone());
        let what = if id.is_some() {
            L("Couldn't refresh the feed", "Не удалось обновить ленту")
        } else {
            L("Couldn't refresh the feeds", "Не удалось обновить ленты")
        };
        let call = self.model.read(cx).backend().rss_refresh(id);
        self.run(what, call, cx, |this, _, _| this.refreshing = None);
        cx.notify();
    }

    fn set_enabled(&mut self, id: String, enabled: bool, cx: &mut Context<Self>) {
        let Some(f) = self
            .feeds
            .as_mut()
            .and_then(|fs| fs.iter_mut().find(|f| f.id == id))
        else {
            return;
        };
        f.enabled = enabled;
        let name = f.name.clone();
        let what = l2(
            format!("Couldn't change \u{201c}{name}\u{201d}"),
            format!("Не удалось изменить «{name}»"),
        );
        let call = self
            .model
            .read(cx)
            .backend()
            .rss_set_feed(&id, name, enabled);
        self.run(what, call, cx, move |this, ok, _| {
            // Not saved: the tick goes back to what the engine has.
            if ok.is_none()
                && let Some(f) = this.feeds.iter_mut().flatten().find(|f| f.id == id)
            {
                f.enabled = !enabled;
            }
        });
        cx.notify();
    }

    fn remove(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        self.confirm = None;
        let what = l2(
            format!("Couldn't remove \u{201c}{name}\u{201d}"),
            format!("Не удалось удалить «{name}»"),
        );
        let call = self.model.read(cx).backend().rss_remove_feed(&id);
        self.run(what, call, cx, move |this, ok, cx| {
            if ok.is_none() {
                return;
            }
            if this.feed.as_deref() == Some(id.as_str()) {
                this.feed = None;
            }
            this.toast(
                l2(
                    format!("Feed \u{201c}{name}\u{201d} removed"),
                    format!("Лента «{name}» удалена"),
                ),
                cx,
            );
        });
        cx.notify();
    }

    fn submit_feed(&mut self, cx: &mut Context<Self>) {
        let Some(i) = &self.inputs else { return };
        let url = i.add_url.read(cx).value().trim().to_owned();
        if !is_feed_url(&url) {
            self.add_err = Some(bad_address().to_owned());
            self.focus_next = Some(Field::AddUrl);
            cx.notify();
            return;
        }
        self.add_err = None;
        self.adding = true;
        let call = self
            .model
            .read(cx)
            .backend()
            .rss_add_feed(url, None);
        self.run(
            L("Couldn't add the feed", "Не удалось добавить ленту"),
            call,
            cx,
            |this, id, cx| {
                this.adding = false;
                let Some(id) = id else { return };
                this.clear_add = true;
                this.add_open = false;
                this.focus_dialog = true;
                // a feed added while a folder is chosen goes into it
                if let Some(folder) = this.folder.take() {
                    this.feed_op(
                        FeedOp::MoveFeed {
                            id: id.clone(),
                            folder,
                            before: None,
                        },
                        cx,
                    );
                }
                this.feed = Some(id.clone());
                this.tab = Tab::Items;
                this.refresh(Some(id), cx);
            },
        );
        cx.notify();
    }

    /// A change of the list (folders, order, read marks); the list is read again after it.
    fn feed_op(&mut self, op: FeedOp, cx: &mut Context<Self>) {
        let call = self.model.read(cx).backend().rss_feed_op(op);
        self.run(
            L(
                "Couldn't change the feed list",
                "Не удалось изменить список лент",
            ),
            call,
            cx,
            |this, _, cx| this.load(cx),
        );
    }

    fn start_rename(&mut self, what: Renaming, cx: &mut Context<Self>) {
        let now = match &what {
            Renaming::Feed(id) => self
                .feeds
                .iter()
                .flatten()
                .find(|f| &f.id == id)
                .map(|f| f.name.clone())
                .unwrap_or_default(),
            Renaming::Folder(p) => folder_name(p).to_owned(),
            Renaming::Address(id) => self
                .feeds
                .iter()
                .flatten()
                .find(|f| &f.id == id)
                .map(|f| f.url.clone())
                .unwrap_or_default(),
        };
        self.renaming = Some(what);
        self.adding_folder = false;
        self.focus_next = Some(Field::Rename);
        self.pending_rename = Some(now);
        cx.notify();
    }

    fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let (Some(what), Some(i)) = (self.renaming.take(), &self.inputs) else {
            return;
        };
        let name = i.rename.read(cx).value().trim().to_owned();
        match what {
            Renaming::Feed(id) => {
                let Some(f) = self.feeds.iter().flatten().find(|f| f.id == id).cloned() else {
                    return;
                };
                // an empty name gives the feed its own title back
                let call = self
                    .model
                    .read(cx)
                    .backend()
                    .rss_set_feed(&id, name, f.enabled);
                self.run(
                    L("Couldn't rename the feed", "Не удалось переименовать ленту"),
                    call,
                    cx,
                    |this, _, cx| this.load(cx),
                );
            }
            Renaming::Address(id) => {
                if !is_feed_url(&name) {
                    self.model.update(cx, |m, cx| {
                        m.toast(bad_address(), ToastTone::Error, None, None, cx);
                    });
                    return;
                }
                let call = self.model.read(cx).backend().rss_set_feed_url(&id, name);
                self.run(
                    L("Couldn't change the address", "Не удалось изменить адрес"),
                    call,
                    cx,
                    |this, ok, cx| match ok {
                        Some(()) => this.refresh(Some(id), cx),
                        None => this.load(cx),
                    },
                );
            }
            Renaming::Folder(path) => {
                if name.is_empty() || name == folder_name(&path) {
                    cx.notify();
                    return;
                }
                if self.folder.as_deref() == Some(path.as_str()) {
                    self.folder = None;
                }
                self.feed_op(FeedOp::RenameFolder { path, name }, cx);
            }
        }
        cx.notify();
    }

    /// Esc in the rename box: the old name stays, the dialog takes the focus back.
    fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.renaming = None;
        self.focus_dialog = true;
        cx.notify();
    }

    /// Esc in the new folder's box.
    fn cancel_new_folder(&mut self, cx: &mut Context<Self>) {
        self.adding_folder = false;
        self.focus_dialog = true;
        cx.notify();
    }

    fn commit_new_folder(&mut self, cx: &mut Context<Self>) {
        let Some(i) = &self.inputs else { return };
        let name = i
            .new_folder
            .read(cx)
            .value()
            .trim()
            .replace(['\\', '/'], " ");
        self.adding_folder = false;
        if name.trim().is_empty() {
            cx.notify();
            return;
        }
        // inside the chosen folder, if one is chosen
        let path = match &self.folder {
            Some(f) => format!("{f}{}{}", bolttorrent_services::FOLDER_SEP, name.trim()),
            None => name.trim().to_owned(),
        };
        self.clear_folder_box = true;
        self.feed_op(FeedOp::AddFolder(path), cx);
        cx.notify();
    }

    /// The feeds next to `id` in its folder, in order.
    fn siblings_of_feed(&self, id: &str) -> Vec<String> {
        let feeds = self.feeds.clone().unwrap_or_default();
        let Some(me) = feeds.iter().find(|f| f.id == id) else {
            return Vec::new();
        };
        feeds
            .iter()
            .filter(|f| f.folder == me.folder)
            .map(|f| f.id.clone())
            .collect()
    }

    /// Whether a feed can go up and down among the feeds of its folder.
    fn feed_moves(&self, id: &str) -> (bool, bool) {
        let sib = self.siblings_of_feed(id);
        match sib.iter().position(|x| x == id) {
            Some(at) => (at > 0, at + 1 < sib.len()),
            None => (false, false),
        }
    }

    /// The folders next to `path` (the same parent), in order.
    fn siblings_of_folder(&self, path: &str) -> Vec<String> {
        let parent = |p: &str| {
            p.rsplit_once(bolttorrent_services::FOLDER_SEP)
                .map_or(String::new(), |(a, _)| a.to_owned())
        };
        let mine = parent(path);
        self.folders
            .iter()
            .filter(|f| parent(f) == mine)
            .cloned()
            .collect()
    }

    /// Whether a folder can go up and down among the folders next to it.
    fn folder_moves(&self, path: &str) -> (bool, bool) {
        let sib = self.siblings_of_folder(path);
        match sib.iter().position(|x| x == path) {
            Some(at) => (at > 0, at + 1 < sib.len()),
            None => (false, false),
        }
    }

    /// Moves a feed one place up (`up`) or down among the feeds of its folder.
    fn move_feed(&mut self, id: String, up: bool, cx: &mut Context<Self>) {
        let sib = self.siblings_of_feed(&id);
        let Some(at) = sib.iter().position(|x| *x == id) else {
            return;
        };
        let folder = self
            .feeds
            .iter()
            .flatten()
            .find(|f| f.id == id)
            .map(|f| f.folder.clone())
            .unwrap_or_default();
        let before = if up {
            if at == 0 {
                return;
            }
            Some(sib[at - 1].clone())
        } else {
            if at + 1 >= sib.len() {
                return;
            }
            sib.get(at + 2).cloned()
        };
        self.feed_op(FeedOp::MoveFeed { id, folder, before }, cx);
    }

    /// Moves a folder one place up or down among the folders next to it.
    fn move_folder(&mut self, path: String, up: bool, cx: &mut Context<Self>) {
        let sib = self.siblings_of_folder(&path);
        let Some(at) = sib.iter().position(|x| *x == path) else {
            return;
        };
        let before = if up {
            if at == 0 {
                return;
            }
            Some(sib[at - 1].clone())
        } else {
            if at + 1 >= sib.len() {
                return;
            }
            sib.get(at + 2).cloned()
        };
        self.feed_op(FeedOp::MoveFolder { path, before }, cx);
    }

    /// Marks what is shown as read: the chosen feed, the chosen folder, or everything.
    fn mark_shown_read(&mut self, cx: &mut Context<Self>) {
        let op = FeedOp::MarkRead {
            item: None,
            feed: self.feed.clone(),
            folder: if self.feed.is_none() {
                self.folder.clone()
            } else {
                None
            },
        };
        self.feed_op(op, cx);
    }

    fn mark_item_read(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(it) = self.items.iter_mut().find(|x| x.id == id) {
            if it.read {
                return;
            }
            it.read = true;
            self.items_rev += 1;
        }
        self.feed_op(
            FeedOp::MarkRead {
                item: Some(id.to_owned()),
                feed: None,
                folder: None,
            },
            cx,
        );
    }

    fn copy_text(&mut self, text: String, toast: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.toast(toast, cx);
    }

    /// Opens an article's page in the browser and marks it read.
    fn open_page(&mut self, item_id: String, url: String, cx: &mut Context<Self>) {
        open_web(&url, cx);
        self.mark_item_read(&item_id, cx);
    }

    // ---- rules: clone, episodes, qBittorrent's file ----------------------------------------

    fn clone_current(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.rule().cloned() else {
            return;
        };
        let Some(rules) = self.rules.as_mut() else {
            return;
        };
        let copy = clone_rule(&r, rules);
        self.rule_id = Some(copy.id.clone());
        rules.push(copy);
        self.focus_next = Some(Field::Name);
        cx.notify();
    }

    fn clear_episodes(&mut self, cx: &mut Context<Self>) {
        self.edit_rule(cx, |r| {
            let changed = !r.previously_matched.is_empty() || r.last_match.is_some();
            r.previously_matched.clear();
            r.last_match = None;
            r.take_state = true;
            changed
        });
    }

    /// Saves the rules shown (with unsaved edits) as qBittorrent's `download_rules.json`.
    fn export_rules(&mut self, cx: &mut Context<Self>) {
        let Some(rules) = self.rules.clone() else {
            return;
        };
        let dir = crate::views::dialogs::downloads_dir();
        let rx = cx.prompt_for_new_path(&dir, Some("download_rules.json"));
        let model = self.model.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let what = L("Couldn't export the rules", "Не удалось сохранить правила");
            let to = match rx.await {
                Ok(Ok(Some(path))) => path,
                Ok(Err(e)) => {
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                    return;
                }
                _ => return,
            };
            let task = model.update(cx, |m, cx| {
                let call = m.backend().rss_rules_to_qb(rules);
                m.act(what, call, cx)
            });
            let Some(text) = task.await else { return };
            match std::fs::write(&to, text) {
                Ok(()) => {
                    let _ = this.update(cx, |this, cx| {
                        let shown = to.display().to_string();
                        this.toast(
                            l2(
                                format!("Rules saved for qBittorrent: {shown}"),
                                format!("Правила сохранены для qBittorrent: {shown}"),
                            ),
                            cx,
                        );
                    });
                }
                Err(e) => {
                    let e = anyhow::Error::from(e);
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                }
            }
        })
        .detach();
    }

    /// Reads a qBittorrent rules file into the list as unsaved changes.
    fn import_rules(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let model = self.model.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let what = L("Couldn't import the rules", "Не удалось загрузить правила");
            let path = match rx.await {
                Ok(Ok(Some(paths))) => match paths.into_iter().next() {
                    Some(p) => p,
                    None => return,
                },
                Ok(Err(e)) => {
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                    return;
                }
                _ => return,
            };
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    let e = anyhow::Error::from(e);
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                    return;
                }
            };
            let task = model.update(cx, |m, cx| {
                let call = m.backend().rss_rules_from_qb(text);
                m.act(what, call, cx)
            });
            let Some(rules) = task.await else { return };
            let _ = this.update(cx, |this, cx| {
                let list = this.rules.get_or_insert_with(Vec::new);
                let off = rules.iter().filter(|r| unreadable(r)).count();
                let n = merge_imported(list, rules);
                this.tab = Tab::Rules;
                if this.rule_id.is_none() {
                    this.rule_id = list.first().map(|r| r.id.clone());
                }
                this.editing = None;
                this.toast(
                    l2(
                        format!("{n} rules read; save them to keep them"),
                        format!("Прочитано правил: {n}; сохраните, чтобы они остались"),
                    ),
                    cx,
                );
                if off > 0 {
                    this.toast(
                        l2(
                            format!("Switched off, as their expressions don't work here: {off}"),
                            format!("Выключено, потому что выражения здесь не работают: {off}"),
                        ),
                        cx,
                    );
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_interval(&mut self, mins: u32, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            m.save_app_settings(
                L(
                    "Couldn't save the settings",
                    "Не удалось сохранить настройки",
                ),
                |a| a.rss_refresh_mins = mins,
                cx,
            );
        });
    }

    // ---- rules --------------------------------------------------------------------------

    /// Changes the open rule; `f` says whether anything changed (the boxes echo their own
    /// value when a rule is chosen). A change clears that rule's errors.
    fn edit_rule(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut RssRule) -> bool) {
        let Some(id) = self.rule_id.clone() else {
            return;
        };
        if self.editing.as_deref() != Some(id.as_str()) {
            return;
        }
        let Some(r) = self
            .rules
            .as_mut()
            .and_then(|rs| rs.iter_mut().find(|r| r.id == id))
        else {
            return;
        };
        if f(r) {
            if let Some(e) = self.rule_err.get_mut(&id) {
                *e = RuleErr::default();
            }
            cx.notify();
        }
    }

    fn add_rule(&mut self, cx: &mut Context<Self>) {
        let r = new_rule(self.feed.as_deref());
        self.rule_id = Some(r.id.clone());
        self.rules.get_or_insert_with(Vec::new).push(r);
        self.tab = Tab::Rules;
        self.focus_next = Some(Field::Name);
        cx.notify();
    }

    fn delete_rule(&mut self, cx: &mut Context<Self>) {
        let (Some(rules), Some(id)) = (self.rules.as_mut(), self.rule_id.clone()) else {
            return;
        };
        let Some(i) = rules.iter().position(|r| r.id == id) else {
            return;
        };
        rules.remove(i);
        self.rule_id = rules
            .get(i.min(rules.len().saturating_sub(1)))
            .map(|r| r.id.clone());
        cx.notify();
    }

    fn run_test(&mut self, rule: RssRule, cx: &mut Context<Self>) {
        self.testing = true;
        let call = self.model.read(cx).backend().rss_test_rule(rule.clone());
        self.run(
            L("Couldn't test the rule", "Не удалось проверить правило"),
            call,
            cx,
            move |this, ids, _| {
                this.testing = false;
                if let Some(ids) = ids {
                    this.test = Some((rule, ids));
                    this.show_test = true;
                }
            },
        );
        cx.notify();
    }

    fn save_rules(&mut self, cx: &mut Context<Self>) {
        let Some(rules) = self.rules.clone() else {
            return;
        };
        let errs = validate(&rules);
        let bad = rules.iter().find(|r| errs.contains_key(&r.id)).cloned();
        self.rule_err = errs;
        if let Some(bad) = bad {
            let e = &self.rule_err[&bad.id];
            self.focus_next = Some(if e.name.is_some() {
                Field::Name
            } else if e.must.is_some() {
                Field::Must
            } else if e.not.is_some() {
                Field::Not
            } else {
                Field::Episodes
            });
            self.tab = Tab::Rules;
            self.rule_id = Some(bad.id);
            cx.notify();
            return;
        }
        let next: Vec<RssRule> = rules
            .into_iter()
            .map(|r| RssRule {
                name: r.name.trim().to_owned(),
                ..r
            })
            .collect();
        let call = self.model.read(cx).backend().rss_set_rules(next.clone());
        self.run(
            L("Couldn't save the rules", "Не удалось сохранить правила"),
            call,
            cx,
            move |this, ok, cx| {
                if ok.is_none() {
                    return;
                }
                // the engine took the episodes it was given; later saves keep its own
                let next: Vec<RssRule> = next
                    .into_iter()
                    .map(|r| RssRule {
                        take_state: false,
                        ..r
                    })
                    .collect();
                this.rules = Some(next.clone());
                this.saved = next;
                this.toast(L("Rules saved", "Правила сохранены").to_owned(), cx);
            },
        );
        cx.notify();
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        let model = self.model.clone();
        cx.spawn(
            async move |this: WeakEntity<Self>, cx: &mut AsyncApp| match rx.await {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        let path = path.to_string_lossy().into_owned();
                        let _ = this.update(cx, |this, cx| {
                            this.edit_rule(cx, move |r| {
                                r.folder = Some(path);
                                true
                            })
                        });
                    }
                }
                Ok(Err(e)) => {
                    model.update(cx, |m, cx| {
                        m.failed(
                            L(
                                "Couldn't open the folder picker",
                                "Не удалось открыть выбор папки",
                            ),
                            &e,
                            cx,
                        )
                    });
                }
                _ => {}
            },
        )
        .detach();
    }
}

mod draw;
mod feeds;
mod items;

// ---- small parts ----------------------------------------------------------------------------

fn feed_name(text: &str, off: bool, p: &Palette) -> Div {
    div()
        .truncate()
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if off { p.text_3 } else { p.text })
        .child(text.to_owned())
}

/// `.rr-ed .field`: a 12 px label over a control, 10 px below the one before.
fn ed_field(label: &str, control: impl IntoElement, p: &Palette) -> Div {
    div()
        .mt(px(10.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .text_size(theme::fs(13.))
        .line_height(theme::fs(18.))
        .text_color(p.text_2)
        .child(div().text_size(theme::fs(12.)).child(label.to_owned()))
        .child(control)
}

/// `.cs.rr-h`: the quiet line under a box.
fn small_hint(text: &str, p: &Palette) -> Div {
    div()
        .mt(px(4.))
        .text_size(theme::fs(12.))
        .line_height(theme::fs(17.))
        .text_color(p.text_3)
        .child(text.to_owned())
}

/// A button of `.seg.seg-sm`.
fn seg_btn(id: &'static str, label: &str, on: bool, p: &Palette) -> Stateful<Div> {
    let hover = p.text;
    div()
        .id(id)
        .px(px(10.))
        .py(px(3.))
        .rounded(theme::r(6.))
        .text_size(theme::fs(12.))
        .line_height(theme::fs(18.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .key_stop()
        .map(|d| {
            if on {
                let d = d.text_color(p.text);
                if p.dark {
                    d.bg(p.raise_3)
                } else {
                    d.bg(gpui_kit::white())
                }
            } else {
                d.text_color(p.text_2).hover(move |s| s.text_color(hover))
            }
        })
        .child(label.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(name: &str, must: &str, not: &str) -> RssRule {
        RssRule {
            // Rules made in one millisecond share a time-based id: name them instead.
            id: format!("r-{name}"),
            name: name.into(),
            must_contain: must.into(),
            must_not_contain: not.into(),
            ..new_rule(None)
        }
    }

    #[test]
    fn regex_patterns_are_checked_only_between_slashes() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        assert_eq!(pattern_error("fedora workstation"), None);
        assert_eq!(pattern_error("/fedora \\d+/"), None);
        assert_eq!(pattern_error("/"), None);
        let e = pattern_error("/fedora (/").unwrap();
        assert!(e.starts_with("This /regex/ has an error: "), "{e}");
        assert!(e.ends_with("Fix it or use plain words."), "{e}");
    }

    #[test]
    fn saving_needs_names_and_valid_patterns() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        let ok = rule("Fedora", "fedora", "beta");
        let nameless = rule("  ", "x", "");
        let broken = rule("Bad", "/(/", "/[/");
        let errs = validate(&[ok.clone(), nameless.clone(), broken.clone()]);
        assert!(!errs.contains_key(&ok.id));
        assert!(errs[&nameless.id].name.is_some());
        assert!(errs[&broken.id].must.is_some() && errs[&broken.id].not.is_some());
        // switched off, it keeps its expression and lets the others be saved
        let off = RssRule {
            enabled: false,
            ..broken
        };
        assert!(validate(&[ok, off.clone()]).is_empty());
        assert!(unreadable(&off));
    }

    #[test]
    fn a_rule_without_feeds_says_so() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        let feeds = [feed("a", "")];
        let mut r = rule("R", "", "");
        assert_eq!(rule_line(&r), "every item");
        r.feeds = vec![bolttorrent_services::NO_FEEDS.into()];
        r.enabled = false;
        assert_eq!(rule_line(&r), "off \u{b7} no feeds chosen \u{b7} every item");
        assert!(feeds_note(&r, &feeds).unwrap().contains("takes nothing"));
        r.feeds = vec!["gone".into()];
        assert!(feeds_note(&r, &feeds).unwrap().contains("available"));
        r.feeds.push("a".into());
        assert_eq!(feeds_note(&r, &feeds), None);
    }

    #[test]
    fn feed_addresses_and_sources() {
        assert!(is_feed_url("https://distrowatch.com/news/torrents.xml"));
        assert!(is_feed_url("HTTP://x/rss"));
        assert!(!is_feed_url("ftp://x"));
        assert!(!is_feed_url("https://"));
        assert!(!is_feed_url("https://a b"));
        assert_eq!(
            source_of(" magnet:?xt=urn:btih:abc "),
            Some(Source::Magnet("magnet:?xt=urn:btih:abc".into()))
        );
        assert_eq!(
            source_of("https://x/a.torrent"),
            Some(Source::Url("https://x/a.torrent".into()))
        );
        // Outside data: a letter of several bytes at the seventh place, other programs'
        // schemes, files.
        for bad in ["раздача", "magnetё", "", "file:///c:/x.exe", "ms-settings:x", "c:\\x"] {
            assert_eq!(source_of(bad), None, "{bad}");
        }
        assert!(is_web("HTTPS://x.org/a?b=c#d") && is_web("http://127.0.0.1:9117/dl/1"));
        for bad in [
            "file://server/share/x.lnk",
            "\\\\server\\share",
            "calculator:",
            "javascript:alert(1)",
            "https://",
            "https://x /y",
            "https://x\" --run",
            "httpsё",
        ] {
            assert!(!is_web(bad), "{bad}");
        }
    }

    /// Letters that show nothing or turn the text round would let an address read as another
    /// one: "https://good.org\u{202e}gro.live" shows as good.org…; such an address is no page.
    #[test]
    fn hidden_letters_and_endless_addresses_are_not_pages() {
        for c in [
            '\u{200b}', '\u{200d}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202e}', '\u{2066}',
            '\u{2069}', '\u{feff}', '\u{ad}', '\u{61c}', '\u{2060}',
        ] {
            let url = format!("https://good.org/{c}x");
            assert!(!is_web(&url), "{:x}", c as u32);
            assert_eq!(source_of(&url), None);
        }
        let long = format!("https://x.org/{}", "a".repeat(WEB_MAX));
        assert!(!is_web(&long));
        let fits = format!("https://x.org/{}", "a".repeat(WEB_MAX - "https://x.org/".len()));
        assert!(is_web(&fits));
        // Letters of other languages stay: they are part of many addresses.
        assert!(is_web("https://ru.wikipedia.org/wiki/Торрент"));
    }

    /// A feed removed, or added back, while its rule has unsaved edits: the rule follows the
    /// feed (by its address while it is away) and the edits stay the only difference.
    #[test]
    fn rules_follow_their_feeds() {
        let old = [feed("a", ""), feed("b", "")];
        let mut rules = vec![RssRule {
            id: "r".into(),
            feeds: vec!["a".into(), "b".into(), "https://x/new".into()],
            ..Default::default()
        }];
        let mut new = vec![feed("b", ""), feed("c", "")];
        new[1].url = "https://x/new".into();
        follow_feeds(&mut rules, &old, &new);
        assert_eq!(rules[0].feeds, ["https://x/a", "b", "c"]);
        // Added back it has another id.
        let mut again = feed("a2", "");
        again.url = "https://x/a".into();
        let list = [new[0].clone(), new[1].clone(), again];
        follow_feeds(&mut rules, &new, &list);
        assert_eq!(rules[0].feeds, ["a2", "b", "c"]);
    }

    fn feed(id: &str, folder: &str) -> RssFeed {
        RssFeed {
            id: id.into(),
            url: format!("https://x/{id}"),
            name: id.into(),
            enabled: true,
            last_unix: None,
            error: None,
            items: 0,
            folder: folder.into(),
            unread: 0,
            fails: 0,
        }
    }

    /// Audit 15: while «Вернуть» is offered the list is drawn as the engine will make it.
    #[test]
    fn a_folder_being_removed_gives_its_feeds_to_its_parent() {
        let folders = vec!["TV".to_owned(), "TV\\Shows".to_owned(), "TV\\Shows\\Old".to_owned()];
        let feeds = vec![feed("a", "TV\\Shows"), feed("b", "TV\\Shows\\Old"), feed("c", "TV")];
        let (f, d) = without_folder(&folders, &feeds, "TV\\Shows");
        assert_eq!(f, ["TV", "TV\\Old"]);
        let at: Vec<&str> = d.iter().map(|x| x.folder.as_str()).collect();
        assert_eq!(at, ["TV", "TV\\Old", "TV"]);
        let (f, d) = without_folder(&folders, &feeds, "TV");
        assert_eq!(f, ["Shows", "Shows\\Old"]);
        let at: Vec<&str> = d.iter().map(|x| x.folder.as_str()).collect();
        assert_eq!(at, ["Shows", "Shows\\Old", ""]);
    }

    #[test]
    fn the_feed_list_is_a_tree() {
        let folders = vec!["TV".to_owned(), "TV\\Shows".to_owned(), "Films".to_owned()];
        let feeds = vec![
            feed("a", ""),
            feed("b", "TV\\Shows"),
            feed("c", "Films"),
            feed("d", "TV"),
            feed("e", "Gone"),
        ];
        let t = tree(&folders, &feeds);
        let shown: Vec<String> = t
            .iter()
            .map(|e| match e {
                Entry::Folder { path, depth } => format!("{depth}:[{path}]"),
                Entry::Feed { index, depth } => format!("{depth}:{}", feeds[*index].id),
            })
            .collect();
        assert_eq!(
            shown,
            [
                "0:[TV]",
                "1:[TV\\Shows]",
                "2:b",
                "1:d",
                "0:[Films]",
                "1:c",
                "0:a",
                "0:e"
            ]
        );
        assert_eq!(folder_name("TV\\Shows"), "Shows");
        assert!(in_folder("TV\\Shows", "TV") && !in_folder("TVx", "TV"));
    }

    #[test]
    fn clone_import_and_episode_checks() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        let mut a = rule("Show", "show", "");
        a.previously_matched = vec!["1x1".into()];
        let copy = clone_rule(&a, std::slice::from_ref(&a));
        assert_eq!(copy.name, "Show (copy)");
        assert_ne!(copy.id, a.id);
        assert_eq!(copy.previously_matched, a.previously_matched);
        assert!(copy.take_state);
        let again = clone_rule(&a, &[a.clone(), copy.clone()]);
        assert_eq!(again.name, "Show (copy) 2");

        let mut list = vec![a.clone()];
        let mut imported = rule("Show", "other", "");
        imported.id = "new".into();
        let n = merge_imported(&mut list, vec![imported, rule("New", "x", "")]);
        assert_eq!(n, 2);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, a.id, "a rule of the same name keeps its id");
        assert_eq!(list[0].must_contain, "other");

        assert!(episode_error("1x2;8-15;").is_none());
        assert!(episode_error("").is_none());
        assert!(episode_error("1x2").is_some());
        assert!(expr_error("(", true).is_some());
        assert!(expr_error("(", false).is_none(), "a plain word");
        let mut bad = rule("Bad", "x", "");
        bad.episode_filter = "s1e2".into();
        assert!(validate(&[bad.clone()])[&bad.id].episodes.is_some());
    }

    #[test]
    fn the_current_interval_is_always_offered() {
        assert_eq!(intervals(30), vec![5, 15, 30, 60, 120, 360, 1440]);
        assert_eq!(intervals(45), vec![5, 15, 30, 45, 60, 120, 360, 1440]);
    }

    #[test]
    fn rule_ids_are_base36_of_the_time() {
        assert_eq!(base36(0), "0");
        assert_eq!(base36(35), "z");
        assert_eq!(base36(36), "10");
        assert!(new_rule(Some("f1")).id.starts_with("r-"));
        assert_eq!(new_rule(Some("f1")).feeds, vec!["f1".to_owned()]);
    }
}

/// The tool windows (RSS, Search, Search plugins) in a headless GPUI window on the demo engine,
/// with the app's own key bindings: what a click, a key or Ctrl+V really does. The clipboard is
/// the test platform's, never the system's.
#[cfg(test)]
pub(crate) mod ui {
    use std::sync::Arc;

    use gpui_kit::{
        AnyWindowHandle, Bounds, ClipboardItem, FocusHandle, Focusable as _, Render, TestAppContext, WindowBounds,
        WindowOptions, component::input::InputState, point, size, test::TestWindowExt as _,
    };

    use super::*;
    use crate::{
        api::{
            Backend,
            demo::{DemoBackend, DemoOptions},
        },
        app::{CloseTop, PasteLink},
        appearance::Appearance,
        model::StartOptions,
        prefs::{Look, Prefs},
        views::{search::SearchView, search_plugins::PluginsDialog},
    };

    /// A bare root under the three windows that answers Ctrl+V and Esc as the app's root does.
    pub struct Harness {
        pub model: Entity<AppModel>,
        pub rss: Entity<RssView>,
        pub search: Entity<SearchView>,
        pub plugins: Entity<PluginsDialog>,
        focus: FocusHandle,
        /// How often Ctrl+V got past a text box to the window (the app would add a link).
        pub pasted_links: usize,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .relative()
                .size_full()
                // The app root's context: the window's own Ctrl+V and Esc are bound in it.
                .key_context(crate::app::WINDOW)
                .track_focus(&self.focus)
                .on_action(cx.listener(|this, _: &PasteLink, _, _| this.pasted_links += 1))
                .on_action(cx.listener(|this, _: &CloseTop, _, cx| {
                    this.model.update(cx, |m, cx| m.escape(cx))
                }))
                .child(self.rss.clone())
                .child(self.search.clone())
                .child(self.plugins.clone())
        }
    }

    pub struct Ui {
        pub window: AnyWindowHandle,
        pub h: Entity<Harness>,
        _lang: parking_lot::MutexGuard<'static, ()>,
    }

    impl Ui {
        pub fn model(&self, cx: &mut TestAppContext) -> Entity<AppModel> {
            self.h.read_with(cx, |h, _| h.model.clone())
        }

        /// Runs `f` in the window, then lets the answers of the demo engine come in and the
        /// window draw them.
        pub fn act<R>(
            &self,
            cx: &mut TestAppContext,
            f: impl FnOnce(&mut Window, &mut gpui_kit::App) -> R,
        ) -> R {
            let r = cx.update_window(self.window, |_, w, cx| f(w, cx)).unwrap();
            self.settle(cx);
            r
        }

        pub fn settle(&self, cx: &mut TestAppContext) {
            // On a busy computer an answer's timer can fire before `wait_engine`.
            cx.executor().allow_parking();
            for _ in 0..3 {
                cx.run_until_parked();
                cx.update_window(self.window, |_, w, cx| w.render_frame(cx))
                    .unwrap();
            }
        }

        /// Waits out the demo engine's answers that take real time (a refresh, a Torznab
        /// search: `futures_timer` on its own thread), so that none of them wakes a task after
        /// the test has ended.
        pub fn wait_engine(&self, cx: &mut TestAppContext, ms: u64) {
            // In steps: an answer may start the next wait (the add dialog off: read the link,
            // then add it).
            for _ in 0..ms.div_ceil(100) {
                std::thread::sleep(std::time::Duration::from_millis(100));
                // A running search is polled on the test's own clock.
                cx.executor().advance_clock(std::time::Duration::from_millis(400));
                self.settle(cx);
            }
        }

        /// Puts the caret in a box, as a click would.
        pub fn focus(&self, cx: &mut TestAppContext, s: &Entity<InputState>) {
            let s = s.clone();
            self.act(cx, move |w, cx| s.update(cx, |s, cx| s.focus(w, cx)));
        }

        pub fn press(&self, cx: &mut TestAppContext, keys: &str) {
            self.act(cx, |w, cx| w.press(&crate::keys::pressed(keys), cx));
        }

        pub fn typing(&self, cx: &mut TestAppContext, text: &str) {
            self.act(cx, |w, cx| w.input(text, cx));
        }

        pub fn pasted_links(&self, cx: &mut TestAppContext) -> usize {
            self.h.read_with(cx, |h, _| h.pasted_links)
        }
    }

    /// The demo engine standing still, the window 1200×820, English.
    pub fn open(cx: &mut TestAppContext) -> Ui {
        let lang = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(crate::i18n::Lang::En);
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::app::bind_keys(cx);
            crate::theme::apply(
                cx,
                true,
                Kind::Intake,
                false,
                Look::Tablo,
                &Appearance::default(),
            );
        });
        let backend: Arc<dyn Backend> =
            Arc::new(DemoBackend::without_clock(DemoOptions::default()));
        let model = cx.new(|cx| {
            AppModel::new_with_prefs(backend, Prefs::default(), None, StartOptions::default(), cx)
        });
        let opening = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: point(px(0.), px(0.)),
                            size: size(px(1200.), px(820.)),
                        })),
                        ..Default::default()
                    },
                    cx,
                    move |window, cx| {
                        let rss = cx.new(|cx| RssView::new(model.clone(), cx));
                        let search = cx.new(|cx| SearchView::new(model.clone(), cx));
                        let plugins = cx.new(|cx| PluginsDialog::new(model.clone(), cx));
                        cx.new(|cx| {
                            let focus = cx.focus_handle();
                            window.focus(&focus, cx);
                            Harness {
                                model: model.clone(),
                                rss,
                                search,
                                plugins,
                                focus,
                                pasted_links: 0,
                            }
                        })
                    },
                )
            });
        let (window, h) = cx
            .foreground_executor()
            .block_test(opening)
            .expect("a test window");
        let ui = Ui {
            window,
            h,
            _lang: lang,
        };
        ui.settle(cx);
        ui
    }

    /// The RSS window open on its feeds, read from the demo engine.
    fn open_rss(cx: &mut TestAppContext) -> (Ui, Entity<RssView>) {
        let ui = open(cx);
        let rss = ui.h.read_with(cx, |h, _| h.rss.clone());
        let model = ui.model(cx);
        ui.act(cx, |_, cx| model.update(cx, |m, cx| m.open_rss(true, cx)));
        assert!(
            rss.read_with(cx, |r, _| r.feeds.is_some()),
            "the feeds were read"
        );
        (ui, rss)
    }

    fn inputs<T>(rss: &Entity<RssView>, cx: &mut TestAppContext, f: impl Fn(&Inputs) -> T) -> T {
        rss.read_with(cx, |r, _| f(r.inputs.as_ref().expect("the boxes are made")))
    }

    fn value(s: &Entity<InputState>, cx: &mut TestAppContext) -> String {
        s.read_with(cx, |s, _| s.value().to_string())
    }

    /// «Add a feed»: its box opens with the caret in it.
    fn open_add(ui: &Ui, rss: &Entity<RssView>, cx: &mut TestAppContext) -> Entity<InputState> {
        ui.act(cx, |_, cx| rss.update(cx, |r, cx| r.start_add(cx)));
        let url = inputs(rss, cx, |i| i.add_url.clone());
        let focused = ui.act(cx, |w, cx| url.read(cx).focus_handle(cx).is_focused(w));
        assert!(focused, "the box has the caret");
        url
    }

    #[gpui_kit::test]
    fn a_pasted_feed_address_is_added_with_enter(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let before = rss.read_with(cx, |r, _| r.feeds.as_ref().map_or(0, Vec::len));
        let url = open_add(&ui, &rss, cx);
        cx.write_to_clipboard(ClipboardItem::new_string(
            "https://example.org/releases.rss".into(),
        ));
        ui.press(cx, "ctrl-v");
        assert_eq!(value(&url, cx), "https://example.org/releases.rss");
        assert_eq!(
            ui.pasted_links(cx),
            0,
            "the box took Ctrl+V, not the window"
        );

        ui.press(cx, "enter");
        let (feeds, chosen, err) = rss.read_with(cx, |r, _| {
            (
                r.feeds.clone().unwrap_or_default(),
                r.feed.clone(),
                r.add_err.clone(),
            )
        });
        assert_eq!(err, None);
        assert_eq!(feeds.len(), before + 1, "the feed was added");
        let added = feeds
            .iter()
            .find(|f| f.url == "https://example.org/releases.rss")
            .expect("the new feed is listed");
        assert_eq!(chosen.as_deref(), Some(added.id.as_str()), "and chosen");
        assert_eq!(value(&url, cx), "", "the box is emptied for the next one");
        // A new feed is refreshed at once: the demo answers after 700 ms.
        assert!(rss.read_with(cx, |r, _| r.refreshing.is_some()));
        ui.wait_engine(cx, 900);
        assert!(rss.read_with(cx, |r, _| r.refreshing.is_none()));
    }

    #[gpui_kit::test]
    fn a_box_copies_cuts_and_undoes(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let name = inputs(&rss, cx, |i| i.filter.clone());
        ui.focus(cx, &name);
        ui.typing(cx, "Releases");
        ui.press(cx, "ctrl-a");
        ui.press(cx, "ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
            Some("Releases")
        );
        ui.press(cx, "ctrl-x");
        assert_eq!(value(&name, cx), "");
        ui.press(cx, "ctrl-z");
        assert_eq!(value(&name, cx), "Releases");
        ui.press(cx, "end");
        ui.press(cx, "ctrl-v");
        assert_eq!(value(&name, cx), "ReleasesReleases");
        assert_eq!(ui.pasted_links(cx), 0);
    }

    #[gpui_kit::test]
    fn a_bad_address_says_why_and_keeps_the_caret(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let url = open_add(&ui, &rss, cx);
        ui.typing(cx, "example.org/rss");
        ui.press(cx, "enter");
        assert!(rss.read_with(cx, |r, _| r.add_err.is_some()));
        let focused = ui.act(cx, |w, cx| url.read(cx).focus_handle(cx).is_focused(w));
        assert!(focused, "the address box keeps the caret");
    }

    #[gpui_kit::test]
    fn esc_in_the_rename_box_keeps_the_window(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let folder = rss
            .read_with(cx, |r, _| r.folders.first().cloned())
            .expect("the demo has folders");
        ui.act(cx, |_, cx| {
            rss.update(cx, |r, cx| {
                r.start_rename(Renaming::Folder(folder.clone()), cx)
            })
        });
        let ren = inputs(&rss, cx, |i| i.rename.clone());
        assert_eq!(value(&ren, cx), folder_name(&folder));
        ui.typing(cx, " x");
        ui.press(cx, "escape");
        let model = ui.model(cx);
        assert!(
            model.read_with(cx, |m, _| m.rss_open),
            "Esc gave up the rename only"
        );
        assert!(rss.read_with(cx, |r, _| r.renaming.is_none()));
        assert!(
            rss.read_with(cx, |r, _| r.folders.contains(&folder)),
            "the folder kept its name"
        );
        // The dialog has the focus back: the next Esc closes it.
        ui.press(cx, "escape");
        assert!(!model.read_with(cx, |m, _| m.rss_open));
    }

    #[gpui_kit::test]
    fn a_folder_is_renamed_with_enter(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let folder = rss
            .read_with(cx, |r, _| r.folders.first().cloned())
            .expect("the demo has folders");
        ui.act(cx, |_, cx| {
            rss.update(cx, |r, cx| {
                r.start_rename(Renaming::Folder(folder.clone()), cx)
            })
        });
        ui.press(cx, "ctrl-a");
        ui.typing(cx, "Distros");
        ui.press(cx, "enter");
        let folders = rss.read_with(cx, |r, _| r.folders.clone());
        assert!(
            folders.iter().any(|f| folder_name(f) == "Distros"),
            "{folders:?}"
        );
        let model = ui.model(cx);
        assert!(model.read_with(cx, |m, _| m.rss_open));
    }

    #[gpui_kit::test]
    fn download_follows_the_add_dialog_setting(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let model = ui.model(cx);
        let link = rss
            .read_with(cx, |r, _| r.items.first().map(|i| i.link.clone()))
            .expect("the demo has items");
        // The add dialog on (the default): it opens with the link, over the RSS window.
        ui.act(cx, |_, cx| {
            rss.update(cx, |r, cx| r.download(link.clone(), false, cx))
        });
        assert!(model.read_with(cx, |m, _| m.gate.is_some() && m.rss_open));

        // Off (Settings → Downloads): straight to Intake, the RSS window stays.
        ui.act(cx, |_, cx| {
            model.update(cx, |m, cx| {
                m.open_gate(None, cx);
                let mut s = (**m.snap.as_ref().expect("a snapshot")).clone();
                s.settings.adding.show_dialog = false;
                m.snap = Some(Arc::new(s));
                m.open_rss(true, cx);
            })
        });
        ui.act(cx, |_, cx| {
            rss.update(cx, |r, cx| r.download(link.clone(), false, cx))
        });
        assert!(model.read_with(cx, |m, _| m.gate.is_none() && m.rss_open));
        // The demo reads the link (1.4 s) and adds it (0.2 s), then says so.
        ui.wait_engine(cx, 2000);
        assert!(
            model.read_with(cx, |m, _| !m.toasts.is_empty()),
            "a note says the download was added"
        );
    }

    /// An article whose link may be only a page opens it; its menu has the Download a rule would
    /// try. Once its torrent is added, by hand too, the article counts as downloaded.
    #[gpui_kit::test]
    fn an_article_taken_by_hand_is_marked(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let model = ui.model(cx);
        ui.act(cx, |_, cx| {
            model.update(cx, |m, _| {
                let mut s = (**m.snap.as_ref().expect("a snapshot")).clone();
                s.settings.adding.show_dialog = false;
                m.snap = Some(Arc::new(s));
            })
        });
        // Its feed alone, so that its row is in sight.
        ui.act(cx, |_, cx| {
            rss.update(cx, |r, cx| {
                let page = r.items.iter().find(|x| x.page_link && !x.downloaded);
                r.feed = page.map(|x| x.feed_id.clone());
                cx.notify();
            })
        });
        let (i, id) = rss
            .read_with(cx, |r, _| {
                let shown = &r.order.rows;
                let i = shown.iter().position(|x| r.items[*x].page_link && !r.items[*x].downloaded)?;
                Some((i, r.items[shown[i]].id.clone()))
            })
            .expect("the demo has an article with a page link");
        let row = format!("rss-it-{i}").leak();
        let mut vcx = gpui_kit::VisualTestContext::from_window(ui.window, cx);
        let at = vcx.debug_bounds(row).expect("its row is in sight").center();
        let none = gpui_kit::Modifiers::none();
        vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, none);
        vcx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, none);
        ui.settle(cx);
        let mut vcx = gpui_kit::VisualTestContext::from_window(ui.window, cx);
        let get = vcx.debug_bounds("rss-m-get").expect("its menu offers to download it");
        vcx.simulate_click(get.center(), none);
        ui.wait_engine(cx, 2000);
        assert!(rss.read_with(cx, |r, _| {
            r.items.iter().any(|x| x.id == id && x.downloaded && x.read)
        }));
    }

    /// «Remove folder» waits for its «Undo»; quitting meanwhile still removes it.
    #[gpui_kit::test]
    fn a_folder_being_removed_goes_with_the_app(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        let folder = rss.read_with(cx, |r, _| r.folders[0].clone());
        ui.act(cx, |_, cx| rss.update(cx, |r, cx| r.remove_folder(folder.clone(), cx)));
        let backend = ui.model(cx).read_with(cx, |m, _| m.backend());
        let left = || futures::executor::block_on(backend.rss_folders()).unwrap();
        assert!(left().contains(&folder), "«Undo» is still offered");
        cx.quit();
        assert!(!left().contains(&folder));
    }

    #[gpui_kit::test]
    fn the_rule_boxes_edit_the_rule(cx: &mut TestAppContext) {
        let (ui, rss) = open_rss(cx);
        ui.act(cx, |_, cx| rss.update(cx, |r, cx| r.add_rule(cx)));
        let (name, must, days) = inputs(&rss, cx, |i| {
            (i.name.clone(), i.must.clone(), i.days.clone())
        });
        let focused = ui.act(cx, |w, cx| name.read(cx).focus_handle(cx).is_focused(w));
        assert!(focused, "a new rule puts the caret in its name");
        ui.typing(cx, "Weekly");
        ui.focus(cx, &must);
        cx.write_to_clipboard(ClipboardItem::new_string("show 1080p".into()));
        ui.press(cx, "ctrl-v");
        ui.focus(cx, &days);
        ui.typing(cx, "3");
        ui.typing(cx, "x");
        let r = rss
            .read_with(cx, |r, _| r.rule().cloned())
            .expect("the new rule");
        assert_eq!(r.name, "Weekly");
        assert_eq!(r.must_contain, "show 1080p");
        assert_eq!(r.ignore_days, 3);
        assert_eq!(value(&days, cx), "3", "a letter is refused, not read as 0");
        assert!(rss.read_with(cx, |r, _| r.dirty()));
    }
}
