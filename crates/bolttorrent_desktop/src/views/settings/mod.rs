//! Settings (components/Settings.tsx): a modal over the window with the sections down the left
//! (`SettingsSection`, in their order) and the open one on the right. The open section is
//! `AppModel::settings_section`; `open_settings(true, Some(section), cx)` opens it at one.
//! Language and theme are `AppModel::set_lang` / `set_theme` (saved in window.json, applied at
//! once); the rest goes to the engine (`set_limits`, `set_engine_options`, …) or to the app's
//! settings (`set_app_settings`).
//!
//! One module per group of sections: `general` (General, Windows), `speed` (Speed, Schedule,
//! Connections), `network`, `privacy` (Privacy, Folders), `search` (the Torznab indexers),
//! `access` (Access, Log, Shortcuts); the pieces they share are in `ui`.

mod access;
mod advanced;
mod alerts;
mod appearance;
mod behaviour;
mod disk;
mod downloads;
mod general;
mod layout;
mod limits;
mod network;
mod netx;
mod i2p;
mod peerlist;
mod preview;
mod privacy;
mod search;
mod search_plugins;
mod speed;
mod ui;
mod watch_opts;
mod webui;

use std::collections::HashMap;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, AppContext as _, AsyncApp, Context, Div, Entity, FocusHandle, Focusable as _,
    FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton,
    ParentElement as _, PathPromptOptions, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{AdapterInfo, AppSettings, Associations, EngineOptions, EngineSettings, Indexer},
    i18n::{L, Lang, lang},
    model::{AppModel, SettingsSection, ToastTone},
    motion,
    tabs::TabId,
    theme::{self, Palette, glyph, size as sz},
    views::{
        dialogs::{
            At, DIALOG_EDGE, DIALOG_TOP, DialogFocus, Menus, Shown, card_at, close_button,
            icon_button, inert_cover, press_shade, scroll_thumb, smoke_still, tip,
        },
        smoke,
    },
};

/// The text boxes of the sections, each with its own way of saving.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    Up,
    Down,
    SchFrom,
    SchTo,
    SchUp,
    SchDown,
    PeersGlobal,
    PeersDefault,
    Seeds,
    SeedTime,
    /// Intake's downloads at once (1–10).
    Downloads,
    AirPort,
    Blocklist,
    Proxy,
    RunOnDone,
    ApiPort,
    DiskGuardMinGb,
    CatName,
    /// The name the user gives a tab of the title bar (Layout).
    TabName(TabId),
    // qBittorrent parity (limits.rs): Quiet mode limits, share limits, queue, slots.
    AltUp,
    AltDown,
    Inactive,
    MaxActive,
    SlowDown,
    SlowUp,
    SlowSecs,
    Slots,
    SlotsTorrent,
    PeerRequests,
    // Behaviour and Advanced (behaviour.rs): timeouts, refresh, quitting, the log file.
    ConnTimeout,
    RwTimeout,
    RefreshMs,
    ShutdownSecs,
    LogBackupKib,
    LogKeep,
    /// The first DHT nodes (text).
    DhtNodes,
    /// The lock's new password (Enter saves its hash).
    LockPw,
}

/// A text box and what it last showed of the saved value (React's `useEffect(…, [value])`: a
/// new saved value replaces the text and clears the error).
struct Field {
    state: Entity<InputState>,
    error: Option<String>,
    synced: Option<String>,
    placeholder: Option<(Lang, String)>,
}

/// Something read from the engine when its section opens.
enum Load<T> {
    Loading,
    Failed,
    Ready(T),
}

/// The saves of one file, one at a time and the newest last. The engine runs calls side by
/// side, so two quick changes could land in the wrong order and the older one win; here a save
/// asked for while another is on its way waits for it, and of those waiting only the newest
/// goes (`merge` folds a waiting one into the next, e.g. to keep a typed password).
pub(super) struct Turns<T> {
    busy: bool,
    next: Option<T>,
}

impl<T> Default for Turns<T> {
    fn default() -> Self {
        Self {
            busy: false,
            next: None,
        }
    }
}

impl<T> Turns<T> {
    /// `v` is to be saved: it goes now (`Some`) or after the save on its way (`None`).
    pub(super) fn ask(&mut self, v: T, merge: impl FnOnce(T, T) -> T) -> Option<T> {
        if !self.busy {
            self.busy = true;
            return Some(v);
        }
        self.next = Some(match self.next.take() {
            Some(old) => merge(old, v),
            None => v,
        });
        None
    }

    /// The save on its way came back: the one to send next, if any (else the turn is over).
    pub(super) fn done(&mut self) -> Option<T> {
        let next = self.next.take();
        self.busy = next.is_some();
        next
    }

    /// Whether a save is on its way (a reload now could show the value before it).
    pub(super) fn busy(&self) -> bool {
        self.busy
    }
}

/// The newer of two waiting saves (most files have nothing to keep from the older one).
pub(super) fn newest<T>(_: T, new: T) -> T {
    new
}

/// One indexer being edited: the tick and its three boxes.
struct IdxRow {
    enabled: bool,
    name: Entity<InputState>,
    url: Entity<InputState>,
    key: Entity<InputState>,
}

fn section_svg(s: SettingsSection) -> &'static str {
    match s {
        SettingsSection::General => "sliders-horizontal",
        SettingsSection::Appearance => "palette",
        SettingsSection::Layout => "layout-dashboard",
        SettingsSection::Notifications => "bell",
        SettingsSection::Downloads => "download",
        SettingsSection::Speed => "gauge",
        SettingsSection::Connections => "users",
        SettingsSection::Network => "shield-check",
        SettingsSection::Privacy => "lock",
        SettingsSection::Search => "search",
        SettingsSection::Rss => "rss",
        SettingsSection::Access => "terminal",
        SettingsSection::Advanced => "wrench",
        SettingsSection::Keys => "keyboard",
    }
}

pub use alerts::{ALERTS_KEYWORDS, RSS_KEYWORDS};

fn section_desc(s: SettingsSection) -> &'static str {
    match s {
        SettingsSection::General => L(
            "Language, startup, tray, confirmations and associations",
            "Язык, автозапуск, трей, подтверждения и ссылки",
        ),
        // One line in the header even at 960 px and 125 % text (about 60 letters): longer ones
        // are cut with an ellipsis.
        SettingsSection::Appearance => L(
            "Window look, themes, accent, fonts, text size and density",
            "Вид окна, темы, акцент, шрифты, размер текста и плотность",
        ),
        SettingsSection::Layout => L(
            "Tabs, panels and where they dock, table columns and tiles",
            "Вкладки, панели и где они стоят, колонки таблицы и плитки",
        ),
        SettingsSection::Notifications => L(
            "Windows notifications, programs to run and e-mail when done",
            "Уведомления Windows, запуск программ и письмо о готовой загрузке",
        ),
        SettingsSection::Downloads => L(
            "Save paths, categories, watch folders, disk guard and naming rules",
            "Папки загрузки, категории, автодобавление, контроль диска и правила",
        ),
        SettingsSection::Speed => L(
            "Global bandwidth caps, Quiet mode, schedule and uTP rate rules",
            "Пределы скорости, тихий режим, расписание и правила для uTP",
        ),
        SettingsSection::Connections => L(
            "Concurrent downloads, peer slots, and default seeding limits",
            "Очередь загрузок, пределы пиров и правила раздачи",
        ),
        SettingsSection::Network => L(
            "Air's VPN binding, Intake's network, ports, trackers and I2P",
            "Привязка Эфира к VPN, сеть Приёмной, порты, трекеры и I2P",
        ),
        SettingsSection::Privacy => L(
            "IP blocklists, anonymous peer mode, and SOCKS5 proxy settings",
            "Чёрные списки IP, анонимность и прокси SOCKS5",
        ),
        SettingsSection::Search => L(
            "Search plugins, Python, search tabs and Torznab indexers",
            "Поисковые плагины, Python, вкладки поиска и индексаторы Torznab",
        ),
        SettingsSection::Rss => L(
            "Feed checks, items kept, auto-download and the episode filter",
            "Проверка лент, число записей, автозагрузка и фильтр эпизодов",
        ),
        SettingsSection::Access => L(
            "The local HTTP API, and the qBittorrent-compatible Web UI",
            "Локальный HTTP API и веб-интерфейс, совместимый с qBittorrent",
        ),
        SettingsSection::Advanced => L(
            "Log, peer timeouts, DHT nodes, window refresh and quitting",
            "Журнал, тайм-ауты пиров, узлы DHT, обновление окна и выход",
        ),
        SettingsSection::Keys => L(
            "Keyboard shortcuts across navigation, queue, and speed chart",
            "Горячие клавиши для навигации, очереди и графика скорости",
        ),
    }
}

fn section_keywords(s: SettingsSection) -> &'static str {
    match s {
        SettingsSection::General => {
            "language eta seconds time left tray startup launch notifications magnet associations window confirm exit remove lock password recheck speed title paused motw wake sleep защита экран сон язык папка секунды осталось трей автозапуск уведомления ссылки подтверждение выход удаление блокировка пароль заголовок"
        }
        SettingsSection::Appearance => {
            "theme dark light look tablo classic colors accent font size density corners motion mica тема тёмная светлая вид окна табло классика цвет акцент шрифт размер плотность углы анимация оформление"
        }
        SettingsSection::Layout => {
            "tabs rename merge panels columns dock tiles move вкладки переименовать объединить панели колонки плитки раскладка"
        }
        SettingsSection::Notifications => alerts::ALERTS_KEYWORDS,
        SettingsSection::Downloads => downloads::DOWNLOADS_KEYWORDS,
        SettingsSection::Speed => {
            "limit upload download quiet bandwidth alternative utp lan overhead schedule hours days calendar weekdays weekends скорость лимит тихо запасная локальная служебные расписание часы дни будни выходные"
        }
        SettingsSection::Connections => {
            "peers queue ratio time slots slow inactive idle share action remove super seeding requests outgoing country countries geoip flag host dns resolve очередь пиры порты предел слоты медленные простой суперсид запросы страна страны хост имена"
        }
        SettingsSection::Network => {
            "vpn adapter kill switch dht utp upnp lsd encryption port адаптер сеть шифрование порт nat-pmp natpmp tracker trackers embedded announce tier webtorrent трекер трекеры встроенный анонс уровень роутер проброс i2p sam b32 mixed tunnels pex router смешанный туннели маршрутизатор"
        }
        SettingsSection::Privacy => {
            "blocklist proxy socks anonymous ban range cidr прокси приватность анонимный блокировка диапазон"
        }
        SettingsSection::Search => {
            "torznab jackett prowlarr indexers индексаторы поиск plugins python history tabs middle плагины питон история вкладки"
        }
        SettingsSection::Rss => alerts::RSS_KEYWORDS,
        SettingsSection::Access => "http api localhost loopback port webui web ui qbittorrent vuetorrent sonarr radarr remote https password dyndns доступ порт веб-интерфейс пароль удалённый",
        SettingsSection::Advanced => advanced::ADVANCED_KEYWORDS,
        SettingsSection::Keys => "shortcuts hotkeys keyboard клавиши команды",
    }
}

/// The sidebar's groups of sections, in order (`Keys` is pinned to the sidebar footer).
fn nav_groups() -> [(&'static str, &'static [SettingsSection]); 4] {
    [
        (
            L("App", "Приложение"),
            &[
                SettingsSection::General,
                SettingsSection::Appearance,
                SettingsSection::Layout,
                SettingsSection::Notifications,
            ],
        ),
        (
            L("Transfers", "Передача"),
            &[
                SettingsSection::Downloads,
                SettingsSection::Speed,
                SettingsSection::Connections,
            ],
        ),
        (
            L("Network", "Сеть"),
            &[SettingsSection::Network, SettingsSection::Privacy],
        ),
        (
            L("System", "Система"),
            &[
                SettingsSection::Search,
                SettingsSection::Rss,
                SettingsSection::Access,
                SettingsSection::Advanced,
            ],
        ),
    ]
}

/// The height the list of sections + pinned Shortcuts footer needs, border included: the card
/// grows with larger text so every group fits without scrolling at default scale (`<= 640`).
fn nav_height() -> f32 {
    let fs = |v: f32| f32::from(theme::fs(v));
    let head = 14. + fs(24.) + 8. + 32. + 8.;
    let groups = nav_groups();
    let rows: usize = groups.iter().map(|(_, s)| s.len()).sum();
    let captions = groups.len();
    // A caption: 2 px above the first, 6 above the others, 2 under each.
    let caption_room = 2. + 6. * (captions - 1) as f32 + (fs(14.) + 2.) * captions as f32;
    let row = 2. + 9. + fs(18.);
    let gaps = (rows + captions - 1) as f32;
    let footer = 1. + 12. + row;
    head + caption_room + row * rows as f32 + gaps + 8. + footer + 2.
}

/// Whether a section answers the search `q` (lowercase; empty: every one).
fn section_matches(s: SettingsSection, q: &str) -> bool {
    q.is_empty()
        || s.label().to_lowercase().contains(q)
        || section_desc(s).to_lowercase().contains(q)
        || section_keywords(s).to_lowercase().contains(q)
}

pub struct SettingsView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    presence: Shown<()>,
    search: Option<Entity<InputState>>,
    search_query: String,
    _search_sub: Option<Subscription>,
    fields: HashMap<Key, Field>,
    subs: Vec<Subscription>,
    menus: Menus,
    scroll: ScrollHandle,
    /// The list of sections down the left: it scrolls when the window is too short for it.
    nav_scroll: ScrollHandle,
    /// The section drawn last while open: entering another one loads what it needs.
    shown: Option<SettingsSection>,
    /// Bumped on every entry, so an answer for a section left meanwhile is dropped.
    load_gen: u64,
    adapters: Option<Vec<AdapterInfo>>,
    assoc: Option<Load<Associations>>,
    idx: Option<Load<Vec<IdxRow>>>,
    idx_saved: Vec<Indexer>,
    idx_reveal: Vec<usize>,
    /// (row, which box: false name, true address) → what is wrong.
    idx_errors: HashMap<(usize, bool), String>,
    idx_busy: bool,
    idx_subs: Vec<Subscription>,
    /// The folder of the category being added.
    cat_folder: Option<String>,
    cat_error: Option<String>,
    /// «Оформление»: the open font list, the search and colour boxes.
    look_page: appearance::Page,
    /// «Раскладка»: where a line dragged by its grip would land (list, line, after it).
    row_drop: Option<(&'static str, usize, bool)>,
    /// Intake's network extras (Network and Privacy).
    net: netx::NetPage,
    web: webui::WebPage,
    /// «Загрузки»: the box of excluded file names.
    dl_page: downloads::Page,
    /// «Уведомления» and «RSS».
    alerts: alerts::AlertsPage,
    /// «Поиск»: search plugins, Python and the search tabs.
    plug: search_plugins::Page,
    /// Intake's I2P (Network).
    i2p: i2p::I2pPage,
    /// Active sub-tab in Settings -> Network.
    net_tab: network::NetTab,
    /// Last section change was keyboard Up/Down (0ms instant).
    nav_kbd: bool,
    /// Incremented on mouse-driven section switch to drive a subtle opacity fade.
    section_turn: usize,
    section_fade: bool,
    /// The settings search: the first setting whose title holds the query is brought into
    /// view once it has been laid out (`find_at` is where it was drawn last).
    find_pending: bool,
    find_at: std::rc::Rc<std::cell::Cell<Option<gpui_kit::Bounds<gpui_kit::Pixels>>>>,
}

impl SettingsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            presence: Shown::default(),
            search: None,
            search_query: String::new(),
            _search_sub: None,
            fields: HashMap::new(),
            subs: Vec::new(),
            menus: Menus::default(),
            scroll: ScrollHandle::new(),
            nav_scroll: ScrollHandle::new(),
            shown: None,
            load_gen: 0,
            adapters: None,
            assoc: None,
            idx: None,
            idx_saved: Vec::new(),
            idx_reveal: Vec::new(),
            idx_errors: HashMap::new(),
            idx_busy: false,
            idx_subs: Vec::new(),
            cat_folder: None,
            cat_error: None,
            look_page: appearance::Page::default(),
            row_drop: None,
            net: netx::NetPage::default(),
            web: webui::WebPage::default(),
            dl_page: downloads::Page::default(),
            alerts: alerts::AlertsPage::default(),
            plug: search_plugins::Page::default(),
            i2p: i2p::I2pPage::default(),
            net_tab: network::NetTab::default(),
            nav_kbd: false,
            section_turn: 0,
            section_fade: false,
            find_pending: false,
            find_at: Default::default(),
        }
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.menus.close() {
            cx.notify();
            return;
        }
        self.model
            .update(cx, |m, cx| m.open_settings(false, None, cx));
    }

    /// Opens a section; the focus goes to the card, so ↑ ↓ keep moving through the list.
    fn go(&mut self, s: SettingsSection, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus.handle, cx);
        self.model
            .update(cx, |m, cx| m.open_settings(true, Some(s), cx));
    }

    /// What a section needs when it opens (React mounts the section's component again).
    fn enter(&mut self, s: SettingsSection, window: &mut Window, cx: &mut Context<Self>) {
        self.load_gen += 1;
        match s {
            SettingsSection::General => self.load_associations(cx),
            SettingsSection::Network => {
                self.load_adapters(cx);
                self.load_net_extras(cx);
                self.load_i2p(cx);
                self.poll_status(s, cx);
            }
            SettingsSection::Privacy => self.load_net_extras(cx),
            SettingsSection::Access => {
                self.load_webui(cx);
                self.poll_status(s, cx);
            }
            SettingsSection::Notifications | SettingsSection::Rss => self.load_alerts(cx),
            SettingsSection::Search => {
                self.load_plugin_settings(cx);
                self.load_indexers(window, cx)
            }
            SettingsSection::Downloads => {
                self.cat_folder = None;
                self.cat_error = None;
                if let Some(f) = self.fields.get(&Key::CatName) {
                    f.state.update(cx, |s, cx| s.set_value("", window, cx));
                }
            }
            _ => {}
        }
        cx.notify();
    }

    /// While Network or Access stays open, what it shows of the engine's state (the router's
    /// answer, the embedded tracker, I2P's session, the Web UI) is read again every few
    /// seconds: a router or an I2P tunnel takes its time, and the page would wait for a reopen.
    fn poll_status(&mut self, s: SettingsSection, cx: &mut Context<Self>) {
        let gen_ = self.load_gen;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(3))
                    .await;
                let go_on = this
                    .update(cx, |this, cx| {
                        let open = this.load_gen == gen_
                            && this.shown == Some(s)
                            && this.model.read(cx).settings_open;
                        if open {
                            match s {
                                SettingsSection::Network => {
                                    if !this.net.turns.busy() {
                                        this.load_net_extras(cx);
                                    }
                                    if !this.i2p.turns.busy() {
                                        this.load_i2p(cx);
                                    }
                                }
                                SettingsSection::Access if !this.web.turns.busy() => {
                                    this.load_webui(cx);
                                }
                                _ => {}
                            }
                        }
                        open
                    })
                    .unwrap_or(false);
                if !go_on {
                    break;
                }
            }
        })
        .detach();
    }

    // ---- text boxes ------------------------------------------------------------------------

    /// The box of `key`: made the first time, given `value` when the saved value changed
    /// (None: the box keeps its own text) and the placeholder of the current language.
    fn field(
        &mut self,
        key: Key,
        value: Option<String>,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if !self.fields.contains_key(&key) {
            let state = cx.new(|cx| InputState::new(window, cx));
            self.subs.push(cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &InputEvent, window, cx| match ev {
                    InputEvent::Change => {
                        this.recheck(key, cx);
                        cx.notify();
                    }
                    InputEvent::Blur => this.commit(key, false, window, cx),
                    InputEvent::PressEnter { .. } => this.commit(key, true, window, cx),
                    InputEvent::Focus => {}
                },
            ));
            self.fields.insert(
                key,
                Field {
                    state,
                    error: None,
                    synced: None,
                    placeholder: None,
                },
            );
        }
        let Some(f) = self.fields.get_mut(&key) else {
            unreachable!("the field was just made")
        };
        if let Some(v) = value
            && f.synced.as_deref() != Some(v.as_str())
        {
            f.state
                .update(cx, |s, cx| s.set_value(v.clone(), window, cx));
            f.synced = Some(v);
            f.error = None;
        }
        let want = (lang(), placeholder.to_owned());
        if f.placeholder.as_ref() != Some(&want) {
            f.state
                .update(cx, |s, cx| s.set_placeholder(want.1.clone(), window, cx));
            f.placeholder = Some(want);
        }
        f.state.clone()
    }

    /// The box of `key` in its `.input` frame, and the error it shows.
    #[allow(clippy::too_many_arguments)]
    fn input(
        &mut self,
        key: Key,
        value: Option<String>,
        placeholder: &str,
        mono: bool,
        width: Option<f32>,
        height: f32,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, Option<String>) {
        let state = self.field(key, value, placeholder, window, cx);
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.fields.get(&key).and_then(|f| f.error.clone());
        (
            ui::input_box(&state, focused, error.is_some(), mono, width, height, p),
            error,
        )
    }

    fn text_of(&self, key: Key, cx: &Context<Self>) -> String {
        self.fields
            .get(&key)
            .map(|f| f.state.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn set_error(&mut self, key: Key, error: Option<String>, cx: &mut Context<Self>) {
        if let Some(f) = self.fields.get_mut(&key)
            && f.error != error
        {
            f.error = error;
            cx.notify();
        }
    }

    /// Puts the saved value back in the box.
    fn reset(&mut self, key: Key, value: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.fields.get_mut(&key) {
            f.state
                .update(cx, |s, cx| s.set_value(value.clone(), window, cx));
            f.synced = Some(value);
            f.error = None;
        }
        cx.notify();
    }

    /// A box that shows an error is checked again as it is typed in, and the error goes the
    /// moment the text is right (it is saved when the box is left, as before). A box without
    /// one is not judged before it is left.
    fn recheck(&mut self, key: Key, cx: &mut Context<Self>) {
        // The new category's error is the card's, not the box's.
        if key == Key::CatName && self.cat_error.is_some() {
            let t = self.text_of(key, cx);
            let t = t.trim().to_lowercase();
            let taken = self
                .engine(cx)
                .is_some_and(|s| s.categories.iter().any(|c| c.name.to_lowercase() == t));
            if !t.is_empty() && !taken {
                self.cat_error = None;
                cx.notify();
            }
            return;
        }
        if self.fields.get(&key).is_none_or(|f| f.error.is_none()) {
            return;
        }
        let raw = self.text_of(key, cx);
        let t = raw.trim();
        let still = match key {
            Key::Blocklist => !t.is_empty() && list_check(t).is_some(),
            Key::Proxy => !t.is_empty() && proxy_check(t).is_some(),
            Key::SchFrom | Key::SchTo => parse_hhmm(t).is_none(),
            Key::ApiPort => api_port(t).is_none(),
            Key::AirPort => air_port(t).is_none(),
            Key::LockPw => raw.chars().count() < 4,
            Key::DhtNodes => dht_nodes(t).is_err(),
            Key::RunOnDone => bolttorrent_services::check_program(t).is_err(),
            Key::CatName | Key::TabName(_) => false,
            _ => number_check(key, t).is_err(),
        };
        if !still {
            self.set_error(key, None, cx);
        }
    }

    /// A box lost the focus (`enter`: or Enter was pressed in it): check and save.
    fn commit(&mut self, key: Key, enter: bool, window: &mut Window, cx: &mut Context<Self>) {
        match key {
            Key::CatName => {
                if enter {
                    self.add_category(window, cx);
                }
            }
            // Enter in Air's port box is its «Set»; leaving it keeps the text for the button.
            Key::AirPort => {
                if enter {
                    self.set_air_port(window, cx);
                }
            }
            Key::SchFrom | Key::SchTo => self.commit_time(key, window, cx),
            Key::ApiPort => self.commit_api_port(cx),
            Key::Blocklist | Key::Proxy | Key::RunOnDone => self.commit_text(key, cx),
            Key::TabName(t) => self.commit_tab_name(t, cx),
            Key::DhtNodes => self.commit_dht_nodes(cx),
            Key::LockPw => {
                if enter {
                    self.commit_lock_password(window, cx);
                }
            }
            _ => self.commit_number(key, cx),
        }
    }

    /// A tab's name box: its text becomes the tab's name; empty, the tab's own.
    fn commit_tab_name(&mut self, t: TabId, cx: &mut Context<Self>) {
        let text = self.text_of(Key::TabName(t), cx);
        self.model
            .update(cx, |m, cx| m.edit_tabs(|tabs| tabs.set_name(t, &text), cx));
    }

    fn engine(&self, cx: &Context<Self>) -> Option<EngineSettings> {
        self.model
            .read(cx)
            .snap
            .as_ref()
            .map(|s| s.settings.clone())
    }

    fn app(&self, cx: &Context<Self>) -> Option<AppSettings> {
        self.model.read(cx).app.clone()
    }

    /// `NumberSetting.save`: empty means none; else a whole number in range.
    fn commit_number(&mut self, key: Key, cx: &mut Context<Self>) {
        let (Some(s), Some(app)) = (self.engine(cx), self.app(cx)) else {
            return;
        };
        let value = number_value(key, &s, &app);
        match number_check(key, &self.text_of(key, cx)) {
            Err(bad) => self.set_error(key, Some(bad), cx),
            Ok(n) => {
                self.set_error(key, None, cx);
                if n != value {
                    self.save_number(key, n, cx);
                }
            }
        }
    }

    fn save_number(&mut self, key: Key, v: Option<u32>, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        match key {
            Key::Up | Key::Down => {
                let (up, down, what) = if key == Key::Up {
                    (
                        v,
                        s.download_limit_kib,
                        L(
                            "Couldn't change the upload limit",
                            "Не удалось сменить предел отдачи",
                        ),
                    )
                } else {
                    (
                        s.upload_limit_kib,
                        v,
                        L(
                            "Couldn't change the download limit",
                            "Не удалось сменить предел загрузки",
                        ),
                    )
                };
                self.model.update(cx, |m, cx| {
                    let call = m.backend().set_limits(up, down);
                    m.act(what, call, cx).detach();
                });
            }
            Key::SchUp => self.edit_app(cx, |a| a.schedule.up_kib = v),
            Key::SchDown => self.edit_app(cx, |a| a.schedule.down_kib = v),
            Key::DiskGuardMinGb => self.edit_app(cx, |a| {
                a.disk_guard_min_gb = v.unwrap_or(bolttorrent_services::DEFAULT_DISK_GUARD_MIN_GB);
            }),
            Key::PeersGlobal => self.save_engine(
                L(
                    "Couldn't change the peer limit",
                    "Не удалось сменить предел пиров",
                ),
                cx,
                |o| o.peer_limit_global = v,
            ),
            Key::PeersDefault => self.save_engine(
                L(
                    "Couldn't change the peer limit",
                    "Не удалось сменить предел пиров",
                ),
                cx,
                |o| o.peer_limit_default = v,
            ),
            Key::Seeds => self.save_engine(
                L(
                    "Couldn't change how many seed at once",
                    "Не удалось сменить число раздач",
                ),
                cx,
                |o| o.max_active_seeds = v,
            ),
            Key::SeedTime => self.save_engine(
                L(
                    "Couldn't change the seed time limit",
                    "Не удалось сменить предел времени раздачи",
                ),
                cx,
                |o| o.default_seed_time_mins = v,
            ),
            Key::Downloads => {
                if let Some(n) = v {
                    self.call(
                        L("Couldn't change the queue", "Не удалось изменить очередь"),
                        cx,
                        move |b| b.set_max_active(n),
                    );
                }
            }
            key if limits::owns(key) => self.save_limit_number(key, v, cx),
            key if behaviour::owns(key) => self.save_behaviour_number(key, v, cx),
            _ => {}
        }
    }

    /// `TextSetting.save`: empty means off; a non-empty value is checked first.
    fn commit_text(&mut self, key: Key, cx: &mut Context<Self>) {
        let (Some(s), Some(app)) = (self.engine(cx), self.app(cx)) else {
            return;
        };
        let t = self.text_of(key, cx);
        let t = t.trim();
        let error = if t.is_empty() {
            None
        } else {
            match key {
                Key::Blocklist => list_check(t),
                Key::Proxy => proxy_check(t),
                // A program the app would refuse: the reason here, not a toast later.
                Key::RunOnDone => bolttorrent_services::check_program(t).err(),
                _ => None,
            }
        };
        let bad = error.is_some();
        self.set_error(key, error, cx);
        if bad {
            return;
        }
        let next = (!t.is_empty()).then(|| t.to_owned());
        match key {
            Key::Blocklist if next != s.blocklist => self.save_engine(
                L(
                    "Couldn't change the blocklist",
                    "Не удалось сменить чёрный список",
                ),
                cx,
                |o| o.blocklist = next,
            ),
            Key::Proxy if next != s.intake_proxy => self.save_engine(
                L("Couldn't change the proxy", "Не удалось сменить прокси"),
                cx,
                |o| o.intake_proxy = next,
            ),
            Key::RunOnDone if next != app.run_on_done => {
                self.edit_app(cx, |a| a.run_on_done = next)
            }
            _ => {}
        }
    }

    /// `TimeField`: a time of day (7:30 or 07:30) is saved as "HH:MM"; anything else stays in
    /// the box with the error under the row, until it is right.
    fn commit_time(&mut self, key: Key, window: &mut Window, cx: &mut Context<Self>) {
        let Some(app) = self.app(cx) else { return };
        let saved = if key == Key::SchFrom {
            app.schedule.from.clone()
        } else {
            app.schedule.to.clone()
        };
        let typed = self.text_of(key, cx);
        let Some(t) = parse_hhmm(typed.trim()) else {
            let e = L(
                "A time of day from 00:00 to 23:59, such as 07:30.",
                "Время суток от 00:00 до 23:59, например 07:30.",
            );
            self.set_error(key, Some(e.to_owned()), cx);
            return;
        };
        self.set_error(key, None, cx);
        if t != typed {
            // "7:30" reads as "07:30".
            self.reset(key, t.clone(), window, cx);
        }
        if t != saved {
            self.edit_app(cx, move |a| {
                if key == Key::SchFrom {
                    a.schedule.from = t;
                } else {
                    a.schedule.to = t;
                }
            });
        }
    }

    /// The local API's port: 1024–65535, else the error under the row until it is right.
    fn commit_api_port(&mut self, cx: &mut Context<Self>) {
        let Some(app) = self.app(cx) else { return };
        match api_port(self.text_of(Key::ApiPort, cx).trim()) {
            Some(n) => {
                self.set_error(Key::ApiPort, None, cx);
                if n != app.api_port {
                    self.edit_app(cx, move |a| a.api_port = n);
                }
            }
            None => {
                let e = L(
                    "A port from 1024 to 65535.",
                    "Порт от 1024 до 65535.",
                );
                self.set_error(Key::ApiPort, Some(e.to_owned()), cx);
            }
        }
    }

    // ---- saving ----------------------------------------------------------------------------

    /// The app's settings as they are now, with some changed.
    fn edit_app(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut AppSettings)) {
        self.model.update(cx, |m, cx| {
            m.save_app_settings(
                L(
                    "Couldn't save the settings",
                    "Не удалось сохранить настройки",
                ),
                edit,
                cx,
            );
        });
    }

    /// `saveEngine`: set_engine_options takes every option, read at call time.
    fn save_engine(
        &mut self,
        what: &str,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut EngineOptions),
    ) {
        let what = what.to_owned();
        self.model.update(cx, |m, cx| {
            m.save_engine_options(what, edit, cx);
        });
    }

    /// Runs an engine call with the toast of a failure.
    fn call<T: Send + 'static>(
        &mut self,
        what: &str,
        cx: &mut Context<Self>,
        make: impl FnOnce(&dyn crate::api::Backend) -> crate::api::Call<T>,
    ) {
        let what = what.to_owned();
        self.model.update(cx, |m, cx| {
            let b = m.backend();
            let call = make(b.as_ref());
            m.act(what, call, cx).detach();
        });
    }

    /// Asks for a folder (`folder`) or a file, then hands the path on.
    fn pick_path(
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
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let picked = match rx.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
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
                    None
                }
                _ => None,
            };
            let Some(path) = picked else { return };
            let path = path.to_string_lossy().into_owned();
            let _ = this.update(cx, |this, cx| then(this, path, cx));
        })
        .detach();
    }

    /// What a page shows when its settings couldn't be read: the line and «Try again».
    fn read_failed(
        &self,
        id: &'static str,
        what: &str,
        p: &Palette,
        cx: &mut Context<Self>,
        again: fn(&mut Self, &mut Context<Self>),
    ) -> Div {
        ui::empty(theme::glyph::WARNING, what.to_owned(), p).child(
            crate::views::dialogs::btn(
                id,
                crate::views::dialogs::Btn::Ghost,
                crate::views::dialogs::Size::Sm,
                Some(theme::glyph::REFRESH),
                L("Try again", "Повторить"),
                false,
                p,
            )
            .on_click(cx.listener(move |this, _, _, cx| again(this, cx))),
        )
    }

    fn toast_info(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = text.to_owned();
        self.model
            .update(cx, |m, cx| m.toast(text, ToastTone::Info, None, None, cx));
    }

    // ---- drawing ---------------------------------------------------------------------------

    fn ensure_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(s) = &self.search {
            let want = L("Search settings…", "Поиск настроек…");
            s.update(cx, |st, cx| st.set_placeholder(want, window, cx));
            return s.clone();
        }
        let s = cx.new(|cx| {
            InputState::new(window, cx).placeholder(L("Search settings…", "Поиск настроек…"))
        });
        self._search_sub = Some(cx.subscribe_in(
            &s,
            window,
            |this, st, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    this.search_query = st.read(cx).value().to_string();
                    let q = this.search_query.trim().to_lowercase();
                    // The first setting that answers it comes into view.
                    this.find_pending = !q.is_empty();
                    if !q.is_empty() {
                        let cur = this.model.read(cx).settings_section;
                        let target = if section_matches(cur, &q) {
                            Some(cur)
                        } else {
                            let found = nav_groups()
                                .into_iter()
                                .flat_map(|(_, secs)| secs.iter().copied())
                                .chain(std::iter::once(SettingsSection::Keys))
                                .find(|s| section_matches(*s, &q));
                            if let Some(next) = found {
                                this.nav_kbd = true;
                                this.model
                                    .update(cx, |m, cx| m.open_settings(true, Some(next), cx));
                            }
                            found
                        };
                        if target == Some(SettingsSection::Network) {
                            if [
                                "tracker",
                                "announce",
                                "tier",
                                "webtorrent",
                                "i2p",
                                "sam",
                                "b32",
                                "tunnel",
                                "mixed",
                                "трекер",
                                "анонс",
                                "туннел",
                                "смешан",
                            ]
                            .iter()
                            .any(|k| q.contains(k))
                            {
                                this.net_tab = network::NetTab::TrackersI2p;
                            } else if [
                                "upnp",
                                "nat-pmp",
                                "natpmp",
                                "port",
                                "lsd",
                                "pex",
                                "encryption",
                                "router",
                                "порт",
                                "роутер",
                                "проброс",
                                "шифр",
                                "маршрут",
                            ]
                            .iter()
                            .any(|k| q.contains(k))
                            {
                                this.net_tab = network::NetTab::Intake;
                            } else if ["vpn", "adapter", "kill switch", "адаптер"]
                                .iter()
                                .any(|k| q.contains(k))
                            {
                                this.net_tab = network::NetTab::Air;
                            }
                        }
                    }
                    cx.notify();
                }
                // Enter opens the first section found.
                InputEvent::PressEnter { .. } => {
                    let q = this.search_query.trim().to_lowercase();
                    if let Some(s) = nav_groups()
                        .into_iter()
                        .flat_map(|(_, secs)| secs.iter().copied())
                        .chain(std::iter::once(SettingsSection::Keys))
                        .find(|s| section_matches(*s, &q))
                    {
                        this.find_pending = true;
                        this.go(s, window, cx);
                    }
                }
                _ => {}
            },
        ));
        self.search = Some(s.clone());
        s
    }

    /// Scrolls the page so that `hit` (laid out at the current offset) is in view, a little
    /// below the top; one already in view stays where it is.
    fn bring_into_view(&mut self, hit: gpui_kit::Bounds<gpui_kit::Pixels>) {
        let view = self.scroll.bounds();
        if view.size.height <= px(0.) {
            return;
        }
        // What a page pins over its top (Appearance's preview) hides what is under it.
        let pin = px(self.pinned_top());
        let top = view.origin.y + pin + px(8.);
        let bottom = view.origin.y + view.size.height - px(8.);
        if hit.origin.y >= top && hit.origin.y + hit.size.height <= bottom {
            return;
        }
        let off = self.scroll.offset();
        let max = self.scroll.max_offset().y.max(px(0.));
        // Where the hit is in the page, from the page's top.
        let at = hit.origin.y - view.origin.y - off.y;
        let y = (at - pin - px(56.)).max(px(0.)).min(max);
        self.scroll.set_offset(point(px(0.), -y));
    }

    /// Empties the search and leaves the caret in it, for the next try.
    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_query.clear();
        self.find_pending = false;
        if let Some(s) = self.search.clone() {
            s.update(cx, |st, cx| st.set_value("", window, cx));
            let f = s.read(cx).focus_handle(cx);
            window.focus(&f, cx);
        }
        cx.notify();
    }

    /// `.set-nav`: grouped sidebar sections with search input.
    fn nav(
        &mut self,
        section: SettingsSection,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let search_state = self.ensure_search(window, cx);
        let q = self.search_query.trim().to_lowercase();
        let groups = nav_groups();
        // The list's edge and bar are read from its last layout: its first one is drawn twice.
        if self.nav_scroll.bounds().size.height <= px(0.) {
            window.request_animation_frame();
        }

        let nav_row = |s: SettingsSection, cx: &mut Context<Self>| {
            let on = s == section;
            let (hover_bg, hover_fg) = (p.raise_2, p.text);
            let press_bg = press_shade(gpui_kit::transparent_black(), hover_bg, p);
            div()
                .id(SharedString::from(format!("set-nav-{}", s.key())))
                .relative()
                .py(px(4.5))
                .px(px(10.))
                .rounded(theme::r(8.))
                .border_1()
                .flex()
                .items_center()
                .gap(px(9.))
                .text_size(theme::fs(13.))
                .line_height(theme::fs(18.))
                .cursor_pointer()
                .map(|this| {
                    if on {
                        this.bg(p.menu)
                            .border_color(p.line_2)
                            .text_color(p.text)
                            .font_weight(FontWeight::MEDIUM)
                    } else {
                        this.border_color(gpui_kit::transparent_black())
                            .text_color(p.text_2)
                            .hover(move |st| st.bg(hover_bg).text_color(hover_fg))
                            .active(move |st| st.bg(press_bg).text_color(hover_fg))
                    }
                })
                .when(on, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(3.))
                            .top(px(7.))
                            .bottom(px(7.))
                            .w(px(2.5))
                            .rounded_full()
                            .bg(p.k),
                    )
                })
                .child(
                    div()
                        .text_color(if on { p.k } else { p.text_3 })
                        .child(theme::svg_icon_inherit(section_svg(s), 14.)),
                )
                .child(s.label())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.nav_kbd = false;
                    this.go(s, window, cx);
                }))
        };

        let mut list = div()
            .id("set-nav-scroll")
            .track_scroll(&self.nav_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(10.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .gap(px(1.));
        let keys_match = section_matches(SettingsSection::Keys, &q);
        let mut any = !q.is_empty() && keys_match;
        for (gi, (g_title, secs)) in groups.into_iter().enumerate() {
            let matching: Vec<SettingsSection> = secs
                .iter()
                .copied()
                .filter(|s| section_matches(*s, &q))
                .collect();
            if matching.is_empty() {
                continue;
            }
            any = true;
            list = list.child(
                theme::caps(g_title, p)
                    .mt(px(if gi == 0 { 2. } else { 6. }))
                    .mb(px(2.))
                    .px(px(10.)),
            );
            for s in matching {
                list = list.child(nav_row(s, cx));
            }
        }
        if !any {
            let (hover, press) = (p.raise_2, p.raise_3);
            list = list.child(
                div()
                    .px(px(10.))
                    .py(px(16.))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(8.))
                    .text_size(theme::fs(12.))
                    .text_color(p.text_3)
                    .child(L("No matching sections", "Разделы не найдены"))
                    .child(
                        div()
                            .id("set-search-none-clear")
                            .h(px(26.))
                            .px(px(8.))
                            .ml(px(-8.))
                            .rounded(theme::r(6.))
                            .flex()
                            .items_center()
                            .text_color(p.k)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .active(move |s| s.bg(press))
                            .child(L("Clear the search", "Очистить поиск"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.clear_search(window, cx)),
                            ),
                    ),
            );
        }

        let search_focused = search_state.read(cx).focus_handle(cx).is_focused(window);
        let search_box = div()
            .h(px(32.))
            .px(px(9.))
            .rounded(theme::r(8.))
            .bg(p.raise_2)
            .border_1()
            .border_color(if search_focused { p.k } else { p.line })
            .flex()
            .items_center()
            .gap(px(6.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(theme::svg_icon(
                "search",
                13.,
                if search_focused { p.k } else { p.text_3 },
            ))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&search_state)
                        .appearance(false)
                        .bordered(false)
                        .h(px(26.))
                        .px_0()
                        .text_size(theme::fs(12.5)),
                ),
            )
            .when(!q.is_empty(), |this| {
                this.child(
                    // 20 px to the eye, the box's whole height to the pointer.
                    icon_button(
                        "set-search-clear",
                        theme::icon_inherit(glyph::CANCEL, 10.),
                        20.,
                        28.,
                        5.,
                        p.text_3,
                        p.text,
                        p,
                    )
                    .tooltip(tip(L("Clear", "Очистить")))
                    .on_click(cx.listener(|this, _, window, cx| this.clear_search(window, cx))),
                )
            });

        let keys_item = nav_row(SettingsSection::Keys, cx);
        div()
            .flex_shrink_0()
            .w(px(236.))
            .h_full()
            .bg(p.bg_2)
            .border_r_1()
            .border_color(p.line)
            .flex()
            .flex_col()
            .child(
                div()
                    .px(px(16.))
                    .pt(px(14.))
                    .pb(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .font_family(theme::font_display())
                            .text_size(theme::fs(19.))
                            .line_height(theme::fs(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(L("Settings", "Настройки")),
                    )
                    .child(search_box),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(list)
                    .children(scroll_thumb(&self.nav_scroll, p.line_2)),
            )
            .when(q.is_empty() || keys_match, |this| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .px(px(10.))
                        .py(px(6.))
                        .border_t_1()
                        .border_color(p.line)
                        .child(keys_item),
                )
            })
    }

    /// Two-pane Settings Studio card (`920×640` clamped to viewport) with sticky header banner.
    #[allow(clippy::too_many_arguments)]
    fn frame(
        &mut self,
        section: SettingsSection,
        nav: Div,
        body: Div,
        at: At,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let caps = 3. * sz::CAPTION_BUTTON;
        let max_w = (window.viewport_size().width - px(2. * DIALOG_EDGE)).max(px(640.));
        let max_h = (window.viewport_size().height - px(DIALOG_TOP + DIALOG_EDGE)).max(px(360.));
        let leaving = at.leaving;
        let focus: FocusHandle = self.focus.handle.clone();
        let right_header = div()
            .flex_shrink_0()
            .px(px(26.))
            .py(px(16.))
            .border_b_1()
            .border_color(p.line)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_shrink_0()
                            .size(px(38.))
                            .rounded_full()
                            .border_1()
                            .border_color(p.line_2)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(theme::svg_icon(section_svg(section), 16., p.text)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .font_family(theme::font_display())
                                    .text_size(theme::fs(18.))
                                    .line_height(theme::fs(22.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(section.label()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .mt(px(2.))
                                    .text_size(theme::fs(12.))
                                    .text_color(p.text_2)
                                    .child(section_desc(section)),
                            ),
                    ),
            )
            .child(
                close_button("settings-close".into(), p).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.menus.close();
                        this.close(window, cx)
                    },
                )),
            );
        let right_pane = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(p.surface)
            .flex()
            .flex_col()
            .child(right_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("set-body")
                            .track_scroll(&self.scroll)
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(26.))
                            .py(px(18.))
                            .child(div().flex().flex_col().pb(px(12.)).child(body)),
                    )
                    .children(scroll_thumb(&self.scroll, p.line_2)),
            );

        // On its way out the card keeps its look but takes no keys (no focus, no actions) and,
        // under its cover, no clicks.
        let card = div().id("settings-dlg");
        let card = if leaving {
            card
        } else {
            card.track_focus(&focus)
                .on_action(cx.listener(|this, _: &crate::app::CloseTop, window, cx| {
                    if this.menus.close() {
                        cx.notify();
                        return;
                    }
                    // Esc in a text box leaves it (and saves it, as a click beside it does);
                    // the next Esc closes Settings.
                    let in_search = this
                        .search
                        .as_ref()
                        .is_some_and(|s| s.read(cx).focus_handle(cx).is_focused(window));
                    if !in_search
                        && !this.focus.handle.is_focused(window)
                        && this.focus.handle.contains_focused(window, cx)
                    {
                        window.focus(&this.focus.handle, cx);
                        cx.notify();
                        return;
                    }
                    if !this.search_query.is_empty() {
                        this.clear_search(window, cx);
                    } else {
                        this.close(window, cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &crate::app::FindTorrent, window, cx| {
                    let s = this.ensure_search(window, cx);
                    let f = s.read(cx).focus_handle(cx);
                    window.focus(&f, cx);
                }))
        };
        let card = card
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                let k = &e.keystroke;
                if k.modifiers.modified() || !this.focus.handle.is_focused(window) {
                    return;
                }
                let step: i32 = match k.key.as_str() {
                    "up" => -1,
                    "down" => 1,
                    _ => return,
                };
                let all = SettingsSection::ALL;
                let cur = this.model.read(cx).settings_section;
                let i = all.iter().position(|s| *s == cur).unwrap_or(0) as i32;
                let next = (i + step).clamp(0, all.len() as i32 - 1) as usize;
                if all[next] != cur {
                    this.nav_kbd = true;
                    this.go(all[next], window, cx);
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    // A press in a text box (it marks the press as handled) keeps its focus:
                    // only a press beside the boxes takes it back to the card.
                    if !window.default_prevented() && !this.focus.handle.is_focused(window) {
                        window.focus(&this.focus.handle, cx);
                    }
                }),
            )
            .occlude()
            .w(px(920.))
            .h(px(nav_height().max(640.)))
            .max_w(max_w)
            .max_h(max_h)
            .flex()
            .flex_row()
            .bg(p.surface)
            .border_1()
            .border_color(p.line_2)
            .rounded(theme::r(14.))
            .overflow_hidden()
            .shadow(p.shadow())
            .text_size(theme::fs(14.))
            .line_height(theme::fs(20.))
            .text_color(p.text)
            .child(nav)
            .child(right_pane)
            .when(leaving, |this| this.child(inert_cover("settings")));
        let smoke = if leaving {
            smoke_still(p)
        } else {
            smoke("settings", p)
                .child(
                    div()
                        .id("settings-out-bar")
                        .absolute()
                        .top_0()
                        .left_0()
                        .right(px(caps))
                        .h(px(sz::TITLE_BAR))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.menus.close();
                            this.close(window, cx)
                        })),
                )
                .child(
                    div()
                        .id("settings-out")
                        .absolute()
                        .top(px(sz::TITLE_BAR))
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.menus.close();
                            this.close(window, cx)
                        })),
                )
        };
        // The card and its smoke come and go as one (`dialogs::dialog` does the same).
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(smoke.opacity(at.v))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .pt(px(DIALOG_TOP))
                    .px(px(DIALOG_EDGE))
                    .pb(px(DIALOG_EDGE))
                    // Tab and Shift+Tab go round the card's boxes, never to the window under it.
                    .child(if leaving {
                        card_at(card, at).into_any_element()
                    } else {
                        let trap = gpui_kit::base::FocusTrapElement::focus_trap(
                            card,
                            "settings-dlg",
                            &focus,
                        );
                        card_at(trap, at).into_any_element()
                    }),
            )
            .into_any_element()
    }

    /// `NumberSetting`: a title, its hint (or the error) and a box with its unit.
    #[allow(clippy::too_many_arguments)]
    fn number_row(
        &mut self,
        key: Key,
        label: &str,
        hint: SharedString,
        value: Option<u32>,
        unit: &str,
        empty: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let text = value.map(|v| v.to_string()).unwrap_or_default();
        let (boxed, error) = self.input(
            key,
            Some(text),
            empty,
            false,
            Some(120.),
            32.,
            p,
            window,
            cx,
        );
        let line = match error {
            Some(e) => (SharedString::from(e), p.red),
            None => (hint, p.text_3),
        };
        // A press on the label puts the caret in its box, as a <label for> does.
        let state = self.fields.get(&key).map(|f| f.state.clone());
        ui::row(p)
            .child(ui::label(label.to_owned(), Some(line), p).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    if let Some(s) = &state {
                        cx.stop_propagation();
                        let f = s.read(cx).focus_handle(cx);
                        window.focus(&f, cx);
                    }
                },
            ))
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(boxed)
                    .child(
                        div()
                            .min_w(px(34.))
                            .text_size(theme::fs(13.))
                            .text_color(p.text_3)
                            .child(unit.to_owned()),
                    ),
            )
    }

    /// `Limit`: a speed cap, "no limit" or KB/s (1024 bytes, like every speed here) from 16 up.
    #[allow(clippy::too_many_arguments)]
    fn limit_row(
        &mut self,
        key: Key,
        label: &str,
        hint: &str,
        value: Option<u32>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        self.number_row(
            key,
            label,
            hint.to_owned().into(),
            value,
            L("KB/s", "КБ/с"),
            L("no limit", "без предела"),
            p,
            window,
            cx,
        )
    }

    /// `TextSetting`: a title, a full-width box (with buttons after it) and the hint or error.
    #[allow(clippy::too_many_arguments)]
    fn text_block(
        &mut self,
        key: Key,
        label: &str,
        hint: SharedString,
        value: Option<String>,
        placeholder: &str,
        extra: Option<AnyElement>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (boxed, error) = self.input(
            key,
            Some(value.unwrap_or_default()),
            placeholder,
            true,
            None,
            32.,
            p,
            window,
            cx,
        );
        let line = match error {
            Some(e) => ui::block_small(e, p.red),
            None => ui::block_small(hint, p.text_3),
        };
        ui::block(p)
            .child(ui::title(label.to_owned(), p))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(boxed)
                    .children(extra),
            )
            .child(line)
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _prof = crate::prof::probe("settings");
        let p = theme::colors(cx);
        let (open, section, app, snap) = {
            let m = self.model.read(cx);
            (
                m.settings_open,
                m.settings_section,
                m.app.clone(),
                m.snap.clone(),
            )
        };
        let ready = open && app.is_some() && snap.is_some();
        self.focus.sync(ready, window, cx);
        // On its way out the page stays as it was: the search box and the section are cleared
        // once it has gone.
        let Some(at) = self.presence.tick_open(ready, window, cx) else {
            if self.shown.take().is_some() {
                self.menus.close();
                self.search_query.clear();
                self.find_pending = false;
                self.nav_kbd = false;
                self.section_fade = false;
                self.look_page.forget();
                if let Some(s) = &self.search {
                    s.update(cx, |st, cx| st.set_value("", window, cx));
                }
            }
            return div().into_any_element();
        };
        if !ready {
            self.menus.close();
        } else if self.shown != Some(section) {
            let had_prev = self.shown.replace(section).is_some();
            let kbd = std::mem::take(&mut self.nav_kbd);
            if had_prev && !kbd {
                self.section_turn += 1;
                self.section_fade = true;
            } else {
                self.section_fade = false;
            }
            self.menus.close();
            self.scroll.set_offset(point(px(0.), px(0.)));
            // Where the last section's search hit was is no place in this one.
            self.find_at.set(None);
            // A section opened again starts from the saved values (React mounts it anew): a
            // box left with a refused value and its error shows the saved value again.
            for f in self.fields.values_mut() {
                f.synced = None;
                f.error = None;
            }
            self.net.forget();
            self.web.forget();
            self.i2p.forget();
            self.alerts.forget();
            self.plug.forget();
            self.dl_page.forget();
            self.look_page.forget();
            cx.defer_in(window, move |this, window, cx| {
                this.enter(section, window, cx)
            });
        }
        let (Some(app), Some(snap)) = (app, snap) else {
            return div().into_any_element();
        };
        // The search's first hit on this page, laid out in the last frame, comes into view.
        if self.find_pending
            && let Some(hit) = self.find_at.get()
        {
            self.find_pending = false;
            self.bring_into_view(hit);
        }
        self.find_at.set(None);
        ui::find_begin(
            &self.search_query.trim().to_lowercase(),
            self.find_at.clone(),
        );
        let s = &snap.settings;
        let body = match section {
            SettingsSection::General => self.general(&app, s, &p, window, cx),
            SettingsSection::Appearance => self.appearance(&app, &p, window, cx),
            SettingsSection::Layout => self.layout(&app, &p, window, cx),
            SettingsSection::Notifications => self.notifications(&app, &p, window, cx),
            SettingsSection::Downloads => self.downloads(&app, s, &p, window, cx),
            SettingsSection::Speed => self.speed(&app, s, &p, window, cx),
            SettingsSection::Connections => {
                let peers = self.peer_list(&app, &p, window, cx);
                self.connections(s, &p, window, cx).child(peers)
            }
            SettingsSection::Network => self.network(&app, &snap, &p, window, cx),
            SettingsSection::Privacy => self.privacy(s, &p, window, cx),
            SettingsSection::Search => div()
                .flex()
                .flex_col()
                .child(self.plugin_blocks(&p, window, cx))
                .child(self.indexers(&p, window, cx)),
            SettingsSection::Rss => self.rss_settings(&app, &p, window, cx),
            SettingsSection::Access => self.access(&app, &p, window, cx),
            SettingsSection::Advanced => self.advanced(&app, s, &p, window, cx),
            SettingsSection::Keys => access::keys(&p),
        };
        // A hit to bring into view is laid out in this frame: the next one scrolls to it.
        if ui::find_end() && self.find_pending {
            window.request_animation_frame();
        }
        let body = if self.section_fade && self.section_turn > 0 {
            motion::enter_fade(body, ("set-sec-in", self.section_turn), motion::HOVER)
                .into_any_element()
        } else {
            body.into_any_element()
        };
        let nav = self.nav(section, &p, window, cx);
        self.frame(section, nav, div().child(body), at, &p, window, cx)
    }
}

// ---- values and checks ---------------------------------------------------------------------

/// The saved value behind a number box.
fn number_value(key: Key, s: &EngineSettings, app: &AppSettings) -> Option<u32> {
    match key {
        Key::Up => s.upload_limit_kib,
        Key::Down => s.download_limit_kib,
        Key::SchUp => app.schedule.up_kib,
        Key::SchDown => app.schedule.down_kib,
        Key::DiskGuardMinGb => Some(app.disk_guard_min_gb),
        Key::PeersGlobal => s.peer_limit_global,
        Key::PeersDefault => s.peer_limit_default,
        Key::Seeds => s.max_active_seeds,
        Key::SeedTime => s.default_seed_time_mins,
        Key::Downloads => Some(s.max_active_downloads),
        key if limits::owns(key) => limits::value(key, s),
        key if behaviour::owns(key) => behaviour::value(key, s, app),
        _ => None,
    }
}

/// The range of a number box and what to say outside it.
fn number_spec(key: Key) -> (u32, u32, String) {
    let whole = |max: u32| match lang() {
        Lang::En => format!(
            "Enter a whole number from 1 to {}, or leave it empty for no limit.",
            fmt_num(max as u64)
        ),
        Lang::Ru => format!(
            "Целое число от 1 до {}, или пусто — без предела.",
            fmt_num(max as u64)
        ),
    };
    match key {
        Key::DiskGuardMinGb => (
            1,
            u32::MAX,
            L(
                "Enter a positive whole number of GB.",
                "Введите целое число ГБ больше нуля.",
            )
            .to_owned(),
        ),
        Key::PeersGlobal | Key::PeersDefault => (1, 100_000, whole(100_000)),
        Key::Downloads => (
            1,
            10,
            L(
                "Enter a whole number from 1 to 10.",
                "Целое число от 1 до 10.",
            )
            .to_owned(),
        ),
        Key::Seeds => (1, 10_000, whole(10_000)),
        key if limits::owns(key) => limits::spec(key),
        key if behaviour::owns(key) => behaviour::spec(key),
        Key::SeedTime => (
            1,
            525_600,
            match lang() {
                Lang::En => format!(
                    "Enter whole minutes from 1 to {} (a year), or leave it empty.",
                    fmt_num(525_600)
                ),
                Lang::Ru => format!(
                    "Целое число минут от 1 до {} (год), или пусто.",
                    fmt_num(525_600)
                ),
            },
        ),
        _ => (
            16,
            10_000_000,
            L(
                "Enter a whole number of KB/s from 16 up, or leave it empty for no limit.",
                "Целое число КБ/с от 16, или пусто — без предела.",
            )
            .to_owned(),
        ),
    }
}

/// `n.toLocaleString()`: 100,000 in English, 100 000 in Russian.
/// What a number box's text means: none (empty), a number in range, or what is wrong.
fn number_check(key: Key, t: &str) -> Result<Option<u32>, String> {
    let (min, max, bad) = number_spec(key);
    let t = t.trim();
    if t.is_empty() {
        // The queue always has a size; the rest read empty as "no limit".
        return if key == Key::Downloads {
            Err(bad)
        } else {
            Ok(None)
        };
    }
    match t.parse::<i64>() {
        Ok(n) if n >= min as i64 && n <= max as i64 => Ok(Some(n as u32)),
        _ => Err(bad),
    }
}

fn fmt_num(n: u64) -> String {
    let digits = n.to_string();
    let sep = match lang() {
        Lang::En => ",",
        Lang::Ru => "\u{a0}",
    };
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(sep);
        }
        out.push(c);
    }
    out
}

/// The text in the current language, both already made.
fn tr(en: String, ru: String) -> String {
    match lang() {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

/// A time of day, "H:MM" or "HH:MM" (00:00–23:59), as "HH:MM".
fn parse_hhmm(t: &str) -> Option<String> {
    let (h, m) = t.split_once(':')?;
    let digits = |s: &str, n: std::ops::RangeInclusive<usize>| {
        n.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
    };
    if !digits(h, 1..=2) || !digits(m, 2..=2) {
        return None;
    }
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}"))
}

/// The local API's port (1024–65535).
fn api_port(t: &str) -> Option<u16> {
    t.parse::<u16>().ok().filter(|n| *n >= 1024)
}

/// Air's port (1–65535).
fn air_port(t: &str) -> Option<u16> {
    t.trim().parse::<u16>().ok().filter(|n| *n > 0)
}

/// The DHT nodes box: `host:port` separated by commas, spaces, semicolons or lines; or what
/// is wrong with the first one that isn't.
fn dht_nodes(text: &str) -> Result<Vec<String>, String> {
    let nodes: Vec<String> = text
        .split([',', ';', ' ', '\n'])
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .collect();
    match nodes
        .iter()
        .find(|n| bolttorrent_core::behaviour::check_node(n).is_err())
    {
        Some(bad) => Err(tr(
            format!("“{bad}” is not host:port, such as router.bittorrent.com:6881."),
            format!("«{bad}» — не хост:порт, например router.bittorrent.com:6881."),
        )),
        None => Ok(nodes),
    }
}

/// `^https?://\S+$` (any case)
fn is_http_url(t: &str) -> bool {
    let lower = t.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"));
    matches!(rest, Some(r) if !r.is_empty() && !r.chars().any(char::is_whitespace))
}

/// `listCheck`: an http(s) address or a full path (`C:\`, `\\server`, `/`).
fn list_check(t: &str) -> Option<String> {
    let b = t.as_bytes();
    let drive =
        b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
    if is_http_url(t) || drive || t.starts_with("\\\\") || t.starts_with('/') {
        None
    } else {
        Some(
            L(
                "Enter an http(s):// address or the full path to a file, such as C:\\Lists\\blocklist.p2p.",
                "Нужен адрес http(s):// или полный путь к файлу, например C:\\Lists\\blocklist.p2p.",
            )
            .to_owned(),
        )
    }
}

/// SOCKS5 / SOCKS5h URL with host and port 1–65535.
fn is_socks5(t: &str) -> bool {
    bolttorrent_core::validate_proxy(t).is_ok()
}

fn proxy_check(t: &str) -> Option<String> {
    (!is_socks5(t)).then(|| {
        L(
            "Write it as socks5://host:port or socks5h://host:port, with user:password@ before the host if the proxy asks for a login.",
            "Формат: socks5://хост:порт или socks5h://хост:порт; если прокси просит вход — логин:пароль@ перед хостом.",
        )
        .to_owned()
    })
}

/// `samePath`: the same folder, whatever the case and a trailing slash.
fn same_path(a: &str, b: &str) -> bool {
    a.trim_end_matches(['\\', '/']).to_lowercase() == b.trim_end_matches(['\\', '/']).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_peer_and_eta_settings_are_found_by_search() {
        for q in ["geoip", "country", "страна", "dns", "host"] {
            assert!(section_matches(SettingsSection::Connections, q), "{q}");
        }
        for q in ["eta", "seconds", "секунд"] {
            assert!(section_matches(SettingsSection::General, q), "{q}");
        }
        for q in ["schedule", "расписание"] {
            assert!(section_matches(SettingsSection::Speed, q), "{q}");
        }
        for q in ["watch", "категории", "log", "журнал"] {
            assert!(
                section_matches(SettingsSection::Downloads, q)
                    || section_matches(SettingsSection::Advanced, q),
                "{q}"
            );
        }
    }

    #[test]
    fn legacy_section_aliases_and_nav_height() {
        for (alias, want) in [
            ("windows", SettingsSection::General),
            ("behaviour", SettingsSection::General),
            ("behavior", SettingsSection::General),
            ("folders", SettingsSection::Downloads),
            ("schedule", SettingsSection::Speed),
            ("logs", SettingsSection::Advanced),
            ("log", SettingsSection::Advanced),
        ] {
            assert_eq!(SettingsSection::parse(alias), Some(want), "{alias}");
        }
        assert!(
            nav_height() <= 640.,
            "nav_height()={} exceeded 640px card height",
            nav_height()
        );
    }

    #[test]
    fn checks_of_typed_values() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(Lang::En);
        assert_eq!(parse_hhmm("07:30").as_deref(), Some("07:30"));
        assert_eq!(parse_hhmm("7:30").as_deref(), Some("07:30"));
        assert_eq!(parse_hhmm("23:59").as_deref(), Some("23:59"));
        assert_eq!(parse_hhmm("24:00"), None);
        assert_eq!(parse_hhmm("12:60"), None);
        assert_eq!(parse_hhmm("99:99"), None);
        assert_eq!(parse_hhmm("07-30"), None);
        assert_eq!(parse_hhmm("7:5"), None);
        assert_eq!(parse_hhmm("+7:30"), None);
        assert_eq!(api_port("8080"), Some(8080));
        assert_eq!(api_port("80"), None);
        assert_eq!(air_port(" 51413 "), Some(51413));
        assert_eq!(air_port("0"), None);
        assert_eq!(air_port("70000"), None);
        assert!(dht_nodes("router.bittorrent.com:6881, dht.example.org:6881").is_ok());
        assert!(dht_nodes("").is_ok_and(|n| n.is_empty()));
        assert!(dht_nodes("router.bittorrent.com").is_err());
        assert!(list_check("https://example.org/list.p2p").is_none());
        assert!(list_check("C:\\Lists\\blocklist.p2p").is_none());
        assert!(list_check("\\\\nas\\lists\\a.p2p").is_none());
        assert!(list_check("/home/a.p2p").is_none());
        assert!(list_check("lists\\a.p2p").is_some());
        assert!(list_check("ftp://x").is_some());
        assert!(is_socks5("socks5h://127.0.0.1:1080"));
        assert!(is_socks5("SOCKS5://user:pw@proxy.lan:1080/"));
        assert!(is_socks5("socks5://[::1]:9050"));
        assert!(!is_socks5("socks5://127.0.0.1"));
        assert!(!is_socks5("socks5://127.0.0.1:0"));
        assert!(!is_socks5("socks5://127.0.0.1:70000"));
        assert!(!is_socks5("http://127.0.0.1:1080"));
        assert!(!is_socks5("socks5://a b:1080"));
        assert_eq!(fmt_num(525_600), "525,600");
        assert_eq!(fmt_num(16), "16");
        crate::i18n::set_lang(Lang::Ru);
        assert_eq!(fmt_num(100_000), "100\u{a0}000");
        crate::i18n::set_lang(Lang::En);
        assert!(same_path("D:\\Torrents\\", "d:\\torrents"));
    }
}
