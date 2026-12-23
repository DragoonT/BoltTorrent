//! RSS (components/Rss.tsx): feeds, their items and the rules that add matching items to
//! Intake. Feeds, items and rules are read again when `AppModel::rss_rev` changes; a rule being
//! written survives closing the window.
//!
//! The parts it shares with Search (`.fx-*`, `.empty`, `.btn-tint`) are here too.
//!
//! In `rss/`: `draw` (the window), `feeds`, `items`, `rules`, `rule_editor`, `matches`, `more_like`,
//! `parts` (its buttons and tables), `text` (addresses and words).

mod parts;
mod text;
#[cfg(test)]
mod tests;

use std::{cell::RefCell, rc::Rc, time::UNIX_EPOCH};

use chrono::{Datelike as _, Timelike as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, ClipboardItem, Context, Div, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Point, ScrollHandle,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Call, DirLook, FeedOp, Kind, RssFeed, RssItem, RssOptions, RssRule, Source},
    format::local,
    i18n::{L, Lc, Lf},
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

pub(crate) use parts::{cell, empty_state, ibtn, text_box, text_scale, th, thead, trow};
use parts::{ed_field, episode_error, expr_error, fx_tab, seg_btn};
pub(crate) use text::{
    full_date, is_hidden, is_web, no_source, open_web, source_error, source_of, unix_now,
};
use text::{bad_address, clone_rule, intervals, is_feed_url, new_rule};

// ---- the rules ----------------------------------------------------------------------------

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
    Like,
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
    /// A rule, by its id.
    Rule(String),
    /// qBittorrent's rule files.
    Rules,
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
    /// The season and the episode a rule starts from.
    season: Entity<InputState>,
    first: Entity<InputState>,
    /// The name in «Качать новые серии».
    like: Entity<InputState>,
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
    /// The feed whose items are shown; None: all.
    feed: Option<String>,
    tab: Tab,
    /// The rule being written, or read closely: a page of its own over both others.
    draft: Option<Draft>,
    /// Counts the pages opened: the boxes are filled anew for each.
    page: u64,
    /// The folder a rule saves to and what the disk says of it, for the page it was asked on.
    disk: RefCell<(u64, String, Option<DirLook>)>,
    filled: u64,
    /// A refresh under way: Some(None) for all feeds.
    refreshing: Option<Option<String>>,
    /// The feed whose removal is being confirmed.
    confirm: Option<String>,
    /// What the draft takes now: the rule as it was asked about, and the ids.
    matches: Option<(RssRule, Vec<String>)>,
    /// Counts the changes of the draft: only the answer to the last one is taken.
    asked: u64,
    /// Rules read from qBittorrent's file, until it is said how they are added.
    imported: Option<Vec<RssRule>>,
    /// The settings that stop every rule.
    options: Option<RssOptions>,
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
    /// Where it was opened: a second menu comes in its place.
    menu_at: Point<Pixels>,
    /// The torrents of the list, to tell what is there already.
    have: Have,
    order: Order,
    /// Counts the readings of `items`.
    items_rev: u64,
    /// The window has just opened: once the feeds are read, the articles get the keys.
    greet: bool,
    /// `--rss more`.
    like_first: bool,
    /// The page was opened from a search result: leaving it leads back there.
    from_search: bool,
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
            feed: None,
            tab: Tab::Items,
            draft: None,
            page: 0,
            disk: RefCell::default(),
            filled: 0,
            refreshing: None,
            confirm: None,
            matches: None,
            asked: 0,
            imported: None,
            options: None,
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
            menu_at: Point::default(),
            have: Have::default(),
            order: Order::default(),
            items_rev: 0,
            greet: false,
            like_first: false,
            from_search: false,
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
                Lf!(
                    "Folder \u{201c}{name}\u{201d} removed; its feeds moved up",
                    "Папка «{name}» убрана, её ленты поднялись выше",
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
        let number = |window: &mut Window, cx: &mut Context<Self>| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .validate(|s, _| s.len() <= 4 && s.chars().all(|c| c.is_ascii_digit()))
            })
        };
        let season = number(window, cx);
        let first = number(window, cx);
        let like = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L("Part of the name", "Часть названия"))
        });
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
            cx.subscribe(&season, |this, _, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    this.start_typed(cx);
                }
            }),
            cx.subscribe(&first, |this, _, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    this.start_typed(cx);
                }
            }),
            cx.subscribe(&like, |this, _, ev: &InputEvent, cx| {
                if let InputEvent::Change = ev {
                    this.like_changed(cx);
                }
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
            season,
            first,
            like,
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
                        if let Some(rules) = &mut this.rules {
                            follow_feeds(rules, &old, new);
                        }
                        if let Some(d) = &mut this.draft {
                            follow_feeds(std::slice::from_mut(&mut d.rule), &old, new);
                            follow_feeds(d.base.as_mut_slice(), &old, new);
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
        let what = Lf!("Couldn't change \u{201c}{name}\u{201d}", "Не удалось изменить «{name}»");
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
        let what = Lf!("Couldn't remove \u{201c}{name}\u{201d}", "Не удалось удалить «{name}»");
        let call = self.model.read(cx).backend().rss_remove_feed(&id);
        self.run(what, call, cx, move |this, ok, cx| {
            if ok.is_none() {
                return;
            }
            if this.feed.as_deref() == Some(id.as_str()) {
                this.feed = None;
            }
            this.toast(
                Lf!("Feed \u{201c}{name}\u{201d} removed", "Лента «{name}» удалена"),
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
}

mod draw;
mod feeds;
mod items;
mod matches;
mod more_like;
mod rule_editor;
mod rules;

use rules::Draft;

// ---- small parts ----------------------------------------------------------------------------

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
        // The demo reads the link (1.4 s) and adds it (0.2 s), then says so. Looked for at every
        // step: with the machine busy the note goes before twenty of them are over.
        let said = (0..60).any(|_| {
            ui.wait_engine(cx, 100);
            model.read_with(cx, |m, _| !m.toasts.is_empty())
        });
        assert!(said, "a note says the download was added");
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
        assert!(rss.read_with(cx, |r, _| r.draft.as_ref().is_some_and(|d| d.changed())));
    }
}
