//! What the window shows: the screen and its data. The screens read it; `SetupView` changes it.
//! Nothing here touches the system.

use std::path::PathBuf;

use crate::cli::Cli;
use bolttorrent_setup::{
    Action, Options, SetupError,
    i18n::L,
    run::Event,
    version::{Relation, relation},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// A first install: one button, «Options» to open the choices.
    Welcome,
    /// An older (or another) build is installed.
    Update,
    /// The same build is installed, or Settings > Apps asked for «Modify»: repair, change, remove.
    Maintenance,
    Change,
    ConfirmUninstall,
    Progress,
    Done,
    Removed,
    Problem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opt {
    Desktop,
    Autostart,
    Torrent,
    Magnet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    /// BoltTorrent did not quit: retry, close by force, cancel.
    Running,
    /// A newer version is installed: close, or install anyway.
    Newer,
    /// The setup's files are damaged: nothing to retry.
    Damaged,
    NotInstalled,
    Other,
}

#[derive(Clone, Debug)]
pub struct Problem {
    pub kind: ProblemKind,
    pub title: String,
    pub message: String,
}

impl Problem {
    pub fn of(e: &SetupError) -> Problem {
        let kind = match e {
            SetupError::AppRunning { .. } => ProblemKind::Running,
            SetupError::Newer { .. } => ProblemKind::Newer,
            SetupError::Damaged { .. } | SetupError::NoPayload => ProblemKind::Damaged,
            SetupError::NotInstalled => ProblemKind::NotInstalled,
            _ => ProblemKind::Other,
        };
        Problem {
            kind,
            title: e.title().to_owned(),
            message: e.message(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub label: String,
    /// 0..1 of the whole run.
    pub fraction: f32,
    pub undoing: bool,
    steps: usize,
    step: usize,
}

#[derive(Clone, Debug)]
pub struct State {
    pub screen: Screen,
    /// The welcome page's choices are open.
    pub show_options: bool,
    pub options: Options,
    /// The options as Windows has them now (Change shows what differs).
    pub current: Options,
    /// Where it installs (or is installed).
    pub dir: PathBuf,
    pub delete_data: bool,
    pub installed: Option<String>,
    /// This setup's version (none: it carries no files).
    pub ours: Option<String>,
    /// The unpacked size of this setup's files.
    pub size: u64,
    /// The page that opened «Uninstall» or «Change» (Back goes there).
    pub back: Screen,
    pub action: Action,
    pub progress: Progress,
    pub problem: Option<Problem>,
    pub notes: Vec<String>,
    pub data_dir: PathBuf,
    /// The installed app, to start it from «Done».
    pub app: Option<PathBuf>,
}

impl State {
    /// The first screen for what was found and what the command line asked.
    #[allow(clippy::too_many_arguments)]
    pub fn first(
        cli: &Cli,
        installed: Option<(&str, Option<u64>)>,
        is_installed: bool,
        ours: Option<(&str, Option<u64>)>,
        payload_error: Option<&SetupError>,
        options: Options,
        dir: PathBuf,
        data_dir: PathBuf,
        size: u64,
    ) -> State {
        let mut s = State {
            screen: Screen::Welcome,
            show_options: false,
            options,
            current: options,
            dir,
            delete_data: cli.delete_data,
            installed: installed.map(|(v, _)| v.to_owned()),
            ours: ours.map(|(v, _)| v.to_owned()),
            size,
            back: Screen::Maintenance,
            action: Action::Install,
            progress: Progress::default(),
            problem: None,
            notes: Vec::new(),
            data_dir,
            app: None,
        };
        let damaged = || payload_error.map(Problem::of);
        s.screen = match cli.action {
            Some(Action::Uninstall) if is_installed => {
                s.back = Screen::ConfirmUninstall;
                Screen::ConfirmUninstall
            }
            Some(Action::Modify) if is_installed => Screen::Maintenance,
            Some(Action::Uninstall | Action::Modify | Action::Repair) if !is_installed => {
                s.problem = Some(Problem::of(&SetupError::NotInstalled));
                Screen::Problem
            }
            _ if ours.is_none() && !is_installed => {
                s.problem = Some(damaged().unwrap_or_else(|| Problem::of(&SetupError::NoPayload)));
                Screen::Problem
            }
            _ if !is_installed => Screen::Welcome,
            _ => match ours.map(|o| relation(installed, o)) {
                None | Some(Relation::Same) => Screen::Maintenance,
                Some(Relation::Older | Relation::Other) => Screen::Update,
                Some(Relation::Newer) => {
                    s.problem = Some(Problem::of(&SetupError::Newer {
                        installed: s.installed.clone().unwrap_or_default(),
                        ours: s.ours.clone().unwrap_or_default(),
                    }));
                    Screen::Problem
                }
            },
        };
        s
    }

    pub fn toggle(&mut self, o: Opt) {
        let x = &mut self.options;
        match o {
            Opt::Desktop => x.desktop_shortcut ^= true,
            Opt::Autostart => x.autostart ^= true,
            Opt::Torrent => x.torrent ^= true,
            Opt::Magnet => x.magnet ^= true,
        }
    }

    /// A run starts.
    pub fn begin(&mut self, action: Action) {
        self.action = action;
        self.screen = Screen::Progress;
        self.problem = None;
        self.notes.clear();
        self.progress = Progress {
            label: L("Starting", "Начинаем").to_owned(),
            ..Progress::default()
        };
    }

    /// A progress event of the engine.
    pub fn event(&mut self, e: Event) {
        // install and repair spend a little time checking the setup's files first
        let checks = matches!(self.action, Action::Install | Action::Repair);
        let (head, rest) = if checks { (0.08, 0.92) } else { (0.0, 1.0) };
        let p = &mut self.progress;
        match e {
            Event::Checking { done, total } => {
                p.label = L("Checking the setup's files", "Проверяем файлы установщика").to_owned();
                p.fraction = head * ratio(done, total);
            }
            Event::Begin { total } => {
                p.steps = total.max(1);
                p.fraction = head;
            }
            Event::Step { index, step } => {
                p.step = index;
                if !p.undoing {
                    p.label = step.label().to_owned();
                }
                p.fraction = head + rest * index as f32 / p.steps.max(1) as f32;
            }
            Event::Bytes { done, total } => {
                let n = p.steps.max(1) as f32;
                p.fraction = head + rest * (p.step as f32 + ratio(done, total)) / n;
            }
            Event::Note(n) => self.notes.push(n),
            Event::Undoing => {
                p.undoing = true;
                p.label = L("Putting everything back", "Возвращаем всё как было").to_owned();
            }
        }
    }

    pub fn done(&mut self, notes: Vec<String>, app: Option<PathBuf>) {
        for n in notes {
            if !self.notes.contains(&n) {
                self.notes.push(n);
            }
        }
        self.app = app;
        self.screen = if self.action == Action::Uninstall {
            Screen::Removed
        } else {
            Screen::Done
        };
    }

    pub fn failed(&mut self, e: &SetupError) {
        self.problem = Some(Problem::of(e));
        self.screen = Screen::Problem;
    }

}

fn ratio(done: u64, total: u64) -> f32 {
    if total == 0 {
        0.
    } else {
        (done as f64 / total as f64) as f32
    }
}
