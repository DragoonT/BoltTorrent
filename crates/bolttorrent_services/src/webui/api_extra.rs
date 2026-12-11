//! `rss/*` (over the app's RSS service), `search/*` (over a `SearchProvider`, by default the
//! Torznab indexers) and `torrentcreator/*` (over the engine's .torrent maker).

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use hyper::StatusCode;
use serde_json::{Map, Value, json};

use bolttorrent_core::{AddOptions, AddRequest, CreateRequest, Kind, Source};

use super::{
    api::{ApiResult, Ctx, bad, conflict, not_found},
    form::pipe_list,
    http::Reply,
    qb::unix_now,
    search::{Engines, SearchRun},
};
use crate::{
    rss::{RssFeed, Rule},
    state::AppState,
};

pub async fn call(ctx: &mut Ctx<'_>, group: &str, name: &str) -> ApiResult {
    match group {
        "rss" => rss(ctx, name).await,
        "search" => search(ctx, name).await,
        _ => creator(ctx, name).await,
    }
}

// ---- RSS ------------------------------------------------------------------------------------

/// A feed by its qBittorrent path (BoltTorrent's feeds have no folders: the path is the name),
/// or by its URL or id.
fn feed_by_path(ctx: &Ctx, path: &str) -> Option<RssFeed> {
    let path = path.trim().trim_matches('\\');
    ctx.services()
        .rss_feeds()
        .into_iter()
        .find(|f| f.name == path || f.url == path || f.id == path)
}

fn rfc2822(unix: Option<u64>) -> String {
    unix.and_then(|u| chrono::DateTime::<chrono::Utc>::from_timestamp(u as i64, 0))
        .map(|d| d.to_rfc2822())
        .unwrap_or_default()
}

fn rule_json(r: &Rule, feeds: &[RssFeed]) -> Value {
    let affected: Vec<String> = feeds
        .iter()
        .filter(|f| r.feeds.contains(&f.id))
        .map(|f| f.url.clone())
        .collect();
    let regex = |s: &str| s.len() > 1 && s.starts_with('/') && s.ends_with('/');
    let use_regex = regex(&r.must_contain) || regex(&r.must_not_contain);
    let strip = |s: &str| {
        if regex(s) {
            s[1..s.len() - 1].to_owned()
        } else {
            s.to_owned()
        }
    };
    json!({
        "enabled": r.enabled,
        "mustContain": strip(&r.must_contain),
        "mustNotContain": strip(&r.must_not_contain),
        "useRegex": use_regex,
        "episodeFilter": "",
        "smartFilter": false,
        "previouslyMatchedEpisodes": [],
        "affectedFeeds": affected,
        "ignoreDays": 0,
        "lastMatch": "",
        "addPaused": r.paused,
        "assignedCategory": r.category.clone().unwrap_or_default(),
        "savePath": r.folder.clone().unwrap_or_default(),
        "torrentParams": {
            "category": r.category.clone().unwrap_or_default(),
            "save_path": r.folder.clone().unwrap_or_default(),
            "stopped": r.paused,
        },
    })
}

/// A qBittorrent rule definition laid over `base`.
fn rule_from(def: &Map<String, Value>, mut base: Rule, feeds: &[RssFeed]) -> Rule {
    let s = |k: &str| def.get(k).and_then(Value::as_str).map(str::to_owned);
    let b = |k: &str| def.get(k).and_then(Value::as_bool);
    let params = def.get("torrentParams").and_then(Value::as_object);
    let ps = |k: &str| {
        params
            .and_then(|p| p.get(k))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    if let Some(v) = b("enabled") {
        base.enabled = v;
    }
    let regex = b("useRegex").unwrap_or(false);
    let wrap = |t: String| {
        if regex && !t.trim().is_empty() {
            format!("/{}/", t.trim())
        } else {
            t
        }
    };
    if let Some(v) = s("mustContain") {
        base.must_contain = wrap(v);
    }
    if let Some(v) = s("mustNotContain") {
        base.must_not_contain = wrap(v);
    }
    if let Some(Value::Array(list)) = def.get("affectedFeeds") {
        base.feeds = list
            .iter()
            .filter_map(Value::as_str)
            .filter_map(|u| feeds.iter().find(|f| f.url == u || f.name == u))
            .map(|f| f.id.clone())
            .collect();
    }
    if let Some(v) = b("addPaused").or_else(|| {
        params
            .and_then(|p| p.get("stopped"))
            .and_then(Value::as_bool)
    }) {
        base.paused = v;
    }
    if let Some(v) = s("assignedCategory").or_else(|| ps("category")) {
        base.category = (!v.is_empty()).then_some(v);
    }
    if let Some(v) = s("savePath").or_else(|| ps("save_path")) {
        base.folder = (!v.is_empty()).then_some(v);
    }
    base
}

async fn rss(ctx: &mut Ctx<'_>, name: &str) -> ApiResult {
    let services = ctx.services();
    let state = ctx.state.clone();
    match name {
        "items" => {
            let with_data = ctx.p.bool("withData").unwrap_or(false);
            let read = state.webui.rss_read.lock().clone();
            let mut out = Map::new();
            for f in services.rss_feeds() {
                let mut v = json!({ "uid": f.id, "url": f.url });
                if with_data {
                    let articles: Vec<Value> = services
                        .rss_items(Some(&f.id))
                        .into_iter()
                        .map(|i| {
                            json!({
                                "id": i.id,
                                "date": rfc2822(i.pub_unix),
                                "title": i.title,
                                "torrentURL": i.link,
                                "link": i.link,
                                "description": "",
                                "isRead": i.downloaded || read.contains(&i.id),
                            })
                        })
                        .collect();
                    v["title"] = json!(f.name);
                    v["lastBuildDate"] = json!(rfc2822(f.last_unix));
                    v["isLoading"] = json!(false);
                    v["hasError"] = json!(f.error.is_some());
                    v["articles"] = json!(articles);
                }
                out.insert(f.name.clone(), v);
            }
            Ok(Reply::json(&out))
        }
        "addFeed" => {
            let url = ctx.need("url")?.trim().to_owned();
            let name = ctx
                .p
                .text("path")
                .map(|p| p.rsplit('\\').next().unwrap_or(p).to_owned());
            services
                .rss_add_feed(&url, name)
                .map_err(|e| conflict(format!("{e:#}")))?;
            Ok(Reply::ok())
        }
        "addFolder" => Err(conflict(
            "BoltTorrent keeps feeds in one list, without folders",
        )),
        "removeItem" => {
            let f =
                feed_by_path(ctx, ctx.need("path")?).ok_or_else(|| conflict("Feed not found"))?;
            services
                .rss_remove_feed(&f.id)
                .map_err(|e| conflict(format!("{e:#}")))?;
            Ok(Reply::ok())
        }
        "moveItem" => {
            let f = feed_by_path(ctx, ctx.need("itemPath")?)
                .ok_or_else(|| conflict("Feed not found"))?;
            let dest = ctx.need("destPath")?;
            let new_name = dest.rsplit('\\').next().unwrap_or(dest).trim().to_owned();
            if new_name.is_empty() {
                return Err(conflict("The new name is empty"));
            }
            services
                .rss_set_feed(&f.id, Some(new_name), f.enabled)
                .map_err(|e| conflict(format!("{e:#}")))?;
            Ok(Reply::ok())
        }
        "markAsRead" => {
            let f = feed_by_path(ctx, ctx.need("itemPath")?);
            let mut read = state.webui.rss_read.lock();
            match (ctx.p.text("articleId"), f) {
                (Some(a), _) => {
                    read.insert(a.to_owned());
                }
                (None, Some(f)) => {
                    for i in services.rss_items(Some(&f.id)) {
                        read.insert(i.id);
                    }
                }
                (None, None) => {}
            }
            Ok(Reply::ok())
        }
        "refreshItem" => {
            let id = ctx
                .p
                .text("itemPath")
                .and_then(|p| feed_by_path(ctx, p))
                .map(|f| f.id);
            let s = services.clone();
            state.rt.spawn(async move {
                if let Err(e) = s.rss_refresh(id).await {
                    tracing::warn!("Web UI: RSS refresh: {e:#}");
                }
            });
            Ok(Reply::ok())
        }
        "setFeedURL" | "setFeedRefreshInterval" => Err(conflict(
            "Change feeds in BoltTorrent's RSS panel: this setting is not kept per feed",
        )),
        "rules" => {
            let feeds = services.rss_feeds();
            let out: Map<String, Value> = services
                .rss_rules()
                .iter()
                .map(|r| (r.name.clone(), rule_json(r, &feeds)))
                .collect();
            Ok(Reply::json(&out))
        }
        "setRule" => {
            let rule_name = ctx.need("ruleName")?.trim().to_owned();
            let def: Map<String, Value> = match serde_json::from_str(ctx.need("ruleDef")?) {
                Ok(Value::Object(m)) => m,
                _ => return Err(bad("Invalid rule definition")),
            };
            let feeds = services.rss_feeds();
            let mut rules = services.rss_rules();
            match rules.iter_mut().find(|r| r.name == rule_name) {
                Some(r) => *r = rule_from(&def, r.clone(), &feeds),
                None => rules.push(rule_from(
                    &def,
                    Rule {
                        name: rule_name,
                        enabled: true,
                        ..Default::default()
                    },
                    &feeds,
                )),
            }
            services
                .rss_set_rules(rules)
                .map_err(|e| conflict(format!("{e:#}")))?;
            Ok(Reply::ok())
        }
        "renameRule" | "cloneRule" => {
            let (from, to) = if name == "renameRule" {
                (ctx.need("ruleName")?, ctx.need("newRuleName")?)
            } else {
                (ctx.need("sourceName")?, ctx.need("cloneName")?)
            };
            let (from, to) = (from.trim().to_owned(), to.trim().to_owned());
            let mut rules = services.rss_rules();
            let Some(i) = rules.iter().position(|r| r.name == from) else {
                return Err(conflict("Rule not found"));
            };
            if rules.iter().any(|r| r.name == to) {
                return Err(conflict("A rule with this name already exists"));
            }
            if name == "renameRule" {
                rules[i].name = to;
            } else {
                let mut copy = rules[i].clone();
                copy.id = String::new();
                copy.name = to;
                rules.push(copy);
            }
            services
                .rss_set_rules(rules)
                .map_err(|e| conflict(format!("{e:#}")))?;
            Ok(Reply::ok())
        }
        "removeRule" => {
            let rule_name = ctx.need("ruleName")?.trim().to_owned();
            let rules: Vec<Rule> = services
                .rss_rules()
                .into_iter()
                .filter(|r| r.name != rule_name)
                .collect();
            services
                .rss_set_rules(rules)
                .map_err(|e| conflict(format!("{e:#}")))?;
            Ok(Reply::ok())
        }
        "matchingArticles" => {
            let rule_name = ctx.need("ruleName")?.trim().to_owned();
            let rule = services
                .rss_rules()
                .into_iter()
                .find(|r| r.name == rule_name)
                .ok_or_else(|| conflict("Rule not found"))?;
            let ids = services
                .rss_test_rule(&rule)
                .map_err(|e| conflict(format!("{e:#}")))?;
            let feeds = services.rss_feeds();
            let items = services.rss_items(None);
            let mut out: Map<String, Value> = Map::new();
            for id in ids {
                let Some(item) = items.iter().find(|i| i.id == id) else {
                    continue;
                };
                let feed = feeds
                    .iter()
                    .find(|f| f.id == item.feed_id)
                    .map_or_else(|| item.feed_id.clone(), |f| f.name.clone());
                if let Value::Array(a) = out.entry(feed).or_insert_with(|| json!([])) {
                    a.push(json!(item.title));
                }
            }
            Ok(Reply::json(&out))
        }
        _ => Err(not_found("Endpoint does not exist")),
    }
}

// ---- search ---------------------------------------------------------------------------------

pub struct SearchJob {
    pattern: String,
    category: String,
    plugins: String,
    run: Box<dyn SearchRun>,
}

#[derive(Default)]
pub struct SearchJobs {
    next: u64,
    jobs: HashMap<u64, SearchJob>,
}

const MAX_RUNNING_SEARCHES: usize = 5;

fn job_id(ctx: &Ctx) -> Result<u64, super::api::ApiError> {
    ctx.p
        .i64("id")
        .and_then(|i| u64::try_from(i).ok())
        .ok_or_else(|| bad("Missing required parameter: 'id'"))
}

fn status_text(running: bool) -> &'static str {
    if running { "Running" } else { "Stopped" }
}

async fn search(ctx: &mut Ctx<'_>, name: &str) -> ApiResult {
    let state = ctx.state.clone();
    let provider = state.webui.search.lock().clone();
    let refused = |e: anyhow::Error| conflict(format!("{e:#}"));
    match name {
        "start" => {
            let pattern = ctx.need("pattern")?.trim().to_owned();
            if pattern.is_empty() {
                return Err(bad("Missing required parameter: 'pattern'"));
            }
            let category = ctx.p.text("category").unwrap_or("all").to_owned();
            let plugins_raw = ctx.p.text("plugins").unwrap_or("enabled").to_owned();
            let running = state
                .webui
                .searches
                .lock()
                .jobs
                .values()
                .filter(|j| j.run.results().1)
                .count();
            if running >= MAX_RUNNING_SEARCHES {
                return Err(conflict("Unable to create more than 5 concurrent searches."));
            }
            let run = provider
                .start(
                    state.clone(),
                    pattern.clone(),
                    Engines::parse(&plugins_raw),
                    category.clone(),
                )
                .await
                .map_err(refused)?;
            let mut jobs = state.webui.searches.lock();
            jobs.next += 1;
            let id = jobs.next;
            jobs.jobs.insert(
                id,
                SearchJob {
                    pattern,
                    category,
                    plugins: plugins_raw,
                    run,
                },
            );
            Ok(Reply::json(&json!({ "id": id })))
        }
        "stop" | "delete" => {
            let id = job_id(ctx)?;
            let mut jobs = state.webui.searches.lock();
            let Some(job) = jobs.jobs.get(&id) else {
                return Err(not_found("Search job was not found"));
            };
            job.run.stop();
            if name == "delete" {
                jobs.jobs.remove(&id);
            }
            Ok(Reply::ok())
        }
        "status" => {
            let jobs = state.webui.searches.lock();
            let one = ctx.p.i64("id").and_then(|i| u64::try_from(i).ok());
            if let Some(id) = one
                && !jobs.jobs.contains_key(&id)
            {
                return Err(not_found("Search job was not found"));
            }
            let mut list: Vec<(&u64, &SearchJob)> = jobs
                .jobs
                .iter()
                .filter(|(id, _)| one.is_none_or(|o| o == **id))
                .collect();
            list.sort_by_key(|(id, _)| **id);
            let out: Vec<Value> = list
                .into_iter()
                .map(|(id, j)| {
                    let (results, running) = j.run.results();
                    json!({
                        "id": id,
                        "status": status_text(running),
                        "total": results.len(),
                        "pattern": j.pattern,
                        "category": j.category,
                        "plugins": j.plugins,
                    })
                })
                .collect();
            Ok(Reply::json(&out))
        }
        "results" => {
            let id = job_id(ctx)?;
            let (results, running) = {
                let jobs = state.webui.searches.lock();
                let job = jobs
                    .jobs
                    .get(&id)
                    .ok_or_else(|| not_found("Search job was not found"))?;
                job.run.results()
            };
            let total = results.len() as i64;
            let offset = ctx.p.i64("offset").unwrap_or(0);
            if offset.abs() > total && total > 0 {
                return Err(conflict("Offset is out of range"));
            }
            let start = if offset < 0 { total + offset } else { offset }.clamp(0, total) as usize;
            let limit = ctx.p.i64("limit").unwrap_or(0);
            let end = if limit > 0 {
                (start + limit as usize).min(total as usize)
            } else {
                total as usize
            };
            Ok(Reply::json(&json!({
                "results": results[start..end],
                "status": status_text(running),
                "total": total,
            })))
        }
        "plugins" => Ok(Reply::json(
            &provider.plugins(state.clone()).await.map_err(refused)?,
        )),
        "installPlugin" => {
            let sources = pipe_list(ctx.need("sources")?);
            provider
                .install(state.clone(), sources)
                .await
                .map_err(refused)?;
            Ok(Reply::ok())
        }
        "uninstallPlugin" => {
            let names = pipe_list(ctx.need("names")?);
            provider
                .uninstall(state.clone(), names)
                .await
                .map_err(refused)?;
            Ok(Reply::ok())
        }
        "enablePlugin" => {
            let on = ctx.p.bool("enable").unwrap_or(false);
            let names = pipe_list(ctx.need("names")?);
            provider
                .enable(state.clone(), names, on)
                .await
                .map_err(refused)?;
            Ok(Reply::ok())
        }
        "updatePlugins" => {
            // qBittorrent answers at once and updates in the background.
            let st = state.clone();
            state.rt.spawn(async move {
                if let Err(e) = provider.update(st).await {
                    tracing::warn!("Web UI: could not update the search plugins: {e:#}");
                }
            });
            Ok(Reply::ok())
        }
        "downloadTorrent" => {
            let url = ctx
                .need("torrentUrl")
                .or_else(|_| ctx.need("url"))?
                .trim()
                .to_owned();
            let plugin = ctx.p.text("pluginName").unwrap_or("").trim().to_owned();
            if !(url.starts_with("magnet:")
                || url.starts_with("http://")
                || url.starts_with("https://"))
            {
                return Err(bad("Not a link BoltTorrent can add"));
            }
            let folder = PathBuf::from(state.settings.lock().download_dir.clone());
            let st = state.clone();
            state.rt.spawn(async move {
                // 5.3: the plugin fetches its own result (it may need the site's cookies).
                let source = match provider.download(st.clone(), plugin, url.clone()).await {
                    Ok(Some(path)) => Source::File(path),
                    Ok(None) if url.starts_with("magnet:") => Source::Magnet(url),
                    Ok(None) => Source::Url(url),
                    Err(e) => {
                        tracing::warn!("Web UI: the search plugin could not download: {e:#}");
                        return;
                    }
                };
                let s = st.engine.snapshot().settings.clone();
                let r = st
                    .engine
                    .add_request(AddRequest {
                        source,
                        kind: Kind::Intake,
                        folder,
                        only_files: None,
                        start_paused: s.adding.start_paused,
                        ratio_limit: s.default_ratio_limit,
                        opts: AddOptions::default(),
                    })
                    .await;
                if let Err(e) = r {
                    tracing::warn!("Web UI: could not add a search result: {e:#}");
                }
            });
            Ok(Reply::ok())
        }
        _ => Err(not_found("Endpoint does not exist")),
    }
}

// ---- torrent creator ------------------------------------------------------------------------

#[derive(Clone)]
pub struct CreatorTask {
    id: String,
    source: String,
    output: PathBuf,
    private: bool,
    piece_size: u32,
    comment: String,
    trackers: Vec<String>,
    seed: bool,
    status: &'static str,
    error: String,
    added: u64,
    started: Option<u64>,
    finished: Option<u64>,
}

#[derive(Default)]
pub struct CreatorTasks {
    list: Vec<CreatorTask>,
    /// One .torrent is made at a time (the engine's maker is single).
    turn: Arc<tokio::sync::Mutex<()>>,
}

fn task_json(t: &CreatorTask, progress: f64) -> Value {
    json!({
        "taskID": t.id,
        "sourcePath": t.source,
        "torrentFilePath": t.output.display().to_string(),
        "pieceSize": t.piece_size,
        "private": t.private,
        "format": "v1",
        "optimizeAlignment": false,
        "paddedFileSizeLimit": -1,
        "status": t.status,
        "comment": t.comment,
        "source": "",
        "trackers": t.trackers,
        "urlSeeds": [],
        "timeAdded": t.added,
        "timeStarted": t.started,
        "timeFinished": t.finished,
        "progress": progress,
        "errorMessage": t.error,
        "ignoreDotfiles": false,
    })
}

fn set_task(state: &AppState, id: &str, f: impl FnOnce(&mut CreatorTask)) {
    if let Some(t) = state
        .webui
        .creator
        .lock()
        .list
        .iter_mut()
        .find(|t| t.id == id)
    {
        f(t);
    }
}

async fn creator(ctx: &mut Ctx<'_>, name: &str) -> ApiResult {
    let state = ctx.state.clone();
    match name {
        "addTask" => {
            let source = ctx.need("sourcePath")?.trim().to_owned();
            if !std::path::Path::new(&source).exists() {
                return Err(bad(format!("Path not found: {source}")));
            }
            if let Some(f) = ctx.p.text("format")
                && f != "v1"
            {
                return Err(bad("BoltTorrent makes v1 torrents only"));
            }
            if ctx.p.text("urlSeeds").is_some() {
                return Err(bad("BoltTorrent does not put web seeds into new torrents"));
            }
            if ctx.p.text("source").is_some() {
                return Err(bad("BoltTorrent does not write a \"source\" field"));
            }
            let id = super::auth::random_token();
            let output = match ctx.p.text("torrentFilePath") {
                Some(p) => PathBuf::from(p),
                None => {
                    let dir = state.engine.data_dir().join("webui-created");
                    std::fs::create_dir_all(&dir).map_err(|e| conflict(format!("{e}")))?;
                    dir.join(format!("{id}.torrent"))
                }
            };
            let trackers: Vec<String> = ctx
                .p
                .get("trackers")
                .unwrap_or("")
                .split(['\n', '|'])
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect();
            let piece_size = ctx.p.i64("pieceSize").unwrap_or(0).max(0) as u32;
            let task = CreatorTask {
                id: id.clone(),
                source: source.clone(),
                output: output.clone(),
                private: ctx.p.bool("private").unwrap_or(false),
                piece_size,
                comment: ctx.p.get("comment").unwrap_or("").to_owned(),
                trackers: trackers.clone(),
                seed: ctx.p.bool("startSeeding").unwrap_or(false),
                status: "Queued",
                error: String::new(),
                added: unix_now(),
                started: None,
                finished: None,
            };
            let turn = {
                let mut c = state.webui.creator.lock();
                c.list.push(task.clone());
                c.turn.clone()
            };
            let st = state.clone();
            state.rt.spawn(async move {
                let _turn = turn.lock().await;
                if !st.webui.creator.lock().list.iter().any(|t| t.id == task.id) {
                    return; // deleted while queued
                }
                set_task(&st, &task.id, |t| {
                    t.status = "Running";
                    t.started = Some(unix_now());
                });
                let r = st
                    .engine
                    .create_torrent(CreateRequest {
                        path: PathBuf::from(&task.source),
                        name: None,
                        trackers: task.trackers.clone(),
                        private: task.private,
                        piece_length: (task.piece_size > 0).then_some(task.piece_size),
                        comment: (!task.comment.is_empty()).then(|| task.comment.clone()),
                        output: task.output.clone(),
                        seed: task.seed,
                    })
                    .await;
                set_task(&st, &task.id, |t| {
                    t.finished = Some(unix_now());
                    match r {
                        Ok(_) => t.status = "Finished",
                        Err(e) => {
                            t.status = "Failed";
                            t.error = format!("{e:#}");
                        }
                    }
                });
            });
            Ok(Reply::json(&json!({ "taskID": id })))
        }
        "status" => {
            let progress = state.engine.create_progress();
            let list = state.webui.creator.lock().list.clone();
            let one = ctx.p.text("taskID");
            if let Some(id) = one
                && !list.iter().any(|t| t.id == id)
            {
                return Err(not_found("Task not found"));
            }
            let out: Vec<Value> = list
                .iter()
                .filter(|t| one.is_none_or(|id| t.id == id))
                .map(|t| {
                    let p = match t.status {
                        "Finished" => 100.0,
                        "Running" => progress
                            .map_or(0.0, |(done, all)| done as f64 * 100.0 / all.max(1) as f64),
                        _ => 0.0,
                    };
                    task_json(t, p)
                })
                .collect();
            Ok(Reply::json(&out))
        }
        "torrentFile" => {
            let id = ctx.need("taskID")?;
            let task = state
                .webui
                .creator
                .lock()
                .list
                .iter()
                .find(|t| t.id == id)
                .cloned()
                .ok_or_else(|| not_found("Task not found"))?;
            match task.status {
                "Finished" => {
                    let bytes = std::fs::read(&task.output)
                        .map_err(|e| conflict(format!("Could not read the .torrent file: {e}")))?;
                    Ok(Reply::new(
                        StatusCode::OK,
                        "application/x-bittorrent",
                        bytes,
                    ))
                }
                "Failed" => Err(conflict(format!(
                    "Torrent creation failed. Reason: {}",
                    task.error
                ))),
                _ => Err(conflict("Torrent creation is still unfinished.")),
            }
        }
        "deleteTask" => {
            let id = ctx.need("taskID")?.to_owned();
            let mut c = state.webui.creator.lock();
            let before = c.list.len();
            c.list.retain(|t| t.id != id);
            if c.list.len() == before {
                return Err(not_found("Task not found"));
            }
            Ok(Reply::ok())
        }
        _ => Err(not_found("Endpoint does not exist")),
    }
}
