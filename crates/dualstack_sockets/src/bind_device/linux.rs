//! The network adapters of Linux: `getifaddrs` for addresses and flags, `/proc/net/route` for
//! IPv4 gateways, and `/etc/resolv.conf` for DNS servers.

use std::{
    collections::BTreeMap,
    ffi::CStr,
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket},
    num::NonZeroU32,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use super::adapter::AdapterSummary;
use crate::Error;

/// Short TTL for `list_adapters()` to avoid repeated `getifaddrs` + `/etc/resolv.conf` reads
/// within the same engine tick while staying well below the 1-second link-change polling interval.
const ADAPTER_CACHE_TTL: Duration = Duration::from_millis(500);

/// What `getifaddrs` says about one interface.
#[derive(Default)]
struct Interface {
    index: u32,
    flags: u32,
    ipv4: Vec<Ipv4Addr>,
    ipv6: Vec<Ipv6Addr>,
}

fn interfaces() -> io::Result<BTreeMap<String, Interface>> {
    let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: `list` is writable; it is freed below with `freeifaddrs`.
    if unsafe { libc::getifaddrs(&mut list) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut out: BTreeMap<String, Interface> = BTreeMap::new();
    let mut cur = list;
    while !cur.is_null() {
        // SAFETY: `cur` is a valid node returned by `getifaddrs`, alive until `freeifaddrs`.
        let entry = unsafe { &*cur };
        cur = entry.ifa_next;
        if entry.ifa_name.is_null() {
            continue;
        }
        // SAFETY: `ifa_name` is a NUL-terminated interface name owned by `list`.
        let c_name = unsafe { CStr::from_ptr(entry.ifa_name) };
        let name = c_name.to_string_lossy().into_owned();
        let one = out.entry(name).or_default();
        one.flags |= entry.ifa_flags;
        if one.index == 0 {
            // SAFETY: `c_name` is a valid NUL-terminated C string.
            one.index = unsafe { libc::if_nametoindex(c_name.as_ptr()) };
        }
        let address = entry.ifa_addr;
        if address.is_null() {
            continue;
        }
        // SAFETY: `ifa_addr` points to a `sockaddr` whose layout matches `sa_family`.
        unsafe {
            match i32::from((*address).sa_family) {
                libc::AF_INET => {
                    let sin = &*address.cast::<libc::sockaddr_in>();
                    one.ipv4
                        .push(Ipv4Addr::from(sin.sin_addr.s_addr.to_ne_bytes()));
                }
                libc::AF_INET6 => {
                    let sin6 = &*address.cast::<libc::sockaddr_in6>();
                    one.ipv6.push(Ipv6Addr::from(sin6.sin6_addr.s6_addr));
                }
                _ => {}
            }
        }
    }
    // SAFETY: `list` was allocated by `getifaddrs` and is freed once.
    unsafe { libc::freeifaddrs(list) };
    Ok(out)
}

/// Global DNS servers from `/etc/resolv.conf`.
fn resolv_conf_dns() -> Vec<SocketAddr> {
    let Ok(text) = std::fs::read_to_string("/etc/resolv.conf") else {
        return Vec::new();
    };
    parse_resolv_conf(&text)
}

fn parse_resolv_conf(text: &str) -> Vec<SocketAddr> {
    text.lines()
        .filter_map(|line| {
            let line = line.split(['#', ';']).next()?.trim();
            let rest = line.strip_prefix("nameserver")?.trim();
            let token = rest.split_whitespace().next()?;
            // Strip IPv6 zone suffix (e.g. `fe80::1%eth0`) if present.
            let addr = token.split('%').next()?;
            let ip: IpAddr = addr.parse().ok()?;
            Some(SocketAddr::new(ip, 53))
        })
        .collect()
}

/// Lists all network adapters with their unicast addresses (cached briefly to avoid redundant
/// `getifaddrs` and `/etc/resolv.conf` reads within the same tick).
pub fn list_adapters() -> crate::Result<Vec<AdapterSummary>> {
    static CACHE: Mutex<Option<(Instant, Vec<AdapterSummary>)>> = Mutex::new(None);
    if let Ok(guard) = CACHE.lock()
        && let Some((at, adapters)) = guard.as_ref()
        && at.elapsed() < ADAPTER_CACHE_TTL
    {
        return Ok(adapters.clone());
    }
    let adapters = list_adapters_uncached()?;
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((Instant::now(), adapters.clone()));
    }
    Ok(adapters)
}

fn list_adapters_uncached() -> crate::Result<Vec<AdapterSummary>> {
    let found =
        interfaces().map_err(|e| Error::ListAdapters(e.raw_os_error().unwrap_or(0) as u32))?;
    let dns_servers = resolv_conf_dns();
    let running = (libc::IFF_UP | libc::IFF_RUNNING) as u32;
    let mut out = Vec::with_capacity(found.len());
    for (system_name, i) in found {
        let mut ipv4 = i.ipv4.clone();
        ipv4.retain(|ip| !ip.is_unspecified());
        // Prefer a configured address to a self-assigned link-local address.
        ipv4.sort_by_key(Ipv4Addr::is_link_local);
        let ipv6 = i
            .ipv6
            .iter()
            .copied()
            .filter(|ip| !ip.is_unspecified() && (ip.segments()[0] & 0xffc0) != 0xfe80)
            .collect();
        let all_addresses = i
            .ipv4
            .into_iter()
            .map(IpAddr::V4)
            .chain(i.ipv6.into_iter().map(IpAddr::V6))
            .collect();
        out.push(AdapterSummary {
            name: system_name.clone(),
            description: system_name.clone(),
            guid: system_name,
            ipv4_metric: 0,
            dns_servers: dns_servers.clone(),
            index: i.index,
            up: i.flags & running == running,
            ipv4,
            ipv6,
            all_addresses,
            ipv6_index: i.index,
        });
    }
    Ok(out)
}

/// The interface that traffic to the Internet takes now. Asked of the kernel, not read from the
/// table: VPN programs often leave the default route alone and put narrower ones over it.
/// Connecting a UDP socket sends nothing.
pub fn ipv4_default_route(adapters: &[AdapterSummary]) -> crate::Result<Option<u32>> {
    let local = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|s| s.connect((Ipv4Addr::new(1, 1, 1, 1), 53)).and_then(|()| s.local_addr()));
    let Ok(SocketAddr::V4(local)) = local else {
        return Ok(None); // no route: the computer is offline
    };
    Ok(adapters
        .iter()
        .find(|a| a.up && a.ipv4.contains(local.ip()))
        .map(|a| a.index))
}

/// Parses `/proc/net/route` for the lowest-metric default IPv4 gateway on `iface`.
fn parse_default_gateway(table: &str, iface: &str) -> Option<Ipv4Addr> {
    const RTF_UP: u32 = 0x0001;
    const RTF_GATEWAY: u32 = 0x0002;
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let name = cols.next()?;
            let dest = cols.next()?;
            let gw = cols.next()?;
            let flags = u32::from_str_radix(cols.next()?, 16).ok()?;
            let _refcnt = cols.next()?;
            let _use = cols.next()?;
            let metric: u32 = cols.next()?.parse().ok()?;
            if name != iface || dest != "00000000" || (flags & (RTF_UP | RTF_GATEWAY)) != (RTF_UP | RTF_GATEWAY) {
                return None;
            }
            let raw = u32::from_str_radix(gw, 16).ok()?;
            let ip = Ipv4Addr::from(raw.to_ne_bytes());
            (!ip.is_unspecified()).then_some((metric, ip))
        })
        .min_by_key(|(metric, _)| *metric)
        .map(|(_, ip)| ip)
}

/// The IPv4 router of adapter `index`, or (None) of the one `ipv4_default_route` picks.
/// Returns (adapter index, gateway).
pub fn ipv4_default_gateway(
    adapters: &[AdapterSummary],
    index: Option<u32>,
) -> crate::Result<Option<(u32, Ipv4Addr)>> {
    let index = match index {
        Some(i) => Some(i),
        None => ipv4_default_route(adapters)?,
    };
    let Some(adapter) = adapters.iter().find(|a| Some(a.index) == index) else {
        return Ok(None);
    };
    let Ok(table) = std::fs::read_to_string("/proc/net/route") else {
        return Ok(None);
    };
    Ok(parse_default_gateway(&table, &adapter.guid).map(|gw| (adapter.index, gw)))
}

/// Pins the socket to the interface via `SO_BINDTODEVICE`.
///
/// Modern Linux kernels (>= 5.7) allow unprivileged `SO_BINDTODEVICE` for TCP/UDP sockets.
/// On restricted environments (older kernels, containers, AppArmor) where the kernel returns
/// `EPERM`/`EACCES`, this logs a warning once and falls back to the adapter's IP binding
/// already enforced by `resolve_bind_addr`.
pub fn pin(sref: &socket2::Socket, index: NonZeroU32, _is_v6: bool) -> io::Result<()> {
    let mut buf = [0 as libc::c_char; libc::IFNAMSIZ];
    // SAFETY: `buf` has length `IFNAMSIZ` as required by `if_indextoname`.
    let ptr = unsafe { libc::if_indextoname(index.get(), buf.as_mut_ptr()) };
    if ptr.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `if_indextoname` NUL-terminates `buf` on success.
    let name = unsafe { CStr::from_ptr(buf.as_ptr()) };
    match sref.bind_device(Some(name.to_bytes_with_nul())) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            static WARNED: AtomicBool = AtomicBool::new(false);
            if !WARNED.swap(true, Ordering::Relaxed) {
                tracing::warn!(
                    "SO_BINDTODEVICE denied ({e}); falling back to adapter IP binding only. \
                     Grant CAP_NET_RAW (e.g. `setcap cap_net_raw+ep`) to enforce interface pinning."
                );
            }
            Ok(())
        }
        Err(e) => Err(e),
    }
}

pub fn pinned_index(sref: &socket2::Socket, _is_v6: bool) -> io::Result<u32> {
    let Some(name) = sref.device()? else {
        return Ok(0);
    };
    let c_name = std::ffi::CString::new(name)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "interface name contains NUL"))?;
    // SAFETY: `c_name` is a valid NUL-terminated C string.
    Ok(unsafe { libc::if_nametoindex(c_name.as_ptr()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_resolv_conf_nameservers() {
        let sample = "\
# comment
nameserver 1.1.1.1
nameserver 2606:4700:4700::1111 # inline
nameserver fe80::1%eth0
search example.local
";
        let dns = parse_resolv_conf(sample);
        assert_eq!(
            dns,
            vec![
                SocketAddr::from(([1, 1, 1, 1], 53)),
                SocketAddr::new("2606:4700:4700::1111".parse().unwrap(), 53),
                SocketAddr::new("fe80::1".parse().unwrap(), 53),
            ]
        );
    }

    #[test]
    fn parses_proc_net_route_default_gateway() {
        // 0101A8C0 on little-endian = 192.168.1.1; 0100A8C0 = 192.168.0.1
        let gw_low = u32::from_ne_bytes([192, 168, 1, 1]);
        let gw_high = u32::from_ne_bytes([192, 168, 0, 1]);
        let table = format!(
            "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n\
             wlan0\t00000000\t{gw_high:08X}\t0003\t0\t0\t600\t00000000\t0\t0\t0\n\
             wlan0\t00000000\t{gw_low:08X}\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
             eth0\t00000000\t{gw_high:08X}\t0003\t0\t0\t50\t00000000\t0\t0\t0\n"
        );
        assert_eq!(
            parse_default_gateway(&table, "wlan0"),
            Some(Ipv4Addr::new(192, 168, 1, 1))
        );
        assert_eq!(parse_default_gateway(&table, "wg0"), None);
    }

    #[test]
    fn lists_loopback_adapter() {
        let adapters = list_adapters().expect("list_adapters on Linux");
        let lo = adapters
            .iter()
            .find(|a| a.name == "lo")
            .expect("loopback adapter present");
        assert!(lo.up, "loopback should be up");
        assert!(lo.ipv4.contains(&Ipv4Addr::LOCALHOST));
        assert_ne!(lo.index, 0);
    }
}
