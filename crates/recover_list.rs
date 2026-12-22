//! The startup question about a damaged list, shared by both windows. Always default to leaving
//! files alone.
use bolttorrent_core::{AddingSettings, AdapterProbe, Config, Engine, store::recovery::Recovery};
#[cfg(any(windows, target_os = "macos"))]
use bolttorrent_lang::L;
use bolttorrent_lang::Lang;
use std::sync::Arc;

pub fn start(
    cfg: Config,
    probe: Arc<dyn AdapterProbe>,
    handle: tokio::runtime::Handle,
    interactive: bool,
    lang: Option<Lang>,
) -> anyhow::Result<Option<Engine>> {
    let new = !cfg.data_dir().join("seeds.json").exists();
    let error = match Engine::start(cfg.clone(), probe.clone(), handle.clone()) {
        Ok(engine) => {
            if new {
                // Not saved, it stays as in an old list, and the settings say so.
                let _ = handle.block_on(engine.set_adding(AddingSettings::of_new_list()));
            }
            return Ok(Some(engine));
        }
        Err(e) if !interactive || !cfg!(any(windows, target_os = "macos")) => return Err(e),
        Err(e) => e,
    };
    let root = cfg.data_dir();
    let Some(offer) = Recovery::inspect(&root).map_err(|e| anyhow::anyhow!("{error:#}\n{e:#}"))?
    else {
        return Err(error);
    };
    let lang = lang.unwrap_or_else(|| {
        let saved = std::fs::read(root.join("window.json")).ok();
        let saved = saved.and_then(|s| serde_json::from_slice::<serde_json::Value>(&s).ok());
        saved.and_then(|s| Lang::parse(s["lang"].as_str()?)).unwrap_or_default()
    });
    if !bolttorrent_lang::speaking(lang, || confirm(&offer.message())) {
        return Ok(None);
    }
    offer.restore()?;
    Engine::start(cfg, probe, handle).map(Some)
}

#[cfg(windows)]
fn confirm(message: &str) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_YESNO, MessageBoxW,
    };
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let title = wide(L("BoltTorrent — Recover torrent list", "BoltTorrent — Восстановление списка"));
    let body = wide(message);
    // SAFETY: the two strings stay nul-terminated and live until the modal call returns.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
        ) == IDYES
    }
}

#[cfg(target_os = "macos")]
fn confirm(message: &str) -> bool {
    use bolttorrent_services::mac::{Alert, alert};
    let title = L("Recover the torrent list?", "Восстановить список раздач?");
    let (leave, go) = (L("Leave it", "Не трогать"), L("Recover", "Восстановить"));
    alert(Alert::Caution, title, message, leave, Some(go))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn confirm(_: &str) -> bool {
    false
}
