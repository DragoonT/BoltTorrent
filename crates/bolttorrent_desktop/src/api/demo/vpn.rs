//! `--scenario vpns`, `vpnon`, `vpnlost`, `vpngone`, `vpnpast` (issue #75): a computer with two VPN programs, one of
//! them with an adapter and one with a proxy, and a WireGuard file kept in BoltTorrent. In the other scenarios
//! the same page has the demo's one adapter.
//!
//! What a file is called says how it is: `wrong` is no WireGuard file, `silent` never answers, `same` has the
//! usual address at its other end, `mute` is one nobody can say the address of.

use std::path::Path;

use anyhow::{bail, ensure};

use super::{DEMO_ADAPTER, Scenario, State, demo_adapters};
use crate::api::types::{Hides, IntakeLink, VpnScope, VpnView, VpnWay, WayKind, WayState};

const FILE: &str = "vpn:nl-ams";
const PROXY: &str = "found:12334";
const USUAL: [u8; 4] = [91, 10, 20, 30];

/// What the downloads and Air are bound to.
type Chosen = (Option<String>, Option<String>);

enum Was {
    Chosen(Chosen, Option<Chosen>),
    Removed(usize, Kept),
}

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
    /// The program of the one in use lets torrents past it.
    pub past: bool,
    pub given_up: bool,
    /// What the downloads and Air had before a VPN was turned on.
    before: Option<Chosen>,
    last: Option<Was>,
    made: u32,
}

impl DemoVpns {
    pub fn name_of(&self, way: &str) -> String {
        let kept = self.kept.iter().find(|k| k.id == way).map(|k| k.name.clone());
        let removed = || way.starts_with("vpn:").then(|| "VPN".to_owned());
        kept.or_else(removed).unwrap_or_else(|| way.to_owned())
    }
}

fn many(s: &State) -> bool {
    s.opts.scenario.vpns()
}

pub(super) fn set(s: &mut State) {
    if !many(s) {
        return;
    }
    if s.opts.scenario == Scenario::VpnPast {
        (s.vpn.looked, s.vpn.past) = (true, true);
        s.settings.intake_adapter = Some(keep(s, "v2rayN", WayKind::Proxy, "127.0.0.1:10808"));
    } else if s.opts.scenario == Scenario::VpnGone {
        s.vpn.looked = true;
        s.settings.intake_adapter = Some("vpn:gone".into());
        s.intake_link = IntakeLink::Error { reason: "The VPN is not connected".into() };
    } else if s.opts.scenario != Scenario::Vpns {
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
        let seen = up.then_some([185, 65, 134, 12]).filter(|_| !name.contains("mute"));
        let seen = if name.contains("same") { seen.map(|_| USUAL) } else { seen };
        ways.push(VpnWay {
            id: id.into(),
            name: name.into(),
            kind,
            place: place.into(),
            downloads,
            air: in_air,
            kept,
            round_trip_ms: (up && kind != WayKind::Adapter).then_some(38),
            udp: Some(!name.contains("tcp")),
            port: (up && kind == WayKind::WireGuard).then_some(51820),
            asked: up && s.vpn.looked,
            hides: match seen.filter(|_| s.vpn.looked && up) {
                _ if s.vpn.past && up => Hides::Past,
                Some(USUAL) => Hides::No,
                Some(_) => Hides::Yes,
                None => Hides::Unknown,
            },
            seen: seen.map(Into::into),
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
    if let Some(id) = s.settings.intake_adapter.as_ref().filter(|id| id.starts_with("vpn:") && !ways.iter().any(|w| w.id == **id)) {
        ways.push(VpnWay {
            id: id.clone(),
            name: String::new(),
            kind: WayKind::Adapter,
            place: String::new(),
            state: WayState::Gone,
            downloads: true,
            air: air.as_ref() == Some(id),
            kept: false,
            round_trip_ms: None,
            udp: None,
            port: None,
            seen: None,
            asked: false,
            hides: Hides::Unknown,
        });
    }
    ways.sort_by_key(|w| (!w.used(), w.state == WayState::Off));
    let plain = s.settings.intake_adapter.clone().filter(|a| ["Wi-Fi", "Ethernet"].contains(&a.as_str()));
    let free = s.settings.intake_adapter.is_none() || plain.is_some();
    VpnView {
        system: (free && plain.is_none() && !many(s) && s.link.is_up()).then(|| DEMO_ADAPTER.to_owned()),
        direct: (free && s.vpn.looked).then_some(USUAL.into()),
        plain,
        looked: s.vpn.looked,
        can_leave: !free || s.vpn.before.is_some(),
        exposes: !free && (many(s) || !s.link.is_up()),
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
    ensure!(!s.vpn.given_up, "Connecting was cancelled");
    let there = view(s).ways.into_iter().find(|w| w.id == way);
    match there {
        None => bail!("This VPN was removed"),
        Some(w) if w.state == WayState::Off => bail!("This VPN is off: turn it on in its program first"),
        Some(w) if w.name.contains("silent") => bail!("The VPN server does not answer"),
        _ => {}
    }
    let way = if way == PROXY { keep(s, "Hiddify", WayKind::Proxy, "127.0.0.1:12334") } else { way.to_owned() };
    let now = (s.settings.intake_adapter.clone(), s.settings.air_adapter.clone());
    s.vpn.last = Some(Was::Chosen(now.clone(), s.vpn.before.clone()));
    let before = s.vpn.before.get_or_insert(now).clone();
    s.settings.intake_adapter = if scope == VpnScope::Seeding { before.0.filter(|d| *d != way) } else { Some(way.clone()) };
    if scope != VpnScope::Downloads {
        s.settings.air_adapter = Some(way);
    }
    (s.vpn.lost, s.vpn.past) = (false, false);
    s.intake_link = IntakeLink::Up { listen_port: Some(51820) };
    s.emit();
    Ok(())
}

pub(super) fn leave(s: &mut State) {
    let now = (s.settings.intake_adapter.clone(), s.settings.air_adapter.clone());
    let before = s.vpn.before.take();
    s.vpn.last = Some(Was::Chosen(now, before.clone()));
    bind(s, before.unwrap_or_default());
}

fn bind(s: &mut State, to: Chosen) {
    (s.settings.intake_adapter, s.settings.air_adapter) = to;
    (s.vpn.lost, s.vpn.past) = (false, false);
    s.intake_link = IntakeLink::Up { listen_port: Some(6881) };
    s.emit();
}

pub(super) fn undo(s: &mut State) -> anyhow::Result<()> {
    match s.vpn.last.take() {
        None => bail!("There is nothing to take back any more"),
        Some(Was::Removed(at, kept)) => s.vpn.kept.insert(at, kept),
        Some(Was::Chosen(now, before)) => {
            s.vpn.before = before;
            bind(s, now);
        }
    }
    Ok(())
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
    if let Some(at) = s.vpn.kept.iter().position(|k| k.id == way) {
        s.vpn.last = Some(Was::Removed(at, s.vpn.kept.remove(at)));
    }
    Ok(())
}
