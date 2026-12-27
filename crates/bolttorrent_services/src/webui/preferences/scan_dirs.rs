//! `scan_dirs`, qBittorrent's watched folders: `{"folder": where its torrents download}`, 0 for
//! the folder itself, 1 for the usual one, or a full path. BoltTorrent keeps the folders in the
//! window's settings and what each has of its own in `AddingSettings::watch`.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use bolttorrent_core::{AddingSettings, WatchFolder, adding::same_folder};

use super::super::api::{ApiError, bad};
use crate::{AppSettings, Services};

/// The folders that are watched now; none while the watch is off.
pub(super) fn tell(app: &AppSettings, adding: &AddingSettings) -> Value {
    let dirs = app.watch_dirs.iter().filter(|_| app.watch_enabled);
    let one = |dir: &String| {
        let own = adding.watch_folder(Path::new(dir)).and_then(|w| w.save_path.as_ref());
        let target = match own {
            None => json!(1),
            Some(p) if same_folder(p, Path::new(dir)) => json!(0),
            Some(p) => json!(p.display().to_string()),
        };
        (dir.clone(), target)
    };
    Value::Object(dirs.map(one).collect::<Map<_, _>>())
}

/// The watched folders as they were sent, checked, each with the folder its torrents go to.
pub(super) struct Folders(Vec<(String, Option<PathBuf>)>);

/// Reads what was sent; an error names the folder. One that is watched already may be away just
/// now (a drive that is not connected).
pub(super) async fn read(sent: &Value, app: &AppSettings, adding: &AddingSettings) -> Result<Folders, ApiError> {
    let Value::Object(sent) = sent else {
        return Err(bad("scan_dirs must be an object of folders"));
    };
    let mut out: Vec<(String, Option<PathBuf>)> = Vec::new();
    let mut new = Vec::new();
    for (dir, target) in sent {
        let dir = dir.trim();
        let folder = PathBuf::from(dir);
        if !folder.is_absolute() {
            return Err(bad(format!("scan_dirs: \"{dir}\" is not a full folder path")));
        }
        if out.iter().any(|(d, _)| same_folder(Path::new(d), &folder)) {
            continue;
        }
        // A form sends the numbers as text.
        let number = target.as_i64().or_else(|| target.as_str()?.trim().parse().ok());
        let to = match (number, target.as_str().map(str::trim)) {
            (Some(0), _) => Some(folder.clone()),
            (Some(1), _) => None,
            (None, Some("")) => None,
            (None, Some(path)) if Path::new(path).is_absolute() => Some(PathBuf::from(path)),
            _ => {
                return Err(bad(format!(
                    "scan_dirs: {target} for \"{dir}\" is not 0 (that folder), 1 (the usual one) or a full folder path"
                )));
            }
        };
        let here = app.watch_dirs.iter().find(|d| same_folder(Path::new(d), &folder));
        if here.is_none() && adding.watch_folder(&folder).is_none() {
            new.push(folder);
        }
        out.push((here.cloned().unwrap_or_else(|| dir.to_owned()), to));
    }
    // A share can take its time to answer.
    let missing = tokio::task::spawn_blocking(move || new.into_iter().find(|f| !f.is_dir())).await;
    match missing {
        Ok(None) => Ok(Folders(out)),
        Ok(Some(f)) => Err(bad(format!("scan_dirs: folder not found: {}", f.display()))),
        Err(e) => Err(bad(format!("scan_dirs: {e}"))),
    }
}

impl Folders {
    /// Puts them in place of the watched folders. What a folder has besides (its category, its
    /// layout, added paused) stays.
    pub(super) async fn keep(self, services: &Services) -> anyhow::Result<()> {
        let engine = &services.state.engine;
        let before = engine.torrents_snapshot().settings.adding.clone();
        // Their options first: a folder is looked into as soon as it is watched. And those of a
        // folder that goes, only after it.
        let mut adding = before.clone();
        for (dir, to) in &self.0 {
            let folder = Path::new(dir);
            match adding.watch.iter_mut().find(|w| same_folder(&w.folder, folder)) {
                Some(w) => w.save_path.clone_from(to),
                None if to.is_some() => adding.watch.push(WatchFolder {
                    folder: folder.to_path_buf(),
                    save_path: to.clone(),
                    ..WatchFolder::default()
                }),
                None => {}
            }
        }
        if adding != before {
            engine.set_adding(adding.clone()).await?;
        }
        let dirs: Vec<String> = self.0.into_iter().map(|(dir, _)| dir).collect();
        services
            .edit_app_settings(|cur| {
                let mut next = cur.clone();
                next.watch_enabled |= !dirs.is_empty();
                next.watch_dirs.clone_from(&dirs);
                Ok(next)
            })
            .await?;
        let watched = |w: &WatchFolder| dirs.iter().any(|d| same_folder(Path::new(d), &w.folder));
        if !adding.watch.iter().all(watched) {
            adding.watch.retain(watched);
            engine.set_adding(adding).await?;
        }
        Ok(())
    }
}
