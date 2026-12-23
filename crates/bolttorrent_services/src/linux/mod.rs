//! Linux-specific service integrations (FreeDesktop D-Bus notifications and local secret key).

pub mod toast;

use std::{
    fs::{self, OpenOptions},
    io::{self, Write as _},
    os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _},
    path::Path,
    sync::OnceLock,
};

use anyhow::{Context as _, bail};
use rand::Rng as _;

/// A 32-byte key stored with owner-only (`0600`) permissions in BoltTorrent's data directory,
/// used to encrypt saved passwords with AES-256-GCM.
pub fn secret_key() -> anyhow::Result<[u8; 32]> {
    static KEY: OnceLock<[u8; 32]> = OnceLock::new();
    if let Some(key) = KEY.get() {
        return Ok(*key);
    }
    let dir = bolttorrent_core::Config::default_dir();
    let key = load_or_create_key(&dir)?;
    let _ = KEY.set(key);
    Ok(*KEY.get().unwrap_or(&key))
}

fn load_or_create_key(dir: &Path) -> anyhow::Result<[u8; 32]> {
    fs::create_dir_all(dir)
        .with_context(|| format!("Could not create {}", dir.display()))?;
    let path = dir.join(".secret-key");
    match fs::read(&path) {
        Ok(bytes) => {
            let Ok(arr): Result<[u8; 32], _> = bytes.try_into() else {
                bail!(
                    "Secret key at {} is damaged (expected 32 bytes); refusing to overwrite",
                    path.display()
                );
            };
            // Enforce owner-only permissions on an existing key file.
            if let Ok(meta) = fs::metadata(&path)
                && meta.permissions().mode() & 0o777 != 0o600
            {
                let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
            }
            Ok(arr)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let mut arr = [0u8; 32];
            rand::rng().fill_bytes(&mut arr);
            let nonce: u64 = rand::rng().next_u64();
            let tmp = dir.join(format!(".secret-key.tmp.{}.{nonce:016x}", std::process::id()));
            let write_result = (|| -> io::Result<()> {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(&tmp)?;
                file.write_all(&arr)?;
                file.sync_all()?;
                fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))?;
                Ok(())
            })();
            if let Err(err) = write_result {
                let _ = fs::remove_file(&tmp);
                return Err(err)
                    .with_context(|| format!("Could not create {}", path.display()));
            }
            // Publish without clobbering a key created concurrently by another thread or process.
            let published = match fs::hard_link(&tmp, &path) {
                Ok(()) => {
                    let _ = fs::remove_file(&tmp);
                    Ok(arr)
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    let _ = fs::remove_file(&tmp);
                    return load_or_create_key(dir);
                }
                Err(_) => {
                    let res = fs::rename(&tmp, &path).map(|()| arr);
                    if res.is_err() {
                        let _ = fs::remove_file(&tmp);
                    }
                    res
                }
            };
            published.with_context(|| format!("Could not create {}", path.display()))
        }
        Err(e) => Err(e).with_context(|| format!("Could not read {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_key_is_created_with_0600_and_never_silently_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let first = load_or_create_key(dir.path()).unwrap();
        let path = dir.path().join(".secret-key");
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(load_or_create_key(dir.path()).unwrap(), first);

        // Relaxing permissions is tightened back to 0600 on read.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(load_or_create_key(dir.path()).unwrap(), first);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );

        // Corrupting the file must fail rather than silently replacing the key.
        fs::write(&path, b"corrupt").unwrap();
        assert!(load_or_create_key(dir.path()).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"corrupt");
    }
}
