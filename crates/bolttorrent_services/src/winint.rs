//! Windows integration in the user's own registry hive (HKCU, no admin): start with Windows,
//! `.torrent` and `magnet:` associations, and the notification sender's name. Every function
//! takes the root it works under, so tests run in a throwaway key that they delete afterwards;
//! the window calls them only when the user presses the button.

use std::path::Path;

/// Where the keys go: HKCU\<base>. The real one is HKCU\Software.
#[derive(Clone, Debug)]
pub struct Root {
    base: String,
}

const PROG_TORRENT: &str = "BoltTorrent.torrent";
const PROG_MAGNET: &str = "BoltTorrent.magnet";
const RUN_VALUE: &str = "BoltTorrent";

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Assoc {
    pub torrent: bool,
    pub magnet: bool,
}

impl Root {
    pub fn user() -> Self {
        Self {
            base: "Software".to_owned(),
        }
    }

    #[cfg(test)]
    pub fn under(base: &str) -> Self {
        Self {
            base: base.to_owned(),
        }
    }

    fn at(&self, path: &str) -> String {
        format!("{}\\{path}", self.base)
    }

    fn run_key(&self) -> String {
        self.at("Microsoft\\Windows\\CurrentVersion\\Run")
    }

    fn classes(&self, path: &str) -> String {
        self.at(&format!("Classes\\{path}"))
    }

    fn capabilities(&self) -> String {
        self.at("BoltTorrent\\Capabilities")
    }

    /// The other program's values that registering replaced, put back when unregistering.
    fn prev_assoc(&self) -> String {
        self.at("BoltTorrent\\PrevAssoc")
    }
}

/// The values of HKCU\Software\Classes\magnet that registering replaces: (key under the
/// class, value name, name kept under PrevAssoc).
const MAGNET_VALUES: [(&str, &str, &str); 4] = [
    ("", "", "magnet"),
    ("", "URL Protocol", "magnet.URL Protocol"),
    ("\\DefaultIcon", "", "magnet.DefaultIcon"),
    ("\\shell\\open\\command", "", "magnet.command"),
];
const PREV_TORRENT: &str = ".torrent";

fn quoted(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

fn open_command(exe: &Path) -> String {
    format!("{} \"%1\"", quoted(exe))
}

fn points_to(command: Option<String>, exe: &Path) -> bool {
    let exe = exe.display().to_string().to_lowercase();
    command.is_some_and(|c| c.to_lowercase().contains(&exe))
}

/// The registry calls themselves: string values under HKCU only.
#[cfg(windows)]
mod reg {
    use std::io;

    use windows_sys::Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
            RRF_RT_REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegDeleteKeyW,
            RegDeleteTreeW, RegGetValueW, RegOpenKeyExW, RegQueryInfoKeyW, RegSetValueExW,
        },
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn check(status: u32) -> io::Result<()> {
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(status as i32))
        }
    }

    fn name_ptr(w: &[u16]) -> *const u16 {
        // an empty name means the key's default value
        if w.len() <= 1 {
            std::ptr::null()
        } else {
            w.as_ptr()
        }
    }

    pub fn set(path: &str, name: &str, value: &str) -> io::Result<()> {
        let (p, n, v) = (wide(path), wide(name), wide(value));
        let mut key: HKEY = std::ptr::null_mut();
        unsafe {
            check(RegCreateKeyExW(
                HKEY_CURRENT_USER,
                p.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut key,
                std::ptr::null_mut(),
            ))?;
            let r = RegSetValueExW(
                key,
                name_ptr(&n),
                0,
                REG_SZ,
                v.as_ptr().cast(),
                (v.len() * 2) as u32,
            );
            RegCloseKey(key);
            check(r)
        }
    }

    pub fn get(path: &str, name: &str) -> Option<String> {
        let (p, n) = (wide(path), wide(name));
        let mut len: u32 = 0;
        unsafe {
            let r = RegGetValueW(
                HKEY_CURRENT_USER,
                p.as_ptr(),
                name_ptr(&n),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut len,
            );
            if r != ERROR_SUCCESS {
                return None;
            }
            let mut buf = vec![0u16; (len as usize).div_ceil(2) + 1];
            let mut len = (buf.len() * 2) as u32;
            let r = RegGetValueW(
                HKEY_CURRENT_USER,
                p.as_ptr(),
                name_ptr(&n),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            );
            if r != ERROR_SUCCESS {
                return None;
            }
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Some(String::from_utf16_lossy(&buf[..end]))
        }
    }

    pub fn exists(path: &str) -> bool {
        let p = wide(path);
        let mut key: HKEY = std::ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, p.as_ptr(), 0, KEY_READ, &mut key) != ERROR_SUCCESS
            {
                return false;
            }
            RegCloseKey(key);
        }
        true
    }

    /// Deletes a key with everything under it; a missing key is fine.
    pub fn delete_tree(path: &str) -> io::Result<()> {
        let p = wide(path);
        let r = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, p.as_ptr()) };
        if r == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        check(r)?;
        // RegDeleteTree empties the key; the key itself goes with RegDeleteKey
        let r = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, p.as_ptr()) };
        if r == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            check(r)
        }
    }

    pub fn delete_value(path: &str, name: &str) -> io::Result<()> {
        let (p, n) = (wide(path), wide(name));
        let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, p.as_ptr(), name_ptr(&n)) };
        if r == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            check(r)
        }
    }

    /// Deletes the key only when nothing is left in it.
    pub fn delete_if_empty(path: &str) -> io::Result<()> {
        let p = wide(path);
        let mut key: HKEY = std::ptr::null_mut();
        let (mut subkeys, mut values) = (0u32, 0u32);
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, p.as_ptr(), 0, KEY_READ, &mut key) != ERROR_SUCCESS
            {
                return Ok(());
            }
            let r = RegQueryInfoKeyW(
                key,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
                &mut subkeys,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut values,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            RegCloseKey(key);
            check(r)?;
            if subkeys == 0 && values == 0 {
                check(RegDeleteKeyW(HKEY_CURRENT_USER, p.as_ptr()))?;
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod reg {
    use std::io;
    pub fn set(_: &str, _: &str, _: &str) -> io::Result<()> {
        Err(io::Error::other("Only on Windows"))
    }
    pub fn get(_: &str, _: &str) -> Option<String> {
        None
    }
    pub fn exists(_: &str) -> bool {
        false
    }
    pub fn delete_tree(_: &str) -> io::Result<()> {
        Ok(())
    }
    pub fn delete_value(_: &str, _: &str) -> io::Result<()> {
        Ok(())
    }
    pub fn delete_if_empty(_: &str) -> io::Result<()> {
        Ok(())
    }
}

// ---- start with Windows ----------------------------------------------------------------------

/// Whether BoltTorrent starts with Windows (any BoltTorrent entry counts, even one for an old path).
pub fn autostart(root: &Root) -> bool {
    reg::get(&root.run_key(), RUN_VALUE).is_some()
}

/// Adds `"<exe>" --minimized` to the Run key, or removes it.
pub fn set_autostart(root: &Root, on: bool, exe: &Path) -> std::io::Result<()> {
    if on {
        reg::set(
            &root.run_key(),
            RUN_VALUE,
            &format!("{} --minimized", quoted(exe)),
        )
    } else {
        reg::delete_value(&root.run_key(), RUN_VALUE)
    }
}

// ---- associations --------------------------------------------------------------------------

/// The ProgId the user picked in Windows, which wins over everything else.
fn user_choice(root: &Root, torrent: bool) -> Option<String> {
    let key = if torrent {
        root.at("Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\.torrent\\UserChoice")
    } else {
        root.at("Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\magnet\\UserChoice")
    };
    reg::get(&key, "ProgId")
}

fn command_of(root: &Root, class: &str) -> Option<String> {
    reg::get(&root.classes(&format!("{class}\\shell\\open\\command")), "")
}

/// Whether `.torrent` files and `magnet:` links open in this BoltTorrent now.
pub fn associations(root: &Root, exe: &Path) -> Assoc {
    let ours = |class: &str| points_to(command_of(root, class), exe);
    let exe_name = exe
        .file_name()
        .map(|n| format!("applications\\{}", n.to_string_lossy().to_lowercase()));
    let torrent = match user_choice(root, true) {
        Some(p) if p.eq_ignore_ascii_case(PROG_TORRENT) => ours(PROG_TORRENT),
        Some(p) => exe_name.is_some_and(|n| p.to_lowercase() == n),
        None => {
            reg::get(&root.classes(".torrent"), "")
                .is_some_and(|p| p.eq_ignore_ascii_case(PROG_TORRENT))
                && ours(PROG_TORRENT)
        }
    };
    let magnet = match user_choice(root, false) {
        Some(p) if p.eq_ignore_ascii_case(PROG_MAGNET) => ours(PROG_MAGNET),
        Some(p) if p.eq_ignore_ascii_case("magnet") => ours("magnet"),
        Some(_) => false,
        None => ours("magnet"),
    };
    Assoc { torrent, magnet }
}

fn write_class(
    root: &Root,
    class: &str,
    title: &str,
    exe: &Path,
    url: bool,
) -> std::io::Result<()> {
    reg::set(&root.classes(class), "", title)?;
    if url {
        reg::set(&root.classes(class), "URL Protocol", "")?;
    }
    reg::set(
        &root.classes(&format!("{class}\\DefaultIcon")),
        "",
        &format!("{},0", quoted(exe)),
    )?;
    reg::set(
        &root.classes(&format!("{class}\\shell\\open\\command")),
        "",
        &open_command(exe),
    )
}

/// Remembers another program's `.torrent` handler before BoltTorrent takes its place. When BoltTorrent
/// is already the handler the memory stays; with no handler there is nothing to give back.
fn remember_torrent(root: &Root) -> std::io::Result<()> {
    let prev = root.prev_assoc();
    match reg::get(&root.classes(".torrent"), "") {
        Some(p) if p == PROG_TORRENT => Ok(()),
        Some(p) if !p.is_empty() => reg::set(&prev, PREV_TORRENT, &p),
        _ => reg::delete_value(&prev, PREV_TORRENT),
    }
}

/// Gives `.torrent` back to the program it had before, if BoltTorrent still has it; otherwise the
/// current handler stays. The memory goes either way.
fn restore_torrent(root: &Root) -> std::io::Result<()> {
    let prev = root.prev_assoc();
    let key = root.classes(".torrent");
    if reg::get(&key, "").is_some_and(|p| p == PROG_TORRENT) {
        match reg::get(&prev, PREV_TORRENT) {
            Some(p) => reg::set(&key, "", &p)?,
            None => reg::delete_value(&key, "")?,
        }
    }
    reg::delete_value(&prev, PREV_TORRENT)
}

/// Remembers another program's `magnet:` handler (its name, URL Protocol, icon and command)
/// before BoltTorrent writes its own over it.
fn remember_magnet(root: &Root, exe: &Path) -> std::io::Result<()> {
    let prev = root.prev_assoc();
    let command = command_of(root, "magnet");
    if points_to(command.clone(), exe) {
        return Ok(());
    }
    for (sub, name, kept) in MAGNET_VALUES {
        match command
            .as_ref()
            .and_then(|_| reg::get(&root.classes(&format!("magnet{sub}")), name))
        {
            Some(v) => reg::set(&prev, kept, &v)?,
            None => reg::delete_value(&prev, kept)?,
        }
    }
    Ok(())
}

/// Puts the other program's `magnet:` handler back, or removes BoltTorrent's when there was none.
/// A handler that is not BoltTorrent's now is left alone. The memory goes either way.
fn restore_magnet(root: &Root, exe: &Path) -> std::io::Result<()> {
    let prev = root.prev_assoc();
    if points_to(command_of(root, "magnet"), exe) {
        if reg::get(&prev, "magnet.command").is_some() {
            for (sub, name, kept) in MAGNET_VALUES {
                let key = root.classes(&format!("magnet{sub}"));
                match reg::get(&prev, kept) {
                    Some(v) => reg::set(&key, name, &v)?,
                    None => reg::delete_value(&key, name)?,
                }
            }
            reg::delete_if_empty(&root.classes("magnet\\DefaultIcon"))?;
        } else {
            reg::delete_tree(&root.classes("magnet"))?;
        }
    }
    for (_, _, kept) in MAGNET_VALUES {
        reg::delete_value(&prev, kept)?;
    }
    Ok(())
}

/// Registers or removes BoltTorrent for `.torrent` and `magnet:`; what belongs to other programs
/// stays. The handlers BoltTorrent replaces are kept under HKCU\Software\BoltTorrent\PrevAssoc and
/// put back when BoltTorrent is removed. When Windows keeps another program as the user's choice,
/// BoltTorrent is listed in "Open with" and in Default apps, where the user can pick it.
pub fn set_associations(root: &Root, exe: &Path, want: Assoc) -> std::io::Result<()> {
    let caps = root.capabilities();
    if want.torrent {
        remember_torrent(root)?;
        write_class(root, PROG_TORRENT, "Torrent file", exe, false)?;
        reg::set(&root.classes(".torrent"), "", PROG_TORRENT)?;
        reg::set(
            &root.classes(".torrent"),
            "Content Type",
            "application/x-bittorrent",
        )?;
        reg::set(&root.classes(".torrent\\OpenWithProgids"), PROG_TORRENT, "")?;
        reg::set(
            &format!("{caps}\\FileAssociations"),
            ".torrent",
            PROG_TORRENT,
        )?;
    } else {
        restore_torrent(root)?;
        reg::delete_value(&root.classes(".torrent\\OpenWithProgids"), PROG_TORRENT)?;
        reg::delete_if_empty(&root.classes(".torrent\\OpenWithProgids"))?;
        reg::delete_tree(&root.classes(PROG_TORRENT))?;
        reg::delete_value(&format!("{caps}\\FileAssociations"), ".torrent")?;
    }
    if want.magnet {
        remember_magnet(root, exe)?;
        write_class(root, "magnet", "URL:Magnet link", exe, true)?;
        write_class(root, PROG_MAGNET, "URL:Magnet link", exe, true)?;
        reg::set(&format!("{caps}\\URLAssociations"), "magnet", PROG_MAGNET)?;
    } else {
        restore_magnet(root, exe)?;
        reg::delete_tree(&root.classes(PROG_MAGNET))?;
        reg::delete_value(&format!("{caps}\\URLAssociations"), "magnet")?;
    }
    let registered = root.at("RegisteredApplications");
    if want.torrent || want.magnet {
        reg::set(&caps, "ApplicationName", "BoltTorrent")?;
        reg::set(
            &caps,
            "ApplicationDescription",
            "Torrent client: seeds through your VPN, downloads on the regular network",
        )?;
        reg::set(&registered, "BoltTorrent", &caps)?;
    } else {
        reg::delete_tree(&caps)?;
        reg::delete_if_empty(&root.prev_assoc())?;
        reg::delete_if_empty(&root.at("BoltTorrent"))?;
        reg::delete_value(&registered, "BoltTorrent")?;
    }
    Ok(())
}

/// Tells Explorer to read the associations again (icons, "Open with").
pub fn refresh_shell() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}

// ---- notifications -------------------------------------------------------------------------

/// Windows shows notifications of an app that is not installed only when its id has a name in
/// the registry; without it they are dropped silently.
pub fn set_notifications(
    root: &Root,
    on: bool,
    app_id: &str,
    icon: Option<&Path>,
) -> std::io::Result<()> {
    let key = root.classes(&format!("AppUserModelId\\{app_id}"));
    if on {
        reg::set(&key, "DisplayName", "BoltTorrent")?;
        if let Some(icon) = icon {
            reg::set(&key, "IconUri", &icon.display().to_string())?;
        }
        Ok(())
    } else {
        reg::delete_tree(&key)
    }
}

pub fn notifications(root: &Root, app_id: &str) -> bool {
    reg::exists(&root.classes(&format!("AppUserModelId\\{app_id}")))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// HKCU\Software\BoltTorrentTest\<random>, deleted when the test ends, even on failure.
    struct Scratch(Root, String);

    impl Scratch {
        fn new() -> Self {
            let base = format!("Software\\BoltTorrentTest\\{}", crate::files::new_id("reg"));
            Self(Root::under(&base), base)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = reg::delete_tree(&self.1);
            let _ = reg::delete_if_empty("Software\\BoltTorrentTest");
        }
    }

    #[test]
    fn start_with_windows() {
        let s = Scratch::new();
        let exe = Path::new("C:\\Apps\\BoltTorrent\\bolttorrent.exe");
        assert!(!autostart(&s.0));
        set_autostart(&s.0, true, exe).unwrap();
        assert!(autostart(&s.0));
        assert_eq!(
            reg::get(&s.0.run_key(), RUN_VALUE).unwrap(),
            "\"C:\\Apps\\BoltTorrent\\bolttorrent.exe\" --minimized"
        );
        set_autostart(&s.0, false, exe).unwrap();
        assert!(!autostart(&s.0));
        set_autostart(&s.0, false, exe).unwrap();
    }

    #[test]
    fn associations_on_off_and_other_programs() {
        let s = Scratch::new();
        let r = &s.0;
        let exe = Path::new("C:\\Apps\\BoltTorrent\\bolttorrent.exe");
        assert_eq!(associations(r, exe), Assoc::default());

        set_associations(
            r,
            exe,
            Assoc {
                torrent: true,
                magnet: true,
            },
        )
        .unwrap();
        assert_eq!(
            associations(r, exe),
            Assoc {
                torrent: true,
                magnet: true
            }
        );
        assert_eq!(
            command_of(r, "magnet").unwrap(),
            "\"C:\\Apps\\BoltTorrent\\bolttorrent.exe\" \"%1\""
        );
        assert_eq!(
            reg::get(&r.classes("magnet"), "URL Protocol").as_deref(),
            Some("")
        );
        assert_eq!(
            reg::get(&r.at("RegisteredApplications"), "BoltTorrent").unwrap(),
            r.capabilities()
        );
        // another copy of BoltTorrent elsewhere is not "this" BoltTorrent
        assert_eq!(
            associations(r, Path::new("D:\\Other\\bolttorrent.exe")),
            Assoc::default()
        );

        // a choice the user made in Windows wins
        reg::set(
            &r.at("Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\magnet\\UserChoice"),
            "ProgId",
            "qBittorrent.magnet",
        )
        .unwrap();
        assert!(!associations(r, exe).magnet);
        reg::set(
            &r.at("Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\magnet\\UserChoice"),
            "ProgId",
            PROG_MAGNET,
        )
        .unwrap();
        assert!(associations(r, exe).magnet);

        // a .torrent key shared with another program keeps that program's parts
        reg::set(
            &r.classes(".torrent\\OpenWithProgids"),
            "qBittorrent.File.Torrent",
            "",
        )
        .unwrap();
        set_associations(
            r,
            exe,
            Assoc {
                torrent: false,
                magnet: true,
            },
        )
        .unwrap();
        assert_eq!(
            associations(r, exe),
            Assoc {
                torrent: false,
                magnet: true
            }
        );
        assert!(
            reg::get(
                &r.classes(".torrent\\OpenWithProgids"),
                "qBittorrent.File.Torrent"
            )
            .is_some()
        );
        assert!(reg::get(&r.classes(".torrent"), "").is_none());
        assert!(!reg::exists(&r.classes(PROG_TORRENT)));

        set_associations(r, exe, Assoc::default()).unwrap();
        assert!(!reg::exists(&r.classes("magnet")));
        assert!(!reg::exists(&r.capabilities()));
        assert!(reg::get(&r.at("RegisteredApplications"), "BoltTorrent").is_none());
    }

    #[test]
    fn a_magnet_handler_of_another_program_is_left_alone() {
        let s = Scratch::new();
        let r = &s.0;
        let exe = Path::new("C:\\Apps\\BoltTorrent\\bolttorrent.exe");
        reg::set(
            &r.classes("magnet\\shell\\open\\command"),
            "",
            "\"C:\\qbt\\qbittorrent.exe\" \"%1\"",
        )
        .unwrap();
        set_associations(r, exe, Assoc::default()).unwrap();
        assert!(command_of(r, "magnet").unwrap().contains("qbittorrent"));
    }

    #[test]
    fn handlers_replaced_by_bolttorrent_are_given_back() {
        let s = Scratch::new();
        let r = &s.0;
        let exe = Path::new("C:\\Apps\\BoltTorrent\\bolttorrent.exe");
        let qbt_cmd = "\"C:\\qbt\\qbittorrent.exe\" \"%1\"";
        reg::set(&r.classes(".torrent"), "", "qBittorrent.File.Torrent").unwrap();
        reg::set(&r.classes("magnet"), "", "URL:Magnet link").unwrap();
        reg::set(&r.classes("magnet"), "URL Protocol", "").unwrap();
        reg::set(&r.classes("magnet\\shell\\open\\command"), "", qbt_cmd).unwrap();
        let both = Assoc {
            torrent: true,
            magnet: true,
        };
        set_associations(r, exe, both).unwrap();
        // registering twice keeps the other program's values, not BoltTorrent's own
        set_associations(r, exe, both).unwrap();
        assert_eq!(associations(r, exe), both);
        let prev = r.prev_assoc();
        assert_eq!(
            reg::get(&prev, PREV_TORRENT).as_deref(),
            Some("qBittorrent.File.Torrent")
        );
        assert_eq!(reg::get(&prev, "magnet.command").as_deref(), Some(qbt_cmd));
        assert!(reg::get(&prev, "magnet.DefaultIcon").is_none());

        set_associations(r, exe, Assoc::default()).unwrap();
        assert_eq!(
            reg::get(&r.classes(".torrent"), "").as_deref(),
            Some("qBittorrent.File.Torrent")
        );
        assert_eq!(command_of(r, "magnet").as_deref(), Some(qbt_cmd));
        assert_eq!(
            reg::get(&r.classes("magnet"), "URL Protocol").as_deref(),
            Some("")
        );
        assert!(
            !reg::exists(&r.classes("magnet\\DefaultIcon")),
            "BoltTorrent's icon went with it"
        );
        assert!(!reg::exists(&prev), "nothing is remembered any more");
        assert!(!reg::exists(&r.at("BoltTorrent")));

        // another program took .torrent after BoltTorrent: unregistering leaves it alone
        set_associations(r, exe, both).unwrap();
        reg::set(&r.classes(".torrent"), "", "Other.Torrent").unwrap();
        set_associations(
            r,
            exe,
            Assoc {
                torrent: false,
                magnet: true,
            },
        )
        .unwrap();
        assert_eq!(
            reg::get(&r.classes(".torrent"), "").as_deref(),
            Some("Other.Torrent")
        );
        assert!(reg::get(&prev, PREV_TORRENT).is_none());
        set_associations(r, exe, Assoc::default()).unwrap();
    }

    #[test]
    fn notification_sender() {
        let s = Scratch::new();
        assert!(!notifications(&s.0, "dev.bolttorrent.test"));
        set_notifications(
            &s.0,
            true,
            "dev.bolttorrent.test",
            Some(Path::new("C:\\x\\icon.png")),
        )
        .unwrap();
        assert!(notifications(&s.0, "dev.bolttorrent.test"));
        set_notifications(&s.0, false, "dev.bolttorrent.test", None).unwrap();
        assert!(!notifications(&s.0, "dev.bolttorrent.test"));
    }
}
