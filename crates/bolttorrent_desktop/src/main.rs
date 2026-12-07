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
mod views;

use std::{sync::Arc, time::Duration};

use api::{
    Backend,
    demo::{DemoBackend, DemoOptions},
};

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
    if !args.demo {
        sys::attach_console();
        eprintln!(
            "bolttorrent-gpui: this window is not connected to the engine yet (that is phase 3 of \
             the GPUI port).\nRun it with --demo to see it on made-up data; bolttorrent.exe is the \
             window that seeds."
        );
        std::process::exit(2);
    }
    if args.shot.is_some() || args.offscreen {
        // Checks print what they did.
        sys::attach_console();
    }

    let mut prefs = prefs::Prefs::load();
    // `--lang` and `--theme` are for this run: the saved choice changes only in Settings.
    if let Some(l) = args.lang {
        prefs.lang = l;
    }
    if let Some(t) = args.theme {
        prefs.theme = t;
    }
    i18n::set_lang(prefs.lang);

    let backend: Arc<dyn Backend> = DemoBackend::start(DemoOptions {
        scenario: args.scenario,
        reach_none: args.reach_none,
        theme: prefs.theme,
    });
    let code = app::run(
        backend,
        app::RunOptions {
            prefs,
            start: args.start,
            offscreen: args.offscreen,
            size: args.size.unwrap_or(theme::size::WINDOW_DEFAULT),
            shot: args.shot,
            shot_delay: Duration::from_millis(args.shot_delay_ms),
        },
    );
    std::process::exit(code);
}
