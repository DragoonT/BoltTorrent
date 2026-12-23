//! Command Palette (`Ctrl+P`): instant keyboard-first launcher for actions, torrents, and
//! settings, modeled after Raycast / Linear / Zed.
//!
//! It opens with what is likely, a screenful at most: the commands run last, a few for the
//! selected torrent as it stands now, the common ones. Everything else comes when it is typed
//! for, the best answer first (`rank`), in either language, in the wrong keyboard layout, with a
//! letter wrong. A setting found opens with its row in sight.
//!
//! The lines are built when what is typed or what the window shows changes, not with every frame:
//! the arrows and the pointer only move the highlight, which there is one of.

use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};

use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Focusable as _, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent,
    ParentElement as _,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Window,
    div, point, prelude::FluentBuilder as _, px,
};

/// How well a line answers.
mod rank;

use crate::{
    api::{AfterDone, ChartSpan, Kind, SpeedMode, StateName, Torrent},
    format::{bytes, speed},
    i18n::{L, Lf, Lang, in_other, lang, count},
    layout::Tile,
    model::{AppModel, Gate, SettingsSection, ViewMode},
    model_chart::ChartAt,
    prefs::{Flow, Look},
    present::{content_glyph, state_word},
    tabs::TabId,
    theme::{self, Palette, glyph, size as sz},
    views::{
        list::{
            dht_search::can_search_dht,
            actions as row_actions,
            sort::{pauses, starts},
            menu::{RowAct, can_force, can_super_seed, force_label, playable, super_seed_label},
        },
        settings::{self, SettingsView, found::Found},
        smoke,
        update::say::Say,
    },
};

/// The most rows of Settings listed for what was typed.
const ROWS_MAX: usize = 5;

/// As many of each are listed for what was typed.
const COMMANDS_MAX: usize = 8;
const TORRENTS_MAX: usize = 6;
/// When it opens: the last ones run, and those for the selected torrent.
const RECENT_MAX: usize = 3;
const HERE_MAX: usize = 4;
/// As many of the last ones run are remembered (some are of no use at times).
const RECENT_KEPT: usize = 8;
/// So many lines a press of Page Down goes.
const PAGE: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    /// The last commands run.
    Recent,
    /// For what is selected, called by its name.
    Here,
    /// The common commands.
    Main,
    Actions,
    Torrents,
    Settings,
    /// Looking for it elsewhere.
    Web,
}

impl Group {
    /// `here`: what is selected.
    fn label(self, here: &str) -> String {
        match self {
            Group::Recent => L("Recent", "Недавнее"),
            Group::Here => here,
            Group::Main => L("Common", "Главное"),
            Group::Actions => L("Commands", "Команды"),
            Group::Torrents => L("Torrents", "Раздачи"),
            Group::Settings => L("Settings", "Настройки"),
            Group::Web => L("Search", "Поиск"),
        }
        .to_owned()
    }
}

#[derive(Clone, Debug)]
enum PaletteAction {
    Mode(Kind),
    /// The one list, from Statistics.
    List,
    /// Air and Intake into one tab, or back into two.
    ToggleMerge,
    /// Settings → Network at the switch of seeding through a VPN.
    AirSetting,
    Stats,
    /// Statistics of everything, or of one direction alone.
    StatsFlow(Flow),
    Achievements,
    /// The list «Что починить» (`views::fixes`).
    Fixes,
    /// The same list with its hidden part unfolded.
    HiddenFixes,
    AddTorrent,
    CreateTorrent,
    ToggleQuiet,
    CycleTheme,
    FreeSpace,
    /// Another language of the window.
    Speak(Lang),
    ToggleHero,
    /// The speed tile's chart shows this much time.
    Chart(ChartSpan),
    ToggleMini,
    ToggleView,
    OpenSearch,
    OpenSearchPlugins,
    OpenRss,
    /// «Remote qBittorrent» (`views::remote`).
    OpenRemote,
    OpenLogs,
    OpenSettings(Option<SettingsSection>),
    /// A row of Settings, by its id.
    OpenSetting(SettingsSection, SharedString),
    /// The open tab's torrents; all of them in the one list.
    PauseAll(Option<Kind>),
    ResumeAll(Option<Kind>),
    OpenTorrent(Kind, String),
    SetLook(Look),
    /// A panel into a window of its own, or back (`views::popout`).
    Detach(crate::layout::Panel),
    /// A change of the arrangement (`layout.rs`).
    Arrange(fn(&mut crate::layout::Layout)),
    /// The files picked in the Files tab are checked (issue #42), or that is stopped.
    CheckFiles,
    StopCheckFiles,
    /// A torrent command on the picked rows or the selected one.
    Row(RowAct),
    Events,
    Health,
    /// Looks for a newer version, or shows the news of the one that was found.
    Updates,
    /// The news of the version that runs.
    WhatsNew,
    AfterDone(AfterDone),
    /// Pauses (true) or resumes the open tab's session (`views::session_ctl`).
    Session(bool),
    Lock,
    /// Brings the torrents just removed back (`AppModel::bring_last_back`).
    BringBack,
    /// The search for torrents with these words.
    SearchFor(String),
    /// The shortcuts that work now (F1).
    Keys,
}

impl PaletteAction {
    /// What the action is called in the list of the last ones run, over restarts; None for one
    /// that is not a command (a torrent, a row of Settings), or is over once it was run.
    fn key(&self) -> Option<String> {
        match self {
            PaletteAction::Arrange(_)
            | PaletteAction::OpenTorrent(..)
            | PaletteAction::OpenSetting(..)
            | PaletteAction::BringBack
            | PaletteAction::SearchFor(_) => None,
            a => Some(format!("{a:?}")),
        }
    }
}

#[derive(Clone)]
struct PaletteItem {
    group: Group,
    svg: Option<&'static str>,
    glyph: Option<char>,
    accent: Option<Hsla>,
    title: String,
    subtitle: Option<String>,
    shortcut: Option<&'static str>,
    action: PaletteAction,
    /// What it is also known by, in both languages.
    keywords: String,
}

type Command<A> = (&'static str, String, &'static str, Option<&'static str>, A);

/// Commands that are not about one torrent: several links, the journal, after-done. `air`:
/// seeding through a VPN is on, so it has a health to look at. `say`: what there is to say of a
/// newer version.
fn more_actions(after: AfterDone, air: bool, say: &Say) -> Vec<Command<PaletteAction>> {
    let mut out: Vec<Command<PaletteAction>> = vec![
        (
            "history",
            L("Open the event log", "Открыть журнал событий").to_owned(),
            "events journal log history adapter tracker события журнал история",
            Some("Ctrl+Shift+E"),
            PaletteAction::Events,
        ),
        (
            "radio-tower",
            L("Seed through a VPN…", "Раздача через VPN…").to_owned(),
            "vpn seed air adapter kill switch settings раздача эфир адаптер впн настройки",
            None,
            PaletteAction::AirSetting,
        ),
        (
            "keyboard",
            L("Shortcuts that work here", "Клавиши, которые работают здесь").to_owned(),
            "keys keyboard shortcuts hotkeys help клавиатура клавиши сочетания горячие справка",
            Some("F1"),
            PaletteAction::Keys,
        ),
        (
            "package",
            say.menu(),
            "check update upgrade new version release проверить обновление обновления обновить новая версия",
            None,
            PaletteAction::Updates,
        ),
        (
            "newspaper",
            L("What's new in BoltTorrent", "Что нового в BoltTorrent").to_owned(),
            "news changelog changes release версия новости изменения список что изменилось",
            None,
            PaletteAction::WhatsNew,
        ),
        (
            "circle-stop",
            L("Pause the session", "Приостановить сессию").to_owned(),
            "session pause stop everything сессия пауза остановить всё",
            None,
            PaletteAction::Session(true),
        ),
        (
            "circle-play",
            L("Resume the session", "Продолжить сессию").to_owned(),
            "session resume start сессия продолжить",
            None,
            PaletteAction::Session(false),
        ),
        (
            "lock",
            L("Lock BoltTorrent", "Заблокировать BoltTorrent").to_owned(),
            "lock password блокировка пароль закрыть",
            Some("Ctrl+Alt+L"),
            PaletteAction::Lock,
        ),
    ];
    if air {
        out.push((
            "heart-pulse",
            L("Health of Air (VPN seeding)", "Здоровье Эфира (раздачи через VPN)").to_owned(),
            "health why not seeding adapter port incoming trackers vpn здоровье почему не раздаёт адаптер порт входящие трекеры",
            None,
            PaletteAction::Health,
        ));
    }
    for (v, title) in [
        (
            AfterDone::Nothing,
            L(
                "When downloads finish: do nothing",
                "Когда всё скачается: ничего не делать",
            ),
        ),
        (
            AfterDone::Sleep,
            L(
                "When downloads finish: sleep",
                "Когда всё скачается: перевести в сон",
            ),
        ),
        (
            AfterDone::Shutdown,
            L(
                "When downloads finish: shut down",
                "Когда всё скачается: выключить компьютер",
            ),
        ),
        (
            AfterDone::Quit,
            L(
                "When downloads finish: quit BoltTorrent",
                "Когда всё скачается: выйти из BoltTorrent",
            ),
        ),
    ] {
        if v != after {
            out.push((
                "power",
                title.to_owned(),
                "after done finish sleep shutdown power quit exit сон выключить после выйти выход",
                None,
                PaletteAction::AfterDone(v),
            ));
        }
    }
    out
}

/// The torrent commands the palette offers for the selection; `t` is its first torrent, `many`:
/// there are more.
pub(crate) fn selection_commands(t: &Torrent, many: bool) -> Vec<Command<RowAct>> {
    let intake = t.kind == Kind::Intake;
    let start = starts(t);
    let mut out: Vec<Command<RowAct>> = vec![
        if start {
            (
                "play",
                L("Resume", "Продолжить").to_owned(),
                "resume start continue продолжить возобновить запустить старт",
                Some("Space"),
                RowAct::Resume,
            )
        } else {
            (
                "pause",
                L("Pause", "Пауза").to_owned(),
                "pause stop пауза остановить приостановить стоп",
                Some("Space"),
                RowAct::Pause,
            )
        },
        (
            "trash",
            L("Remove…", "Убрать…").to_owned(),
            "remove delete убрать удалить стереть",
            Some("Del"),
            RowAct::Remove,
        ),
        (
            "square-pen",
            L("Category, tags, limits…", "Категория, метки, пределы…").to_owned(),
            "category tags limits edit speed options категория метки пределы лимит лимиты скорость параметры опции",
            Some("Alt+Enter"),
            RowAct::Edit,
        ),
        (
            "pencil",
            L("Rename the torrent…", "Переименовать раздачу…").to_owned(),
            "rename name title переименовать название имя",
            Some("F2"),
            RowAct::Rename,
        ),
        (
            "file-check",
            L("Check files", "Проверить файлы").to_owned(),
            "check recheck verify hash проверить",
            Some("Ctrl+Shift+R"),
            RowAct::Check,
        ),
        (
            "megaphone",
            L("Announce now", "Обновить трекеры").to_owned(),
            "announce reannounce trackers peers трекеры анонс",
            Some("Ctrl+Shift+U"),
            RowAct::Announce,
        ),
        (
            "folder-open",
            L("Open folder", "Открыть папку").to_owned(),
            "open folder explorer reveal папка",
            Some("Ctrl+E"),
            RowAct::OpenFolder,
        ),
        (
            "copy",
            L("Copy name", "Скопировать название").to_owned(),
            "copy name скопировать название",
            Some("Ctrl+C"),
            RowAct::CopyName,
        ),
        (
            "magnet",
            L("Copy magnet link", "Скопировать magnet-ссылку").to_owned(),
            "copy magnet link скопировать ссылку",
            Some("Ctrl+Shift+C"),
            RowAct::CopyMagnet,
        ),
        (
            "hash",
            L("Copy info hash", "Скопировать хеш").to_owned(),
            "copy info hash скопировать хеш",
            None,
            RowAct::CopyHash,
        ),
        (
            "message-square",
            L("Copy comment", "Скопировать комментарий").to_owned(),
            "copy comment скопировать комментарий",
            None,
            RowAct::CopyComment,
        ),
        (
            "signpost",
            L("Copy content path", "Скопировать путь к содержимому").to_owned(),
            "copy content path folder скопировать путь папка",
            None,
            RowAct::CopyPath,
        ),
        (
            "save",
            L("Save .torrent…", "Сохранить .torrent…").to_owned(),
            "save export torrent file сохранить экспорт",
            Some("Ctrl+S"),
            RowAct::SaveTorrent,
        ),
        (
            "folder-search",
            crate::views::dialogs::use_folder::label().to_owned(),
            "use existing folder files found location relocate point указать папку с файлами место найти",
            None,
            RowAct::UseFolder,
        ),
        (
            "user-plus",
            L("Add peers…", "Добавить пиров…").to_owned(),
            "add peers ip connect пиры добавить",
            None,
            RowAct::AddPeers,
        ),
        (
            "replace",
            crate::views::dialogs::replace_trackers::label().to_owned(),
            "replace tracker address http https passkey announce заменить адрес трекера",
            None,
            RowAct::ReplaceTrackers,
        ),
    ];
    if can_search_dht(t) {
        out.push((
            "atom",
            L("Search DHT now", "Искать в DHT").to_owned(),
            "search dht find peers nodes поиск пиры искать узлы",
            None,
            RowAct::SearchDht,
        ));
    }
    if intake {
        out.push((
            "folder-input",
            L("Move files…", "Перенести файлы…").to_owned(),
            "move location folder relocate перенести место папка",
            // No key of its own (Ctrl+Alt+R resumes every torrent of the tab).
            None,
            RowAct::MoveFiles,
        ));
    }
    if intake && t.found_part.is_some() {
        out.push((
            "download",
            crate::views::dialogs::use_folder::rest_label().to_owned(),
            "download rest missing found part докачать недостающее часть",
            None,
            RowAct::DownloadRest,
        ));
    }
    // As under "More" in the row menu (issue #29).
    if crate::views::list::menu::can_mark_complete(t) {
        out.push((
            "file-check",
            crate::views::mark_complete::label().to_owned(),
            "mark complete skip check hash done finished seed отметить завершённой без проверки готово раздавать",
            None,
            RowAct::MarkComplete,
        ));
    }
    // Only while it waits for its check, as in the row menu (issue #10).
    if t.in_check_line() {
        out.push((
            "scan-search",
            L("Check first", "Проверить первым").to_owned(),
            "check first queue waiting priority проверить первым очередь ждёт",
            None,
            RowAct::CheckFirst,
        ));
    }
    // For one the first command opens them.
    if many {
        out.push((
            "settings-2",
            L("Torrent options", "Параметры раздачи").to_owned(),
            "options settings torrent параметры раздачи",
            None,
            RowAct::Options,
        ));
    }
    if t.info_hash_v2.is_some() {
        out.push((
            "hash",
            L("Copy info hash v2", "Скопировать хеш v2").to_owned(),
            "copy info hash v2 bep52 скопировать хеш",
            None,
            RowAct::CopyHashV2,
        ));
    }
    if can_force(t) {
        out.push((
            "fast-forward",
            force_label(t).to_owned(),
            "force start queue вне очереди принудительно",
            Some("Ctrl+Shift+F"),
            RowAct::Force,
        ));
    }
    if can_super_seed(t) {
        out.push((
            "sprout",
            super_seed_label(t).to_owned(),
            "super seeding superseed суперсид",
            None,
            RowAct::SuperSeed,
        ));
    }
    if playable(t) {
        out.push((
            "clapperboard",
            L("Play in your player", "Смотреть в плеере").to_owned(),
            "play watch player video смотреть плеер",
            // No key of its own (Ctrl+Alt+P pauses every torrent of the tab).
            None,
            RowAct::Play,
        ));
    }
    if intake && t.queue_pos.is_some() && !t.finished {
        out.push((
            "arrow-up-to-line",
            L("Top of the queue", "Первой в очереди").to_owned(),
            "queue top first очередь первой",
            Some("Alt+Home"),
            RowAct::QueueTop,
        ));
        out.push((
            "arrow-down-to-line",
            L("Bottom of the queue", "Последней в очереди").to_owned(),
            "queue bottom last очередь последней",
            Some("Alt+End"),
            RowAct::QueueBottom,
        ));
    }
    if t.direct.is_some() {
        // A file from a link (issue #46): only what means something for it.
        out.retain(|c| super::list::menu::for_a_file(c.4));
        if super::list::sort::rests(t) {
            out.retain(|c| !matches!(c.4, RowAct::Pause | RowAct::Resume));
        }
    }
    out
}

pub struct PaletteView {
    model: Entity<AppModel>,
    focus: FocusHandle,
    back: Option<FocusHandle>,
    input: Option<Entity<InputState>>,
    query: String,
    _sub: Option<Subscription>,
    was_open: bool,
    selected: usize,
    scroll: ScrollHandle,
    /// The language of the box's placeholder.
    input_lang: Option<Lang>,
    /// Settings, whose pages are searched for rows.
    settings: Option<Entity<SettingsView>>,
    /// The rows found for `found_for` (the query and the language): looked for again when it
    /// changes, and when Settings or the engine's state does.
    found: Vec<Found>,
    found_for: Option<(String, Lang)>,
    _settings_sub: Option<Subscription>,
    /// The lines on screen, and whether something they tell of has changed since.
    items: Rc<Vec<PaletteItem>>,
    stale: bool,
    /// Every command there is, in the language they are in. A letter only chooses among them: they
    /// are made again when the window changes, not for each letter.
    commands: Option<(Lang, Rc<Vec<PaletteItem>>)>,
    /// What is selected, over its commands.
    here: String,
    /// Where the pointer was last: a list that scrolls under it picks nothing.
    pointer: Option<gpui_kit::Point<gpui_kit::Pixels>>,
    /// How often the lines were built.
    #[cfg(test)]
    pub built: usize,
    /// How often the commands were made.
    #[cfg(test)]
    pub made: usize,
}

impl PaletteView {
    /// The settings it finds the rows of.
    pub fn with_settings(mut self, of: Entity<SettingsView>, cx: &mut Context<Self>) -> Self {
        self._settings_sub = Some(cx.observe(&of, |this, _, cx| {
            if this.was_open && this.found_for.take().is_some() {
                this.stale = true;
                cx.notify();
            }
        }));
        self.settings = Some(of);
        self
    }

    /// Looks for the rows of Settings that answer the query, while a frame is drawn.
    fn find_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let q = self.query.trim().to_lowercase();
        let key = Some((q.clone(), lang()));
        if self.found_for == key {
            return;
        }
        self.found_for = key;
        self.found = match &self.settings {
            Some(s) if !q.is_empty() => s.update(cx, |s, cx| s.find_rows(&q, window, cx)),
            _ => Vec::new(),
        };
    }

    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |this, _, cx| {
            this.stale = true;
            this.commands = None;
            cx.notify();
        })
        .detach();
        Self {
            model,
            focus: cx.focus_handle(),
            back: None,
            input: None,
            query: String::new(),
            _sub: None,
            was_open: false,
            selected: 0,
            scroll: ScrollHandle::new(),
            input_lang: None,
            settings: None,
            found: Vec::new(),
            found_for: None,
            _settings_sub: None,
            items: Rc::default(),
            stale: true,
            commands: None,
            here: String::new(),
            pointer: None,
            #[cfg(test)]
            built: 0,
            #[cfg(test)]
            made: 0,
        }
    }

    fn ensure_input(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let ph = L(
            "A command, a setting or a torrent",
            "Команда, настройка или раздача",
        );
        let relabel = self.input_lang.replace(lang()) != Some(lang());
        if let Some(inp) = &self.input {
            if relabel {
                inp.update(cx, |s, cx| s.set_placeholder(ph, window, cx));
            }
            return inp.clone();
        }
        let inp = cx.new(|cx| InputState::new(window, cx).placeholder(ph));
        let sub = cx.subscribe_in(&inp, window, |this, state, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                let was = std::mem::replace(&mut this.query, state.read(cx).value().to_string());
                if was.is_empty()
                    && !this.query.is_empty()
                    && let Some(s) = &this.settings
                {
                    s.update(cx, |s, cx| s.ready_for_palette(cx));
                }
                this.selected = 0;
                this.stale = true;
                this.scroll.set_offset(point(px(0.), px(0.)));
                cx.notify();
            }
        });
        self._sub = Some(sub);
        self.input = Some(inp.clone());
        inp
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.open_palette(false, cx));
        if let Some(back) = self.back.take() {
            window.focus(&back, cx);
        }
    }

    fn execute(&mut self, action: PaletteAction, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        if let Some(key) = action.key() {
            self.model.update(cx, |m, cx| m.palette_ran(key, RECENT_KEPT, cx));
        }
        match action {
            PaletteAction::Row(act) => return row_actions::run(&self.model, act, None, cx),
            PaletteAction::AfterDone(v) => return row_actions::set_after_done(&self.model, v, cx),
            _ => {}
        }
        self.model.update(cx, |m, cx| match action {
            PaletteAction::Row(_) | PaletteAction::AfterDone(_) => {}
            PaletteAction::CheckFiles => {
                if let Some((hash, files)) = m.files_picked.clone() {
                    crate::views::check_files::start(m, hash, files, cx);
                }
            }
            PaletteAction::StopCheckFiles => {
                if let Some(h) = m.selected_torrent().map(|t| t.info_hash.clone()) {
                    let what = L("Couldn't stop the check", "Не удалось остановить проверку");
                    let call = m.backend().stop_file_check(&h);
                    m.act(what, call, cx).detach();
                }
            }
            PaletteAction::BringBack => {
                m.bring_last_back(cx);
            }
            PaletteAction::SearchFor(words) => m.search_for(words, cx),
            PaletteAction::Keys => m.open_keys(true, cx),
            PaletteAction::Events => m.open_events(cx),
            PaletteAction::Health => m.open_health(true, cx),
            PaletteAction::Updates => m.look_for_updates(cx),
            PaletteAction::WhatsNew => m.open_whats_new(cx),
            PaletteAction::Mode(k) => m.set_mode(k, cx),
            PaletteAction::List => m.close_stats(cx),
            PaletteAction::AirSetting => m.open_air_setting(cx),
            PaletteAction::ToggleMerge => m.edit_tabs(|t| t.merged = !t.merged, cx),
            PaletteAction::Stats => m.open_stats(cx),
            PaletteAction::StatsFlow(flow) => {
                m.edit_stats(|s| s.flow = flow, cx);
                m.open_stats(cx);
            }
            PaletteAction::Achievements => m.open_achievements(true, None, cx),
            PaletteAction::Fixes => m.open_fixes(true, cx),
            PaletteAction::HiddenFixes => m.open_hidden_fixes(cx),
            PaletteAction::AddTorrent => m.open_gate(
                Some(Gate {
                    kind: m.mode,
                    source: None,
                }),
                cx,
            ),
            PaletteAction::CreateTorrent => m.open_create(true, cx),
            PaletteAction::ToggleQuiet => m.toggle_quiet(cx),
            PaletteAction::CycleTheme => m.cycle_theme(cx),
            PaletteAction::FreeSpace => m.open_space(None, cx),
            PaletteAction::Speak(l) => m.set_lang(l, cx),
            PaletteAction::ToggleHero => m.toggle_hero_compact(cx),
            PaletteAction::Chart(s) => m.set_chart(ChartAt::Tile, Some(s), cx),
            PaletteAction::ToggleMini => cx.defer(super::mini::toggle),
            PaletteAction::ToggleView => {
                let next = match m.view {
                    ViewMode::Rows => ViewMode::Table,
                    ViewMode::Table => ViewMode::Rows,
                };
                m.set_view(next, cx);
            }
            PaletteAction::OpenSearch => m.open_search(true, cx),
            PaletteAction::OpenSearchPlugins => m.open_plugins(true, cx),
            PaletteAction::OpenRss => m.open_rss(true, cx),
            PaletteAction::OpenRemote => m.open_remote(true, cx),
            PaletteAction::OpenLogs => m.open_logs(true, cx),
            PaletteAction::Session(paused) => super::session_ctl::pause_in(m, paused, cx),
            PaletteAction::Lock => super::session_ctl::lock_in(m, cx),
            PaletteAction::OpenSettings(sec) => m.open_settings(true, sec, cx),
            PaletteAction::OpenSetting(sec, id) => m.open_settings_at(sec, &id, cx),
            PaletteAction::PauseAll(k) | PaletteAction::ResumeAll(k) => {
                let pause = matches!(action, PaletteAction::PauseAll(_));
                let what = row_actions::pause_what(pause);
                row_actions::batch_in(m, what, |b| b.pause_all(k, pause), None, cx);
            }
            PaletteAction::OpenTorrent(k, hash) => {
                m.set_mode(k, cx);
                *m.selected.get_mut(k) = Some(hash.clone());
                m.open_details(Some(hash), None, cx);
            }
            PaletteAction::SetLook(l) => m.set_look(l, cx),
            PaletteAction::Detach(p) => cx.defer(move |cx| super::popout::toggle(cx, p)),
            PaletteAction::Arrange(edit) => m.edit_layout(edit, cx),
        });
    }

    /// The line under the highlight or the pointer does what it says.
    fn run_line(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(action) = self.items.get(i).map(|i| i.action.clone()) {
            self.execute(action, window, cx);
        }
    }

    #[cfg(test)]
    pub fn look_for(&mut self, q: &str) {
        self.query = q.to_owned();
    }

    /// Every line as it reads for what was typed (or was not), for the tests of what the window
    /// says.
    #[cfg(test)]
    pub fn words(&self, cx: &App) -> Vec<String> {
        said(self.build_items(&self.commands(cx), &crate::theme::colors(cx), cx).0)
    }

    /// The lines on screen.
    #[cfg(test)]
    pub fn shown_titles(&self) -> Vec<String> {
        self.items.iter().map(|i| i.title.clone()).collect()
    }

    /// Every command as it reads, those too that come only when typed for.
    #[cfg(test)]
    pub fn every(&self, cx: &App) -> Vec<String> {
        said(self.commands(cx))
    }

    /// The lines under their headings.
    #[cfg(test)]
    pub fn lines(&self, cx: &App) -> Vec<(String, String)> {
        let (items, here) = self.build_items(&self.commands(cx), &crate::theme::colors(cx), cx);
        items.into_iter().map(|i| (i.group.label(&here), i.title)).collect()
    }

    /// The commands with what they are known by, for the tests.
    #[cfg(test)]
    pub fn known(&self, cx: &App) -> Vec<(String, String, String)> {
        let of = |i: PaletteItem| Some((i.action.key()?, i.title, i.keywords));
        self.commands(cx).into_iter().filter_map(of).collect()
    }

    /// Every command there is now, on the selection too, known by its name in the other language
    /// as well.
    fn commands(&self, cx: &App) -> Vec<PaletteItem> {
        let mut items = self.commands_as_said(cx);
        let others = in_other(|| self.commands_as_said(cx));
        for (item, other) in items.iter_mut().zip(others) {
            item.keywords.push(' ');
            item.keywords.push_str(&other.title);
        }
        items
    }

    fn commands_as_said(&self, cx: &App) -> Vec<PaletteItem> {
        let m = self.model.read(cx);
        let quiet_on = m
            .snap
            .as_deref()
            .is_some_and(|s| s.settings.speed_mode == SpeedMode::Quiet);
        let compact = m.hero_compact();
        let table = m.view == ViewMode::Table;
        let mode = m.mode;
        let arrangement = &m.prefs.layout;

        let mut items = Vec::new();

        // The tabs by the names the user gave them, with the key of their place in the bar.
        let tabs = m.tabs();
        let key_of = |t: TabId| -> Option<&'static str> {
            let shown = tabs.shown_as(t)?;
            ["Ctrl+1", "Ctrl+2", "Ctrl+3"]
                .get(tabs.index(shown)?)
                .copied()
        };
        let air_on = m.air_on();
        let go = |t: TabId| Lf!("Switch to {name}", "Перейти: {name}", name = tabs.name(t));
        let vpn = L("VPN seeding", "раздача через VPN");
        let go_all = go(TabId::All);
        // In the one list the two networks have no tab: the choice is what the tiles tell of.
        let (go_air, go_intake) = if tabs.merged {
            let tiles = L("Tiles", "Плитки");
            (
                format!("{tiles}{colon}{} ({vpn})", tabs.name(TabId::Air), colon = crate::i18n::colon()),
                format!("{tiles}{colon}{}", tabs.name(TabId::Intake), colon = crate::i18n::colon()),
            )
        } else {
            (format!("{} ({vpn})", go(TabId::Air)), go(TabId::Intake))
        };
        let go_stats = Lf!("Open {name}", "Открыть: {name}", name = tabs.name(TabId::Stats));
        let (air_name, intake_name) = (tabs.name(TabId::Air), tabs.name(TabId::Intake));
        let merge = if tabs.merged {
            Lf!(
                "Split into «{air_name}» and «{intake_name}»",
                "Разделить на «{air_name}» и «{intake_name}»",
            )
        } else {
            Lf!(
                "Merge «{air_name}» and «{intake_name}» into one tab",
                "Объединить «{air_name}» и «{intake_name}» в одну вкладку",
            )
        };
        let air_hay = format!("air seed upload эфир отдача {}", air_name.to_lowercase());
        let intake_hay = format!("download загрузки {}", intake_name.to_lowercase());

        // 1. Actions
        let (fixes_n, _) = super::fixes::tally(m);
        let fixes_label = Lf!(
            "What to fix: {problems}",
            "Что починить: {problems}",
            problems = super::fixes::count_text(fixes_n),
        );
        let pause_all = match m.scope() {
            None => L("Pause all", "Приостановить все").to_owned(),
            Some(k) => Lf!("Pause all: {network}", "Приостановить все: {network}", network = m.kind_name(k)),
        };
        let resume_all = match m.scope() {
            None => L("Resume all", "Продолжить все").to_owned(),
            Some(k) => Lf!("Resume all: {network}", "Продолжить все: {network}", network = m.kind_name(k)),
        };
        // A tab a network has its key; what the tiles tell of has none.
        let net_key = |t: TabId| if tabs.merged { None } else { key_of(t) };
        let mut action_defs: Vec<(&str, &str, &str, Option<&'static str>, PaletteAction)> = vec![
            (
                TabId::All.icon(),
                &go_all,
                "list torrents downloads seeds список торренты загрузки раздачи",
                key_of(TabId::All),
                PaletteAction::List,
            ),
            (
                "radio-tower",
                &go_air,
                &air_hay,
                net_key(TabId::Air),
                PaletteAction::Mode(Kind::Air),
            ),
            (
                "inbox",
                &go_intake,
                &intake_hay,
                net_key(TabId::Intake),
                PaletteAction::Mode(Kind::Intake),
            ),
            (
                "chart-column",
                &go_stats,
                "stats statistics traffic статистика трафик",
                key_of(TabId::Stats),
                PaletteAction::Stats,
            ),
            (
                "chart-column",
                L(
                    "Statistics: only what was sent",
                    "Статистика: только отдача",
                ),
                "stats statistics sent upload only статистика отдача отдано раздача только",
                None,
                PaletteAction::StatsFlow(Flow::Up),
            ),
            (
                "chart-column",
                L(
                    "Statistics: only what was received",
                    "Статистика: только загрузка",
                ),
                "stats statistics received download only статистика загрузка скачано только",
                None,
                PaletteAction::StatsFlow(Flow::Down),
            ),
            (
                "chart-column",
                L(
                    "Statistics: sent and received",
                    "Статистика: отдача и загрузка вместе",
                ),
                "stats statistics all both everything статистика всё вместе отдача загрузка",
                None,
                PaletteAction::StatsFlow(Flow::All),
            ),
            (
                "columns-3",
                &merge,
                "merge split tabs together объединить разделить вкладки вместе",
                None,
                PaletteAction::ToggleMerge,
            ),
            (
                "trophy",
                L("Open awards", "Открыть награды"),
                "awards achievements badges trophies награды достижения значки",
                None,
                PaletteAction::Achievements,
            ),
            (
                "plus",
                L("Add torrent or link…", "Добавить торрент или ссылку…"),
                "add torrent magnet open file links several paste скачать файл магнет magnet несколько вставить",
                Some("Ctrl+O"),
                PaletteAction::AddTorrent,
            ),
            (
                "file-plus",
                L("Share a folder or file…", "Поделиться папкой или файлом…"),
                "share send friend create make new torrent поделиться отправить другу раздать создать сделать торрент",
                Some("Ctrl+Shift+N"),
                PaletteAction::CreateTorrent,
            ),
            (
                if quiet_on { "rocket" } else { "feather" },
                if quiet_on {
                    L("Turn off Quiet mode", "Выключить тихий режим")
                } else {
                    L("Turn on Quiet mode", "Включить тихий режим")
                },
                "quiet full speed cap тихий полная скорость",
                Some("Ctrl+Shift+Q"),
                PaletteAction::ToggleQuiet,
            ),
            (
                "sun-moon",
                L(
                    "Cycle theme (System / Dark / Light)",
                    "Сменить тему (Система / Тёмная / Светлая)",
                ),
                "theme dark light system тема тёмная светлая",
                Some("Ctrl+Shift+T"),
                PaletteAction::CycleTheme,
            ),
            (
                "hard-drive",
                L("Free up space…", "Освободить место…"),
                "disk full space free delete finished диск место свободно удалить скачанное",
                None,
                PaletteAction::FreeSpace,
            ),
            (
                "picture-in-picture-2",
                L("Mini window", "Мини-окно"),
                "mini window мини-окно",
                Some("Ctrl+Shift+M"),
                PaletteAction::ToggleMini,
            ),
            (
                "external-link",
                if super::popout::is_open(cx, crate::layout::Panel::Stats) {
                    L(
                        "Statistics back into the main window",
                        "Вернуть статистику в главное окно",
                    )
                } else {
                    L(
                        "Statistics in a separate window",
                        "Статистика в отдельном окне",
                    )
                },
                "window detach pop out separate stats окно отдельное открепить статистика",
                None,
                PaletteAction::Detach(crate::layout::Panel::Stats),
            ),
            (
                "external-link",
                if super::popout::is_open(cx, crate::layout::Panel::Details) {
                    L(
                        "Details back into the main window",
                        "Вернуть подробности в главное окно",
                    )
                } else {
                    L(
                        "Details in a separate window",
                        "Подробности в отдельном окне",
                    )
                },
                "window detach pop out separate details окно отдельное открепить подробности",
                None,
                PaletteAction::Detach(crate::layout::Panel::Details),
            ),
            if arrangement.classic.pane == crate::layout::PaneDock::Right {
                (
                    "panel-bottom",
                    L(
                        "Classic: details pane under the table",
                        "Классика: подробности под таблицей",
                    ),
                    "layout pane dock bottom раскладка панель снизу",
                    None,
                    PaletteAction::Arrange(|l| l.classic.pane = crate::layout::PaneDock::Bottom),
                )
            } else {
                (
                    "panel-right",
                    L(
                        "Classic: details pane beside the table",
                        "Классика: подробности справа от таблицы",
                    ),
                    "layout pane dock right раскладка панель справа",
                    None,
                    PaletteAction::Arrange(|l| l.classic.pane = crate::layout::PaneDock::Right),
                )
            },
            if arrangement.tablo.inspector == crate::layout::InspectorDock::Left {
                (
                    "panel-right",
                    L("Tablo: inspector on the right", "Табло: инспектор справа"),
                    "layout inspector side right раскладка инспектор справа",
                    None,
                    PaletteAction::Arrange(|l| {
                        l.tablo.inspector = crate::layout::InspectorDock::Right
                    }),
                )
            } else {
                (
                    "panel-left",
                    L("Tablo: inspector on the left", "Табло: инспектор слева"),
                    "layout inspector side left раскладка инспектор слева",
                    None,
                    PaletteAction::Arrange(|l| {
                        l.tablo.inspector = crate::layout::InspectorDock::Left
                    }),
                )
            },
            (
                "layout-dashboard",
                if arrangement.tablo.hero {
                    L("Tablo: hide the row of tiles", "Табло: скрыть ряд плиток")
                } else {
                    L("Tablo: show the row of tiles", "Табло: показать ряд плиток")
                },
                "layout tiles hero row раскладка плитки ряд",
                None,
                PaletteAction::Arrange(|l| l.tablo.hero = !l.tablo.hero),
            ),
            (
                "layout-grid",
                L("Look: Tablo", "Вид: Табло"),
                "look layout tablo dashboard вид раскладка табло",
                None,
                PaletteAction::SetLook(Look::Tablo),
            ),
            (
                "table-2",
                L("Look: Classic", "Вид: Классика"),
                "look layout classic table qbittorrent вид раскладка классика таблица",
                None,
                PaletteAction::SetLook(Look::Classic),
            ),
            (
                if compact {
                    "chevrons-down"
                } else {
                    "chevrons-up"
                },
                if compact {
                    L("Unfold the tiles", "Развернуть плитки")
                } else {
                    L("Fold the tiles into one line", "Свернуть плитки в одну строку")
                },
                "chart hero tiles collapse expand compact график плитки свернуть развернуть компактно",
                Some("Ctrl+H"),
                PaletteAction::ToggleHero,
            ),
            (
                if table { "rows" } else { "table-2" },
                if table {
                    L(
                        "Switch list to Card rows view",
                        "Переключить список в карточки",
                    )
                } else {
                    L("Switch list to Table view", "Переключить список в таблицу")
                },
                "view rows table list вид таблица строки карточки",
                None,
                PaletteAction::ToggleView,
            ),
            (
                "telescope",
                L("Find torrents…", "Найти торрент…"),
                "search for torrents tracker indexer plugin поиск торрентов трекер плагин индексатор",
                Some("Ctrl+K"),
                PaletteAction::OpenSearch,
            ),
            (
                "puzzle",
                L("Where to search…", "Где искать…"),
                "search plugins python nova engines install update sources jackett prowlarr поиск плагины питон установить обновить источники сайты",
                None,
                PaletteAction::OpenSearchPlugins,
            ),
            (
                "rss",
                L("Open RSS feeds & auto-rules", "Открыть RSS-ленты и правила"),
                "rss feed auto rule лента",
                Some("Ctrl+R"),
                PaletteAction::OpenRss,
            ),
            (
                "satellite-dish",
                L(
                    "Remote qBittorrent: a server, NAS or seedbox…",
                    "Удалённый qBittorrent: сервер, NAS или сидбокс…",
                ),
                "remote qbittorrent server nas seedbox web ui connect удалённый сервер сидбокс подключиться",
                None,
                PaletteAction::OpenRemote,
            ),
            (
                "scroll-text",
                L("Open the technical log", "Открыть технический журнал"),
                "app program log debug errors журнал программы лог",
                Some("Ctrl+L"),
                PaletteAction::OpenLogs,
            ),
            (
                "settings",
                L("Open Settings", "Открыть настройки"),
                "settings preferences options настройки параметры",
                Some("Ctrl+,"),
                PaletteAction::OpenSettings(None),
            ),
            (
                "pause",
                &pause_all,
                "pause stop all пауза поставить на паузу всё остановить",
                Some("Ctrl+Alt+P"),
                PaletteAction::PauseAll(m.scope()),
            ),
            (
                "play",
                &resume_all,
                "resume start all продолжить возобновить запустить всё",
                Some("Ctrl+Alt+R"),
                PaletteAction::ResumeAll(m.scope()),
            ),
        ];

        // Only while there is something to mend, and then first.
        if fixes_n > 0 {
            action_defs.insert(
                0,
                (
                    "triangle-alert",
                    &fixes_label,
                    "errors problems fix trouble ошибки проблемы починить неполадки",
                    None,
                    PaletteAction::Fixes,
                ),
            );
        }
        let hidden_n = super::fixes::hidden(m).len();
        let hidden_label = super::fixes::hidden_text(hidden_n);
        if hidden_n > 0 {
            action_defs.push((
                "eye-off",
                &hidden_label,
                "hidden errors problems show скрытые ошибки проблемы неполадки показать вернуть",
                None,
                PaletteAction::HiddenFixes,
            ));
        }
        // The tiles and the rows are Tablo's: in Classic these would do nothing.
        let classic = m.look() == Look::Classic;
        for (svg, title, kw, sc, action) in action_defs {
            let tablo_only =
                matches!(action, PaletteAction::ToggleHero | PaletteAction::ToggleView);
            if classic && tablo_only {
                continue;
            }
            // One network has nothing to choose, to split or to join; the one list has no tab
            // of each network, and its tiles are Tablo's.
            let there = match action {
                PaletteAction::List => tabs.merged,
                PaletteAction::Mode(_) => air_on && !(classic && tabs.merged),
                PaletteAction::ToggleMerge => air_on,
                _ => true,
            };
            if !there {
                continue;
            }
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some(svg),
                glyph: None,
                accent: None,
                title: title.to_owned(),
                subtitle: None,
                shortcut: sc,
                action,
                keywords: kw.to_owned(),
            });
        }
        // The language's name is beside the command, not in it: «port» asks for a setting before
        // «Português».
        for l in Lang::all().into_iter().filter(|l| *l != lang()) {
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some("languages"),
                glyph: None,
                accent: None,
                title: L("Switch language", "Переключить язык").to_owned(),
                subtitle: Some(l.name().to_owned()),
                shortcut: None,
                action: PaletteAction::Speak(l),
                keywords: format!("{} {} translation перевод", l.name(), l.as_str()),
            });
        }
        // The spans of the speed tile's chart, where the tile is drawn; six more lines only for
        // who looks for them.
        let chart = !classic
            && !compact
            && arrangement.tablo.hero
            && arrangement.tablo.tiles_of(mode).contains(&Tile::Speed);
        for span in ChartSpan::ALL.into_iter().filter(|_| chart) {
            let title = AppModel::chart_command(span);
            let kw = "speed chart graph time range period span history график скорость история \
                      время период отрезок 30 минут 3 часа 12 часов 24 сутки день неделя месяц";
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some("chart-column"),
                glyph: None,
                accent: None,
                title,
                subtitle: (span == m.chart_span())
                    .then(|| L("shown now", "показан сейчас").to_owned()),
                shortcut: None,
                action: PaletteAction::Chart(span),
                keywords: kw.to_owned(),
            });
        }
        let after = m.app.as_ref().map_or(AfterDone::Nothing, |a| a.after_done);
        let say = m.update_say();
        for (svg, title, kw, sc, action) in more_actions(after, air_on, &say) {
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some(svg),
                glyph: None,
                accent: None,
                title,
                subtitle: None,
                shortcut: sc,
                action,
                keywords: kw.to_owned(),
            });
        }
        if let Some(gone) = m.last_gone(cx) {
            let names: Vec<String> = gone.of.iter().map(|(_, n)| n.clone()).collect();
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some("undo-2"),
                glyph: None,
                accent: None,
                title: match names.as_slice() {
                    [_] => L("Bring back the removed torrent", "Вернуть убранную раздачу"),
                    _ => L("Bring back the removed torrents", "Вернуть убранные раздачи"),
                }
                .to_owned(),
                subtitle: Some(match names.as_slice() {
                    [one] => one.clone(),
                    many => torrents(many.len()),
                }),
                shortcut: Some("Ctrl+Z"),
                action: PaletteAction::BringBack,
                keywords: "undo remove restore bring back removed torrents отменить удаление \
                           вернуть восстановить убранную убранные раздачи"
                    .to_owned(),
            });
        }

        // Files picked in the Files tab, and a check of them under way.
        let shown = m.selected_torrent();
        let picked = shown.and_then(|t| {
            let (hash, files) = m.files_picked.as_ref().filter(|(h, _)| *h == t.info_hash)?;
            let can = crate::views::check_files::can_check(t) && !hash.is_empty();
            can.then(|| match files.as_slice() {
                [(_, name)] => (crate::views::check_files::label(1, false), name.clone()),
                many => (crate::views::check_files::label(many.len(), false), t.name.clone()),
            })
        });
        if let Some((title, of)) = picked {
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some("scan-search"),
                glyph: None,
                accent: None,
                title,
                subtitle: Some(of),
                shortcut: None,
                action: PaletteAction::CheckFiles,
                keywords: "check chosen picked files verify hash проверить выбранные файлы хеш"
                    .to_owned(),
            });
        }
        if let Some(t) = shown.filter(|t| t.file_check.is_some()) {
            items.push(PaletteItem {
                group: Group::Actions,
                svg: Some("scan-search"),
                glyph: None,
                accent: None,
                title: crate::views::check_files::stop_label().to_owned(),
                subtitle: Some(t.name.clone()),
                shortcut: None,
                action: PaletteAction::StopCheckFiles,
                keywords: "stop check files остановить проверку файлов".to_owned(),
            });
        }

        // Commands on the selection, named after it.
        let targets = row_actions::targets(m, None);
        if let Some(first) = targets.first() {
            let subtitle = if targets.len() == 1 {
                first.name.clone()
            } else {
                torrents(targets.len())
            };
            for (svg, title, kw, sc, act) in selection_commands(first, targets.len() > 1) {
                items.push(PaletteItem {
                    group: Group::Actions,
                    svg: Some(svg),
                    glyph: None,
                    accent: None,
                    title,
                    subtitle: Some(subtitle.clone()),
                    shortcut: sc,
                    action: PaletteAction::Row(act),
                    keywords: kw.to_owned(),
                });
            }
        }
        items
    }

    /// The lines for what is typed among `all` commands and the rest, and what is selected.
    fn build_items(&self, all: &[PaletteItem], p: &Palette, cx: &App) -> (Vec<PaletteItem>, String) {
        let here = {
            let of = row_actions::targets(self.model.read(cx), None);
            match of.as_slice() {
                [] => String::new(),
                [one] => one.name.clone(),
                many => torrents(many.len()),
            }
        };
        let items = if self.query.trim().is_empty() {
            self.likely(all.to_vec(), cx)
        } else {
            self.answers(all, p, cx)
        };
        (items, here)
    }

    /// What it opens with: the last commands run, those that fit the selected torrent as it is
    /// now, the common ones. None is there twice.
    fn likely(&self, mut all: Vec<PaletteItem>, cx: &App) -> Vec<PaletteItem> {
        let m = self.model.read(cx);
        let mut take = |group: Group, of: &dyn Fn(&PaletteAction) -> bool| {
            let i = all.iter().position(|i| of(&i.action))?;
            let mut item = all.remove(i);
            item.group = group;
            if group == Group::Here {
                // The heading says whose it is.
                item.subtitle = None;
            }
            Some(item)
        };
        let targets = row_actions::targets(m, None);
        let mut here = Vec::new();
        if let Some(first) = targets.first() {
            let start = targets.iter().all(starts);
            let wanted = [
                Some(if start { RowAct::Resume } else { RowAct::Pause }),
                (targets.len() == 1 && playable(first)).then_some(RowAct::Play),
                Some(RowAct::OpenFolder),
                (targets.len() > 1).then_some(RowAct::Edit),
                (first.state == StateName::Error).then_some(RowAct::Check),
                Some(RowAct::Remove),
            ];
            for act in wanted.into_iter().flatten().take(HERE_MAX) {
                here.extend(take(Group::Here, &|a| matches!(a, PaletteAction::Row(r) if *r == act)));
            }
        }
        // Whether anything runs says which of the two «all» commands is of use.
        let runs = m.snap.as_deref().is_some_and(|s| {
            s.torrents.iter().any(|t| m.scope().is_none_or(|k| t.kind == k) && pauses(t))
        });
        let common: [&dyn Fn(&PaletteAction) -> bool; 7] = [
            &|a| matches!(a, PaletteAction::BringBack),
            &|a| matches!(a, PaletteAction::Fixes),
            &|a| matches!(a, PaletteAction::AddTorrent),
            &|a| matches!(a, PaletteAction::OpenSearch),
            &|a| match a {
                PaletteAction::PauseAll(_) => runs,
                PaletteAction::ResumeAll(_) => !runs,
                _ => false,
            },
            &|a| matches!(a, PaletteAction::ToggleQuiet),
            &|a| matches!(a, PaletteAction::OpenSettings(None)),
        ];
        let main: Vec<PaletteItem> = common.iter().filter_map(|of| take(Group::Main, of)).collect();
        // The recent ones come from what is left: those below are in sight anyway.
        let recent: Vec<PaletteItem> = (m.prefs.palette_recent.iter())
            .filter_map(|key| take(Group::Recent, &|a| a.key().as_ref() == Some(key)))
            .take(RECENT_MAX)
            .collect();
        recent.into_iter().chain(here).chain(main).collect()
    }

    /// What answers the words typed, the best group first.
    fn answers(&self, all: &[PaletteItem], p: &Palette, cx: &App) -> Vec<PaletteItem> {
        let m = self.model.read(cx);
        let recent = |a: &PaletteAction| {
            let key = a.key();
            let at = m.prefs.palette_recent.iter().position(|k| Some(k) == key.as_ref());
            at.unwrap_or(usize::MAX)
        };
        let all_torrents = m.snap.as_deref().map_or(&[][..], |s| &s.torrents);
        let mut commands: Vec<(u32, PaletteItem)> = Vec::new();
        let mut names: Vec<(u32, &Torrent)> = Vec::new();
        // The words as something answered them: «gjhn» is looked for on the web as «порт».
        let mut read_as = rank::readings(self.query.trim())
            .into_iter()
            .find(|t| self.found.iter().any(|f| t.score(&f.title, "").is_some()))
            .map(|t| t.text());
        let settings_say_it = self.found.iter().any(|f| !f.partly);
        for typed in rank::readings(self.query.trim()) {
            // A letter is forgiven only when nothing at all is called as typed.
            if typed.forgives() && settings_say_it {
                break;
            }
            commands = all
                .iter()
                .filter_map(|i| Some((typed.command(&i.title, &i.keywords)?, i.clone())))
                .collect();
            names = all_torrents
                .iter()
                .filter_map(|t| {
                    let of = typed.score(&t.name, "");
                    let by_tag = || t.tags.iter().filter_map(|tag| typed.score("", tag)).max();
                    Some((of.or_else(by_tag)?, t))
                })
                .collect();
            if names.is_empty() && !typed.forgives() {
                names = all_torrents.iter().filter(|t| typed.inside(&t.name)).map(|t| (30, t)).collect();
            }
            if !commands.is_empty() || !names.is_empty() {
                read_as = Some(typed.text());
                break;
            }
        }
        // Nothing holds every word: what holds the most of them, a command or a name.
        let whole = !commands.is_empty() || !names.is_empty();
        if !whole && !settings_say_it {
            for typed in rank::readings(self.query.trim()) {
                let some_c: Vec<_> =
                    all.iter().filter_map(|i| Some((typed.part(&i.title, &i.keywords)?, i))).collect();
                let some_n: Vec<_> =
                    all_torrents.iter().filter_map(|t| Some((typed.part(&t.name, "")?, t))).collect();
                let counts = some_c.iter().map(|(n, _)| n.0).chain(some_n.iter().map(|(n, _)| n.0));
                let Some(most) = counts.max() else { continue };
                commands = some_c
                    .into_iter()
                    .filter(|(n, _)| n.0 == most)
                    .map(|((_, score), i)| (score, i.clone()))
                    .collect();
                names = some_n.into_iter().filter(|(n, _)| n.0 == most).map(|((_, s), t)| (s, t)).collect();
                break;
            }
        }
        commands.sort_by_key(|(score, i)| (std::cmp::Reverse(*score), recent(&i.action)));
        commands.truncate(COMMANDS_MAX);
        let by = |(score, t): &(u32, &Torrent)| {
            let active = (t.up_bps + t.down_bps) > 0 || t.state == StateName::Downloading;
            (std::cmp::Reverse(*score), !active, t.kind != m.mode)
        };
        // Of thousands only the first few are put in their order.
        if names.len() > TORRENTS_MAX {
            names.select_nth_unstable_by_key(TORRENTS_MAX - 1, by);
            names.truncate(TORRENTS_MAX);
        }
        names.sort_by(|a, b| by(a).cmp(&by(b)).then_with(|| a.1.name.cmp(&b.1.name)));

        // Settings: its own search has put them in order; how well the best one answers says
        // where the group stands. A command called the same comes first: it does the thing.
        let place = |s: SettingsSection| Lf!("Settings → {page}", "Настройки → {page}", page = s.label());
        let score = |title: &str| {
            let best = rank::readings(self.query.trim()).iter().find_map(|t| t.score(title, ""));
            best.map_or(50, |s| s.min(100)).saturating_sub(12)
        };
        let mut settings: Vec<(u32, PaletteItem)> = Vec::new();
        // Rows that hold only a part of it give way to what holds all, and are few beside a
        // command or a name that holds as little.
        let rows = match (settings_say_it, commands.is_empty() && names.is_empty()) {
            (true, _) | (_, true) => ROWS_MAX,
            _ if whole => 0,
            _ => 2,
        };
        for f in self.found.iter().take(rows) {
            settings.push((
                score(&f.title),
                PaletteItem {
                    group: Group::Settings,
                    svg: Some(settings::section_svg(f.section)),
                    glyph: None,
                    accent: None,
                    title: f.title.to_string(),
                    subtitle: Some(place(f.section)),
                    shortcut: None,
                    action: PaletteAction::OpenSetting(f.section, f.id.clone()),
                    keywords: String::new(),
                },
            ));
        }
        for s in settings::find_pages(self.query.trim()) {
            // A page whose rows are listed is reached through them.
            let named = score(s.label()) > 60;
            if named || !self.found.iter().any(|f| f.section == s) {
                let item = PaletteItem {
                    group: Group::Settings,
                    svg: Some(settings::section_svg(s)),
                    glyph: None,
                    accent: None,
                    title: place(s),
                    subtitle: None,
                    shortcut: None,
                    action: PaletteAction::OpenSettings(Some(s)),
                    keywords: String::new(),
                };
                let at = if named { 0 } else { settings.len() };
                settings.insert(at, (score(s.label()), item));
            }
        }
        settings.truncate(ROWS_MAX + 2);

        let best = |scores: &mut dyn Iterator<Item = u32>| scores.max().unwrap_or(0);
        let mut groups: Vec<(u32, Vec<PaletteItem>)> = vec![
            (
                best(&mut commands.iter().map(|c| c.0)),
                commands.into_iter().map(|(_, i)| i).collect(),
            ),
            (
                best(&mut names.iter().map(|n| n.0)),
                names.into_iter().map(|(_, t)| torrent_line(t, p)).collect(),
            ),
            (
                best(&mut settings.iter().map(|s| s.0)),
                settings.into_iter().map(|(_, i)| i).collect(),
            ),
        ];
        groups.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        let mut items: Vec<PaletteItem> = groups.into_iter().flat_map(|(_, i)| i).collect();
        let words = read_as.unwrap_or_else(|| self.query.trim().to_owned());
        if words.chars().count() > 1 {
            items.push(PaletteItem {
                group: Group::Web,
                svg: Some("telescope"),
                glyph: None,
                accent: None,
                title: Lf!("Look for “{words}” on the web", "Искать «{words}» в интернете"),
                subtitle: None,
                shortcut: None,
                action: PaletteAction::SearchFor(words),
                keywords: String::new(),
            });
        }
        items
    }
}

#[cfg(test)]
fn said(items: Vec<PaletteItem>) -> Vec<String> {
    let of = |i: PaletteItem| format!("{} · {}", i.title, i.subtitle.unwrap_or_default());
    items.into_iter().map(of).collect()
}

/// «5 раздач».
fn torrents(n: usize) -> String {
    count(n as u64, ["torrent", "torrents"], ["раздача", "раздачи", "раздач"])
}

/// A torrent among the answers.
fn torrent_line(t: &Torrent, p: &Palette) -> PaletteItem {
    let (k_color, _) = p.accent(t.kind);
    let through = match t.kind {
        Kind::Air => format!("{} · ", L("VPN seeding", "раздача через VPN")),
        Kind::Intake => String::new(),
    };
    let sp = if t.down_bps > 0 {
        format!("↓ {}", speed(t.down_bps))
    } else if t.up_bps > 0 {
        format!("↑ {}", speed(t.up_bps))
    } else {
        state_word(t).to_owned()
    };
    PaletteItem {
        group: Group::Torrents,
        svg: None,
        glyph: Some(content_glyph(t.content)),
        accent: Some(k_color),
        title: t.name.clone(),
        subtitle: Some(format!("{through}{} · {sp}", bytes(t.total_bytes))),
        shortcut: None,
        action: PaletteAction::OpenTorrent(t.kind, t.info_hash.clone()),
        keywords: String::new(),
    }
}

impl gpui_kit::Render for PaletteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.model.read(cx).palette_open;
        let inp = self.ensure_input(window, cx);
        if open && !self.was_open {
            self.back = window.focused(cx);
            self.query.clear();
            self.selected = 0;
            self.stale = true;
            self.pointer = Some(window.mouse_position());
            self.scroll.set_offset(point(px(0.), px(0.)));
            inp.update(cx, |s, cx| s.set_value("", window, cx));
            let fh = inp.focus_handle(cx);
            window.focus(&fh, cx);
            self.commands = None;
        } else if !open
            && self.was_open
            && let Some(back) = self.back.take()
        {
            window.focus(&back, cx);
        }
        self.was_open = open;

        if !open {
            return div().into_any_element();
        }

        let p = theme::colors(cx);
        self.find_rows(window, cx);
        if std::mem::take(&mut self.stale) {
            // The highlight stays on its line when what is around it changes.
            let on = self.items.get(self.selected).map(|i| format!("{:?}", i.action));
            let all = match self.commands.take().filter(|c| c.0 == lang()) {
                Some((_, all)) => all,
                None => {
                    #[cfg(test)]
                    {
                        self.made += 1;
                    }
                    Rc::new(self.commands(cx))
                }
            };
            self.commands = Some((lang(), all.clone()));
            let (items, here) = self.build_items(&all, &p, cx);
            #[cfg(test)]
            {
                self.built += 1;
            }
            let again = |i: &PaletteItem| Some(format!("{:?}", i.action)) == on;
            if self.selected > 0
                && let Some(at) = items.iter().position(again)
            {
                self.selected = at;
            }
            (self.items, self.here) = (Rc::new(items), here);
        }
        let items = self.items.clone();
        let found = items.len();
        self.selected = self.selected.min(found.saturating_sub(1));
        let selected_idx = self.selected;

        let search_row = div()
            .px(px(16.))
            .py(px(12.))
            .border_b_1()
            .border_color(p.line)
            .flex()
            .items_center()
            .gap(px(10.))
            .child(theme::svg_icon("search", 16., p.k))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&inp)
                        .appearance(false)
                        .bordered(false)
                        .h(px(28.))
                        .px_0()
                        .text_size(theme::fs(15.)),
                ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(theme::r(5.))
                    .bg(p.raise_2)
                    .border_1()
                    .border_color(p.line)
                    .font_family(theme::font_mono())
                    .text_size(theme::fs(10.))
                    .text_color(p.text_3)
                    .child("Esc"),
            );

        let mut list = div()
            .id("palette-list")
            .track_scroll(&self.scroll)
            // The box stands 80 px from the top; its head takes some 60 more.
            .max_h((crate::chrome::room(window).height - px(80. + 60. + 16.)).min(px(540.)))
            .overflow_y_scroll()
            .p(px(8.))
            .flex()
            .flex_col()
            .gap(px(1.));

        // Where each item sits among the list's children (group titles come between them), for
        // the arrow keys to scroll the right row into view.
        let mut child_ix: Vec<usize> = Vec::with_capacity(found);
        if items.is_empty() {
            list = list.child(
                div()
                    .py(px(36.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .text_color(p.text_3)
                    .child(theme::svg_icon("search", 20., p.text_3))
                    .child(
                        div()
                            .text_size(theme::fs(13.))
                            .text_color(p.text_2)
                            .child(L("Nothing found", "Ничего не нашлось")),
                    ),
            );
        } else {
            let mut last_group: Option<Group> = None;
            let press_bg = p.raise_3;
            let mut children = 0;
            for (idx, item) in items.iter().enumerate() {
                if last_group != Some(item.group) {
                    last_group = Some(item.group);
                    children += 1;
                    list = list.child(
                        div()
                            .mt(px(if idx == 0 { 2. } else { 8. }))
                            .mb(px(2.))
                            .px(px(10.))
                            .truncate()
                            .text_size(theme::fs(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_3)
                            .child(item.group.label(&self.here)),
                    );
                }
                child_ix.push(children);
                children += 1;
                let active = idx == selected_idx;
                let color = match item.accent {
                    Some(c) => c,
                    None if active => p.text,
                    None => p.text_2,
                };
                // The chosen line's icon is solid.
                let icon_el = match item.svg {
                    Some(svg) => theme::svg_icon_as(svg, 16., color, active),
                    None => {
                        theme::icon_as(item.glyph.unwrap_or(glyph::DOCUMENT), 16., color, active)
                    }
                };
                list = list.child(
                    div()
                        .id(SharedString::from(format!("pal-item-{idx}")))
                        .debug_selector(move || format!("pal-item-{idx}"))
                        .relative()
                        .flex_shrink_0()
                        .h(theme::fs(13.) * 2.6)
                        .px(px(10.))
                        .rounded(theme::r(8.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .cursor_pointer()
                        .when(active, |d| {
                            d.bg(if p.dark { p.raise_2 } else { p.menu }).child(
                                div()
                                    .absolute()
                                    .left(px(3.))
                                    .top(px(8.))
                                    .bottom(px(8.))
                                    .w(px(2.5))
                                    .rounded_full()
                                    .bg(p.k),
                            )
                        })
                        .active(move |s| s.bg(press_bg))
                        // One highlight: the pointer takes it along when it moves, and leaves it
                        // to the keys when it stands still.
                        .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                            if this.pointer.replace(e.position) != Some(e.position)
                                && this.selected != idx
                            {
                                this.selected = idx;
                                cx.notify();
                            }
                        }))
                        .child(div().flex_shrink_0().child(icon_el))
                        .child(
                            // One weight for every line: the title never reflows as the
                            // highlight moves.
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(theme::fs(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .child(item.title.clone()),
                        )
                        .when_some(item.subtitle.clone(), |this, sub| {
                            this.child(
                                div()
                                    .min_w_0()
                                    .max_w(gpui_kit::relative(0.5))
                                    .truncate()
                                    .text_size(theme::fs(12.))
                                    .text_color(p.text_3)
                                    .child(sub),
                            )
                        })
                        .when_some(item.shortcut, |this, sc| {
                            this.child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(theme::fs(12.))
                                    .text_color(p.text_3)
                                    .child(crate::keys::shown(match sc {
                                        "Space" => L("Space", "Пробел"),
                                        sc => sc,
                                    })),
                            )
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.run_line(idx, window, cx);
                        })),
                );
            }
        }

        if self.scroll.bounds().size.height <= px(0.) {
            window.request_animation_frame();
        }
        let list = div()
            .relative()
            .flex()
            .flex_col()
            .child(list)
            .children(crate::views::dialogs::scroll_thumb(&self.scroll, p.line_2));

        let card = div()
            .id("palette-dlg")
            .track_focus(&self.focus)
            .occlude()
            .w(px(580.))
            .max_w(crate::chrome::room(window).width - px(48.))
            .bg(p.surface)
            .border_1()
            .border_color(p.line_2)
            .rounded(theme::r(14.))
            .shadow(p.shadow())
            .overflow_hidden()
            .flex()
            .flex_col()
            .on_action(
                cx.listener(|this, _: &crate::app::CloseTop, window, cx| this.close(window, cx)),
            )
            // The highlight moves at once: keyboard moves never animate.
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
                let n = this.items.len();
                if n == 0 {
                    return;
                }
                let last = n - 1;
                let to = match e.keystroke.key.as_str() {
                    "down" if this.selected == last => 0,
                    "down" => this.selected + 1,
                    "up" if this.selected == 0 => last,
                    "up" => this.selected - 1,
                    "pagedown" => (this.selected + PAGE).min(last),
                    "pageup" => this.selected.saturating_sub(PAGE),
                    "enter" => {
                        cx.stop_propagation();
                        return this.run_line(this.selected, window, cx);
                    }
                    _ => return,
                };
                cx.stop_propagation();
                this.selected = to;
                // Back at the first line its heading is in sight too.
                match to {
                    0 => this.scroll.set_offset(point(px(0.), px(0.))),
                    to => this.scroll.scroll_to_item(child_ix.get(to).copied().unwrap_or(to)),
                }
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(search_row)
            .child(list);

        let caps = crate::chrome::captions();
        // A command menu is opened many times a day: it opens and closes at once, with no
        // motion to wait for (the `emil-animations` rule for things used a hundred times a day).
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                smoke("palette", &p)
                    .child(
                        div()
                            .id("palette-out-bar")
                            .absolute()
                            .top_0()
                            .left(px(crate::chrome::captions_left()))
                            .right(px(caps))
                            .h(px(sz::title_bar()))
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    )
                    .child(
                        div()
                            .id("palette-out")
                            .absolute()
                            .top(px(sz::title_bar()))
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_start()
                    .justify_center()
                    .pt(px(80.))
                    .px(px(24.))
                    // Tab stays in the box: nothing of the window under the palette takes it.
                    .child(gpui_kit::base::FocusTrapElement::focus_trap(
                        card,
                        "palette-dlg",
                        &self.focus,
                    )),
            )
            .into_any_element()
    }
}
