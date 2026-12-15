//! The setup window: GPUI + GPUI Kit like the app, Inter, the app's Tablo tokens. A neutral
//! placeholder flow (the look is being designed as concepts): welcome with one-click install and
//! «Options», progress, done with «Start BoltTorrent»; maintenance (repair, change, uninstall);
//! uninstall with the data box unticked; problems with what can be done about them.
//!
//! `SetupView` holds the state and the actions; `screens` draw it; the engine runs on a thread of
//! its own and reports through a channel.

pub mod kit;
pub mod screens;
pub mod state;
pub mod theme;
pub mod wsys;

use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicI32, Ordering},
    time::Duration,
};

use gpui_kit::{
    App, AppContext as _, AsyncApp, Bounds, Context, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, PathPromptOptions, Render, Styled as _,
    TitlebarOptions, WeakEntity, Window, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowOptions,
    component::{Theme, ThemeMode, TitleBar},
    div, px, size,
};
use bolttorrent_setup::{
    Action, Options, Outcome, Request, SetupError,
    error::code,
    i18n::L,
    payload::Payload,
    run::Event,
    selfremove,
    state::{current_options, detect},
    sys::System,
};

use state::{Opt, Problem, ProblemKind, Screen, State};
use theme::{INTER, Palette, fs};

/// The window's logical size.
pub const SIZE: (f32, f32) = (620., 480.);

static EXIT: AtomicI32 = AtomicI32::new(code::CANCELLED);

/// Where a relocated copy reports to the installed copy that waits for it.
#[derive(Clone, Debug, Default)]
pub struct Finish {
    pub result: Option<PathBuf>,
    pub wait_pid: Option<u32>,
}

enum Msg {
    Event(Event),
    Done(Result<Outcome, SetupError>),
}

pub struct SetupView {
    pub state: State,
    /// None in a picture of a screen: buttons do nothing there.
    sys: Option<System>,
    payload: Option<Payload>,
    last: Option<Request>,
    finish: Finish,
    focus: FocusHandle,
    dark: Option<bool>,
    running: Rc<Cell<bool>>,
}

impl SetupView {
    fn new(launch: &Launch, running: Rc<Cell<bool>>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        if let Some(req) = launch.start.clone() {
            // --install or --repair without --quiet: straight to the progress page
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let _ = this.update(cx, |v, cx| v.start(req, cx));
            })
            .detach();
        }
        SetupView {
            state: launch.state.clone(),
            sys: launch.sys.clone(),
            payload: launch.payload.clone(),
            last: None,
            finish: launch.finish.clone(),
            focus: cx.focus_handle(),
            dark: launch.dark,
            running,
        }
    }

    // ---- actions --------------------------------------------------------------------------------

    fn start(&mut self, req: Request, cx: &mut Context<Self>) {
        let Some(sys) = self.sys.clone() else {
            return;
        };
        self.state.begin(req.action);
        self.last = Some(req.clone());
        self.running.set(true);
        let payload = self.payload.clone();
        let finish = self.finish.clone();
        let dir = self.state.dir.clone();
        let (tx, rx) = async_channel::unbounded::<Msg>();
        std::thread::spawn(move || {
            let r = bolttorrent_setup::perform(&sys, payload.as_ref(), &req, &mut |e| {
                let _ = tx.send_blocking(Msg::Event(e));
            });
            let code = r.as_ref().map_or_else(SetupError::exit_code, |_| code::OK);
            let leftovers = r.as_ref().map(|o| o.leftovers.clone()).unwrap_or_default();
            let dir = r
                .as_ref()
                .ok()
                .and_then(|o| o.app.parent().map(Path::to_owned))
                .unwrap_or(dir);
            // tells a waiting installed copy the result, then removes what it held
            let notes = selfremove::finalize(
                &sys,
                finish.result.as_deref(),
                finish.wait_pid,
                code,
                &leftovers,
                &dir,
            );
            let _ = tx.send_blocking(Msg::Done(r.map(|mut o| {
                o.notes.extend(notes);
                o
            })));
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            while let Ok(msg) = rx.recv().await {
                let last = matches!(msg, Msg::Done(_));
                let gone = this
                    .update(cx, |v, cx| {
                        v.on_msg(msg);
                        cx.notify();
                    })
                    .is_err();
                if gone || last {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Event(e) => self.state.event(e),
            Msg::Done(Ok(o)) => {
                self.running.set(false);
                EXIT.store(code::OK, Ordering::SeqCst);
                if let Some(sys) = &self.sys
                    && let Some(i) = detect(sys)
                {
                    self.state.current = current_options(sys, &i);
                    self.state.options = self.state.current;
                }
                let app = (self.state.action != Action::Uninstall).then(|| o.app.clone());
                self.state.done(o.notes, app);
            }
            Msg::Done(Err(e)) => {
                self.running.set(false);
                EXIT.store(e.exit_code(), Ordering::SeqCst);
                self.state.failed(&e);
            }
        }
    }

    pub fn install(&mut self, cx: &mut Context<Self>) {
        let mut req = Request::new(Action::Install, self.state.options);
        if self.state.installed.is_none() {
            req.dir = Some(self.state.dir.clone());
        }
        self.start(req, cx);
    }

    pub fn install_anyway(&mut self, cx: &mut Context<Self>) {
        let mut req = Request::new(Action::Install, self.state.options);
        req.force_downgrade = true;
        self.start(req, cx);
    }

    pub fn repair(&mut self, cx: &mut Context<Self>) {
        self.start(Request::new(Action::Repair, self.state.current), cx);
    }

    pub fn open_change(&mut self, cx: &mut Context<Self>) {
        self.state.back = self.state.screen;
        self.state.options = self.state.current;
        self.state.screen = Screen::Change;
        cx.notify();
    }

    pub fn apply_change(&mut self, cx: &mut Context<Self>) {
        self.start(Request::new(Action::Modify, self.state.options), cx);
    }

    pub fn ask_uninstall(&mut self, cx: &mut Context<Self>) {
        self.state.back = self.state.screen;
        self.state.screen = Screen::ConfirmUninstall;
        cx.notify();
    }

    pub fn uninstall(&mut self, cx: &mut Context<Self>) {
        let mut req = Request::new(Action::Uninstall, self.state.current);
        req.delete_data = self.state.delete_data;
        self.start(req, cx);
    }

    pub fn back(&mut self, cx: &mut Context<Self>) {
        self.state.options = self.state.current;
        self.state.screen = self.state.back;
        cx.notify();
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(req) = self.last.clone() {
            self.start(req, cx);
        }
    }

    pub fn force_close(&mut self, cx: &mut Context<Self>) {
        if let Some(mut req) = self.last.clone() {
            req.force_close = true;
            self.start(req, cx);
        }
    }

    pub fn toggle_options(&mut self, cx: &mut Context<Self>) {
        self.state.show_options ^= true;
        cx.notify();
    }

    pub fn toggle(&mut self, o: Opt, cx: &mut Context<Self>) {
        self.state.toggle(o);
        cx.notify();
    }

    pub fn toggle_delete_data(&mut self, cx: &mut Context<Self>) {
        self.state.delete_data ^= true;
        cx.notify();
    }

    /// Another folder for a first install: BoltTorrent goes into a «BoltTorrent» folder inside the
    /// one picked (never straight into Documents or the Desktop, which uninstall would empty).
    pub fn pick_dir(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(L("Install here", "Установить сюда").into()),
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(picked) = paths.into_iter().next()
            {
                let named = picked
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("BoltTorrent"));
                let dir = if named { picked } else { picked.join("BoltTorrent") };
                let _ = this.update(cx, |v, cx| {
                    v.state.dir = dir;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn close(&mut self, window: &mut Window, _cx: &mut Context<Self>) {
        if !self.running.get() {
            window.remove_window();
        }
    }

    pub fn launch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let (Some(sys), Some(app)) = (&self.sys, &self.state.app)
            && let Err(e) = sys.shell.launch(app)
        {
            self.state.notes.push(format!(
                "{} {}: {e}",
                L("Could not start", "Не удалось запустить"),
                app.display()
            ));
            cx.notify();
            return;
        }
        self.close(window, cx);
    }

    fn key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match (ev.keystroke.key.as_str(), self.state.screen) {
            ("escape", s) if s != Screen::Progress => self.close(window, cx),
            ("enter", Screen::Welcome | Screen::Update) => self.install(cx),
            ("enter", Screen::Done | Screen::Removed) => self.close(window, cx),
            _ => {}
        }
    }
}

impl Render for SetupView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.dark.unwrap_or(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        let p = Palette::new(dark);
        let page = match self.state.screen {
            Screen::Welcome | Screen::Update => screens::welcome::page(&self.state, &p, cx),
            Screen::Maintenance => screens::maintenance::page(&self.state, &p, cx),
            Screen::Change => screens::change::page(&self.state, &p, cx),
            Screen::ConfirmUninstall => screens::uninstall::page(&self.state, &p, cx),
            Screen::Progress => screens::progress::page(&self.state, &p, cx),
            Screen::Done | Screen::Removed => screens::done::page(&self.state, &p, cx),
            Screen::Problem => screens::problem::page(&self.state, &p, cx),
        };
        div()
            .id("setup")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .bg(p.bg)
            .text_color(p.text)
            .font_family(INTER)
            .text_size(fs(13.5))
            .child(kit::frame(page, &p))
    }
}

/// Everything the window starts with.
pub struct Launch {
    pub sys: Option<System>,
    pub payload: Option<Payload>,
    pub state: State,
    pub finish: Finish,
    pub dark: Option<bool>,
    pub offscreen: bool,
    pub shot: Option<PathBuf>,
    /// A run to start at once (`--install` / `--repair` without `--quiet`).
    pub start: Option<Request>,
}

/// Opens the window and runs until it closes. Returns the exit code.
pub fn run(launch: Launch) -> i32 {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            theme::load_fonts(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let display_id = cx.primary_display().map(|d| d.id());
            let (w, h) = SIZE;
            let bounds = Bounds::centered(display_id, size(px(w), px(h)), cx);
            let show = !launch.offscreen;
            let options = WindowOptions {
                display_id,
                // `--offscreen`: created hidden and never activated; parked below, so a check
                // flashes nothing on the user's screen
                show,
                focus: show,
                is_resizable: false,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_background: WindowBackgroundAppearance::Opaque,
                titlebar: Some(TitlebarOptions {
                    title: Some(L("BoltTorrent setup", "Установка BoltTorrent").into()),
                    ..TitleBar::title_bar_options()
                }),
                window_min_size: None,
                ..TitleBar::window_options()
            };
            let running = Rc::new(Cell::new(false));
            let offscreen = launch.offscreen;
            let opened = cx.open_window(options, |window, cx| {
                let dark = launch.dark.unwrap_or(matches!(
                    window.appearance(),
                    WindowAppearance::Dark | WindowAppearance::VibrantDark
                ));
                Theme::change(
                    if dark { ThemeMode::Dark } else { ThemeMode::Light },
                    None,
                    cx,
                );
                let view = cx.new(|cx| SetupView::new(&launch, running.clone(), window, cx));
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
                cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
            });
            let window = match opened {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("Could not open the window: {e:#}");
                    EXIT.store(code::FAILED, Ordering::SeqCst);
                    cx.quit();
                    return;
                }
            };
            let target = window
                .update(cx, |_, window, cx| {
                    let r = running.clone();
                    // a run cannot be left half way: closing waits until it is done
                    window.on_window_should_close(cx, move |_, _| !r.get());
                    wsys::window_target(window)
                })
                .ok()
                .flatten();
            let shot = launch.shot.clone();
            cx.spawn(async move |cx: &mut AsyncApp| {
                if let Some(t) = target {
                    if offscreen {
                        wsys::park_window(t, SIZE);
                    } else {
                        wsys::round_window_corners(t);
                    }
                }
                if let Some(out) = shot {
                    cx.background_executor()
                        .timer(Duration::from_millis(900))
                        .await;
                    let taken = cx
                        .background_executor()
                        .spawn(async move { wsys::capture_window(target, &out).map(|s| (out, s)) })
                        .await;
                    match taken {
                        Ok((out, (w, h))) => {
                            println!("saved {} ({w}x{h})", out.display());
                            EXIT.store(code::OK, Ordering::SeqCst);
                        }
                        Err(e) => {
                            eprintln!("Could not take the picture: {e}");
                            EXIT.store(code::FAILED, Ordering::SeqCst);
                        }
                    }
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
    EXIT.load(Ordering::SeqCst)
}

/// Sample data for a picture of `screen` (`--shot`): no system is looked at.
pub fn demo(screen: &str) -> Option<State> {
    let dir = PathBuf::from("C:\\Users\\you\\AppData\\Local\\Programs\\BoltTorrent");
    let data = PathBuf::from("C:\\Users\\you\\AppData\\Roaming\\bolttorrent");
    let mut s = State {
        screen: Screen::Welcome,
        show_options: false,
        options: Options::default(),
        current: Options::default(),
        dir,
        delete_data: false,
        installed: None,
        ours: Some("2.0.0+b5621ea".into()),
        size: 118 * 1024 * 1024,
        back: Screen::Maintenance,
        action: Action::Install,
        progress: Default::default(),
        problem: None,
        notes: Vec::new(),
        data_dir: data,
        app: Some(PathBuf::from("bolttorrent.exe")),
    };
    let installed = || Some("2.0.0+019c566".to_owned());
    match screen {
        "welcome" => {}
        "options" => s.show_options = true,
        "update" => {
            s.screen = Screen::Update;
            s.installed = installed();
        }
        "maintenance" => {
            s.screen = Screen::Maintenance;
            s.installed = Some("2.0.0+b5621ea".into());
        }
        "change" => {
            s.screen = Screen::Change;
            s.installed = installed();
            s.options.autostart = true;
        }
        "uninstall" => {
            s.screen = Screen::ConfirmUninstall;
            s.installed = installed();
        }
        "progress" => {
            s.begin(Action::Install);
            s.event(Event::Begin { total: 10 });
            s.event(Event::Step {
                index: 2,
                step: bolttorrent_setup::plan::Step::StageFiles,
            });
            s.event(Event::Bytes {
                done: 62,
                total: 100,
            });
        }
        "done" => {
            s.action = Action::Install;
            s.screen = Screen::Done;
        }
        "updated" => {
            s.action = Action::Install;
            s.installed = installed();
            s.screen = Screen::Done;
        }
        "removed" => {
            s.action = Action::Uninstall;
            s.screen = Screen::Removed;
            s.notes = vec![format!(
                "{} C:\\Users\\you\\AppData\\Local\\Programs\\BoltTorrent",
                L(
                    "A few files are still in use; Windows removes them at the next sign-in:",
                    "Несколько файлов ещё заняты; Windows удалит их при следующем входе:",
                )
            )];
        }
        "running" => {
            s.screen = Screen::Problem;
            s.problem = Some(Problem::of(&SetupError::AppRunning {
                names: vec!["bolttorrent.exe (PID 5120)".into()],
            }));
        }
        "newer" => {
            s.screen = Screen::Problem;
            s.problem = Some(Problem::of(&SetupError::Newer {
                installed: "2.1.0+c0ffee1".into(),
                ours: "2.0.0+b5621ea".into(),
            }));
        }
        "damaged" => {
            s.screen = Screen::Problem;
            s.problem = Some(Problem::of(&SetupError::Damaged {
                reason: L("checksum does not match", "контрольная сумма не совпадает").into(),
            }));
        }
        "error" => {
            s.screen = Screen::Problem;
            s.problem = Some(Problem {
                kind: ProblemKind::Other,
                ..Problem::of(&SetupError::NoSpace {
                    need: 140 * 1024 * 1024,
                    free: 35 * 1024 * 1024,
                    dir: s.dir.clone(),
                })
            });
        }
        _ => return None,
    }
    Some(s)
}
