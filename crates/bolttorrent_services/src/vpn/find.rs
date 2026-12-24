//! The VPN programs of this computer. Whatever protocol one speaks, it leaves one of two things behind: an
//! adapter, which the engine lists, or a SOCKS5 proxy on a port of this computer, which is looked for
//! here: who listens, and whether he is one of the programs known for it or stands at a port known for it.

use bolttorrent_vpn::socks::{self, Address};

/// A proxy that takes us.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub port: u16,
}

/// Where the programs open their proxy unless told otherwise.
const PORTS: [(u16, &str); 6] =
    [(10808, "v2rayN"), (12334, "Hiddify"), (2080, "Throne"), (7890, "Clash"), (7897, "Clash Verge"), (40000, "Cloudflare WARP")];

/// Part of a program's file name, and the name people know. The first that fits: `verge-mihomo` is Clash
/// Verge's, `xray` anybody's. Tor is not here: it asks not to be used for torrents.
const PROGRAMS: [(&str, &str); 16] = [
    ("v2rayn", "v2rayN"),
    ("hiddify", "Hiddify"),
    ("happ", "Happ"),
    ("throne", "Throne"),
    ("nekobox", "NekoBox"),
    ("nekoray", "NekoRay"),
    ("verge", "Clash Verge"),
    ("flclash", "FlClash"),
    ("karing", "Karing"),
    ("amnezia", "Amnezia"),
    ("warp-svc", "Cloudflare WARP"),
    ("mihomo", "Mihomo"),
    ("clash", "Clash"),
    ("sing-box", "sing-box"),
    ("xray", "Xray"),
    ("v2ray", "V2Ray"),
];

fn program(file: &str) -> Option<&'static str> {
    let file = file.to_ascii_lowercase();
    PROGRAMS.iter().find(|(part, _)| file.contains(part)).map(|(_, name)| *name)
}

/// Whom to ask, each port once: the ports known for it, and whatever a known program listens on. The core
/// of a program (`xray`) at the usual port of another is that one's, with all its ports.
fn suspects(listeners: &[(u16, String)]) -> Vec<Found> {
    let usual = |port| PORTS.iter().find(|(p, _)| *p == port).map(|(_, name)| *name);
    let core = |file: &str| ["xray", "v2ray", "sing-box", "mihomo"].iter().any(|c| file.to_ascii_lowercase().starts_with(c));
    // `v2rayN` itself begins with the name of a core.
    let whose = |file: &str| {
        let ports = listeners.iter().filter(|(_, f)| f == file).map(|(port, _)| *port);
        ports.filter_map(usual).next().filter(|_| core(file))
    };
    let mut out: Vec<Found> = Vec::new();
    for (port, file) in listeners {
        let name = program(file).map(|name| whose(file).unwrap_or(name));
        if let Some(name) = name
            && !out.iter().any(|f| f.port == *port)
        {
            out.push(Found { name: name.to_owned(), port: *port });
        }
    }
    for (port, name) in PORTS {
        // Somebody known to be another program is not asked about it.
        if !out.iter().any(|f| f.port == port) && !listeners.iter().any(|(p, file)| *p == port && !file.is_empty()) {
            out.push(Found { name: name.to_owned(), port });
        }
    }
    out
}

/// The proxies that answer now, one of each program: some open the same on two ports.
pub async fn look() -> Vec<Found> {
    let listeners = tokio::task::spawn_blocking(listeners).await.unwrap_or_default();
    let asked = suspects(&listeners).into_iter().map(|f| async move {
        let at = Address { host: "127.0.0.1".to_owned(), port: f.port, login: None };
        socks::is_there(&at).await.then_some(f)
    });
    let mut found: Vec<Found> = futures::future::join_all(asked).await.into_iter().flatten().collect();
    found.sort_by_key(|f| (!PORTS.iter().any(|(p, _)| *p == f.port), f.port));
    let mut names = std::collections::HashSet::new();
    found.retain(|f| names.insert(f.name.clone()));
    found
}

/// The TCP ports somebody of this computer listens on, with the file name of the program; empty: not known.
#[cfg(windows)]
fn listeners() -> Vec<(u16, String)> {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, NO_ERROR},
        NetworkManagement::IpHelper::{GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER},
        Networking::WinSock::AF_INET,
        System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
    };
    let mut size = 0u32;
    let mut buf: Vec<u64> = Vec::new();
    for _ in 0..5 {
        let at = if buf.is_empty() { std::ptr::null_mut() } else { buf.as_mut_ptr().cast() };
        // SAFETY: `buf` has at least `size` bytes, or is empty with `size` 0, which only asks for the size.
        let r = unsafe { GetExtendedTcpTable(at, &mut size, 0, u32::from(AF_INET), TCP_TABLE_OWNER_PID_LISTENER, 0) };
        match r {
            NO_ERROR if !buf.is_empty() => break,
            ERROR_INSUFFICIENT_BUFFER | NO_ERROR => buf = vec![0; (size as usize).div_ceil(8) + 32],
            _ => return Vec::new(),
        }
        size = u32::try_from(buf.len() * 8).unwrap_or(u32::MAX);
    }
    if buf.is_empty() {
        return Vec::new();
    }
    // SAFETY: the call above filled the table in; its rows follow the count inside `buf`.
    let rows: &[MIB_TCPROW_OWNER_PID] = unsafe {
        let table = buf.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>();
        std::slice::from_raw_parts((&raw const (*table).table).cast(), (*table).dwNumEntries as usize)
    };
    let name_of = |pid: u32| {
        // SAFETY: plain calls; the handle is closed, the buffer is as long as `len` says.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return String::new();
            }
            let mut path = [0u16; 1024];
            let mut len = 1024;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut len);
            CloseHandle(process);
            let path = String::from_utf16_lossy(&path[..if ok == 0 { 0 } else { len as usize }]);
            path.rsplit('\\').next().unwrap_or_default().to_owned()
        }
    };
    let port = |raw: u32| u16::from_be(u16::try_from(raw & 0xFFFF).unwrap_or_default());
    rows.iter().map(|r| (port(r.dwLocalPort), name_of(r.dwOwningPid))).collect()
}

/// `p123`, `cHiddify`, `n127.0.0.1:12334`: a line for the process, one for its name, one for each port.
#[cfg(target_os = "macos")]
fn listeners() -> Vec<(u16, String)> {
    let out = std::process::Command::new("/usr/sbin/lsof").args(["-nP", "-iTCP", "-sTCP:LISTEN", "-Fcn"]).output();
    let Ok(out) = out else { return Vec::new() };
    from_lsof(&String::from_utf8_lossy(&out.stdout))
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn from_lsof(text: &str) -> Vec<(u16, String)> {
    let (mut name, mut all) = (String::new(), Vec::new());
    for line in text.lines() {
        if let Some(n) = line.strip_prefix('c') {
            n.clone_into(&mut name);
        } else if let Some(at) = line.strip_prefix('n')
            && let Some(port) = at.rsplit(':').next().and_then(|p| p.parse().ok())
        {
            all.push((port, name.clone()));
        }
    }
    all
}

/// The kernel's table of listeners, and which of our own processes holds each: others' are not shown to us.
#[cfg(target_os = "linux")]
fn listeners() -> Vec<(u16, String)> {
    let mut sockets = std::collections::HashMap::new();
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        sockets.extend(from_proc(&std::fs::read_to_string(table).unwrap_or_default()));
    }
    let mut names = std::collections::HashMap::new();
    for process in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Ok(files) = std::fs::read_dir(process.path().join("fd")) else { continue };
        for file in files.flatten() {
            let link = std::fs::read_link(file.path()).unwrap_or_default();
            let inode = link.to_str().and_then(|l| l.strip_prefix("socket:[")?.strip_suffix(']')?.parse::<u64>().ok());
            if let Some(port) = inode.and_then(|i| sockets.get(&i)) {
                let name = std::fs::read_to_string(process.path().join("comm")).unwrap_or_default();
                names.insert(*port, name.trim().to_owned());
            }
        }
    }
    sockets.into_values().map(|port| (port, names.get(&port).cloned().unwrap_or_default())).collect()
}

/// inode -> port of those that listen (state 0A).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn from_proc(table: &str) -> Vec<(u64, u16)> {
    let line = |l: &str| {
        let f: Vec<_> = l.split_whitespace().collect();
        let port = u16::from_str_radix(f.get(1)?.rsplit(':').next()?, 16).ok()?;
        (*f.get(3)? == "0A").then_some((f.get(9)?.parse().ok()?, port))
    };
    table.lines().skip(1).filter_map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(listeners: &[(u16, &str)]) -> Vec<(String, u16)> {
        let l: Vec<_> = listeners.iter().map(|(p, n)| (*p, (*n).to_owned())).collect();
        suspects(&l).into_iter().map(|f| (f.name, f.port)).collect()
    }

    #[test]
    fn programs_are_known_by_name_and_by_port() {
        let found = names(&[(10808, "xray.exe"), (50123, "Happ.exe"), (8080, "nginx"), (7897, "verge-mihomo.exe"), (7890, "chrome.exe")]);
        assert_eq!(&found[..3], [("v2rayN".to_owned(), 10808), ("Happ".to_owned(), 50123), ("Clash Verge".to_owned(), 7897)]);
        assert!(!found.iter().any(|(_, p)| *p == 8080), "a stranger is not asked");
        assert!(!found.iter().any(|(_, p)| *p == 7890), "nor one that is known to be another");
        assert!(found.contains(&("Hiddify".to_owned(), 12334)), "a usual port is asked where nobody is seen");
        // One program with two ports is there once in the end (`look`), by one name.
        let two = names(&[(10810, "xray.exe"), (10808, "xray.exe")]);
        assert!(two[..2].iter().all(|(name, _)| name == "v2rayN"), "{two:?}");
        assert_eq!(names(&[(3000, "sing-box")])[0], ("sing-box".to_owned(), 3000));
        assert_eq!(names(&[(12334, "")]).iter().filter(|(_, p)| *p == 12334).count(), 1, "whose it is may be hidden");
    }

    #[test]
    fn the_lists_of_the_systems_are_read() {
        let mac = "p501\ncHiddify\nf12\nn127.0.0.1:12334\nn*:51413\np77\ncrapportd\nn[::1]:49152\n";
        assert_eq!(from_lsof(mac), [(12334, "Hiddify".into()), (51413, "Hiddify".into()), (49152, "rapportd".into())]);
        let linux = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
            0: 0100007F:2A38 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 31337 1 0\n\
            1: 0100007F:1F90 0100007F:9C40 01 00000000:00000000 00:00000000 00000000  1000        0 31338 1 0\n";
        assert_eq!(from_proc(linux), [(31337, 10808)]);
    }

    /// The system's own list has a listener of this very test.
    #[test]
    fn a_listener_is_seen_with_its_program() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let all = listeners();
        let (_, name) = all.iter().find(|(p, _)| *p == port).expect("in the list");
        assert!(!name.is_empty(), "with its program");
    }
}
