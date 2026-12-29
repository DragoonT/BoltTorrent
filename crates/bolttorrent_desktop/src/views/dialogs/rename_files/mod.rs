//! "Rename files" (issue #170): a season whose names no media server understands gets names that it does, all at once. One name is
//! shown as an example and may be corrected like any text: the others follow it. Below stand only the questions the program
//! is not sure of; everything else is folded.
//!
//! `plan`: what becomes of each file, plain functions; `marks`: the parts marked in a name; `draw`, `cards`, `table`: the
//! window. Many files are planned on another thread, the last wish wins.

mod cards;
mod draw;
mod marks;
pub mod plan;
pub mod refusal;
mod table;

use std::{
    collections::{BTreeMap, HashMap},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use bolttorrent_services::renaming::{Choice, How};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Entity, Focusable as _, IntoElement, Render, ScrollHandle, Styled as _,
    Subscription, Task, WeakEntity, Window,
    component::input::{InputEvent, InputState, TextareaState},
    div,
};

use crate::{
    api::{FileRow, Kind as Net, Torrent},
    format::count,
    i18n::{L, Lf},
    model::{AppModel, RenameFiles, ToastAction, ToastTone, UiEvent},
    theme,
    views::{
        after::After as _,
        dialogs::{DialogFocus, Shown},
        list::viewport::Lines,
        session_ctl::Confirm,
    },
};
use plan::{ByHand, Card, Kind, Number, Outcome, Reading, SHORT_PATTERN, Want};

/// More files than this are planned on another thread: a few milliseconds at each key are seen.
const AT_ONCE: usize = 300;

/// The menu's line.
pub fn label() -> &'static str {
    L("Rename files…", "Переименовать файлы…")
}

/// And the one that takes it back.
pub fn back_label() -> &'static str {
    L("Put the torrent's own names back", "Вернуть имена из торрента")
}

/// What one rename did: each file by its index, the name it had and the one it got.
type Done = Vec<(u32, String, String)>;

/// A download whose files are known. Air seeds the person's own files as they are called.
pub fn can(t: &Torrent) -> bool {
    t.kind == Net::Intake && t.direct.is_none() && !t.is_coming() && t.total_bytes > 0
}

/// A text box of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    Example,
    Now,
    Becomes,
    /// The name of a file in a question, without its ending.
    Name(usize),
    /// The number of the episode.
    Number(usize),
    /// The first number of the folder this file is in.
    First(usize),
    /// The name in the table.
    Row(usize),
}

#[derive(Clone)]
enum TextBox {
    Line(Entity<InputState>),
    /// Of a name that is too long for one line.
    Area(Entity<TextareaState>),
}

struct Field {
    text: TextBox,
    _sub: Subscription,
}

impl TextBox {
    fn value(&self, cx: &gpui_kit::App) -> String {
        match self {
            TextBox::Line(s) => s.read(cx).value().to_string(),
            TextBox::Area(s) => s.read(cx).value().to_string(),
        }
    }

    fn focused(&self, window: &Window, cx: &gpui_kit::App) -> bool {
        match self {
            TextBox::Line(s) => s.focus_handle(cx).is_focused(window),
            TextBox::Area(s) => s.focus_handle(cx).is_focused(window),
        }
    }
}

/// One opening of the window.
struct Job {
    ask: RenameFiles,
    name: String,
    /// None until the files came.
    reading: Option<Arc<Reading>>,
    want: Want,
    out: Rc<Outcome>,
    /// The number of the last wish, and of the one `out` answers.
    turn: u64,
    done: u64,
    /// One is being planned on another thread.
    planning: bool,
    /// The file the example shows.
    example: usize,
    by_hand: bool,
    /// The rule that stood there when "Regular expression" was turned on.
    before_expression: Option<ByHand>,
    /// The box the parts are put into.
    last_box: Key,
    ready: bool,
    rest: bool,
    /// The row of the table whose name is being changed, what was typed for it before, and whether its box had the keys.
    editing: Option<(usize, Option<String>, bool)>,
    /// The boxes take what is planned, whoever has the keys.
    sync: bool,
    busy: bool,
    said: Option<Said>,
}

impl Key {
    /// The file it is of, where it stands in a question.
    fn asked(self) -> Option<usize> {
        match self {
            Key::Name(at) | Key::Number(at) | Key::First(at) => Some(at),
            _ => None,
        }
    }

    /// Whether this question has the box.
    fn is_of(self, card: &Card) -> bool {
        self.asked().is_some_and(|at| card.files.contains(&at))
            && match self {
                Key::Number(_) => card.kind == Kind::Number,
                Key::First(_) => card.kind == Kind::Alike,
                _ => matches!(card.kind, Kind::Twice | Kind::Same | Kind::Long | Kind::NotAllowed),
            }
    }
}

/// What the foot says besides how things stand.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    /// In the engine's words.
    Failed(String),
    /// The files have other names than those the plan was made of.
    Changed,
}

pub struct RenameFilesView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    shown: Shown<()>,
    job: Option<Job>,
    fields: HashMap<Key, Field>,
    scroll: ScrollHandle,
    lines: Lines,
    rest_lines: Lines,
    /// The torrent the menus were told about last: whether it has other names (`AppModel::other_names`).
    asked: Option<String>,
}

impl RenameFilesView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |this, _, cx| {
            this.look_at_names(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&model, |this, _, ev: &UiEvent, cx| {
            if matches!(ev, UiEvent::NamesChanged(_)) {
                this.asked = None;
                this.look_at_names(cx);
            }
        })
        .detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            shown: Shown::default(),
            job: None,
            fields: HashMap::new(),
            scroll: ScrollHandle::new(),
            lines: Lines::default(),
            rest_lines: Lines::default(),
            asked: None,
        }
    }

    /// The menu bar and the palette offer to put the names back of the selected torrent: whether there are any is asked once,
    /// and again when its names have changed.
    fn look_at_names(&mut self, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let now = m.selected_torrent().filter(|t| can(t)).map(|t| t.info_hash.clone());
        if now != self.asked {
            self.asked = now.clone();
            if let Some(hash) = now {
                self.model.update(cx, |m, cx| m.ask_other_names(hash, cx).detach());
            }
        }
    }

    // ---- opening and closing ---------------------------------------------------------------

    fn start(&mut self, ask: RenameFiles, cx: &mut Context<Self>) {
        let name = self.model.read(cx).torrent(&ask.hash).map(|t| t.name.clone()).unwrap_or_default();
        self.fields.clear();
        self.lines = Lines::default();
        self.rest_lines = Lines::default();
        self.scroll.set_offset(Default::default());
        let call = self.model.read(cx).backend().files().rows(&ask.hash);
        self.job = Some(Job {
            ask,
            name,
            reading: None,
            want: Want::default(),
            out: Rc::default(),
            turn: 0,
            done: 0,
            planning: false,
            example: 0,
            by_hand: false,
            before_expression: None,
            last_box: Key::Becomes,
            ready: false,
            rest: false,
            editing: None,
            sync: true,
            busy: false,
            said: None,
        });
        let hash = self.job.as_ref().map(|j| j.ask.hash.clone());
        cx.after(call, move |this, rows, cx| {
            let Some(job) = this.job.as_mut().filter(|j| Some(&j.ask.hash) == hash.as_ref()) else { return };
            match rows {
                Ok(rows) => this.read(rows, None, cx),
                Err(e) => {
                    job.said = Some(Said::Failed(format!("{e:#}")));
                    cx.notify();
                }
            }
        });
    }

    /// Reads the names, at the opening and again when they have changed; `said` is told once they are read.
    fn read(&mut self, rows: Vec<FileRow>, said: Option<Said>, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let suffix = m.snap.as_ref().map(|s| s.settings.incomplete_suffix.clone()).unwrap_or_default();
        let Some(job) = &self.job else { return };
        let name = m.torrent(&job.ask.hash).map_or(job.name.clone(), |t| t.name.clone());
        let ask = job.ask.clone();
        let folder = ask.folder.clone();
        if rows.len() <= AT_ONCE {
            return self.take(Reading::new(&name, &rows, &folder, &suffix), said, cx);
        }
        self.job.iter_mut().for_each(|j| j.reading = None);
        let work = cx.background_executor().spawn(async move { Reading::new(&name, &rows, &folder, &suffix) });
        cx.after(work, move |this, r, cx| {
            if this.job.as_ref().is_some_and(|j| j.reading.is_none() && j.ask == ask) {
                this.take(r, said, cx);
            }
        });
        cx.notify();
    }

    fn take(&mut self, r: Reading, said: Option<Said>, cx: &mut Context<Self>) {
        if r.files.is_empty() {
            let text = L("The folder whose files you were renaming is gone", "Папки, файлы которой вы переименовывали, больше нет");
            self.model.update(cx, |m, cx| m.say(text, ToastTone::Info, cx));
            return self.close(cx);
        }
        let Some(job) = &mut self.job else { return };
        // What was told of single files was told of their old names.
        job.want.example = None;
        job.want.numbers.clear();
        job.want.choice.typed.clear();
        job.want.choice.ticked.clear();
        job.want.left.clear();
        job.want.answered.clear();
        job.editing = None;
        job.reading = Some(Arc::new(r));
        // What another thread still plans is of the names from before: it is not waited for.
        job.planning = false;
        job.done = 0;
        job.out = Rc::default();
        self.fields.clear();
        self.replan(cx);
        self.job.iter_mut().for_each(|j| j.said = said.clone());
        self.first_example(cx);
    }

    /// The example is the first file nothing has to be asked about.
    fn first_example(&mut self, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        let Some(r) = job.reading.clone() else { return };
        let foremost = r.foremost().filter(|_| r.no_episodes);
        let read = || pool(&r, &job.want, &job.out).first().or(r.main.first()).copied();
        if let Some(first) = foremost.or_else(read) {
            job.example = first;
        }
        job.sync = true;
        cx.notify();
    }

    /// The person asked for something here that would be lost.
    fn touched(&self) -> bool {
        self.job.as_ref().is_some_and(|j| !j.busy && j.want != Want::default())
    }

    /// The cross, Esc and a press beside the window: what was typed is not lost without a question.
    fn leave(&mut self, cx: &mut Context<Self>) {
        if self.job.as_ref().is_some_and(|j| j.editing.is_some()) {
            return self.stop_editing(true, cx);
        }
        if !self.touched() {
            return self.close(cx);
        }
        self.model.update(cx, |m, cx| {
            m.win.confirm = Some(Confirm {
                title: L("Close without renaming?", "Закрыть без переименования?").to_owned(),
                about: None,
                text: L("The names you corrected here are not kept.", "То, что вы здесь поправили, не сохранится.")
                    .to_owned(),
                ok: L("Close", "Закрыть").to_owned(),
                danger: false,
                run: Rc::new(|m, cx| m.close_rename_files(cx)),
                other: None,
            });
            cx.notify();
        });
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.close_rename_files(cx));
    }

    // ---- planning ----------------------------------------------------------------------------

    /// Makes the names anew after a change of `want`.
    fn replan(&mut self, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        job.turn += 1;
        job.said = None;
        cx.notify();
        let Some(r) = job.reading.clone() else { return };
        if r.files.len() <= AT_ONCE {
            job.out = Rc::new(plan::work(&r, &job.want));
            job.done = job.turn;
        } else if !job.planning {
            self.plan_aside(r, cx);
        }
    }

    fn plan_aside(&mut self, r: Arc<Reading>, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        job.planning = true;
        let (turn, want, of) = (job.turn, job.want.clone(), r.clone());
        let work = cx.background_executor().spawn(async move { plan::work(&r, &want) });
        cx.after(work, move |this, out, cx| {
            let Some(job) = &mut this.job else { return };
            // Another opening of the window, or other files, by now.
            if !job.reading.as_ref().is_some_and(|r| Arc::ptr_eq(r, &of)) {
                return;
            }
            let first = job.done == 0;
            job.planning = false;
            job.done = turn;
            job.out = Rc::new(out);
            if job.turn > turn {
                this.plan_aside(of, cx);
            }
            if first {
                this.first_example(cx);
            }
            cx.notify();
        });
    }

    /// The example that is being typed becomes a part of the choice: something else is done now.
    fn settle(&mut self) {
        let Some(job) = &mut self.job else { return };
        let (Some(r), Some(_)) = (&job.reading, &job.want.example) else { return };
        if job.done < job.turn {
            job.out = Rc::new(plan::work(r, &job.want));
        }
        let learned = job.out.learned;
        if job.out.fault.is_none() {
            job.want.choice = job.out.choice.clone();
            if learned {
                job.want.by_hand = None;
            }
        }
        job.want.example = None;
        job.sync = true;
    }

    /// A change by a press: the example is settled first, and the boxes take what comes of it.
    fn change(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Job, &Reading)) {
        self.settle();
        let Some(job) = &mut self.job else { return };
        let Some(r) = job.reading.clone() else { return };
        f(job, &r);
        job.sync = true;
        self.replan(cx);
    }

    // ---- what is typed -----------------------------------------------------------------------

    fn typed(&mut self, key: Key, text: String, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        let Some(r) = job.reading.clone() else { return };
        if key != Key::Example {
            self.settle();
        }
        let Some(job) = &mut self.job else { return };
        job.sync = false;
        let whole = |at: usize| {
            let ending = r.files[at].ending();
            // Lines that were pasted are one name.
            let text = text.trim_end_matches(['\r', '\n']).replace("\r\n", " ").replace(['\r', '\n'], " ");
            format!("{}{ending}", text.strip_suffix(ending).unwrap_or(&text))
        };
        match key {
            Key::Example => job.want.example = Some((job.example, whole(job.example))),
            Key::Now | Key::Becomes => {
                let becomes = plan::shown(plan::pattern_of(&job.out.choice.how));
                let by_hand = job.want.by_hand.get_or_insert(ByHand { becomes, ..ByHand::default() });
                if key == Key::Now {
                    by_hand.now = Some(text);
                } else {
                    by_hand.becomes = text;
                }
            }
            Key::Name(at) => {
                job.answer(at);
                job.want.numbers.remove(&at);
                job.want.choice.typed.insert(r.files[at].index as usize, whole(at));
            }
            Key::Row(at) => {
                job.want.numbers.remove(&at);
                job.want.choice.typed.insert(r.files[at].index as usize, whole(at));
            }
            Key::Number(at) => {
                job.answer(at);
                match text.trim().parse::<u32>().ok().filter(|n| *n < 10_000) {
                    Some(n) => job.want.numbers.insert(at, Number { season: None, first: n, last: n }),
                    None => job.want.numbers.remove(&at),
                };
            }
            Key::First(at) => {
                job.answer(at);
                if let Some(first) = text.trim().parse::<u32>().ok().filter(|n| *n < 10_000) {
                    job.count_from(&r, at, first);
                }
            }
        }
        self.replan(cx);
    }

    /// Enter in a box: it is done with, and the next Enter is the window's.
    fn entered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_editing(false, cx);
        window.focus(&self.focus.handle, cx);
        cx.notify();
    }

    /// The box in the table goes; `back`: what was typed in it too.
    fn stop_editing(&mut self, back: bool, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        let Some((at, before, _)) = job.editing.take() else { return };
        self.fields.remove(&Key::Row(at));
        if back && let Some(r) = job.reading.clone() {
            let typed = &mut job.want.choice.typed;
            let index = r.files[at].index as usize;
            match before {
                Some(before) => typed.insert(index, before),
                None => typed.remove(&index),
            };
            self.replan(cx);
        }
        cx.notify();
    }

    // ---- what is pressed ---------------------------------------------------------------------

    fn take_kind(&mut self, pattern: &'static str, cx: &mut Context<Self>) {
        self.change(cx, |job, r| {
            job.want.choice.how = How::Auto { pattern: pattern.to_owned() };
            job.want.by_hand = None;
            job.untick(r);
        });
    }

    /// "Suggest": the names as the program would make them, but for what was told of single files.
    fn suggest(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |job, r| {
            let had = std::mem::take(&mut job.want.choice);
            job.want.by_hand = None;
            job.want.choice = Choice { typed: had.typed, ticked: had.ticked, ..Choice::default() };
            job.want.choice.typed.remove(&(r.files[job.example].index as usize));
            job.untick(r);
        });
    }

    /// "Old name": the one of today stands in the box, to be changed by hand.
    fn former(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = &mut self.job else { return };
        let Some(r) = &job.reading else { return };
        let name = r.files[job.example].name().to_owned();
        job.want.example = Some((job.example, name));
        job.sync = true;
        self.replan(cx);
        if let Some(Field { text: TextBox::Line(s), .. }) = self.fields.get(&Key::Example) {
            super::focus_later(s.focus_handle(cx), window, cx);
        }
    }

    /// The next example, or the one before.
    fn turn_example(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.change(cx, |job, r| {
            let all = pool(r, &job.want, &job.out);
            let n = all.len();
            if n == 0 {
                return;
            }
            let at = all.iter().position(|i| *i == job.example);
            job.example = match at {
                Some(at) => all[if forward { at + 1 } else { at + n - 1 } % n],
                None => all[0],
            };
        });
    }

    fn tick(&mut self, at: usize, on: bool, cx: &mut Context<Self>) {
        self.change(cx, |job, r| {
            job.answer(at);
            let file = &r.files[at];
            let ticked = &mut job.want.choice.ticked;
            // What it would be without a word of the person needs no word.
            if on == file.extra || r.main.is_empty() {
                ticked.insert(file.index as usize, on);
            } else {
                ticked.remove(&(file.index as usize));
            }
            if on != file.extra {
                job.want.choice.typed.remove(&(file.index as usize));
            }
            for mate in &file.mates {
                let index = r.files[*mate].index as usize;
                if on { ticked.remove(&index) } else { ticked.insert(index, false) };
            }
        });
    }

    /// Back to the rule of all: "Put it back", "Change".
    fn forget(&mut self, files: &[usize], cx: &mut Context<Self>) {
        self.change(cx, |job, r| {
            for at in files {
                let index = r.files[*at].index as usize;
                job.want.numbers.remove(at);
                job.want.choice.typed.remove(&index);
                if !r.files[*at].extra || r.main.is_empty() {
                    job.want.choice.ticked.remove(&index);
                    for mate in &r.files[*at].mates {
                        job.want.choice.ticked.remove(&(r.files[*mate].index as usize));
                    }
                }
            }
            files.iter().for_each(|at| {
                job.want.left.remove(at);
            });
            job.want.answered.retain(|c| !c.meets(files));
        });
    }

    /// The row's name turns into a box.
    fn edit(&mut self, at: usize, cx: &mut Context<Self>) {
        self.stop_editing(false, cx);
        self.settle();
        let Some(job) = &mut self.job else { return };
        let Some(r) = &job.reading else { return };
        let before = job.want.choice.typed.get(&(r.files[at].index as usize)).cloned();
        job.editing = Some((at, before, false));
        job.sync = true;
        self.replan(cx);
    }

    /// Puts "{episode}" where the caret is.
    fn put_part(&mut self, word: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = &self.job else { return };
        let key = job.last_box;
        let Some(Field { text: TextBox::Line(s), .. }) = self.fields.get(&key) else { return };
        let s = s.clone();
        s.update(cx, |s, cx| {
            s.replace(format!("{{{word}}}"), window, cx);
            s.focus(window, cx);
        });
        let text = s.read(cx).value().to_string();
        self.typed(key, text, cx);
    }

    // ---- renaming ----------------------------------------------------------------------------

    /// Whether "Rename" waits.
    fn waits(&self) -> bool {
        self.job.as_ref().is_none_or(|j| j.busy || j.done < j.turn || j.turn == 0 || j.out.stopped() || j.out.goes == 0)
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.waits() {
            return;
        }
        self.stop_editing(false, cx);
        let Some(job) = &mut self.job else { return };
        let Some(r) = job.reading.clone() else { return };
        job.busy = true;
        job.said = None;
        cx.notify();
        let (ask, names) = (job.ask.clone(), job.out.names(&r));
        let renamed: Done = (r.files.iter())
            .filter_map(|f| Some((f.index, f.name().to_owned(), names.get(&f.index)?.clone())))
            .collect();
        let api = self.model.read(cx).backend().files();
        let model = self.model.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            // The names were made for the files as they were called then.
            let rows = match api.rows(&ask.hash).await {
                Ok(rows) if r.is_of(&rows, &ask.folder) => None,
                Ok(rows) => Some(Ok(rows)),
                Err(e) => Some(Err(e)),
            };
            let done = match rows {
                None => api.rename_files(&ask.hash, names).await.map(|()| None),
                Some(rows) => rows.map(Some),
            };
            let went = matches!(done, Ok(None));
            // It may have been closed meanwhile, or opened for another torrent.
            let heard = this.update(cx, |this, cx| {
                let Some(job) = this.job.as_mut().filter(|j| j.busy && j.ask.hash == ask.hash) else { return false };
                job.busy = false;
                match &done {
                    Ok(None) => this.close(cx),
                    Ok(Some(rows)) => {
                        this.read(rows.clone(), Some(Said::Changed), cx);
                    }
                    Err(e) => job.said = Some(Said::Failed(format!("{e:#}"))),
                }
                cx.notify();
                true
            });
            model.update(cx, |m, cx| {
                if went {
                    m.files_renamed(&ask.hash, renamed, cx);
                } else if !heard.unwrap_or(false) {
                    match &done {
                        Err(e) => {
                            m.names_refused(L("Couldn't rename the files", "Не удалось переименовать файлы"), e, cx)
                        }
                        Ok(_) => {
                            let text = L(
                                "The files were not renamed: their names had changed meanwhile",
                                "Файлы не переименованы: их имена за это время изменились",
                            );
                            m.say(text, ToastTone::Error, cx);
                        }
                    }
                }
            });
        })
        .detach();
    }

    // ---- the boxes ---------------------------------------------------------------------------

    /// The box `key`, with `text` in it unless somebody types there. `long`: one with several lines.
    fn field(&mut self, key: Key, text: &str, long: bool, window: &mut Window, cx: &mut Context<Self>) -> TextBox {
        let sync = self.job.as_ref().is_some_and(|j| j.sync);
        let fits = |f: &Field| matches!(f.text, TextBox::Area(_)) == long;
        if let Some(f) = self.fields.get(&key).filter(|f| fits(f)) {
            let boxed = f.text.clone();
            if (sync || !boxed.focused(window, cx)) && boxed.value(cx) != text {
                let text = text.to_owned();
                match &boxed {
                    TextBox::Line(s) => s.update(cx, |s, cx| s.set_value(text, window, cx)),
                    TextBox::Area(s) => s.update(cx, |s, cx| s.set_value(text, window, cx)),
                }
            }
            return boxed;
        }
        let words = match key {
            Key::Number(_) => L("No.", "№"),
            _ => "",
        };
        let (boxed, _sub) = if long {
            let s = cx.new(|cx| TextareaState::new(window, cx).soft_wrap(true).default_value(text.to_owned()));
            let sub = cx.subscribe_in(&s, window, move |this, s, ev: &InputEvent, window, cx| {
                this.heard(key, ev, s.read(cx).value().to_string(), window, cx)
            });
            (TextBox::Area(s), sub)
        } else {
            let s = cx.new(|cx| InputState::new(window, cx).placeholder(words).default_value(text.to_owned()));
            let sub = cx.subscribe_in(&s, window, move |this, s, ev: &InputEvent, window, cx| {
                this.heard(key, ev, s.read(cx).value().to_string(), window, cx)
            });
            (TextBox::Line(s), sub)
        };
        self.fields.insert(key, Field { text: boxed.clone(), _sub });
        boxed
    }

    fn heard(&mut self, key: Key, ev: &InputEvent, text: String, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            InputEvent::Change => self.typed(key, text, cx),
            InputEvent::PressEnter { .. } => {
                if let Some(job) = self.job.as_mut().filter(|_| matches!(key, Key::Name(_))) {
                    job.sync = true;
                }
                self.entered(window, cx)
            }
            InputEvent::Focus => {
                if let Some(job) = self.job.as_mut().filter(|_| matches!(key, Key::Now | Key::Becomes)) {
                    job.last_box = key;
                }
                cx.notify();
            }
            InputEvent::Blur => cx.notify(),
        }
    }

    /// The box of a question somebody types in now.
    fn typing_in(&self, window: &Window, cx: &gpui_kit::App) -> Option<Key> {
        let of_question = |key: &Key| matches!(key, Key::Name(_) | Key::Number(_) | Key::First(_));
        self.fields.iter().find(|(key, f)| of_question(key) && f.text.focused(window, cx)).map(|(key, _)| *key)
    }
}

impl Job {
    /// Where there are no episodes a rule has ticked the files: without it they are not touched again, but for those that
    /// were named by hand.
    fn untick(&mut self, r: &Reading) {
        if r.main.is_empty() {
            let choice = &mut self.want.choice;
            choice.ticked.retain(|index, on| !*on || choice.typed.contains_key(index));
        }
    }

    /// The question about this file was answered: it stays in sight.
    fn answer(&mut self, at: usize) {
        let of = |open: bool| self.out.cards.iter().find(move |(c, o)| *o == open && c.files.contains(&at));
        let card = of(true).or(of(false)).map(|(c, _)| c.clone());
        if let Some(card) = card.filter(|c| !matches!(c.kind, Kind::NoEpisodes | Kind::NoNumbers | Kind::NumberLeftOut)) {
            self.answer_card(card);
        }
    }

    fn answer_card(&mut self, card: Card) {
        if !self.want.answered.iter().any(|a| a.kind == card.kind && a.meets(&card.files)) {
            self.want.answered.push(card);
        }
    }

    fn leave_alike(&mut self, card: Card) {
        self.want.left.extend(&card.files);
        self.answer_card(card);
    }

    /// The folder of file `at` counts from `first` on.
    fn count_from(&mut self, r: &Reading, at: usize, first: u32) {
        let Some(card) = self.out.cards.iter().find(|(c, _)| c.kind == Kind::Alike && c.files.contains(&at)) else {
            return;
        };
        let folder = r.files[at].folder();
        let of: Vec<_> = (card.0.files.iter())
            .filter(|i| r.files[**i].folder() == folder)
            .filter_map(|i| {
                let told = self.want.numbers.get(i).and_then(|n| Some((n.season?, n.first, n.last)));
                Some((*i, told.or(self.out.rows[*i].number)?))
            })
            .collect();
        let least = of.iter().map(|(_, n)| n.1).min().unwrap_or(0);
        for (i, (season, had, last)) in of {
            let number = Number { season: Some(season), first: had - least + first, last: last - least + first };
            self.want.numbers.insert(i, number);
        }
    }
}

/// The files that make an example: read without a doubt, named by the rule and by nobody's hand.
fn pool(r: &Reading, want: &Want, out: &Outcome) -> Vec<usize> {
    use bolttorrent_services::renaming::{Episode, Why};
    if out.rows.is_empty() {
        return Vec::new();
    }
    let typed = |at: usize| want.choice.typed.contains_key(&(r.files[at].index as usize));
    let fits = |at: &usize| {
        let row = &out.rows[*at];
        matches!(row.parts.episode, Episode::Found { .. })
            && row.parts.season.is_none_or(|s| s.n > 0)
            && !typed(*at)
            && !want.numbers.contains_key(at)
            && !matches!(row.why, Some(Why::LeftOut | Why::TooLong | Why::NoMatch))
    };
    if r.no_episodes {
        return r.named().iter().copied().filter(|at| !typed(*at)).collect();
    }
    r.main.iter().copied().filter(fits).collect()
}

impl AppModel {
    /// Opens "Rename files" for the files of a torrent under `folder` (all of them: none).
    pub fn ask_rename_files(&mut self, hash: String, folder: Vec<String>, cx: &mut Context<Self>) {
        if self.torrent(&hash).is_some_and(can) {
            self.dialogs.rename_files = Some(RenameFiles { hash, folder, closing: false });
            cx.notify();
        }
    }

    pub fn close_rename_files(&mut self, cx: &mut Context<Self>) {
        if self.dialogs.rename_files.take().is_some() {
            cx.notify();
        }
    }

    /// Asks whether the files of a torrent have other names than it gives them; the answer stays in `other_names`.
    pub fn ask_other_names(&mut self, hash: String, cx: &mut Context<Self>) -> gpui_kit::Task<Option<bool>> {
        let call = self.backend().files().has_new_names(&hash);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let has = call.await.ok()?;
            this.update(cx, |m, cx| {
                let now = Some((hash, has));
                if m.other_names != now {
                    m.other_names = now;
                    cx.notify();
                }
            })
            .ok()?;
            Some(has)
        })
    }

    pub fn has_other_names(&self, hash: &str) -> bool {
        self.other_names.as_ref().is_some_and(|(h, has)| h == hash && *has)
    }

    /// The names of its files are others now, whoever changed them.
    pub fn names_changed(&mut self, hash: &str, cx: &mut Context<Self>) {
        self.other_names = None;
        cx.emit(UiEvent::NamesChanged(hash.to_owned()));
        cx.notify();
    }

    pub(crate) fn files_renamed(&mut self, hash: &str, done: Done, cx: &mut Context<Self>) {
        self.names_changed(hash, cx);
        let files = files_n(done.len());
        let (of, done) = (hash.to_owned(), Rc::new(done));
        // The menu goes back to the torrent's own names, this to what was there a moment ago. The note may be as
        // narrow as Classic's sidebar.
        let back = ToastAction::new(L("Undo", "Отменить"), move |m, cx| m.undo_rename(of.clone(), done.clone(), cx));
        // Long enough to look at what came of it.
        self.toast(Lf!("Renamed: {files}", "Переименовано: {files}"), ToastTone::Ok, Some(20), Some(back), cx);
    }

    /// Takes back one rename: the files get the names they had right before it, whatever those were. One that was
    /// renamed once more since keeps its name.
    fn undo_rename(&mut self, hash: String, done: Rc<Done>, cx: &mut Context<Self>) {
        let files = self.backend().files();
        let of = hash.clone();
        let back = cx.spawn(async move |_: WeakEntity<Self>, _: &mut AsyncApp| {
            let rows = files.rows(&of).await?;
            let now: HashMap<u32, &str> =
                rows.iter().filter_map(|r| Some((r.index, r.path.last()?.as_str()))).collect();
            let names: BTreeMap<u32, String> = (done.iter())
                .filter(|(index, _, new)| now.get(index) == Some(&new.as_str()))
                .map(|(index, old, _)| (*index, old.clone()))
                .collect();
            let n = names.len();
            if n > 0 {
                files.rename_files(&of, names).await?;
            }
            Ok(match n {
                0 => L(
                    "Nothing was put back: the files were renamed once more since",
                    "Ничего не изменилось: файлы с\u{a0}тех пор переименовали ещё раз",
                )
                .to_owned(),
                _ if n < done.len() => Lf!(
                    "Put back: {files}. The others were renamed once more since",
                    "Возвращено: {files}. Остальные с\u{a0}тех пор переименовали ещё раз",
                    files = files_n(n),
                ),
                _ => L("The former names are back", "Прежние имена на месте").to_owned(),
            })
        });
        self.putting_back(hash, back, cx);
    }

    /// "Put the torrent's own names back".
    pub fn put_names_back(&mut self, hash: String, cx: &mut Context<Self>) {
        let call = self.backend().files().restore_names(&hash);
        let back = cx.background_executor().spawn(async move {
            call.await?;
            Ok(L("The torrent's own names are back", "Имена снова как в\u{a0}торренте").to_owned())
        });
        self.putting_back(hash, back, cx);
    }

    /// The note of a refusal: the file and the reason, without the folders.
    fn names_refused(&mut self, what: &str, e: &anyhow::Error, cx: &mut Context<Self>) {
        let why = refusal::short(&format!("{e:#}"));
        self.failed(what, &anyhow::anyhow!(why), cx);
    }

    /// `back` answers with what is to be said of it.
    fn putting_back(&mut self, hash: String, back: Task<anyhow::Result<String>>, cx: &mut Context<Self>) {
        const TOPIC: &str = "former-names";
        // Thousands of files take some seconds.
        let slow = cx.after_time(Duration::from_millis(400), |m, cx| {
            let text = L("Putting the names back…", "Возвращаем имена…");
            m.toast_joined(TOPIC, "", ToastTone::Info, Some(0), None, |_| text.to_owned(), cx);
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let done = back.await;
            drop(slow);
            let _ = this.update(cx, |m, cx| {
                m.dismiss_topic(TOPIC, cx);
                match done {
                    Ok(said) => {
                        m.names_changed(&hash, cx);
                        m.say(said, ToastTone::Ok, cx);
                    }
                    Err(e) => m.names_refused(L("Couldn't put the names back", "Не удалось вернуть имена"), &e, cx),
                }
            });
        })
        .detach();
    }
}

fn files_n(n: usize) -> String {
    count(n as u64, ["file", "files"], ["файл", "файла", "файлов"])
}

impl Render for RenameFilesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let ask = self.model.read(cx).dialogs.rename_files.clone();
        let open = ask.is_some();
        let opened = self.focus.sync(open, window, cx);
        if let Some(ask) = ask {
            let other = |j: &Job| (&j.ask.hash, &j.ask.folder) != (&ask.hash, &ask.folder);
            if opened || self.job.as_ref().is_none_or(other) {
                self.start(ask.clone(), cx);
            }
            // Esc came to the window and not to the dialog.
            if ask.closing {
                let this = cx.entity();
                window.defer(cx, move |_, cx| {
                    this.update(cx, |this, cx| {
                        this.model.update(cx, |m, _| {
                            if let Some(ask) = &mut m.dialogs.rename_files {
                                ask.closing = false;
                            }
                        });
                        this.leave(cx);
                    })
                });
            }
        }
        let Some(at) = self.shown.tick_open(open, window, cx) else {
            if self.job.take().is_some() {
                self.fields.clear();
            }
            return div().size_0().into_any_element();
        };
        if self.job.is_none() {
            return div().size_0().into_any_element();
        }
        if !at.leaving {
            // An answer takes its button away with it: the keys stay in the window.
            let card = self.focus.handle.clone();
            window.on_next_frame(move |window, cx| {
                if window.focused(cx).is_none_or(|f| !f.is_rendered(window)) && card.is_rendered(window) {
                    window.focus(&card, cx);
                }
            });
        }
        self.draw(at, window, &p, cx)
    }
}
