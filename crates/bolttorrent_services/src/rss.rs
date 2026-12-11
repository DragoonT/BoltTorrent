//! RSS: feeds, their items and the auto-download rules, kept in `rss.json` in the data folder.
//! Feeds are fetched over the regular network; a rule match goes to Intake through the engine,
//! once: its id is remembered even after the item leaves the feed.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, bail};
use parking_lot::Mutex;
use regex::{Regex, RegexBuilder};
use bolttorrent_core::{AddRequest, Kind, Source};
use serde::{Deserialize, Serialize};
use tokio::sync::{Notify, watch};

use crate::{
    feed::{self, ParsedFeed},
    files::{self, now_unix},
    state::AppState,
};

pub const DEFAULT_REFRESH_MINS: u32 = 30;
const MAX_ITEMS_PER_FEED: usize = 300;
/// Ids of added items remembered after they left their feed.
const MAX_REMEMBERED: usize = 5000;
const FEED_TIMEOUT: Duration = Duration::from_secs(45);
/// A failed add is tried again after 1, 4, 16, 64 minutes, then left alone until restart.
const MAX_TRIES: u32 = 5;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Feed {
    id: String,
    url: String,
    /// The name the user gave; None = the feed's own title.
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    title: Option<String>,
    enabled: bool,
    /// The last time the feed was fetched, successfully or not.
    #[serde(default)]
    last_unix: Option<u64>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Item {
    id: String,
    feed_id: String,
    title: String,
    link: String,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    pub_unix: Option<u64>,
    /// When BoltTorrent first saw it; orders items without a date.
    seen_unix: u64,
}

impl Item {
    fn when(&self) -> u64 {
        self.pub_unix.unwrap_or(self.seen_unix)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// Feed ids; empty = every feed.
    pub feeds: Vec<String>,
    /// Plain words (all of them required, any case) or `/regex/`.
    pub must_contain: String,
    /// Plain words (any one of them excludes) or `/regex/`.
    pub must_not_contain: String,
    /// Kept for the window; the engine has no categories.
    pub category: Option<String>,
    /// None = the default download folder.
    pub folder: Option<String>,
    pub paused: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Data {
    feeds: Vec<Feed>,
    items: Vec<Item>,
    rules: Vec<Rule>,
    /// Item ids already added, oldest first.
    downloaded: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct RssFeed {
    pub id: String,
    pub url: String,
    pub name: String,
    pub enabled: bool,
    pub last_unix: Option<u64>,
    pub error: Option<String>,
    pub items: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct RssItem {
    pub id: String,
    pub feed_id: String,
    pub title: String,
    pub link: String,
    pub size: Option<u64>,
    pub pub_unix: Option<u64>,
    pub downloaded: bool,
}

/// What a rule match turns into.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub item_id: String,
    pub title: String,
    pub link: String,
    pub rule: String,
    pub folder: Option<String>,
    pub category: Option<String>,
    pub paused: bool,
}

enum Filter {
    Any,
    Words(Vec<String>),
    Regex(Regex),
}

impl Filter {
    fn new(text: &str, what: &str) -> anyhow::Result<Self> {
        let t = text.trim();
        if t.is_empty() {
            return Ok(Self::Any);
        }
        if t.len() >= 2 && t.starts_with('/') && t.ends_with('/') {
            let re = RegexBuilder::new(&t[1..t.len() - 1])
                .case_insensitive(true)
                .size_limit(1 << 20)
                .build()
                .with_context(|| format!("\"{what}\" is not a valid regular expression"))?;
            return Ok(Self::Regex(re));
        }
        Ok(Self::Words(
            t.split_whitespace().map(str::to_lowercase).collect(),
        ))
    }
}

/// Checks whether a rule's `must_contain` / `must_not_contain` pattern compiles (plain words or `/regex/`).
pub fn validate_pattern(text: &str, what: &str) -> anyhow::Result<()> {
    Filter::new(text, what).map(|_| ())
}

struct Matcher {
    feeds: Vec<String>,
    contain: Filter,
    not_contain: Filter,
}

impl Matcher {
    fn new(rule: &Rule) -> anyhow::Result<Self> {
        Ok(Self {
            feeds: rule.feeds.clone(),
            contain: Filter::new(&rule.must_contain, "Must contain")?,
            not_contain: Filter::new(&rule.must_not_contain, "Must not contain")?,
        })
    }

    fn matches(&self, feed_id: &str, title: &str) -> bool {
        if !self.feeds.is_empty() && !self.feeds.iter().any(|f| f == feed_id) {
            return false;
        }
        let lower = title.to_lowercase();
        let wanted = match &self.contain {
            Filter::Any => true,
            Filter::Words(w) => w.iter().all(|w| lower.contains(w.as_str())),
            Filter::Regex(r) => r.is_match(title),
        };
        let excluded = match &self.not_contain {
            Filter::Any => false,
            Filter::Words(w) => w.iter().any(|w| lower.contains(w.as_str())),
            Filter::Regex(r) => r.is_match(title),
        };
        wanted && !excluded
    }
}

fn host(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    authority
        .rsplit_once('@')
        .map_or(authority, |(_, h)| h)
        .to_owned()
}

fn item_id(feed_id: &str, key: &str) -> String {
    format!("{:016x}", files::fnv(&[feed_id, key]))
}

/// The link of an item as the engine takes it.
pub fn source_of(link: &str) -> Option<Source> {
    let l = link.trim();
    let lower = l.to_ascii_lowercase();
    if lower.starts_with("magnet:") {
        Some(Source::Magnet(l.to_owned()))
    } else if lower.starts_with("http://") || lower.starts_with("https://") {
        Some(Source::Url(l.to_owned()))
    } else {
        None
    }
}

pub struct Rss {
    file: PathBuf,
    data: Mutex<Data>,
    /// Failed adds this session: item id → (tries, last try).
    failures: Mutex<HashMap<String, (u32, u64)>>,
    /// One rules pass at a time, so two refreshes never add the same item twice.
    apply: tokio::sync::Mutex<()>,
    /// Bumped on every change of feeds or items; the window hears `rss-changed`.
    pub changed: watch::Sender<u64>,
    /// Wakes the background loop (a feed was added, the interval changed).
    pub wake: Notify,
}

impl Rss {
    pub fn load(data_dir: &Path) -> Self {
        let file = data_dir.join("rss.json");
        let data: Data = files::load(&file);
        Self {
            file,
            data: Mutex::new(data),
            failures: Mutex::new(HashMap::new()),
            apply: tokio::sync::Mutex::new(()),
            changed: watch::channel(0).0,
            wake: Notify::new(),
        }
    }

    fn save(&self, data: &Data) {
        if let Err(e) = files::save(&self.file, data) {
            tracing::warn!("RSS: could not save {}: {e:#}", self.file.display());
        }
    }

    fn bump(&self) {
        self.changed.send_modify(|v| *v = v.wrapping_add(1));
    }

    pub fn feeds(&self) -> Vec<RssFeed> {
        let d = self.data.lock();
        d.feeds
            .iter()
            .map(|f| RssFeed {
                id: f.id.clone(),
                url: f.url.clone(),
                name: display_name(f),
                enabled: f.enabled,
                last_unix: f.last_unix,
                error: f.error.clone(),
                items: d.items.iter().filter(|i| i.feed_id == f.id).count(),
            })
            .collect()
    }

    pub fn add_feed(&self, url: &str, name: Option<String>) -> anyhow::Result<String> {
        let url = url.trim();
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) || url.len() < 10 {
            bail!("Use an http:// or https:// address of the feed");
        }
        let mut d = self.data.lock();
        if d.feeds.iter().any(|f| f.url == url) {
            bail!("This feed is already in the list");
        }
        let id = files::new_id(url);
        d.feeds.push(Feed {
            id: id.clone(),
            url: url.to_owned(),
            name: name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()),
            title: None,
            enabled: true,
            last_unix: None,
            error: None,
        });
        self.save(&d);
        drop(d);
        self.bump();
        self.wake.notify_one();
        Ok(id)
    }

    pub fn remove_feed(&self, id: &str) -> anyhow::Result<()> {
        let mut d = self.data.lock();
        let before = d.feeds.len();
        d.feeds.retain(|f| f.id != id);
        if d.feeds.len() == before {
            bail!("No such feed");
        }
        d.items.retain(|i| i.feed_id != id);
        for r in &mut d.rules {
            r.feeds.retain(|f| f != id);
        }
        self.save(&d);
        drop(d);
        self.bump();
        Ok(())
    }

    pub fn set_feed(&self, id: &str, name: Option<String>, enabled: bool) -> anyhow::Result<()> {
        let mut d = self.data.lock();
        let Some(f) = d.feeds.iter_mut().find(|f| f.id == id) else {
            bail!("No such feed");
        };
        f.name = name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
        let woke = enabled && !f.enabled;
        f.enabled = enabled;
        self.save(&d);
        drop(d);
        self.bump();
        if woke {
            self.wake.notify_one();
        }
        Ok(())
    }

    /// Items of one feed or of all, newest first.
    pub fn items(&self, feed_id: Option<&str>) -> Vec<RssItem> {
        let d = self.data.lock();
        let done: HashSet<&str> = d.downloaded.iter().map(String::as_str).collect();
        let mut list: Vec<&Item> = d
            .items
            .iter()
            .filter(|i| feed_id.is_none_or(|f| i.feed_id == f))
            .collect();
        list.sort_by_key(|i| std::cmp::Reverse(i.when()));
        list.into_iter()
            .map(|i| RssItem {
                id: i.id.clone(),
                feed_id: i.feed_id.clone(),
                title: i.title.clone(),
                link: i.link.clone(),
                size: i.size,
                pub_unix: i.pub_unix,
                downloaded: done.contains(i.id.as_str()),
            })
            .collect()
    }

    pub fn rules(&self) -> Vec<Rule> {
        self.data.lock().rules.clone()
    }

    /// Checks every rule (a bad regex is refused), gives new ones an id and keeps them.
    pub fn set_rules(&self, rules: Vec<Rule>) -> anyhow::Result<Vec<Rule>> {
        let mut clean = Vec::with_capacity(rules.len());
        for (n, mut r) in rules.into_iter().enumerate() {
            r.name = r.name.trim().to_owned();
            if r.name.is_empty() {
                r.name = format!("Rule {}", n + 1);
            }
            Matcher::new(&r).with_context(|| format!("Rule \"{}\"", r.name))?;
            if r.id.trim().is_empty() {
                r.id = files::new_id(&r.name);
            }
            r.category = r
                .category
                .map(|c| c.trim().to_owned())
                .filter(|c| !c.is_empty());
            r.folder = r
                .folder
                .map(|c| c.trim().to_owned())
                .filter(|c| !c.is_empty());
            clean.push(r);
        }
        let mut d = self.data.lock();
        d.rules = clean.clone();
        self.save(&d);
        Ok(clean)
    }

    /// The items a rule matches now, newest first, whether added already or not.
    pub fn test_rule(&self, rule: &Rule) -> anyhow::Result<Vec<String>> {
        let m = Matcher::new(rule)?;
        let d = self.data.lock();
        let mut hits: Vec<&Item> = d
            .items
            .iter()
            .filter(|i| m.matches(&i.feed_id, &i.title))
            .collect();
        hits.sort_by_key(|i| std::cmp::Reverse(i.when()));
        Ok(hits.into_iter().map(|i| i.id.clone()).collect())
    }

    fn enabled_ids(&self) -> Vec<String> {
        let d = self.data.lock();
        d.feeds
            .iter()
            .filter(|f| f.enabled)
            .map(|f| f.id.clone())
            .collect()
    }

    /// Enabled feeds whose turn has come.
    pub fn due(&self, mins: u32, now: u64) -> Vec<String> {
        let every = u64::from(mins.max(1)) * 60;
        let d = self.data.lock();
        d.feeds
            .iter()
            .filter(|f| f.enabled && f.last_unix.is_none_or(|t| now >= t + every))
            .map(|f| f.id.clone())
            .collect()
    }

    /// Takes in a fetched feed; returns how many items are new.
    pub fn merge(&self, id: &str, parsed: ParsedFeed, now: u64) -> usize {
        let mut d = self.data.lock();
        let Some(feed) = d.feeds.iter_mut().find(|f| f.id == id) else {
            return 0;
        };
        feed.last_unix = Some(now);
        feed.error = None;
        if parsed.title.is_some() {
            feed.title = parsed.title;
        }
        let mut known: HashMap<String, usize> = d
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| i.feed_id == id)
            .map(|(n, i)| (i.id.clone(), n))
            .collect();
        let mut fresh = 0;
        for p in parsed.items {
            let key = if p.guid.is_empty() { &p.link } else { &p.guid };
            let iid = item_id(id, key);
            if let Some(&n) = known.get(&iid) {
                let i = &mut d.items[n];
                i.title = p.title;
                i.link = p.link;
                i.size = p.size.or(i.size);
                i.pub_unix = p.pub_unix.or(i.pub_unix);
                continue;
            }
            known.insert(iid.clone(), d.items.len());
            d.items.push(Item {
                id: iid,
                feed_id: id.to_owned(),
                title: p.title,
                link: p.link,
                size: p.size,
                pub_unix: p.pub_unix,
                seen_unix: now,
            });
            fresh += 1;
        }
        // keep the newest items of this feed
        let mut mine: Vec<(u64, String)> = d
            .items
            .iter()
            .filter(|i| i.feed_id == id)
            .map(|i| (i.when(), i.id.clone()))
            .collect();
        if mine.len() > MAX_ITEMS_PER_FEED {
            mine.sort_by_key(|(w, _)| std::cmp::Reverse(*w));
            let old: HashSet<String> = mine
                .split_off(MAX_ITEMS_PER_FEED)
                .into_iter()
                .map(|(_, i)| i)
                .collect();
            d.items.retain(|i| !old.contains(&i.id));
        }
        self.save(&d);
        drop(d);
        self.bump();
        fresh
    }

    fn set_error(&self, id: &str, error: String, now: u64) {
        let mut d = self.data.lock();
        if let Some(f) = d.feeds.iter_mut().find(|f| f.id == id) {
            f.last_unix = Some(now);
            f.error = Some(error);
            self.save(&d);
        }
        drop(d);
        self.bump();
    }

    /// Fetches one feed and takes in its items; the error is also kept on the feed.
    pub async fn refresh_feed(&self, http: &reqwest::Client, id: &str) -> anyhow::Result<usize> {
        let (url, name) = {
            let d = self.data.lock();
            let f = d
                .feeds
                .iter()
                .find(|f| f.id == id)
                .context("No such feed")?;
            (f.url.clone(), display_name(f))
        };
        match feed::fetch(http, &url, &[], FEED_TIMEOUT).await {
            Ok(parsed) => {
                let fresh = self.merge(id, parsed, now_unix());
                if fresh > 0 {
                    tracing::info!("RSS: {name}: {fresh} new");
                } else {
                    tracing::debug!("RSS: {name}: nothing new");
                }
                Ok(fresh)
            }
            Err(e) => {
                let text = format!("{e:#}");
                tracing::warn!("RSS: {name}: {text}");
                self.set_error(id, text.clone(), now_unix());
                bail!(text)
            }
        }
    }

    /// The items the enabled rules want and that were not added yet, oldest first, each once.
    pub fn plan(&self, now: u64) -> Vec<Planned> {
        let d = self.data.lock();
        let matchers: Vec<(&Rule, Matcher)> = d
            .rules
            .iter()
            .filter(|r| r.enabled)
            .filter_map(|r| Matcher::new(r).ok().map(|m| (r, m)))
            .collect();
        if matchers.is_empty() {
            return Vec::new();
        }
        let on: HashSet<&str> = d
            .feeds
            .iter()
            .filter(|f| f.enabled)
            .map(|f| f.id.as_str())
            .collect();
        let done: HashSet<&str> = d.downloaded.iter().map(String::as_str).collect();
        let failures = self.failures.lock();
        let mut items: Vec<&Item> = d
            .items
            .iter()
            .filter(|i| on.contains(i.feed_id.as_str()) && !done.contains(i.id.as_str()))
            .filter(|i| {
                failures.get(&i.id).is_none_or(|&(tries, last)| {
                    tries < MAX_TRIES && now >= last + 60 * 4u64.pow(tries - 1)
                })
            })
            .collect();
        items.sort_by_key(|i| i.when());
        items
            .into_iter()
            .filter_map(|i| {
                let (rule, _) = matchers
                    .iter()
                    .find(|(_, m)| m.matches(&i.feed_id, &i.title))?;
                Some(Planned {
                    item_id: i.id.clone(),
                    title: i.title.clone(),
                    link: i.link.clone(),
                    rule: rule.name.clone(),
                    folder: rule.folder.clone(),
                    category: rule.category.clone(),
                    paused: rule.paused,
                })
            })
            .collect()
    }

    pub fn mark_downloaded(&self, item_id: &str) {
        self.failures.lock().remove(item_id);
        let mut d = self.data.lock();
        if !d.downloaded.iter().any(|i| i == item_id) {
            d.downloaded.push(item_id.to_owned());
            let extra = d.downloaded.len().saturating_sub(MAX_REMEMBERED);
            d.downloaded.drain(..extra);
            self.save(&d);
        }
        drop(d);
        self.bump();
    }

    pub fn mark_failed(&self, item_id: &str, now: u64) {
        let mut f = self.failures.lock();
        let e = f.entry(item_id.to_owned()).or_insert((0, now));
        *e = (e.0 + 1, now);
    }

    fn give_up(&self, item_id: &str) {
        self.failures
            .lock()
            .insert(item_id.to_owned(), (MAX_TRIES, now_unix()));
    }
}

fn display_name(f: &Feed) -> String {
    f.name
        .clone()
        .or_else(|| f.title.clone())
        .unwrap_or_else(|| host(&f.url))
}

/// Adds what the rules want to Intake. Waits while Intake is not up: the engine needs it.
pub async fn apply_rules(state: &Arc<AppState>) {
    let rss = &state.rss;
    let _turn = rss.apply.lock().await;
    let snap = state.engine.snapshot();
    if !snap.intake_link.is_up() {
        return;
    }
    let planned = rss.plan(now_unix());
    if planned.is_empty() {
        return;
    }
    let default_dir = state.settings.lock().download_dir.clone();
    let ratio = snap.settings.default_ratio_limit;
    for p in planned {
        let Some(source) = source_of(&p.link) else {
            tracing::warn!("RSS: \"{}\" has no magnet or http link; skipped", p.title);
            rss.give_up(&p.item_id);
            continue;
        };
        // the rule's folder, else its category's folder, else the download folder
        let category_dir = p.category.as_ref().and_then(|c| {
            snap.settings
                .categories
                .iter()
                .find(|x| &x.name == c)
                .and_then(|x| x.folder.as_ref().map(|f| f.to_string_lossy().into_owned()))
        });
        let folder = p
            .folder
            .clone()
            .or(category_dir)
            .unwrap_or_else(|| default_dir.clone());
        let res = state
            .engine
            .add_request(AddRequest {
                source,
                kind: Kind::Intake,
                folder: PathBuf::from(folder),
                only_files: None,
                start_paused: p.paused,
                ratio_limit: ratio,
                opts: Default::default(),
            })
            .await;
        match res {
            Ok(hash) => {
                tracing::info!("RSS: rule \"{}\" added \"{}\"", p.rule, p.title);
                rss.mark_downloaded(&p.item_id);
                if let Some(category) = p.category.clone()
                    && let Err(e) = state
                        .engine
                        .set_torrent_meta(&hash, None, Some(category), Vec::new())
                        .await
                {
                    tracing::warn!("RSS: could not set the category of \"{}\": {e:#}", p.title);
                }
            }
            Err(e) if format!("{e:#}").contains("already in the list") => {
                tracing::info!("RSS: \"{}\" is already in the list", p.title);
                rss.mark_downloaded(&p.item_id);
            }
            Err(e) => {
                tracing::warn!(
                    "RSS: rule \"{}\" could not add \"{}\": {e:#}",
                    p.rule,
                    p.title
                );
                rss.mark_failed(&p.item_id, now_unix());
            }
        }
    }
}

async fn refresh_all(state: &Arc<AppState>, ids: Vec<String>) -> Vec<anyhow::Result<usize>> {
    refresh_each(&state.rss, ids, |id| {
        let st = state.clone();
        async move { st.rss.refresh_feed(&st.http, &id).await }
    })
    .await
}

/// Runs `refresh` for every feed at once, results in the order of `ids`. A refresh that panics
/// still leaves an error and the time on its feed, so the feed waits its turn instead of being
/// fetched (and panicking) again on every pass.
async fn refresh_each<F, Fut>(rss: &Rss, ids: Vec<String>, refresh: F) -> Vec<anyhow::Result<usize>>
where
    F: Fn(String) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<usize>> + Send + 'static,
{
    let mut set = tokio::task::JoinSet::new();
    let mut tasks = HashMap::new();
    for (n, id) in ids.into_iter().enumerate() {
        let task = refresh(id.clone());
        let handle = set.spawn(async move { (n, task.await) });
        tasks.insert(handle.id(), (n, id));
    }
    let mut out: Vec<(usize, anyhow::Result<usize>)> = Vec::new();
    while let Some(r) = set.join_next_with_id().await {
        match r {
            Ok((_, r)) => out.push(r),
            Err(e) => {
                let Some((n, id)) = tasks.get(&e.id()) else {
                    continue;
                };
                let text = if e.is_panic() {
                    "Internal error while reading the feed"
                } else {
                    "The refresh was cancelled"
                };
                tracing::error!("RSS: feed {id}: {text} ({e})");
                rss.set_error(id, text.to_owned(), now_unix());
                out.push((*n, Err(anyhow::anyhow!(text))));
            }
        }
    }
    out.sort_by_key(|(n, _)| *n);
    out.into_iter().map(|(_, r)| r).collect()
}

/// Fetches the feeds whose turn has come, then applies the rules; forever.
pub async fn run(state: Arc<AppState>) {
    // the engine and the window start first
    tokio::time::sleep(Duration::from_secs(5)).await;
    loop {
        let mins = state.settings.lock().rss_refresh_mins;
        let due = state.rss.due(mins, now_unix());
        if !due.is_empty() {
            refresh_all(&state, due).await;
        }
        apply_rules(&state).await;
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(30)) => {}
            _ = state.rss.wake.notified() => {}
        }
    }
}

impl crate::Services {
    pub fn rss_feeds(&self) -> Vec<RssFeed> {
        self.state.rss.feeds()
    }

    pub fn rss_add_feed(&self, url: &str, name: Option<String>) -> anyhow::Result<String> {
        self.state.rss.add_feed(url, name)
    }

    pub fn rss_remove_feed(&self, id: &str) -> anyhow::Result<()> {
        self.state.rss.remove_feed(id)
    }

    pub fn rss_set_feed(
        &self,
        id: &str,
        name: Option<String>,
        enabled: bool,
    ) -> anyhow::Result<()> {
        self.state.rss.set_feed(id, name, enabled)
    }

    /// Fetches one feed now (its error comes back) or every enabled feed, then applies the rules.
    pub async fn rss_refresh(&self, id: Option<String>) -> anyhow::Result<()> {
        let st = &self.state;
        let one = id.is_some();
        let ids = id.map_or_else(|| st.rss.enabled_ids(), |id| vec![id]);
        let results = refresh_all(st, ids).await;
        let st2 = st.clone();
        st.rt.spawn(async move { apply_rules(&st2).await });
        match results.into_iter().next() {
            Some(Err(e)) if one => Err(e),
            _ => Ok(()),
        }
    }

    pub fn rss_items(&self, feed_id: Option<&str>) -> Vec<RssItem> {
        self.state.rss.items(feed_id)
    }

    pub fn rss_rules(&self) -> Vec<Rule> {
        self.state.rss.rules()
    }

    /// Keeps the rules and applies them to the items there are now.
    pub fn rss_set_rules(&self, rules: Vec<Rule>) -> anyhow::Result<Vec<Rule>> {
        let st = &self.state;
        let saved = st.rss.set_rules(rules)?;
        let st2 = st.clone();
        st.rt.spawn(async move { apply_rules(&st2).await });
        Ok(saved)
    }

    pub fn rss_test_rule(&self, rule: &Rule) -> anyhow::Result<Vec<String>> {
        self.state.rss.test_rule(rule)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::ParsedItem;

    fn item(title: &str, link: &str, guid: &str, date: Option<u64>) -> ParsedItem {
        ParsedItem {
            title: title.to_owned(),
            guid: guid.to_owned(),
            link: link.to_owned(),
            pub_unix: date,
            ..Default::default()
        }
    }

    fn rule(contain: &str, not: &str) -> Rule {
        Rule {
            name: "r".to_owned(),
            enabled: true,
            must_contain: contain.to_owned(),
            must_not_contain: not.to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn filters() {
        let m = Matcher::new(&rule("show s01", "720p cam")).unwrap();
        assert!(m.matches("f", "The.Show.S01E02.1080p"));
        assert!(!m.matches("f", "The.Show.S01E02.720p"));
        assert!(!m.matches("f", "The.Show.S02E01.1080p"));
        let m = Matcher::new(&rule(r"/show\.s01e0[1-3]/", "/x265/")).unwrap();
        assert!(m.matches("f", "The.SHOW.S01E03.x264"));
        assert!(!m.matches("f", "The.Show.S01E03.x265"));
        assert!(!m.matches("f", "The.Show.S01E04.x264"));
        let mut scoped = rule("", "");
        scoped.feeds = vec!["a".to_owned()];
        let m = Matcher::new(&scoped).unwrap();
        assert!(m.matches("a", "anything") && !m.matches("b", "anything"));
        assert!(Matcher::new(&rule("/(/", "")).is_err());
        let m = Matcher::new(&rule("фильм", "")).unwrap();
        assert!(m.matches("f", "Новый ФИЛЬМ 2026"));
    }

    #[test]
    fn feeds_items_rules_and_memory() {
        let dir = tempfile::tempdir().unwrap();
        let rss = Rss::load(dir.path());
        let a = rss.add_feed("https://example.org/rss", None).unwrap();
        assert!(rss.add_feed("https://example.org/rss", None).is_err());
        assert!(rss.add_feed("ftp://x", None).is_err());
        assert_eq!(rss.due(30, 1000), vec![a.clone()]);

        let fresh = rss.merge(
            &a,
            ParsedFeed {
                title: Some("Example".to_owned()),
                items: vec![
                    item("Show S01E01", "magnet:?xt=urn:btih:01", "g1", Some(100)),
                    item("Show S01E02", "https://e/2.torrent", "g2", Some(200)),
                    item("Other", "magnet:?xt=urn:btih:03", "", None),
                ],
            },
            1000,
        );
        assert_eq!(fresh, 3);
        assert!(rss.due(30, 1000).is_empty());
        assert_eq!(rss.due(30, 1000 + 1800), vec![a.clone()]);
        let feeds = rss.feeds();
        assert_eq!((feeds[0].name.as_str(), feeds[0].items), ("Example", 3));
        // newest first; an item without a date counts from when it was seen
        let items = rss.items(Some(&a));
        assert_eq!(items[0].title, "Other");
        assert_eq!(items[1].title, "Show S01E02");

        // the window's own ids are kept; a rule left out of the list is gone
        let mut theirs = rule("nothing matches this", "");
        theirs.id = "r-1765112345678".to_owned();
        let saved = rss.set_rules(vec![theirs, rule("x", "")]).unwrap();
        assert_eq!(saved[0].id, "r-1765112345678");
        assert!(!saved[1].id.is_empty());
        let saved = rss.set_rules(vec![rule("show", "")]).unwrap();
        assert!(!saved[0].id.is_empty());
        assert_eq!(rss.rules().len(), 1);
        assert!(rss.set_rules(vec![rule("/[/", "")]).is_err());
        assert_eq!(rss.test_rule(&rule("show", "")).unwrap().len(), 2);

        // oldest first, each item once
        let plan = rss.plan(1000);
        assert_eq!(
            plan.iter().map(|p| p.title.as_str()).collect::<Vec<_>>(),
            ["Show S01E01", "Show S01E02"]
        );
        rss.mark_downloaded(&plan[0].item_id);
        rss.mark_failed(&plan[1].item_id, 1000);
        assert!(rss.plan(1010).is_empty(), "a failed add waits");
        assert_eq!(rss.plan(1000 + 61).len(), 1, "and is tried again");

        // the same items again are not new; the memory survives a restart
        let again = rss.merge(
            &a,
            ParsedFeed {
                title: None,
                items: vec![item(
                    "Show S01E01",
                    "magnet:?xt=urn:btih:01",
                    "g1",
                    Some(100),
                )],
            },
            2000,
        );
        assert_eq!(again, 0);
        drop(rss);
        let rss = Rss::load(dir.path());
        let items = rss.items(None);
        assert!(
            items
                .iter()
                .any(|i| i.title == "Show S01E01" && i.downloaded)
        );
        assert!(
            items
                .iter()
                .any(|i| i.title == "Show S01E02" && !i.downloaded)
        );

        rss.set_feed(&a, Some("Mine".to_owned()), false).unwrap();
        assert_eq!(rss.feeds()[0].name, "Mine");
        assert!(
            rss.plan(5000).is_empty(),
            "a switched-off feed is left alone"
        );
        rss.remove_feed(&a).unwrap();
        assert!(rss.items(None).is_empty());
    }

    #[test]
    fn only_the_newest_items_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let rss = Rss::load(dir.path());
        let a = rss.add_feed("https://example.org/big", None).unwrap();
        let items = (0..MAX_ITEMS_PER_FEED as u64 + 10)
            .map(|n| item(&format!("n{n}"), &format!("magnet:?xt={n}"), "", Some(n)))
            .collect();
        rss.merge(&a, ParsedFeed { title: None, items }, 1);
        let kept = rss.items(Some(&a));
        assert_eq!(kept.len(), MAX_ITEMS_PER_FEED);
        assert_eq!(kept.last().unwrap().title, "n10");
    }

    #[tokio::test]
    async fn refresh_reads_a_feed_over_http_and_keeps_its_error() {
        use crate::testserver::{Reply, serve};
        let srv = serve(|path| match path {
            "/feed" => Reply::ok(
                "<rss><channel><title>Local</title>\
                 <item><title>A</title><link>magnet:?xt=urn:btih:01</link></item>\
                 <item><title>B</title><enclosure url=\"http://127.0.0.1/b.torrent\" length=\"5\"/></item>\
                 </channel></rss>",
            ),
            "/login" => Reply::ok("<html><body>sign in</body></html>"),
            _ => Reply::status(404),
        })
        .await;
        let dir = tempfile::tempdir().unwrap();
        let rss = Rss::load(dir.path());
        let changed = rss.changed.subscribe();
        let ok = rss.add_feed(&format!("{srv}/feed"), None).unwrap();
        let gone = rss
            .add_feed(&format!("{srv}/gone"), Some("Gone".into()))
            .unwrap();
        let login = rss.add_feed(&format!("{srv}/login"), None).unwrap();
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        assert_eq!(rss.refresh_feed(&http, &ok).await.unwrap(), 2);
        assert_eq!(rss.refresh_feed(&http, &ok).await.unwrap(), 0);
        assert!(rss.refresh_feed(&http, &gone).await.is_err());
        assert!(rss.refresh_feed(&http, &login).await.is_err());
        assert!(changed.has_changed().unwrap());
        let feeds = rss.feeds();
        let by = |id: &str| feeds.iter().find(|f| f.id == id).unwrap().clone();
        assert_eq!(
            (by(&ok).name.as_str(), by(&ok).items, by(&ok).error),
            ("Local", 2, None)
        );
        assert!(by(&ok).last_unix.is_some());
        assert!(by(&gone).error.unwrap().contains("404"));
        assert_eq!(by(&gone).name, "Gone");
        assert!(by(&login).error.unwrap().contains("web page"));
        let items = rss.items(Some(&ok));
        assert!(
            items
                .iter()
                .any(|i| i.link == "http://127.0.0.1/b.torrent" && i.size == Some(5))
        );
    }

    #[tokio::test]
    async fn a_refresh_that_panics_still_marks_its_feed() {
        let dir = tempfile::tempdir().unwrap();
        let rss = Rss::load(dir.path());
        let bad = rss.add_feed("https://example.org/bad", None).unwrap();
        let good = rss.add_feed("https://example.org/good", None).unwrap();
        let bad2 = bad.clone();
        let results = refresh_each(&rss, vec![bad.clone(), good.clone()], move |id| {
            let panics = id == bad2;
            async move {
                if panics {
                    panic!("broken feed");
                }
                Ok(3)
            }
        })
        .await;
        assert!(results[0].is_err());
        assert_eq!(*results[1].as_ref().unwrap(), 3);
        let feeds = rss.feeds();
        let marked = feeds.iter().find(|f| f.id == bad).unwrap();
        assert!(marked.error.as_deref().unwrap().contains("Internal error"));
        assert!(marked.last_unix.is_some());
        assert!(
            !rss.due(30, now_unix()).contains(&bad),
            "it waits its turn instead of being fetched again at once"
        );
    }

    #[test]
    fn links_become_sources() {
        assert!(matches!(
            source_of(" magnet:?xt=1"),
            Some(Source::Magnet(_))
        ));
        assert!(matches!(
            source_of("HTTPS://e/x.torrent"),
            Some(Source::Url(_))
        ));
        assert!(source_of("C:\\x.torrent").is_none());
        assert_eq!(
            host("https://user:pw@tracker.org:8080/rss?passkey=1"),
            "tracker.org:8080"
        );
    }
}
