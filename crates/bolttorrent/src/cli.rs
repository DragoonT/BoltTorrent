//! Command line. The program is meant to be started by double click, so every option is
//! optional; the ones below exist for checks and for running without a window.

use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct Args {
    /// Run without a window (no UI at all).
    pub headless: bool,
    pub config: Option<PathBuf>,
    /// `--add <file.torrent> <folder>`; may be repeated.
    pub add: Vec<(PathBuf, PathBuf)>,
    /// Headless only: exit after this many seconds.
    pub run_for: Option<u64>,
    /// Headless only: write the current state as JSON to this file every second.
    pub status_file: Option<PathBuf>,
    /// `--demo up|down|empty|add|error|remove|details`: show the window with made-up data (no engine
    /// data is used).
    pub demo: Option<String>,
    /// `--theme auto|light|dark`: auto (default) follows Windows.
    pub theme: Option<String>,
    /// Open the window far outside the screen without taking focus (for automatic checks).
    pub offscreen: bool,
    pub help: bool,
}

pub const HELP: &str = "bolttorrent: раздача своих торрентов только через выбранный сетевой адаптер

  bolttorrent-classic.exe               открыть окно (прежнее окно; основное — bolttorrent.exe)
  --config <файл>                    свой config.toml (по умолчанию %APPDATA%\\bolttorrent\\config.toml)
  --add <файл.torrent> <папка>       добавить раздачу при запуске (можно несколько раз)
  --headless                         без окна; остановить: Ctrl+C
  --run-for <секунд>                 только с --headless: выйти через N секунд
  --status-file <файл>               только с --headless: писать состояние в JSON каждую секунду
  --demo up|down|empty|add|error|remove|details
                                     показать окно с примерными данными (настоящие раздачи не затрагиваются)
  --theme auto|light|dark            оформление окна (по умолчанию как в Windows)
  --offscreen                        открыть окно за пределами экрана, без фокуса (для автоматических проверок)
  --help                             эта справка
";

pub fn parse(args: impl IntoIterator<Item = std::ffi::OsString>) -> Result<Args, String> {
    let mut out = Args::default();
    let mut it = args.into_iter().skip(1);
    while let Some(a) = it.next() {
        let key = a.to_string_lossy().into_owned();
        let mut value = |what: &str| {
            it.next()
                .ok_or_else(|| format!("после {key} нужно указать {what}"))
        };
        match key.as_str() {
            "--headless" => out.headless = true,
            "--offscreen" => out.offscreen = true,
            "--demo" => {
                let v = value("up, down, empty, add, error, remove или details")?
                    .to_string_lossy()
                    .into_owned();
                if !crate::demo::KINDS.contains(&v.as_str()) {
                    return Err(
                        "--demo: допустимо up, down, empty, add, error, remove или details"
                            .to_owned(),
                    );
                }
                out.demo = Some(v);
            }
            "--theme" => {
                let v = value("auto, light или dark")?
                    .to_string_lossy()
                    .into_owned();
                if !["auto", "light", "dark"].contains(&v.as_str()) {
                    return Err("--theme: допустимо auto, light или dark".to_owned());
                }
                out.theme = Some(v);
            }
            "--help" | "-h" | "/?" => out.help = true,
            "--config" => out.config = Some(PathBuf::from(value("файл")?)),
            "--status-file" => out.status_file = Some(PathBuf::from(value("файл")?)),
            "--run-for" => {
                out.run_for = Some(
                    value("число секунд")?
                        .to_string_lossy()
                        .parse()
                        .map_err(|_| "--run-for: нужно целое число секунд".to_owned())?,
                )
            }
            "--add" => {
                let t = PathBuf::from(value("файл .torrent")?);
                let f = PathBuf::from(value("папку с файлами")?);
                out.add.push((t, f));
            }
            other => return Err(format!("неизвестный параметр: {other}")),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(args: &[&str]) -> Result<Args, String> {
        parse(
            std::iter::once("bolttorrent")
                .chain(args.iter().copied())
                .map(Into::into),
        )
    }

    #[test]
    fn parses_options() {
        let a = p(&[
            "--headless",
            "--run-for",
            "5",
            "--add",
            "a.torrent",
            "D:\\x",
        ])
        .unwrap();
        assert!(a.headless);
        assert_eq!(a.run_for, Some(5));
        assert_eq!(a.add.len(), 1);
    }

    #[test]
    fn parses_theme() {
        assert_eq!(
            p(&["--theme", "dark"]).unwrap().theme.as_deref(),
            Some("dark")
        );
        assert!(p(&["--theme", "pink"]).is_err());
        assert!(p(&["--demo", "error", "--theme", "light"]).is_ok());
        assert!(p(&["--demo", "details"]).is_ok());
        assert!(p(&["--demo", "nope"]).is_err());
    }

    #[test]
    fn rejects_unknown() {
        assert!(p(&["--nope"]).is_err());
        assert!(p(&["--add", "only-one"]).is_err());
    }
}
