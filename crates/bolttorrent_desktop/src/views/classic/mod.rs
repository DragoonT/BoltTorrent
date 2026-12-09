//! «Классика»: the second look of the main window, a standard torrent client made with care
//! (docs/internal/ui-research/bolttorrent4/torrent.html, variant A). Top to bottom: the title bar
//! with its menus (40 px), the toolbar (48), the sidebar of filters (214 wide) beside the table
//! of torrents with the details pane under it, the status bar (28).
//!
//! The pane is the details view docked under the table (`DetailsView::render_docked`); this view
//! draws its tab strip, keeps its height and lets it be dragged. Dialogs, toasts, the palette,
//! Settings and the other windows stay the shared overlays of the root view.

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
    App, AppContext as _, Context, DragMoveEvent, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyBinding, ParentElement as _, Pixels, Point, Render, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, actions, anchored,
    deferred, div, px,
};

use crate::{
    api::{Kind, SessionStats, Source, StateName, Torrent},
    i18n::{L, Lang},
    model::{AppModel, Gate, ToastTone},
    prefs::Look,
    theme,
    views::{
        details::DetailsView,
        list::{actions as row_actions, sort::paused_now},
        stats::StatsView,
    },
};

pub use table::{Sort, leeches, seeds};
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
pub const SIDE_W: f32 = 214.;
pub const STATUS_H: f32 = 28.;
/// The pane's tab strip; a folded pane keeps only it.
pub const STRIP_H: f32 = 38.;
const PANE_H: f32 = 270.;
const PANE_MIN: f32 = 140.;

/// Hints in the menus for the keys the table already has.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("delete", RemoveSelected, Some(ROOT)),
        KeyBinding::new("ctrl-a", SelectAll, Some(ROOT)),
        KeyBinding::new("alt-up", QueueUpSelected, Some(ROOT)),
        KeyBinding::new("alt-down", QueueDownSelected, Some(ROOT)),
        KeyBinding::new("ctrl-j", TogglePane, Some(ROOT)),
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

/// The pane's divider being dragged.
#[derive(Clone, Copy)]
struct PaneDrag;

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
    pane_h: f32,
    focus_taken: bool,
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
            pane_h: PANE_H,
            focus_taken: false,
            _polls: polls,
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

    // ---- the pane ----------------------------------------------------------------------------

    /// The highest the pane may be in a main column of `main_h`: the table keeps a header and
    /// three rows.
    fn pane_max(main_h: f32) -> f32 {
        (main_h - table::HEAD_H - 3. * table::ROW_H).max(PANE_MIN)
    }

    fn drag_pane(&mut self, ev: &DragMoveEvent<PaneDrag>, window: &Window, cx: &mut Context<Self>) {
        let vh = window.viewport_size().height.as_f32();
        let bottom = vh - STATUS_H;
        let main_h = vh - TITLE_H - TOOL_H - STATUS_H;
        let want = bottom - ev.event.position.y.as_f32();
        self.pane_h = want.clamp(PANE_MIN, Self::pane_max(main_h));
        if self.model.read(cx).pane_folded {
            self.model.update(cx, |m, cx| m.fold_pane(false, cx));
        }
        cx.notify();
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

        let vh = window.viewport_size().height.as_f32();
        let main_h = vh - TITLE_H - TOOL_H - STATUS_H;
        let folded = self.model.read(cx).pane_folded;
        let pane_h = if folded {
            STRIP_H
        } else {
            self.pane_h.min(Self::pane_max(main_h))
        };
        let pane_h = anim::ease(window, cx, "cl-pane-h", pane_h, anim::SLIDE);

        let main = if f.stats_open {
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(self.stats.clone())
                .into_any_element()
        } else {
            let table = self.render_table(&f, window, cx);
            let strip = self.render_strip(&f, window, cx);
            let handle = div()
                .id("cl-pane-grip")
                .absolute()
                .top(px(-3.))
                .left_0()
                .right_0()
                .h(px(6.))
                .cursor_row_resize()
                .on_drag(PaneDrag, |_, _, _, cx| cx.new(|_| gpui_kit::EmptyView));
            let pane = div()
                .relative()
                .flex_shrink_0()
                .h(px(pane_h))
                .flex()
                .flex_col()
                .border_t_1()
                .border_color(p.line_2)
                .bg(p.window_bg())
                .child(strip)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .child(self.details.clone()),
                )
                .child(handle);
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(table)
                .child(pane)
                .into_any_element()
        };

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
            .on_action(cx.listener(|this, _: &TogglePane, _, cx| {
                this.model.update(cx, |m, cx| {
                    let folded = !m.pane_folded;
                    m.fold_pane(folded, cx)
                });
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
            .on_drag_move(
                cx.listener(|this, ev: &DragMoveEvent<PaneDrag>, window, cx| {
                    this.drag_pane(ev, window, cx)
                }),
            )
            .child(self.render_title(window, cx))
            .child(self.render_toolbar(&f, window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.render_side(&f, window, cx))
                    .child(main),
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
