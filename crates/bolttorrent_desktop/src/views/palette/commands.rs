//! The commands of the palette: what each does, the key it is kept by, and which of them there are now.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Group {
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
    pub(super) fn label(self, here: &str) -> String {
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
pub(super) enum PaletteAction {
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
    pub(super) fn key(&self) -> Option<String> {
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
pub(super) struct PaletteItem {
    pub(super) group: Group,
    pub(super) svg: Option<&'static str>,
    pub(super) glyph: Option<char>,
    pub(super) accent: Option<Hsla>,
    pub(super) title: String,
    pub(super) subtitle: Option<String>,
    pub(super) shortcut: Option<&'static str>,
    pub(super) action: PaletteAction,
    /// What it is also known by, in both languages.
    pub(super) keywords: String,
}

pub(super) type Command<A> = (&'static str, String, &'static str, Option<&'static str>, A);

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

impl PaletteView {
    pub(super) fn execute(&mut self, action: PaletteAction, window: &mut Window, cx: &mut Context<Self>) {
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
            PaletteAction::ToggleMini => cx.defer(super::super::mini::toggle),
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
            PaletteAction::Session(paused) => super::super::session_ctl::pause_in(m, paused, cx),
            PaletteAction::Lock => super::super::session_ctl::lock_in(m, cx),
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
            PaletteAction::Detach(p) => cx.defer(move |cx| super::super::popout::toggle(cx, p)),
            PaletteAction::Arrange(edit) => m.edit_layout(edit, cx),
        });
    }

    /// Every command there is now, on the selection too, known by its name in the other language
    /// as well.
    pub(super) fn commands(&self, cx: &App) -> Vec<PaletteItem> {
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
        let (fixes_n, _) = super::super::fixes::tally(m);
        let fixes_label = Lf!(
            "What to fix: {problems}",
            "Что починить: {problems}",
            problems = super::super::fixes::count_text(fixes_n),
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
                if super::super::popout::is_open(cx, crate::layout::Panel::Stats) {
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
                if super::super::popout::is_open(cx, crate::layout::Panel::Details) {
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
        let hidden_n = super::super::fixes::hidden(m).len();
        let hidden_label = super::super::fixes::hidden_text(hidden_n);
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
}
