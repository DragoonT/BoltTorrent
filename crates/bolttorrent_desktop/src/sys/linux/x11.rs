//! Where a window stands on X11, by its number, which is the same for every program. A connection of our own: GPUI's has to
//! itself what it asked for.

use std::sync::OnceLock;

use x11rb::{
    connection::Connection as _,
    protocol::xproto::{AtomEnum, ConfigureWindowAux, ConnectionExt as _},
    rust_connection::RustConnection,
};

use crate::handover::Stood;

fn line() -> Option<&'static (RustConnection, u32)> {
    static LINE: OnceLock<Option<(RustConnection, u32)>> = OnceLock::new();
    LINE.get_or_init(|| {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        Some((conn, root))
    })
    .as_ref()
}

/// The upper left corner of what the program draws, in pixels of the screen.
pub fn place(window: u64) -> Option<[i32; 2]> {
    let (conn, root) = line()?;
    let at = conn.translate_coordinates(u32::try_from(window).ok()?, *root, 0, 0).ok()?.reply().ok()?;
    Some([i32::from(at.dst_x), i32::from(at.dst_y)])
}

fn move_to(window: u64, [x, y]: [i32; 2]) -> Option<()> {
    let (conn, _) = line()?;
    conn.configure_window(u32::try_from(window).ok()?, &ConfigureWindowAux::new().x(x).y(y)).ok()?;
    conn.flush().ok()
}

pub fn goes_to(window: u64, like: &Stood) {
    move_to(window, [like.rect[0], like.rect[1]]);
}

/// It stands there; else it is moved by as much as it is off: a frame around it counts from its own corner.
pub fn is_there(window: u64, like: &Stood) -> bool {
    let want = [like.rect[0], like.rect[1]];
    let Some(is) = place(window) else { return true };
    if is == want {
        return true;
    }
    // Asked for once more, from where the frame says it stands.
    let asked = [want[0] + (want[0] - is[0]), want[1] + (want[1] - is[1])];
    move_to(window, asked);
    false
}

/// The window manager is one of those that give each window its place.
pub fn tiles() -> bool {
    const THEY: [&str; 9] = ["i3", "bspwm", "awesome", "dwm", "qtile", "xmonad", "herbstluftwm", "leftwm", "spectrwm"];
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(|| manager().is_some_and(|name| THEY.iter().any(|t| name.to_lowercase().contains(t))))
}

fn manager() -> Option<String> {
    let (conn, root) = line()?;
    let atom = |name: &str| Some(conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom);
    let check = conn.get_property(false, *root, atom("_NET_SUPPORTING_WM_CHECK")?, AtomEnum::WINDOW, 0, 1).ok()?.reply().ok()?;
    let window = check.value32()?.next()?;
    let name = conn.get_property(false, window, atom("_NET_WM_NAME")?, AtomEnum::ANY, 0, 64).ok()?.reply().ok()?;
    String::from_utf8(name.value).ok()
}
