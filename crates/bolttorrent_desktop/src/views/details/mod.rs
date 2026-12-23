//! The details drawer (components/Details.tsx with Pieces, FileTree and TorrentOptions): one
//! torrent's overview, files, peers, trackers and options, 460 px wide on the right, over the
//! main area under the title bar. It takes the colour of its torrent's tab.
//!
//! The drawer loads what its open tab shows (the piece map, files, peers, tracker addresses)
//! and refreshes it on the React window's timers while the tab stays open. It takes the focus
//! when it opens and gives it back when it closes; Esc closes it (an open select first).

mod chart;
mod check_files;
mod comment;
mod copy_path;
mod delete_files;
pub(crate) mod direct;
mod file_sort;
mod facts;
mod files;
pub(crate) mod journal;
mod log;
mod long_chart;
pub(crate) mod many;
mod options;
mod overview;
mod pane;
mod panel;
#[cfg(test)]
pub(crate) use panel::status_words;
mod peer_extra;
mod peers;
mod pieces;
mod rename;
mod share;
mod tracker_table;
mod trackers;
pub(crate) use trackers::tracker_sub;
pub(crate) mod ui;
mod v2;
mod why_plate;

use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
    sync::Arc,
    time::{Duration, UNIX_EPOCH},
};

use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, Context, Div, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    WeakEntity, Window, anchored, deferred, div, point, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{
        Backend, Call, ChartSpan, FileRow, Haves, Kind, PeerDetail, StateName, Torrent,
        TorrentInfo, TrackerRow, UploadDays,
    },
    i18n::{L, Lc, Lf, Lang, lang},
    model::{AppModel, DetailsTab, ToastAction, ToastTone},
    theme::{self, Palette, glyph, size},
    views::{
        list::viewport::Lines,
        tablo::anim,
    },
};

use peers::PeerSort;
use ui::{Variant, button};

/// The way out of an error is the folder of the files: they went missing or changed (Air's
/// errors all are), so the torrent is pointed at where they are now. Another error of a
/// download (a full disk) moves its files.
fn files_astray(t: &Torrent) -> bool {
    t.kind == Kind::Air || t.error.as_deref().is_some_and(crate::present::files_missing)
}

/// What mends a torrent in error: "Use existing folder…" when its files are not where the list
/// has them (checked there by reading, nothing moved), else a download's files are moved.
pub fn mend_label(t: &Torrent) -> &'static str {
    if t.direct.is_some() {
        L("Try again", "Попробовать ещё раз")
    } else if files_astray(t) {
        crate::views::dialogs::use_folder::label()
    } else {
        L("Move files…", "Перенести файлы…")
    }
}

/// The same in fewer words, for the column at its narrowest.
fn mend_short(t: &Torrent) -> &'static str {
    if t.direct.is_some() {
        L("Try again", "Ещё раз")
    } else if files_astray(t) {
        crate::views::dialogs::use_folder::short_label()
    } else {
        L("Move…", "Перенести…")
    }
}

/// Asks for the folder and does what `mend_label` says.
pub fn mend<V: 'static>(model: &Entity<AppModel>, t: &Torrent, cx: &mut Context<V>) {
    let (model, h) = (model.clone(), t.info_hash.clone());
    if t.direct.is_some() {
        // Its server is asked again (issue #46).
        crate::views::list::actions::set_paused(&model, vec![h], false, cx);
    } else if files_astray(t) {
        crate::views::dialogs::use_folder::use_folder_dialog(model, vec![h], cx);
    } else {
        crate::views::dialogs::move_storage_dialog(model, h, |_: &mut V, _, _| {}, cx);
    }
}

/// What picking the n-th choice of a select does.
type OnPick = Rc<dyn Fn(&mut DetailsView, usize, &mut Context<DetailsView>)>;

/// How far the drawer travels from the window's right edge as it comes and goes: enough to
/// say where it lives, short of a full slide.
const DRAWER_TRAVEL: f32 = 36.;

/// How long «Undo» stands after a tracker or an HTTP source was removed, in seconds.
const UNDO_FOR: u32 = 6;

/// A select whose choices are open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Popup {
    Category,
    Priority(u32),
    /// What happens at the share limits (Options).
    ShareAction,
    /// What the file list is ordered by (Tablo's Files tab).
    FileOrder,
    /// Which lines of the log are shown.
    LogShow,
    /// The tabs a narrow column has no room for.
    MoreTabs,
}

/// The text boxes of Options and the tracker editor; made on the first draw, which has the
/// window an input needs.
struct Inputs {
    name: Entity<InputState>,
    tags: Entity<InputState>,
    up: Entity<InputState>,
    down: Entity<InputState>,
    peers: Entity<InputState>,
    seed_time: Entity<InputState>,
    /// Own ratio and inactive seeding time (Options › Share limits).
    ratio: Entity<InputState>,
    idle: Entity<InputState>,
    trackers: Entity<TextareaState>,
    /// The Files tab's filter.
    files_q: Entity<InputState>,
}

pub struct DetailsView {
    model: Entity<AppModel>,
    /// The drawer itself: it takes the focus when it opens.
    focus: FocusHandle,
    /// The tab strip: ← and → move through the tabs while it has the focus.
    tabs_focus: FocusHandle,
    /// What had the focus before the drawer opened.
    back: Option<FocusHandle>,
    /// The torrent shown, and the open tab.
    hash: Option<String>,
    tab: DetailsTab,
    /// The drawer coming in and going out (Tablo): it slides from the right edge and back.
    shown: crate::motion::Presence,
    /// The torrent as the drawer last showed it, to draw it while it leaves.
    last: Option<Torrent>,
    /// A select's choices on their way out, drawn as they last were; forgotten by the select
    /// itself once they have left (hence the cell: it draws from `&self`).
    popup_gone: Cell<Option<Popup>>,
    scroll: ScrollHandle,
    /// The Journal's entry picked over the chart (`journal::Lit`).
    journal: journal::Lit,
    /// The Log tab's whole log, or one peer's (`log`).
    log: log::Log,
    /// The loads of the open tab; dropping the task stops them.
    poll: Option<Task<()>>,
    info_task: Option<Task<()>>,

    haves: Option<Haves>,
    haves_failed: bool,
    /// The torrent the user is about to give its first HTTP source: it has the tab meanwhile.
    first_source: Option<String>,
    info: Option<TorrentInfo>,
    /// The .torrent's comment, ready to draw, and its menu (`comment.rs`).
    comment: comment::Comment,
    hash_copied: bool,
    magnet_copied: bool,
    path_copied: bool,

    files: Option<Vec<FileRow>>,
    sel: Option<BTreeSet<u32>>,
    /// The ticks were changed and not applied yet.
    dirty: bool,
    /// Folders opened or closed by hand (by tree id); the rest follow their depth.
    open_dirs: HashMap<String, bool>,
    /// Another torrent opened: empty the file filter on the next draw (it needs the window).
    clear_files_q: bool,
    /// Another torrent opened: the palette offers nothing for the files picked in the last one.
    forget_picked: bool,
    /// The line of the file list under the pointer ("f3" a file, "d<tree id>" a folder):
    /// Tablo shows the priority, Play, rename and copy of that line only.
    file_hover: Option<String>,
    /// The line of the file list Tab brought the focus to: it shows its controls too.
    file_key: Option<String>,
    /// The pointer is over the file list: a new order by progress waits until it leaves.
    files_pointed: bool,

    /// The files by folders (`files.rs`); None until the tab is drawn.
    file_tree: Option<files::FileTree>,
    /// The file list's and the peer table's rows as they were measured.
    file_lines: Lines,
    peer_lines: Lines,

    peers: Option<Vec<PeerDetail>>,
    /// The peers' order. It stays from torrent to torrent.
    peer_sort: PeerSort,
    /// A second click turned it round.
    peer_back: bool,
    peers_all: bool,
    /// The point of the Speed tab's graph under the pointer.
    speed_at: Option<usize>,

    tracker_rows: Option<Vec<TrackerRow>>,
    /// The added addresses went in, or another torrent opened: empty the box on the next draw
    /// (it needs the window).
    clear_trackers_box: bool,

    inputs: Option<Inputs>,
    /// The torrent and language the boxes were filled for.
    inputs_for: Option<(String, Lang)>,
    /// What the boxes were filled with: a box that still says it was not touched, and follows
    /// the torrent when it changes elsewhere.
    filled: options::Filled,
    /// What Options has under way (`options.rs`).
    edit: options::Edit,
    /// «Own» was pressed and its value is not in effect yet, by limit: what its box started
    /// with. Nothing is sent to the engine before the value is confirmed (`share.rs`).
    own_open: [Option<String>; 3],
    /// The share limit's box loses the focus without its value being meant (Esc, a press of
    /// another choice): leaving it applies nothing this once.
    skip_blur: bool,
    moving: bool,
    popup: Option<Popup>,
    subs: Vec<Subscription>,
    /// Drawn as Classic's bottom pane or Tablo's panel last (`pane.rs`, `panel.rs`): the
    /// drawer starts afresh after it.
    docked: bool,
    /// Drawn as Tablo's panel (the right column): its Overview loads the upload by the minute.
    panel: bool,
    /// How wide the panel's content is, in px (the column less its hairlines and padding): the
    /// panel's column is narrow (as little as ~260 px), so its tabs and their bodies lay out
    /// for it. None where they have their full width (the drawer, Classic's pane, the details'
    /// own window).
    room: Option<f32>,
    /// The panel's status line under the name was too long for one line for this torrent in this
    /// room: what follows the state's word has a line of its own (`panel_top`). Kept while the
    /// same torrent shows in the same room, so a line whose figures change does not jump between
    /// one line and two.
    status_split: Option<(String, u32)>,
    /// The torrent's upload in each of the last 30 minutes (the panel's chart).
    minutes: Option<Vec<u64>>,
    /// The copy milestones of the tenfolds before this one are unfolded.
    miles_open: bool,
    /// Its upload by the quarter of a day, a month back; asked for while the chart shows it.
    days: Option<UploadDays>,
    /// What the panel's chart shows: the half hour, the day, the week or the month.
    /// None: the shortest span with something in it.
    chart: Option<ChartSpan>,
    /// What the download received lately (`chart.rs`).
    received: Option<crate::api::Received>,
    /// Whether the loads under way bring the torrent's own traffic (`wants_traffic`).
    asked_traffic: bool,
    /// Always drawn as the pane, whatever the look: the details' own window (`views::popout`).
    pub always_docked: bool,
    /// That window is on screen (not minimized).
    pub own_shown: bool,
    /// What `on_screen` said last: back on screen, the loads start at once.
    seen: bool,
    /// The peer menu, the availability counts and the HTTP sources (`peer_extra.rs`).
    extra: peer_extra::Extra,
    /// A file or folder being renamed in place (`rename.rs`).
    renaming: Option<rename::Renaming>,
    /// Why the download is slow, as the overview says it (`why_plate.rs`).
    why: why_plate::Cause,
}

fn unix_now() -> u64 {
    crate::clock::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn tab_name(t: DetailsTab) -> &'static str {
    match t {
        DetailsTab::Overview => L("General", "Общее"),
        DetailsTab::Files => L("Files", "Файлы"),
        DetailsTab::Peers => L("Peers", "Пиры"),
        DetailsTab::Trackers => L("Trackers", "Трекеры"),
        DetailsTab::Options => L("Options", "Параметры"),
        DetailsTab::Journal => L("Log", "Журнал"),
        DetailsTab::Sources => L("HTTP sources", "HTTP-источники"),
    }
}

/// The next tab to the right (or left) of the ones shown, round.
fn step_tab(shown: &[DetailsTab], cur: DetailsTab, right: bool) -> DetailsTab {
    let i = shown.iter().position(|x| *x == cur).unwrap_or(0);
    let n = shown.len().max(1);
    shown[(i + if right { 1 } else { n - 1 }) % n]
}

/// Waits while the details are not on screen (`DetailsView::on_screen`): the loads of the open
/// tab do not run for nobody. False once the view is gone.
async fn wait_shown(this: &WeakEntity<DetailsView>, cx: &mut AsyncApp) -> bool {
    loop {
        match this.read_with(cx, |this, cx| this.on_screen(cx)) {
            Ok(true) => return true,
            Ok(false) => {
                cx.background_executor()
                    .timer(Duration::from_millis(1000))
                    .await
            }
            Err(_) => return false,
        }
    }
}

/// How the disk keeps up, asked only while a slow download shows (`why_plate.rs`).
async fn ask_disk(
    this: &WeakEntity<DetailsView>,
    b: &Arc<dyn Backend>,
    cx: &mut AsyncApp,
) -> Option<crate::api::SessionStats> {
    let wanted = this.update(cx, |this, cx| this.wants_disk(cx)).unwrap_or(false);
    if wanted { b.session_stats().await.ok() } else { None }
}

/// What a torrent received, or gave away by the minute and, where it is asked for, by the quarter of
/// a day.
type Traffic = (Option<crate::api::Received>, Option<Vec<u64>>, Option<UploadDays>);

async fn ask_traffic(
    this: &WeakEntity<DetailsView>,
    b: &Arc<dyn Backend>,
    hash: &str,
    cx: &mut AsyncApp,
) -> Traffic {
    let asked = this.update(cx, |this, cx| {
        let t = this.hash.as_deref().and_then(|h| this.model.read(cx).torrent(h));
        (t.is_some_and(|t| t.kind == Kind::Intake && !t.finished), this.wants_days())
    });
    match asked {
        Ok((true, _)) => (b.received(hash).await.ok(), None, None),
        Ok((_, long)) => {
            let minutes = b.minutes(hash).await.ok();
            (None, minutes, if long { b.upload_days(hash).await.ok() } else { None })
        }
        Err(_) => (None, None, None),
    }
}

impl DetailsView {
    /// Whether the chart of the torrent's own traffic shows: in Tablo, and in Classic's speed tab
    /// while that is about one torrent.
    fn wants_traffic(&self, cx: &gpui_kit::App) -> bool {
        let m = self.model.read(cx);
        self.panel
            || !self.docked
            || m.pane_tab == crate::model::PaneTab::Speed && !m.prefs.charts.pane_all
    }

    /// What did not come leaves what is there.
    fn got_traffic(&mut self, (received, minutes, days): Traffic) {
        self.received = received.or(self.received.take());
        self.minutes = minutes.or(self.minutes.take());
        self.days = days.or(self.days.take());
    }

    fn got_disk(&mut self, s: Option<crate::api::SessionStats>) {
        match s {
            Some(s) => self.why.note_disk(&s),
            None => self.why.forget_disk(),
        }
    }

    /// Whether somebody can see the details: in a window of their own, while that one is not
    /// minimized; in the main window, while it is on screen and, in Classic, the pane is
    /// unfolded and Statistics is not over it. (Tablo's panel drops its torrent when it goes,
    /// see `new`; its drawer has none while it is closed.)
    fn on_screen(&self, cx: &gpui_kit::App) -> bool {
        if self.always_docked {
            return self.own_shown;
        }
        let m = self.model.read(cx);
        let covered = m.look() == crate::prefs::Look::Classic
            && (m.stats_open
                || m.pane_folded
                || m.prefs.layout.classic.pane == crate::layout::PaneDock::Hidden
                || crate::views::popout::is_open(cx, crate::layout::Panel::Details));
        m.shown && !covered
    }

    /// The window of their own came on screen or left it.
    pub fn set_own_shown(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.own_shown = shown;
        self.follow_screen(cx);
    }

    /// Back on screen, the open tab loads now and not at the next look of `wait_shown`.
    fn follow_screen(&mut self, cx: &mut Context<Self>) {
        let seen = self.on_screen(cx);
        if seen && !self.seen && self.hash.is_some() {
            self.restart(cx);
        }
        self.seen = seen;
    }

    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |this, model, cx| {
            this.follow_screen(cx);
            this.follow_file_check(cx);
            // Tablo's panel left the screen (the selection went, Statistics opened, the column
            // closed): its loads stop now, not at its next draw, which may never come. It
            // loads afresh when it shows again.
            if this.panel && !this.always_docked && this.hash.is_some() {
                let m = model.read(cx);
                let shown = m.tablo_panel() && !m.stats_open && m.selected_torrent().is_some();
                if !shown {
                    this.save_boxes(cx);
                    this.poll = None;
                    this.info_task = None;
                    this.hash = None;
                }
            }
            cx.notify();
        })
        .detach();
        Self {
            model,
            focus: cx.focus_handle(),
            tabs_focus: cx.focus_handle().tab_stop(true),
            back: None,
            hash: None,
            tab: DetailsTab::Overview,
            shown: crate::motion::Presence::default(),
            last: None,
            popup_gone: Cell::new(None),
            scroll: ScrollHandle::new(),
            journal: journal::Lit::default(),
            log: log::Log::new(cx.focus_handle()),
            poll: None,
            info_task: None,
            haves: None,
            haves_failed: false,
            first_source: None,
            info: None,
            comment: Default::default(),
            hash_copied: false,
            magnet_copied: false,
            path_copied: false,
            files: None,
            sel: None,
            dirty: false,
            open_dirs: HashMap::new(),
            clear_files_q: false,
            forget_picked: false,
            file_hover: None,
            file_key: None,
            files_pointed: false,
            peers: None,
            file_tree: None,
            file_lines: Lines::default(),
            peer_lines: Lines::default(),
            peer_sort: PeerSort::Up,
            peer_back: false,
            peers_all: false,
            speed_at: None,
            tracker_rows: None,
            clear_trackers_box: false,
            inputs: None,
            inputs_for: None,
            filled: Default::default(),
            edit: Default::default(),
            own_open: Default::default(),
            skip_blur: false,
            moving: false,
            popup: None,
            subs: Vec::new(),
            docked: false,
            panel: false,
            room: None,
            status_split: None,
            minutes: None,
            miles_open: false,
            days: None,
            chart: None,
            received: None,
            asked_traffic: false,
            always_docked: false,
            own_shown: true,
            seen: true,
            extra: Default::default(),
            renaming: None,
            why: Default::default(),
        }
    }

    // ---- engine calls ----------------------------------------------------------------------

    /// One engine call through `AppModel::act` (its failure becomes a toast).
    fn call<T: Send + 'static>(
        &self,
        what: &str,
        make: impl FnOnce(&Arc<dyn Backend>) -> Call<T>,
        cx: &mut Context<Self>,
    ) -> Task<Option<T>> {
        let what = what.to_owned();
        self.model.update(cx, |m, cx| {
            let b = m.backend();
            let call = make(&b);
            m.act(what, call, cx)
        })
    }

    /// A call whose only answer is "done": runs it and forgets it.
    fn fire(
        &self,
        what: &str,
        make: impl FnOnce(&Arc<dyn Backend>) -> Call<()>,
        cx: &mut Context<Self>,
    ) {
        self.call(what, make, cx).detach();
    }

    /// `fire` for a share limit of the torrent's own: asked first when it would take the torrent off
    /// the list at once (`views::removals`).
    fn fire_limit(
        &self,
        what: &'static str,
        t: &Torrent,
        limits: crate::api::SeedLimits,
        make: impl FnOnce(&Arc<dyn Backend>) -> Call<()> + 'static,
        cx: &mut Context<Self>,
    ) {
        let next = vec![crate::views::removals::with_limits(t, limits)];
        let asked = self.model.update(cx, |m, cx| crate::views::removals::ask_for(m, next, cx));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if asked.await {
                let _ = this.update(cx, |this, cx| this.fire(what, make, cx));
            }
        })
        .detach();
    }

    /// A call that says so in a green toast when it worked.
    fn fire_then_toast(
        &self,
        what: &str,
        make: impl FnOnce(&Arc<dyn Backend>) -> Call<()>,
        ok: String,
        cx: &mut Context<Self>,
    ) {
        let task = self.call(what, make, cx);
        let model = self.model.clone();
        cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
            if task.await.is_some() {
                model.update(cx, |m, cx| {
                    m.toast(ok, ToastTone::Ok, None, None, cx);
                });
            }
        })
        .detach();
    }

    /// "… removed" with «Undo» in a toast: `back` puts the thing back (it works after this
    /// view is gone too), then `reload` reads the list again if the torrent is still shown.
    /// `failed` is what the toast says when it could not.
    fn offer_back(
        &self,
        said: String,
        failed: &'static str,
        hash: String,
        back: impl Fn(&Arc<dyn Backend>) -> Call<()> + 'static,
        reload: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let weak = cx.entity().downgrade();
        let undo = ToastAction {
            label: L("Undo", "Вернуть").to_owned(),
            run: Rc::new(move |m: &mut AppModel, cx: &mut Context<AppModel>| {
                let call = back(&m.backend());
                let task = m.act(failed, call, cx);
                let (weak, hash) = (weak.clone(), hash.clone());
                cx.spawn(async move |_: WeakEntity<AppModel>, cx: &mut AsyncApp| {
                    task.await;
                    let _ = weak.update(cx, |this, cx| {
                        if this.hash.as_deref() == Some(hash.as_str()) {
                            reload(this, cx);
                        }
                    });
                })
                .detach();
            }),
        };
        self.model.update(cx, |m, cx| {
            m.toast(said, ToastTone::Info, Some(UNDO_FOR), Some(undo), cx);
        });
    }

    // ---- a torrent in error ------------------------------------------------------------------

    fn mend_label(t: &Torrent) -> &'static str {
        mend_label(t)
    }

    fn mend(&self, t: &Torrent, cx: &mut Context<Self>) {
        mend(&self.model, t, cx);
    }

    /// The ways out of an error, under its words: the folder (`folder`: where no wide button says
    /// it), checking the files again (after they were put back by hand), and for ones that are
    /// gone, downloading them again.
    fn mend_buttons(
        &self,
        t: &Torrent,
        folder: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (t1, h) = (t.clone(), t.info_hash.clone());
        let tight = self.tight();
        let label = Self::mend_label(t);
        let again = t.error.as_deref().is_some_and(crate::present::files_gone).then(|| h.clone());
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .when(folder, |d| d.child(
                button(
                    SharedString::from(format!("mend-folder-{h}")),
                    Variant::Ghost,
                    true,
                    Some(glyph::FOLDER_OPEN),
                    if tight { mend_short(t) } else { label },
                    false,
                    p,
                )
                .when(tight, |d| d.tooltip(ui::tip(label)))
                .debug_selector(|| "mend-folder".into())
                .on_click(cx.listener(move |this, _, _, cx| this.mend(&t1, cx)))
            ))
            .child(
                button(
                    SharedString::from(format!("mend-check-{h}")),
                    Variant::Ghost,
                    true,
                    Some(glyph::RECHECK),
                    L("Check again", "Проверить снова"),
                    false,
                    p,
                )
                .debug_selector(|| "mend-check".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        L("Couldn't start the check", "Не удалось начать проверку"),
                        move |b| b.recheck(&h),
                        cx,
                    );
                })),
            )
            .children(again.map(|h| {
                button(
                    SharedString::from(format!("mend-again-{h}")),
                    Variant::Ghost,
                    true,
                    Some(glyph::DOWNLOAD),
                    crate::views::dialogs::again::label(),
                    false,
                    p,
                )
                .debug_selector(|| "mend-again".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.model.update(cx, |m, cx| crate::views::dialogs::again::ask(m, h, cx));
                }))
            }))
            .into_any_element()
    }

    /// A download pointed at a folder that holds a part of its files (issue #14): what its check
    /// found there, and the ways on: another folder, and (`rest`: where no wide button says it)
    /// downloading the rest into that one.
    fn found_plate(
        &self,
        t: &Torrent,
        rest: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        use crate::views::dialogs::use_folder;
        let found = t.found_part.as_ref()?;
        let tight = self.tight();
        let (h1, h2) = (t.info_hash.clone(), t.info_hash.clone());
        let words = Lf!(
            "{found}. The rest is not downloaded until you say so.",
            "{found}. Недостающее не качается, пока вы не скажете.",
            found = use_folder::found_words(found),
        );
        let buttons = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .when(rest, |d| d.child(
                button(
                    SharedString::from(format!("found-rest-{h1}")),
                    Variant::Primary,
                    true,
                    Some(glyph::DOWNLOAD),
                    if tight { use_folder::short_rest_label() } else { use_folder::rest_label() },
                    false,
                    p,
                )
                .when(tight, |d| d.tooltip(ui::tip(use_folder::rest_label())))
                .debug_selector(|| "found-rest".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h1.clone();
                    this.model.update(cx, |m, cx| use_folder::download_rest(m, h, cx));
                })),
            ))
            .child(
                button(
                    SharedString::from(format!("found-other-{h2}")),
                    Variant::Ghost,
                    true,
                    Some(glyph::FOLDER_OPEN),
                    if tight { use_folder::short_label() } else { use_folder::label() },
                    false,
                    p,
                )
                .when(tight, |d| d.tooltip(ui::tip(use_folder::label())))
                .debug_selector(|| "found-other".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    let model = this.model.clone();
                    use_folder::use_folder_dialog(model, vec![h2.clone()], cx);
                })),
            );
        Some(
            div()
                .id("found-part")
                .py(px(9.))
                .px(px(12.))
                .rounded(theme::r(10.))
                .bg(p.k.opacity(0.1))
                .flex()
                .flex_col()
                .gap(px(9.))
                .child(
                    div()
                        .text_size(theme::fs(12.5))
                        .line_height(theme::fs(17.))
                        .text_color(p.text)
                        .child(words),
                )
                .child(buttons)
                .into_any_element(),
        )
    }

    // ---- loading ---------------------------------------------------------------------------

    /// Another torrent (or none): everything loaded for the last one goes.
    fn reset_for_torrent(&mut self) {
        self.poll = None;
        self.info_task = None;
        self.haves = None;
        self.haves_failed = false;
        self.info = None;
        self.comment = Default::default();
        self.hash_copied = false;
        self.magnet_copied = false;
        self.path_copied = false;
        self.files = None;
        self.sel = None;
        self.files_changed(false);
        self.dirty = false;
        self.open_dirs.clear();
        self.clear_files_q = true;
        self.file_hover = None;
        self.file_key = None;
        self.files_pointed = false;
        self.peers = None;
        self.peers_all = false;
        self.tracker_rows = None;
        self.clear_trackers_box = true;
        self.own_open = Default::default();
        self.edit.begin();
        self.skip_blur = false;
        self.minutes = None;
        self.received = None;
        self.days = None;
        self.moving = false;
        self.popup = None;
        self.popup_gone.set(None);
        self.extra = Default::default();
        self.forget_picked = true;
        self.why = Default::default();
        self.renaming = None;
        self.log.forget();
    }

    /// The open select's choices go: they leave the way they came.
    fn close_select(&mut self) {
        if let Some(p) = self.popup.take() {
            self.popup_gone.set(Some(p));
        }
    }

    /// How often the piece map refreshes: often while pieces change.
    fn pieces_every(&self, cx: &Context<Self>) -> Duration {
        // (`wait_shown` below holds the loads while the window is off screen.)
        let busy = self
            .hash
            .as_deref()
            .and_then(|h| self.model.read(cx).torrent(h))
            .is_some_and(|t| matches!(t.state, StateName::Downloading | StateName::Checking));
        Duration::from_millis(match busy {
            true => 2000,
            _ if self.wants_traffic(cx) => 2500,
            _ => 15000,
        })
    }

    /// Starts the loads of the open tab (and stops the ones of the tab before).
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.poll = None;
        let Some(hash) = self.hash.clone() else {
            return;
        };
        let b = self.model.read(cx).backend();
        self.poll = match self.tab {
            // The panel's Overview, in its column or in the drawer: the upload by the minute, and
            // the piece map only while a download or a check changes it.
            DetailsTab::Overview if self.panel || !self.docked => Some(cx.spawn(
                async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut n: u32 = 0;
                    loop {
                        if !wait_shown(&this, cx).await {
                            break;
                        }
                        let want_pieces = this
                            .update(cx, |this, cx| {
                                this.hash
                                    .as_deref()
                                    .and_then(|h| this.model.read(cx).torrent(h))
                                    .is_some_and(|t| {
                                        t.kind == Kind::Intake && !t.finished
                                            || t.state == StateName::Checking
                                    })
                            })
                            .unwrap_or(false);
                        let traffic = ask_traffic(&this, &b, &hash, cx).await;
                        let haves = if want_pieces && n.is_multiple_of(2) {
                            Some(b.haves(&hash).await)
                        } else {
                            None
                        };
                        let avail = if haves.is_some() {
                            b.piece_availability(&hash).await.ok()
                        } else {
                            None
                        };
                        let disk = ask_disk(&this, &b, cx).await;
                        let ok = this.update(cx, |this, cx| {
                            this.got_disk(disk);
                            this.got_traffic(traffic);
                            if avail.is_some() {
                                this.extra.avail = avail;
                            }
                            match haves {
                                Some(Ok(h)) => {
                                    this.haves = Some(h);
                                    this.haves_failed = false;
                                }
                                Some(Err(_)) => this.haves_failed = true,
                                None => {}
                            }
                            cx.notify();
                        });
                        if ok.is_err() {
                            break;
                        }
                        n = n.wrapping_add(1);
                        cx.background_executor()
                            .timer(Duration::from_millis(2500))
                            .await;
                    }
                },
            )),
            DetailsTab::Overview => Some(cx.spawn(
                async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
                    if !wait_shown(&this, cx).await {
                        break;
                    }
                    let r = b.haves(&hash).await;
                    let avail = b.piece_availability(&hash).await.ok();
                    let disk = ask_disk(&this, &b, cx).await;
                    let wanted = this.update(cx, |this, cx| this.wants_traffic(cx));
                    let traffic = match wanted {
                        Ok(true) => ask_traffic(&this, &b, &hash, cx).await,
                        _ => Traffic::default(),
                    };
                    let every = this.update(cx, |this, cx| {
                        this.got_disk(disk);
                        this.got_traffic(traffic);
                        this.extra.avail = avail;
                        match r {
                            Ok(h) => {
                                this.haves = Some(h);
                                this.haves_failed = false;
                            }
                            Err(_) => this.haves_failed = true,
                        }
                        cx.notify();
                        this.pieces_every(cx)
                    });
                    let Ok(every) = every else { break };
                    cx.background_executor().timer(every).await;
                },
            )),
            DetailsTab::Files => Some(cx.spawn(
                async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
                    if !wait_shown(&this, cx).await {
                        break;
                    }
                    if let Ok(rows) = b.files(&hash).await
                        && this
                            .update(cx, |this, cx| this.got_files(rows, cx))
                            .is_err()
                    {
                        break;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(3000))
                        .await;
                },
            )),
            DetailsTab::Peers => Some(cx.spawn(
                async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
                    if !wait_shown(&this, cx).await {
                        break;
                    }
                    let rows = b.peers(&hash).await.unwrap_or_default();
                    let ok = this.update(cx, |this, cx| {
                        // The same peers draw nothing new.
                        if this.peers.as_ref() != Some(&rows) {
                            this.peers = Some(rows);
                            cx.notify();
                        }
                    });
                    if ok.is_err() {
                        break;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(1500))
                        .await;
                },
            )),
            DetailsTab::Trackers => {
                self.load_trackers(cx);
                None
            }
            DetailsTab::Sources => {
                self.load_sources(cx);
                None
            }
            // Options names a one-file download's file, to rename it there.
            DetailsTab::Options => {
                self.reload_files(cx);
                None
            }
            DetailsTab::Journal => self.poll_log(hash, b, cx),
        };
    }

    fn got_files(&mut self, rows: Vec<FileRow>, cx: &mut Context<Self>) {
        let mut ticks = false;
        if !(self.dirty && self.sel.is_some()) {
            let sel: BTreeSet<u32> = rows
                .iter()
                .filter(|f| f.included)
                .map(|f| f.index)
                .collect();
            if self.sel.as_ref() != Some(&sel) {
                self.sel = Some(sel);
                ticks = true;
            }
        }
        // A poll that brings the files as they are shown changes nothing: the folders' sums
        // stay (adding them up is a walk through the whole tree), nothing is drawn anew.
        if self.files.as_ref() == Some(&rows) {
            if ticks {
                self.files_changed(true);
            }
            // An order that waited (the pointer over the list, its five seconds) may be due.
            if ticks || self.file_tree.as_ref().is_some_and(|t| t.waits()) {
                cx.notify();
            }
            return;
        }
        let same = self.files.as_ref().is_some_and(|old| {
            old.len() == rows.len()
                && old
                    .iter()
                    .zip(&rows)
                    .all(|(a, b)| a.index == b.index && a.path == b.path)
        });
        self.files_changed(same);
        self.files = Some(rows);
        cx.notify();
    }

    /// Loads the files once more now (after a change of priority or selection).
    fn reload_files(&mut self, cx: &mut Context<Self>) {
        let Some(hash) = self.hash.clone() else {
            return;
        };
        let call = self.model.read(cx).backend().files(&hash);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(rows) = call.await {
                let _ = this.update(cx, |this, cx| {
                    if this.hash.as_deref() == Some(hash.as_str()) {
                        this.got_files(rows, cx);
                    }
                });
            }
        })
        .detach();
    }

    /// The tracker addresses of the editor.
    fn load_trackers(&mut self, cx: &mut Context<Self>) {
        let Some(hash) = self.hash.clone() else {
            return;
        };
        let call = self.model.read(cx).backend().trackers(&hash);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let rows = call.await.unwrap_or_default();
            let _ = this.update(cx, |this, cx| {
                if this.hash.as_deref() == Some(hash.as_str()) {
                    this.tracker_rows = Some(rows);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The facts of the .torrent file, once per torrent.
    fn load_info(&mut self, cx: &mut Context<Self>) {
        let Some(hash) = self.hash.clone() else {
            return;
        };
        let call = self.model.read(cx).backend().torrent_info(&hash);
        self.info_task = Some(
            cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                if let Ok(info) = call.await {
                    let _ = this.update(cx, |this, cx| {
                        this.comment = comment::Comment::of(info.comment.as_deref());
                        this.info = Some(info);
                        cx.notify();
                    });
                }
            }),
        );
    }

    /// Sets a flag now and clears it 1.5 s later (the tick on "copied" buttons).
    fn flash(&mut self, set: fn(&mut Self, bool), cx: &mut Context<Self>) {
        set(self, true);
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            let _ = this.update(cx, |this, cx| {
                set(this, false);
                cx.notify();
            });
        })
        .detach();
    }

    // ---- tabs and focus ----------------------------------------------------------------------

    fn set_tab(&mut self, tab: DetailsTab, cx: &mut Context<Self>) {
        if self.tab == tab {
            return;
        }
        self.save_boxes(cx);
        if self.tab == DetailsTab::Journal {
            // Asked for again by its tab, it is the torrent's and not the peer's of last time.
            self.log.forget();
        }
        self.tab = tab;
        self.popup = None;
        self.popup_gone.set(None);
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.restart(cx);
        cx.notify();
    }

    /// The model opened, changed or closed the drawer: load the new torrent and move the focus.
    fn follow(
        &mut self,
        want: Option<String>,
        tab: Option<DetailsTab>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_open = self.hash.is_some();
        self.save_boxes(cx);
        self.hash = want;
        if self.hash.is_none() {
            // Closing: the loads stop and the focus goes back to where it was; what the drawer
            // showed stays, to draw it while it slides out (the next torrent starts afresh).
            self.poll = None;
            self.info_task = None;
            // An open select goes with it at once: its choices float above the drawer and
            // would not fade with it.
            self.popup = None;
            self.popup_gone.set(None);
            if let Some(back) = self.back.take() {
                window.focus(&back, cx);
            }
            return;
        }
        self.reset_for_torrent();
        self.tab = tab.unwrap_or_default();
        self.scroll.set_offset(point(px(0.), px(0.)));
        if !was_open {
            self.back = window.focused(cx);
        }
        window.focus(&self.focus, cx);
        self.restart(cx);
        self.load_info(cx);
        // The file list tells whether Files has a tab (the Files tab loads it itself).
        if self.tab != DetailsTab::Files {
            self.reload_files(cx);
        }
    }

    fn ensure_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.inputs.is_some() {
            return;
        }
        let mut make = |cx: &mut Context<Self>| {
            let s = cx.new(|cx| InputState::new(window, cx));
            self.subs
                .push(cx.subscribe(&s, |_, _, ev: &InputEvent, cx| {
                    if matches!(ev, InputEvent::Change) {
                        cx.notify();
                    }
                }));
            s
        };
        let name = make(cx);
        let tags = make(cx);
        let up = make(cx);
        let down = make(cx);
        let peers = make(cx);
        let seed_time = make(cx);
        let ratio = make(cx);
        let idle = make(cx);
        let files_q = make(cx);
        files_q.update(cx, |s, cx| {
            s.set_placeholder(L("Find a file", "Найти файл"), window, cx)
        });
        // A box of Options saves on Enter and when it is left (`options.rs`).
        for (s, f) in [
            (&name, options::Field::Name),
            (&tags, options::Field::Tags),
            (&up, options::Field::Up),
            (&down, options::Field::Down),
            (&peers, options::Field::Peers),
        ] {
            self.subs.push(cx.subscribe_in(
                s,
                window,
                move |this, _, ev: &InputEvent, window, cx| match ev {
                    InputEvent::PressEnter { .. } => {
                        if let Some(t) = this.boxes_torrent(cx) {
                            this.save_box(&t, f, cx);
                        }
                    }
                    InputEvent::Blur => this.left_box(f, window, cx),
                    _ => {}
                },
            ));
        }
        // An own share limit applies the same way.
        for (s, which) in [
            (&ratio, share::Which::Ratio),
            (&seed_time, share::Which::Time),
            (&idle, share::Which::Idle),
        ] {
            self.subs.push(cx.subscribe_in(
                s,
                window,
                move |this, _, ev: &InputEvent, window, cx| match ev {
                    InputEvent::PressEnter { .. } => {
                        if let Some(t) = this.boxes_torrent(cx) {
                            this.apply_own_limit(&t, which, cx);
                        }
                    }
                    InputEvent::Blur => this.left_own_limit(which, window, cx),
                    _ => {}
                },
            ));
        }
        let trackers = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder("udp://tracker.example.org:1337/announce")
        });
        self.subs
            .push(cx.subscribe(&trackers, |_, _, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            }));
        self.inputs = Some(Inputs {
            name,
            tags,
            up,
            down,
            peers,
            seed_time,
            ratio,
            idle,
            trackers,
            files_q,
        });
    }

    /// Esc in one of the panel's text boxes: the file filter empties first; otherwise the box
    /// lets the focus go to the panel (the next Esc closes). A box of Options goes back to what
    /// it had, the others keep what was typed. False
    /// when no box of the panel has the focus.
    fn esc_in_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(i) = &self.inputs else {
            return false;
        };
        if i.files_q.focus_handle(cx).is_focused(window) && !i.files_q.read(cx).value().is_empty()
        {
            let q = i.files_q.clone();
            q.update(cx, |s, cx| s.set_value(String::new(), window, cx));
            cx.notify();
            return true;
        }
        // A box of Options goes back to what is there: it would save on being left.
        let was = [
            (&i.name, &self.filled.name),
            (&i.tags, &self.filled.tags),
            (&i.up, &self.filled.up),
            (&i.down, &self.filled.down),
            (&i.peers, &self.filled.peers),
        ];
        for (s, was) in was {
            if s.focus_handle(cx).is_focused(window) {
                s.clone().update(cx, |s, cx| s.set_value(was.clone(), window, cx));
            }
        }
        let boxes = [
            i.name.focus_handle(cx),
            i.tags.focus_handle(cx),
            i.up.focus_handle(cx),
            i.down.focus_handle(cx),
            i.peers.focus_handle(cx),
            i.seed_time.focus_handle(cx),
            i.ratio.focus_handle(cx),
            i.idle.focus_handle(cx),
            i.files_q.focus_handle(cx),
            i.trackers.focus_handle(cx),
        ];
        if boxes.iter().any(|f| f.is_focused(window)) || self.source_box_focused(window, cx) {
            self.skip_blur = self.own_limit_focused(window, cx);
            window.focus(&self.focus, cx);
            cx.notify();
            return true;
        }
        false
    }

    /// Fills the boxes from the torrent when another one opens, and the boxes nobody touched
    /// when this one changes elsewhere (the edit window, a rule, the Web UI); the placeholders
    /// follow the language.
    fn fill_inputs(&mut self, t: &Torrent, window: &mut Window, cx: &mut Context<Self>) {
        self.ensure_inputs(window, cx);
        let want = (t.info_hash.clone(), lang());
        let now = options::Filled::of(t);
        let same_for = self.inputs_for.as_ref() == Some(&want);
        if same_for && self.filled == now {
            return;
        }
        let new_torrent = self.inputs_for.as_ref().map(|x| &x.0) != Some(&t.info_hash);
        self.inputs_for = Some(want);
        let was = std::mem::replace(&mut self.filled, now.clone());
        let Some(i) = &self.inputs else { return };
        let no_limit = Lc("in an empty narrow box: no limit", "none", "нет").to_owned();
        type Same = fn(&str, &str) -> bool;
        let fields: [(&Entity<InputState>, String, String, Same, String); 8] = [
            (
                &i.name,
                was.name,
                now.name,
                options::same_text,
                t.original_name.clone(),
            ),
            (
                &i.tags,
                was.tags,
                now.tags,
                options::same_tags,
                L("e.g. linux, iso", "например, linux, iso").to_owned(),
            ),
            (&i.up, was.up, now.up, options::same_num, no_limit.clone()),
            (&i.down, was.down, now.down, options::same_num, no_limit.clone()),
            (&i.peers, was.peers, now.peers, options::same_num, no_limit),
            (
                &i.seed_time,
                was.seed_time,
                now.seed_time,
                options::same_num,
                "∞".into(),
            ),
            (
                &i.ratio,
                was.ratio,
                now.ratio,
                share::same_ratio,
                "2.0".into(),
            ),
            (&i.idle, was.idle, now.idle, options::same_num, "60".into()),
        ];
        for (s, was, now, same, placeholder) in fields {
            s.update(cx, |s, cx| {
                let untouched = was != now && {
                    let v = s.value();
                    same(&v, &was) || same(&v, &now)
                };
                if new_torrent || untouched {
                    s.set_value(now, window, cx);
                }
                if !same_for {
                    s.set_placeholder(placeholder, window, cx);
                }
            });
        }
    }

    /// F2 asked for this torrent's name (`AppModel::rename_torrent`): its box takes the focus
    /// with everything in it selected, so typing replaces the name and Enter saves it.
    ///
    /// The box of the download limit does so when «Изменить» of «Почему медленно?» led here.
    fn take_rename(&mut self, t: &Torrent, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.why.to_limit)
            && let Some(i) = &self.inputs
        {
            i.down.clone().update(cx, |s, cx| {
                s.focus(window, cx);
                s.select_all(window, cx);
            });
        }
        if self.model.read(cx).rename_wanted.as_deref() != Some(t.info_hash.as_str()) {
            return;
        }
        self.model.update(cx, |m, _| m.rename_wanted = None);
        let Some(i) = &self.inputs else { return };
        let name = i.name.clone();
        name.update(cx, |s, cx| {
            // The box is empty while the torrent goes by its own name: that name is what is
            // being changed, so it stands there to be edited.
            if s.value().is_empty() {
                s.set_value(t.name.clone(), window, cx);
            }
            s.focus(window, cx);
            s.select_all(window, cx);
        });
    }

    // ---- drawing ---------------------------------------------------------------------------

    /// A select and, while open, its choices under it over everything, with a clear layer
    /// around them that closes them on a click outside.
    #[allow(clippy::too_many_arguments)]
    fn select_with_popup(
        &self,
        id: &str,
        label: &str,
        small: bool,
        hi: bool,
        width: f32,
        which: Popup,
        choices: Vec<(String, bool)>,
        on_pick: OnPick,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let h = if small { 24. } else { 30. };
        let trigger = ui::select_box(SharedString::from(id.to_owned()), label, small, hi, self.popup == Some(which), p)
            .debug_selector(|| id.to_owned())
            .w(px(width));
        self.with_choices(id, trigger, (width, h + 2., small), which, choices, on_pick, window, p, cx)
            .w(px(width))
            .into_any_element()
    }

    /// `trigger` with the choices of `which` dropping in under it: a card at least `width` wide,
    /// `top` under the trigger's own top.
    #[allow(clippy::too_many_arguments)]
    fn with_choices(
        &self,
        id: &str,
        trigger: Stateful<Div>,
        (width, top, small): (f32, f32, bool),
        which: Popup,
        choices: Vec<(String, bool)>,
        on_pick: OnPick,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let open = self.popup == Some(which);
        let gone = self.popup_gone.get() == Some(which);
        // The choices drop in under the box and leave the same way; only the select that is
        // open or on its way out keeps a presence (a file list has a select per row).
        let v = if open || gone {
            anim::pop(window, cx, SharedString::from(format!("{id}-pop-v")), open)
        } else {
            None
        };
        if gone && v.is_none() {
            self.popup_gone.set(None);
        }
        let mut wrap = div().relative().flex_shrink_0().child(
            trigger.on_click(cx.listener(move |this, _, _, cx| {
                if this.popup == Some(which) {
                    this.close_select();
                } else {
                    this.close_select();
                    if this.popup_gone.get() == Some(which) {
                        this.popup_gone.set(None);
                    }
                    this.popup = Some(which);
                }
                cx.notify();
            })),
        );
        if open {
            let vp = window.viewport_size();
            wrap = wrap.child(
                deferred(
                    anchored().position(point(px(0.), px(0.))).child(
                        div()
                            .id(SharedString::from(format!("{id}-smoke")))
                            .occlude()
                            .w(vp.width)
                            .h(vp.height)
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.close_select();
                                    cx.notify();
                                }),
                            ),
                    ),
                )
                .with_priority(2),
            );
        }
        if let Some(v) = v {
            let mut card = ui::popup_card(
                SharedString::from(format!("{id}-pop{}", if open { "" } else { "-gone" })),
                width,
                open,
                p,
            );
            for (i, (label, on)) in choices.into_iter().enumerate() {
                let pick = on_pick.clone();
                let item = ui::popup_item(
                    SharedString::from(format!("{id}-pop-{i}")),
                    &label,
                    on,
                    open,
                    p,
                )
                .debug_selector(|| format!("{id}-pop-{i}"))
                .text_size(theme::fs(if small { 12. } else { 13. }));
                card = card.child(if open {
                    item.on_click(cx.listener(move |this, _, _, cx| {
                        this.close_select();
                        pick(this, i, cx);
                        cx.notify();
                    }))
                } else {
                    item
                });
            }
            wrap = wrap.child(
                div().absolute().top(px(top)).left_0().child(
                    deferred(
                        anchored()
                            .snap_to_window_with_margin(px(4.))
                            .child(anim::popped(card, v, false)),
                    )
                    .with_priority(3),
                ),
            );
        }
        wrap
    }

    /// Asks where to save the .torrent and copies it there.
    fn save_torrent(&self, hash: String, folder: &str, name: &str, cx: &mut Context<Self>) {
        crate::views::dialogs::save_torrent_dialog(
            self.model.clone(),
            hash,
            name,
            crate::views::dialogs::save_dir(folder),
            false,
            cx,
        );
    }
}

impl Render for DetailsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _prof = crate::prof::probe("details");
        if self.always_docked || self.model.read(cx).look() == crate::prefs::Look::Classic {
            self.panel = false;
            self.room = None;
            return self.render_docked(window, cx);
        }
        if self.model.read(cx).tablo_panel() {
            return self.render_panel(window, cx);
        }
        self.panel = false;
        if std::mem::take(&mut self.docked) {
            self.hash = None;
            self.reset_for_torrent();
        }
        let m = self.model.read(cx);
        let want = m.details.clone();
        let want_tab = m.details_tab;
        let live = m.details_torrent().cloned();
        if want != self.hash {
            self.follow(want, want_tab, window, cx);
        }
        // The drawer slides in from the right edge and back out to it, interruptibly: closing
        // it while it comes in turns it around from where it is.
        let open = self.hash.is_some() && live.is_some();
        if open {
            self.last = live.clone();
        }
        let Some(v) = self.shown.tick(
            open,
            crate::motion::DRAWER_IN,
            crate::motion::DRAWER_OUT,
            window,
            cx,
        ) else {
            if self.last.take().is_some() && self.hash.is_none() {
                self.reset_for_torrent();
            }
            return div().into_any_element();
        };
        let leaving = self.shown.leaving();
        let Some(t) = live.filter(|_| open).or_else(|| self.last.clone()) else {
            return div().into_any_element();
        };
        // A tab the torrent has not got (Files of a single file, HTTP sources of Air's) shows
        // the Overview, as in the column.
        let files_n = self.files.as_ref().map(Vec::len);
        let tabs = panel::tabs_of(&t, files_n, self.has_sources(&t));
        if !leaving && (files_n.is_some() || self.tab != DetailsTab::Files) && !tabs.contains(&self.tab) {
            self.set_tab(DetailsTab::Overview, cx);
        }
        let mut p = theme::colors(cx);
        (p.k, p.k_ink) = p.accent(t.kind);
        self.room = Some(size::DRAWER - 1. - 2. * 16.);

        let shadow = gpui_kit::BoxShadow {
            color: if p.dark {
                gpui_kit::black().opacity(0.35)
            } else {
                gpui_kit::hsla(0.58, 0.36, 0.09, 0.14)
            },
            offset: point(px(if p.dark { -20. } else { -16. }), px(0.)),
            blur_radius: px(if p.dark { 60. } else { 48. }),
            spread_radius: px(0.),
            inset: false,
        };
        let drawer = div()
            .id("drawer")
            .debug_selector(|| "drawer".into())
            .track_focus(&self.focus)
            .occlude()
            .absolute()
            .top(px(size::title_bar()))
            .right_0()
            .bottom_0()
            .w(px(size::DRAWER))
            .flex()
            .flex_col()
            .bg(p.bg_2)
            .border_l_1()
            .border_color(p.line_2)
            .shadow(vec![shadow])
            .text_size(theme::fs(13.))
            .on_action(cx.listener(Self::esc_in_panel));
        let drawer = self
            .panel_page(drawer, &t, &tabs, &p, window, cx)
            // On its way out it is only a picture: a clear sheet over it takes the clicks.
            .when(leaving, |d| {
                d.child(
                    div()
                        .id("drawer-leaving")
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .occlude(),
                )
            });
        crate::motion::slide_in_right(drawer, v, DRAWER_TRAVEL).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_round_the_tabs() {
        let all = DetailsTab::SHOWN;
        assert_eq!(
            step_tab(&all, DetailsTab::Overview, true),
            DetailsTab::Files
        );
        assert_eq!(
            step_tab(&all, DetailsTab::Overview, false),
            DetailsTab::Options
        );
        assert_eq!(
            step_tab(&all, DetailsTab::Options, true),
            DetailsTab::Overview
        );
        // A hidden tab is stepped over.
        let some = [DetailsTab::Overview, DetailsTab::Peers];
        assert_eq!(
            step_tab(&some, DetailsTab::Overview, true),
            DetailsTab::Peers
        );
    }
}
