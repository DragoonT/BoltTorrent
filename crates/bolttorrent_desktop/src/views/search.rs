//! Search (components/Search.tsx, grown into qBittorrent's search engine): a query goes to the
//! owner's Torznab indexers (Jackett, Prowlarr) and to the enabled search plugins at once; each
//! search opens a tab of its own whose results come in as each engine answers. Tabs and the
//! query history come back after a restart (Settings → Search); a middle click closes a tab.
//! What is picked downloads to Intake: magnets and links directly, a plugin's own links through
//! the plugin. `AppModel::search_query` (`--q`) is the demo's query, run once when the window
//! opens.

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Duration,
};

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{AppContext as _, AsyncApp, Context, Entity, ScrollHandle, Subscription, WeakEntity, Window};
use bolttorrent_services::{ARCHIVE, archive_on, plugins::meta};

use crate::{
    api::{
        Indexer, IndexerError, Kind, PluginSearchPage, PluginsView, PythonState, SavedFilter,
        SavedTab, SearchResult, SearchSession, Source,
    },
    i18n::L,
    model::{AppModel, Gate, SettingsSection, ToastTone},
    views::{
        dialogs::{DialogFocus, Menus, Shown},
        have::{self, Have},
        list::viewport::{Lines, line_key},
        offers::Walk,
        popup::Popup,
        rss::{l2, no_source, source_of},
        search_filter as sf,
    },
};

/// Where Python comes from: the owner installs it, BoltTorrent only points the way.
pub const PYTHON_DOWNLOAD: &str = "https://www.python.org/downloads/windows/";
/// How often a running search is asked for what it found.
const POLL: Duration = Duration::from_millis(350);
/// The size boxes start in GB: what is looked for here is a film or a season (`sf::UNITS`).
const GB: usize = 2;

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

/// Biggest, most seeded or newest first (`desc`), else the other way round; unknown values
/// last either way; ties keep the engines' order. `rows`: places in `results`.
fn sort(results: &[SearchResult], rows: &mut [usize], key: SortKey, desc: bool) {
    if desc {
        rows.sort_by_key(|i| std::cmp::Reverse(key.of(&results[*i])));
    } else {
        rows.sort_by_key(|i| {
            let k = key.of(&results[*i]);
            (k < 0, k)
        });
    }
}

/// The filter row's boxes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum FBox {
    Text,
    SeedsMin,
    SeedsMax,
    SizeMin,
    SizeMax,
}

const FBOXES: [FBox; 5] = [
    FBox::Text,
    FBox::SeedsMin,
    FBox::SeedsMax,
    FBox::SizeMin,
    FBox::SizeMax,
];

/// One search: its query, what came back and what is still running.
struct Tab {
    id: u64,
    query: String,
    category: String,
    results: Vec<SearchResult>,
    /// The sources that did not answer.
    errors: Vec<IndexerError>,
    /// The search is being started.
    starting: bool,
    /// The search under way and where its next poll starts.
    job: Option<u64>,
    next: usize,
    /// Who has not answered yet, and how many were asked.
    waiting: Vec<String>,
    asked: u32,
    filter: SavedFilter,
    /// The unit both boxes of the size are in.
    unit: usize,
    /// The row of the exact filters was opened.
    filters_open: bool,
    /// Counts the changes of `results`: what is shown of them is worked out once for each.
    rev: u64,
    /// Came back from the last run; its results may not have been kept.
    restored: bool,
    /// No engine that is on knows the category, so none was asked.
    unasked: bool,
    /// The engines couldn't be asked (a toast said why).
    failed: bool,
}

impl Tab {
    fn new(id: u64, query: String, category: String) -> Self {
        Tab {
            id,
            query,
            category,
            results: Vec::new(),
            errors: Vec::new(),
            starting: false,
            job: None,
            next: 0,
            waiting: Vec::new(),
            asked: 0,
            filter: SavedFilter::default(),
            unit: GB,
            filters_open: false,
            rev: 0,
            restored: false,
            unasked: false,
            failed: false,
        }
    }

    fn busy(&self) -> bool {
        self.starting || self.job.is_some()
    }

    fn take(&mut self, page: PluginSearchPage) {
        self.rev += u64::from(!page.hits.is_empty());
        self.results.extend(page.hits);
        self.next = page.next;
        self.errors = page.errors;
        self.waiting = page.waiting;
        self.asked = page.asked;
        self.unasked = page.asked == 0;
        if page.running == 0 {
            self.job = None;
        }
    }
}

/// What the open menu is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Menu {
    /// A result, by its key.
    Result(u64),
    History,
}

/// The open tab's results that are shown, by their places in it, with the key of each. Worked out
/// again when the results, the filter or the order change, not with every frame.
#[derive(Default)]
struct Order {
    of: Option<(u64, u64, SavedFilter, SortKey, bool)>,
    rows: Rc<Vec<usize>>,
    keys: Rc<Vec<u64>>,
}

pub struct SearchView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    presence: Shown<()>,
    query: Option<Entity<InputState>>,
    boxes: HashMap<FBox, Entity<InputState>>,
    /// Filter boxes whose text isn't a number.
    bad: HashSet<FBox>,
    _subs: Vec<Subscription>,
    shown: bool,
    /// Bumped when the window closes: a late list of indexers is dropped.
    era: u64,
    indexers: Option<Vec<Indexer>>,
    failed: bool,
    plugins: Option<PluginsView>,
    tabs: Vec<Tab>,
    current: usize,
    next_tab: u64,
    history: Vec<String>,
    session_loaded: bool,
    /// The category new searches use (an index of `meta::CATEGORIES`).
    category: usize,
    sort: SortKey,
    /// Biggest first; a second click on the column's header turns it round.
    sort_desc: bool,
    polling: bool,
    menus: Menus,
    /// The tab whose filters the boxes show.
    synced_tab: Option<u64>,
    /// The link a plugin is fetching.
    fetching: Option<String>,
    /// The plugins dialog was open: when it closes, the list is read again.
    plugins_was_open: bool,
    demo_ran: bool,
    focus_query: bool,
    /// The demo's query, typed into the box on the next frame.
    pending_text: Option<String>,
    scroll: ScrollHandle,
    lines: Lines,
    /// The chosen result and the one under the pointer.
    walk: Walk,
    /// The open menu, and what it is of.
    popup: Option<Popup>,
    menu: Menu,
    /// The torrents of the list, to tell what is there already.
    have: Have,
    order: Order,
    /// The names of what the RSS feeds have, and the feeds: their next episodes can be had.
    fed: HashMap<String, Vec<String>>,
    /// The words in the box are chosen whole: the next letter starts a new query.
    select_query: bool,
    /// The tab strip: a new or picked tab is scrolled into sight (`reveal_tab`).
    tabs_scroll: ScrollHandle,
    reveal_tab: bool,
}

/// A source as the window calls it: the built-in one has a name in each language.
pub(crate) fn source_name(name: &str) -> &str {
    if name == ARCHIVE { L("Internet Archive", "Архив Интернета") } else { name }
}

/// Who a running search still waits for.
fn waiting_text(waiting: &[String], asked: u32) -> String {
    let left = waiting.len() as u32;
    let done = asked.saturating_sub(left);
    let who = match waiting {
        [] => return L("Searching\u{2026}", "Ищем\u{2026}").to_owned(),
        [a] => source_name(a).to_owned(),
        [a, b] => format!("{}, {}", source_name(a), source_name(b)),
        [a, ..] => l2(
            format!("{} and {} more", source_name(a), left - 1),
            format!("{} и ещё {}", source_name(a), left - 1),
        ),
    };
    if done == 0 {
        l2(format!("Asking {who}"), format!("Спрашиваем: {who}"))
    } else {
        l2(
            format!("{done} of {asked} answered, waiting for {who}"),
            format!("Ответили {done} из {asked}, ждём: {who}"),
        )
    }
}

fn is_magnet(link: &str) -> bool {
    link.trim().to_ascii_lowercase().starts_with("magnet:")
}

impl SearchView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            presence: Shown::default(),
            query: None,
            boxes: HashMap::new(),
            bad: HashSet::new(),
            _subs: Vec::new(),
            shown: false,
            era: 0,
            indexers: None,
            failed: false,
            plugins: None,
            tabs: Vec::new(),
            current: 0,
            next_tab: 0,
            history: Vec::new(),
            session_loaded: false,
            category: 0,
            sort: SortKey::Seeders,
            sort_desc: true,
            polling: false,
            menus: Menus::default(),
            synced_tab: None,
            fetching: None,
            plugins_was_open: false,
            demo_ran: false,
            focus_query: false,
            pending_text: None,
            scroll: ScrollHandle::new(),
            lines: Lines::default(),
            walk: Walk::new(cx),
            popup: None,
            menu: Menu::History,
            have: Have::default(),
            order: Order::default(),
            fed: HashMap::new(),
            select_query: false,
            tabs_scroll: ScrollHandle::new(),
            reveal_tab: false,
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

    /// The filter boxes, made once.
    fn ensure_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.boxes.is_empty() {
            return;
        }
        for b in FBOXES {
            let ph = match b {
                FBox::Text => L("Filter by name", "Фильтр по названию"),
                FBox::SeedsMin | FBox::SizeMin => L("from", "от"),
                FBox::SeedsMax | FBox::SizeMax => L("to", "до"),
            };
            let s = cx.new(|cx| InputState::new(window, cx).placeholder(ph));
            self._subs
                .push(cx.subscribe(&s, move |this, _, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Change) {
                        this.filter_changed(b, cx);
                    }
                }));
            self.boxes.insert(b, s);
        }
    }

    fn box_text(&self, b: FBox, cx: &Context<Self>) -> String {
        self.boxes
            .get(&b)
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default()
    }

    /// A box changed: its value goes into the open tab's filter when it reads.
    fn filter_changed(&mut self, b: FBox, cx: &mut Context<Self>) {
        let t = self.box_text(b, cx);
        let Some(tab) = self.tabs.get_mut(self.current) else {
            return;
        };
        let ok = match b {
            FBox::Text => {
                tab.filter.text = t;
                true
            }
            FBox::SeedsMin => sf::parse_count(&t)
                .map(|v| tab.filter.min_seeds = v)
                .is_ok(),
            FBox::SeedsMax => sf::parse_count(&t)
                .map(|v| tab.filter.max_seeds = v)
                .is_ok(),
            FBox::SizeMin => sf::parse_size(&t, tab.unit)
                .map(|v| tab.filter.min_size = v)
                .is_ok(),
            FBox::SizeMax => sf::parse_size(&t, tab.unit)
                .map(|v| tab.filter.max_size = v)
                .is_ok(),
        };
        if ok {
            self.bad.remove(&b);
        } else {
            self.bad.insert(b);
        }
        cx.notify();
    }

    /// The boxes show the open tab's filters (after a switch of tabs).
    fn sync_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get(self.current) else {
            return;
        };
        if self.synced_tab == Some(tab.id) {
            return;
        }
        self.synced_tab = Some(tab.id);
        let f = tab.filter.clone();
        let (unit, query) = (tab.unit, tab.query.clone());
        let n = |v: Option<u32>| v.map(|v| v.to_string()).unwrap_or_default();
        let values = [
            (FBox::Text, f.text.clone()),
            (FBox::SeedsMin, n(f.min_seeds)),
            (FBox::SeedsMax, n(f.max_seeds)),
            (FBox::SizeMin, sf::size_text(f.min_size, unit)),
            (FBox::SizeMax, sf::size_text(f.max_size, unit)),
        ];
        for (b, v) in values {
            if let Some(s) = self.boxes.get(&b) {
                s.update(cx, |s, cx| s.set_value(v, window, cx));
            }
        }
        self.bad.clear();
        // The box says what the results answer.
        if self.pending_text.is_none() {
            self.pending_text = Some(query);
        }
    }

    fn text(&self, cx: &Context<Self>) -> String {
        self.query
            .as_ref()
            .map(|q| q.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.menus.close() || self.popup.take().is_some() {
            cx.notify();
            return;
        }
        self.save_session(cx);
        self.model.update(cx, |m, cx| m.open_search(false, cx));
    }

    fn open_search_settings(&mut self, cx: &mut Context<Self>) {
        self.save_session(cx);
        self.model.update(cx, |m, cx| {
            m.open_search(false, cx);
            m.open_settings(true, Some(SettingsSection::Search), cx);
        });
    }

    fn open_plugins(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.open_plugins(true, cx));
    }

    fn enabled_indexers(&self) -> Vec<String> {
        self.indexers
            .iter()
            .flatten()
            .filter(|x| x.enabled)
            .map(|x| x.name.clone())
            .collect()
    }

    /// Enabled plugins that load (their own names).
    fn enabled_plugins(&self) -> Vec<String> {
        self.plugins
            .iter()
            .flat_map(|v| &v.plugins)
            .filter(|p| p.enabled && p.error.is_none())
            .map(|p| p.display_name().to_owned())
            .collect()
    }

    fn python_ok(&self) -> bool {
        self.plugins
            .as_ref()
            .is_some_and(|v| v.python.state == PythonState::Ok)
    }

    /// A source of the owner's own would answer: an indexer that is on, or a plugin that is on
    /// with Python to run it.
    fn own_sources(&self) -> bool {
        !self.enabled_indexers().is_empty()
            || (!self.enabled_plugins().is_empty() && self.python_ok())
    }

    /// The built-in source is asked (`archive_on`).
    fn archive(&self) -> bool {
        self.plugins
            .as_ref()
            .is_some_and(|v| archive_on(v.settings.archive, self.own_sources()))
    }

    /// Someone would answer. Without that a search would open a tab that only says «nothing
    /// found».
    fn can_search(&self) -> bool {
        self.own_sources() || self.archive()
    }

    fn tab_index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    // ---- searching -------------------------------------------------------------------------

    /// Searches for `text` (the demo's query; else what is typed) in a new tab.
    fn run(&mut self, text: Option<String>, cx: &mut Context<Self>) {
        let query = text.unwrap_or_else(|| self.text(cx)).trim().to_owned();
        if query.is_empty() || !self.can_search() {
            return;
        }
        let cat = meta::CATEGORIES[self.category.min(meta::CATEGORIES.len() - 1)].to_owned();
        // The same words once more: the open tab asks again, there is nothing for a second one.
        if let Some(t) = self.tabs.get(self.current)
            && t.query == query
            && t.category == cat
        {
            if !t.busy() {
                self.again(t.id, cx);
            }
            return;
        }
        let len = self
            .plugins
            .as_ref()
            .map_or(50, |v| v.settings.history_len as usize);
        sf::remember(&mut self.history, &query, len);
        self.next_tab += 1;
        self.tabs.push(Tab::new(self.next_tab, query, cat));
        self.current = self.tabs.len() - 1;
        self.reveal_tab = true;
        self.start(self.next_tab, cx);
    }

    /// The tab `id` asks every engine again (a tab brought back without its results).
    fn again(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(i) = self.tab_index(id) {
            let t = &mut self.tabs[i];
            t.results.clear();
            t.rev += 1;
            t.errors.clear();
            t.restored = false;
            self.start(id, cx);
        }
    }

    /// Asks every source that is on for the tab `id`.
    fn start(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(i) = self.tab_index(id) else { return };
        let t = &mut self.tabs[i];
        let (query, cat) = (t.query.clone(), t.category.clone());
        t.starting = true;
        t.unasked = false;
        t.failed = false;
        t.next = 0;
        t.waiting.clear();
        let call = self.model.read(cx).backend().find_start(query, cat);
        let task = self.model.update(cx, |m, cx| {
            m.act(L("Couldn't search", "Не удалось выполнить поиск"), call, cx)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let job = task.await;
            let _ = this.update(cx, |this, cx| {
                let at = this.tab_index(id).filter(|i| this.tabs[*i].starting);
                let Some(i) = at else {
                    // Closed or stopped before it started: the search ends at once.
                    if let Some(job) = job {
                        let call = this.model.read(cx).backend().plugin_search_stop(job);
                        cx.background_spawn(call).detach();
                    }
                    return;
                };
                let t = &mut this.tabs[i];
                t.starting = false;
                t.failed = job.is_none();
                t.job = job;
                if job.is_some() {
                    this.ensure_polling(cx);
                }
                this.finished(cx);
            });
        })
        .detach();
        cx.notify();
    }

    /// A part of a search ended: when nothing runs any more, the tabs are kept.
    fn finished(&mut self, cx: &mut Context<Self>) {
        if !self.tabs.iter().any(Tab::busy) {
            self.save_session(cx);
        }
        cx.notify();
    }

    /// Asks the running searches for news until none runs.
    fn ensure_polling(&mut self, cx: &mut Context<Self>) {
        if self.polling {
            return;
        }
        self.polling = true;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            // At once the first time: who is asked is known from the start.
            let mut wait = Duration::ZERO;
            loop {
                cx.background_executor().timer(wait).await;
                wait = POLL;
                let calls = this
                    .update(cx, |this, cx| {
                        let b = this.model.read(cx).backend();
                        let calls: Vec<_> = this
                            .tabs
                            .iter()
                            .filter_map(|t| {
                                t.job.map(|j| (t.id, j, b.plugin_search_poll(j, t.next)))
                            })
                            .collect();
                        if calls.is_empty() {
                            this.polling = false;
                        }
                        calls
                    })
                    .unwrap_or_default();
                if calls.is_empty() {
                    break;
                }
                for (id, job, call) in calls {
                    let page = call.await;
                    let _ = this.update(cx, |this, cx| {
                        let Some(i) = this.tab_index(id) else { return };
                        let t = &mut this.tabs[i];
                        if t.job != Some(job) {
                            return;
                        }
                        match page {
                            Ok(p) => t.take(p),
                            Err(_) => {
                                t.job = None;
                                t.failed = true;
                            }
                        }
                        this.finished(cx);
                    });
                }
            }
        })
        .detach();
    }

    /// Stops the open tab's search; what came stays.
    fn stop(&mut self, cx: &mut Context<Self>) {
        let Some(t) = self.tabs.get_mut(self.current) else {
            return;
        };
        t.starting = false;
        t.waiting.clear();
        if let Some(job) = t.job.take() {
            let b = self.model.read(cx).backend();
            // What it found up to now still comes in.
            let (id, next) = (t.id, t.next);
            let stop = b.plugin_search_stop(job);
            let poll = b.plugin_search_poll(job, next);
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let _ = stop.await;
                let page = poll.await;
                let _ = this.update(cx, |this, cx| {
                    if let (Some(i), Ok(p)) = (this.tab_index(id), page) {
                        this.tabs[i].take(p);
                    }
                    this.finished(cx);
                });
            })
            .detach();
        }
        self.finished(cx);
    }

    fn close_tab(&mut self, i: usize, cx: &mut Context<Self>) {
        if i >= self.tabs.len() {
            return;
        }
        let t = self.tabs.remove(i);
        if let Some(job) = t.job {
            let call = self.model.read(cx).backend().plugin_search_stop(job);
            cx.background_spawn(call).detach();
        }
        if self.current >= self.tabs.len() {
            self.current = self.tabs.len().saturating_sub(1);
        } else if i < self.current {
            self.current -= 1;
        }
        self.synced_tab = None;
        self.reveal_tab = true;
        self.save_session(cx);
        cx.notify();
    }

    fn pick_tab(&mut self, i: usize, cx: &mut Context<Self>) {
        if i < self.tabs.len() && i != self.current {
            self.current = i;
            self.synced_tab = None;
            self.reveal_tab = true;
            cx.notify();
        }
    }

    // ---- what is shown -------------------------------------------------------------------

    /// The open tab's results that pass its filter, in the chosen order.
    fn order(&mut self) -> (Rc<Vec<usize>>, Rc<Vec<u64>>) {
        let Some(t) = self.tabs.get(self.current) else {
            return Default::default();
        };
        let of = (t.id, t.rev, t.filter.clone(), self.sort, self.sort_desc);
        if self.order.of.as_ref() != Some(&of) {
            let mut rows: Vec<usize> = (0..t.results.len())
                .filter(|i| sf::passes(&t.results[*i], &t.filter, &t.query))
                .collect();
            sort(&t.results, &mut rows, self.sort, self.sort_desc);
            let key = |i: &usize| {
                let r = &t.results[*i];
                line_key((&r.link, &r.title, &r.indexer))
            };
            self.order.keys = Rc::new(rows.iter().map(key).collect());
            self.order.rows = Rc::new(rows);
            self.order.of = Some(of);
        }
        (self.order.rows.clone(), self.order.keys.clone())
    }

    /// The result with this key, if it is shown.
    fn result(&mut self, key: u64) -> Option<SearchResult> {
        let (rows, keys) = self.order();
        let i = rows[keys.iter().position(|k| *k == key)?];
        self.tabs.get(self.current)?.results.get(i).cloned()
    }

    // ---- what is kept --------------------------------------------------------------------

    fn save_session(&mut self, cx: &mut Context<Self>) {
        if !self.session_loaded {
            return;
        }
        let s = SearchSession {
            tabs: self
                .tabs
                .iter()
                .map(|t| SavedTab {
                    query: t.query.clone(),
                    category: t.category.clone(),
                    results: t.results.clone(),
                    filter: t.filter.clone(),
                })
                .collect(),
            current: self.current,
            history: self.history.clone(),
        };
        let call = self.model.read(cx).backend().set_search_session(s);
        self.model
            .update(cx, |m, cx| {
                m.act(
                    L(
                        "Couldn't keep the search tabs",
                        "Не удалось сохранить вкладки поиска",
                    ),
                    call,
                    cx,
                )
            })
            .detach();
    }

    fn restore(&mut self, s: SearchSession) {
        self.history = s.history;
        for t in s.tabs {
            self.next_tab += 1;
            let mut tab = Tab::new(self.next_tab, t.query, t.category);
            if let Some(size) = t.filter.min_size.or(t.filter.max_size) {
                tab.unit = sf::unit_for(Some(size));
            }
            tab.results = t.results;
            tab.filter = t.filter;
            tab.restored = true;
            self.tabs.push(tab);
        }
        self.current = s.current.min(self.tabs.len().saturating_sub(1));
        self.synced_tab = None;
        self.reveal_tab = true;
    }

    // ---- downloading ---------------------------------------------------------------------

    /// To Intake: through the add dialog, which opens over the results and gives them back, or at
    /// once (`now`, or when the dialog is switched off).
    fn add(&mut self, source: Source, now: bool, cx: &mut Context<Self>) {
        self.save_session(cx);
        self.model.update(cx, |m, cx| {
            let direct = now
                || m.snap
                    .as_deref()
                    .is_some_and(|s| !s.settings.adding.show_dialog);
            if direct {
                crate::views::dialogs::quick::add_now(m, vec![source], cx);
            } else {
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

    fn download(&mut self, r: SearchResult, now: bool, cx: &mut Context<Self>) {
        let own = r.plugin.as_deref().filter(|pid| {
            !is_magnet(&r.link)
                && self
                    .plugins
                    .iter()
                    .flat_map(|v| &v.plugins)
                    .any(|p| p.id == *pid && p.downloads)
        });
        let Some(pid) = own.map(str::to_owned) else {
            match source_of(&r.link) {
                Some(source) => self.add(source, now, cx),
                None => self.model.update(cx, |m, cx| {
                    m.toast(no_source(), ToastTone::Error, None, None, cx);
                }),
            }
            return;
        };
        // The plugin fetches its own result (5.3), then it is added like a file.
        let link = r.link.clone();
        self.fetching = Some(link.clone());
        let call = self.model.read(cx).backend().plugin_download(&pid, &r.link);
        let task = self.model.update(cx, |m, cx| {
            m.act(
                L(
                    "The plugin couldn't download the torrent",
                    "Плагин не смог скачать торрент",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let path = task.await;
            let _ = this.update(cx, |this, cx| {
                this.fetching = None;
                if let Some(got) = path {
                    // some plugins find a magnet instead of saving a file
                    let source = match is_magnet(&got) {
                        true => Source::Magnet(got.trim().to_owned()),
                        false => Source::File(got),
                    };
                    this.model.update(cx, |m, _| have::fetched(m, &source, &link));
                    this.add(source, now, cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    // ---- loading ---------------------------------------------------------------------------

    fn load(&mut self, cx: &mut Context<Self>) {
        let era = self.era;
        let b = self.model.read(cx).backend();
        let (ix_call, pl_call) = (b.indexers(), b.search_plugins(false));
        let session_call = (!self.session_loaded).then(|| b.search_session());
        self.read_fed(cx);
        let task = self.model.update(cx, |m, cx| {
            m.act(
                L(
                    "Couldn't read the indexers",
                    "Не удалось прочитать индексаторы",
                ),
                ix_call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let plugins = pl_call.await.ok();
            let session = match session_call {
                Some(c) => Some(c.await.unwrap_or_default()),
                None => None,
            };
            let r = task.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(s) = session
                    && !this.session_loaded
                {
                    this.session_loaded = true;
                    this.restore(s);
                }
                this.plugins = plugins.or(this.plugins.take());
                if this.era != era {
                    return;
                }
                let Some(list) = r else {
                    this.failed = true;
                    cx.notify();
                    return;
                };
                this.indexers = Some(list);
                let any_on = this.can_search();
                this.focus_query = any_on;
                this.select_query = this.focus_query;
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

    /// The plugins again (after their dialog closed).
    fn load_plugins(&mut self, cx: &mut Context<Self>) {
        let call = self.model.read(cx).backend().search_plugins(false);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(v) = call.await {
                let _ = this.update(cx, |this, cx| {
                    this.plugins = Some(v);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

mod bar;
mod draw;
mod follow;
mod table;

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
            plugin: None,
            info_hash: None,
        }
    }

    #[test]
    fn sorts_biggest_first_and_unknown_last() {
        let list = vec![
            r("a", Some(5), None, Some(30)),
            r("b", None, Some(9), Some(10)),
            r("c", Some(7), Some(2), None),
        ];
        let titles = |k, desc| {
            let mut v = vec![0, 1, 2];
            sort(&list, &mut v, k, desc);
            v.into_iter().map(|i| list[i].title.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(titles(SortKey::Seeders, true), ["b", "c", "a"]);
        assert_eq!(titles(SortKey::Size, true), ["c", "a", "b"]);
        assert_eq!(titles(SortKey::Date, true), ["a", "b", "c"]);
        // Turned round: smallest first, and what has no value stays last.
        assert_eq!(titles(SortKey::Seeders, false), ["c", "b", "a"]);
        assert_eq!(titles(SortKey::Size, false), ["a", "c", "b"]);
        assert_eq!(titles(SortKey::Date, false), ["b", "a", "c"]);
    }

    #[test]
    fn zero_seeders_sort_above_unknown() {
        let list = vec![r("x", None, None, None), r("y", None, Some(0), None)];
        for desc in [true, false] {
            let mut v = vec![0, 1];
            sort(&list, &mut v, SortKey::Seeders, desc);
            assert_eq!(v, [1, 0]);
        }
    }

    /// The search window in a headless window on the demo engine (`rss::ui`).
    mod ui {
        use gpui_kit::{ClipboardItem, TestAppContext};

        use super::*;
        use crate::views::rss::ui::{Ui, open};

        fn open_search(cx: &mut TestAppContext) -> (Ui, Entity<SearchView>) {
            let ui = open(cx);
            let view = ui.h.read_with(cx, |h, _| h.search.clone());
            let model = ui.model(cx);
            ui.act(cx, |_, cx| {
                model.update(cx, |m, cx| m.open_search(true, cx))
            });
            assert!(
                view.read_with(cx, |v, _| v.indexers.is_some()),
                "the indexers were read"
            );
            (ui, view)
        }

        #[gpui_kit::test]
        fn a_pasted_query_searches_in_a_new_tab(cx: &mut TestAppContext) {
            let (ui, view) = open_search(cx);
            let before = view.read_with(cx, |v, _| v.tabs.len());
            let q = view
                .read_with(cx, |v, _| v.query.clone())
                .expect("the query box");
            ui.focus(cx, &q);
            cx.write_to_clipboard(ClipboardItem::new_string("debian netinst".into()));
            ui.press(cx, "ctrl-v");
            assert_eq!(
                q.read_with(cx, |s, _| s.value().to_string()),
                "debian netinst"
            );
            assert_eq!(
                ui.pasted_links(cx),
                0,
                "the box took Ctrl+V, not the window"
            );
            ui.press(cx, "enter");
            let (tabs, current, history) = view.read_with(cx, |v, _| {
                (
                    v.tabs.iter().map(|t| t.query.clone()).collect::<Vec<_>>(),
                    v.current,
                    v.history.clone(),
                )
            });
            assert_eq!(tabs.len(), before + 1);
            assert_eq!(
                tabs[current], "debian netinst",
                "the new tab is the open one"
            );
            assert_eq!(history.first().map(String::as_str), Some("debian netinst"));
            // The demo's indexers answer after 900 ms.
            ui.wait_engine(cx, 1100);
            let found = view.read_with(cx, |v, _| v.tabs[v.current].results.len());
            assert!(found > 0, "the indexers' results came into the tab");
        }

        /// Audit 7: searches from last time are on screen, but nothing would answer a new one:
        /// the window says why and offers plugins or an indexer.
        #[gpui_kit::test]
        fn with_nothing_to_search_with_the_window_says_why(cx: &mut TestAppContext) {
            let (ui, view) = open_search(cx);
            let mut vcx = gpui_kit::VisualTestContext::from_window(ui.window, cx);
            assert!(
                vcx.debug_bounds("sx-none").is_none(),
                "the demo has indexers and plugins"
            );
            ui.act(cx, |_, cx| {
                view.update(cx, |v, cx| {
                    v.indexers = Some(Vec::new());
                    if let Some(pl) = v.plugins.as_mut() {
                        pl.plugins.clear();
                        pl.settings.archive = Some(false);
                    }
                    v.tabs.push(Tab::new(9, "q".into(), "all".into()));
                    v.current = v.tabs.len() - 1;
                    cx.notify();
                })
            });
            let mut vcx = gpui_kit::VisualTestContext::from_window(ui.window, cx);
            assert!(vcx.debug_bounds("sx-none").is_some(), "the note says why");
        }

        /// Nothing set up, nothing chosen: the built-in source is named before the first search,
        /// and a name and Enter find something. Typing alone asks nobody.
        #[gpui_kit::test]
        fn a_new_person_can_search_at_once(cx: &mut TestAppContext) {
            let ui = open(cx);
            let model = ui.model(cx);
            let view = ui.h.read_with(cx, |h, _| h.search.clone());
            ui.act(cx, |_, cx| {
                model.update(cx, |m, cx| {
                    let o = crate::model::StartOptions { indexers_none: true, ..Default::default() };
                    m.apply_start(o, cx);
                    m.open_search(true, cx);
                })
            });
            let mut vcx = gpui_kit::VisualTestContext::from_window(ui.window, cx);
            assert!(vcx.debug_bounds("sx-start-archive").is_some());
            let q = view.read_with(cx, |v, _| v.query.clone()).expect("the query box");
            ui.focus(cx, &q);
            ui.typing(cx, "living dead");
            assert!(view.read_with(cx, |v, _| v.tabs.is_empty()), "typing asks nobody");
            ui.press(cx, "enter");
            ui.wait_engine(cx, 1200);
            let (names, busy) = view.read_with(cx, |v, _| {
                let t = &v.tabs[v.current];
                (t.results.iter().map(|r| r.indexer.clone()).collect::<Vec<_>>(), t.busy())
            });
            assert!(!names.is_empty() && names.iter().all(|n| n == ARCHIVE), "{names:?}");
            assert!(!busy);
        }

        /// One source hangs: the others' results are there, and the window says whom it waits for.
        #[gpui_kit::test]
        fn a_slow_source_is_named_while_the_others_show(cx: &mut TestAppContext) {
            let (ui, view) = open_search(cx);
            ui.act(cx, |_, cx| view.update(cx, |v, cx| v.run(Some("ubuntu slow fail".into()), cx)));
            ui.wait_engine(cx, 2000);
            let (n, waiting, asked, errors) = view.read_with(cx, |v, _| {
                let t = &v.tabs[v.current];
                (t.results.len(), t.waiting.clone(), t.asked, t.errors.len())
            });
            assert!(n > 0);
            assert_eq!((waiting.len(), asked, errors), (1, 3, 1), "{waiting:?}");
            ui.act(cx, |_, cx| view.update(cx, |v, cx| v.stop(cx)));
            ui.wait_engine(cx, 100);
            let (left, busy) = view.read_with(cx, |v, _| (v.tabs[v.current].results.len(), v.tabs[v.current].busy()));
            assert_eq!((left, busy), (n, false), "what came stays");
        }

        /// No engine that is on knows the category: the tab says so instead of "Nothing found",
        /// and the Torznab indexers are not asked for everything under that name.
        #[gpui_kit::test]
        fn a_category_nobody_knows_is_said_so(cx: &mut TestAppContext) {
            let (ui, view) = open_search(cx);
            ui.act(cx, |_, cx| {
                view.update(cx, |v, cx| {
                    for p in v.plugins.iter_mut().flat_map(|v| &mut v.plugins) {
                        p.categories = vec!["all".into(), "movies".into()];
                    }
                    v.category = meta::CATEGORIES.iter().position(|c| *c == "pictures").unwrap();
                    v.run(Some("debian".into()), cx);
                })
            });
            let tab = |cx: &mut TestAppContext| {
                view.read_with(cx, |v, _| {
                    let t = &v.tabs[v.current];
                    (t.unasked, t.busy(), t.results.len())
                })
            };
            assert_eq!(tab(cx), (true, false, 0), "nobody was asked");
            let mut vcx = gpui_kit::VisualTestContext::from_window(ui.window, cx);
            assert!(vcx.debug_bounds("sx-unasked").is_some());
            // «Search in everything» asks them all.
            ui.act(cx, |_, cx| {
                view.update(cx, |v, cx| {
                    let id = v.tabs[v.current].id;
                    v.tabs[v.current].category = "all".into();
                    v.again(id, cx);
                })
            });
            assert!(tab(cx).1);
            ui.wait_engine(cx, 1100);
            assert!(tab(cx).2 > 0);
        }

        #[gpui_kit::test]
        fn a_pasted_number_filters_the_open_tab(cx: &mut TestAppContext) {
            let (ui, view) = open_search(cx);
            let q = view
                .read_with(cx, |v, _| v.query.clone())
                .expect("the query box");
            ui.focus(cx, &q);
            ui.typing(cx, "ubuntu");
            ui.press(cx, "enter");
            // The engines answer after a while; the filter row shows once there are results.
            ui.act(cx, |_, cx| {
                view.update(cx, |v, cx| {
                    let t = &mut v.tabs[v.current];
                    t.filters_open = true;
                    t.results
                        .push(r("Ubuntu 24.04", Some(6 << 30), Some(120), None));
                    t.results
                        .push(r("Ubuntu 22.04", Some(4 << 30), Some(12), None));
                    cx.notify();
                })
            });
            let seeds = view.read_with(cx, |v, _| v.boxes[&FBox::SeedsMin].clone());
            ui.focus(cx, &seeds);
            cx.write_to_clipboard(ClipboardItem::new_string("50".into()));
            ui.press(cx, "ctrl-v");
            let min = view.read_with(cx, |v, _| v.tabs[v.current].filter.min_seeds);
            assert_eq!(min, Some(50));
            ui.typing(cx, "x");
            assert!(
                view.read_with(cx, |v, _| v.bad.contains(&FBox::SeedsMin)),
                "a box that isn't a number is marked"
            );
            ui.wait_engine(cx, 1100);
        }
    }

    #[test]
    fn a_running_search_says_whom_it_waits_for() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(crate::i18n::Lang::En);
        let w = |names: &[&str], asked| {
            waiting_text(&names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>(), asked)
        };
        assert_eq!(w(&[], 0), "Searching…");
        assert_eq!(w(&["A", "B"], 2), "Asking A, B");
        assert_eq!(w(&["A"], 3), "2 of 3 answered, waiting for A");
        assert_eq!(w(&["A", "B", "C"], 5), "2 of 5 answered, waiting for A and 2 more");
    }

    #[test]
    fn tabs_say_when_they_are_busy() {
        let mut t = Tab::new(1, "q".into(), "all".into());
        assert!(!t.busy());
        t.job = Some(3);
        assert!(t.busy());
        t.job = None;
        assert!(is_magnet(" MAGNET:?xt=1") && !is_magnet("https://x/t.torrent"));
    }
}
