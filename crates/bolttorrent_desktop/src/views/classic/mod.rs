//! «Классика»: the second look of the main window, a standard torrent client made with care
//! (docs/internal/ui-research/bolttorrent4/torrent.html, variant A). Top to bottom: the title bar
//! with its menus (40 px), the toolbar (48), the sidebar of filters (214 wide) beside the table
//! of torrents with the details pane under it, the status bar (28).
//!
//! The pane is the details view docked under the table or beside it
//! (`DetailsView::render_docked`); this view draws its tab strip, keeps its size and lets it be
//! dragged. The arrangement is the user's (`layout::ClassicLayout`): the sidebar's width and
//! sections, the columns, where the pane docks, the toolbar's labels, the menu bar, the status
//! bar's parts. Dialogs, toasts, the palette, Settings and the other windows stay the shared
//! overlays of the root view.

mod anim;
pub mod picker;
mod side;
mod status;
mod strip;
mod table;
mod title;
mod toolbar;
mod ui;

use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::{
    App, AppContext as _, Context, DragMoveEvent, Entity, FocusHandle, Focusable as _,
    InteractiveElement as _, IntoElement, KeyBinding, KeyDownEvent, ModifiersChangedEvent,
    MouseButton, ParentElement as _, Pixels, Point, Render, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, actions, anchored,
    deferred, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Kind, SessionStats, Source, StateName, Torrent},
    i18n::{L, Lang},
    layout::{self, ClassicLayout, Column, PaneDock, Panel, Section},
    model::{AppModel, Gate, ToastTone},
    prefs::Look,
    theme,
    views::{
        details::DetailsView,
        drag,
        list::{actions as row_actions, sort::paused_now},
        popout,
        stats::StatsView,
    },
};

pub use strip::tab_look;
pub use table::{Sort, leeches, seeds};
pub use title::{caption_buttons, mark};
pub use ui::grouped;

actions!(
    bolttorrent_classic,
    [
        /// File → Add magnet link: the one on the clipboard, else the add dialog
        AddMagnet,
        /// Edit → Start / Pause / Remove: the picked rows, or the selected one
        StartSelected,
        PauseSelected,
        RemoveSelected,
        /// Edit → Select all
        SelectAll,
        /// Edit → Up / Down in the queue
        QueueUpSelected,
        QueueDownSelected,
        /// View → Details pane
        TogglePane,
        /// Ctrl+Shift+J: the details pane under the table or beside it
        SwapPaneDock,
        /// View → Look
        LookTablo,
        LookClassic,
        /// File → Quit
        Quit,
        /// Help → About
        About,
        /// Help → Keyboard shortcuts
        ShowKeys,
    ]
);

/// The key context of the whole layout: the menus dispatch their actions from it.
const ROOT: &str = "ClassicRoot";
/// The table's context: the list keys of Tablo (`views::list::bind_keys`) apply in it.
const LIST: &str = "TorrentList";

pub const TITLE_H: f32 = 40.;
pub const TOOL_H: f32 = 48.;
pub const STATUS_H: f32 = 28.;
/// The pane's tab strip; a folded pane keeps only it.
pub const STRIP_H: f32 = 38.;
/// The table keeps at least this much beside a pane docked on the right.
const TABLE_MIN: f32 = 420.;

/// Hints in the menus for the keys the table already has.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("delete", RemoveSelected, Some(ROOT)),
        KeyBinding::new("ctrl-a", SelectAll, Some(ROOT)),
        KeyBinding::new("alt-up", QueueUpSelected, Some(ROOT)),
        KeyBinding::new("alt-down", QueueDownSelected, Some(ROOT)),
        KeyBinding::new("ctrl-j", TogglePane, Some(ROOT)),
        KeyBinding::new("ctrl-shift-j", SwapPaneDock, Some(ROOT)),
    ]);
}

/// The status groups of the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    All,
    Downloading,
    Seeding,
    Completed,
    Paused,
    Queued,
    Checking,
    Errors,
}

impl Status {
    pub const ALL: [Status; 8] = [
        Status::All,
        Status::Downloading,
        Status::Seeding,
        Status::Completed,
        Status::Paused,
        Status::Queued,
        Status::Checking,
        Status::Errors,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Status::All => L("All", "Все"),
            Status::Downloading => L("Downloading", "Качаются"),
            Status::Seeding => L("Seeding", "Раздаются"),
            Status::Completed => L("Completed", "Завершены"),
            Status::Paused => L("Paused", "На паузе"),
            Status::Queued => L("Queued", "В очереди"),
            Status::Checking => L("Checking", "Проверка"),
            Status::Errors => L("Errors", "Ошибки"),
        }
    }

    pub fn passes(self, t: &Torrent) -> bool {
        use StateName as S;
        match self {
            Status::All => true,
            Status::Downloading => t.state == S::Downloading,
            Status::Seeding => t.state == S::Seeding,
            Status::Completed => complete(t),
            Status::Paused => matches!(t.state, S::Paused | S::Done),
            Status::Queued => matches!(t.state, S::Queued | S::WaitingAdapter | S::WaitingNetwork),
            Status::Checking => t.state == S::Checking,
            Status::Errors => t.state == S::Error,
        }
    }
}

/// All of it is on disk (qBittorrent's "Completed"): finished downloads and Air's own files.
pub fn complete(t: &Torrent) -> bool {
    t.finished
        || (t.selected_bytes > 0
            && t.progress_bytes >= t.selected_bytes
            && !matches!(t.state, StateName::Checking | StateName::Error))
}

/// The site of a tracker host, the way a sidebar groups them: "bt4.t-example.org" → "t-example.org".
pub fn site(host: &str) -> String {
    let host = host.split(':').next().unwrap_or(host);
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return host.to_owned();
    }
    let parts: Vec<&str> = host.split('.').filter(|s| !s.is_empty()).collect();
    if parts.len() <= 2 {
        return parts.join(".");
    }
    parts[parts.len() - 2..].join(".")
}

/// The open row menu: a gpui-component popup at the mouse or under the row.
struct RowMenu {
    menu: Entity<PopupMenu>,
    at: Point<Pixels>,
    _sub: Subscription,
}

/// What a menu of the layout runs on the view.
pub(super) type Run = std::rc::Rc<dyn Fn(&mut ClassicView, &mut Window, &mut Context<ClassicView>)>;

/// A line of a menu of the layout (`ClassicView::popup`).
pub(super) enum Pop {
    Sep,
    Title(&'static str),
    Item {
        label: String,
        icon: Option<&'static str>,
        checked: bool,
        disabled: bool,
        run: Run,
    },
}

impl Pop {
    pub(super) fn item(
        label: impl Into<String>,
        icon: Option<&'static str>,
        run: impl Fn(&mut ClassicView, &mut Window, &mut Context<ClassicView>) + 'static,
    ) -> Pop {
        Pop::Item {
            label: label.into(),
            icon,
            checked: false,
            disabled: false,
            run: std::rc::Rc::new(run),
        }
    }

    pub(super) fn check(
        label: impl Into<String>,
        checked: bool,
        disabled: bool,
        run: impl Fn(&mut ClassicView, &mut Window, &mut Context<ClassicView>) + 'static,
    ) -> Pop {
        Pop::Item {
            label: label.into(),
            icon: None,
            checked,
            disabled,
            run: std::rc::Rc::new(run),
        }
    }
}

/// The pane's edge being dragged: its top under the table, its left beside it.
#[derive(Clone, Copy)]
struct PaneDrag;

/// The sidebar's right edge being dragged.
#[derive(Clone, Copy)]
struct SideDrag;

/// What one frame of the layout reads from the model.
pub(crate) struct Frame {
    pub mode: Kind,
    pub ready: bool,
    pub stats_open: bool,
    /// The open network's torrents, in the engine's order.
    pub all: Vec<Torrent>,
    /// What passes the filters, in the table's order.
    pub rows: Vec<Torrent>,
    pub selected: Option<String>,
    pub picked: Vec<String>,
    pub search: String,
}

pub struct ClassicView {
    model: Entity<AppModel>,
    details: Entity<DetailsView>,
    stats: Entity<StatsView>,
    /// The whole layout: the menus send their actions from here.
    focus: FocusHandle,
    /// The table: the list keys work while it has the focus.
    table_focus: FocusHandle,
    /// The filter box of the toolbar, made on the first draw (an input needs the window).
    search: Option<Entity<InputState>>,
    search_lang: Option<Lang>,
    subs: Vec<Subscription>,
    scroll: ScrollHandle,
    side_scroll: ScrollHandle,
    /// The sidebar's filters within the open network.
    status: Status,
    category: Option<String>,
    tracker: Option<String>,
    filters_for: Kind,
    sort: Sort,
    /// The steady order of the table, its "#" numbers, and what they were worked out for.
    order: Vec<String>,
    numbers: HashMap<String, usize>,
    order_for: Option<(Kind, Sort, u64)>,
    /// The rows of the last frame, in order: the keys move through them.
    rows: Vec<String>,
    hovered: Option<String>,
    /// The keyboard moved last.
    kbd: bool,
    scrolled_to: Option<String>,
    row_menu: Option<RowMenu>,
    session: Option<SessionStats>,
    /// The drive of the download folder and its free bytes.
    free: Option<(String, u64)>,
    focus_taken: bool,
    /// Where a dragged column or section would land: before (false) or after this one.
    col_drop: Option<(Column, bool)>,
    section_drop: Option<(Section, bool)>,
    /// A column's edge being dragged.
    resizing: Option<table::Resize>,
    /// The table's width this frame.
    table_w: f32,
    /// The menu bar is shown by Alt while the layout hides it.
    menu_peek: bool,
    /// Alt is down and nothing was pressed with it yet.
    alt_alone: bool,
    _polls: Vec<Task<()>>,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl ClassicView {
    pub fn new(
        model: Entity<AppModel>,
        details: Entity<DetailsView>,
        stats: Entity<StatsView>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        let mode = model.read(cx).mode;
        let polls = vec![
            status::poll_session(&model, cx),
            status::poll_free(&model, cx),
        ];
        Self {
            model,
            details,
            stats,
            focus: cx.focus_handle(),
            table_focus: cx.focus_handle(),
            search: None,
            search_lang: None,
            subs: Vec::new(),
            scroll: ScrollHandle::new(),
            side_scroll: ScrollHandle::new(),
            status: Status::All,
            category: None,
            tracker: None,
            filters_for: mode,
            sort: Sort::default(),
            order: Vec::new(),
            numbers: HashMap::new(),
            order_for: None,
            rows: Vec::new(),
            hovered: None,
            kbd: false,
            scrolled_to: None,
            row_menu: None,
            session: None,
            free: None,
            focus_taken: false,
            col_drop: None,
            section_drop: None,
            resizing: None,
            table_w: 0.,
            menu_peek: false,
            alt_alone: false,
            _polls: polls,
        }
    }

    // ---- the arrangement ---------------------------------------------------------------------

    pub(super) fn layout(&self, cx: &App) -> ClassicLayout {
        self.model.read(cx).prefs.layout.classic.clone()
    }

    /// Changes the arrangement (saved shortly after).
    pub(super) fn edit_layout(
        &self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut ClassicLayout),
    ) {
        self.model
            .update(cx, |m, cx| m.edit_layout(|l| edit(&mut l.classic), cx));
    }

    /// The menu bar shows: by the layout, or for a while by Alt.
    pub(super) fn menus_shown(&self, cx: &App) -> bool {
        self.menu_peek || self.model.read(cx).prefs.layout.classic.menu_bar
    }

    /// Alt alone shows a hidden menu bar, or hides it again, as in Windows' own programs.
    fn modifiers(&mut self, ev: &ModifiersChangedEvent, cx: &mut Context<Self>) {
        let m = ev.modifiers;
        if m.alt && !m.control && !m.shift && !m.platform {
            self.alt_alone = true;
        } else if !m.alt && std::mem::take(&mut self.alt_alone) {
            if !self.layout(cx).menu_bar {
                self.menu_peek = !self.menu_peek;
                cx.notify();
            }
        } else {
            self.alt_alone = false;
        }
    }

    /// The width of the side bar as drawn (0 when it is hidden), with its border.
    fn side_room(l: &ClassicLayout) -> f32 {
        if l.side { l.side_w + 1. } else { 0. }
    }

    fn drag_side(&mut self, ev: &DragMoveEvent<SideDrag>, cx: &mut Context<Self>) {
        let w = (ev.event.position.x - ev.bounds.left()).as_f32();
        let w = w.clamp(layout::SIDE_MIN, layout::SIDE_MAX);
        if (self.layout(cx).side_w - w).abs() > 0.5 {
            self.edit_layout(cx, |l| l.side_w = w);
        }
    }

    // ---- reading -----------------------------------------------------------------------------

    fn frame(&mut self, cx: &mut Context<Self>) -> Frame {
        let m = self.model.read(cx);
        let mode = m.mode;
        if mode != self.filters_for {
            // Categories and trackers belong to a network; the status filter carries over.
            self.filters_for = mode;
            self.category = None;
            self.tracker = None;
        }
        let all: Vec<Torrent> = m.torrents_of(mode).into_iter().cloned().collect();
        let mut f = Frame {
            mode,
            ready: m.snap.is_some(),
            stats_open: m.stats_open,
            rows: Vec::new(),
            selected: m.selected.get(mode).clone(),
            picked: m.picked.clone(),
            search: m.search.clone(),
            all,
        };
        self.reorder(&f, unix_now());
        let by_hash: HashMap<&str, &Torrent> =
            f.all.iter().map(|t| (t.info_hash.as_str(), t)).collect();
        let q = f.search.trim().to_lowercase();
        f.rows = self
            .order
            .iter()
            .filter_map(|h| by_hash.get(h.as_str()).copied())
            .filter(|t| self.passes(t) && (q.is_empty() || t.name.to_lowercase().contains(&q)))
            .cloned()
            .collect();
        self.rows = f.rows.iter().map(|t| t.info_hash.clone()).collect();
        f
    }

    /// The sidebar's filters (the search box is applied with them).
    fn passes(&self, t: &Torrent) -> bool {
        self.status.passes(t)
            && self
                .category
                .as_ref()
                .is_none_or(|c| t.category.as_deref() == Some(c.as_str()))
            && self
                .tracker
                .as_ref()
                .is_none_or(|s| t.trackers.iter().any(|x| site(&x.host) == *s))
    }

    /// The torrents an action of the toolbar or the menus works on: the picked rows, else the
    /// selected one.
    fn targets(&self, cx: &App) -> Vec<Torrent> {
        let m = self.model.read(cx);
        let list = m.torrents_of(m.mode);
        if !m.picked.is_empty() {
            return list
                .into_iter()
                .filter(|t| m.picked.contains(&t.info_hash))
                .cloned()
                .collect();
        }
        let sel = m.selected.get(m.mode).clone();
        list.into_iter()
            .filter(|t| Some(&t.info_hash) == sel.as_ref())
            .cloned()
            .collect()
    }

    /// The selected torrent, for the queue buttons.
    fn cursor(&self, cx: &App) -> Option<Torrent> {
        let m = self.model.read(cx);
        let sel = m.selected.get(m.mode).clone()?;
        m.torrent(&sel).filter(|t| t.kind == m.mode).cloned()
    }

    // ---- what the toolbar and the menus do ---------------------------------------------------

    fn start_selected(&mut self, cx: &mut Context<Self>) {
        for t in self.targets(cx) {
            if paused_now(&t) {
                row_actions::set_paused(&self.model, &t.info_hash, false, cx);
            }
        }
    }

    fn pause_selected(&mut self, cx: &mut Context<Self>) {
        for t in self
            .targets(cx)
            .into_iter()
            .filter(|t| !paused_now(t) && t.state != StateName::Error)
        {
            row_actions::set_paused(&self.model, &t.info_hash, true, cx);
        }
    }

    fn remove_selected(&mut self, cx: &mut Context<Self>) {
        let hashes: Vec<String> = self.targets(cx).into_iter().map(|t| t.info_hash).collect();
        if !hashes.is_empty() {
            self.model
                .update(cx, |m, cx| m.ask_remove(Some(hashes), cx));
        }
    }

    fn queue_selected(&mut self, up: bool, cx: &mut Context<Self>) {
        let Some(t) = self.cursor(cx) else { return };
        let Some(q) = t
            .queue_pos
            .filter(|_| t.kind == Kind::Intake && !t.finished)
        else {
            return;
        };
        if up && q == 0 {
            return;
        }
        let pos = if up { q - 1 } else { q + 1 };
        row_actions::move_in_queue(&self.model, &t.info_hash, pos, cx);
    }

    fn add_magnet(&mut self, cx: &mut Context<Self>) {
        let clip = cx
            .read_from_clipboard()
            .and_then(|c| c.text())
            .and_then(|t| crate::model::source_of(&t))
            .filter(|s| matches!(s, Source::Magnet(_)));
        self.model.update(cx, |m, cx| match clip {
            Some(s) => m.receive(vec![s], cx),
            None => {
                let gate = Gate {
                    kind: m.mode,
                    source: None,
                };
                m.open_gate(Some(gate), cx)
            }
        });
    }

    fn about(&mut self, cx: &mut Context<Self>) {
        let text = format!(
            "BoltTorrent {} · {}",
            env!("CARGO_PKG_VERSION"),
            L(
                "BitTorrent with a kill switch on TorrentVPN",
                "BitTorrent с killswitch на TorrentVPN",
            )
        );
        self.model
            .update(cx, |m, cx| m.toast(text, ToastTone::Info, None, None, cx));
    }

    // ---- the row menu ------------------------------------------------------------------------

    fn close_row_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.row_menu.take().is_some() {
            window.focus(&self.table_focus, cx);
            cx.notify();
        }
    }

    /// A menu of the layout (the table's header, a sidebar section) at `at`, in the place of
    /// the row menu.
    pub(super) fn popup(
        &mut self,
        at: Point<Pixels>,
        items: Vec<Pop>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.weak_entity();
        let menu = PopupMenu::build(window, cx, move |mut menu, _, _| {
            for it in items {
                menu = match it {
                    Pop::Sep => menu.separator(),
                    Pop::Title(t) => menu.label(t),
                    Pop::Item {
                        label,
                        icon,
                        checked,
                        disabled,
                        run,
                    } => {
                        let view = view.clone();
                        let mut item = gpui_kit::component::menu::PopupMenuItem::new(label)
                            .checked(checked)
                            .disabled(disabled)
                            .on_click(move |_, window, cx| {
                                let _ = view.update(cx, |this, cx| run(this, window, cx));
                            });
                        if let Some(i) = icon {
                            item = item.icon(
                                gpui_kit::component::Icon::empty().path(format!("icons/{i}.svg")),
                            );
                        }
                        menu.item(item)
                    }
                };
            }
            menu.min_w(px(220.))
        });
        let sub = cx.subscribe_in(
            &menu,
            window,
            |this, _, _: &gpui_kit::DismissEvent, window, cx| this.close_row_menu(window, cx),
        );
        let fh = menu.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        self.row_menu = Some(RowMenu {
            menu,
            at,
            _sub: sub,
        });
        cx.notify();
    }

    // ---- the pane ----------------------------------------------------------------------------

    /// The highest the pane may be in a main column of `main_h`: the table keeps a header and
    /// three rows.
    fn pane_max(main_h: f32) -> f32 {
        ClassicLayout::pane_max(main_h, table::HEAD_H, table::ROW_H)
    }

    /// The pane's edge follows the pointer; `ev.bounds` is the main area (table and pane).
    fn drag_pane(&mut self, ev: &DragMoveEvent<PaneDrag>, cx: &mut Context<Self>) {
        let l = self.layout(cx);
        let b = ev.bounds;
        let at = ev.event.position;
        match l.pane {
            PaneDock::Bottom => {
                let want = (b.bottom() - at.y).as_f32();
                let h = want.clamp(layout::PANE_MIN, Self::pane_max(b.size.height.as_f32()));
                if (l.pane_h - h).abs() > 0.5 {
                    self.edit_layout(cx, |l| l.pane_h = h);
                }
            }
            PaneDock::Right => {
                let want = (b.right() - at.x).as_f32();
                let max = ClassicLayout::pane_w_max(b.size.width.as_f32(), TABLE_MIN);
                let w = want.clamp(layout::PANE_W_MIN, max);
                if (l.pane_w - w).abs() > 0.5 {
                    self.edit_layout(cx, |l| l.pane_w = w);
                }
            }
            PaneDock::Hidden => {}
        }
        if self.model.read(cx).pane_folded {
            self.model.update(cx, |m, cx| m.fold_pane(false, cx));
        }
    }

    /// Ctrl+J: folds or unfolds the pane; a hidden pane comes back under the table.
    fn toggle_pane(&mut self, cx: &mut Context<Self>) {
        if self.layout(cx).pane == PaneDock::Hidden {
            self.edit_layout(cx, |l| l.pane = PaneDock::Bottom);
            self.model.update(cx, |m, cx| m.fold_pane(false, cx));
            return;
        }
        self.model.update(cx, |m, cx| {
            let folded = !m.pane_folded;
            m.fold_pane(folded, cx)
        });
    }

    /// The pane under the table or beside it.
    pub(super) fn dock_pane(&mut self, dock: PaneDock, cx: &mut Context<Self>) {
        self.edit_layout(cx, |l| l.pane = dock);
        if dock != PaneDock::Hidden {
            self.model.update(cx, |m, cx| m.fold_pane(false, cx));
        }
    }

    /// The details pane with its strip and the grip of its edge, in a main area `main` (width,
    /// height) big.
    fn render_pane(
        &mut self,
        f: &Frame,
        l: &ClassicLayout,
        (main_w, main_h): (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let p = theme::colors(cx);
        // A drag holds the size: it follows the pointer instead of easing.
        let dragging = cx.has_active_drag();
        let folded = self.model.read(cx).pane_folded;
        let right = l.pane == PaneDock::Right;
        let strip = self.render_strip(f, right, window, cx);
        let body = div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(self.details.clone());
        if right {
            let max = ClassicLayout::pane_w_max(main_w, TABLE_MIN);
            let w = if folded { 0. } else { l.pane_w.min(max) };
            let w = anim::ease_unless(window, cx, "cl-pane-w", w, anim::SLIDE, dragging);
            let grip = drag::grip("cl-pane-grip-v", true, p.blue.opacity(0.6))
                .left(px(-4.))
                .on_drag(PaneDrag, |_, _, _, cx| cx.new(|_| gpui_kit::EmptyView))
                .on_click(cx.listener(|this, ev: &gpui_kit::ClickEvent, _, cx| {
                    if ev.click_count() == 2 {
                        this.edit_layout(cx, |l| l.pane_w = layout::PANE_W);
                    }
                }));
            return div()
                .relative()
                .flex_shrink_0()
                .w(px(w))
                .h_full()
                .flex()
                .flex_col()
                .when(w > 0.5, |d| d.border_l_1())
                .border_color(p.line_2)
                .bg(p.window_bg())
                .overflow_hidden()
                .child(strip)
                .child(body)
                .when(!folded, |d| d.child(grip))
                .into_any_element();
        }
        let h = if folded {
            STRIP_H
        } else {
            l.pane_h.min(Self::pane_max(main_h))
        };
        let h = anim::ease_unless(window, cx, "cl-pane-h", h, anim::SLIDE, dragging);
        let grip = drag::grip("cl-pane-grip", false, p.blue.opacity(0.6))
            .top(px(-4.))
            .on_drag(PaneDrag, |_, _, _, cx| cx.new(|_| gpui_kit::EmptyView))
            .on_click(cx.listener(|this, ev: &gpui_kit::ClickEvent, _, cx| {
                if ev.click_count() == 2 {
                    this.edit_layout(cx, |l| l.pane_h = layout::PANE_H);
                }
            }));
        div()
            .relative()
            .flex_shrink_0()
            .h(px(h))
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(p.line_2)
            .bg(p.window_bg())
            .child(strip)
            .child(body)
            .child(grip)
            .into_any_element()
    }
}

impl Render for ClassicView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let f = self.frame(cx);

        // A row menu whose torrent went away closes.
        if self.row_menu.is_some() && f.all.is_empty() {
            self.row_menu = None;
        }
        if f.ready && !f.stats_open && !self.focus_taken {
            self.focus_taken = true;
            window.focus(&self.table_focus, cx);
        }

        // Drops that ended outside their targets leave nothing behind.
        let dragging = cx.has_active_drag();
        if !dragging {
            self.col_drop = None;
            self.section_drop = None;
            self.resizing = None;
        }
        let l = self.layout(cx);
        let vp = window.viewport_size();
        let main_h = vp.height.as_f32() - TITLE_H - TOOL_H - STATUS_H;
        let main_w = vp.width.as_f32() - Self::side_room(&l);
        let folded = self.model.read(cx).pane_folded;
        // The details in a window of their own leave the table the whole main area.
        let detached = popout::is_open(cx, Panel::Details);
        let pane_dock = if detached { PaneDock::Hidden } else { l.pane };
        self.table_w = match pane_dock {
            PaneDock::Right if !folded => {
                main_w - 1. - l.pane_w.min(ClassicLayout::pane_w_max(main_w, TABLE_MIN))
            }
            _ => main_w,
        };

        let main = if f.stats_open {
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(self.stats.clone())
                .child(
                    div()
                        .absolute()
                        .top(px(10.))
                        .right(px(12.))
                        .child(popout::button("cl-stats-out", Panel::Stats, &p)),
                )
                .into_any_element()
        } else {
            let table = self.render_table(&f, window, cx);
            let pane = (pane_dock != PaneDock::Hidden)
                .then(|| self.render_pane(&f, &l, (main_w, main_h), window, cx));
            div()
                .id("cl-main")
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .when(pane_dock != PaneDock::Right, |d| d.flex_col())
                .on_drag_move(
                    cx.listener(|this, ev: &DragMoveEvent<PaneDrag>, _, cx| this.drag_pane(ev, cx)),
                )
                .child(table)
                .children(pane)
                .into_any_element()
        };

        // The sidebar, eased in and out; its right edge resizes it.
        let side_w = if l.side { l.side_w } else { 0. };
        let side_w = anim::ease_unless(window, cx, "cl-side-w", side_w, anim::SLIDE, dragging);
        let side = (side_w > 0.5).then(|| {
            div()
                .flex_shrink_0()
                .w(px(side_w))
                .h_full()
                .overflow_hidden()
                .child(self.render_side(&f, l.side_w, window, cx))
        });
        let side_grip = l.side.then(|| {
            drag::grip("cl-side-grip", true, p.blue.opacity(0.6))
                .left(px(side_w - 4.))
                .on_drag(SideDrag, |_, _, _, cx| cx.new(|_| gpui_kit::EmptyView))
                .on_click(cx.listener(|this, ev: &gpui_kit::ClickEvent, _, cx| {
                    if ev.click_count() == 2 {
                        this.edit_layout(cx, |l| l.side_w = layout::SIDE_W);
                    }
                }))
        });

        let row_menu = self.row_menu.as_ref().map(|rm| {
            deferred(
                anchored()
                    .position(rm.at)
                    .snap_to_window_with_margin(px(8.))
                    .child(rm.menu.clone()),
            )
            .with_priority(2)
        });

        div()
            .id("classic")
            .key_context(ROOT)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .text_size(px(12.5))
            .on_action(cx.listener(|this, _: &AddMagnet, _, cx| this.add_magnet(cx)))
            .on_action(cx.listener(|this, _: &StartSelected, _, cx| this.start_selected(cx)))
            .on_action(cx.listener(|this, _: &PauseSelected, _, cx| this.pause_selected(cx)))
            .on_action(cx.listener(|this, _: &RemoveSelected, _, cx| this.remove_selected(cx)))
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| {
                let all = this.rows.clone();
                this.model.update(cx, |m, cx| m.set_picked(all, cx));
            }))
            .on_action(
                cx.listener(|this, _: &QueueUpSelected, _, cx| this.queue_selected(true, cx)),
            )
            .on_action(
                cx.listener(|this, _: &QueueDownSelected, _, cx| this.queue_selected(false, cx)),
            )
            .on_action(cx.listener(|this, _: &TogglePane, _, cx| this.toggle_pane(cx)))
            .on_action(cx.listener(|this, _: &SwapPaneDock, _, cx| {
                let next = match this.layout(cx).pane {
                    PaneDock::Right => PaneDock::Bottom,
                    _ => PaneDock::Right,
                };
                this.dock_pane(next, cx);
            }))
            .on_action(cx.listener(|this, _: &LookTablo, _, cx| {
                this.model.update(cx, |m, cx| m.set_look(Look::Tablo, cx));
            }))
            .on_action(cx.listener(|this, _: &LookClassic, _, cx| {
                this.model.update(cx, |m, cx| m.set_look(Look::Classic, cx));
            }))
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &About, _, cx| this.about(cx)))
            .on_action(cx.listener(|this, _: &ShowKeys, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_settings(true, Some(crate::model::SettingsSection::Keys), cx)
                });
            }))
            .on_modifiers_changed(
                cx.listener(|this, ev: &ModifiersChangedEvent, _, cx| this.modifiers(ev, cx)),
            )
            .capture_key_down(cx.listener(|this, _: &KeyDownEvent, _, _| {
                this.alt_alone = false;
            }))
            .child(self.render_title(window, cx))
            .child(self.render_toolbar(&f, window, cx))
            .child(
                div()
                    .id("cl-body")
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .on_drag_move(cx.listener(|this, ev: &DragMoveEvent<SideDrag>, _, cx| {
                        this.drag_side(ev, cx)
                    }))
                    // A click in the window puts away a menu bar that Alt showed.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if std::mem::take(&mut this.menu_peek) {
                                cx.notify();
                            }
                        }),
                    )
                    .children(side)
                    .child(main)
                    .children(side_grip),
            )
            .child(self.render_status(&f, window, cx))
            .children(row_menu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::list::sort::tests::torrent;

    #[test]
    fn trackers_group_by_site() {
        assert_eq!(site("bt4.t-example.org"), "t-example.org");
        assert_eq!(site("tracker.opentrackr.org:1337"), "opentrackr.org");
        assert_eq!(site("archlinux.org"), "archlinux.org");
        assert_eq!(site("10.0.0.2:80"), "10.0.0.2");
    }

    #[test]
    fn the_status_groups_split_a_network() {
        let mut done = torrent("d", Kind::Intake, StateName::Done);
        done.finished = true;
        assert!(Status::Completed.passes(&done));
        assert!(Status::Paused.passes(&done));
        assert!(!Status::Seeding.passes(&done));
        let mut air = torrent("a", Kind::Air, StateName::Seeding);
        air.progress_bytes = air.selected_bytes;
        assert!(Status::Completed.passes(&air) && Status::Seeding.passes(&air));
        let mut broken = torrent("b", Kind::Air, StateName::Error);
        broken.progress_bytes = broken.selected_bytes;
        assert!(!Status::Completed.passes(&broken) && Status::Errors.passes(&broken));
        let wait = torrent("w", Kind::Air, StateName::WaitingAdapter);
        assert!(Status::Queued.passes(&wait) && Status::All.passes(&wait));
    }
}
