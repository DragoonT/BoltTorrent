//! The list of torrents being seeded, kept in `seeds.json`. It is the source of truth: the
//! sessions are rebuilt from it when they start.

use std::{collections::BTreeMap, path::PathBuf};

use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Air,
    Intake,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PauseReason {
    Manual,
    Queue,
    Ratio,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpeedMode {
    #[default]
    Full,
    Quiet,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineSettings {
    pub max_active_downloads: u32,
    pub default_ratio_limit: Option<f32>,
    pub speed_mode: SpeedMode,
    /// Upload limit of the Full mode, KiB/s. None = unlimited. (Quiet mode uses
    /// `config.quiet_upload_kib`, never more than this.) Until a seeds.json has this key, the
    /// value comes from `config.upload_limit_kib`.
    pub upload_limit_kib: Option<u32>,
    /// Download limit, KiB/s, in every mode. None = unlimited.
    pub download_limit_kib: Option<u32>,
    /// DHT on or off, set from the window. None = as in config.toml.
    pub dht: Option<bool>,
    /// uTP on or off, set from the window. None = as in config.toml.
    pub utp: Option<bool>,
    pub intake_dht: bool,
    pub intake_utp: bool,
    pub intake_lsd: bool,
    pub intake_upnp: bool,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            max_active_downloads: 3,
            default_ratio_limit: Some(2.0),
            speed_mode: SpeedMode::Full,
            upload_limit_kib: None,
            download_limit_kib: None,
            dht: None,
            utp: None,
            intake_dht: true,
            intake_utp: false,
            intake_lsd: true,
            intake_upnp: true,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DayTotals {
    pub up: u64,
    pub down: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Seed {
    /// Lower-case hex info hash.
    pub info_hash: String,
    pub name: String,
    pub total_bytes: u64,
    /// The folder the torrent's files are read from.
    pub folder: PathBuf,
    /// Our copy of the .torrent file.
    pub torrent_file: PathBuf,
    pub added_unix: u64,
    pub uploaded_total: u64,
    pub paused: bool,
    #[serde(default)]
    pub kind: Kind,
    #[serde(default)]
    pub only_files: Option<Vec<usize>>,
    #[serde(default)]
    pub queue_pos: u32,
    #[serde(default)]
    pub ratio_limit: Option<f32>,
    #[serde(default)]
    pub downloaded_total: u64,
    #[serde(default)]
    pub finished_unix: Option<u64>,
    #[serde(default)]
    pub first_copy_unix: Option<u64>,
    #[serde(default)]
    pub pause_reason: Option<PauseReason>,
    #[serde(default)]
    pub magnet: Option<String>,
}

impl Seed {
    pub(crate) fn set_pause_reason(&mut self, reason: Option<PauseReason>) {
        self.pause_reason = reason;
        self.paused = reason.is_some();
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Store {
    #[serde(skip)]
    path: PathBuf,
    pub seeds: Vec<Seed>,
    #[serde(default)]
    pub settings: EngineSettings,
    #[serde(default)]
    pub daily: BTreeMap<String, DayTotals>,
    /// The file had no `settings.upload_limit_kib` yet (new or older file): the engine takes
    /// the limit from config.toml once.
    #[serde(skip)]
    pub(crate) upload_limit_unset: bool,
}

impl Store {
    pub fn load(path: PathBuf) -> anyhow::Result<Self> {
        let damaged = || format!("{} is damaged", path.display());
        let mut store = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let value: serde_json::Value = serde_json::from_str(&text).with_context(damaged)?;
                let has_limit = value
                    .get("settings")
                    .and_then(|s| s.get("upload_limit_kib"))
                    .is_some();
                let mut store = serde_json::from_value::<Self>(value).with_context(damaged)?;
                store.upload_limit_unset = !has_limit;
                store
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self {
                upload_limit_unset: true,
                ..Self::default()
            },
            Err(e) => return Err(e).with_context(|| format!("cannot read {}", path.display())),
        };
        store.path = path;
        for seed in &mut store.seeds {
            let reason = seed
                .pause_reason
                .or(seed.paused.then_some(PauseReason::Manual));
            seed.set_pause_reason(reason);
        }
        store.trim_daily();
        Ok(store)
    }

    /// Writes through a temporary file so a crash cannot leave half a file.
    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        save_json(&self.path, self)
    }

    pub fn find(&self, info_hash: &str) -> Option<&Seed> {
        self.seeds.iter().find(|s| s.info_hash == info_hash)
    }

    pub fn find_mut(&mut self, info_hash: &str) -> Option<&mut Seed> {
        self.seeds.iter_mut().find(|s| s.info_hash == info_hash)
    }

    pub(crate) fn trim_daily(&mut self) {
        while self.daily.len() > 400 {
            self.daily.pop_first();
        }
    }
}

pub(crate) fn save_json(path: &std::path::Path, value: &impl Serialize) -> anyhow::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("seeds.json");
        let mut s = Store::load(path.clone()).unwrap();
        assert!(s.seeds.is_empty());
        let seed = Seed {
            info_hash: "ab".repeat(20),
            name: "Release".into(),
            total_bytes: 10,
            folder: "Rel".into(),
            torrent_file: "x.torrent".into(),
            added_unix: 1,
            uploaded_total: 5,
            paused: false,
            kind: Kind::Intake,
            only_files: Some(vec![1]),
            queue_pos: 2,
            ratio_limit: Some(0.5),
            downloaded_total: 10,
            finished_unix: Some(4),
            first_copy_unix: None,
            pause_reason: None,
            magnet: None,
        };
        s.seeds.push(seed);
        s.save().unwrap();
        let s2 = Store::load(path).unwrap();
        assert_eq!(s2.seeds.len(), 1);
        assert_eq!(s2.seeds[0].uploaded_total, 5);
        assert_eq!(s2.seeds[0].kind, Kind::Intake);
        assert_eq!(s2.seeds[0].only_files, Some(vec![1]));
        assert_eq!(s2.seeds[0].ratio_limit, Some(0.5));
    }

    #[test]
    fn legacy_store_is_air_with_manual_pause() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("seeds.json");
        std::fs::write(&path, r#"{"seeds":[{"info_hash":"abcd","name":"Release","total_bytes":10,"folder":"Rel","torrent_file":"x.torrent","added_unix":1,"uploaded_total":5,"paused":true}]}"#).unwrap();
        let s = Store::load(path.clone()).unwrap();
        assert_eq!(s.seeds[0].kind, Kind::Air);
        assert_eq!(s.seeds[0].pause_reason, Some(PauseReason::Manual));
        assert_eq!(s.settings, EngineSettings::default());
        assert!(s.upload_limit_unset, "an old file has no upload limit yet");
        assert_eq!(s.seeds[0].name, "Release");
        s.save().unwrap();
        let s2 = Store::load(path).unwrap();
        assert_eq!(s2.seeds.len(), 1);
        assert_eq!(s2.seeds[0].uploaded_total, 5);
        // Saved once, "no limit" is an explicit choice that config.toml no longer overrides.
        assert!(!s2.upload_limit_unset);
        assert_eq!(s2.settings.upload_limit_kib, None);
    }

    #[test]
    fn older_network_settings_keep_air_overrides_and_default_intake() {
        let settings: EngineSettings = serde_json::from_str(r#"{"dht":true,"utp":false}"#).unwrap();
        assert_eq!((settings.dht, settings.utp), (Some(true), Some(false)));
        assert!(settings.intake_dht && settings.intake_lsd && settings.intake_upnp);
        assert!(!settings.intake_utp);
    }
}
