//! What a Linux desktop does for BoltTorrent where Windows has its registry, toasts and DPAPI:
//! notifications, start at sign-in, the `.torrent` and `magnet:` handlers, no sleep while
//! downloading, the end of the session. All of it over D-Bus or in files the desktops agree on
//! (freedesktop.org); without a desktop each says so and the rest goes on.

pub mod bus;
pub mod desktop;
pub mod power;
pub mod secret;
pub mod session;
pub mod toast;

/// The name of the program's `.desktop` file and of its icon, and the window's app id.
pub const APP: &str = "bolttorrent";
