//! Looking at the network adapter. The engine asks once a second whether it is still there.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

#[derive(Debug, Clone, serde::Serialize)]
pub struct AdapterRow {
    pub name: String,
    pub description: String,
    pub ipv4: Option<Ipv4Addr>,
    pub up: bool,
    pub default_route: bool,
    /// Its name or its driver says it is a VPN or a tunnel. A guess: a driver can call itself
    /// anything.
    pub vpn: bool,
    /// The one Air is bound to.
    pub air: bool,
}

/// Whether an adapter's name or its driver's description looks like a VPN or a tunnel.
#[cfg_attr(not(windows), allow(dead_code))]
fn looks_like_vpn(name: &str, description: &str) -> bool {
    let text = format!("{name}\n{description}").to_ascii_lowercase();
    [
        "tun",
        "tap-",
        "tap adapter",
        "tap0901",
        "vpn",
        "wireguard",
        "sing-box",
        "tailscale",
        "zerotier",
        "nordlynx",
        "mullvad",
        "amnezia",
        "anyconnect",
        "wan miniport",
        "l2tp",
        "ikev2",
        "cloudflare warp",
    ]
    .iter()
    .any(|s| text.contains(s))
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct IntakeBinding {
    pub adapter: AdapterInfo,
    pub dns: Vec<SocketAddr>,
}

#[cfg(windows)]
fn matches_name(adapter: &librqbit::dualstack::AdapterSummary, name: &str) -> bool {
    adapter.name.eq_ignore_ascii_case(name.trim()) || adapter.guid.eq_ignore_ascii_case(name.trim())
}

pub(crate) fn same_adapter(air: &str, intake: &str) -> bool {
    if air.trim().eq_ignore_ascii_case(intake.trim()) {
        return true;
    }
    #[cfg(windows)]
    if let Ok(adapters) = librqbit::dualstack::list_adapters() {
        return adapters
            .iter()
            .any(|a| matches_name(a, air) && matches_name(a, intake));
    }
    false
}

pub(crate) fn adapters(air: &str) -> anyhow::Result<Vec<AdapterRow>> {
    #[cfg(windows)]
    {
        use librqbit::dualstack::{ipv4_default_route, list_adapters};
        let adapters = list_adapters()?;
        let default_route = ipv4_default_route(&adapters)?;
        Ok(adapters
            .into_iter()
            .map(|a| {
                AdapterRow {
                    vpn: looks_like_vpn(&a.name, &a.description),
                    air: matches_name(&a, air),
                    name: a.name,
                    description: a.description,
                    ipv4: a.ipv4.first().copied(),
                    up: a.up,
                    default_route: default_route == Some(a.index),
                }
            })
            .collect())
    }
    #[cfg(not(windows))]
    {
        let _ = air;
        anyhow::bail!("Listing network adapters is available only on Windows")
    }
}

/// One adapter as Windows lists it at this moment: its interface indexes (IPv4 and IPv6) and
/// every unicast address on it, link-local and not-yet-preferred IPv6 addresses included.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdapterAddresses {
    pub indexes: Vec<u32>,
    pub addresses: Vec<std::net::IpAddr>,
}

impl AdapterAddresses {
    /// A connection whose local end is `local` arrived through this adapter: one of its
    /// addresses, or an IPv6 address scoped to its interface (link-local).
    pub fn holds(&self, local: SocketAddr) -> bool {
        let ip = match local.ip() {
            std::net::IpAddr::V6(v6) => v6
                .to_ipv4_mapped()
                .map_or(std::net::IpAddr::V6(v6), std::net::IpAddr::V4),
            v4 => v4,
        };
        if self.addresses.contains(&ip) {
            return true;
        }
        matches!(local, SocketAddr::V6(v6) if v6.scope_id() != 0 && self.indexes.contains(&v6.scope_id()))
    }
}

/// The adapter called `name` (its name or `{GUID}`) as it is now; None when it is not there or
/// adapters cannot be listed.
pub fn adapter_addresses(name: &str) -> Option<AdapterAddresses> {
    if name.trim().is_empty() {
        return None;
    }
    #[cfg(windows)]
    {
        let a = librqbit::dualstack::list_adapters()
            .ok()?
            .into_iter()
            .find(|a| matches_name(a, name))?;
        let mut indexes = vec![a.index];
        if a.ipv6_index != 0 && a.ipv6_index != a.index {
            indexes.push(a.ipv6_index);
        }
        Some(AdapterAddresses {
            indexes,
            addresses: a.all_addresses,
        })
    }
    #[cfg(not(windows))]
    None
}

pub(crate) fn intake_binding(name: &str) -> anyhow::Result<IntakeBinding> {
    #[cfg(windows)]
    {
        let adapter = librqbit::dualstack::list_adapters()?
            .into_iter()
            .find(|a| matches_name(a, name))
            .ok_or_else(|| anyhow::anyhow!("Adapter {name:?} not found"))?;
        anyhow::ensure!(adapter.up, "Adapter {name:?} is down");
        let ipv4 = adapter.ipv4.first().copied();
        anyhow::ensure!(ipv4.is_some(), "Adapter {name:?} has no IPv4 address");
        let ipv6 = adapter.ipv6.first().copied();
        let mut dns = adapter.dns_servers;
        dns.retain(|server| !server.ip().is_unspecified() && (server.is_ipv4() || ipv6.is_some()));
        if dns.is_empty() {
            dns = vec![([1, 1, 1, 1], 53).into(), ([8, 8, 8, 8], 53).into()];
        }
        Ok(IntakeBinding {
            adapter: AdapterInfo {
                name: adapter.name,
                index: adapter.index,
                ipv4,
                ipv6,
            },
            dns,
        })
    }
    #[cfg(not(windows))]
    anyhow::bail!("Binding to adapter {name:?} is available only on Windows")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterInfo {
    pub name: String,
    pub index: u32,
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
}

impl AdapterInfo {
    /// Human-readable address list for the UI.
    pub fn addresses(&self) -> String {
        let mut v = Vec::new();
        if let Some(a) = self.ipv4 {
            v.push(a.to_string());
        }
        if let Some(a) = self.ipv6 {
            v.push(a.to_string());
        }
        v.join(", ")
    }
}

/// Tells whether the adapter is usable right now. `Err` carries the reason in plain words.
pub trait AdapterProbe: Send + Sync + 'static {
    fn probe(&self) -> Result<AdapterInfo, String>;

    /// From now on look at the adapter called `name`: the user chose another one for Air.
    fn look_at(&self, name: &str);
}

/// The real thing: asks Windows.
pub struct SystemProbe {
    name: parking_lot::RwLock<String>,
}

impl SystemProbe {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: parking_lot::RwLock::new(name.into()),
        }
    }
}

#[cfg(windows)]
impl AdapterProbe for SystemProbe {
    fn probe(&self) -> Result<AdapterInfo, String> {
        use librqbit::dualstack::{BindDevice, Error};
        let name = self.name.read().clone();
        match BindDevice::new_from_name(&name) {
            Ok(bd) => Ok(AdapterInfo {
                name: bd.name().to_owned(),
                index: bd.index().get(),
                ipv4: bd.ipv4(),
                ipv6: bd.ipv6(),
            }),
            Err(Error::AdapterNotFound(_)) => Err(format!("Adapter \"{name}\" not found")),
            Err(Error::AdapterDown(_)) => Err(format!("Adapter \"{name}\" is down")),
            Err(Error::AdapterNoAddress(..)) => {
                Err(format!("Adapter \"{name}\" has no IP address"))
            }
            Err(e) => Err(format!("Adapter \"{name}\": {e}")),
        }
    }

    fn look_at(&self, name: &str) {
        *self.name.write() = name.to_owned();
    }
}

#[cfg(not(windows))]
impl AdapterProbe for SystemProbe {
    fn probe(&self) -> Result<AdapterInfo, String> {
        Err("Binding to a network adapter is available only on Windows".to_owned())
    }

    fn look_at(&self, name: &str) {
        *self.name.write() = name.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, SocketAddrV6};

    #[test]
    fn vpn_adapters_are_told_from_the_ordinary_ones() {
        for (name, description) in [
            ("TorrentVPN", "sing-tun Tunnel"),
            ("wg0", "WireGuard Tunnel"),
            ("Local Area Connection", "OpenVPN Data Channel Offload"),
            ("Ethernet 3", "TAP-Windows Adapter V9"),
            ("NordLynx", "NordLynx Tunnel"),
            ("ProtonVPN", "ProtonVPN Tunnel"),
            ("Tailscale", "Tailscale Tunnel"),
            ("Work", "WAN Miniport (IKEv2)"),
        ] {
            assert!(looks_like_vpn(name, description), "{name} / {description}");
        }
        for (name, description) in [
            ("Ethernet", "Realtek PCIe 2.5GbE Family Controller"),
            ("Wi-Fi", "Intel(R) Wi-Fi 6E AX210 160MHz"),
            ("vEthernet (WSL)", "Hyper-V Virtual Ethernet Adapter"),
            ("Bluetooth", "Bluetooth Device (Personal Area Network)"),
        ] {
            assert!(!looks_like_vpn(name, description), "{name} / {description}");
        }
    }

    #[test]
    fn every_address_of_an_adapter_is_its_own() {
        let air = AdapterAddresses {
            indexes: vec![7],
            addresses: vec![
                IpAddr::from([10, 8, 0, 2]),
                "fd00::2".parse().unwrap(),
                "2001:db8::77".parse().unwrap(),
            ],
        };
        assert!(air.holds("10.8.0.2:8080".parse().unwrap()));
        assert!(air.holds("[::ffff:10.8.0.2]:8080".parse().unwrap()));
        assert!(air.holds("[2001:db8::77]:8080".parse().unwrap()));
        // a link-local address of its interface, even one not in the list
        let ll = SocketAddrV6::new("fe80::1234".parse().unwrap(), 8080, 0, 7);
        assert!(air.holds(SocketAddr::V6(ll)));
        let other = SocketAddrV6::new("fe80::1234".parse().unwrap(), 8080, 0, 3);
        assert!(!air.holds(SocketAddr::V6(other)));
        assert!(!air.holds("192.168.1.5:8080".parse().unwrap()));
    }
}
