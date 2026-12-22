//! Linux-specific service integrations (FreeDesktop D-Bus notifications and local secret key).

pub mod toast;

use std::{
    fs::{self, OpenOptions},
    io::Write as _,
    os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _},
    sync::OnceLock,
};

use anyhow::Context as _;
use rand::Rng as _;

/// A 32-byte key stored with owner-only (`0600`) permissions in BoltTorrent's data directory,
/// used to encrypt saved passwords with AES-256-GCM.
pub fn secret_key() -> anyhow::Result<[u8; 32]> {
    static KEY: OnceLock<[u8; 32]> = OnceLock::new();
    if let Some(key) = KEY.get() {
        return Ok(*key);
    }
    let dir = bolttorrent_core::Config::default_dir();
    fs::create_dir_all(&dir)
        .with_context(|| format!("Could not create {}", dir.display()))?;
    let path = dir.join(".secret-key");
    let key = match fs::read(&path) {
        Ok(bytes) if bytes.len() == 32 => {
            let mut arr = [0u8; 32];
            arr.copy_from_slice(&bytes);
            arr
        }
        _ => {
            let mut arr = [0u8; 32];
            rand::rng().fill_bytes(&mut arr);
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&path)
                .with_context(|| format!("Could not create {}", path.display()))?;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
            file.write_all(&arr)
                .with_context(|| format!("Could not write {}", path.display()))?;
            arr
        }
    };
    let _ = KEY.set(key);
    Ok(*KEY.get().unwrap_or(&key))
}
