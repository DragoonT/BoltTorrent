//! The demo's folders: C:, D: and E: are there and no other drive. Windows' own folders cannot be
//! written to. How much is free is told by `State::disk_room`.

use crate::api::DirLook;

/// What the demo's disk says of a folder. A path of another make (a Mac's) is on a good disk.
pub(super) fn look(path: &str) -> DirLook {
    let lower = path.to_lowercase();
    let away = lower.get(..2).is_some_and(|at| {
        at == "\\\\" || at.ends_with(':') && !["c:", "d:", "e:"].contains(&at)
    });
    if away {
        return DirLook::default();
    }
    let there = !lower.contains("new folder") && !lower.contains("новая папка");
    let closed = lower.starts_with("c:\\windows") || lower.starts_with("c:\\program files");
    DirLook {
        drive: true,
        there,
        free: None,
        writable: there.then_some(!closed),
    }
}
