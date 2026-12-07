//! bolttorrent-gpui: BoltTorrent's window on GPUI + GPUI Kit, the port of the React window in `ui/`
//! (plan: docs/internal/gpui-port.md). At the switch it becomes bolttorrent.exe.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
// The foundation of the port: the engine API, the model and the helpers are complete, the views
// that use most of them come next. Remove this once the views are ported.
#![allow(dead_code)]

mod api;
mod app;
mod cli;
mod format;
mod i18n;
mod model;
mod prefs;
mod present;
mod sys;
mod theme;
mod tray;
mod views;

use std::{ffi::OsString, path::Path, sync::Arc, time::Duration};

use bolttorrent_core::{Config, Engine, SystemProbe};
use bolttorrent_services::{Logging, Services};

use api::{
    demo::{DemoBackend, DemoOptions},
    live::LiveBackend,
};
use tray::WindowAction;

fn main() {
    let args = match cli::parse(std::env::args_os()) {
        Ok(a) => a,
        Err(e) => {
            sys::attach_console();
            eprintln!("{e}\n\n{}", cli::HELP);
            std::process::exit(2);
        }
    };
    if args.help {
        sys::attach_console();
        println!("{}", cli::HELP);
        return;
    }
    if args.shot.is_some() || args.offscreen {
        // Checks print what they did.
        sys::attach_console();
    }

    let offscreen = args.offscreen;
    let code = if args.demo {
        let (scenario, reach_none) = (args.scenario, args.reach_none);
        let options = run_options(args);
        let backend = DemoBackend::start(DemoOptions {
            scenario,
            reach_none,
            theme: options.prefs.theme,
        });
        app::run(backend, options)
    } else {
        match run_live(args) {
            Ok(code) => code,
            Err(e) => {
                if offscreen {
                    eprintln!("{e:#}");
                } else {
                    sys::fatal(&format!("{e:#}"));
                }
                1
            }
        }
    };
    std::process::exit(code);
}

fn run_options(args: cli::Args) -> app::RunOptions {
    let mut prefs = prefs::Prefs::load();
    // `--lang` and `--theme` are for this run: the saved choice changes only in Settings.
    if let Some(l) = args.lang {
        prefs.lang = l;
    }
    if let Some(t) = args.theme {
        prefs.theme = t;
    }
    i18n::set_lang(prefs.lang);

    app::RunOptions {
        prefs,
        start: args.start,
        offscreen: args.offscreen,
        size: args.size.unwrap_or(theme::size::WINDOW_DEFAULT),
        shot: args.shot,
        shot_delay: Duration::from_millis(args.shot_delay_ms),
        live: None,
    }
}

fn run_live(mut args: cli::Args) -> anyhow::Result<i32> {
    let config_path = args
        .config
        .take()
        .unwrap_or_else(|| Config::default_dir().join("config.toml"));
    let cfg = Config::load_or_create(&config_path)?;
    let data_dir = cfg.data_dir();
    let items = items_of(std::mem::take(&mut args.items), &std::env::current_dir()?);
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .thread_name("bolttorrent-rt")
        .enable_all()
        .build()?;
    #[cfg(windows)]
    let Some(server) = rt.block_on(sys::LaunchServer::claim_or_forward(&data_dir, &items))? else {
        return Ok(0);
    };
    // The classic/Tauri windows use this lock for the same seed list.
    anyhow::ensure!(
        bolttorrent_services::sys::single_instance(&data_dir.to_string_lossy()),
        "BoltTorrent is already using this data folder: {}",
        data_dir.display()
    );

    let logging = Logging::install(&bolttorrent_services::saved_log_level(&data_dir));
    tracing::info!(
        "BoltTorrent {}, data folder: {}",
        env!("CARGO_PKG_VERSION"),
        data_dir.display()
    );
    let handle = rt.handle();
    let probe = Arc::new(SystemProbe::new(cfg.interface.clone()));
    let engine = Arc::new(Engine::start(cfg, probe, handle.clone())?);
    let offscreen = args.offscreen;
    let services = Services::new(engine, handle.clone(), &config_path, logging, offscreen);
    let (win_tx, win_rx) = async_channel::unbounded::<WindowAction>();
    let backend = LiveBackend::new(services.clone(), handle.clone(), win_tx.clone());

    let result = (|| {
        rt.block_on(services.start())?;
        // The backend queues this event until AppModel has loaded its first snapshot.
        services.open_items(items);
        #[cfg(windows)]
        let listener = server.listen(handle, {
            let services = services.clone();
            let win_tx = win_tx.clone();
            move |items| {
                services.open_items(items);
                if !offscreen {
                    let _ = win_tx.try_send(WindowAction::Show);
                }
            }
        })?;
        tray::set_starts_minimized(
            cfg!(windows)
                && !offscreen
                && (args.minimized || services.app_settings().start_minimized),
        );
        let mut options = run_options(args);
        options.live = Some(app::LiveRun {
            services: services.clone(),
            rt: handle.clone(),
            win_tx,
            win_rx,
        });
        let code = app::run(backend, options);
        #[cfg(windows)]
        {
            listener.abort();
            let _ = rt.block_on(listener);
        }
        Ok(code)
    })();
    rt.block_on(services.shutdown());
    result
}

fn items_of(items: Vec<OsString>, cwd: &Path) -> Vec<String> {
    items
        .into_iter()
        .map(|item| {
            let path = Path::new(&item);
            let text = item.to_string_lossy();
            let lower = text.to_ascii_lowercase();
            if path.is_absolute()
                || lower.starts_with("magnet:")
                || lower.starts_with("http://")
                || lower.starts_with("https://")
            {
                text.into_owned()
            } else {
                cwd.join(path).to_string_lossy().into_owned()
            }
        })
        .collect()
}
