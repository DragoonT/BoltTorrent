//! `config.toml`: which adapter to bind to and a few network knobs.

use std::{
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    str::FromStr,
    sync::OnceLock,
};

use anyhow::Context;
use serde::{Deserialize, Serialize};

/// A DNS server: `1.1.1.1` (port 53) or `10.0.0.2:5353`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DnsServer(pub SocketAddr);

impl FromStr for DnsServer {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let s = s.trim();
        if let Ok(a) = s.parse::<SocketAddr>() {
            return Ok(Self(a));
        }
        s.parse::<IpAddr>()
            .map(|ip| Self(SocketAddr::new(ip, 53)))
            .map_err(|_| {
                format!("\"{s}\" is not a valid DNS server address (for example, 1.1.1.1 or 10.0.0.2:5353)")
            })
    }
}

impl Serialize for DnsServer {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        if self.0.port() == 53 {
            ser.serialize_str(&self.0.ip().to_string())
        } else {
            ser.serialize_str(&self.0.to_string())
        }
    }
}

impl<'de> Deserialize<'de> for DnsServer {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let s = String::deserialize(de)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Name of Air's network adapter, as shown in "Network Connections" (for example `TorrentVPN`).
    /// On macOS: the network service's name, `utun4`, or the tunnel's own IPv4 address. On Linux: the
    /// interface's name (`wg0`), letter case included.
    /// Empty: none is chosen and Air is off, whatever adapters there are (how the server begins).
    pub interface: String,
    /// A WireGuard or AmneziaWG file that BoltTorrent connects by itself: all torrents go through it, from
    /// before the first connection, and wait while it is down. For a server, where nobody chooses it in a
    /// window. A relative one starts at the config file's folder.
    pub vpn: Option<PathBuf>,
    /// TCP port for incoming peer connections, on the adapter's address. 0 = pick any free port
    /// (default). Set a number only if the bridge forwards that port to this computer.
    pub listen_port: u16,
    /// Intake's incoming peer port on the regular network. 0 = pick a free port.
    pub intake_listen_port: u16,
    /// Port reported to the tracker when the VPN forwards a different external port.
    pub announce_port: Option<u16>,
    /// DNS servers for tracker hostnames. Queries go through the adapter, never through
    /// the system resolver.
    pub dns: Vec<DnsServer>,
    /// Also use the adapter's IPv6 address. Off by default: most tunnels carry IPv4 only.
    pub ipv6: bool,
    /// Upload speed limit in KiB/s. Unlimited when absent.
    pub upload_limit_kib: Option<u32>,
    /// Upload limit in Quiet mode, in KiB/s.
    pub quiet_upload_kib: u32,
    /// Exactly 8 characters, e.g. `-qB4650-`. Only if the tracker rejects BoltTorrent's own
    /// (`identity.rs`). The peer id alone: the User-Agent says BoltTorrent all the same.
    pub peer_id_prefix: Option<String>,
    /// How often the adapter is checked, in milliseconds.
    pub check_interval_ms: u64,
    /// Where the settings, the list of torrents and the resume data live.
    /// Default: `%APPDATA%\bolttorrent`; macOS: `~/Library/Application Support/BoltTorrent`; Linux:
    /// `~/.local/share/bolttorrent`.
    /// A relative one starts at the config file's folder: "." is that folder itself.
    pub data_dir: Option<PathBuf>,
    /// DHT for public torrents, on the adapter's address. Bootstrap names are resolved with
    /// `dns` through the adapter. Never used for private torrents. The window can switch it;
    /// this is the value until it does.
    pub dht: bool,
    /// uTP (BitTorrent over UDP) next to TCP, on the adapter's address. The window can switch
    /// it; this is the value until it does.
    pub utp: bool,
    /// How long to wait for a peer connection, in seconds. The library's default when absent.
    pub peer_connect_timeout_secs: Option<u64>,
    /// How long a peer may stay silent, in seconds. The library's default when absent.
    pub peer_read_write_timeout_secs: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            interface: "TorrentVPN".to_owned(),
            vpn: None,
            listen_port: 0,
            intake_listen_port: 0,
            announce_port: None,
            dns: vec![DnsServer(SocketAddr::from(([1, 1, 1, 1], 53)))],
            ipv6: false,
            upload_limit_kib: None,
            quiet_upload_kib: 256,
            peer_id_prefix: None,
            check_interval_ms: 1000,
            data_dir: None,
            dht: false,
            utp: false,
            peer_connect_timeout_secs: None,
            peer_read_write_timeout_secs: None,
        }
    }
}

const TEMPLATE: &str = r#"# bolttorrent settings. Restart the program after editing.

# Air uses this adapter for trackers, DNS and peers. Use the name from "Network Connections".
# When the adapter disappears, Air waits for it and Intake stays online. "" switches Air off.
# This value applies until you pick an adapter in the window (Settings, Network).
interface = "TorrentVPN"

# A WireGuard or AmneziaWG file from your VPN provider, next to this one or with its whole path.
# BoltTorrent connects it by itself, and every torrent goes through it. While the VPN is down
# the torrents wait: nothing goes around it. In the window: Settings, VPN.
# vpn = "wg0.conf"

# Air's TCP port for incoming connections on the adapter. 0 = any free port.
# Set a number only if your bridge forwards that port to this computer. (Windows reserves
# some port ranges for Hyper-V/WSL; if the port is unavailable, a random one is used.)
listen_port = 0

# Intake's incoming peer port on the regular network. 0 = pick a free port.
intake_listen_port = 0

# Air's port reported to the tracker, only if the VPN forwards another external port.
# announce_port = 51413

# Air's DNS servers for tracker names. Queries are sent through the adapter.
# Address or address:port, e.g. "1.1.1.1" or "172.31.254.2:5353".
dns = ["1.1.1.1"]

# Use the adapter's IPv6 address as well (most tunnels carry IPv4 only).
ipv6 = false

# Upload limit in KiB/s (remove the line for unlimited).
# upload_limit_kib = 4096

# Upload limit in Quiet mode, in KiB/s.
# quiet_upload_kib = 256

# Only if a tracker rejects the client: an 8-character peer id prefix, for downloads and for seeding
# through a VPN. The User-Agent stays BoltTorrent's.
# peer_id_prefix = "-qB4650-"

# Where the torrent list and resume data are kept (default: %APPDATA%\bolttorrent, or the folder
# bolttorrent-data next to a portable bolttorrent.exe).
# data_dir = "D:\\bolttorrent-data"

# DHT for public torrents only. The DHT socket and DNS lookups for bootstrap
# nodes use the adapter. The DNS servers come from `dns`.
# This value applies until you change the setting in the window.
dht = false

# Use uTP (BitTorrent over UDP) alongside TCP. Both bind to the adapter address.
# This value applies until you change the setting in the window.
utp = false

# Seconds to wait for a peer connection. Omit to use the library default.
# peer_connect_timeout_secs = 10

# Seconds of peer inactivity before closing the connection. Omit to use the library default.
# peer_read_write_timeout_secs = 30
"#;

/// The file as it is first written, in the words of the system it is on. On macOS a tunnel's `utun`
/// number is another one after every reconnect, its address is not.
fn template() -> std::borrow::Cow<'static, str> {
    let (name, folder, other_folder) = if cfg!(target_os = "macos") {
        (
            "Use the VPN's name from System Settings,\n\
             # or the tunnel's own address, e.g. \"172.31.254.1\" (\"utun4\" works too, but macOS gives\n\
             # a tunnel another number after every reconnect).\n",
            "~/Library/Application Support/BoltTorrent",
            "/Volumes/Data/bolttorrent",
        )
    } else if cfg!(target_os = "linux") {
        (
            "Use its name as \"ip address\"\n# shows it, e.g. \"wg0\", \"tun0\" or \"proton0\".\n",
            "~/.local/share/bolttorrent",
            "/mnt/data/bolttorrent",
        )
    } else {
        return TEMPLATE.into();
    };
    TEMPLATE
        .replace("Use the name from \"Network Connections\".\n", name)
        .replace(
            " (Windows reserves\n# some port ranges for Hyper-V/WSL; if the port is unavailable, a random one is used.)",
            "\n# If the port is unavailable, a random one is used.",
        )
        .replace(", or the folder\n# bolttorrent-data next to a portable bolttorrent.exe", "")
        .replace("%APPDATA%\\bolttorrent", folder)
        .replace("D:\\\\bolttorrent-data", other_folder)
        .into()
}

/// How a full path begins, for the messages that ask for one.
pub const EXAMPLE_DIR: &str = if cfg!(target_os = "macos") {
    "/Users/you/"
} else if cfg!(target_os = "linux") {
    "/home/you/"
} else {
    "D:\\"
};

/// A link whose file is not there (Home Manager's store, a folder of dotfiles) is no first start: a new file of defaults
/// would be written where it leads, without the VPN that was in it.
fn ensure_leads_somewhere(path: &Path) -> anyhow::Result<()> {
    anyhow::ensure!(
        path.exists() || !path.is_symlink(),
        "{} is a link to a file that is not there",
        path.display()
    );
    Ok(())
}

/// See `Config::keep_in`.
static OWN_DIR: OnceLock<PathBuf> = OnceLock::new();

impl Config {
    /// A portable copy of Windows: `dir` is the default folder of this process from here on. Said once, at
    /// the start, before anybody asks for `default_dir`.
    pub fn keep_in(dir: PathBuf) {
        let _ = OWN_DIR.set(dir);
    }

    /// The folder of a portable copy (`keep_in`).
    pub fn own_dir() -> Option<&'static Path> {
        OWN_DIR.get().map(PathBuf::as_path)
    }

    /// A portable copy's own folder, else `%APPDATA%\bolttorrent`; macOS: `~/Library/Application Support/BoltTorrent`;
    /// Linux: `$XDG_DATA_HOME/bolttorrent` or `~/.local/share/bolttorrent` (or
    /// `./bolttorrent-data` when the system does not say where that is).
    pub fn default_dir() -> PathBuf {
        if let Some(own) = Self::own_dir() {
            return own.to_owned();
        }
        let base = if cfg!(target_os = "macos") {
            std::env::home_dir().map(|h| h.join("Library/Application Support/BoltTorrent"))
        } else if cfg!(target_os = "linux") {
            xdg_dir("XDG_DATA_HOME", ".local/share")
        } else {
            std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("bolttorrent"))
        };
        base.unwrap_or_else(|| PathBuf::from("bolttorrent-data"))
    }

    /// The window's `config.toml` when nobody names another: in `default_dir`. On Linux (issue #187) in
    /// `$XDG_CONFIG_HOME/bolttorrent` or `~/.config/bolttorrent`, apart from the list; one that lies beside the
    /// list, as up to 2.9.3, is read there for as long as there is none in the new place. Nothing is moved.
    pub fn default_file() -> PathBuf {
        let apart = (cfg!(target_os = "linux") && Self::own_dir().is_none())
            .then(|| xdg_dir("XDG_CONFIG_HOME", ".config"))
            .flatten();
        file_of(apart.as_deref(), &Self::default_dir())
    }

    pub fn data_dir(&self) -> PathBuf {
        self.data_dir.clone().unwrap_or_else(Self::default_dir)
    }

    /// The first `config.toml` of a server (`bolttorrent-server`): Air is off until an adapter is
    /// written into it, and the data folder is named, so the window can open the same folder.
    pub fn create_for_server(path: &Path, data_dir: &Path) -> anyhow::Result<()> {
        ensure_leads_somewhere(path)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("cannot create {}", dir.display()))?;
        }
        // "." and not the path: the folder may be moved, or be a container's volume.
        let own = std::path::absolute(path).ok().is_some_and(|p| {
            p.parent().map(Path::to_path_buf) == std::path::absolute(data_dir).ok()
        });
        let dir = toml::Value::String(if own {
            ".".to_owned()
        } else {
            data_dir.display().to_string()
        });
        let text: String = template()
            .lines()
            .map(|line| match line {
                "interface = \"TorrentVPN\"" => "interface = \"\"\n".to_owned(),
                l if l.starts_with("# data_dir = ") => format!("data_dir = {dir}\n"),
                l => format!("{l}\n"),
            })
            .collect();
        std::fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
    }

    /// Reads the file; writes the commented default one first when it does not exist.
    pub fn load_or_create(path: &Path) -> anyhow::Result<Self> {
        ensure_leads_somewhere(path)?;
        if !path.exists() {
            if let Some(dir) = path.parent() {
                create_own(dir).with_context(|| format!("cannot create {}", dir.display()))?;
            }
            std::fs::write(path, template().as_bytes())
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let mut cfg: Self =
            toml::from_str(&text).with_context(|| format!("error in {}", path.display()))?;
        cfg.validate()?;
        // From the file's own folder, not from wherever the program was started.
        if let Some(own) = std::path::absolute(path)?.parent() {
            for part in [&mut cfg.data_dir, &mut cfg.vpn].into_iter().flatten().filter(|p| p.is_relative()) {
                *part = std::path::absolute(own.join(&*part))?;
            }
            // The folder was moved with the file in it: the one beside this config.toml is the one that is meant.
            if let Some(vpn) = &mut cfg.vpn
                && !vpn.exists()
                && let Some(beside) = vpn.file_name().map(|n| own.join(n)).filter(|p| p.is_file())
            {
                *vpn = beside;
            }
        }
        Ok(cfg)
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.quiet_upload_kib > 0,
            "`quiet_upload_kib` must be positive"
        );
        if let Some(p) = &self.peer_id_prefix
            && (p.len() != 8 || !p.is_ascii())
        {
            anyhow::bail!("`peer_id_prefix` must be exactly 8 ASCII characters");
        }
        for (name, value) in [
            ("peer_connect_timeout_secs", self.peer_connect_timeout_secs),
            (
                "peer_read_write_timeout_secs",
                self.peer_read_write_timeout_secs,
            ),
        ] {
            anyhow::ensure!(value != Some(0), "`{name}` must be positive");
        }
        Ok(())
    }
}

/// Our folder in the one that `var` names, or in `usual` of the home folder. A relative one counts for nothing, as
/// the specification says.
fn xdg_dir(var: &str, usual: &str) -> Option<PathBuf> {
    let named = std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute());
    named.or_else(|| std::env::home_dir().map(|h| h.join(usual))).map(|p| p.join("bolttorrent"))
}

/// See `Config::default_file`. A link that leads nowhere is there, and so is what cannot be looked at: the start says
/// what is wrong with it. Other settings in its place could be some without the VPN.
fn file_of(apart: Option<&Path>, data: &Path) -> PathBuf {
    let is_there = |p: &Path| !matches!(p.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound);
    let beside = data.join("config.toml");
    match apart.map(|dir| dir.join("config.toml")) {
        Some(apart) if is_there(&apart) || !is_there(&beside) => apart,
        _ => beside,
    }
}

/// Makes the folder of the settings and the list. Homes on Linux are often open to the other users
/// of the computer: what somebody downloads is for nobody else to read. One that is there stays as it is.
pub fn create_own(dir: &Path) -> std::io::Result<()> {
    let mut new = std::fs::DirBuilder::new();
    #[cfg(target_os = "linux")]
    std::os::unix::fs::DirBuilderExt::mode(&mut new, 0o700);
    new.recursive(true).create(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_parses_and_equals_defaults() {
        let cfg: Config = toml::from_str(TEMPLATE).unwrap();
        cfg.validate().unwrap();
        let d = Config::default();
        assert_eq!(cfg.interface, d.interface);
        assert_eq!(cfg.listen_port, d.listen_port);
        assert_eq!(cfg.intake_listen_port, d.intake_listen_port);
        assert_eq!(cfg.dns, d.dns);
        assert_eq!((cfg.dht, cfg.utp), (d.dht, d.utp));
        assert_eq!(cfg.peer_connect_timeout_secs, None);
        assert_eq!(cfg.peer_read_write_timeout_secs, None);
    }

    /// Nothing about Windows is written on a Mac or on Linux, and what is written is read back.
    #[cfg(unix)]
    #[test]
    fn the_first_file_speaks_of_the_system_it_is_on() {
        let text = template();
        for word in ["Windows", "Network Connections", "APPDATA", "D:", "portable"] {
            assert!(!text.contains(word), "{word}: {text}");
        }
        assert!(EXAMPLE_DIR.starts_with('/'));
        let cfg: Config = toml::from_str(&text).unwrap();
        assert_eq!(cfg.interface, Config::default().interface);
    }

    #[test]
    fn network_switches_and_peer_timeouts() {
        let cfg: Config = toml::from_str(
            "dht = true\nutp = true\npeer_connect_timeout_secs = 5\npeer_read_write_timeout_secs = 20",
        )
        .unwrap();
        cfg.validate().unwrap();
        assert!(cfg.dht && cfg.utp);
        assert_eq!(cfg.peer_connect_timeout_secs, Some(5));
        assert_eq!(cfg.peer_read_write_timeout_secs, Some(20));
        let zero: Config = toml::from_str("peer_connect_timeout_secs = 0").unwrap();
        assert!(zero.validate().is_err());
    }

    #[test]
    fn dns_servers_accept_address_with_or_without_port() {
        let cfg: Config = toml::from_str(r#"dns = ["9.9.9.9", "10.0.0.2:5353"]"#).unwrap();
        assert_eq!(cfg.dns[0].0, "9.9.9.9:53".parse().unwrap());
        assert_eq!(cfg.dns[1].0, "10.0.0.2:5353".parse().unwrap());
        assert!(toml::from_str::<Config>(r#"dns = ["not an address"]"#).is_err());
        // and it is written back the same way
        let text = toml::to_string(&cfg).unwrap();
        assert!(
            text.contains("\"9.9.9.9\"") && text.contains("\"10.0.0.2:5353\""),
            "{text}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_folder_of_the_list_is_the_users_alone() {
        use std::os::unix::fs::PermissionsExt as _;
        let home = tempfile::tempdir().unwrap();
        let mode = |dir: &Path| std::fs::metadata(dir).unwrap().permissions().mode() & 0o777;
        std::fs::set_permissions(home.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        let dir = home.path().join("share/bolttorrent");
        Config::load_or_create(&dir.join("config.toml")).unwrap();
        assert_eq!((mode(&dir), mode(home.path())), (0o700, 0o755));
    }

    /// Issue #187.
    #[test]
    fn the_config_lies_apart_from_the_list_unless_it_is_beside_it_already() {
        let home = tempfile::tempdir().unwrap();
        let (apart, data) = (home.path().join("config"), home.path().join("share"));
        let (new, old) = (apart.join("config.toml"), data.join("config.toml"));
        let now = || file_of(Some(&apart), &data);
        assert_eq!(now(), new, "a first start");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("seeds.json"), "{}").unwrap();
        assert_eq!(now(), new, "a list without one");
        std::fs::write(&old, "").unwrap();
        assert_eq!(now(), old, "it stays where it was");
        Config::load_or_create(&new).unwrap();
        assert_eq!(now(), new, "one in the new place is the one that is meant");
        std::fs::remove_file(&old).unwrap();
        assert_eq!(now(), new);
        assert_eq!(file_of(None, &data), old, "Windows and a Mac");
    }

    /// Home Manager keeps it as a link into its store.
    #[cfg(unix)]
    #[test]
    fn a_link_counts_even_when_it_leads_nowhere() {
        let home = tempfile::tempdir().unwrap();
        let (apart, data) = (home.path().join("config"), home.path().join("share"));
        for dir in [&apart, &data] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(data.join("config.toml"), "").unwrap();
        let (link, store) = (apart.join("config.toml"), home.path().join("store.toml"));
        std::os::unix::fs::symlink(&store, &link).unwrap();
        assert_eq!(file_of(Some(&apart), &data), link);
        for made in [Config::load_or_create(&link).map(drop), Config::create_for_server(&link, &data)] {
            assert!(made.unwrap_err().to_string().contains("is a link to a file that is not there"));
        }
        assert!(!store.exists(), "no defaults in place of the settings");
        std::fs::write(&store, "interface = \"wg0\"\nvpn = \"wg0.conf\"").unwrap();
        let cfg = Config::load_or_create(&link).unwrap();
        assert_eq!((cfg.interface.as_str(), cfg.vpn), ("wg0", Some(apart.join("wg0.conf"))));
        assert!(link.is_symlink(), "it is only read");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_window_looks_where_the_desktop_keeps_settings() {
        let (file, dir) = (Config::default_file(), Config::default_dir());
        assert!(file.ends_with("bolttorrent/config.toml") && dir.ends_with("bolttorrent"));
        assert!(file.parent() == Some(&*dir) || file.starts_with(xdg_dir("XDG_CONFIG_HOME", ".config").unwrap()));
    }

    /// Whatever adapters this computer has, none of them is Air's then.
    #[test]
    fn an_empty_interface_switches_air_off() {
        use crate::AdapterProbe as _;
        for name in ["", " "] {
            let cfg = Config {
                interface: name.into(),
                ..Default::default()
            };
            cfg.validate().unwrap();
            let why = crate::SystemProbe::new(cfg.interface).probe().unwrap_err();
            assert_eq!(why, crate::adapter::NO_ADAPTER);
        }
    }

    #[test]
    fn a_vpn_file_moved_with_the_config_is_found_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let (old, file) = (dir.path().join("old").join("wg0.conf"), dir.path().join("config.toml"));
        std::fs::write(&file, format!("vpn = '{}'", old.display())).unwrap();
        assert_eq!(Config::load_or_create(&file).unwrap().vpn, Some(old.clone()), "nowhere: it is told of");
        std::fs::write(dir.path().join("wg0.conf"), "").unwrap();
        assert_eq!(Config::load_or_create(&file).unwrap().vpn, Some(dir.path().join("wg0.conf")));
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, "").unwrap();
        assert_eq!(Config::load_or_create(&file).unwrap().vpn, Some(old));
    }

    #[test]
    fn a_server_begins_with_air_off_and_its_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("a server's \"data\"");
        let file = dir.path().join("new").join("config.toml");
        Config::create_for_server(&file, &data).unwrap();
        let cfg = Config::load_or_create(&file).unwrap();
        assert_eq!((cfg.interface.as_str(), cfg.data_dir()), ("", data));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("# Air uses this adapter"), "the comments are there: {text}");
        assert_eq!(cfg.dns, Config::default().dns);

        // in the data folder itself the two move together
        let (old, new) = (dir.path().join("old"), dir.path().join("moved"));
        Config::create_for_server(&old.join("config.toml"), &old).unwrap();
        std::fs::rename(&old, &new).unwrap();
        let cfg = Config::load_or_create(&new.join("config.toml")).unwrap();
        assert_eq!((cfg.data_dir(), cfg.vpn), (new.clone(), None));
        // A file of a VPN is looked for there too.
        let text = std::fs::read_to_string(new.join("config.toml")).unwrap();
        std::fs::write(new.join("config.toml"), text.replace("# vpn = ", "vpn = ")).unwrap();
        assert_eq!(Config::load_or_create(&new.join("config.toml")).unwrap().vpn, Some(new.join("wg0.conf")));
    }
}
