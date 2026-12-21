//! What the layout check looks at. Nothing here names a dialog or a page: the lists are the
//! program's own (`--open`, the Settings sections, the details' tabs, `--toast`, `--scenario`), and
//! the table of `tools\gpui-shots.ps1`, where every view has a picture.

use std::{collections::BTreeSet, path::PathBuf};

use crate::{
    api::{
        Backend as _, Kind,
        demo::{DemoBackend, DemoOptions, Scenario},
    },
    cli::{self, Args},
    model::{DetailsTab, SettingsSection},
};

/// The table of pictures: `"name" = "look=classic&open=details&tab=3"`.
const SHOTS: &str = include_str!("../../../../../tools/gpui-shots.ps1");

/// What of a picture changes no text's place: every scene is laid out in all sizes, and a theme is
/// only colours.
const SAME: [&str; 3] = ["theme", "preset", "appearance"];

/// What a scene opens in the window it shares with others; the rest is the window's own.
const OPENS: [&str; 8] = ["open", "section", "tab", "pick", "mode", "rss", "q", "src"];

/// A scene: the window's command line, as in the table.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scene(pub String);

impl Scene {
    pub fn new(args: &str) -> Scene {
        let mut keys: Vec<&str> = args
            .split('&')
            .filter(|a| !a.is_empty() && !SAME.contains(&a.split('=').next().unwrap_or_default()))
            .collect();
        // Tablo out of the box, unless the scene says otherwise.
        if !keys.iter().any(|k| k.starts_with("look=")) {
            keys.push("look=tablo");
        }
        keys.sort();
        Scene(keys.join("&"))
    }

    fn value(&self, key: &str) -> Option<&str> {
        self.0.split('&').filter_map(|a| a.split_once('=')).find(|a| a.0 == key).map(|a| a.1)
    }

    pub fn open(&self) -> &str {
        self.value("open").unwrap_or_default()
    }

    /// The scene without what it opens: scenes with the same rest need one window.
    pub fn base(&self) -> String {
        let own = |a: &&str| !OPENS.contains(&a.split('=').next().unwrap_or_default());
        self.0.split('&').filter(own).collect::<Vec<_>>().join("&")
    }

    /// What the scene looks like, whichever torrents are in it.
    pub fn shape(&self) -> String {
        ["look", "layout", "open", "section", "tab"].map(|k| self.value(k).unwrap_or_default()).join(" ")
    }

    /// The same window with nothing opened over it.
    pub fn bare(&self) -> Scene {
        let own = |a: &&str| {
            let key = a.split('=').next().unwrap_or_default();
            key == "mode" || !OPENS.contains(&key)
        };
        Scene(self.0.split('&').filter(own).collect::<Vec<_>>().join("&"))
    }

    pub fn args(&self) -> Args {
        let mut line = vec!["bolttorrent".to_owned()];
        for a in self.0.split('&') {
            let (k, v) = a.split_once('=').expect("a scene is key=value&key=value");
            line.push(format!("--{k}"));
            line.push(if k == "layout" { layout(v) } else { v.to_owned() });
        }
        cli::parse(line.into_iter().map(Into::into))
            .unwrap_or_else(|e| panic!("the scene «{}» is not understood: {e}", self.0))
    }
}

fn layout(name: &str) -> String {
    let tools = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/layouts");
    tools.join(format!("{name}.json")).to_string_lossy().into_owned()
}

/// Every value an option takes: the command line tells them itself when it is given a wrong one.
pub fn values(option: &str) -> Vec<String> {
    let e = cli::parse(["bolttorrent", option, "?"].map(Into::into)).unwrap_err();
    let list = e.split_once("accepts ").expect(&e).1.replace(" or ", " ");
    list.split([',', ' ']).filter(|v| !v.is_empty()).map(str::to_owned).collect()
}

/// Which scenes to look at, for one who looks into a failure (`BT_FIT`).
pub fn ask() -> Option<String> {
    std::env::var("BT_FIT").ok()
}

/// Every scene, or the ones asked for.
pub fn asked() -> Vec<Scene> {
    let mut out = all();
    // Fewer would mean that a list the scenes are collected from has moved.
    assert!(out.len() > 250, "only {} scenes", out.len());
    if let Some(only) = ask() {
        out.retain(|s| s.0.contains(&only));
    }
    out
}

/// Every scene there is, each once.
fn all() -> Vec<Scene> {
    let mut out = BTreeSet::new();
    let mut add = |args: String| {
        for look in ["tablo", "classic"] {
            out.insert(Scene::new(&format!("look={look}&{args}")));
        }
    };
    for what in values("--open") {
        add(format!("open={what}"));
    }
    for s in SettingsSection::ALL {
        add(format!("open=settings&section={}", s.key()));
    }
    for tab in 1..=DetailsTab::ALL.len() {
        add(format!("mode=air&open=details&tab={tab}"));
        add(format!("mode=intake&open=details&tab={tab}"));
    }
    for toast in values("--toast") {
        add(format!("toast={toast}"));
    }
    super::same_day();
    let mut torrents = BTreeSet::new();
    for name in values("--scenario") {
        add(format!("mode=air&scenario={name}"));
        add(format!("mode=intake&scenario={name}"));
        // The details of each torrent of the demo, in each state it has there: they have words
        // for a pause, an error, a check.
        let scenario = Scenario::parse(&name).expect("--scenario tells what it takes");
        let demo = DemoBackend::without_clock(DemoOptions { scenario, ..Default::default() });
        let snap = futures::FutureExt::now_or_never(demo.snapshot()).expect("the demo answers at once");
        for t in snap.unwrap().torrents {
            let state = format!("{:?} {:?} {}", t.state, t.error, t.found_part.is_some());
            if torrents.insert((t.name.clone(), state)) {
                let mode = if t.kind == Kind::Air { "air" } else { "intake" };
                let pick = t.name.split(['&', '=']).max_by_key(|s| s.len()).unwrap_or_default();
                add(format!("mode={mode}&scenario={name}&open=details&pick={pick}"));
            }
        }
    }
    for line in SHOTS.lines() {
        let Some((name, args)) = line.split_once(" = ") else { continue };
        let quoted = |s: &str| s.trim().strip_prefix('"')?.strip_suffix('"').map(str::to_owned);
        if let (Some(_), Some(args)) = (quoted(name), quoted(args))
            && !args.contains('$')
        {
            out.insert(Scene::new(&args));
        }
    }
    out.into_iter().collect()
}
