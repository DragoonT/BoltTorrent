//! Links of `torrents/add` that were answered with "pending" and could not be added after all
//! (#153): a line in the journal, a notification, and `bolt_failed_links` of the server's state,
//! which the built-in page tells of.

use std::{collections::VecDeque, sync::Arc};

use bolttorrent_core::status::sanitize;
use serde_json::{Value, json};

use crate::state::AppState;

/// How many are kept, the newest first.
const KEPT: usize = 10;
/// A list of dead links is one notification, not a hundred: the next one comes after this long.
const QUIET_MS: u64 = 60_000;
/// The longest name, in characters.
const LONGEST: usize = 200;

#[derive(Default)]
pub(crate) struct FailedLinks {
    list: VecDeque<Failed>,
    /// When a notification was shown last.
    shown_ms: Option<u64>,
}

struct Failed {
    /// Grows with every one, over restarts too: it is made of the time.
    id: u64,
    name: String,
    /// Of a magnet.
    hash: Option<String>,
    why: String,
}

impl FailedLinks {
    fn push(&mut self, name: String, hash: Option<String>, why: String, now_ms: u64) {
        let id = self.list.front().map_or(0, |f| f.id + 1).max(now_ms);
        self.list.push_front(Failed { id, name, hash, why });
        self.list.truncate(KEPT);
    }

    /// Whether a notification may be shown now; the journal has every link.
    fn may_show(&mut self, now_ms: u64) -> bool {
        let quiet = self.shown_ms.is_some_and(|at| now_ms.abs_diff(at) < QUIET_MS);
        if !quiet {
            self.shown_ms = Some(now_ms);
        }
        !quiet
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// `bolt_failed_links`.
    pub(crate) fn json(&self) -> Value {
        let one = |f: &Failed| {
            json!({ "id": f.id, "time": f.id / 1000, "name": f.name, "hash": f.hash, "reason": f.why })
        };
        self.list.iter().map(one).collect()
    }
}

/// What a link is called where people read it, and the hash of a magnet: its `dn`, else its hash;
/// the host of a web address; the name of a file. The rest of a link can hold a key.
fn called(link: &str) -> (String, Option<String>) {
    let url = url::Url::parse(link).ok();
    let (name, hash) = match &url {
        Some(u) if u.scheme() == "magnet" => {
            let of = |key: &str| u.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.trim().to_owned());
            let hash = of("xt").and_then(|xt| {
                let hash = xt.rsplit(':').next()?.to_ascii_lowercase();
                (hash.len() >= 32 && hash.chars().all(|c| c.is_ascii_alphanumeric())).then_some(hash)
            });
            (of("dn").filter(|n| !n.is_empty()).or_else(|| hash.clone()), hash)
        }
        Some(u) if u.has_host() => (u.host_str().map(str::to_owned), None),
        _ => (link.rsplit(['/', '\\']).next().map(str::to_owned), None),
    };
    let name = sanitize(&name.unwrap_or_else(|| "magnet".to_owned()));
    (name.chars().take(LONGEST).collect(), hash)
}

/// Tells that `link` was not added.
pub(crate) fn tell(state: &Arc<AppState>, link: &str, error: &anyhow::Error) {
    let (name, hash) = called(link);
    let why = sanitize(&format!("{error:#}").replace(link, &name));
    tracing::warn!("Web UI: could not add {name}: {why}");
    let now_ms = crate::files::now_unix() * 1000;
    // One that is there already is no trouble: only who sent it is told, on the page.
    if !why.contains("already in the list") {
        let head = crate::notify::localize("The link was not added", "Ссылка не\u{a0}добавлена");
        state.engine.note_not_added(&name, &format!("{head}: {why}"));
        if state.webui.failed.lock().may_show(now_ms) {
            crate::notify::on_not_added(state, &name, &why);
        }
    }
    state.webui.failed.lock().push(name, hash, why, now_ms);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_named_without_its_keys() {
        let hash = "0123456789abcdef0123456789abcdef01234567";
        let magnet = format!("magnet:?xt=urn:btih:{hash}&dn=Ubuntu+26.04&tr=https%3A%2F%2Ft.example%2Fsecret%2Fannounce");
        assert_eq!(called(&magnet), ("Ubuntu 26.04".into(), Some(hash.into())));
        let bare = format!("magnet:?xt=urn:btih:{hash}&tr=https%3A%2F%2Ft.example%2Fsecret%2Fannounce");
        assert_eq!(called(&bare), (hash.into(), Some(hash.into())));
        let web = called("https://me:pw@t.example/download/5/secret.torrent?passkey=secret");
        assert_eq!(web, ("t.example".into(), None));
        assert_eq!(called("C:\\files\\a.torrent").0, "a.torrent");
        assert_eq!(called("magnet:?dn=").0, "magnet");
        let sly = called(&format!("magnet:?xt=urn:btih:{hash}&dn=https%3A%2F%2Ft.example%2F%3Fpasskey%3Dsecret"));
        assert!(!sly.0.contains("secret"), "{sly:?}");
    }

    #[test]
    fn the_newest_ten_are_kept_with_numbers_that_only_grow() {
        let mut l = FailedLinks::default();
        for i in 0..12 {
            // the clock was set back in between
            l.push(format!("n{i}"), None, "why".into(), if i == 5 { 1 } else { 1000 });
        }
        let v = l.json();
        let ids: Vec<u64> = v.as_array().unwrap().iter().map(|f| f["id"].as_u64().unwrap()).collect();
        assert_eq!((ids.len(), v[0]["name"].as_str()), (KEPT, Some("n11")));
        assert!(ids.windows(2).all(|w| w[0] > w[1]), "{ids:?}");
        let shown: Vec<bool> = [100_000, 100_001, 159_999, 160_000, 5].map(|at| l.may_show(at)).into();
        assert_eq!(shown, [true, false, false, true, true], "one a minute, also when the clock was set back");
    }
}
