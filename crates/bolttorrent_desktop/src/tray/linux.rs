//! Linux system tray icon over D-Bus StatusNotifierItem (`ksni`), compatible with
//! Hyprland / Omarchy / QuickShell, Waybar, KDE, and GNOME AppIndicator Support (ext 615).

use std::{
    cell::{Cell, RefCell},
    io::Cursor,
};

use async_channel::Sender;
use bolttorrent_services::Services;
use ksni::{
    Category, Icon, MenuItem, ToolTip,
    blocking::{Handle, TrayMethods as _},
    menu::{CheckmarkItem, StandardItem},
};

use super::{Entry, MenuState, WindowAction, entries};
use crate::api::Snapshot;

const ID: &str = "bolttorrent";

/// The tray icon PNGs at multiple sizes so SNI hosts pick the sharpest match for the bar DPI.
const ICONS: [&[u8]; 4] = [
    include_bytes!("../../icons/tray-16.png"),
    include_bytes!("../../icons/tray-20.png"),
    include_bytes!("../../icons/tray-24.png"),
    include_bytes!("../../icons/tray-32.png"),
];

struct SniTray {
    win_tx: Sender<WindowAction>,
    icons: Vec<Icon>,
    tooltip: String,
    lines: Vec<Entry>,
}

impl ksni::Tray for SniTray {
    fn id(&self) -> String {
        ID.to_owned()
    }

    fn category(&self) -> Category {
        Category::ApplicationStatus
    }

    fn title(&self) -> String {
        "BoltTorrent".to_owned()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        self.icons.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "BoltTorrent".to_owned(),
            description: self.tooltip.clone(),
            ..Default::default()
        }
    }

    /// Left-click on QuickShell / Waybar / KDE brings up the main window (qBittorrent convention).
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.win_tx.try_send(WindowAction::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        build_menu(&self.lines)
    }
}

fn build_menu(lines: &[Entry]) -> Vec<MenuItem<SniTray>> {
    lines
        .iter()
        .map(|line| match line {
            Entry::Item(command, label) => {
                let action = command.clone().action();
                MenuItem::Standard(StandardItem {
                    label: unescape_label(label),
                    activate: Box::new(move |this: &mut SniTray| {
                        let _ = this.win_tx.try_send(action.clone());
                    }),
                    ..Default::default()
                })
            }
            Entry::Check(command, label, on) => {
                let action = command.clone().action();
                MenuItem::Checkmark(CheckmarkItem {
                    label: unescape_label(label),
                    enabled: on.is_some(),
                    checked: *on == Some(true),
                    activate: Box::new(move |this: &mut SniTray| {
                        let _ = this.win_tx.try_send(action.clone());
                    }),
                    ..Default::default()
                })
            }
            Entry::Note(label) | Entry::Off(label) => MenuItem::Standard(StandardItem {
                label: unescape_label(label),
                enabled: false,
                ..Default::default()
            }),
            Entry::Line => MenuItem::Separator,
        })
        .collect()
}

/// Undoes Windows's `&&` mnemonic escaping so DBusMenu displays `&` literally.
fn unescape_label(label: &str) -> String {
    label.replace("&&", "&")
}

/// Decodes a PNG into an SNI network-byte-order ARGB32 icon.
fn decode_icon(png: &[u8]) -> anyhow::Result<Icon> {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info()?;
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
    let data = rgba_to_argb(&rgba);
    Ok(Icon {
        width: i32::try_from(frame.width)?,
        height: i32::try_from(frame.height)?,
        data,
    })
}

fn rgba_to_argb(rgba: &[u8]) -> Vec<u8> {
    let mut argb = Vec::with_capacity(rgba.len());
    for px in rgba.as_chunks::<4>().0 {
        argb.extend_from_slice(&[px[3], px[0], px[1], px[2]]);
    }
    argb
}

fn load_icons() -> Vec<Icon> {
    ICONS
        .into_iter()
        .filter_map(|png| match decode_icon(png) {
            Ok(icon) => Some(icon),
            Err(e) => {
                tracing::warn!("Could not decode Linux tray icon: {e:#}");
                None
            }
        })
        .collect()
}

#[derive(Default)]
pub struct Tray {
    handle: Option<Handle<SniTray>>,
    close_to_tray: bool,
    locked: Cell<bool>,
    speeds: Cell<(u64, u64)>,
    startup: RefCell<Option<crate::api::Startup>>,
    tip: RefCell<String>,
    state: RefCell<MenuState>,
    shown: RefCell<Vec<Entry>>,
}

impl Tray {
    /// True when the tray icon is live and "Close to the tray" is enabled in Settings.
    pub fn active(&self) -> bool {
        self.handle.is_some() && self.close_to_tray
    }

    pub fn sync_language(&self) {
        self.sync_menu();
        self.sync_tip();
    }

    pub fn set_locked(&self, locked: bool) {
        self.locked.set(locked);
        self.sync_menu();
        self.sync_tip();
    }

    pub fn set_snapshot(&self, s: &Snapshot) {
        let update = self.state.borrow_mut().update.take();
        *self.state.borrow_mut() = MenuState {
            update,
            ..MenuState::of(s)
        };
        self.sync_menu();
        if *self.startup.borrow() != s.startup {
            *self.startup.borrow_mut() = s.startup.clone();
            self.sync_tip();
        }
    }

    pub fn set_update(&self, version: Option<String>) {
        self.state.borrow_mut().update = version;
        self.sync_menu();
    }

    pub fn set_speeds(&self, down: u64, up: u64) {
        self.speeds.set((down, up));
        self.sync_tip();
    }

    fn sync_menu(&self) {
        let Some(handle) = &self.handle else { return };
        let want = entries(&self.state.borrow(), self.locked.get());
        if *self.shown.borrow() == want {
            return;
        }
        let lines = want.clone();
        handle.update(move |tray| {
            tray.lines = lines;
        });
        *self.shown.borrow_mut() = want;
    }

    fn sync_tip(&self) {
        let Some(handle) = &self.handle else { return };
        let (down, up) = self.speeds.get();
        let tip = super::tip(self.locked.get(), down, up, self.startup.borrow().as_ref());
        if *self.tip.borrow() == tip {
            return;
        }
        let next = tip.clone();
        handle.update(move |tray| {
            tray.tooltip = next;
        });
        *self.tip.borrow_mut() = tip;
    }

    pub fn sync(
        &mut self,
        services: &Services,
        offscreen: bool,
        win_tx: &Sender<WindowAction>,
    ) {
        if offscreen {
            return;
        }
        let was_close_to_tray = self.close_to_tray;
        self.close_to_tray = services.app_settings().tray;
        if self.handle.is_none() {
            let want = entries(&self.state.borrow(), self.locked.get());
            let (down, up) = self.speeds.get();
            let tip = super::tip(self.locked.get(), down, up, self.startup.borrow().as_ref());
            let sni = SniTray {
                win_tx: win_tx.clone(),
                icons: load_icons(),
                tooltip: tip.clone(),
                lines: want.clone(),
            };
            match sni.assume_sni_available(true).spawn() {
                Ok(handle) => {
                    self.handle = Some(handle);
                    *self.shown.borrow_mut() = want;
                    *self.tip.borrow_mut() = tip;
                }
                Err(e) => tracing::warn!("Could not start the Linux tray icon: {e}"),
            }
        }
        if was_close_to_tray && !self.close_to_tray {
            let _ = win_tx.try_send(WindowAction::Show);
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.shutdown();
        }
    }
}

pub fn show_window() {}
pub fn hide_window() {}
pub fn minimize_window() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_rgba_to_argb_big_endian() {
        let rgba = [0x11, 0x22, 0x33, 0xFF, 0xAA, 0xBB, 0xCC, 0x80];
        assert_eq!(
            rgba_to_argb(&rgba),
            vec![0xFF, 0x11, 0x22, 0x33, 0x80, 0xAA, 0xBB, 0xCC]
        );
    }

    #[test]
    fn decodes_all_embedded_tray_icons() {
        let icons = load_icons();
        assert_eq!(icons.len(), ICONS.len());
        for icon in icons {
            assert!(icon.width > 0 && icon.height > 0);
            assert_eq!(icon.data.len(), (icon.width * icon.height * 4) as usize);
        }
    }

    #[test]
    fn builds_dbus_menu_and_unescapes_ampersands() {
        let state = MenuState {
            quiet: Some(true),
            finished: vec![("abc".into(), "Tom & Jerry".into())],
            ..MenuState::default()
        };
        let lines = entries(&state, false);
        let items = build_menu(&lines);
        assert_eq!(items.len(), lines.len());
        let has_folder = items.iter().any(|item| {
            matches!(item, MenuItem::Standard(s) if s.label == "Tom & Jerry")
        });
        assert!(has_folder, "finished download label should unescape && to &");
    }
}
