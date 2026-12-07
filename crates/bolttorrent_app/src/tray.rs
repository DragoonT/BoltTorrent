//! The tray icon (Show, Pause all, Resume all, Quit), the close button that hides the window to
//! the tray, and the first showing of the window (normal, minimized or straight to the tray).
//! None of it exists in background checks (`--offscreen`).

use std::sync::{Arc, atomic::Ordering};

use tauri::{
    AppHandle, Manager, WebviewWindow, WindowEvent,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::state::AppState;

const TRAY_ID: &str = "bolttorrent";

pub fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn build(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show BoltTorrent", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause_all", "Pause all", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume_all", "Resume all", true, None::<&str>)?;
    let line = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &pause, &resume, &line, &quit])?;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("BoltTorrent")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_window(app),
            "pause_all" | "resume_all" => {
                let pause = event.id().as_ref() == "pause_all";
                let Some(state) = app.try_state::<Arc<AppState>>() else {
                    return;
                };
                let state = state.inner().clone();
                state.rt.clone().spawn(async move {
                    crate::automation::pause_everything(&state, pause).await;
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Shows or removes the tray icon to match the setting.
pub fn sync(app: &AppHandle, state: &AppState) {
    if state.offscreen {
        return;
    }
    let on = state.settings.lock().tray;
    let present = app.tray_by_id(TRAY_ID).is_some();
    if on && !present {
        if let Err(e) = build(app) {
            tracing::warn!("Could not show the tray icon: {e}");
        }
    } else if !on && present {
        app.remove_tray_by_id(TRAY_ID);
        // the window may be hidden in the tray: without the icon there is no way back to it
        show_window(app);
    }
}

/// With the tray on, the close button hides the window instead of quitting.
pub fn close_to_tray(window: &WebviewWindow, state: Arc<AppState>) {
    let w = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event
            && !state.offscreen
            && state.settings.lock().tray
            && w.app_handle().tray_by_id(TRAY_ID).is_some()
        {
            api.prevent_close();
            let _ = w.hide();
        }
    });
}

/// The window's first showing once the page is ready: normal and focused; or, when started
/// minimized, left in the tray (tray on) or minimized on the taskbar without focus.
pub fn first_show(window: &WebviewWindow, state: &AppState) {
    let first = !state.shown_once.swap(true, Ordering::SeqCst);
    let minimized = first && (state.start_minimized || state.settings.lock().start_minimized);
    if !minimized {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let in_tray = state.settings.lock().tray && window.app_handle().tray_by_id(TRAY_ID).is_some();
    if !in_tray {
        // minimizing may already put the hidden window on the taskbar; show it only if not
        let _ = window.minimize();
        if !window.is_visible().unwrap_or(false) {
            let _ = window.show();
        }
    }
    tracing::info!("Started minimized");
}
