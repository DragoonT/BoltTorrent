//! The add dialog (components/Gate.tsx): a .torrent, magnet or link → preview → where and what
//! → add, for the tab it was opened on (green Air, blue Intake). Files dropped on the window,
//! Ctrl+O, Ctrl+V with a link and a second launch open it (`AppModel::receive`); closing it
//! opens the next waiting file (`AppModel::open_gate(None)`).

use crate::theme::KeyStop as _;
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashSet},
    rc::Rc,
};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, App, AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, FontWeight,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, PathPromptOptions,
    Render, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    Stateful, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{AddRequest, Kind, Link, Preview, Source},
    format::bytes,
    i18n::{L, Lang, count, lang, plural},
    model::{AppModel, Gate, ToastTone},
    theme::{self, Palette, glyph},
    views::{
        dialogs::{
            self, Btn, DialogFocus, Frame, Menus, Shown, Size, btn, check, dialog, field_err,
            folder_box, glyph_el, note, scroll_thumb, tinted, tip,
        },
        explain::{Explain, Term},
        list::{actions::RenameTorrent, viewport::Lines},
        tree::TreeFile,
    },
};

/// The files: the tree with its ticks, and the box that finds among them.
mod files;
/// qBittorrent's add options of the dialog (layout, stop condition, automatic management…).
pub(super) mod opts;
/// The names of the files and folders in the tree, changed before the start (issue #40).
mod names;
/// The folder it goes into, and what the disk says of it.
mod folder;
/// The folders it offers: the last ones, the categories' («Недавние папки»).
mod folder_menu;
/// A torrent that is in the list already.
pub(super) mod here;
/// The download's own folder and its name.
mod root;

/// A magnet or an http(s) link to a .torrent, as typed or pasted (`linkSource` of Gate.tsx).
pub fn link_source(s: &str) -> Option<Source> {
    let t = s.trim();
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("magnet:?") {
        return Some(Source::Magnet(t.to_owned()));
    }
    let rest = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"));
    match rest {
        Some(r) if !r.is_empty() && !r.contains(char::is_whitespace) => {
            Some(Source::Url(t.to_owned()))
        }
        _ => None,
    }
}

/// Two links or more and nothing else in the link box: one a line, for «Add links».
pub fn several_links(text: &str) -> Option<String> {
    let (links, words) = super::links::parse_links(text);
    (links.len() > 1 && words.is_empty())
        .then(|| links.iter().map(|s| s.key()).collect::<Vec<_>>().join("\n"))
}

/// "s02" as a part of the name, "*.mkv, episode 0?" as globs, "/…/flags" as a regular expression;
/// matches a file's path joined with "/". Err: the regular expression does not parse.
pub fn mask_matcher(mask: &str) -> Result<regex::Regex, regex::Error> {
    let m = mask.trim();
    let last = m.rfind('/');
    if m.starts_with('/')
        && let Some(end) = last.filter(|&i| i > 0)
    {
        let flags = &m[end + 1..];
        return regex::RegexBuilder::new(&m[1..end])
            .case_insensitive(flags.is_empty() || flags.contains('i'))
            .multi_line(flags.contains('m'))
            .dot_matches_new_line(flags.contains('s'))
            .build();
    }
    let alts: Vec<String> = m
        .split(',')
        .map(str::trim)
        .map(|g| {
            let mut out = String::new();
            for c in g.chars() {
                match c {
                    '*' => out.push_str(".*"),
                    '?' => out.push('.'),
                    c if ".+^${}()|[]\\".contains(c) => {
                        out.push('\\');
                        out.push(c);
                    }
                    c => out.push(c),
                }
            }
            // A plain word is looked for anywhere; with a star or a question mark it is the whole.
            if g.contains(['*', '?']) { format!("(^|/){out}$") } else { out }
        })
        .filter(|g| !g.is_empty())
        .collect();
    regex::RegexBuilder::new(&alts.join("|"))
        .case_insensitive(true)
        .build()
}

struct Inputs {
    link: Entity<InputState>,
    /// Finds among the files (`files.rs`).
    mask: Entity<InputState>,
    _subs: Vec<Subscription>,
}

/// An add waiting for the files of its link (`GateView::early`): what to add, the toast that
/// says the search goes on, and the folder to remember once the torrent is in.
type Early = (AddRequest, u64, Option<String>);

pub struct GateView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    shown: Shown<()>,
    inputs: Option<Inputs>,
    /// The gate this state was set up for: a new one starts over.
    seen: Option<Gate>,
    kind: Kind,
    source: Option<Source>,
    preview: Option<Rc<Preview>>,
    /// The files of `preview`, worked out once: a torrent may have thousands.
    listed: Rc<files::Listed>,
    finder: files::Finder,
    /// The list keeps this height: a link's files take the place that was held for them.
    held_h: f32,
    loading: bool,
    /// What to add once the files the dialog looks for now are found: «Скачать» was pressed
    /// before that (`start_early`), the toast that said so, and the folder to remember if it was
    /// chosen by hand. The search takes it along, so a new one has its own.
    early: Rc<RefCell<Option<Early>>>,
    error: Option<String>,
    /// The link box's complaint.
    src_error: Option<String>,
    folder: String,
    /// The folder was chosen with «Изменить…»: a category does not move it any more.
    by_hand: bool,
    air_folder: Option<String>,
    sel: BTreeSet<u32>,
    start_now: bool,
    ratio: Option<f32>,
    category: String,
    /// The category was chosen in the dialog ("None" included): the names and files the
    /// categories take (issue #19) do not change it any more.
    cat_by_hand: bool,
    /// What the disk says of `folder`.
    place: folder::Place,
    folders: folder_menu::FolderMenu,
    busy: bool,
    /// The torrent whose files are on screen: switching Air/Intake keeps the choice.
    last_hash: Option<String>,
    /// Counters that drop late answers to an older preview, and a generation counter so
    /// closing/reopening the dialog drops in-flight add completion side effects.
    req: u64,
    gate_gen: u64,
    /// Folders opened or closed by hand (the default: open down to the second level).
    toggled: HashSet<String>,
    menus: Menus,
    /// qBittorrent's add options (Intake), set from Settings → Downloads for each new gate.
    adding: opts::Choice,
    /// Files the excluded names of the settings left out (shown as such in the tree).
    excluded: BTreeSet<u32>,
    body_scroll: ScrollHandle,
    files_scroll: ScrollHandle,
    file_lines: Lines,
    /// «Ещё параметры» is open. It stays as it was left: who sets them each time opens them once.
    opts_open: bool,
    /// The name given to the download's own folder; None: the torrent's.
    root_name: Option<String>,
    /// The names of the files and folders (`names.rs`).
    names: names::Names,
}

/// The height held for a link's files while they are looked for.
const WAIT_H: f32 = 150.;

const RATIOS: [Option<f32>; 5] = [Some(1.0), Some(1.5), Some(2.0), Some(3.0), None];

/// The ratio limits to choose from. One that is none of the five (set in the Web UI: 1.2×) has
/// its own place among them, so that the line says what will really be asked for.
fn ratio_choices(now: Option<f32>) -> Vec<Option<f32>> {
    let mut all = RATIOS.to_vec();
    if let Some(r) = now {
        match all.iter().position(|v| v.is_none_or(|v| v > r - 0.01)) {
            Some(i) if all[i].is_some_and(|v| (v - r).abs() < 0.01) => all[i] = now,
            Some(i) => all.insert(i, now),
            None => {}
        }
    }
    all
}

fn ratio_label(r: Option<f32>) -> String {
    match r {
        None => L("no limit", "без предела").to_owned(),
        Some(r) if r < 0.005 => L("don't seed", "не раздавать").to_owned(),
        Some(r) if (r * 10.0).fract().abs() < 0.001 => {
            let s = format!("{r:.1}×");
            if lang() == Lang::Ru {
                s.replace('.', ",")
            } else {
                s
            }
        }
        Some(r) => crate::format::ratio(f64::from(r)),
    }
}

impl GateView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            shown: Shown::default(),
            inputs: None,
            seen: None,
            kind: Kind::Intake,
            source: None,
            preview: None,
            listed: Rc::default(),
            finder: Default::default(),
            held_h: 0.,
            loading: false,
            early: Rc::default(),
            error: None,
            src_error: None,
            folder: String::new(),
            by_hand: false,
            air_folder: None,
            sel: BTreeSet::new(),
            start_now: true,
            ratio: Some(2.0),
            category: String::new(),
            cat_by_hand: false,
            place: Default::default(),
            folders: Default::default(),
            busy: false,
            last_hash: None,
            req: 0,
            gate_gen: 0,
            toggled: HashSet::new(),
            menus: Menus::default(),
            adding: Default::default(),
            excluded: BTreeSet::new(),
            body_scroll: ScrollHandle::new(),
            files_scroll: ScrollHandle::new(),
            file_lines: Lines::default(),
            opts_open: false,
            root_name: None,
            names: names::Names::new(cx),
        }
    }

    fn ensure_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inputs.is_some() {
            return;
        }
        let link = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L(
                "magnet:?… or https://….torrent",
                "magnet:?… или https://….torrent",
            ))
        });
        let mask = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L(
                "part of a name, *.mkv or /regex/",
                "часть имени, *.mkv или /regex/",
            ))
        });
        let subs = vec![
            cx.subscribe(&link, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Change => {
                    if this.src_error.take().is_some() {
                        cx.notify();
                    }
                }
                InputEvent::PressEnter { .. } => this.open_link(cx),
                _ => {}
            }),
            cx.subscribe(&mask, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Change => {
                    this.find_again(cx);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => this.tick_found(cx),
                _ => {}
            }),
            // Back from Explorer, where something may have been deleted to make room.
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() && this.model.read(cx).gate.is_some() {
                    this.look_at_folder(cx);
                }
            }),
        ];
        self.inputs = Some(Inputs {
            link,
            mask,
            _subs: subs,
        });
    }

    /// A new gate: everything from what it was opened with.
    fn reset(&mut self, g: Gate, window: &mut Window, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let settings = m.snap.as_deref().map(|s| &s.settings);
        let ratio = settings.map(|s| s.default_ratio_limit).unwrap_or(Some(2.0));
        let adding = settings.map(|s| s.adding.clone()).unwrap_or_default();
        let dir = m.add_folder(adding.auto_tmm);
        self.kind = g.kind;
        self.source = g.source;
        self.preview = None;
        self.loading = false;
        self.error = None;
        self.src_error = None;
        self.air_folder = None;
        // `--folder`: chosen already, for pictures.
        let given = self.model.update(cx, |m, _| m.gate_folder.take());
        self.by_hand = given.is_some();
        self.folder = given.unwrap_or(dir);
        self.category.clear();
        self.cat_by_hand = false;
        self.start_now = !adding.start_paused;
        self.adding = opts::Choice::from_settings(&adding);
        self.excluded.clear();
        self.ratio = ratio;
        self.busy = false;
        self.last_hash = None;
        self.gate_gen += 1;
        self.toggled.clear();
        self.menus = Menus::default();
        self.root_name = None;
        self.finder = Default::default();
        self.held_h = 0.;
        self.names.reset(None, "");
        if let Some(i) = &self.inputs {
            i.link.update(cx, |s, cx| s.set_value("", window, cx));
            i.mask.update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.load(cx);
        self.forget_folders();
        self.look_at_folder(cx);
    }

    /// Asks for the list of files (and, for Air, checks the chosen folder).
    fn load(&mut self, cx: &mut Context<Self>) {
        self.preview = None;
        let Some(source) = self.source.clone() else {
            return;
        };
        self.req += 1;
        let req = self.req;
        self.loading = true;
        self.error = None;
        // A link's files take a while: they get the place where they were waited for, and the
        // buttons under them stay where the pointer is.
        let link = !matches!(source, Source::File(_));
        self.held_h = if link { WAIT_H } else { 0. };
        let air = self.kind == Kind::Air;
        let call = self.model.read(cx).backend().preview(
            source,
            if air { self.air_folder.clone() } else { None },
            self.kind,
        );
        let model = self.model.clone();
        self.early = Rc::default();
        let early = self.early.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = call.await;
            let order = early.borrow_mut().take();
            if let Some((req, said, keep)) = order {
                // The folder chosen by hand is kept once the torrent is in.
                if super::links::add_found(&model, (req, said), r, cx).await
                    && let Some(folder) = keep
                {
                    model.update(cx, |m, cx| m.remember_add_folder(&folder, cx));
                }
                return;
            }
            let _ = this.update(cx, |this, cx| {
                if this.req != req {
                    return;
                }
                match r {
                    Ok(p) => {
                        let same = this.last_hash.as_deref() == Some(p.info_hash.as_str());
                        this.last_hash = Some(p.info_hash.clone());
                        if !same {
                            // Another torrent: its folder and its files have their own names.
                            this.root_name = None;
                            let ending = this.ending(cx);
                            this.names.reset(Some(&p), &ending);
                        } else {
                            this.names.look_again();
                        }
                        // The excluded names of Settings → Downloads leave files unticked.
                        this.excluded = match this.model.read(cx).snap.as_deref() {
                            Some(s) => opts::excluded(&p, &s.settings.adding),
                            None => BTreeSet::new(),
                        };
                        if !(same && !this.sel.is_empty()) {
                            // A magnet's `so=` ticks only the files it names.
                            let offered: BTreeSet<u32> = match &p.select_only {
                                Some(so) => so.iter().copied().collect(),
                                None => p.files.iter().map(|f| f.index).collect(),
                            };
                            this.sel = offered
                                .iter()
                                .copied()
                                .filter(|i| !this.excluded.contains(i))
                                .collect();
                            if this.sel.is_empty() {
                                // Every file excluded: all offered ticked, the owner decides.
                                this.sel = offered.into_iter().collect();
                            }
                        }
                        this.list_files(&p);
                        this.preview = Some(Rc::new(p));
                        this.file_by_masks(cx);
                    }
                    Err(e) => this.error = Some(why_not(&e)),
                }
                this.loading = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// A torrent whose files are known takes the category whose names or files it matches
    /// (issue #19), unless one was chosen here; its folder follows, unless that was chosen too.
    fn file_by_masks(&mut self, cx: &mut Context<Self>) {
        if self.cat_by_hand || self.kind != Kind::Intake {
            return;
        }
        let (Some(p), Some(snap)) = (self.preview.clone(), self.model.read(cx).snap.clone()) else {
            return;
        };
        let cats = &snap.settings.categories;
        let picked = opts::auto_category(cats, &p, &self.sel).unwrap_or_default();
        if picked == self.category {
            return;
        }
        self.category = picked;
        if !self.by_hand {
            let auto = self.adding.auto_tmm;
            let dir = self.model.read(cx).add_folder(auto);
            self.folder = opts::folder_of(auto, cats, &self.category, &dir);
            self.look_at_folder(cx);
        }
    }

    fn set_kind(&mut self, kind: Kind, cx: &mut Context<Self>) {
        if self.kind == kind {
            return;
        }
        self.kind = kind;
        // The two show a lone folder differently: what was opened by hand is not the same line.
        self.toggled.clear();
        self.load(cx);
        self.look_at_folder(cx);
        cx.notify();
    }

    /// A .torrent dropped on the window while the dialog asks for one: it takes it. False when
    /// it already has one (what was dropped then waits its turn).
    pub fn take_drop(&mut self, s: &Source, cx: &mut Context<Self>) -> bool {
        if self.source.is_some() || self.model.read(cx).gate.is_none() {
            return false;
        }
        self.set_source(s.clone(), cx);
        true
    }

    /// What unfinished files end in (Settings → Downloads): no file can be named so.
    fn ending(&self, cx: &App) -> String {
        let snap = self.model.read(cx).snap.as_ref();
        snap.map(|s| s.settings.incomplete_suffix.clone()).unwrap_or_default()
    }

    fn set_source(&mut self, s: Source, cx: &mut Context<Self>) {
        self.source = Some(s);
        self.sel.clear();
        self.finder = Default::default();
        self.root_name = None;
        self.last_hash = None;
        self.names.reset(None, "");
        self.toggled.clear();
        self.load(cx);
        cx.notify();
    }

    /// Back to the first page with the link in its box: one letter of it may be all that is wrong.
    fn edit_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(link) = self.source.take() else {
            return;
        };
        // An answer still on its way is to a question nobody asks any more.
        self.req += 1;
        self.loading = false;
        self.error = None;
        if let Some(i) = &self.inputs {
            i.link.update(cx, |s, cx| s.set_value(link.key().to_owned(), window, cx));
            dialogs::focus_later(i.link.focus_handle(cx), window, cx);
        }
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.folders.close(cx) {
            return;
        }
        if self.menus.close() {
            cx.notify();
            return;
        }
        if self.close_names(window, cx) || self.close_finder(window, cx) {
            return;
        }
        self.model.update(cx, |m, cx| m.open_gate(None, cx));
    }

    fn open_link(&mut self, cx: &mut Context<Self>) {
        let Some(i) = &self.inputs else { return };
        let text = i.link.read(cx).value().to_string();
        // Several links pasted at once (the box keeps one line, so they come joined by
        // spaces): read as one they made a broken magnet. They go to «Add links», as Ctrl+V
        // with several links does outside a text box.
        if let Some(lines) = several_links(&text) {
            self.model.update(cx, |m, cx| {
                m.gate = None;
                m.open_links(Some(lines), cx);
            });
            return;
        }
        match link_source(&text) {
            Some(s) => self.set_source(s, cx),
            None => {
                self.src_error = Some(
                    L(
                        "Paste a link that starts with magnet:? or with http:// / https:// and points to a .torrent.",
                        "Вставьте ссылку, которая начинается с magnet:? или с http:// / https:// и ведёт на .torrent.",
                    )
                    .to_owned(),
                );
                cx.notify();
            }
        }
    }

    /// A file or folder picker; `then` gets the chosen path.
    fn pick(
        &mut self,
        folder: bool,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, String, &mut Context<Self>) + 'static,
    ) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: false,
            prompt: None,
        });
        let model = self.model.clone();
        cx.spawn(
            async move |this: WeakEntity<Self>, cx: &mut AsyncApp| match rx.await {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        let path = path.to_string_lossy().into_owned();
                        let _ = this.update(cx, |this, cx| then(this, path, cx));
                    }
                }
                Ok(Err(e)) => {
                    let what = if folder {
                        L(
                            "Couldn't open the folder picker",
                            "Не удалось открыть выбор папки",
                        )
                    } else {
                        L(
                            "Couldn't open the file picker",
                            "Не удалось открыть выбор файла",
                        )
                    };
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                }
                _ => {}
            },
        )
        .detach();
    }

    fn save_torrent(&mut self, cx: &mut Context<Self>) {
        let Some(p) = &self.preview else { return };
        dialogs::save_torrent_dialog(
            self.model.clone(),
            p.info_hash.clone(),
            &p.name,
            dialogs::downloads_dir(),
            true,
            cx,
        );
    }

    /// The files of a link are sought right now: it can be downloaded whole without waiting
    /// for them. Not into Air, which has to know where its files lie.
    fn can_start_early(&self) -> bool {
        self.loading
            && self.kind == Kind::Intake
            && !matches!(self.source, None | Some(Source::File(_)))
    }

    /// «Скачать» before the files were found: the dialog goes, the search goes on, and all the
    /// files are added to the folder and the category chosen here.
    fn start_early(&mut self, cx: &mut Context<Self>) {
        let Some(source) = self.source.clone() else {
            return;
        };
        let name = super::links::short(source.key());
        let text = match (lang(), self.start_now) {
            (Lang::En, true) => {
                format!("Looking for the files of “{name}”. The download starts once they are found")
            }
            (Lang::En, false) => {
                format!("Looking for the files of “{name}”. It is added once they are found")
            }
            (Lang::Ru, true) => format!("Ищем файлы: «{name}». Начнём, как найдутся"),
            (Lang::Ru, false) => format!("Ищем файлы: «{name}». Добавим, как найдутся"),
        };
        let mut opts = self.add_options();
        // Nobody ticked them: the excluded names of the settings hold.
        opts.files_chosen = false;
        let req = AddRequest {
            source,
            kind: Kind::Intake,
            folder: self.folder.clone(),
            only_files: None,
            start_paused: !self.start_now,
            ratio_limit: self.ratio,
            opts,
        };
        let said = self.model.update(cx, |m, cx| {
            m.open_gate(None, cx);
            m.toast(text, ToastTone::Info, Some(6), None, cx)
        });
        // A later dialog can turn remembering back on before this magnet resolves.
        let keep = (self.by_hand && self.model.read(cx).prefs.remembers_download_folder())
            .then(|| req.folder.clone());
        *self.early.borrow_mut() = Some((req, said, keep));
    }

    fn add_options(&self) -> crate::api::AddOptions {
        // Chosen here, or by the files the dialog showed: that holds ("" is none). Before the
        // files are known, and for Air, whose dialog offers none, the engine files it by them
        // (issue #19).
        let chosen = self.cat_by_hand || (self.preview.is_some() && self.kind == Kind::Intake);
        let mut opts = self.adding.options(
            (chosen || !self.category.is_empty()).then(|| self.category.clone()),
        );
        opts.folder_name = self.folder_name();
        opts.renames = self.names.chosen();
        opts
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.preview.as_ref().is_some_and(|p| p.already.is_some()) {
            return self.show_twin(cx);
        }
        if self.can_start_early() {
            return self.start_early(cx);
        }
        // A name still in its box counts; one that cannot be holds the start back.
        if !self.take_name(cx) {
            return;
        }
        let (Some(p), Some(source)) = (self.preview.clone(), self.source.clone()) else {
            return;
        };
        let air = self.kind == Kind::Air;
        let kind = self.kind;
        let gate_gen = self.gate_gen;
        let req = AddRequest {
            source,
            kind,
            folder: if air {
                p.air
                    .as_ref()
                    .map(|c| c.folder.clone())
                    .or_else(|| self.air_folder.clone())
                    .unwrap_or_default()
            } else {
                self.folder.clone()
            },
            only_files: (!air && self.sel.len() != p.files.len())
                .then(|| self.sel.iter().copied().collect()),
            start_paused: !air && !self.start_now,
            ratio_limit: if air { None } else { self.ratio },
            opts: if air {
                Default::default()
            } else {
                self.add_options()
            },
        };
        let from = req.source.clone();
        // A folder chosen by hand is kept for the next time once the torrent is in.
        let keep = (!air
            && self.by_hand
            && self.model.read(cx).prefs.remembers_download_folder())
        .then(|| req.folder.clone());
        self.busy = true;
        cx.notify();
        let model = self.model.clone();
        let task = model.update(cx, |m, cx| {
            let call = m.backend().add(req);
            m.act(
                L("Couldn't add the torrent", "Не удалось добавить"),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let hash = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.gate_gen == gate_gen {
                    this.busy = false;
                    cx.notify();
                }
            });
            let Some(hash) = hash else { return };
            let text = match (lang(), air) {
                (Lang::En, true) => {
                    format!("“{}” — checking the files, then seeding through the VPN", p.name)
                }
                (Lang::Ru, true) => {
                    format!("«{}» — проверяем файлы и раздаём через VPN", p.name)
                }
                (_, false) => String::new(),
            };
            let same_gate = this
                .update(cx, |this, _| this.gate_gen == gate_gen)
                .unwrap_or(false);
            model.update(cx, |m, cx| {
                crate::views::have::added(m, &from, &hash);
                if let Some(folder) = &keep {
                    m.remember_add_folder(folder, cx);
                }
                if same_gate {
                    m.open_gate(None, cx);
                    m.set_mode(kind, cx);
                    m.select(Some(hash.clone()), cx);
                }
                let show = crate::views::have::show_action(m, &hash);
                if air {
                    m.toast(text, ToastTone::Ok, None, show, cx);
                } else {
                    let words = crate::model_toasts::added_words;
                    m.toast_joined("added", p.name.clone(), ToastTone::Ok, None, show, words, cx);
                }
            });
        })
        .detach();
    }

    /// Whether this key is the Enter that downloads: opened and Enter, whatever was ticked with the
    /// mouse meanwhile. Who walks with Tab presses the control the walk has reached, a box keeps its
    /// own Enter, and one still held since it opened the link or the file starts nothing.
    fn enters(&self, e: &KeyDownEvent, window: &Window, cx: &App) -> bool {
        let k = &e.keystroke;
        k.key == "enter"
            && !k.modifiers.modified()
            && !e.is_held
            && (!theme::walking() || self.focus.handle.is_focused(window))
            && !self.typing(window, cx)
            && self.menus.open.is_none()
            && !self.folders.is_open()
            && !self.names.menu_open()
    }

    /// The caret is in one of the dialog's boxes.
    fn typing(&self, window: &Window, cx: &App) -> bool {
        let inputs = self.inputs.iter().flat_map(|i| [&i.link, &i.mask]);
        inputs
            .chain(self.names.input())
            .any(|i| i.focus_handle(cx).contains_focused(window, cx))
    }

    // ---- drawing ------------------------------------------------------------------------------

    fn render_source(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(i) = &self.inputs else {
            return div().into_any_element();
        };
        let link = i.link.clone();
        let focused = link.focus_handle(cx).contains_focused(window, cx);
        let air = self.kind == Kind::Air;
        let drop = div()
            .flex()
            .items_center()
            .gap(px(14.))
            .p(px(18.))
            .rounded(theme::r(10.))
            .border_1()
            .border_dashed()
            .border_color(p.line_2)
            .child(theme::icon(glyph::DOCUMENT, 24., p.k))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(L(
                                "Drop a .torrent on the window",
                                "Перетащите .torrent в окно",
                            )),
                    )
                    .child(
                        div()
                            .text_color(p.text_3)
                            .child(L("or choose a file on disk", "или выберите файл на диске")),
                    ),
            )
            .child(
                btn(
                    "g-choose",
                    Btn::Ghost,
                    Size::Md,
                    Some(glyph::FOLDER_OPEN),
                    L("Choose .torrent…", "Выбрать .torrent…"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.pick(false, cx, |this, f, cx| {
                        this.set_source(Source::File(f), cx)
                    })
                })),
            );
        let magnet = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .pl(px(12.))
            .pr(px(6.))
            .py(px(6.))
            .rounded(theme::r(8.))
            .bg(p.raise_2)
            .border_1()
            .border_color(if self.src_error.is_some() {
                p.red
            } else if focused {
                p.text_3
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(p.text_3)
            .child(glyph_el(glyph::LINK, 16.))
            .child(
                div().flex_1().min_w_0().text_color(p.text).child(
                    Input::new(&link)
                        .appearance(false)
                        .bordered(false)
                        .h(px(30.))
                        .px_0()
                        .font_family(theme::font_mono())
                        .text_size(theme::fs(13.)),
                ),
            )
            // Where the list of files comes from, for who wants to know.
            .child({
                let help = Explain::new("g-link", &[Term::Magnet], p);
                if air {
                    help.note(L(
                        "For Air, seeding through the VPN, the link opens through the adapter: the file list comes from the link's trackers (and from DHT if it's on for Air), and a .torrent over http downloads through the adapter too.",
                        "Для Эфира, раздачи через VPN, ссылка открывается через адаптер: список файлов приходит от трекеров из ссылки (и из DHT, если он включён для Эфира), .torrent по http скачивается тоже через адаптер.",
                    ))
                } else if self.model.read(cx).air_on() {
                    help.note(L(
                        "The file list comes from the link's trackers and DHT, over your regular internet connection.",
                        "Список файлов приходит от трекеров из ссылки и из DHT, через обычный интернет.",
                    ))
                } else {
                    help
                }
            })
            .child(
                btn(
                    "g-open-link",
                    Btn::Primary,
                    Size::Md,
                    None,
                    L("Open link", "Открыть ссылку"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_link(cx))),
            );
        // The other way round: one's own files, which have no .torrent yet.
        let (own_bg, own_press) = (p.raise, p.raise_2);
        let own = div()
            .id("g-own")
            .debug_selector(|| "g-own".into())
            .tab_index(0)
            .focus_visible(theme::key_wash)
            .key_spot()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(8.))
            .rounded(theme::r(8.))
            .text_color(p.text_2)
            .cursor_pointer()
            .hover(move |s| s.bg(own_bg))
            .active(move |s| s.bg(own_press))
            .child(glyph_el(glyph::CREATE, 16.))
            .child(L(
                "Share your own folder or file…",
                "Раздать свою папку или файл…",
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_gate(None, cx);
                    m.open_create(true, cx);
                })
            }));
        div()
            .pt(px(8.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .child(drop)
            .child(
                div()
                    .my(px(10.))
                    .text_center()
                    .text_size(theme::fs(12.))
                    .text_color(p.text_3)
                    .child(L("or", "или")),
            )
            .child(magnet)
            .children(self.src_error.clone().map(|e| field_err(e, p)))
            .child(div().mt(px(12.)).mb(px(6.)).h(px(1.)).bg(p.line))
            .child(own)
            .into_any_element()
    }

    /// One of the two ways a torrent can go while seeding through a VPN is on: over the regular
    /// internet as a download, or one's own files through the adapter.
    fn way(&self, kind: Kind, adapter: &str, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = self.kind == kind;
        let (c, _) = p.accent(kind);
        let (hover, press, picked) = (p.raise_2, p.raise_3, theme::picked_bg(p));
        let (id, g, title, text) = match kind {
            Kind::Intake => (
                "gc-intake",
                glyph::INTAKE,
                L("Download", "Скачать"),
                L("over the regular internet, not the VPN", "через обычный интернет, не через VPN").to_owned(),
            ),
            Kind::Air => (
                "gc-air",
                glyph::AIR,
                L("Seed your own files", "Раздать свои файлы"),
                match lang() {
                    Lang::En => format!("only through {adapter}"),
                    Lang::Ru => format!("только через {adapter}"),
                },
            ),
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .key_stop()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(theme::r(8.))
            .border_1()
            .cursor_pointer()
            .map(|d| {
                if on {
                    d.bg(picked).border_color(picked)
                } else {
                    d.border_color(p.line_2).hover(move |s| s.bg(hover)).active(move |s| s.bg(press))
                }
            })
            // The chosen way's glyph is filled.
            .child(theme::icon_inherit_as(g, 20., on).text_color(if on { c } else { p.text_2 }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child(title))
                    .child(
                        div()
                            .text_size(theme::fs(12.))
                            .line_height(theme::fs(16.))
                            .text_color(p.text_3)
                            .child(text),
                    ),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.set_kind(kind, cx)))
    }

    /// The head of the dialog: what the torrent is called, and how big it is under it.
    fn head(&self, at_now: usize, all: usize) -> (SharedString, Option<SharedString>) {
        let Some(source) = &self.source else {
            return (L("Add a torrent", "Добавить торрент").into(), None);
        };
        let (title, sub) = match &self.preview {
            Some(p) if p.name.is_empty() => (p.info_hash.clone(), files::size_words(p)),
            Some(p) => (p.name.clone(), files::size_words(p)),
            None => (
                match source {
                    // What is wrong is wrong with this file.
                    Source::File(path) if self.error.is_some() => dialogs::leaf(path).to_owned(),
                    _ => super::links::name_of(source),
                },
                if self.loading && !matches!(source, Source::File(_)) {
                    L("The size is known once the files are found", "Размер узнаем, когда найдутся файлы")
                } else {
                    "\u{a0}"
                }
                .to_owned(),
            ),
        };
        // Several were opened together: which of them this is.
        let sub = match lang() {
            _ if all < 2 => sub,
            Lang::En => format!("{at_now} of {all} · {sub}"),
            Lang::Ru => format!("{at_now} из {all} · {sub}"),
        };
        (title.into(), Some(sub.into()))
    }

    /// The place of the files while they are read or looked for.
    fn render_wait(&self, p: &Palette) -> Div {
        let air = self.kind == Kind::Air;
        let (text, more) = match &self.source {
            Some(Source::File(_)) | None => (L("Reading the .torrent…", "Читаем .torrent…"), None),
            _ if air => (
                L("Asking the link's trackers through the adapter…", "Спрашиваем трекеры из ссылки через адаптер…"),
                None,
            ),
            _ => (
                L("Looking for the files…", "Ищем файлы…"),
                Some(L(
                    "No need to wait: press “Download”, and all of them are taken once they are found",
                    "Ждать не обязательно: нажмите «Скачать», и возьмём всё, что найдётся",
                )),
            ),
        };
        div().flex_shrink_0().child(files::heading(L("Files", "Файлы"), p)).child(
            div()
                .min_h(px(self.held_h.max(54.)))
                .rounded(theme::r(8.))
                .border_1()
                .border_color(p.line)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .p(px(14.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .text_color(p.text_2)
                        .child(dialogs::spinner("g-spin", 16., p))
                        .child(text),
                )
                .children(more.map(|more| {
                    div()
                        .text_center()
                        .text_size(theme::fs(12.))
                        .line_height(theme::fs(17.))
                        .text_color(p.text_3)
                        .child(more)
                })),
        )
    }

    /// The network the torrent goes through is not up yet: it waits in the list.
    fn render_net(&self, p: &Palette) -> Div {
        let air = self.kind == Kind::Air;
        let g = if air { glyph::UNPLUG } else { glyph::GLOBE };
        let text = if air {
            L(
                "The adapter isn't up right now. The torrent goes on the list, and traffic starts when the adapter appears.",
                "Адаптера сейчас нет. Добавим в список, а обмен начнётся, когда он появится.",
            )
        } else {
            L(
                "The network is starting; the torrent waits for it",
                "Сеть запускается, торрент подождёт её",
            )
        };
        let (c, bg) = (p.amber, p.amber.opacity(0.12));
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .mb(px(8.))
            .rounded(theme::r(8.))
            .bg(bg)
            .text_size(theme::fs(13.))
            .line_height(theme::fs(18.))
            .text_color(c)
            .child(glyph_el(g, 16.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::fs(13.))
                    .text_color(p.text_2)
                    .child(text),
            )
    }

}

impl Render for GateView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gate = self.model.read(cx).gate.clone();
        let opened = self.focus.sync(gate.is_some(), window, cx);
        self.ensure_inputs(window, cx);
        self.after_space(cx);
        self.names_for_pictures(window, cx);
        self.look_there(cx);
        let mut fresh = opened;
        if gate != self.seen {
            self.seen = gate.clone();
            if let Some(g) = gate.clone() {
                self.body_scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
                self.files_scroll
                    .set_offset(gpui_kit::point(px(0.), px(0.)));
                self.reset(g, window, cx);
                fresh = true;
            } else {
                self.gate_gen += 1;
            }
        }
        // Opened to ask for a link: the cursor waits in its box, so Ctrl+V pastes at once.
        // Once a source is chosen the box is gone: the focus goes back to the card, where Esc
        // and Tab still work.
        if gate.is_some()
            && let Some(i) = &self.inputs
        {
            let link = i.link.focus_handle(cx);
            if self.source.is_none() && fresh {
                dialogs::focus_later(link, window, cx);
            } else if self.source.is_some() && link.is_focused(window) {
                dialogs::focus_later(self.focus.handle.clone(), window, cx);
            }
        }
        if gate.is_none() {
            self.menus.close();
            self.folders.close(cx);
        }
        // The view keeps what it shows: on its way out it looks as it was.
        let Some(at) = self.shown.tick_open(gate.is_some(), window, cx) else {
            return div().into_any_element();
        };
        let p = tinted(&theme::colors(cx), self.kind);
        let air = self.kind == Kind::Air;

        let choice = self.model.read(cx).air_on();
        let (link_up, adapter, categories) = {
            let m = self.model.read(cx);
            let snap = m.snap.as_deref();
            let up = snap.is_some_and(|s| {
                if air {
                    s.link.is_up()
                } else {
                    s.intake_link.is_up()
                }
            });
            let adapter = snap.and_then(|s| match &s.link {
                Link::Up { adapter, .. } => Some(adapter.clone()),
                _ => None,
            });
            let cats = snap
                .map(|s| s.settings.categories.clone())
                .unwrap_or_default();
            (up, adapter, cats)
        };

        let preview = self.preview.clone();
        let check_res = preview.as_ref().and_then(|p| p.air.as_ref());
        let listed = self.listed.clone();
        let files = &listed.files;
        let chosen: Vec<&TreeFile> = if air {
            files.iter().collect()
        } else {
            files
                .iter()
                .filter(|f| self.sel.contains(&f.index))
                .collect()
        };
        let size: u64 = chosen.iter().map(|f| f.length).sum();
        let air_ready = air
            && check_res
                .as_ref()
                .is_some_and(|c| c.files_found == c.files_total);
        let already = preview.as_ref().and_then(|p| p.already);
        let gives_trackers = !air && {
            let link = self.source.as_ref().map_or("", |s| s.key());
            let twin = self.twin(self.model.read(cx));
            twin.zip(preview.as_ref()).is_some_and(|(t, p)| here::brings_trackers(p, link, t))
        };
        let refused = self.folder_refuses();
        let early = self.can_start_early() && !self.folder.is_empty() && !refused;
        let ready = early
            || preview.is_some()
            && !self.loading
            && !self.busy
            && if already.is_some() {
                // It leads to the one that is there.
                true
            } else if air {
                air_ready
            } else {
                !self.sel.is_empty()
                    && !self.folder.is_empty()
                    && !refused
                    && !self.names.refused()
            };

        // Beside the button only what the head of the dialog has not said: that not all of it is
        // downloaded, that something stands in the way.
        let mut summary = String::new();
        if preview.is_some() && already.is_none() {
            if !air {
                let (n, all) = (chosen.len(), files.len());
                summary = match lang() {
                    _ if n == all => String::new(),
                    _ if n == 0 => L("Tick at least one file", "Отметьте хотя бы один файл").to_owned(),
                    Lang::En => format!("{n} of {}, {}", count(all as u64, ["file", "files"], [""; 3]), bytes(size)),
                    Lang::Ru => {
                        let of = plural(all as u64, [""; 2], ["файла", "файлов", "файлов"]);
                        format!("{n} из {all} {of}, {}", bytes(size))
                    }
                };
            } else if let Some(c) = &check_res {
                summary = if air_ready {
                    String::new()
                } else {
                    let miss = c.files_total - c.files_found;
                    match lang() {
                        Lang::En => format!("Missing {miss} of {}", c.files_total),
                        Lang::Ru => format!("Не хватает {miss} из {}", c.files_total),
                    }
                };
            } else {
                summary = L(
                    "Choose the folder with the files",
                    "Укажите папку с файлами",
                )
                .to_owned();
            }
        }

        // In sight whatever the list shows: the folder's card may have scrolled away.
        let missing = self.missing_room().filter(|_| !air && already.is_none());
        if let Some(b) = missing {
            summary = match lang() {
                Lang::En => format!("{} short", bytes(b)),
                Lang::Ru => format!("Не хватает {}", bytes(b)),
            };
        }

        let (at_now, waiting) = {
            let m = self.model.read(cx);
            (m.gate_at, m.inbox.len())
        };
        let (title, sub) = self.head(at_now, at_now + waiting);

        // The body scrolls by itself (`Frame::body_scrolls`): a column the height of the room
        // the window leaves, the file list in it as tall as its rows, and the body the one thing
        // that scrolls (a list of more than `ROWS_GROW` rows keeps a box of its own).
        let scroll = self.body_scroll.clone();
        let scroll_body = || {
            div()
                .id("g-body")
                .track_scroll(&scroll)
                .key_scroll(&scroll)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .px(px(24.))
                .pt(px(14.))
                .pb(px(14.))
        };
        let inner_body = if self.source.is_none() {
            scroll_body().child(self.render_source(&p, window, cx))
        } else {
            let mut b = div().flex_shrink_0().flex().flex_col();
            if choice && already.is_none() {
                let adapter = adapter.unwrap_or_else(|| L("the adapter", "адаптер").to_owned());
                b = b.child(
                    div()
                        .flex()
                        .gap(px(10.))
                        .mb(px(8.))
                        .child(self.way(Kind::Intake, &adapter, &p, cx))
                        .child(self.way(Kind::Air, &adapter, &p, cx)),
                );
            }
            if !link_up {
                b = b.child(self.render_net(&p));
            }
            if let Some(e) = &self.error {
                b = b.child(self.render_error(e, &p, cx));
            }
            b = b.children(self.render_twin(&p, cx));
            let known = preview.is_some() && !self.loading && already.is_none();
            if air && known {
                    let small: SharedString = match &check_res {
                        None => L(
                            "Choose the folder — we'll check that every file is there and the sizes match",
                            "Укажите папку — проверим, что все файлы на месте и размеры совпадают",
                        )
                        .into(),
                        Some(c) if air_ready => match lang() {
                            Lang::En => format!(
                                "All {} are in place and the sizes match. The contents are verified after the start.",
                                c.files_total
                            ),
                            Lang::Ru => format!(
                                "Все {} на месте, размеры совпадают. Содержимое сверим после запуска.",
                                c.files_total
                            ),
                        }
                        .into(),
                        Some(c) => match lang() {
                            Lang::En => format!(
                                "Found {} of {}. Files marked red are missing or have a different size.",
                                c.files_found, c.files_total
                            ),
                            Lang::Ru => format!(
                                "Найдено {} из {}. Отмеченные красным не найдены или другого размера.",
                                c.files_found, c.files_total
                            ),
                        }
                        .into(),
                    };
                    b = b.child(folder_box(
                        check_res.as_ref().map(|_| air_ready),
                        check_res
                            .as_ref()
                            .map(|c| c.folder.clone())
                            .unwrap_or_else(|| {
                                L("Where are the files?", "Где лежат файлы?").to_owned()
                            }),
                        Some(small),
                        vec![
                            btn(
                                "g-air-folder",
                                Btn::Ghost,
                                Size::Sm,
                                None,
                                if check_res.is_some() {
                                    L("Choose another folder…", "Другая папка…")
                                } else {
                                    L("Choose folder…", "Выбрать папку…")
                                },
                                false,
                                &p,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.pick(true, cx, |this, f, cx| {
                                    this.air_folder = Some(f);
                                    this.load(cx);
                                })
                            }))
                            .into_any_element(),
                        ],
                        &p,
                    ));
            }
            if !air && already.is_none() {
                    b = b.child(self.render_folder(&p, cx));
                // Over the files: under them the line was cut by the buttons in every longer torrent.
                b = b.child(self.opts_header(self.opts_open, &p, cx));
                if self.opts_open {
                    b = b.child(self.render_opts(&categories, &p, window, cx));
                }
            }
            let files = if known {
                self.render_files(!air, &p, window, cx)
            } else {
                self.loading.then(|| self.render_wait(&p))
            };
            scroll_body().child(b).children(files)
        };
        let body = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(inner_body)
            .children(scroll_thumb(&self.body_scroll, p.line_2))
            .children(self.names_menu(window, &p, cx))
            .children(self.folder_menu(window, cx))
            .into_any_element();

        let footer = self.source.as_ref().map(|_| {
            let mut f = vec![
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::fs(13.))
                    .font_features(theme::tnum())
                    .text_color(if missing.is_some() { p.red } else { p.text_2 })
                    .when(missing.is_some(), |d| d.debug_selector(|| "g-short".into()))
                    .child(summary.clone())
                    .children(self.names_line(&p))
                    .into_any_element(),
            ];
            if missing.is_some() {
                let words = L("Free up space…", "Освободить место…");
                f.push(
                    btn("g-space", Btn::Quiet, Size::Md, None, words, false, &p)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let disk = crate::views::fixes::disk_of(&this.folder);
                            this.model.update(cx, |m, cx| m.open_space(Some(disk), cx));
                        }))
                        .into_any_element(),
                );
            }
            if waiting > 0 {
                f.push(
                    btn(
                        "g-cancel-all",
                        Btn::Quiet,
                        Size::Md,
                        None,
                        L("Cancel all", "Отменить все"),
                        false,
                        &p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.cancel_all_gates(cx))
                    }))
                    .into_any_element(),
                );
            }
            if gives_trackers {
                let words = L("Add new trackers", "Добавить новые трекеры");
                f.push(
                    btn("g-trackers", Btn::Ghost, Size::Md, None, words, self.busy, &p)
                        .tooltip(tip(L(
                            "The torrent in the list also asks the trackers it does not have yet",
                            "Раздача из списка будет спрашивать и трекеры, которых у неё ещё нет",
                        )))
                        .when(!self.busy, |b| {
                            b.on_click(cx.listener(|this, _, _, cx| this.give_trackers(cx)))
                        })
                        .into_any_element(),
                );
            }
            f.push(
                btn(
                    "g-cancel",
                    Btn::Ghost,
                    Size::Md,
                    None,
                    L("Cancel", "Отмена"),
                    false,
                    &p,
                )
                .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
                .into_any_element(),
            );
            let label = if self.busy {
                L("Starting…", "Запускаем…")
            } else if already.is_some() {
                L("Show in the list", "Показать в списке")
            } else if air {
                L("Seed", "Раздать")
            } else if self.start_now {
                L("Download", "Скачать")
            } else {
                L("Add paused", "Добавить на паузе")
            };
            f.push(
                btn(
                    "g-start",
                    Btn::Primary,
                    Size::Lg,
                    match (already, air) {
                        (Some(_), _) => None,
                        (None, true) => Some(glyph::AIR),
                        (None, false) => Some(glyph::INTAKE),
                    },
                    label,
                    !ready,
                    &p,
                )
                .when(ready, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.start(cx)))
                })
                .into_any_element(),
            );
            f
        });

        let frame = Frame {
            id: "gate",
            width: 640.,
            title,
            sub,
            body,
            footer,
            at,
            body_scrolls: true,
        };
        let close = Rc::new(|this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.close(window, cx)
        });
        let card = match self.rename_act(&p, cx) {
            Some(act) => {
                dialogs::dialog_acting(frame, act, &self.focus.handle, &p, window, cx, close)
            }
            None => dialog(frame, &self.focus.handle, &p, window, cx, close),
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .when(ready && gate.is_some(), |d| {
                d.capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                    if this.enters(e, window, cx) {
                        cx.stop_propagation();
                        this.start(cx);
                    }
                }))
            })
            .when(gate.is_some(), |d| {
                d.on_action(cx.listener(|this, _: &crate::app::FindTorrent, window, cx| {
                    this.find_files(window, cx)
                }))
                .on_action(cx.listener(|this, _: &RenameTorrent, window, cx| {
                    this.rename_alone(window, cx)
                }))
            })
            .child(card)
            .into_any_element()
    }
}

/// Shared with Add Links. The preference takes effect immediately, but the folder
/// shown for the current download stays exactly as the user chose it.
pub(super) fn remember_folder_check(
    id: &'static str,
    model: &Entity<AppModel>,
    p: &Palette,
    cx: &App,
) -> AnyElement {
    let enabled = model.read(cx).prefs.remembers_download_folder();
    let model = model.clone();
    // Keep this on the folder line: a separate row can put the first file behind
    // the footer in a short window, leaving no part of the list to scroll.
    check(
        id,
        enabled,
        false,
        L("Remember folder", "Запоминать папку"),
        p,
    )
        .flex_shrink_0()
        .text_size(theme::fs(13.))
        .text_color(p.text)
        .debug_selector(move || id.into())
        .tooltip(tip(L(
            "Turning this off clears the saved folder and keeps the current selection.",
            "Если снять флажок, сохранённый путь будет сброшен. Выбранная сейчас папка не изменится.",
        )))
        .on_click(move |_, _, cx| {
            model.update(cx, |m, cx| {
                m.set_remember_download_folder(!enabled, None, cx);
            });
        })
        .into_any_element()
}

/// Why the files could not be had, in the reader's words.
fn why_not(e: &anyhow::Error) -> String {
    let text = format!("{e:#}");
    if ["Corrupt .torrent file", "Invalid .torrent file"].iter().any(|s| text.starts_with(s)) {
        // What the parser stumbled over says nothing to a reader.
        return L(
            "This isn't a .torrent file, or it's damaged",
            "Это не .torrent-файл, или он повреждён",
        )
        .to_owned();
    }
    crate::present::engine_text(&text)
}

impl GateView {
    /// The pencil beside the name of a torrent of one file, which has no list with a line for it.
    fn rename_act(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let index = self.file_alone().filter(|_| self.can_rename() && !self.names.shows_alone())?;
        let id = SharedString::from(format!("g-ren-{index}"));
        let selector = id.to_string();
        let words = L("Rename the file (F2)", "Переименовать файл (F2)");
        Some(
            dialogs::icon_button(id, glyph_el(glyph::RENAME, 16.), 30., 40., 6., p.text_3, p.text, p)
                .debug_selector(move || selector)
                .tooltip(tip(crate::keys::shown(words)))
                .on_click(cx.listener(|this, _, window, cx| this.rename_alone(window, cx)))
                .into_any_element(),
        )
    }

    /// What went wrong with the files, and the ways on from it.
    fn render_error(&self, why: &str, p: &Palette, cx: &mut Context<Self>) -> Div {
        let button = |id: &'static str, label: &'static str| {
            btn(id, Btn::Ghost, Size::Sm, None, label, false, p)
        };
        let other = match &self.source {
            Some(Source::File(_)) => button("g-other-file", L("Another file…", "Другой файл…"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.pick(false, cx, |this, f, cx| this.set_source(Source::File(f), cx))
                })),
            _ => button("g-edit-link", L("Edit link", "Изменить ссылку"))
                .on_click(cx.listener(|this, _, window, cx| this.edit_link(window, cx))),
        };
        let again = button("g-retry", L("Retry", "Повторить"))
            .on_click(cx.listener(|this, _, _, cx| this.load(cx)));
        note(false, why.to_owned(), p)
            .debug_selector(|| "g-error".into())
            .child(div().flex_shrink_0().flex().gap(px(8.)).child(other).child(again))
    }

    /// The line that opens and closes the options (`dialogs::more_line`).
    fn opts_header(
        &self,
        open: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut said: Vec<String> = vec![
            if self.start_now {
                L("start now", "начать сразу")
            } else {
                L("add paused", "на паузе")
            }
            .to_owned(),
        ];
        if !self.category.is_empty() {
            said.push(match lang() {
                Lang::En => format!("category {}", self.category),
                Lang::Ru => format!("категория {}", self.category),
            });
        }
        said.push(match (self.ratio, lang()) {
            (Some(r), _) if r < 0.005 => L("don't seed", "не раздавать").to_owned(),
            (Some(r), Lang::En) => format!("seed to {r:.1}×"),
            (Some(r), Lang::Ru) => format!("раздавать до {}×", format!("{r:.1}").replace('.', ",")),
            (None, Lang::En) => "seed with no limit".to_owned(),
            (None, Lang::Ru) => "раздавать без предела".to_owned(),
        });
        dialogs::more_line("g-more", open, &said, p)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.opts_open = !open;
                cx.notify();
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ratio_of_ones_own_is_among_the_choices() {
        assert_eq!(ratio_choices(Some(2.0)), RATIOS);
        assert_eq!(ratio_choices(None), RATIOS);
        let own = ratio_choices(Some(1.2));
        assert_eq!(own[..3], [Some(1.0), Some(1.2), Some(1.5)]);
        assert_eq!(ratio_choices(Some(9.0))[4..], [Some(9.0), None]);
        assert_eq!(ratio_choices(Some(0.5))[0], Some(0.5));
    }

    #[test]
    fn links_are_magnets_or_http() {
        assert_eq!(
            link_source(" magnet:?xt=urn:btih:abc "),
            Some(Source::Magnet("magnet:?xt=urn:btih:abc".into()))
        );
        assert_eq!(
            link_source("HTTPS://x.org/a.torrent"),
            Some(Source::Url("HTTPS://x.org/a.torrent".into()))
        );
        assert_eq!(link_source("https://a b"), None);
        assert_eq!(link_source("C:\\a.torrent"), None);
        assert_eq!(link_source("https://"), None);
    }

    #[test]
    fn what_went_wrong_is_said_in_the_windows_language() {
        let _g = crate::i18n::TEST_LOCK.lock();
        let page = b"<html>404</html>";
        let no_torrent = bolttorrent_core::preflight::listing(page).unwrap_err();
        let nobody = anyhow::anyhow!("Could not fetch magnet metadata within 60 seconds");
        crate::i18n::set_lang(Lang::Ru);
        assert_eq!(why_not(&nobody), "За минуту никто не прислал список файлов");
        assert_eq!(why_not(&no_torrent), "Это не .torrent-файл, или он повреждён");
        crate::i18n::set_lang(Lang::En);
        assert_eq!(why_not(&no_torrent), "This isn't a .torrent file, or it's damaged");
    }

    #[test]
    fn several_links_in_the_box_go_to_add_links() {
        // Pasted from two lines: the one-line box joins them with a space.
        assert_eq!(
            several_links("magnet:?xt=urn:btih:aa magnet:?xt=urn:btih:bb").as_deref(),
            Some("magnet:?xt=urn:btih:aa\nmagnet:?xt=urn:btih:bb")
        );
        // One link, or links with other words among them, stay in the add dialog.
        assert_eq!(several_links("magnet:?xt=urn:btih:aa"), None);
        assert_eq!(
            several_links("magnet:?xt=urn:btih:aa&dn=Big Buck https://x.org/a.torrent"),
            None
        );
    }

    #[test]
    fn masks_are_globs_or_regexes() {
        let m = mask_matcher("*.mkv, episode 0?").unwrap();
        assert!(m.is_match("Show/S01/a.MKV"));
        assert!(m.is_match("Show/episode 03"));
        assert!(!m.is_match("Show/episode 10"));
        assert!(!m.is_match("Show/a.mkv.txt"));
        let r = mask_matcher("/part [12]\\.iso/").unwrap();
        assert!(r.is_match("x/PART 1.iso"));
        assert!(!r.is_match("x/part 3.iso"));
        assert!(mask_matcher("/(/").is_err());
        let w = mask_matcher("s02, extras").unwrap();
        assert!(w.is_match("Show/Show.S02E01.mkv") && w.is_match("Extras/a.mkv"));
        assert!(!w.is_match("Show/Show.S01E02.mkv"));
    }
}
