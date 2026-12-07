//! The live window's Windows tray and visibility controls.

use std::sync::atomic::{AtomicBool, Ordering};

pub enum WindowAction {
    Show,
    SettingsChanged,
    Quit,
}

static STARTS_MINIMIZED: AtomicBool = AtomicBool::new(false);

pub fn set_starts_minimized(minimized: bool) {
    STARTS_MINIMIZED.store(minimized, Ordering::Relaxed);
}

pub fn starts_minimized() -> bool {
    STARTS_MINIMIZED.load(Ordering::Relaxed)
}

#[cfg(windows)]
mod imp {
    use std::{io::Cursor, sync::Arc};

    use async_channel::Sender;
    use bolttorrent_services::Services;
    use tokio::runtime::Handle;
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsWindowVisible, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWMINNOACTIVE, ShowWindow,
    };

    use super::WindowAction;
    use crate::sys;

    const ID: &str = "bolttorrent";
    const SHOW: &str = "bolttorrent-show";
    const PAUSE: &str = "bolttorrent-pause";
    const RESUME: &str = "bolttorrent-resume";
    const QUIT: &str = "bolttorrent-quit";

    #[derive(Default)]
    pub struct Tray {
        icon: Option<TrayIcon>,
        handlers_installed: bool,
    }

    impl Tray {
        pub fn active(&self) -> bool {
            self.icon.is_some()
        }

        /// Called on the GPUI thread: the tray's hidden window uses its Win32 message loop.
        pub fn sync(
            &mut self,
            services: &Services,
            offscreen: bool,
            win_tx: &Sender<WindowAction>,
            rt: &Handle,
        ) {
            if offscreen {
                return;
            }
            if services.app_settings().tray {
                if self.icon.is_none() {
                    if !self.handlers_installed {
                        install_handlers(services.clone(), win_tx.clone(), rt.clone());
                        self.handlers_installed = true;
                    }
                    match build() {
                        Ok(icon) => self.icon = Some(icon),
                        Err(e) => tracing::warn!("Could not show the tray icon: {e:#}"),
                    }
                }
            } else if self.icon.take().is_some() {
                let _ = win_tx.try_send(WindowAction::Show);
            }
        }
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            if self.handlers_installed {
                MenuEvent::set_event_handler(None);
            }
        }
    }

    fn icon() -> anyhow::Result<Icon> {
        // The bundled ICO contains a PNG at each size. Use its 32×32 BoltTorrent mark.
        let ico = include_bytes!("../../bolttorrent_app/icons/icon.ico");
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        let entry = ico[6..6 + count * 16]
            .as_chunks::<16>()
            .0
            .iter()
            .find(|entry| entry[..2] == [32, 32])
            .ok_or_else(|| anyhow::anyhow!("The BoltTorrent icon has no 32×32 image"))?;
        let len = u32::from_le_bytes(entry[8..12].try_into()?) as usize;
        let start = u32::from_le_bytes(entry[12..16].try_into()?) as usize;
        let mut reader = png::Decoder::new(Cursor::new(&ico[start..start + len])).read_info()?;
        let size = reader
            .output_buffer_size()
            .ok_or_else(|| anyhow::anyhow!("The BoltTorrent icon is too large"))?;
        let mut rgba = vec![0; size];
        let frame = reader.next_frame(&mut rgba)?;
        anyhow::ensure!(
            frame.color_type == png::ColorType::Rgba && frame.bit_depth == png::BitDepth::Eight,
            "The BoltTorrent icon is not 8-bit RGBA"
        );
        rgba.truncate(frame.buffer_size());
        Ok(Icon::from_rgba(rgba, frame.width, frame.height)?)
    }

    fn build() -> anyhow::Result<TrayIcon> {
        let show = MenuItem::with_id(SHOW, "Show BoltTorrent", true, None);
        let pause = MenuItem::with_id(PAUSE, "Pause all", true, None);
        let resume = MenuItem::with_id(RESUME, "Resume all", true, None);
        let line = PredefinedMenuItem::separator();
        let quit = MenuItem::with_id(QUIT, "Quit", true, None);
        let menu = Menu::with_items(&[&show, &pause, &resume, &line, &quit])?;
        Ok(TrayIconBuilder::new()
            .with_id(ID)
            .with_tooltip("BoltTorrent")
            .with_icon(icon()?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?)
    }

    fn install_handlers(services: Services, win_tx: Sender<WindowAction>, rt: Handle) {
        let tray_tx = win_tx.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                id,
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
                && id.as_ref() == ID
            {
                let _ = tray_tx.try_send(WindowAction::Show);
            }
        }));
        MenuEvent::set_event_handler(Some(Arc::new(move |event| match event.id().as_ref() {
            SHOW => {
                let _ = win_tx.try_send(WindowAction::Show);
            }
            QUIT => {
                let _ = win_tx.try_send(WindowAction::Quit);
            }
            PAUSE | RESUME => {
                let pause = event.id().as_ref() == PAUSE;
                let services = services.clone();
                rt.spawn(async move {
                    if pause {
                        services.pause_all().await;
                    } else {
                        services.resume_all().await;
                    }
                });
            }
            _ => {}
        })));
    }

    pub fn show_window() {
        if let Some(window) = sys::own_window() {
            unsafe {
                if IsIconic(window) != 0 {
                    ShowWindow(window, SW_RESTORE);
                } else if IsWindowVisible(window) == 0 {
                    ShowWindow(window, SW_SHOW);
                }
            }
        }
    }

    pub fn hide_window() {
        if let Some(window) = sys::own_window() {
            unsafe { ShowWindow(window, SW_HIDE) };
        }
    }

    pub fn minimize_window() {
        if let Some(window) = sys::own_window() {
            unsafe { ShowWindow(window, SW_SHOWMINNOACTIVE) };
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use async_channel::Sender;
    use bolttorrent_services::Services;
    use tokio::runtime::Handle;

    use super::WindowAction;

    #[derive(Default)]
    pub struct Tray {}

    impl Tray {
        pub fn active(&self) -> bool {
            false
        }

        pub fn sync(&mut self, _: &Services, _: bool, _: &Sender<WindowAction>, _: &Handle) {}
    }

    pub fn show_window() {}
    pub fn hide_window() {}
    pub fn minimize_window() {}
}

pub use imp::*;

impl gpui_kit::Global for Tray {}
