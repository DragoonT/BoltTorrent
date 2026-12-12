//! The live window's Windows tray and visibility controls.

pub enum WindowAction {
    Show,
    ToggleMini,
    Do(crate::shell::Task),
    #[cfg(windows)]
    TaskbarCreated,
    SettingsChanged,
    Quit,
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
        IsIconic, IsWindowVisible, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWMINNOACTIVE,
        SetForegroundWindow, ShowWindow,
    };

    use super::WindowAction;
    use crate::{i18n::L, sys};

    const ID: &str = "bolttorrent";
    const SHOW: &str = "bolttorrent-show";
    const MINI: &str = "bolttorrent-mini";
    const PAUSE: &str = "bolttorrent-pause";
    const RESUME: &str = "bolttorrent-resume";
    const QUIT: &str = "bolttorrent-quit";

    #[derive(Default)]
    pub struct Tray {
        icon: Option<TrayIcon>,
        mini: Option<MenuItem>,
        handlers_installed: bool,
    }

    impl Tray {
        pub fn active(&self) -> bool {
            self.icon.is_some()
        }

        pub fn sync_language(&self) {
            if let Some(item) = &self.mini {
                item.set_text(L("Mini window", "Мини-окно"));
            }
        }

        /// The icon's tooltip says when the window is locked.
        pub fn set_locked(&self, locked: bool) {
            if let Some(icon) = &self.icon {
                let tip = if locked {
                    L("BoltTorrent — locked", "BoltTorrent — заблокирован")
                } else {
                    "BoltTorrent"
                };
                let _ = icon.set_tooltip(Some(tip));
            }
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
                        Ok((icon, mini)) => {
                            self.icon = Some(icon);
                            self.mini = Some(mini);
                        }
                        Err(e) => tracing::warn!("Could not show the tray icon: {e:#}"),
                    }
                }
            } else if self.icon.take().is_some() {
                self.mini = None;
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
        let mut reader = png::Decoder::new(Cursor::new(bolttorrent_services::ICON_PNG)).read_info()?;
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

    fn build() -> anyhow::Result<(TrayIcon, MenuItem)> {
        let show = MenuItem::with_id(SHOW, "Show BoltTorrent", true, None);
        let mini = MenuItem::with_id(MINI, L("Mini window", "Мини-окно"), true, None);
        let pause = MenuItem::with_id(PAUSE, "Pause all", true, None);
        let resume = MenuItem::with_id(RESUME, "Resume all", true, None);
        let line = PredefinedMenuItem::separator();
        let quit = MenuItem::with_id(QUIT, "Quit", true, None);
        let menu = Menu::with_items(&[&show, &mini, &pause, &resume, &line, &quit])?;
        let icon = TrayIconBuilder::new()
            .with_id(ID)
            .with_tooltip("BoltTorrent")
            .with_icon(icon()?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;
        Ok((icon, mini))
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
            MINI => {
                let _ = win_tx.try_send(WindowAction::ToggleMini);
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
                SetForegroundWindow(window);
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

        pub fn sync_language(&self) {}

        pub fn set_locked(&self, _: bool) {}
    }

    pub fn show_window() {}
    pub fn hide_window() {}
    pub fn minimize_window() {}
}

pub use imp::*;

impl gpui_kit::Global for Tray {}
