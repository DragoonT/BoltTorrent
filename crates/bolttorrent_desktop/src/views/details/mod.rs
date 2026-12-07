//! The details drawer (components/Details.tsx with Pieces, FileTree and TorrentOptions): one
//! torrent's overview, files, peers, trackers and options, 460 px wide on the right, over the
//! main area under the title bar. It takes the colour of its torrent's tab.
//!
//! The drawer loads what its open tab shows (the piece map, files, peers, tracker addresses)
//! and refreshes it on the React window's timers while the tab stays open. It takes the focus
//! when it opens and gives it back when it closes; Esc closes it (an open select first).

mod files;
mod options;
mod overview;
mod peers;
mod pieces;
mod trackers;
mod ui;

use std::{
    collections::{BTreeSet, HashMap},
    rc::Rc,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, Context, Entity, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Render,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task,
    WeakEntity, Window, anchored, deferred, div, point, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{
        Backend, Call, FileRow, Haves, Kind, PeerDetail, StateName, Torrent, TorrentInfo,
        TrackerRow,
    },
    i18n::{L, Lang, lang},
    model::{AppModel, DetailsTab, ToastTone},
    present::{content_glyph, state_word, tone},
    theme::{self, Palette, glyph, size},
};

use peers::PeerSort;
use ui::{Variant, button, icon_button};

/// What picking the n-th choice of a select does.
type OnPick = Rc<dyn Fn(&mut DetailsView, usize, &mut Context<DetailsView>)>;

/// A select whose choices are open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Popup {
    Category,
    Priority(u32),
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
    trackers: Entity<TextareaState>,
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
    open_gen: u64,
    tab: DetailsTab,
    scroll: ScrollHandle,
    /// The loads of the open tab; dropping the task stops them.
    poll: Option<Task<()>>,
    info_task: Option<Task<()>>,

    haves: Option<Haves>,
    haves_failed: bool,
    info: Option<TorrentInfo>,
    hash_copied: bool,
    magnet_copied: bool,

    files: Option<Vec<FileRow>>,
    sel: Option<BTreeSet<u32>>,
    /// The ticks were changed and not applied yet.
    dirty: bool,
    /// Folders opened or closed by hand (by tree id); the rest follow their depth.
    open_dirs: HashMap<String, bool>,

    peers: Option<Vec<PeerDetail>>,
    peer_sort: PeerSort,
    peers_all: bool,

    tracker_rows: Option<Vec<TrackerRow>>,
    /// The added addresses went in: empty the box on the next draw (it needs the window).
    clear_trackers_box: bool,

    inputs: Option<Inputs>,
    /// The torrent and language the boxes were filled for.
    inputs_for: Option<(String, Lang)>,
    category: String,
    moving: bool,
    popup: Option<Popup>,
    subs: Vec<Subscription>,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn tab_name(t: DetailsTab) -> &'static str {
    match t {
        DetailsTab::Overview => L("Overview", "Обзор"),
        DetailsTab::Files => L("Files", "Файлы"),
        DetailsTab::Peers => L("Peers", "Пиры"),
        DetailsTab::Trackers => L("Trackers", "Трекеры"),
        DetailsTab::Options => L("Options", "Настройки"),
    }
}

fn tab_svg(t: DetailsTab) -> &'static str {
    match t {
        DetailsTab::Overview => "info",
        DetailsTab::Files => "folder",
        DetailsTab::Peers => "users",
        DetailsTab::Trackers => "radio",
        DetailsTab::Options => "sliders-horizontal",
    }
}

/// The label of a tab, with the peer count and a mark for a tracker in error.
fn tab_label(k: DetailsTab, t: &Torrent) -> String {
    match k {
        DetailsTab::Peers if t.peers_connected > 0 => {
            format!("{} · {}", tab_name(k), t.peers_connected)
        }
        DetailsTab::Trackers if t.trackers.iter().any(|x| x.error.is_some()) => {
            format!("{} · !", tab_name(k))
        }
        _ => tab_name(k).to_owned(),
    }
}

/// The next tab to the right (or left), round.
fn step_tab(cur: DetailsTab, right: bool) -> DetailsTab {
    let all = DetailsTab::ALL;
    let i = all.iter().position(|x| *x == cur).unwrap_or(0);
    let n = all.len();
    all[(i + if right { 1 } else { n - 1 }) % n]
}

/// Two texts with the same values; the one of the current language.
fn l2(en: String, ru: String) -> String {
    match lang() {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

impl DetailsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: cx.focus_handle(),
            tabs_focus: cx.focus_handle().tab_stop(true),
            back: None,
            hash: None,
            open_gen: 0,
            tab: DetailsTab::Overview,
            scroll: ScrollHandle::new(),
            poll: None,
            info_task: None,
            haves: None,
            haves_failed: false,
            info: None,
            hash_copied: false,
            magnet_copied: false,
            files: None,
            sel: None,
            dirty: false,
            open_dirs: HashMap::new(),
            peers: None,
            peer_sort: PeerSort::Up,
            peers_all: false,
            tracker_rows: None,
            clear_trackers_box: false,
            inputs: None,
            inputs_for: None,
            category: String::new(),
            moving: false,
            popup: None,
            subs: Vec::new(),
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

    // ---- loading ---------------------------------------------------------------------------

    /// Another torrent (or none): everything loaded for the last one goes.
    fn reset_for_torrent(&mut self) {
        self.poll = None;
        self.info_task = None;
        self.haves = None;
        self.haves_failed = false;
        self.info = None;
        self.hash_copied = false;
        self.magnet_copied = false;
        self.files = None;
        self.sel = None;
        self.dirty = false;
        self.open_dirs.clear();
        self.peers = None;
        self.peer_sort = PeerSort::Up;
        self.peers_all = false;
        self.tracker_rows = None;
        self.moving = false;
        self.popup = None;
    }

    /// How often the piece map refreshes: often while pieces change.
    fn pieces_every(&self, cx: &Context<Self>) -> Duration {
        let busy = self
            .hash
            .as_deref()
            .and_then(|h| self.model.read(cx).torrent(h))
            .is_some_and(|t| matches!(t.state, StateName::Downloading | StateName::Checking));
        Duration::from_millis(if busy { 2000 } else { 15000 })
    }

    /// Starts the loads of the open tab (and stops the ones of the tab before).
    fn restart(&mut self, cx: &mut Context<Self>) {
        self.poll = None;
        let Some(hash) = self.hash.clone() else {
            return;
        };
        let b = self.model.read(cx).backend();
        self.poll = match self.tab {
            DetailsTab::Overview => Some(cx.spawn(
                async move |this: WeakEntity<Self>, cx: &mut AsyncApp| loop {
                    let r = b.haves(&hash).await;
                    let every = this.update(cx, |this, cx| {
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
                    let rows = b.peers(&hash).await.unwrap_or_default();
                    let ok = this.update(cx, |this, cx| {
                        this.peers = Some(rows);
                        cx.notify();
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
            DetailsTab::Options => None,
        };
    }

    fn got_files(&mut self, rows: Vec<FileRow>, cx: &mut Context<Self>) {
        if !(self.dirty && self.sel.is_some()) {
            self.sel = Some(
                rows.iter()
                    .filter(|f| f.included)
                    .map(|f| f.index)
                    .collect(),
            );
        }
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
        self.tab = tab;
        self.popup = None;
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
        self.hash = want;
        self.reset_for_torrent();
        self.tab = tab.unwrap_or_default();
        self.scroll.set_offset(point(px(0.), px(0.)));
        if self.hash.is_some() {
            if !was_open {
                self.open_gen += 1;
                self.back = window.focused(cx);
            }
            window.focus(&self.focus, cx);
            self.restart(cx);
            self.load_info(cx);
        } else if let Some(back) = self.back.take() {
            // Closing gives the focus back to where it was.
            window.focus(&back, cx);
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
            trackers,
        });
    }

    /// Fills the boxes from the torrent when another one opens; the placeholders follow the
    /// language.
    fn fill_inputs(&mut self, t: &Torrent, window: &mut Window, cx: &mut Context<Self>) {
        self.ensure_inputs(window, cx);
        let want = (t.info_hash.clone(), lang());
        if self.inputs_for.as_ref() == Some(&want) {
            return;
        }
        let new_torrent = self.inputs_for.as_ref().map(|x| &x.0) != Some(&t.info_hash);
        self.inputs_for = Some(want);
        let Some(i) = &self.inputs else { return };
        let num = |n: Option<u32>| n.map(|v| v.to_string()).unwrap_or_default();
        let fields: [(&Entity<InputState>, String, String); 6] = [
            (
                &i.name,
                t.display_name.clone().unwrap_or_default(),
                t.original_name.clone(),
            ),
            (
                &i.tags,
                t.tags.join(", "),
                L("e.g. linux, iso", "например, linux, iso").to_owned(),
            ),
            (&i.up, num(t.up_limit_kib), "∞".into()),
            (&i.down, num(t.down_limit_kib), "∞".into()),
            (&i.peers, num(t.peer_limit), "∞".into()),
            (&i.seed_time, num(t.seed_time_limit_mins), "∞".into()),
        ];
        for (s, value, placeholder) in fields {
            s.update(cx, |s, cx| {
                if new_torrent {
                    s.set_value(value, window, cx);
                }
                s.set_placeholder(placeholder, window, cx);
            });
        }
        if new_torrent {
            i.trackers
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
            self.category = t.category.clone().unwrap_or_default();
        }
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
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.popup == Some(which);
        let h = if small { 24. } else { 30. };
        let mut wrap = div().relative().flex_shrink_0().w(px(width)).child(
            ui::select_box(SharedString::from(id.to_owned()), label, small, hi, open, p)
                .w(px(width))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.popup = if this.popup == Some(which) {
                        None
                    } else {
                        Some(which)
                    };
                    cx.notify();
                })),
        );
        if open {
            let vp = window.viewport_size();
            let mut card = ui::popup_card(SharedString::from(format!("{id}-pop")), width, p);
            for (i, (label, on)) in choices.into_iter().enumerate() {
                let pick = on_pick.clone();
                card = card.child(
                    ui::popup_item(SharedString::from(format!("{id}-pop-{i}")), &label, on, p)
                        .text_size(px(if small { 12. } else { 13. }))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.popup = None;
                            pick(this, i, cx);
                            cx.notify();
                        })),
                );
            }
            wrap = wrap
                .child(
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
                                        this.popup = None;
                                        cx.notify();
                                    }),
                                ),
                        ),
                    )
                    .with_priority(2),
                )
                .child(
                    div().absolute().top(px(h + 2.)).left_0().child(
                        deferred(anchored().snap_to_window_with_margin(px(4.)).child(card))
                            .with_priority(3),
                    ),
                );
        }
        wrap.into_any_element()
    }

    fn render_header(&self, t: &Torrent, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let (k, _) = p.accent(t.kind);
        let tn = tone(t);
        let st_c = ui::tone_text(p, tn);
        let kind_label = match t.kind {
            Kind::Air => L("AIR", "ЭФИР"),
            Kind::Intake => L("INTAKE", "ПРИЁМНАЯ"),
        };
        div()
            .flex()
            .items_start()
            .gap(px(12.))
            .pt(px(16.))
            .pr(px(12.))
            .pb(px(10.))
            .child(
                div()
                    .w(px(3.))
                    .self_stretch()
                    .rounded_r(px(2.))
                    .bg(ui::tone_bar(p, tn)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .mt(px(2.))
                    .size(px(36.))
                    .rounded(px(9.))
                    .bg(k.opacity(0.14))
                    .border_1()
                    .border_color(k.opacity(0.28))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(theme::icon(content_glyph(t.content), 17., k)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .font_family(theme::font_mono())
                                    .text_size(px(10.))
                                    .line_height(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(k)
                                    .child(kind_label),
                            )
                            .child(
                                div()
                                    .px(px(6.))
                                    .py(px(1.))
                                    .rounded_full()
                                    .bg(st_c.opacity(0.13))
                                    .border_1()
                                    .border_color(st_c.opacity(0.24))
                                    .text_size(px(10.5))
                                    .line_height(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(st_c)
                                    .child(state_word(t)),
                            ),
                    )
                    .child(
                        div()
                            .id("dr-title")
                            .mt(px(5.))
                            .font_family(theme::font_display())
                            .text_size(px(17.))
                            .line_height(px(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .line_clamp(2)
                            .overflow_hidden()
                            .child(t.name.clone())
                            .tooltip(ui::tip(t.name.clone())),
                    ),
            )
            .child(
                icon_button(
                    "dr-close",
                    glyph::CLOSE,
                    false,
                    L("Close (Esc)", "Закрыть (Esc)"),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model
                        .update(cx, |m, cx| m.open_details(None, None, cx));
                })),
            )
            .into_any_element()
    }

    fn render_tools(&self, t: &Torrent, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let paused = matches!(t.state, StateName::Paused | StateName::Done);
        let h = t.info_hash.clone();
        let h2 = t.info_hash.clone();
        let (folder, name) = (t.folder.clone(), t.name.clone());
        let h3 = t.info_hash.clone();
        let h4 = t.info_hash.clone();
        div()
            .flex()
            .gap(px(8.))
            .pt(px(4.))
            .pr(px(16.))
            .pb(px(12.))
            .pl(px(15.))
            .child(
                button(
                    "dr-pause",
                    Variant::Ghost,
                    false,
                    Some(if paused { glyph::PLAY } else { glyph::PAUSE }),
                    if paused {
                        L("Resume", "Продолжить")
                    } else {
                        L("Pause", "Пауза")
                    },
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        if paused {
                            L("Couldn't resume", "Не удалось продолжить")
                        } else {
                            L("Couldn't pause", "Не удалось поставить на паузу")
                        },
                        move |b| b.set_paused(&h, !paused),
                        cx,
                    );
                })),
            )
            .child(
                button(
                    "dr-recheck",
                    Variant::Ghost,
                    false,
                    Some(glyph::REFRESH),
                    L("Recheck", "Проверить"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h2.clone();
                    this.fire(
                        L("Couldn't start the recheck", "Не удалось начать проверку"),
                        move |b| b.recheck(&h),
                        cx,
                    );
                })),
            )
            .child(
                icon_button(
                    "dr-save",
                    glyph::SAVE,
                    false,
                    L("Save .torrent…", "Сохранить .torrent…"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.save_torrent(h3.clone(), &folder, &name, cx)
                })),
            )
            .child(div().flex_1())
            .child(
                button(
                    "dr-remove",
                    Variant::Quiet,
                    false,
                    Some(glyph::DELETE),
                    L("Remove…", "Убрать…"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h4.clone();
                    this.model
                        .update(cx, |m, cx| m.ask_remove(Some(vec![h]), cx));
                })),
            )
            .into_any_element()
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

    fn render_tabs(
        &self,
        t: &Torrent,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = self.tabs_focus.is_focused(window);
        let on_bg = if p.dark { p.raise_3 } else { gpui_kit::white() };
        let mut strip = div()
            .id("dr-tabs")
            .track_focus(&self.tabs_focus)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                let right = match e.keystroke.key.as_str() {
                    "right" => true,
                    "left" => false,
                    _ => return,
                };
                cx.stop_propagation();
                let next = step_tab(this.tab, right);
                this.set_tab(next, cx);
            }))
            .mx(px(14.))
            .mb(px(4.))
            .p(px(3.))
            .rounded(px(9.))
            .bg(p.raise_2)
            .border_1()
            .border_color(p.line)
            .flex()
            .items_center()
            .gap(px(2.));
        for (i, k) in DetailsTab::ALL.into_iter().enumerate() {
            let on = self.tab == k;
            let hover = p.text;
            strip = strip.child(
                div()
                    .id(SharedString::from(format!("dr-tab-{i}")))
                    .flex_1()
                    .py(px(5.))
                    .px(px(6.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .whitespace_nowrap()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .map(|this| {
                        if on {
                            this.bg(on_bg).text_color(p.text).shadow(p.shadow_sm())
                        } else {
                            this.text_color(p.text_3)
                                .hover(move |s| s.text_color(hover))
                                .active(|s| s.opacity(0.84))
                        }
                    })
                    .when(on && focused, |this| {
                        this.border_1().border_color(p.k.opacity(0.45))
                    })
                    .child(
                        div()
                            .text_color(if on { p.k } else { p.text_3 })
                            .child(crate::theme::svg_icon_inherit(tab_svg(k), 12.)),
                    )
                    .child(tab_label(k, t))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&this.tabs_focus, cx);
                        this.set_tab(k, cx);
                    })),
            );
        }
        strip.into_any_element()
    }
}

impl Render for DetailsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.model.read(cx);
        let want = m.details.clone();
        let want_tab = m.details_tab;
        let t = m.details_torrent().cloned();
        if want != self.hash {
            self.follow(want, want_tab, window, cx);
        }
        let Some(t) = t else {
            return div().into_any_element();
        };
        // The drawer's own palette: `--k` is its torrent's tab colour, whatever tab is open.
        let mut p = theme::colors(cx);
        (p.k, p.k_ink) = p.accent(t.kind);
        if self.tab == DetailsTab::Options {
            self.fill_inputs(&t, window, cx);
        } else if self.tab == DetailsTab::Trackers {
            self.ensure_inputs(window, cx);
        }
        if std::mem::take(&mut self.clear_trackers_box)
            && let Some(i) = &self.inputs
        {
            i.trackers
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        }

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

        let body = match self.tab {
            DetailsTab::Overview => self.render_overview(&t, &p, cx),
            DetailsTab::Files => self.render_files(&t, window, &p, cx),
            DetailsTab::Peers => self.render_peers(&t, &p, cx),
            DetailsTab::Trackers => self.render_trackers(&t, window, &p, cx),
            DetailsTab::Options => self.render_options(&t, window, &p, cx),
        };
        let footer = (self.tab == DetailsTab::Files)
            .then(|| self.render_files_apply(&t, &p, cx))
            .flatten();

        let drawer = div()
            .id("drawer")
            .track_focus(&self.focus)
            .occlude()
            .absolute()
            .top(px(size::TITLE_BAR))
            .right_0()
            .bottom_0()
            .w(px(size::DRAWER))
            .flex()
            .flex_col()
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line_2)
            .shadow(vec![shadow])
            .text_size(px(14.))
            .on_action(cx.listener(|this, _: &crate::app::CloseTop, _, cx| {
                // Esc closes an open select first; the window closes the drawer.
                if this.popup.take().is_some() {
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
            .child(self.render_header(&t, &p, cx))
            .child(self.render_tools(&t, &p, cx))
            .child(self.render_tabs(&t, window, &p, cx))
            .child(
                div()
                    .id("dr-c")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(body),
            )
            .children(footer);
        crate::motion::enter_drawer(
            drawer,
            SharedString::from(format!("drawer-anim-{}", self.open_gen)),
            36.,
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_round_the_tabs() {
        assert_eq!(step_tab(DetailsTab::Overview, true), DetailsTab::Files);
        assert_eq!(step_tab(DetailsTab::Overview, false), DetailsTab::Options);
        assert_eq!(step_tab(DetailsTab::Options, true), DetailsTab::Overview);
    }
}
