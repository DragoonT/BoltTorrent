//! BoltTorrent 2: the Air and Intake window. A Tauri 2 shell around bolttorrent-core; the page is
//! the React app in `ui/` (built into `ui/dist` and embedded in the exe).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod automation;
mod commands;
mod dto;
mod dto2;
mod feed;
mod files;
mod logs;
mod notify;
mod rss;
mod schedule;
mod search;
mod server;
mod state;
mod sys;
#[cfg(test)]
mod testserver;
mod tray;
mod watch;
mod winint;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use bolttorrent_core::{AdapterProbe, Config, Engine, SystemProbe};
use tauri::{Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, window::Color};

use crate::state::AppState;

const HELP: &str =
    "bolttorrent: seed through your VPN adapter in Air and download on the regular network in Intake

  bolttorrent.exe [file.torrent | magnet-link]...
  --config <file>   use a custom config.toml (default: %APPDATA%\\bolttorrent\\config.toml)
  --offscreen       open the window off-screen without focus or a taskbar button
                    (for automated checks)
  --minimized       start minimized, or in the tray when the tray is on
  --help            show this help
";

#[derive(Default)]
struct Args {
    config: Option<PathBuf>,
    offscreen: bool,
    minimized: bool,
    /// .torrent files and magnet links to add.
    items: Vec<String>,
    help: bool,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut out = Args::default();
    let mut it = args.into_iter().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--config" => {
                out.config = Some(PathBuf::from(
                    it.next().ok_or("--config requires a file path")?,
                ))
            }
            "--offscreen" => out.offscreen = true,
            "--minimized" => out.minimized = true,
            "--help" | "-h" | "/?" => out.help = true,
            s if s.starts_with("--") => return Err(format!("Unknown option: {s}")),
            _ => out.items.push(a),
        }
    }
    Ok(out)
}

/// What a second launch passes on: the files and links, not the keys. Relative paths are
/// resolved against the folder that launch was started in, not ours.
fn items_of(args: &[String], cwd: &Path) -> Vec<String> {
    parse(args.iter().cloned())
        .map(|a| a.items)
        .unwrap_or_default()
        .into_iter()
        .map(|item| {
            let path = Path::new(&item);
            if item.starts_with("magnet:") || path.is_absolute() {
                item
            } else {
                cwd.join(path).display().to_string()
            }
        })
        .collect()
}

/// Tells the user why BoltTorrent cannot start. A background check must not put a message box on
/// the screen, so there it goes to stderr only.
fn report(text: &str) {
    if std::env::args().any(|a| a == "--offscreen") {
        eprintln!("{text}");
    } else {
        sys::fatal(text);
    }
}

fn main() {
    if let Err(e) = run() {
        report(&format!("{e:#}"));
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let args = parse(std::env::args()).map_err(|e| anyhow::anyhow!("{e}\n\n{HELP}"))?;
    if args.help {
        report(HELP);
        return Ok(());
    }
    let config_path = args
        .config
        .clone()
        .unwrap_or_else(|| Config::default_dir().join("config.toml"));

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .thread_name("bolttorrent-rt")
        .build()?;
    let handle = rt.handle().clone();
    let offscreen = args.offscreen;
    let minimized = args.minimized;
    let items = args.items;

    let mut builder = tauri::Builder::default();
    // A second launch hands its files over to the running window and quits before anything
    // starts. The plugin knows only the app, not the data folder, so a background check stays
    // out of it: it neither swallows the user's launch nor is swallowed by the user's window.
    // Two engines on one data folder are prevented by the folder lock in `start`.
    if !offscreen {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
            let items = items_of(&argv, Path::new(&cwd));
            if !items.is_empty() {
                let _ = app.emit("open", items);
            }
        }));
    }
    let app = builder
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::history,
            commands::window_shares,
            commands::events,
            commands::daily,
            commands::files,
            commands::haves,
            commands::preview,
            commands::add,
            commands::set_paused,
            commands::recheck,
            commands::remove,
            commands::set_files,
            commands::move_in_queue,
            commands::set_ratio,
            commands::set_speed_mode,
            commands::set_max_active,
            commands::set_default_ratio,
            commands::app_settings,
            commands::set_app_settings,
            commands::free_space,
            commands::pick_torrent,
            commands::pick_folder,
            commands::reveal,
            commands::cancel_after_done,
            commands::ui_ready,
            commands::peers,
            commands::session_stats,
            commands::set_limits,
            commands::set_network,
            commands::set_ports,
            commands::adapters,
            commands::set_intake_adapter,
            commands::set_encryption,
            commands::set_super_seeding,
            commands::add_peers,
            commands::save_torrent,
            commands::save_cached_torrent,
            commands::create_torrent,
            commands::create_progress,
            commands::pick_file,
            commands::pick_save_torrent,
            commands::stream_url,
            commands::open_in_player,
            commands::logs,
            commands::set_torrent_limits,
            commands::set_file_priority,
            commands::trackers,
            commands::add_trackers,
            commands::remove_tracker,
            commands::reannounce,
            commands::move_storage,
            commands::set_seed_limits,
            commands::set_forced,
            commands::set_torrent_meta,
            commands::torrent_info,
            commands::magnet_link,
            commands::set_engine_options,
            commands::set_categories,
            commands::ban_peer,
            commands::unban_peer,
            rss::rss_feeds,
            rss::rss_add_feed,
            rss::rss_remove_feed,
            rss::rss_set_feed,
            rss::rss_refresh,
            rss::rss_items,
            rss::rss_rules,
            rss::rss_set_rules,
            rss::rss_test_rule,
            search::indexers,
            search::set_indexers,
            search::search,
            automation::associations,
            automation::set_associations,
            automation::pause_all,
            automation::resume_all,
        ])
        .setup(move |app| {
            // Tauri turns an error returned here into a panic with no word to the user
            let flags = (offscreen, minimized);
            if let Err(e) = start(app, &config_path, &handle, flags, items.clone()) {
                report(&format!("{e:#}"));
                std::process::exit(1);
            }
            Ok(())
        })
        .build(tauri::generate_context!())?;

    let quit = rt.handle().clone();
    app.run(move |app, event| {
        if let RunEvent::Exit = event {
            // close the session cleanly: saves the list and stops announcing
            if let Some(state) = app.try_state::<Arc<AppState>>() {
                quit.block_on(state.engine.shutdown());
            }
        }
    });
    Ok(())
}

/// Turns the local API on or off to match the settings (also after a port change).
pub async fn sync_api(state: Arc<AppState>) -> anyhow::Result<()> {
    // one change at a time, and the settings are read under the lock: a later "off" always wins
    let _turn = state.api_lock.lock().await;
    let (on, port) = {
        let s = state.settings.lock();
        (s.api_enabled, s.api_port)
    };
    let old = state.api_task.lock().take();
    if let Some(task) = old {
        task.abort();
        // let the old listener close before the port is taken again
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    }
    if on {
        let token = state
            .streams
            .lock()
            .as_ref()
            .map(|s| s.token.clone())
            .unwrap_or_else(server::token);
        let task = server::start_api(state.clone(), port, token).await?;
        *state.api_task.lock() = Some(task);
        tracing::info!("Local API: http://127.0.0.1:{port}/");
    }
    Ok(())
}

/// Opens the engine and the window. Runs inside Tauri's setup.
fn start(
    app: &mut tauri::App,
    config_path: &Path,
    handle: &tokio::runtime::Handle,
    (offscreen, minimized): (bool, bool),
    items: Vec<String>,
) -> anyhow::Result<()> {
    let cfg = Config::load_or_create(config_path)?;
    // the first BoltTorrent window takes the same lock: never two engines on one list
    if !sys::single_instance(&cfg.data_dir().to_string_lossy()) {
        anyhow::bail!(
            "BoltTorrent is already running with these settings (data folder: {}). Close the other BoltTorrent window.",
            cfg.data_dir().display()
        );
    }
    // the log captures everything from here on, at the level the window last chose
    let logging = logs::Logging::install(&state::saved_log_level(&cfg.data_dir()));
    tracing::info!(
        "BoltTorrent {}, data folder: {}",
        env!("CARGO_PKG_VERSION"),
        cfg.data_dir().display()
    );
    let probe: Arc<dyn AdapterProbe> = Arc::new(SystemProbe::new(cfg.interface.clone()));
    let engine = Engine::start(cfg, probe, handle.clone())?;
    let state = Arc::new(AppState::new(
        engine,
        handle.clone(),
        config_path,
        offscreen,
        items,
        logging,
        minimized,
    ));
    app.manage(state.clone());

    // players get files over 127.0.0.1 with a secret in the path
    let token = server::token();
    let (port, _player) = handle.block_on(server::start_player(state.clone(), token.clone()))?;
    *state.streams.lock() = Some(server::Streams { port, token });
    handle.spawn(watch::run(state.clone()));
    if let Err(e) = handle.block_on(sync_api(state.clone())) {
        tracing::warn!("Could not start local API: {e:#}");
    }
    let (app_handle, st) = (app.handle().clone(), state.clone());
    handle.spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let fresh = st.logging.buffer.take_fresh();
            if !fresh.is_empty() {
                let _ = app_handle.emit("log", fresh);
            }
        }
    });

    let mut win = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("BoltTorrent")
        .inner_size(1200.0, 820.0)
        .min_inner_size(980.0, 660.0)
        .decorations(false)
        .shadow(true)
        .visible(false)
        .background_color(Color(17, 20, 23, 255));
    win = if offscreen {
        win.focused(false).skip_taskbar(true)
    } else {
        win.center()
    };
    // offscreen: the window stays hidden until `ui_ready`, which moves it off every screen
    // with a Win32 call before showing it (the builder's position is not reliable that far out)
    let win = win.build()?;
    tray::close_to_tray(&win, state.clone());
    automation::start(app.handle(), &state);

    // a snapshot to the page whenever the engine publishes one (twice a second)
    let app_handle = app.handle().clone();
    handle.spawn(async move {
        let mut rx = state.engine.subscribe();
        loop {
            let snap = rx.borrow_and_update().clone();
            state::watch_after_done(&app_handle, &state, &snap);
            let _ = app_handle.emit("snapshot", commands::snapshot_dto(&state));
            if rx.changed().await.is_err() {
                break;
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        std::iter::once("bolttorrent")
            .chain(v.iter().copied())
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn items_and_keys() {
        let a = parse(args(&[
            "--offscreen",
            "--minimized",
            "C:\\x.torrent",
            "magnet:?xt=urn:btih:abc",
        ]))
        .unwrap();
        assert!(a.offscreen && a.minimized);
        assert_eq!(a.items.len(), 2);
        assert!(parse(args(&["--nope"])).is_err());
        assert!(parse(args(&["--config"])).is_err());
    }

    #[test]
    fn a_second_launch_resolves_its_own_relative_paths() {
        let items = items_of(
            &args(&["--offscreen", "a.torrent", "C:\\b.torrent", "magnet:?xt=1"]),
            Path::new("D:\\dl"),
        );
        assert_eq!(
            items,
            vec!["D:\\dl\\a.torrent", "C:\\b.torrent", "magnet:?xt=1"]
        );
    }
}
