//! What the server is started with: the command line, and the same as `BOLTTORRENT_*` environment
//! variables, which is how a container is set up. The command line wins.

use std::{ffi::OsString, path::PathBuf};

use bolttorrent_core::Config;

/// The help of the server's options, shared by both programs.
const HELP: &str = "BoltTorrent server: the engine and the Web UI without a window

  bolttorrent-server [options]            (or: bolttorrent --server [options])

  --data-dir <folder>           where the list, the settings and config.toml are kept
                                default: {SERVER}
                                (the window has its own: {WINDOW})
  --config <file>               another config.toml; the data is where its data_dir says,
                                else in the file's own folder
  --download-dir <folder>       where downloads go
  --webui-password-file <file>  the Web UI password, one line in this file. Without one the
                                server makes a password for each run and prints it
  --webui-username <name>       the Web UI user name (default: admin)
  --webui-address <ip|*>        where the Web UI listens (default: 127.0.0.1, this computer only;
                                * is every address of this computer except the VPN's)
  --webui-port <port>           the Web UI port (default: 8080)
  --restore-list                after \"seeds.json is damaged\": start with its last good copy;
                                the damaged file is kept beside it
  --offline                     for checks: the torrents stay off the network and the Web UI is
                                on 127.0.0.1 only
  --version, --help

  The same as environment variables: BOLTTORRENT_DATA_DIR, BOLTTORRENT_DOWNLOAD_DIR,
  BOLTTORRENT_WEBUI_PASSWORD_FILE, BOLTTORRENT_WEBUI_PASSWORD (the password itself),
  BOLTTORRENT_WEBUI_USERNAME, BOLTTORRENT_WEBUI_ADDRESS, BOLTTORRENT_WEBUI_PORT.
  An option is applied when it is new or has changed since the last start, so what you change
  later in the Web UI stays.

  Stop it with Ctrl+C, the Web UI's Shutdown or `bolttorrent --do quit --config <config.toml>`.
  More: https://github.com/Piwqust/BoltTorrent/blob/main/docs/SERVER.md
";

/// The help as it is on this computer.
pub fn help() -> String {
    HELP.replace("{SERVER}", &default_dir().display().to_string())
        .replace("{WINDOW}", &Config::default_dir().display().to_string())
}

/// The server's own data folder, beside the window's: the window's list is served only when
/// `--data-dir` or `--config` names it.
pub fn default_dir() -> PathBuf {
    Config::default_dir().with_file_name(if cfg!(target_os = "macos") {
        "BoltTorrent Server"
    } else {
        "bolttorrent-server"
    })
}

pub const DATA_DIR: &str = "BOLTTORRENT_DATA_DIR";
pub const DOWNLOAD_DIR: &str = "BOLTTORRENT_DOWNLOAD_DIR";
pub const PASSWORD_FILE: &str = "BOLTTORRENT_WEBUI_PASSWORD_FILE";
/// Taken out of the environment once it is read: the programs the server starts do not get it.
pub const PASSWORD: &str = "BOLTTORRENT_WEBUI_PASSWORD";
pub const USERNAME: &str = "BOLTTORRENT_WEBUI_USERNAME";
pub const ADDRESS: &str = "BOLTTORRENT_WEBUI_ADDRESS";
pub const PORT: &str = "BOLTTORRENT_WEBUI_PORT";

#[derive(Default, Clone, PartialEq)]
pub struct ServerArgs {
    pub data_dir: Option<PathBuf>,
    pub config: Option<PathBuf>,
    pub download_dir: Option<PathBuf>,
    pub password: Option<Password>,
    pub username: Option<String>,
    pub address: Option<String>,
    pub port: Option<u16>,
    pub restore_list: bool,
    pub offline: bool,
    pub version: bool,
    pub help: bool,
}

/// Where the Web UI password comes from.
#[derive(Clone, PartialEq)]
pub enum Password {
    File(PathBuf),
    /// From `BOLTTORRENT_WEBUI_PASSWORD`; never from the command line, which others can read.
    Given(String),
}

fn port(name: &str, v: &str) -> Result<u16, String> {
    v.trim()
        .parse::<u16>()
        .ok()
        .filter(|p| *p >= 1024)
        .ok_or_else(|| format!("{name} accepts a port from 1024 to 65535"))
}

/// Parses the server's options; `--server` itself is taken and ignored, so that
/// `bolttorrent --server ...` hands its whole command line here. The first item is the program.
/// `env`: the environment; an empty variable counts as none (`${VAR:-}` of a compose file).
pub fn parse(
    args: impl IntoIterator<Item = OsString>,
    env: impl Fn(&str) -> Option<OsString>,
) -> Result<ServerArgs, String> {
    let env = |name: &str| env(name).filter(|v| !v.is_empty());
    let text = |v: OsString| v.to_string_lossy().into_owned();
    let mut out = ServerArgs::default();
    let mut password_file = None;
    let mut it = args.into_iter().skip(1);
    while let Some(a) = it.next() {
        let key = text(a);
        let mut value = |what: &str| it.next().ok_or_else(|| format!("{key} requires {what}"));
        match key.as_str() {
            "--server" => {}
            "--help" | "-h" | "/?" => out.help = true,
            "--version" | "-V" => out.version = true,
            "--offline" => out.offline = true,
            "--restore-list" => out.restore_list = true,
            "--data-dir" => out.data_dir = Some(value("a folder")?.into()),
            "--config" => out.config = Some(value("a file path")?.into()),
            "--download-dir" => out.download_dir = Some(value("a folder")?.into()),
            "--webui-password-file" => password_file = Some(PathBuf::from(value("a file path")?)),
            "--webui-username" => out.username = Some(text(value("a user name")?)),
            "--webui-address" => out.address = Some(text(value("an IP address or *")?)),
            "--webui-port" => out.port = Some(port(&key, &text(value("a port")?))?),
            // A password typed on the command line would be in the process list and the shell's
            // history: it is refused, whatever it is called.
            k if k.starts_with("--webui-password") || k.starts_with("--password") => {
                let name = k.split('=').next().unwrap_or(k);
                return Err(format!(
                    "{name}: the password is read from a file, --webui-password-file <file>, or \
                     from the variable {PASSWORD}, never from the command line"
                ));
            }
            other if other.starts_with('-') => return Err(format!("Unknown option: {other}")),
            other => {
                return Err(format!(
                    "{other}: the server takes no files or links on its command line; add them in \
                     the Web UI"
                ));
            }
        }
    }
    out.data_dir = out.data_dir.or_else(|| env(DATA_DIR).map(PathBuf::from));
    out.download_dir = out.download_dir.or_else(|| env(DOWNLOAD_DIR).map(PathBuf::from));
    out.username = out.username.or_else(|| env(USERNAME).map(text));
    out.address = out.address.or_else(|| env(ADDRESS).map(text));
    if out.port.is_none() {
        out.port = env(PORT).map(|v| port(PORT, &text(v))).transpose()?;
    }
    out.password = match (password_file, env(PASSWORD_FILE), env(PASSWORD)) {
        (Some(f), _, _) => Some(Password::File(f)),
        (None, Some(_), Some(_)) => {
            return Err(format!("{PASSWORD_FILE} and {PASSWORD} are both set: keep one of them"));
        }
        (None, Some(f), None) => Some(Password::File(f.into())),
        (None, None, Some(p)) => Some(Password::Given(
            p.into_string()
                .map_err(|_| format!("{PASSWORD} is not readable text"))?,
        )),
        (None, None, None) => None,
    };
    Ok(out)
}
