//! The title bar (`.t-title`, 40 px): the mark, the name, the menu bar and Windows' caption
//! buttons. The menus are gpui-component dropdowns over the app's own actions, so every item
//! shows its shortcut; they dispatch from the layout's root, where the actions are handled.
//! Empty parts of the bar move the window, as in Tablo's title bar.

use gpui_kit::component::{
    Icon, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    menu::{DropdownMenu as _, PopupMenu},
};
use gpui_kit::{
    AnyElement, Context, Div, FocusHandle, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, WindowControlArea,
    div, px,
};

use crate::{
    api::{Kind, SpeedMode},
    app::{
        AddTorrent, CycleTheme, FindTorrent, OpenCreate, OpenLog, OpenPalette, OpenRss, OpenSearch,
        OpenSettings, ShowAir, ShowIntake, ShowStats, ToggleMini, ToggleQuiet,
    },
    i18n::L,
    model::AppModel,
    prefs::Look,
    theme::{self, Palette, glyph},
};

use super::{
    About, AddMagnet, ClassicView, LookClassic, LookTablo, PauseSelected, QueueDownSelected,
    QueueUpSelected, Quit, RemoveSelected, SelectAll, ShowKeys, StartSelected, TITLE_H, TogglePane,
};

/// The mark (`.t-logo`): "Sb" on a rounded square in the text colour.
pub fn mark(p: &Palette, size: f32) -> Div {
    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded(px(size * 0.27))
        .bg(p.text)
        .text_color(p.bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.45))
        .font_weight(FontWeight::BOLD)
        .child("Sb")
}

/// Windows' minimize, maximize and close, through GPUI's window control areas (snap layouts
/// included), as Tablo's title bar draws them.
pub fn caption_buttons(p: &Palette, maximized: bool) -> Div {
    let cap = |id: &'static str, g: char, area: WindowControlArea, close: bool| {
        let (hover_bg, hover_fg): (Hsla, Hsla) = if close {
            (gpui_kit::rgb(0xc42b1c).into(), gpui_kit::white())
        } else {
            (p.raise_2, p.text)
        };
        div()
            .id(id)
            .w(px(theme::size::CAPTION_BUTTON))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(p.text_2)
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .window_control_area(area)
            .child(theme::caption_icon(g, 10.))
    };
    div()
        .flex()
        .flex_shrink_0()
        .h_full()
        .child(cap(
            "cl-cap-min",
            glyph::MINIMIZE,
            WindowControlArea::Min,
            false,
        ))
        .child(cap(
            "cl-cap-max",
            if maximized {
                glyph::RESTORE
            } else {
                glyph::MAXIMIZE
            },
            WindowControlArea::Max,
            false,
        ))
        .child(cap(
            "cl-cap-close",
            glyph::CLOSE,
            WindowControlArea::Close,
            true,
        ))
}

fn icon(name: &str) -> Icon {
    Icon::empty().path(format!("icons/{name}.svg"))
}

/// What the menus need to know when they open.
#[derive(Clone, Copy)]
struct Now {
    mode: Kind,
    look: Look,
    quiet: bool,
    folded: bool,
    has_target: bool,
    intake: bool,
}

fn now(model: &gpui_kit::Entity<AppModel>, cx: &gpui_kit::App) -> Now {
    let m = model.read(cx);
    let sel = m.selected.get(m.mode).is_some();
    Now {
        mode: m.mode,
        look: m.look(),
        quiet: m
            .snap
            .as_deref()
            .is_some_and(|s| s.settings.speed_mode == SpeedMode::Quiet),
        folded: m.pane_folded,
        has_target: sel || !m.picked.is_empty(),
        intake: m.mode == Kind::Intake,
    }
}

fn file_menu(menu: PopupMenu, ctx: FocusHandle) -> PopupMenu {
    menu.action_context(ctx)
        .min_w(px(250.))
        .menu_with_icon(
            L("Add torrent…", "Добавить торрент…"),
            icon("plus"),
            Box::new(AddTorrent),
        )
        .menu_with_icon(
            L("Add magnet link…", "Добавить магнет-ссылку…"),
            icon("link"),
            Box::new(AddMagnet),
        )
        .menu_with_icon(
            L("Create torrent…", "Создать торрент…"),
            icon("file-plus"),
            Box::new(OpenCreate),
        )
        .separator()
        .menu_with_icon(
            L("RSS feeds…", "RSS-ленты…"),
            icon("rss"),
            Box::new(OpenRss),
        )
        .menu_with_icon(
            L("Search torrents…", "Поиск торрентов…"),
            icon("search"),
            Box::new(OpenSearch),
        )
        .separator()
        .menu_with_icon(L("Quit", "Выход"), icon("power"), Box::new(Quit))
}

fn edit_menu(menu: PopupMenu, ctx: FocusHandle, n: Now) -> PopupMenu {
    let none = !n.has_target;
    menu.action_context(ctx)
        .min_w(px(250.))
        .menu_with_icon_and_disabled(
            L("Start", "Старт"),
            icon("play"),
            Box::new(StartSelected),
            none,
        )
        .menu_with_icon_and_disabled(
            L("Pause", "Пауза"),
            icon("pause"),
            Box::new(PauseSelected),
            none,
        )
        .menu_with_icon_and_disabled(
            L("Remove…", "Удалить…"),
            icon("trash"),
            Box::new(RemoveSelected),
            none,
        )
        .separator()
        .menu_with_icon_and_disabled(
            L("Up in the queue", "Выше в очереди"),
            icon("arrow-up"),
            Box::new(QueueUpSelected),
            none || !n.intake,
        )
        .menu_with_icon_and_disabled(
            L("Down in the queue", "Ниже в очереди"),
            icon("arrow-down"),
            Box::new(QueueDownSelected),
            none || !n.intake,
        )
        .separator()
        .menu_with_icon(
            L("Select all", "Выделить все"),
            icon("list-checks"),
            Box::new(SelectAll),
        )
        .menu_with_icon(L("Find…", "Найти…"), icon("search"), Box::new(FindTorrent))
}

fn view_menu(menu: PopupMenu, ctx: FocusHandle, n: Now) -> PopupMenu {
    menu.action_context(ctx)
        .min_w(px(250.))
        .menu_with_check(
            L("Intake (downloads)", "Приёмная (загрузки)"),
            n.mode == Kind::Intake,
            Box::new(ShowIntake),
        )
        .menu_with_check(
            L("Air (seeding)", "Эфир (раздача)"),
            n.mode == Kind::Air,
            Box::new(ShowAir),
        )
        .separator()
        .menu_with_check(
            L("Details pane", "Панель подробностей"),
            !n.folded,
            Box::new(TogglePane),
        )
        .menu_with_icon(
            L("Statistics", "Статистика"),
            icon("chart-column"),
            Box::new(ShowStats),
        )
        .menu_with_icon(
            L("App log", "Журнал"),
            icon("scroll-text"),
            Box::new(OpenLog),
        )
        .separator()
        .menu_with_icon(
            L("Switch theme", "Сменить тему"),
            icon("sun-moon"),
            Box::new(CycleTheme),
        )
        .menu_with_check(
            L("Look: Tablo", "Вид: Табло"),
            n.look == Look::Tablo,
            Box::new(LookTablo),
        )
        .menu_with_check(
            L("Look: Classic", "Вид: Классика"),
            n.look == Look::Classic,
            Box::new(LookClassic),
        )
}

fn tools_menu(menu: PopupMenu, ctx: FocusHandle, n: Now) -> PopupMenu {
    menu.action_context(ctx)
        .min_w(px(250.))
        .menu_with_icon(
            L("Command palette", "Палитра команд"),
            icon("command"),
            Box::new(OpenPalette),
        )
        .menu_with_icon(
            L("Mini window", "Мини-окно"),
            icon("picture-in-picture-2"),
            Box::new(ToggleMini),
        )
        .menu_with_check(
            L("Quiet upload", "Тихая отдача"),
            n.quiet,
            Box::new(ToggleQuiet),
        )
        .separator()
        .menu_with_icon(
            L("Settings…", "Настройки…"),
            icon("settings"),
            Box::new(OpenSettings),
        )
}

fn help_menu(menu: PopupMenu, ctx: FocusHandle) -> PopupMenu {
    menu.action_context(ctx)
        .min_w(px(230.))
        .menu_with_icon(
            L("Keyboard shortcuts", "Горячие клавиши"),
            icon("keyboard"),
            Box::new(ShowKeys),
        )
        .menu_with_icon(
            L("App log", "Журнал программы"),
            icon("scroll-text"),
            Box::new(OpenLog),
        )
        .separator()
        .menu_with_icon(
            L("About BoltTorrent", "О BoltTorrent"),
            icon("info"),
            Box::new(About),
        )
}

#[derive(Clone, Copy)]
enum Menu {
    File,
    Edit,
    View,
    Tools,
    Help,
}

impl Menu {
    const ALL: [Menu; 5] = [Menu::File, Menu::Edit, Menu::View, Menu::Tools, Menu::Help];

    fn label(self) -> &'static str {
        match self {
            Menu::File => L("File", "Файл"),
            Menu::Edit => L("Edit", "Правка"),
            Menu::View => L("View", "Вид"),
            Menu::Tools => L("Tools", "Инструменты"),
            Menu::Help => L("Help", "Справка"),
        }
    }
}

impl ClassicView {
    fn menu_button(&self, which: Menu, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let ctx = self.focus.clone();
        let model = self.model.clone();
        let style = ButtonCustomVariant::new(cx)
            .foreground(p.text_2)
            .hover_foreground(p.text)
            .hover(p.raise_2)
            .active(p.raise_3);
        let id = which as usize;
        div()
            .id(("cl-menu-wrap", id))
            .occlude()
            .child(
                Button::new(("cl-menu", id))
                    .label(which.label())
                    .custom(style)
                    .small()
                    .compact()
                    .rounded(px(6.))
                    .px(px(9.))
                    .h(px(26.))
                    .text_size(px(12.5))
                    .dropdown_menu(move |menu, _, cx| {
                        let n = now(&model, cx);
                        match which {
                            Menu::File => file_menu(menu, ctx.clone()),
                            Menu::Edit => edit_menu(menu, ctx.clone(), n),
                            Menu::View => view_menu(menu, ctx.clone(), n),
                            Menu::Tools => tools_menu(menu, ctx.clone(), n),
                            Menu::Help => help_menu(menu, ctx.clone()),
                        }
                    }),
            )
            .into_any_element()
    }

    pub(super) fn render_title(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::colors(cx);
        let demo = self.model.read(cx).is_demo();
        let mut menus = div().flex().items_center().gap(px(2.)).ml(px(10.));
        // The layout may hide the menu bar; Alt shows it (`ClassicView::menus_shown`).
        if self.menus_shown(cx) {
            for which in Menu::ALL {
                menus = menus.child(self.menu_button(which, &p, cx));
            }
        }
        let brand = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(mark(&p, 22.))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child("BoltTorrent"),
            );
        let demo_badge = demo.then(|| {
            div()
                .id("cl-demo")
                .occlude()
                .ml(px(4.))
                .px(px(6.))
                .h(px(18.))
                .flex()
                .items_center()
                .rounded(px(5.))
                .border_1()
                .border_color(p.amber.opacity(0.45))
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.amber)
                .child(L("DEMO", "ДЕМО"))
                .tooltip(super::ui::tip(L(
                    "The window runs on demo data",
                    "Окно работает на демонстрационных данных",
                )))
        });
        div()
            .id("cl-title")
            .h(px(TITLE_H))
            .flex_shrink_0()
            .flex()
            .items_center()
            .bg(p.bg_2)
            .child(
                div()
                    .id("cl-drag")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .pl(px(14.))
                    .window_control_area(WindowControlArea::Drag)
                    .child(brand)
                    .child(menus)
                    .children(demo_badge),
            )
            .child(caption_buttons(&p, window.is_maximized()))
            .into_any_element()
    }
}
