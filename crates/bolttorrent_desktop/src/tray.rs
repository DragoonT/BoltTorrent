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
    use std::{
        cell::{Cell, RefCell},
        io::Cursor,
        sync::Arc,
    };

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
        /// The menu's items, renamed when the language changes.
        items: Vec<(MenuItem, fn() -> &'static str)>,
        handlers_installed: bool,
        locked: Cell<bool>,
        /// Down and up, bytes a second, from the last snapshot.
        speeds: Cell<(u64, u64)>,
        /// The tooltip last set, so an unchanged one is not set again every second.
        tip: RefCell<String>,
    }

    // The same words as the taskbar's jump list (`shell::title`).
    fn show_label() -> &'static str {
        L("Show BoltTorrent", "Показать BoltTorrent")
    }
    fn mini_label() -> &'static str {
        L("Mini window", "Мини-окно")
    }
    fn pause_label() -> &'static str {
        L("Pause all", "Приостановить все")
    }
    fn resume_label() -> &'static str {
        L("Resume all", "Возобновить все")
    }
    fn quit_label() -> &'static str {
        L("Quit", "Выход")
    }

    impl Tray {
        pub fn active(&self) -> bool {
            self.icon.is_some()
        }

        pub fn sync_language(&self) {
            for (item, label) in &self.items {
                item.set_text(label());
            }
            self.sync_tip();
        }

        /// The icon's tooltip says when the window is locked.
        pub fn set_locked(&self, locked: bool) {
            self.locked.set(locked);
            self.sync_tip();
        }

        /// The icon's tooltip shows the speeds, as qBittorrent's does.
        pub fn set_speeds(&self, down: u64, up: u64) {
            self.speeds.set((down, up));
            self.sync_tip();
        }

        fn sync_tip(&self) {
            let Some(icon) = &self.icon else { return };
            let (down, up) = self.speeds.get();
            let tip = super::tip(self.locked.get(), down, up);
            if *self.tip.borrow() != tip {
                let _ = icon.set_tooltip(Some(&tip));
                *self.tip.borrow_mut() = tip;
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
                        Ok((icon, items)) => {
                            self.icon = Some(icon);
                            self.items = items;
                            self.tip.borrow_mut().clear();
                            self.sync_tip();
                        }
                        Err(e) => tracing::warn!("Could not show the tray icon: {e:#}"),
                    }
                }
            } else if self.icon.take().is_some() {
                self.items.clear();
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

    type Items = Vec<(MenuItem, fn() -> &'static str)>;

    fn build() -> anyhow::Result<(TrayIcon, Items)> {
        let item = |id: &str, label: fn() -> &'static str| MenuItem::with_id(id, label(), true, None);
        let show = item(SHOW, show_label);
        let mini = item(MINI, mini_label);
        let pause = item(PAUSE, pause_label);
        let resume = item(RESUME, resume_label);
        let line = PredefinedMenuItem::separator();
        let quit = item(QUIT, quit_label);
        let menu = Menu::with_items(&[&show, &mini, &pause, &resume, &line, &quit])?;
        let icon = TrayIconBuilder::new()
            .with_id(ID)
            .with_tooltip("BoltTorrent")
            .with_icon(icon()?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()?;
        let items: Items = vec![
            (show, show_label as fn() -> &'static str),
            (mini, mini_label),
            (pause, pause_label),
            (resume, resume_label),
            (quit, quit_label),
        ];
        Ok((icon, items))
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

        pub fn set_speeds(&self, _: u64, _: u64) {}
    }

    pub fn show_window() {}
    pub fn hide_window() {}
    pub fn minimize_window() {}
}

/// The tray icon's tooltip: «BoltTorrent», the speeds when something moves, and the lock.
#[cfg_attr(not(windows), allow(dead_code))]
fn tip(locked: bool, down: u64, up: u64) -> String {
    use crate::i18n::L;
    if locked {
        return L("BoltTorrent — locked", "BoltTorrent — заблокирован").to_owned();
    }
    if down == 0 && up == 0 {
        return "BoltTorrent".to_owned();
    }
    let (d, u) = (crate::format::speed(down), crate::format::speed(up));
    format!(
        "BoltTorrent\n{} {d}\n{} {u}",
        L("Down", "Приём"),
        L("Up", "Отдача")
    )
}

pub use imp::*;

impl gpui_kit::Global for Tray {}

#[cfg(test)]
mod tests {
    #[test]
    fn the_tooltip_shows_speeds_unless_locked() {
        let _lang = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(crate::i18n::Lang::Ru);
        assert_eq!(super::tip(false, 0, 0), "BoltTorrent");
        let t = super::tip(false, 5 << 20, 0);
        assert!(t.starts_with("BoltTorrent\nПриём 5"), "{t}");
        assert!(t.ends_with("Отдача —"), "{t}");
        assert_eq!(super::tip(true, 5 << 20, 1), "BoltTorrent — заблокирован");
        crate::i18n::set_lang(crate::i18n::Lang::En);
    }
}
