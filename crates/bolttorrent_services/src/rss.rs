//! RSS: feeds (in folders, in the user's order), their items and the auto-download rules, kept
//! in `rss.json` in the data folder. Feeds are fetched over the regular network; a rule match
//! goes to Intake through the engine, once: its id is remembered even after the item leaves the
//! feed. Rules judge articles as qBittorrent 5.3 does (`rss_match`): wildcards or regular
//! expressions, the episode filter, the smart episode filter and "ignore for N days".

use std::{
    collections::{HashMap, HashSet},
    future::Future,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::{Context, bail};
use parking_lot::Mutex;
use bolttorrent_core::{AddRequest, ContentLayout, EngineSettings, Kind, Snapshot, Source};
use serde::{Deserialize, Serialize};
use tokio::sync::{Notify, watch};

/// What the rules want, on its way to Intake.
mod adds;
mod carry;
/// The list of feeds and the reading of one.
mod feeds;
/// The torrent an article leads to.
mod links;
/// How many feeds of one site are read at a time, and how fast.
mod pace;
/// The auto-download rules.
mod rules;
use adds::*;
pub use carry::{RssCarried, RssCarry};
pub use feeds::*;
pub use links::*;
use pace::{Asked, Sites};
pub use pace::{DEFAULT_FETCH_DELAY, MAX_FETCH_DELAY};
pub use rules::*;

use crate::{
    feed::{self, ParsedFeed, ParsedItem},
    files::{self, now_unix},
    rss_match::{self, Expr, RuleNames, SmartFilter, Taken},
    search::Indexers,
    state::AppState,
};

pub const DEFAULT_REFRESH_MINS: u32 = 30;

/// Articles kept per feed unless the settings say otherwise (qBittorrent: 50; BoltTorrent kept
/// 300 before the setting existed, and still does by default).
pub const DEFAULT_MAX_ARTICLES: u32 = 300;

/// The most a feed may keep.
pub const MAX_MAX_ARTICLES: u32 = 10_000;

/// Ids of added items remembered after they left their feed.
const MAX_REMEMBERED: usize = 5000;

/// Torrents remembered by what they are (`torrent_key`), whatever feed named them.
const MAX_TAKEN: usize = 2 * MAX_REMEMBERED;
const FEED_TIMEOUT: Duration = Duration::from_secs(45);

/// A failed add is tried again after 1, 4, 16, 64 and 256 minutes, then this often while the
/// item is in its feed: a tracker that was down for a day must not cost the episode.
const RETRY_CAP_SECS: u64 = 6 * 3600;

/// In place of the number of tries: left alone until restart, as its link is no torrent.
const GIVEN_UP: u32 = u32::MAX;

/// A feed is read whole this often even when its server says that nothing has changed.
const FULL_READ_SECS: u64 = 24 * 3600;

/// After a failure that may pass by itself (no network yet, a server that starts again) the feed is
/// asked again this soon, never later than its interval. Then it waits as any that keeps failing.
const SOON_SECS: [u64; 4] = [60, 120, 300, 600];

/// A feed that keeps failing waits its interval, then twice that, four times… at most a day.
const MAX_BACKOFF_SECS: u64 = 24 * 3600;

/// Separates the levels of a folder path, as in qBittorrent ("TV\Shows").
pub const FOLDER_SEP: char = '\\';

/// RSS settings of qBittorrent's Options → RSS that are not the refresh interval (that one is
/// `AppSettings::rss_refresh_mins`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct RssOptions {
    /// Feeds are fetched by themselves (a refresh by hand works either way).
    pub fetching: bool,
    /// Articles kept per feed; 0 keeps none.
    pub max_articles: u32,
    /// The rules download by themselves.
    pub auto_download: bool,
    /// The expressions of the smart episode filter.
    pub smart_filters: Vec<String>,
    /// The smart filter takes a REPACK or PROPER of an episode it took already.
    pub download_repacks: bool,
    /// Seconds between two feeds of one site.
    pub fetch_delay: u32,
}

impl Default for RssOptions {
    fn default() -> Self {
        Self {
            fetching: true,
            max_articles: DEFAULT_MAX_ARTICLES,
            auto_download: true,
            smart_filters: rss_match::default_smart_filters(),
            download_repacks: true,
            fetch_delay: DEFAULT_FETCH_DELAY,
        }
    }
}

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
    /// The folder it is in ("" = the top; "TV\Shows" nests).
    #[serde(default)]
    folder: String,
    /// Fetches that failed in a row (the wait grows with them).
    #[serde(default)]
    fails: u32,
    /// Those of them that may pass by themselves (`feed::Failure`). Not in files of 2.9.1.
    #[serde(default)]
    passing: u32,
    /// The last one was of that kind.
    #[serde(default)]
    passes: bool,
    /// Its server wants to be left alone until then (`Retry-After`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    not_before: Option<u64>,
    /// The network is back: its turn comes at once.
    #[serde(skip)]
    at_once: bool,
}

fn yes() -> bool {
    true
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
    /// The article's own page.
    #[serde(default)]
    info_url: Option<String>,
    /// Torrent links written in the article's text.
    #[serde(default)]
    links: Vec<String>,
    /// `link` is only the article's page, not a torrent.
    #[serde(default)]
    page_link: bool,
    /// Items read before there was a read mark count as read.
    #[serde(default = "yes")]
    read: bool,
    /// The info hash the feed names beside the link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    info_hash: Option<String>,
    /// The info hash of the torrent it became, added by a rule or by hand. Not in files of 2.6.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    got: Option<String>,
}

impl Item {
    fn new(feed_id: &str, p: ParsedItem, now: u64, read: bool) -> Self {
        let key = if p.guid.is_empty() { &p.link } else { &p.guid };
        Self {
            id: item_id(feed_id, key),
            feed_id: feed_id.to_owned(),
            title: p.title,
            link: p.link,
            size: p.size,
            pub_unix: p.pub_unix,
            seen_unix: now,
            info_url: p.info_url,
            links: p.content_links,
            page_link: p.page_link,
            read,
            info_hash: p.info_hash,
            got: None,
        }
    }

    fn when(&self) -> u64 {
        self.pub_unix.unwrap_or(self.seen_unix)
    }

    fn shown(&self, downloaded: bool) -> RssItem {
        RssItem {
            id: self.id.clone(),
            feed_id: self.feed_id.clone(),
            title: self.title.clone(),
            link: self.link.clone(),
            size: self.size,
            pub_unix: self.pub_unix,
            downloaded,
            info_url: self.info_url.clone(),
            content_links: self.links.clone(),
            page_link: self.page_link,
            read: self.read,
            info_hash: self.got.clone().or_else(|| self.info_hash.clone()),
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Data {
    feeds: Vec<Feed>,
    items: Vec<Item>,
    rules: Vec<Rule>,
    /// Item ids already added, oldest first.
    downloaded: Vec<String>,
    /// The torrents behind them (`torrent_key`), oldest first: an item's id changes with its
    /// feed's id and its guid, the torrent does not. Not in files of 2.1.0.
    taken: Vec<String>,
    /// Every folder, in the user's order (also the empty ones).
    folders: Vec<String>,
    options: RssOptions,
    /// `SMART_SYNTAX` once the default expressions were brought up to date: what the user takes out
    /// later stays out. Not in files of 2.9.1.
    smart_syntax: u32,
}

/// The default expressions of the smart filter have been changed this often.
const SMART_SYNTAX: u32 = 1;

/// Brings the default expressions of an older list up to date, once.
fn renew_filters(options: &mut RssOptions, syntax: &mut u32) -> bool {
    let old = std::mem::replace(syntax, SMART_SYNTAX) < SMART_SYNTAX;
    old && rss_match::add_new_defaults(&mut options.smart_filters)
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
    pub folder: String,
    pub unread: usize,
    /// Fetches that failed in a row.
    pub fails: u32,
    /// It failed for a reason that may pass, and is tried again in a few minutes.
    pub soon: bool,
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
    pub info_url: Option<String>,
    pub content_links: Vec<String>,
    pub page_link: bool,
    pub read: bool,
    /// The info hash of the torrent it became, once added; before that the one the feed names
    /// beside the link (a magnet names its own).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info_hash: Option<String>,
}

fn host(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    authority
        .rsplit_once('@')
        .map_or(authority, |(_, h)| h)
        .to_owned()
}

struct Looked {
    url: String,
    feed: ParsedFeed,
    at: u64,
}

pub struct Rss {
    file: PathBuf,
    data: Mutex<Data>,
    /// Failed adds this session: item id → (tries or `GIVEN_UP`, last try).
    failures: Mutex<HashMap<String, (u32, u64)>>,
    /// Feeds removed this session: id → address. A window may still name them by the id.
    removed: Mutex<HashMap<String, String>>,
    /// What each feed's server said its answer was, and when it was last read whole. Kept in
    /// memory only: the first fetch after a start reads every feed whole.
    versions: Mutex<HashMap<String, (feed::Version, u64)>>,
    /// What a feed that is not in the list yet had when it was looked at (`look`). Added, it begins
    /// with exactly that.
    looked: Mutex<Option<Looked>>,
    /// The names the rules have in quotation marks, ready to use; the window reads its rules with them too.
    pub(crate) names: Arc<RuleNames>,
    /// The sites that are asked now.
    sites: Sites,
    /// Feeds whose turn has come and that are being read or wait for their site: they are not due again.
    under_way: Mutex<HashSet<String>>,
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
        let mut data: Data = files::load(&file);
        let mut migrated = {
            let d = &mut data;
            renew_filters(&mut d.options, &mut d.smart_syntax)
        };
        for r in &mut data.rules {
            migrated |= migrate_rule(r);
        }
        if data.taken.is_empty() && !data.downloaded.is_empty() {
            // a file of 2.1.0: the torrents of what it remembers, as far as they are still here
            let done: HashSet<&str> = data.downloaded.iter().map(String::as_str).collect();
            data.taken = data
                .items
                .iter()
                .filter(|i| done.contains(i.id.as_str()))
                .filter_map(|i| torrent_key(&i.title, &i.link))
                .collect();
        }
        let this = Self {
            file,
            data: Mutex::new(data),
            failures: Mutex::new(HashMap::new()),
            removed: Mutex::new(HashMap::new()),
            versions: Mutex::new(HashMap::new()),
            looked: Mutex::new(None),
            names: Arc::default(),
            sites: Sites::default(),
            under_way: Mutex::default(),
            apply: tokio::sync::Mutex::new(()),
            changed: watch::channel(0).0,
            wake: Notify::new(),
        };
        if migrated {
            this.save(&this.data.lock());
        }
        this
    }

    fn save(&self, data: &Data) {
        if let Err(e) = files::save(&self.file, data) {
            tracing::warn!("RSS: could not save {}: {e:#}", self.file.display());
        }
    }

    fn bump(&self) {
        self.changed.send_modify(|v| *v = v.wrapping_add(1));
    }

    pub fn options(&self) -> RssOptions {
        self.data.lock().options.clone()
    }

    pub fn set_options(&self, mut next: RssOptions) -> anyhow::Result<()> {
        next.max_articles = next.max_articles.min(MAX_MAX_ARTICLES);
        next.fetch_delay = next.fetch_delay.min(MAX_FETCH_DELAY);
        next.smart_filters = next
            .smart_filters
            .iter()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        rss_match::validate_smart_filters(&next.smart_filters)?;
        let mut d = self.data.lock();
        let woke = (next.fetching && !d.options.fetching)
            || (next.auto_download && !d.options.auto_download);
        let before = std::mem::replace(&mut d.options, next);
        if let Err(e) = files::save(&self.file, &*d) {
            d.options = before;
            return Err(e);
        }
        if d.options.max_articles != before.max_articles {
            // "nothing has changed" would never bring the articles that now have room
            self.versions.lock().clear();
        }
        drop(d);
        self.bump();
        if woke {
            self.wake.notify_one();
        }
        Ok(())
    }
}

/// Fetches the feeds whose turn has come, then applies the rules; forever.
pub async fn run(state: Arc<AppState>) {
    // the engine and the window start first
    tokio::time::sleep(Duration::from_secs(5)).await;
    let mut adding: Option<tokio::task::JoinHandle<()>> = None;
    let mut links = Links::new(state.engine.subscribe());
    loop {
        let mins = state.settings.lock().rss_refresh_mins;
        if state.rss.options().fetching {
            let due = state.rss.due(mins, now_unix());
            if !due.is_empty() {
                // In a task of its own: many feeds of one site take minutes, and one added meanwhile, or a
                // feed of another site, does not wait for them.
                let (round, st) = (refresh_all(&state, due, false, Asked::Round), state.clone());
                state.tasks.spawn(async move {
                    round.await;
                    st.rss.wake.notify_one();
                });
            }
        }
        // In a task of its own: magnets that nobody has may keep it busy for a long time, and
        // the feeds are read meanwhile.
        if adding.as_ref().is_none_or(|t| t.is_finished()) {
            let st = state.clone();
            adding = Some(state.tasks.spawn_careful(async move { apply_rules(&st).await }));
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(30)) => {}
            _ = state.rss.wake.notified() => {}
            () = links.came_up() => state.rss.network_is_back(),
        }
    }
}

/// Watches the two sessions for one that comes up: the network or the VPN it needs is there.
struct Links {
    snapshots: watch::Receiver<Arc<Snapshot>>,
    /// Air and Intake, as last seen.
    up: [bool; 2],
}

impl Links {
    fn new(snapshots: watch::Receiver<Arc<Snapshot>>) -> Self {
        Self { snapshots, up: [false; 2] }
    }

    /// Comes back when a session that was down is up. One that is up already at the first call counts.
    async fn came_up(&mut self) {
        loop {
            let now = {
                let s = self.snapshots.borrow_and_update();
                [s.link.is_up(), s.intake_link.is_up()]
            };
            let was = std::mem::replace(&mut self.up, now);
            if now.iter().zip(was).any(|(now, was)| *now && !was) {
                return;
            }
            if self.snapshots.changed().await.is_err() {
                return std::future::pending().await;
            }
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

    /// What a feed that is not in the list has now. Added after this, it begins with the same items.
    pub async fn rss_look(&self, url: &str) -> anyhow::Result<Vec<RssItem>> {
        self.state.rss.look(&self.state.feeds_http(), &self.state.indexers, url).await
    }

    pub fn rss_remove_feed(&self, id: &str) -> anyhow::Result<()> {
        self.state.rss.remove_feed(id)
    }

    pub fn rss_set_feed_url(&self, id: &str, url: &str) -> anyhow::Result<()> {
        self.state.rss.set_feed_url(id, url)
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
        let (ids, asked) = match id {
            Some(id) => (vec![id], Asked::Alone),
            None => (self.state.rss.enabled_ids(), Asked::Round),
        };
        self.refresh_now(ids, asked).await
    }

    /// Fetches these feeds now, those of one site a few at a time, then applies the rules.
    pub async fn rss_refresh_some(&self, ids: Vec<String>) -> anyhow::Result<()> {
        self.refresh_now(ids, Asked::Round).await
    }

    async fn refresh_now(&self, ids: Vec<String>, asked: Asked) -> anyhow::Result<()> {
        let st = &self.state;
        let results = refresh_all(st, ids, true, asked).await;
        let st2 = st.clone();
        st.tasks.spawn_careful(async move { apply_rules(&st2).await });
        match results.into_iter().next() {
            Some(Err(e)) if asked == Asked::Alone => Err(e),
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
        st.tasks.spawn_careful(async move { apply_rules(&st2).await });
        Ok(saved)
    }

    pub fn rss_test_rule(&self, rule: &Rule) -> anyhow::Result<Vec<String>> {
        self.state.rss.test_rule(rule)
    }

    pub fn rss_folders(&self) -> Vec<String> {
        self.state.rss.folders()
    }

    pub fn rss_feed_op(&self, op: FeedOp) -> anyhow::Result<()> {
        self.state.rss.feed_op(op)
    }

    pub fn rss_options(&self) -> RssOptions {
        self.state.rss.options()
    }

    /// Keeps the options; switching the rules on applies them at once.
    pub fn rss_set_options(&self, options: RssOptions) -> anyhow::Result<()> {
        let st = &self.state;
        st.rss.set_options(options)?;
        let st2 = st.clone();
        st.tasks.spawn_careful(async move { apply_rules(&st2).await });
        Ok(())
    }

    /// The rules in qBittorrent's JSON format (Export rules…).
    pub fn rss_rules_to_qb(&self, rules: &[Rule]) -> anyhow::Result<String> {
        crate::rss_qb::export(rules, &self.state.rss.feed_urls())
    }

    /// Rules read from qBittorrent's JSON format (Import rules…); not kept until saved.
    pub fn rss_rules_from_qb(&self, json: &str) -> anyhow::Result<Vec<Rule>> {
        crate::rss_qb::import(json, &self.state.rss.feed_urls(), &self.state.rss.names)
    }

    /// What reads names in quotation marks here: the window's page of rules reads them with the same ones.
    pub fn rule_names(&self) -> Arc<RuleNames> {
        self.state.rss.names.clone()
    }
}

#[cfg(test)]
mod large_tests;

#[cfg(test)]
mod tests;
