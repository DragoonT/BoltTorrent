//! How a download fetches and stores its data (qBittorrent parity, Intake only): piece order,
//! renamed files and folders, and the disk options. Straight through to the engine.

use std::{collections::BTreeMap, path::PathBuf};

use anyhow::Result;

use crate::Services;

impl Services {
    pub async fn set_sequential(&self, hash: &str, on: bool) -> Result<()> {
        self.state.engine.set_sequential(hash, on).await
    }

    pub async fn set_first_last_pieces(&self, hash: &str, on: bool) -> Result<()> {
        self.state.engine.set_first_last_pieces(hash, on).await
    }

    pub async fn rename_path(&self, hash: &str, from: Vec<String>, new_name: String) -> Result<()> {
        self.state.engine.rename_path(hash, from, new_name).await
    }

    /// New names for many files at once, all or none (`Engine::rename_files`, issue #170).
    pub async fn rename_files(&self, hash: &str, names: BTreeMap<usize, String>) -> Result<()> {
        self.state.engine.rename_files(hash, names).await
    }

    /// The torrent's own names for all of its files again (`Engine::restore_names`).
    pub async fn restore_names(&self, hash: &str) -> Result<()> {
        self.state.engine.restore_names(hash).await
    }

    pub fn has_new_names(&self, hash: &str) -> bool {
        self.state.engine.has_new_names(hash)
    }

    pub async fn set_disk_options(
        &self,
        preallocate: bool,
        incomplete_folder: Option<String>,
        incomplete_ext: bool,
        move_completed_files: bool,
    ) -> Result<()> {
        let folder = incomplete_folder
            .map(|f| f.trim().to_owned())
            .filter(|f| !f.is_empty())
            .map(PathBuf::from);
        self.state
            .engine
            .set_disk_options(preallocate, folder, incomplete_ext, move_completed_files)
            .await
    }

    /// The folder for parts of files left out (`Engine::set_parts_folder`).
    pub async fn set_parts_folder(&self, folder: Option<String>) -> Result<()> {
        let folder = folder.map(|f| f.trim().to_owned()).filter(|f| !f.is_empty());
        self.state.engine.set_parts_folder(folder.map(PathBuf::from)).await
    }

    /// The ending of unfinished files (`Engine::set_incomplete_suffix`).
    pub async fn set_incomplete_suffix(&self, suffix: String) -> Result<()> {
        self.state.engine.set_incomplete_suffix(suffix).await
    }
}
