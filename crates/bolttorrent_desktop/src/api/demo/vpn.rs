//! `--scenario vpns`, `vpnon`, `vpnlost` (issue #75): a computer with two VPN programs, one of them with
//! an adapter and one with a proxy, and a WireGuard file kept in BoltTorrent. In the other scenarios the
//! same page has the demo's one adapter.

use std::path::Path;

use anyhow::{bail, ensure};

use super::{DEMO_ADAPTER, Scenario, State, demo_adapters};
use crate::api::types::{IntakeLink, VpnScope, VpnView, VpnWay, WayKind, WayState};

const FILE: &str = "vpn:nl-ams";
const PROXY: &str = "found:12334";

struct Kept {
    id: String,
    name: String,
    kind: WayKind,
    place: String,
}

#[derive(Default)]
pub struct DemoVpns {
    kept: Vec<Kept>,
    pub looked: bool,
    /// The one in use went away.
    lost: bool,
    /// What the downloads and Air had before a VPN was turned on.
    before: Option<(Option<String>, Option<String>)>,
    made: u32,
}

impl DemoVpns {
    pub fn name_of(&self, way: &str) -> String {
        self.kept.iter().find(|k| k.id == way).map_or_else(|| way.to_owned(), |k| k.name.clone())
    }
}

fn many(s: &State) -> bool {
    matches!(s.opts.scenario, Scenario::Vpns | Scenario::VpnOn | Scenario::VpnLost)
}

pub(super) fn set(s: &mut State) {
    if !many(s) {
        return;
    }
    if s.opts.scenario != Scenario::Vpns {
        s.vpn.looked = true;
        let file = Kept { id: FILE.into(), name: "nl-ams".into(), kind: WayKind::WireGuard, place: "185.65.134.66:51820".into() };
        s.vpn.kept.push(file);
        s.settings.intake_adapter = Some(FILE.into());
    }
    if s.opts.scenario == Scenario::VpnLost {
        s.vpn.lost = true;
        s.intake_link = IntakeLink::Error { reason: "The VPN is not connected".into() };
    }
}

pub(super) fn view(s: &State) -> VpnView {
    let air = s.settings.air_adapter.clone().or_else(|| {
        let there = s.link.is_up() && !many(s);
        there.then(|| DEMO_ADAPTER.to_owned())
    });
    let mut ways: Vec<VpnWay> = Vec::new();
    let mut put = |id: &str, name: &str, kind, place: &str, on: bool, kept| {
        let is = |chosen: &Option<String>| chosen.as_deref() == Some(id);
        let (downloads, in_air) = (is(&s.settings.intake_adapter), is(&air));
        let used = downloads || in_air;
        let state = match kind {
            _ if used && s.vpn.lost => WayState::Lost("The VPN server does not answer".into()),
            WayKind::WireGuard | WayKind::AmneziaWg if !used => WayState::Ready,
            _ if on || used => WayState::On,
            _ => WayState::Off,
        };
        let up = used && state == WayState::On;
        ways.push(VpnWay {
            id: id.into(),
            name: name.into(),
            kind,
            place: place.into(),
            downloads,
            air: in_air,
            kept,
            round_trip_ms: (up && kind != WayKind::Adapter).then_some(38),
            udp: Some(true),
            port: (up && kind == WayKind::WireGuard).then_some(51820),
            seen: up.then_some([185, 65, 134, 12].into()),
            state,
        });
    };
    for k in &s.vpn.kept {
        put(&k.id, &k.name, k.kind, &k.place, true, true);
    }
    if many(s) {
        put("ProtonVPN", "Proton VPN", WayKind::Adapter, "ProtonVPN, 10.2.0.2", true, false);
        put("work", "work", WayKind::Adapter, "work", false, false);
        if s.vpn.looked && !s.vpn.kept.iter().any(|k| k.name == "Hiddify") {
            put(PROXY, "Hiddify", WayKind::Proxy, "127.0.0.1:12334", true, false);
        }
    } else {
        for a in demo_adapters().iter().filter(|a| a.vpn && a.name != "Tailscale") {
            let up = a.up && (a.name != DEMO_ADAPTER || s.link.is_up());
            let place = format!("{}, {}", a.name, a.ipv4.clone().unwrap_or_default());
            put(&a.name, &a.name, WayKind::Adapter, &place, up, false);
        }
    }
    ways.sort_by_key(|w| (!w.used(), w.state == WayState::Off));
    let plain = s.settings.intake_adapter.clone().filter(|a| ["Wi-Fi", "Ethernet"].contains(&a.as_str()));
    let free = s.settings.intake_adapter.is_none() || plain.is_some();
    VpnView {
        system: (free && plain.is_none() && !many(s) && s.link.is_up()).then(|| DEMO_ADAPTER.to_owned()),
        direct: (free && s.vpn.looked).then_some([91, 10, 20, 30].into()),
        plain,
        looked: s.vpn.looked,
        can_leave: !free || s.vpn.before.is_some(),
        ways,
    }
}

fn keep(s: &mut State, name: &str, kind: WayKind, place: &str) -> String {
    s.vpn.made += 1;
    let id = format!("vpn:demo{}", s.vpn.made);
    s.vpn.kept.push(Kept { id: id.clone(), name: name.into(), kind, place: place.into() });
    id
}

pub(super) fn add_file(s: &mut State, path: &Path) -> anyhow::Result<String> {
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    ensure!(!name.contains("wrong"), "This is not a WireGuard file: it has neither [Interface] nor [Peer] with keys");
    let kind = if name.contains("awg") { WayKind::AmneziaWg } else { WayKind::WireGuard };
    Ok(keep(s, &name, kind, "185.65.134.66:51820"))
}

pub(super) fn add_proxy(s: &mut State, typed: &str) -> anyhow::Result<String> {
    ensure!(typed.contains(':'), "Type the proxy's address and port, such as 127.0.0.1:1080");
    ensure!(!typed.ends_with(":1"), "The proxy is not there");
    Ok(keep(s, typed, WayKind::Proxy, typed))
}

pub(super) fn take(s: &mut State, way: &str, scope: VpnScope) -> anyhow::Result<()> {
    let state = view(s).ways.into_iter().find(|w| w.id == way).map(|w| w.state);
    match state {
        None => bail!("This VPN was removed"),
        Some(WayState::Off) => bail!("This VPN is off: turn it on in its program first"),
        _ => {}
    }
    let way = if way == PROXY { keep(s, "Hiddify", WayKind::Proxy, "127.0.0.1:12334") } else { way.to_owned() };
    let now = (s.settings.intake_adapter.clone(), s.settings.air_adapter.clone());
    let before = s.vpn.before.get_or_insert(now).clone();
    s.settings.intake_adapter = if scope == VpnScope::Seeding { before.0.filter(|d| *d != way) } else { Some(way.clone()) };
    if scope != VpnScope::Downloads {
        s.settings.air_adapter = Some(way);
    }
    s.vpn.lost = false;
    s.intake_link = IntakeLink::Up { listen_port: Some(51820) };
    s.emit();
    Ok(())
}

pub(super) fn leave(s: &mut State) {
    let before = s.vpn.before.take().unwrap_or_default();
    (s.settings.intake_adapter, s.settings.air_adapter) = before;
    s.vpn.lost = false;
    s.intake_link = IntakeLink::Up { listen_port: Some(6881) };
    s.emit();
}

pub(super) fn rename(s: &mut State, way: &str, name: &str) -> anyhow::Result<()> {
    let Some(k) = s.vpn.kept.iter_mut().find(|k| k.id == way) else { bail!("This VPN was removed") };
    name.trim().clone_into(&mut k.name);
    Ok(())
}

pub(super) fn remove(s: &mut State, way: &str) -> anyhow::Result<()> {
    ensure!(
        s.settings.intake_adapter.as_deref() != Some(way) && s.settings.air_adapter.as_deref() != Some(way),
        "Torrents go through this VPN: turn it off first"
    );
    s.vpn.kept.retain(|k| k.id != way);
    Ok(())
}
