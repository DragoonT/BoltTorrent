//! What `search/*` searches with. The default asks the Torznab indexers of Settings → Search
//! (Jackett, Prowlarr); each indexer shows up as a "plugin". Another provider (qBittorrent's
//! Python search plugins) can take its place with `Services::set_webui_search`.

use std::{future::Future, pin::Pin, sync::Arc};

use serde::Serialize;

use crate::state::AppState;

/// One search engine as `search/plugins` lists it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SearchPlugin {
    pub name: String,
    #[serde(rename = "fullName")]
    pub full_name: String,
    pub enabled: bool,
    pub url: String,
    pub version: String,
    #[serde(rename = "supportedCategories")]
    pub categories: Vec<SearchCategory>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SearchCategory {
    pub id: String,
    pub name: String,
}

/// One result as `search/results` returns it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SearchResult {
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "fileUrl")]
    pub file_url: String,
    #[serde(rename = "fileSize")]
    pub file_size: i64,
    #[serde(rename = "nbSeeders")]
    pub seeders: i64,
    #[serde(rename = "nbLeechers")]
    pub leechers: i64,
    #[serde(rename = "siteUrl")]
    pub site_url: String,
    #[serde(rename = "descrLink")]
    pub descr_link: String,
    #[serde(rename = "engineName")]
    pub engine_name: String,
    #[serde(rename = "pubDate")]
    pub pub_date: i64,
}

pub type SearchFuture = Pin<Box<dyn Future<Output = anyhow::Result<Vec<SearchResult>>> + Send>>;

pub trait SearchProvider: Send + Sync {
    fn plugins(&self, state: &Arc<AppState>) -> Vec<SearchPlugin>;
    /// `plugins`: names, or empty for every enabled one; `category`: "all" or a category id.
    fn search(
        &self,
        state: Arc<AppState>,
        pattern: String,
        plugins: Vec<String>,
        category: String,
    ) -> SearchFuture;
    /// Turns plugins on or off; installing and updating are not for every provider.
    fn enable(&self, _state: &Arc<AppState>, _names: &[String], _on: bool) -> anyhow::Result<()> {
        anyhow::bail!("Turn indexers on and off in BoltTorrent's Settings → Search")
    }
    fn install(&self, _state: &Arc<AppState>, _sources: &[String]) -> anyhow::Result<()> {
        anyhow::bail!("BoltTorrent searches Torznab indexers: add them in Settings → Search")
    }
    fn uninstall(&self, _state: &Arc<AppState>, _names: &[String]) -> anyhow::Result<()> {
        anyhow::bail!("Remove indexers in BoltTorrent's Settings → Search")
    }
}

/// The Torznab indexers of Settings → Search.
pub struct Torznab;

fn categories() -> Vec<SearchCategory> {
    [
        ("all", "All categories"),
        ("movies", "Movies"),
        ("tv", "TV shows"),
        ("music", "Music"),
        ("games", "Games"),
        ("software", "Software"),
        ("books", "Books"),
        ("anime", "Anime"),
    ]
    .iter()
    .map(|(a, b)| SearchCategory {
        id: (*a).to_owned(),
        name: (*b).to_owned(),
    })
    .collect()
}

/// qBittorrent's category ids → Torznab's top categories.
fn torznab_category(c: &str) -> Option<&'static str> {
    Some(match c {
        "movies" => "2000",
        "tv" | "anime" => "5000",
        "music" => "3000",
        "games" | "software" => "4000",
        "books" => "7000",
        _ => return None,
    })
}

impl SearchProvider for Torznab {
    fn plugins(&self, state: &Arc<AppState>) -> Vec<SearchPlugin> {
        state
            .indexers
            .list()
            .into_iter()
            .map(|i| SearchPlugin {
                name: i.name.clone(),
                full_name: i.name.clone(),
                enabled: i.enabled,
                url: url::Url::parse(&i.url)
                    .map(|u| format!("{}://{}", u.scheme(), u.host_str().unwrap_or("")))
                    .unwrap_or_default(),
                version: "torznab".to_owned(),
                categories: categories(),
            })
            .collect()
    }

    fn search(
        &self,
        state: Arc<AppState>,
        pattern: String,
        plugins: Vec<String>,
        category: String,
    ) -> SearchFuture {
        Box::pin(async move {
            let services = crate::Services { state };
            let found = services
                .search(&pattern, torznab_category(&category))
                .await?;
            Ok(found
                .results
                .into_iter()
                .filter(|h| plugins.is_empty() || plugins.iter().any(|p| p == &h.indexer))
                .map(|h| SearchResult {
                    file_name: h.title,
                    file_url: h.link,
                    file_size: h.size.map_or(-1, |s| s as i64),
                    seeders: h.seeders.map_or(-1, i64::from),
                    leechers: h.leechers.map_or(-1, i64::from),
                    site_url: String::new(),
                    descr_link: h.info_url.unwrap_or_default(),
                    engine_name: h.indexer,
                    pub_date: h.pub_unix.map_or(0, |u| u as i64),
                })
                .collect())
        })
    }
}
