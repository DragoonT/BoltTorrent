//! The list column (components/List.tsx and Menu.tsx): the tab's torrents as rows or a table,
//! with the filter chips, search, sort and category selects, several picked at once with their
//! bar, the keyboard of a listbox and the row menu.
//!
//! The order of the rows stays put while speeds change (`sort::order_key`); Ctrl+F arrives as
//! `UiEvent::FocusSearch` from the model and focuses the search box.

mod menu;
mod row;
mod sort;
mod table;
mod ui;

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, App, AppContext as _, AsyncApp, ClickEvent, ClipboardItem, Context, Entity,
    FocusHandle, Focusable as _, FontWeight, InteractiveElement as _, IntoElement, KeyBinding,
    MouseButton, ParentElement as _, PathPromptOptions, Pixels, Point, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task, TextRun,
    WeakEntity, Window, actions, anchored, deferred, div, font, point, prelude::FluentBuilder as _,
    px,
};

use crate::{
    api::{Backend, Call, Kind, Torrent, WindowShare},
    format::{bytes, count},
    i18n::{L, Lang, lang},
    model::{AppModel, DetailsTab, Filter, Gate, SortKey, ToastTone, UiEvent, ViewMode},
    theme::{self, Palette, glyph},
};

use menu::{Cat, Entry, Pick, RowAct, cat_menu, row_menu, sort_menu};
use sort::{
    filter_label, filters, order_key, passes, paused_now, queue_numbers, sort_label, sorted, sorts,
};
use ui::{Variant, button, icon, icon_button, seg_button, select_box, tip};

const LIST: &str = "TorrentList";
const SEARCH: &str = "TorrentSearch";
const MENU: &str = "TorrentMenu";

actions!(
    bolttorrent_list,
    [
        /// ↑ / ↓
        SelectPrev,
        SelectNext,
        /// Shift+↑ / Shift+↓: pick the next one too
        ExtendPrev,
        ExtendNext,
        /// Alt+↑ / Alt+↓: move in the download queue (Intake)
        QueueUp,
        QueueDown,
        /// Home / End
        SelectFirst,
        SelectLast,
        /// Enter
        OpenRow,
        /// Space: pause or resume
        ToggleRow,
        /// Del
        RemoveRows,
        /// The menu key, Shift+F10
        RowMenu,
        /// Ctrl+A
        PickAll,
        /// Esc with several picked
        ClearPicked,
        /// Esc in the search box: empty it and go back to the list
        SearchEscape,
        /// ↑ / ↓ / Enter / Esc in the popup
        MenuPrev,
        MenuNext,
        MenuPick,
        MenuClose,
    ]
);

/// The list's own keys; they come before the window's (a deeper context), and Esc goes on to
/// the window's when the list has nothing to drop.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", SelectPrev, Some(LIST)),
        KeyBinding::new("down", SelectNext, Some(LIST)),
        KeyBinding::new("shift-up", ExtendPrev, Some(LIST)),
        KeyBinding::new("shift-down", ExtendNext, Some(LIST)),
        KeyBinding::new("alt-up", QueueUp, Some(LIST)),
        KeyBinding::new("alt-down", QueueDown, Some(LIST)),
        KeyBinding::new("home", SelectFirst, Some(LIST)),
        KeyBinding::new("end", SelectLast, Some(LIST)),
        KeyBinding::new("enter", OpenRow, Some(LIST)),
        KeyBinding::new("space", ToggleRow, Some(LIST)),
        KeyBinding::new("delete", RemoveRows, Some(LIST)),
        KeyBinding::new("menu", RowMenu, Some(LIST)),
        KeyBinding::new("shift-f10", RowMenu, Some(LIST)),
        KeyBinding::new("ctrl-a", PickAll, Some(LIST)),
        KeyBinding::new("escape", ClearPicked, Some(LIST)),
        KeyBinding::new("escape", SearchEscape, Some(SEARCH)),
        KeyBinding::new("up", MenuPrev, Some(MENU)),
        KeyBinding::new("down", MenuNext, Some(MENU)),
        KeyBinding::new("enter", MenuPick, Some(MENU)),
        KeyBinding::new("space", MenuPick, Some(MENU)),
        KeyBinding::new("escape", MenuClose, Some(MENU)),
    ]);
}

/// The open popup: a row's menu at a point, or one of the two selects under its box.
#[derive(Clone, Debug, PartialEq)]
enum PopupKind {
    Row { hash: String, at: Point<Pixels> },
    Sort,
    Category,
}

struct Popup {
    kind: PopupKind,
    /// The entry the keyboard is on.
    hi: Option<usize>,
}

/// What one frame of the list reads from the model.
struct Frame {
    mode: Kind,
    view: ViewMode,
    filter: Filter,
    sort: SortKey,
    search: String,
    selected: Option<String>,
    picked: Vec<String>,
    brush: bool,
    shares: Option<HashMap<String, WindowShare>>,
    side_open: bool,
    all: Vec<Torrent>,
    rows: Vec<Torrent>,
    cats: Vec<String>,
    queue: HashMap<String, u32>,
    now: u64,
}

pub struct ListView {
    model: Entity<AppModel>,
    /// The rows (a listbox): the list keys work while it has focus.
    focus: FocusHandle,
    menu_focus: FocusHandle,
    /// Made on the first draw, which has the window an input needs.
    search: Option<Entity<InputState>>,
    /// The language of the search box's placeholder.
    search_lang: Option<Lang>,
    subs: Vec<Subscription>,
    scroll: ScrollHandle,
    /// The steady order (hashes) and what it was worked out for.
    order: Vec<String>,
    order_for: Option<(Kind, SortKey, u64)>,
    /// The visible rows of the last frame, in order: the keys move through them.
    rows: Vec<String>,
    cat: Cat,
    popup: Option<Popup>,
    /// The keyboard moved last: the selected row shows the focus ring (`:focus-visible`).
    kbd: bool,
    /// The selection the list last scrolled to.
    scrolled_to: Option<String>,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl ListView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: cx.focus_handle(),
            menu_focus: cx.focus_handle(),
            search: None,
            search_lang: None,
            subs: Vec::new(),
            scroll: ScrollHandle::new(),
            order: Vec::new(),
            order_for: None,
            rows: Vec::new(),
            cat: Cat::All,
            popup: None,
            kbd: false,
            scrolled_to: None,
        }
    }

    /// The search box's state, and the wiring between it and `AppModel::search`.
    fn ensure_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(s) = &self.search {
            return s.clone();
        }
        let initial = self.model.read(cx).search.clone();
        let state = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(L("Find", "Найти"));
            if !initial.is_empty() {
                s.set_value(initial, window, cx);
            }
            s
        });
        // Typing filters the list.
        self.subs.push(
            cx.subscribe_in(&state, window, |this, state, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let v = state.read(cx).value().to_string();
                    this.model.update(cx, |m, cx| {
                        if m.search != v {
                            m.set_search(v, cx)
                        }
                    });
                }
            }),
        );
        // The model empties it (another tab, "Show all"): the box follows; the placeholder
        // follows the language.
        self.subs.push(
            cx.observe_in(&self.model, window, |this, model, window, cx| {
                let Some(state) = this.search.clone() else {
                    return;
                };
                let want = model.read(cx).search.clone();
                let relabel = this.search_lang != Some(lang());
                this.search_lang = Some(lang());
                state.update(cx, |s, cx| {
                    if s.value().as_ref() != want.as_str() {
                        s.set_value(want, window, cx);
                    }
                    if relabel {
                        s.set_placeholder(L("Find", "Найти"), window, cx);
                    }
                });
            }),
        );
        // Ctrl+F.
        self.subs.push(cx.subscribe_in(
            &self.model,
            window,
            |this, _, ev: &UiEvent, window, cx| match ev {
                UiEvent::FocusSearch => {
                    let shown = this
                        .model
                        .read(cx)
                        .torrents_of(this.model.read(cx).mode)
                        .len()
                        > 4;
                    if shown && let Some(s) = this.search.clone() {
                        s.update(cx, |s, cx| s.focus(window, cx));
                    } else {
                        window.focus(&this.focus, cx);
                    }
                }
            },
        ));
        self.search = Some(state.clone());
        self.search_lang = Some(lang());
        state
    }

    // ---- reading -------------------------------------------------------------------------

    fn frame(&mut self, cx: &mut Context<Self>) -> Frame {
        let m = self.model.read(cx);
        let mode = m.mode;
        let all: Vec<Torrent> = m.torrents_of(mode).into_iter().cloned().collect();
        let sort = *m.sort.get(mode);
        let filter = *m.filter.get(mode);
        let cats = categories(m);
        let mut f = Frame {
            mode,
            view: m.view,
            filter,
            sort,
            search: m.search.clone(),
            selected: m.selected.get(mode).clone(),
            picked: m.picked.clone(),
            brush: m.brush.is_some(),
            shares: m
                .shares
                .as_ref()
                .map(|v| v.iter().map(|s| (s.info_hash.clone(), s.clone())).collect()),
            side_open: m.side_open,
            all,
            rows: Vec::new(),
            cats,
            queue: HashMap::new(),
            now: unix_now(),
        };

        let refs: Vec<&Torrent> = f.all.iter().collect();
        let key = (mode, sort, order_key(&refs, sort, f.now));
        if self.order_for != Some(key) {
            self.order = sorted(&refs, mode, sort)
                .into_iter()
                .map(|t| t.info_hash.clone())
                .collect();
            self.order_for = Some(key);
        }
        f.queue = queue_numbers(&refs).into_iter().collect();
        let by_hash: HashMap<&str, &Torrent> =
            f.all.iter().map(|t| (t.info_hash.as_str(), t)).collect();
        let q = f.search.trim().to_lowercase();
        f.rows = self
            .order
            .iter()
            .filter_map(|h| by_hash.get(h.as_str()).copied())
            .filter(|t| {
                passes(mode, filter, t)
                    && self.cat.passes(t)
                    && (q.is_empty() || t.name.to_lowercase().contains(&q))
            })
            .cloned()
            .collect();
        self.rows = f.rows.iter().map(|t| t.info_hash.clone()).collect();
        f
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

    fn toggle_pause(&self, t: &Torrent, cx: &mut Context<Self>) {
        let paused = paused_now(t);
        let h = t.info_hash.clone();
        self.call(
            if paused {
                L("Couldn't resume", "Не удалось продолжить")
            } else {
                L("Couldn't pause", "Не удалось поставить на паузу")
            },
            move |b| b.set_paused(&h, !paused),
            cx,
        )
        .detach();
    }

    fn reveal(&self, t: &Torrent, cx: &mut Context<Self>) {
        let folder = t.folder.clone();
        self.call(
            L("Couldn't open the folder", "Не удалось открыть папку"),
            move |b| b.reveal(&folder),
            cx,
        )
        .detach();
    }

    fn move_in_queue(&self, hash: &str, pos: u32, cx: &mut Context<Self>) {
        let h = hash.to_owned();
        self.call(
            L(
                "Couldn't move it in the queue",
                "Не удалось сдвинуть в очереди",
            ),
            move |b| b.move_in_queue(&h, pos),
            cx,
        )
        .detach();
    }

    fn toast_ok(model: &Entity<AppModel>, text: String, cx: &mut AsyncApp) {
        model.update(cx, |m, cx| {
            m.toast(text, ToastTone::Ok, None, None, cx);
        });
    }

    fn run_row(&mut self, act: RowAct, hash: &str, cx: &mut Context<Self>) {
        let Some(t) = self.model.read(cx).torrent(hash).cloned() else {
            return;
        };
        let h = t.info_hash.clone();
        let model = self.model.clone();
        match act {
            RowAct::PauseResume => self.toggle_pause(&t, cx),
            RowAct::Details => model.update(cx, |m, cx| m.open_details(Some(h), None, cx)),
            RowAct::OpenFolder => self.reveal(&t, cx),
            RowAct::Check => self
                .call(
                    L("Couldn't start the check", "Не удалось начать проверку"),
                    move |b| b.recheck(&h),
                    cx,
                )
                .detach(),
            RowAct::SaveTorrent => {
                let dir = save_dir(&t.folder);
                let name = format!("{}.torrent", file_safe(&t.name));
                let rx = cx.prompt_for_new_path(&dir, Some(&name));
                cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let Ok(Ok(Some(path))) = rx.await else {
                        return;
                    };
                    let to = path.to_string_lossy().into_owned();
                    let task = model.update(cx, |m, cx| {
                        let call = m.backend().save_torrent(&h, to.clone());
                        m.act(
                            L(
                                "Couldn't save the .torrent",
                                "Не удалось сохранить .torrent",
                            ),
                            call,
                            cx,
                        )
                    });
                    if task.await.is_some() {
                        let text = match lang() {
                            Lang::En => format!("Saved: {to}"),
                            Lang::Ru => format!("Сохранено: {to}"),
                        };
                        Self::toast_ok(&model, text, cx);
                    }
                })
                .detach();
            }
            RowAct::AddPeers => model.update(cx, |m, cx| m.ask_add_peers(Some(h), cx)),
            RowAct::Options => model.update(cx, |m, cx| {
                m.open_details(Some(h), Some(DetailsTab::Options), cx)
            }),
            RowAct::Force => {
                let forced = t.forced;
                self.call(
                    L(
                        "Couldn't change forced start",
                        "Не удалось изменить запуск вне очереди",
                    ),
                    move |b| b.set_forced(&h, !forced),
                    cx,
                )
                .detach()
            }
            RowAct::CopyMagnet => {
                let task = self.call(
                    L(
                        "Couldn't make the magnet link",
                        "Не удалось получить magnet-ссылку",
                    ),
                    move |b| b.magnet_link(&h),
                    cx,
                );
                cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
                    if let Some(link) = task.await {
                        model.update(cx, |m, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(link));
                            m.toast(
                                L("Magnet link copied", "Magnet-ссылка скопирована"),
                                ToastTone::Ok,
                                None,
                                None,
                                cx,
                            );
                        });
                    }
                })
                .detach();
            }
            RowAct::MoveFiles => {
                let rx = cx.prompt_for_paths(PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: None,
                });
                cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let picked = match rx.await {
                        Ok(Ok(Some(paths))) => paths.into_iter().next(),
                        Ok(Err(e)) => {
                            model.update(cx, |m, cx| {
                                m.failed(
                                    L(
                                        "Couldn't open the folder picker",
                                        "Не удалось открыть выбор папки",
                                    ),
                                    &e,
                                    cx,
                                )
                            });
                            None
                        }
                        _ => None,
                    };
                    let Some(dir) = picked else { return };
                    let to = dir.to_string_lossy().into_owned();
                    let task = model.update(cx, |m, cx| {
                        let call = m.backend().move_storage(&h, to.clone());
                        m.act(
                            L("Couldn't move the files", "Не удалось перенести файлы"),
                            call,
                            cx,
                        )
                    });
                    if task.await.is_some() {
                        let text = match lang() {
                            Lang::En => format!("Moved to {to}"),
                            Lang::Ru => format!("Перенесено в {to}"),
                        };
                        Self::toast_ok(&model, text, cx);
                    }
                })
                .detach();
            }
            RowAct::QueueUp => {
                let pos = t.queue_pos.unwrap_or(0);
                if pos > 0 {
                    self.move_in_queue(&h, pos - 1, cx)
                }
            }
            RowAct::QueueDown => self.move_in_queue(&h, t.queue_pos.unwrap_or(0) + 1, cx),
            RowAct::QueueTop => self.move_in_queue(&h, 0, cx),
            RowAct::Remove => model.update(cx, |m, cx| m.ask_remove(Some(vec![h]), cx)),
        }
    }

    /// Runs one engine call per picked torrent; the failures come back as one toast.
    fn bulk(
        &self,
        what: &'static str,
        make: impl Fn(&Arc<dyn Backend>, &str) -> Call<()>,
        cx: &mut Context<Self>,
    ) {
        let m = self.model.read(cx);
        let b = m.backend();
        let calls: Vec<Call<()>> = m
            .torrents_of(m.mode)
            .into_iter()
            .filter(|t| m.picked.contains(&t.info_hash))
            .map(|t| make(&b, &t.info_hash))
            .collect();
        let model = self.model.clone();
        cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut failed = 0u64;
            for call in calls {
                if call.await.is_err() {
                    failed += 1;
                }
            }
            if failed > 0 {
                let n = count(
                    failed,
                    ["torrent", "torrents"],
                    ["раздачи", "раздач", "раздач"],
                );
                let text = match lang() {
                    Lang::En => format!("{what}: failed for {n}. Open their details to see why."),
                    Lang::Ru => format!(
                        "{what}: не получилось для {n}. Откройте их подробности, там причина."
                    ),
                };
                model.update(cx, |m, cx| {
                    m.toast(text, ToastTone::Error, None, None, cx);
                });
            }
        })
        .detach();
    }

    // ---- selection -----------------------------------------------------------------------

    fn selected(&self, cx: &App) -> Option<String> {
        let m = self.model.read(cx);
        m.selected.get(m.mode).clone()
    }

    fn select(&self, hash: Option<String>, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.select(hash, cx));
    }

    fn set_picked(&self, hashes: Vec<String>, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.set_picked(hashes, cx));
    }

    /// A click on a row (`onClick` of List.tsx): Ctrl adds or drops it, Shift picks the stretch
    /// from the selected one; a double click opens the details.
    fn click_row(
        &mut self,
        hash: &str,
        ev: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.kbd = false;
        window.focus(&self.focus, cx);
        let mods = ev.modifiers();
        let selected = self.selected(cx);
        let picked = self.model.read(cx).picked.clone();
        if mods.control {
            let base: Vec<String> = if !picked.is_empty() {
                picked
            } else {
                match &selected {
                    Some(s) if s != hash => vec![s.clone()],
                    _ => Vec::new(),
                }
            };
            let next = if base.iter().any(|h| h == hash) {
                base.into_iter().filter(|h| h != hash).collect()
            } else {
                let mut b = base;
                b.push(hash.to_owned());
                b
            };
            self.set_picked(next, cx);
            self.select(Some(hash.to_owned()), cx);
        } else if mods.shift && selected.is_some() {
            let a = self.rows.iter().position(|h| Some(h) == selected.as_ref());
            let b = self.rows.iter().position(|h| h == hash);
            if let (Some(a), Some(b)) = (a, b) {
                let range = self.rows[a.min(b)..=a.max(b)].to_vec();
                self.set_picked(range, cx);
            }
        } else {
            self.set_picked(Vec::new(), cx);
            self.select(Some(hash.to_owned()), cx);
        }
        if ev.click_count() == 2 {
            let h = hash.to_owned();
            self.model
                .update(cx, |m, cx| m.open_details(Some(h), None, cx));
        }
    }

    fn cur_index(&self, cx: &App) -> Option<usize> {
        let sel = self.selected(cx)?;
        self.rows.iter().position(|h| *h == sel)
    }

    /// ↑/↓ with or without Shift (`onKey` of List.tsx).
    fn step(&mut self, down: bool, extend: bool, cx: &mut Context<Self>) {
        self.kbd = true;
        if self.rows.is_empty() {
            return;
        }
        let i = self.cur_index(cx).map(|i| i as isize).unwrap_or(-1);
        let n = (i + if down { 1 } else { -1 }).clamp(0, self.rows.len() as isize - 1) as usize;
        let next = self.rows[n].clone();
        if extend {
            let picked = self.model.read(cx).picked.clone();
            let mut base = if !picked.is_empty() {
                picked
            } else if i >= 0 {
                vec![self.rows[i as usize].clone()]
            } else {
                Vec::new()
            };
            if !base.contains(&next) {
                base.push(next.clone());
            }
            self.set_picked(base, cx);
        }
        self.select(Some(next), cx);
    }

    /// Alt+↑/↓: on Intake, a torrent in the queue moves; anywhere else the keys just move the
    /// selection, as in List.tsx.
    fn queue_step(&mut self, up: bool, cx: &mut Context<Self>) {
        let cur = self
            .cur_index(cx)
            .and_then(|i| self.model.read(cx).torrent(&self.rows[i]).cloned());
        if let Some(t) = cur
            && t.kind == Kind::Intake
            && self.model.read(cx).mode == Kind::Intake
            && let Some(q) = t.queue_pos
        {
            self.kbd = true;
            if up {
                if q > 0 {
                    self.move_in_queue(&t.info_hash, q - 1, cx);
                }
            } else {
                self.move_in_queue(&t.info_hash, q + 1, cx);
            }
            return;
        }
        self.step(!up, false, cx);
    }

    // ---- the popup -------------------------------------------------------------------------

    fn popup_entries(&self, cx: &App) -> Vec<Entry> {
        let Some(p) = &self.popup else {
            return Vec::new();
        };
        let m = self.model.read(cx);
        match &p.kind {
            PopupKind::Row { hash, .. } => m
                .torrent(hash)
                .map(|t| row_menu(t, m.mode))
                .unwrap_or_default(),
            PopupKind::Sort => sort_menu(m.mode, *m.sort.get(m.mode)),
            PopupKind::Category => {
                let f = categories(m);
                cat_menu(&f, &self.cat)
            }
        }
    }

    fn open_popup(&mut self, kind: PopupKind, window: &mut Window, cx: &mut Context<Self>) {
        self.popup = Some(Popup { kind, hi: None });
        let entries = self.popup_entries(cx);
        let hi = entries
            .iter()
            .position(|e| matches!(e, Entry::Item(i) if i.on && !i.disabled))
            .or_else(|| entries.iter().position(|e| e.item().is_some()));
        if let Some(p) = &mut self.popup {
            p.hi = hi;
        }
        window.focus(&self.menu_focus, cx);
        cx.notify();
    }

    fn close_popup(&mut self, refocus: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.popup.take().is_some() {
            if refocus {
                window.focus(&self.focus, cx);
            }
            cx.notify();
        }
    }

    fn popup_move(&mut self, down: bool, cx: &mut Context<Self>) {
        let entries = self.popup_entries(cx);
        let usable: Vec<usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.item().is_some())
            .map(|(i, _)| i)
            .collect();
        if usable.is_empty() {
            return;
        }
        if let Some(p) = &mut self.popup {
            let at = p.hi.and_then(|h| usable.iter().position(|&i| i == h));
            let n = usable.len();
            let next = match at {
                Some(k) if down => (k + 1) % n,
                Some(k) => (k + n - 1) % n,
                None if down => 0,
                None => n - 1,
            };
            p.hi = Some(usable[next]);
            cx.notify();
        }
    }

    fn popup_pick(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let entries = self.popup_entries(cx);
        let Some(item) = entries.get(i).and_then(|e| e.item()).cloned() else {
            return;
        };
        let kind = self.popup.as_ref().map(|p| p.kind.clone());
        self.close_popup(true, window, cx);
        match (item.pick, kind) {
            (Pick::Sort(k), _) => self.model.update(cx, |m, cx| m.set_sort(k, cx)),
            (Pick::Cat(c), _) => {
                self.cat = c;
                cx.notify();
            }
            (Pick::Row(act), Some(PopupKind::Row { hash, .. })) => self.run_row(act, &hash, cx),
            _ => {}
        }
    }

    fn open_row_menu(
        &mut self,
        hash: String,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_popup(PopupKind::Row { hash, at }, window, cx);
    }

    fn render_popup(&self, entries: Vec<Entry>, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let hi = self.popup.as_ref().and_then(|x| x.hi);
        let mut card = div()
            .id("list-popup")
            .track_focus(&self.menu_focus)
            .key_context(MENU)
            .on_action(cx.listener(|this, _: &MenuPrev, _, cx| this.popup_move(false, cx)))
            .on_action(cx.listener(|this, _: &MenuNext, _, cx| this.popup_move(true, cx)))
            .on_action(cx.listener(|this, _: &MenuPick, window, cx| {
                if let Some(i) = this.popup.as_ref().and_then(|p| p.hi) {
                    this.popup_pick(i, window, cx);
                }
            }))
            .on_action(
                cx.listener(|this, _: &MenuClose, window, cx| this.close_popup(true, window, cx)),
            )
            .on_mouse_down_out(cx.listener(|this, _, window, cx| {
                let refocus = this.menu_focus.is_focused(window);
                this.close_popup(refocus, window, cx);
            }))
            .occlude()
            .min_w(px(230.))
            .flex()
            .flex_col()
            .p(px(4.))
            .bg(p.menu)
            .border_1()
            .border_color(p.line_2)
            .rounded(px(8.))
            .shadow(p.shadow_sm())
            .text_size(px(13.))
            .font_weight(FontWeight::NORMAL);
        for (i, e) in entries.into_iter().enumerate() {
            match e {
                Entry::Sep => {
                    card = card.child(div().h(px(1.)).mx(px(6.)).my(px(4.)).bg(p.line));
                }
                Entry::Item(it) => {
                    let fg = if it.danger { p.red } else { p.text };
                    let ic = if it.danger { p.red } else { p.text_2 };
                    let hover = p.raise_2;
                    let disabled = it.disabled;
                    card = card.child(
                        div()
                            .id(SharedString::from(format!("list-popup-{i}")))
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(5.))
                            .text_color(fg)
                            .when(disabled, |s| s.opacity(0.4))
                            .when(!disabled && hi == Some(i), |s| s.bg(hover))
                            .when(!disabled, |s| s.hover(move |s| s.bg(hover)))
                            .child(
                                div()
                                    .w(px(16.))
                                    .flex_shrink_0()
                                    .text_color(ic)
                                    .when_some(it.glyph, |s, g| s.child(icon(g, 13.)))
                                    .when(it.on && it.glyph.is_none(), |s| {
                                        s.child(icon(glyph::CHECK, 11.).text_color(p.k))
                                    }),
                            )
                            .child(div().flex_1().whitespace_nowrap().child(it.label))
                            .when_some(it.hint, |s, h| {
                                s.child(div().text_size(px(11.)).text_color(p.text_3).child(h))
                            })
                            .when(!disabled, |s| {
                                s.on_click(cx.listener(move |this, _, window, cx| {
                                    this.popup_pick(i, window, cx)
                                }))
                            }),
                    );
                }
            }
        }
        card.into_any_element()
    }

    // ---- drawing ------------------------------------------------------------------------------

    fn render_header(
        &mut self,
        f: &Frame,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let n_all = f.all.len();
        let mut head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .min_h(px(34.))
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(theme::font_display())
                    .text_size(px(18.))
                    .line_height(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(match f.mode {
                        Kind::Air => L("Seeding", "Раздачи"),
                        Kind::Intake => L("Downloads", "Загрузки"),
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .ml(px(-6.))
                    .text_size(px(13.))
                    .text_color(p.text_3)
                    .child(if n_all > 0 {
                        n_all.to_string()
                    } else {
                        String::new()
                    }),
            );
        if n_all > 0 {
            let mut chips = div().flex().flex_wrap().gap(px(4.)).ml(px(4.)).min_w_0();
            for &fk in filters(f.mode) {
                let n = f.all.iter().filter(|t| passes(f.mode, fk, t)).count();
                if !(fk == Filter::All || n > 0 || fk == f.filter) {
                    continue;
                }
                chips = chips.child(
                    ui::chip(
                        SharedString::from(format!("chip-{fk:?}")),
                        filter_label(f.mode, fk),
                        n,
                        fk == f.filter,
                        fk == Filter::Attention,
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.set_filter(fk, cx))
                    })),
                );
            }
            head = head.child(chips);
        }
        head = head.child(div().flex_1());
        if n_all > 4 {
            let state = self.ensure_search(window, cx);
            let focused = state.focus_handle(cx).is_focused(window);
            head = head.child(
                div()
                    .id("list-search")
                    .key_context(SEARCH)
                    .on_action(cx.listener(|this, _: &SearchEscape, window, cx| {
                        this.model
                            .update(cx, |m, cx| m.set_search(String::new(), cx));
                        window.focus(&this.focus, cx);
                    }))
                    .flex_shrink_0()
                    .w(px(170.))
                    .h(px(30.))
                    .rounded(px(6.))
                    .bg(p.raise_2)
                    .border_1()
                    .border_color(if focused {
                        p.k
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .pl(px(10.))
                    .pr(px(4.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(p.text_3)
                    .child(icon(glyph::SEARCH, 12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .text_color(p.text)
                            .child(
                                Input::new(&state)
                                    .appearance(false)
                                    .bordered(false)
                                    .h(px(26.))
                                    .px_0()
                                    .text_size(px(13.)),
                            ),
                    )
                    .tooltip(tip(L(
                        "Find by name (Ctrl+F)",
                        "Найти по названию (Ctrl+F)",
                    ))),
            );
        }
        if f.mode == Kind::Air {
            head = head.child(
                button(
                    "list-create",
                    Variant::Ghost,
                    false,
                    Some(glyph::CREATE),
                    L("Create .torrent", "Создать .torrent"),
                    p,
                )
                .tooltip(tip(L(
                    "Create a .torrent from your own folder",
                    "Создать .torrent из своей папки",
                )))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.open_create(true, cx))
                })),
            );
        }
        let mode = f.mode;
        head.child(
            button(
                "list-add",
                if mode == Kind::Air {
                    Variant::Tint
                } else {
                    Variant::Primary
                },
                false,
                Some(glyph::ADD),
                if mode == Kind::Air {
                    L("Seed files", "Раздать файлы")
                } else {
                    L("Add", "Добавить")
                },
                p,
            )
            .tooltip(tip("Ctrl+O"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_gate(
                        Some(Gate {
                            kind: mode,
                            source: None,
                        }),
                        cx,
                    )
                })
            })),
        )
        .into_any_element()
    }

    fn render_controls(
        &mut self,
        f: &Frame,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let bar = div().flex().items_center().gap(px(10.)).min_h(px(32.));
        if !f.picked.is_empty() {
            return bar.child(self.render_bulk(f, p, cx)).into_any_element();
        }
        let sort_open = matches!(self.popup.as_ref().map(|x| &x.kind), Some(PopupKind::Sort));
        let cat_open = matches!(
            self.popup.as_ref().map(|x| &x.kind),
            Some(PopupKind::Category)
        );
        let sort_labels: Vec<&str> = sorts(f.mode).into_iter().map(sort_label).collect();
        let sort_w = fit_width(window, &sort_labels);
        let mut bar = bar.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .flex_shrink_0()
                .text_color(p.text_3)
                .child(icon(glyph::SORT, 12.))
                .child(self.select_with_popup(
                    "list-sort",
                    sort_label(f.sort),
                    sort_w,
                    sort_open,
                    PopupKind::Sort,
                    p,
                    cx,
                )),
        );
        if !f.cats.is_empty() {
            let mut labels: Vec<String> = vec![Cat::All.label(), Cat::None.label()];
            labels.extend(f.cats.iter().cloned());
            let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
            let w = fit_width(window, &refs);
            bar = bar.child(self.select_with_popup(
                "list-cat",
                &self.cat.label(),
                w,
                cat_open,
                PopupKind::Category,
                p,
                cx,
            ));
        }
        bar = bar
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.))
                    .text_color(p.text_3)
                    .child(L(
                        "Ctrl or Shift + click to select several",
                        "Ctrl или Shift + щелчок — выбрать несколько",
                    )),
            )
            .child(div().flex_1());
        if f.mode == Kind::Intake {
            bar = bar
                .child(
                    button(
                        "list-tsearch",
                        Variant::Quiet,
                        true,
                        Some(glyph::SEARCH),
                        L("Search", "Поиск"),
                        p,
                    )
                    .tooltip(tip(L(
                        "Search your Torznab indexers",
                        "Поиск по вашим индексаторам Torznab",
                    )))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.open_search(true, cx))
                    })),
                )
                .child(
                    button(
                        "list-rss",
                        Variant::Quiet,
                        true,
                        Some(glyph::PAGE),
                        "RSS",
                        p,
                    )
                    .tooltip(tip(L(
                        "RSS feeds and auto-download rules",
                        "RSS-ленты и правила автозагрузки",
                    )))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.open_rss(true, cx))
                    })),
                );
        }
        if f.view == ViewMode::Table {
            bar = bar.child(
                button(
                    "list-side",
                    Variant::Quiet,
                    true,
                    Some(glyph::STATS),
                    if f.side_open {
                        L("Hide summary", "Скрыть сводку")
                    } else {
                        L("Summary and queue", "Сводка и очередь")
                    },
                    p,
                )
                .on_click(
                    cx.listener(|this, _, _, cx| this.model.update(cx, |m, cx| m.toggle_side(cx))),
                ),
            );
        }
        let seg = |id: &'static str, g, label, title, v: ViewMode, cx: &mut Context<Self>| {
            seg_button(id, g, label, f.view == v, p)
                .tooltip(tip(title))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.set_view(v, cx))
                }))
        };
        bar.child(
            div()
                .flex_shrink_0()
                .flex()
                .gap(px(2.))
                .p(px(3.))
                .rounded(px(8.))
                .bg(p.raise_2)
                .child(seg(
                    "list-rows",
                    glyph::LIST,
                    L("Rows", "Строки"),
                    L("Rows with details", "Строки с подробностями"),
                    ViewMode::Rows,
                    cx,
                ))
                .child(seg(
                    "list-table",
                    glyph::TABLE,
                    L("Table", "Таблица"),
                    L("Dense table with columns", "Плотная таблица со столбцами"),
                    ViewMode::Table,
                    cx,
                )),
        )
        .into_any_element()
    }

    /// A select box and, while it is open, its choices under it.
    #[allow(clippy::too_many_arguments)]
    fn select_with_popup(
        &self,
        id: &'static str,
        label: &str,
        width: f32,
        open: bool,
        kind: PopupKind,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let entries = if open {
            self.popup_entries(cx)
        } else {
            Vec::new()
        };
        div()
            .relative()
            .flex_shrink_0()
            .child(select_box(id, label, width, open, p).on_click(cx.listener(
                move |this, _, window, cx| {
                    if this.popup.as_ref().map(|x| &x.kind) == Some(&kind) {
                        this.close_popup(true, window, cx);
                    } else {
                        this.open_popup(kind.clone(), window, cx);
                    }
                },
            )))
            .when(open, |this| {
                this.child(
                    div().absolute().top(px(30.)).left_0().child(
                        deferred(
                            anchored()
                                .snap_to_window_with_margin(px(4.))
                                .child(self.render_popup(entries, p, cx)),
                        )
                        .with_priority(2),
                    ),
                )
            })
            .into_any_element()
    }

    fn render_bulk(&mut self, f: &Frame, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let list: Vec<&Torrent> = f
            .all
            .iter()
            .filter(|t| f.picked.contains(&t.info_hash))
            .collect();
        let size: u64 = list.iter().map(|t| t.selected_bytes).sum();
        let n = list.len();
        div()
            .flex_1()
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(12.))
            .pr(px(4.))
            .py(px(2.))
            .rounded(px(8.))
            .bg(ui::mix_over(p.k, p.raise, 0.12))
            .border_1()
            .border_color(p.k.opacity(0.35))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(match lang() {
                        Lang::En => format!("{n} selected"),
                        Lang::Ru => format!("Выбрано {n}"),
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .text_color(p.text_3)
                    .child(bytes(size)),
            )
            .child(div().flex_1())
            .child(
                button(
                    "bulk-pause",
                    Variant::Ghost,
                    true,
                    Some(glyph::PAUSE),
                    L("Pause", "Пауза"),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.bulk(L("Pause", "Пауза"), |b, h| b.set_paused(h, true), cx)
                })),
            )
            .child(
                button(
                    "bulk-resume",
                    Variant::Ghost,
                    true,
                    Some(glyph::PLAY),
                    L("Resume", "Продолжить"),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.bulk(L("Resume", "Продолжить"), |b, h| b.set_paused(h, false), cx)
                })),
            )
            .child(
                button(
                    "bulk-check",
                    Variant::Ghost,
                    true,
                    Some(glyph::REFRESH),
                    L("Check", "Проверить"),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.bulk(L("Check", "Проверка"), |b, h| b.recheck(h), cx)
                })),
            )
            .child(
                button(
                    "bulk-remove",
                    Variant::Quiet,
                    true,
                    Some(glyph::DELETE),
                    L("Remove…", "Убрать…"),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| {
                        let hashes: Vec<String> = m
                            .torrents_of(m.mode)
                            .into_iter()
                            .filter(|t| m.picked.contains(&t.info_hash))
                            .map(|t| t.info_hash.clone())
                            .collect();
                        m.ask_remove(Some(hashes), cx)
                    })
                })),
            )
            .child(
                icon_button("bulk-clear", glyph::CANCEL, p)
                    .tooltip(tip(L("Clear selection (Esc)", "Снять выделение (Esc)")))
                    .on_click(cx.listener(|this, _, _, cx| this.set_picked(Vec::new(), cx))),
            )
            .into_any_element()
    }

    /// The tab has nothing yet (`Empty` of List.tsx).
    fn render_empty(&self, mode: Kind, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let gate = move |this: &mut Self, cx: &mut Context<Self>| {
            this.model.update(cx, |m, cx| {
                m.open_gate(
                    Some(Gate {
                        kind: mode,
                        source: None,
                    }),
                    cx,
                )
            })
        };
        let (title, text) = match mode {
            Kind::Air => (
                L("Your seeds will show up here", "Здесь будут ваши раздачи"),
                L(
                    "Drop a .torrent on the window and pick the folder with its files. BoltTorrent checks them and starts seeding, only through the adapter, and never writes to them. No .torrent yet? Create one from a folder.",
                    "Перетащите .torrent в окно и укажите папку с файлами. BoltTorrent проверит их и начнёт отдавать — только через адаптер, на диск ничего не пишется. Нет .torrent — создайте его из папки.",
                ),
            ),
            Kind::Intake => (
                L("No downloads yet", "Загрузок пока нет"),
                L(
                    "Drop a .torrent on the window or paste a magnet or http link (Ctrl+V). Downloads use your regular internet connection, not the VPN.",
                    "Перетащите .torrent в окно или вставьте magnet- или http-ссылку (Ctrl+V). Загрузки идут через обычный интернет, а не через VPN.",
                ),
            ),
        };
        let buttons = match mode {
            Kind::Air => div()
                .flex()
                .gap(px(10.))
                .child(
                    button(
                        "empty-seed",
                        Variant::Tint,
                        false,
                        Some(glyph::ADD),
                        L("Seed your files", "Раздать свои файлы"),
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| gate(this, cx))),
                )
                .child(
                    button(
                        "empty-create",
                        Variant::Ghost,
                        false,
                        Some(glyph::CREATE),
                        L("Create .torrent", "Создать .torrent"),
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.open_create(true, cx))
                    })),
                ),
            Kind::Intake => div().flex().child(
                button(
                    "empty-add",
                    Variant::Primary,
                    false,
                    Some(glyph::ADD),
                    L("Add download", "Добавить загрузку"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| gate(this, cx))),
            ),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .p(px(24.))
            .border_1()
            .border_dashed()
            .border_color(p.line_2)
            .rounded(px(12.))
            .child(
                div()
                    .size(px(52.))
                    .rounded(px(14.))
                    .bg(p.k.opacity(0.14))
                    .text_color(p.k)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(
                        if mode == Kind::Air {
                            glyph::UPLOAD
                        } else {
                            glyph::DOWNLOAD
                        },
                        22.,
                    )),
            )
            .child(
                div()
                    .font_family(theme::font_display())
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(title),
            )
            .child(
                div()
                    .max_w(px(440.))
                    .mb(px(6.))
                    .text_center()
                    .text_size(px(13.))
                    .line_height(px(18.5))
                    .text_color(p.text_2)
                    .child(text),
            )
            .child(buttons)
            .into_any_element()
    }

    /// No row passes the filters (`.none` of List.tsx).
    fn render_none(&self, search: &str, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let q = !search.trim().is_empty();
        let text = if q {
            match lang() {
                Lang::En => format!("Nothing found for “{search}”."),
                Lang::Ru => format!("Ничего не нашлось по «{search}»."),
            }
        } else {
            L("Nothing found.", "Ничего не нашлось.").to_owned()
        };
        let k = p.k;
        div()
            .p(px(24.))
            .flex()
            .justify_center()
            .gap(px(4.))
            .text_color(p.text_3)
            .child(text)
            .child(
                div()
                    .id("list-show-all")
                    .text_color(k)
                    .underline()
                    .text_decoration_color(k)
                    .cursor_pointer()
                    .child(L("Show all", "Показать все"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        // List.tsx clears the search and the filter; the category goes too, or
                        // "Show all" could still show nothing.
                        this.cat = Cat::All;
                        this.model.update(cx, |m, cx| {
                            m.set_search(String::new(), cx);
                            m.set_filter(Filter::All, cx);
                        });
                    })),
            )
            .into_any_element()
    }
}

/// The categories of the open tab: those of Settings, then those only torrents have.
fn categories(m: &AppModel) -> Vec<String> {
    let mut cats: Vec<String> = m
        .snap
        .as_deref()
        .map(|s| {
            s.settings
                .categories
                .iter()
                .map(|c| c.name.clone())
                .collect()
        })
        .unwrap_or_default();
    for t in m.torrents_of(m.mode) {
        if let Some(c) = &t.category
            && !cats.contains(c)
        {
            cats.push(c.clone());
        }
    }
    cats
}

/// The width of a select that fits its longest choice, as a native one does.
fn fit_width(window: &mut Window, labels: &[&str]) -> f32 {
    let mut f = font(theme::font_text());
    f.weight = FontWeight::MEDIUM;
    let widest = labels
        .iter()
        .map(|s| {
            let run = TextRun {
                len: s.len(),
                font: f.clone(),
                color: gpui_kit::black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window.text_system().shape_line(
                SharedString::from(s.to_string()),
                px(12.),
                &[run],
                None,
            );
            f32::from(line.width)
        })
        .fold(0.0f32, f32::max);
    // padding 8 + 6, the gap and the chevron, the border
    (widest + 8. + 6. + 6. + 9. + 2.).ceil()
}

/// Where "Save .torrent…" starts: Downloads, else the torrent's folder.
fn save_dir(folder: &str) -> PathBuf {
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let d = PathBuf::from(home).join("Downloads");
        if d.is_dir() {
            return d;
        }
    }
    let f = PathBuf::from(folder);
    if f.is_dir() { f } else { PathBuf::from(".") }
}

/// A torrent name as a Windows file name.
fn file_safe(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let s = s.trim().trim_end_matches('.').to_owned();
    if s.is_empty() {
        "torrent".to_owned()
    } else {
        s
    }
}

impl Render for ListView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let f = self.frame(cx);

        // A row menu whose torrent went away closes.
        if let Some(Popup {
            kind: PopupKind::Row { hash, .. },
            ..
        }) = &self.popup
            && !f.all.iter().any(|t| &t.info_hash == hash)
        {
            self.popup = None;
        }

        // Keep the selected row in sight when the selection changes.
        if f.selected != self.scrolled_to {
            if let Some(sel) = &f.selected
                && let Some(i) = f.rows.iter().position(|t| &t.info_hash == sel)
            {
                self.scroll.scroll_to_item(i);
            }
            self.scrolled_to = f.selected.clone();
        }

        let header = self.render_header(&f, &p, window, cx);
        let show_controls = !f.all.is_empty() || f.view == ViewMode::Table;
        let controls = show_controls.then(|| self.render_controls(&f, &p, window, cx));

        let body: AnyElement = if f.all.is_empty() {
            self.render_empty(f.mode, &p, cx)
        } else {
            let ring = self.kbd && self.focus.is_focused(window);
            let picked: HashSet<&str> = f.picked.iter().map(String::as_str).collect();
            let none = f
                .rows
                .is_empty()
                .then(|| self.render_none(&f.search, &p, cx));
            let content = match f.view {
                ViewMode::Rows => self.render_rows(&f, &picked, ring, none, &p, cx),
                ViewMode::Table => self.render_table(&f, &picked, ring, none, &p, cx),
            };
            div()
                .id("list-rows")
                .key_context(LIST)
                .track_focus(&self.focus)
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.kbd = false;
                        window.focus(&this.focus, cx);
                    }),
                )
                .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.step(false, false, cx)))
                .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.step(true, false, cx)))
                .on_action(cx.listener(|this, _: &ExtendPrev, _, cx| this.step(false, true, cx)))
                .on_action(cx.listener(|this, _: &ExtendNext, _, cx| this.step(true, true, cx)))
                .on_action(cx.listener(|this, _: &QueueUp, _, cx| this.queue_step(true, cx)))
                .on_action(cx.listener(|this, _: &QueueDown, _, cx| this.queue_step(false, cx)))
                .on_action(cx.listener(|this, _: &SelectFirst, _, cx| {
                    this.kbd = true;
                    if let Some(h) = this.rows.first().cloned() {
                        this.select(Some(h), cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &SelectLast, _, cx| {
                    this.kbd = true;
                    if let Some(h) = this.rows.last().cloned() {
                        this.select(Some(h), cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &OpenRow, _, cx| {
                    if let Some(i) = this.cur_index(cx) {
                        let h = this.rows[i].clone();
                        this.model
                            .update(cx, |m, cx| m.open_details(Some(h), None, cx));
                    }
                }))
                .on_action(cx.listener(|this, _: &ToggleRow, _, cx| {
                    let t = this
                        .cur_index(cx)
                        .and_then(|i| this.model.read(cx).torrent(&this.rows[i]).cloned());
                    if let Some(t) = t {
                        this.toggle_pause(&t, cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &RemoveRows, _, cx| {
                    let picked = this.model.read(cx).picked.clone();
                    let hashes = if !picked.is_empty() {
                        picked
                    } else if let Some(i) = this.cur_index(cx) {
                        vec![this.rows[i].clone()]
                    } else {
                        return;
                    };
                    this.model
                        .update(cx, |m, cx| m.ask_remove(Some(hashes), cx));
                }))
                .on_action(cx.listener(|this, _: &RowMenu, window, cx| {
                    let Some(i) = this.cur_index(cx) else { return };
                    let h = this.rows[i].clone();
                    let at = this
                        .scroll
                        .bounds_for_item(i)
                        .map(|b| point(b.left() + px(40.), b.bottom()))
                        .unwrap_or_else(|| window.mouse_position());
                    this.open_row_menu(h, at, window, cx);
                }))
                .on_action(cx.listener(|this, _: &PickAll, _, cx| {
                    let all = this.rows.clone();
                    this.set_picked(all, cx);
                }))
                .on_action(cx.listener(|this, _: &ClearPicked, _, cx| {
                    if this.model.read(cx).picked.is_empty() {
                        cx.propagate();
                    } else {
                        this.set_picked(Vec::new(), cx);
                    }
                }))
                .child(content)
                .into_any_element()
        };

        let popup = match self.popup.as_ref().map(|x| x.kind.clone()) {
            Some(PopupKind::Row { at, .. }) => {
                let entries = self.popup_entries(cx);
                Some(
                    deferred(
                        anchored()
                            .position(at)
                            .snap_to_window_with_margin(px(4.))
                            .child(self.render_popup(entries, &p, cx)),
                    )
                    .with_priority(2),
                )
            }
            _ => None,
        };

        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(header)
            .children(controls)
            .child(body)
            .children(popup)
    }
}
