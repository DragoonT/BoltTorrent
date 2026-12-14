//! Privacy (the IP blocklist, banned peers, Intake's SOCKS5 proxy), and the watched folders and
//! categories of Downloads (in the «Группы» rows).

use gpui_kit::{
    AnyElement, AsyncWindowContext, Context, Div, Focusable as _, IntoElement as _,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity,
    Window, div, px,
};

use super::{Key, SettingsView, defaults, fmt_num, same_path, tr, ui};
use crate::{
    api::{AppSettings, Category, EngineSettings},
    i18n::{L, plural},
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn, leaf},
};

impl SettingsView {
    pub(super) fn privacy(
        &mut self,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let n = s.blocklist_count;
        let list_hint = if s.blocklist.is_none() {
            L(
                "An address or a file of IP ranges. BoltTorrent doesn't connect to peers in them. Empty means off.",
                "Адрес или файл с диапазонами IP. BoltTorrent не соединяется с пирами из них. Пусто — выключено.",
            )
            .to_owned()
        } else if n > 0 {
            let word = plural(
                n,
                ["range", "ranges"],
                ["диапазон", "диапазона", "диапазонов"],
            );
            tr(
                format!(
                    "{} {word} loaded. BoltTorrent doesn't connect to peers in them.",
                    fmt_num(n)
                ),
                format!(
                    "Загружено: {} {word}. BoltTorrent не соединяется с пирами из них.",
                    fmt_num(n)
                ),
            )
        } else {
            L(
                "No ranges loaded from it yet. If this stays, check that the address opens or the file exists.",
                "Из него пока ничего не загружено. Если так и останется, проверьте, что адрес открывается или файл на месте.",
            )
            .to_owned()
        };
        let file_btn = btn(
            "set-list-file",
            Btn::Ghost,
            Size::Sm,
            Some(glyph::DOCUMENT),
            L("File…", "Файл…"),
            false,
            p,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.pick_path(false, cx, |this, f, cx| {
                this.save_engine(
                    L(
                        "Couldn't change the blocklist",
                        "Не удалось сменить чёрный список",
                    ),
                    cx,
                    |o| o.blocklist = Some(f),
                )
            });
        }))
        .into_any_element();
        let blocklist = self.text_block(
            Key::Blocklist,
            L("List of IP ranges", "Список диапазонов IP"),
            list_hint.into(),
            s.blocklist.clone(),
            L(
                "https://… or C:\\Lists\\blocklist.p2p",
                "https://… или C:\\Lists\\blocklist.p2p",
            ),
            Some(file_btn),
            p,
            window,
            cx,
        );

        let banned: AnyElement = if s.banned.is_empty() {
            ui::cs(
                L(
                    "No one is banned. Ban a peer below or in a torrent's details, Peers tab.",
                    "Заблокированных нет. Заблокировать можно ниже или в подробностях раздачи, вкладка «Пиры».",
                ),
                true,
                p,
            )
            .into_any_element()
        } else {
            let mut list = ui::list(false, p);
            let last = s.banned.len() - 1;
            for (i, ip) in s.banned.iter().enumerate() {
                let ip_c = ip.clone();
                list = list.child(
                    ui::item(i == last, p)
                        .child(ui::item_text(ip.clone(), None, true, p))
                        .child(
                            btn(
                                SharedString::from(format!("set-unban-{i}")),
                                Btn::Ghost,
                                Size::Sm,
                                None,
                                L("Unban", "Разблокировать"),
                                false,
                                p,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    let ip = ip_c.clone();
                                    let what = tr(
                                        format!("Couldn't unban {ip}"),
                                        format!("Не удалось разблокировать {ip}"),
                                    );
                                    this.call(&what, cx, move |b| b.unban_peer(&ip));
                                },
                            )),
                        ),
                );
            }
            list.into_any_element()
        };

        let proxy = self.text_block(
            Key::Proxy,
            L("SOCKS5 proxy", "Прокси SOCKS5"),
            L(
                "Intake's peers and http trackers go through it; socks5h:// also resolves names on the proxy. While it is set, DHT, LSD, UPnP, uTP and UDP trackers are off for Intake. Never applies to Air: Air goes only through the adapter. Empty means off.",
                "Пиры и http-трекеры Приёмной идут через него; socks5h:// ещё и разрешает имена на прокси. Пока он задан, DHT, LSD, UPnP, uTP и UDP-трекеры у Приёмной выключены. К Эфиру не относится: Эфир ходит только через адаптер. Пусто — выключено.",
            )
            .to_owned()
            .into(),
            s.intake_proxy.clone(),
            "socks5h://127.0.0.1:1080",
            None,
            p,
            window,
            cx,
        );

        // Bans by range and anonymous mode (`netx`).
        let ban_box = self.ban_box(p, window, cx);
        let anon = self.anon_block(p, window, cx);
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("IP blocklist", "Чёрный список IP"), true, p))
            .child(blocklist)
            .child(ui::sub(L("Banned peers", "Заблокированные пиры"), false, p))
            .child(banned)
            .child(ban_box)
            .child(ui::sub(
                L("Proxy · Intake only", "Прокси · только Приёмная"),
                false,
                p,
            ))
            .child(proxy)
            .child(anon)
    }

    /// «Папки слежения» (↓ Intake) of Downloads. The app keeps the folders in `watch_dirs` with
    /// the first also in `watch_dir` (the demo keeps the first apart): the list is both, without
    /// repeats, and a change saves the whole list both ways. The folders, their options and what
    /// happens to the .torrent file depend on the switch: dimmed and inert while it is off.
    pub(super) fn watch_folders(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Group {
        let dirs = watched(app);
        let on = app.watch_enabled;
        let words = "watch watched folder folders слежение папка папки";
        let switch = ui::switch_row(
            "set-watch-on",
            on,
            L(
                "Add .torrent files from watched folders",
                "Добавлять .torrent из папок слежения",
            ),
            p,
            window,
            cx,
        )
        .hint(L(
            "Each new .torrent in these folders is added to Intake and starts downloading to the download folder, or as a folder's own options say.",
            "Каждый новый .torrent в этих папках сам добавится в Приёмную и начнёт качаться в папку загрузок — или как скажут настройки папки.",
        ))
        .keywords(words)
        .on_click(cx.listener(|this, _, _, cx| {
            this.edit_app(cx, |a| a.watch_enabled = !a.watch_enabled)
        }))
        .changed(
            on != defaults::WATCH_ENABLED,
            cx.listener(|this, _, _, cx| {
                this.edit_app(cx, |a| a.watch_enabled = defaults::WATCH_ENABLED)
            }),
        );
        let count = dirs.len() as u64;
        let list = ui::Row::new("set-watch-list", L("Folders", "Папки"))
            .hint(if dirs.is_empty() {
                L("No folders yet.", "Папок пока нет.").to_owned()
            } else {
                tr(
                    format!(
                        "{count} {}. Each can have options of its own: where to download, a category, the layout, paused.",
                        plural(count, ["folder", "folders"], ["", "", ""])
                    ),
                    format!(
                        "{count} {}. У каждой могут быть свои настройки: куда качать, категория, раскладка, пауза.",
                        plural(count, ["", ""], ["папка", "папки", "папок"])
                    ),
                )
            })
            .keywords(words)
            .sub(on)
            .control(
                ui::button("set-watch-add", Some("folder-plus"), L("Add folder…", "Добавить папку…"), p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pick_path(true, cx, |this, f, cx| {
                            let Some(app) = this.app(cx) else { return };
                            let mut dirs = watched(&app);
                            if dirs.iter().any(|d| same_path(d, &f)) {
                                this.toast_info(
                                    L("This folder is already watched", "За этой папкой уже следим"),
                                    cx,
                                );
                                return;
                            }
                            dirs.push(f);
                            this.edit_app(cx, |a| set_watched(a, dirs));
                        });
                    })),
            );
        let mut g = ui::Group::new(L("Watched folders", "Папки слежения"))
            .intake()
            .row(switch)
            .row(list);
        for (i, d) in dirs.iter().enumerate() {
            let label = tr(
                format!("Stop watching {d}"),
                format!("Перестать следить за {d}"),
            );
            // The folder, then its own options under it (`watch_opts.rs`).
            let options = self.watch_options(i, d, s, p, window, cx);
            g = g.row(
                ui::Row::new(SharedString::from(format!("set-watch-{i}")), d.clone())
                    .mono()
                    .keywords(words)
                    .below(options)
                    .sub(on)
                    .control(
                        ui::x_btn(
                            SharedString::from(format!("set-watch-del-{i}")),
                            "trash-2",
                            label,
                            p,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit_app(cx, |a| {
                                let mut dirs = watched(a);
                                if i < dirs.len() {
                                    dirs.remove(i);
                                }
                                set_watched(a, dirs);
                            })
                        })),
                    ),
            );
        }
        g.row(self.watch_after(s, on, p, cx))
    }

    /// «Категории» (↓ Intake) of Downloads: a row for each category with its folder, and a row
    /// to add one.
    pub(super) fn categories(
        &mut self,
        list: &[Category],
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ui::Group {
        let words = "category categories категория категории";
        let mut g = ui::Group::new(L("Categories", "Категории")).intake();
        for (i, c) in list.iter().enumerate() {
            let name = c.name.clone();
            let folder_line: SharedString = c
                .folder
                .clone()
                .unwrap_or_else(|| L("Saved to the download folder", "В папку загрузок").to_owned())
                .into();
            let mut acts = div().flex().items_center().gap(px(2.)).child(
                ui::x_btn(
                    SharedString::from(format!("set-cat-dir-{i}")),
                    "folder",
                    tr(
                        format!("Choose a folder for {name}"),
                        format!("Выбрать папку для «{name}»"),
                    ),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick_path(true, cx, move |this, f, cx| {
                        this.edit_categories(cx, |l| {
                            if let Some(c) = l.get_mut(i) {
                                c.folder = Some(f);
                            }
                        })
                    });
                })),
            );
            if c.folder.is_some() {
                acts = acts.child(
                    ui::x_btn(
                        SharedString::from(format!("set-cat-nodir-{i}")),
                        "x",
                        tr(
                            format!("Save {name} to the download folder"),
                            format!("Сохранять «{name}» в папку загрузок"),
                        ),
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_categories(cx, |l| {
                            if let Some(c) = l.get_mut(i) {
                                c.folder = None;
                            }
                        })
                    })),
                );
            }
            acts = acts.child(
                ui::x_btn(
                    SharedString::from(format!("set-cat-del-{i}")),
                    "trash-2",
                    tr(
                        format!("Remove category {name}"),
                        format!("Удалить категорию «{name}»"),
                    ),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit_categories(cx, |l| {
                        if i < l.len() {
                            l.remove(i);
                        }
                    })
                })),
            );
            g = g.row(
                ui::Row::new(SharedString::from(format!("set-cat-{i}")), c.name.clone())
                    .hint(folder_line)
                    .keywords(words)
                    .control(acts),
            );
        }

        let state = self.field(Key::CatName, None, L("New category", "Новая категория"), window, cx);
        let focus = state.read(cx).focus_handle(cx);
        let name_box = ui::text_box(
            &state,
            focus.clone(),
            focus.is_focused(window),
            self.cat_error.is_some(),
            Some(170.),
            p,
        );
        let folder_label = match &self.cat_folder {
            Some(f) => leaf(f).to_owned(),
            None => L("Folder…", "Папка…").to_owned(),
        };
        let folder_tip = self.cat_folder.clone().unwrap_or_else(|| {
            L(
                "Optional: where its downloads go",
                "Необязательно: куда сохранять её загрузки",
            )
            .to_owned()
        });
        let mut add = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(name_box)
            .child(
                ui::button("set-cat-folder", Some("folder"), folder_label, p)
                    .max_w(px(180.))
                    .overflow_hidden()
                    .tooltip(crate::views::dialogs::tip(folder_tip))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pick_path(true, cx, |this, f, cx| {
                            this.cat_folder = Some(f);
                            cx.notify();
                        });
                    })),
            );
        if self.cat_folder.is_some() {
            add = add.child(
                ui::x_btn(
                    "set-cat-folder-off",
                    "x",
                    L("Don't use a folder of its own", "Без своей папки"),
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.cat_folder = None;
                    cx.notify();
                })),
            );
        }
        add = add.child(
            ui::button("set-cat-add", Some("plus"), L("Add", "Добавить"), p)
                .on_click(cx.listener(|this, _, window, cx| this.add_category(window, cx))),
        );
        g.row(
            ui::Row::new("set-cat-new", L("New category", "Новая категория"))
                .hint(L(
                    "Sort Intake downloads by kind. A category with a folder saves new downloads there.",
                    "Помогают разложить загрузки Приёмной. Категория с папкой сохраняет новые загрузки туда.",
                ))
                .error(self.cat_error.clone())
                .keywords(words)
                .focus_on_label(focus)
                .control(add),
        )
    }

    /// The categories as they are now, with some changed («Отменить» puts the old list back).
    fn edit_categories(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Vec<Category>)) {
        let Some(s) = self.engine(cx) else { return };
        let mut next = s.categories.clone();
        edit(&mut next);
        self.send_categories(s.categories, next, cx);
    }

    fn send_categories(&mut self, old: Vec<Category>, new: Vec<Category>, cx: &mut Context<Self>) {
        self.call(
            L(
                "Couldn't save the categories",
                "Не удалось сохранить категории",
            ),
            cx,
            move |b| b.set_categories(new),
        );
        self.saved(move |this, cx| this.edit_categories(cx, move |l| *l = old), cx);
    }

    /// Adds the typed category; the line empties when the engine took it.
    pub(super) fn add_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let n = self.text_of(Key::CatName, cx).trim().to_owned();
        if n.is_empty() {
            self.cat_error = Some(
                L(
                    "Type a name for the new category.",
                    "Введите название новой категории.",
                )
                .to_owned(),
            );
            cx.notify();
            return;
        }
        if s.categories
            .iter()
            .any(|c| c.name.to_lowercase() == n.to_lowercase())
        {
            self.cat_error = Some(tr(
                format!("There is already a category “{n}”."),
                format!("Категория «{n}» уже есть."),
            ));
            cx.notify();
            return;
        }
        self.cat_error = None;
        let mut next = s.categories.clone();
        next.push(Category {
            name: n,
            folder: self.cat_folder.clone(),
        });
        let old = s.categories.clone();
        ui::touch(L("New category", "Новая категория").into());
        self.saved(move |this, cx| this.edit_categories(cx, move |l| *l = old), cx);
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_categories(next);
            m.act(
                L(
                    "Couldn't save the categories",
                    "Не удалось сохранить категории",
                ),
                call,
                cx,
            )
        });
        cx.spawn_in(
            window,
            async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
                if task.await.is_none() {
                    return;
                }
                let _ = this.update_in(cx, |this, window, cx| {
                    this.cat_folder = None;
                    if let Some(f) = this.fields.get(&Key::CatName) {
                        f.state.update(cx, |s, cx| s.set_value("", window, cx));
                    }
                    cx.notify();
                });
            },
        )
        .detach();
        cx.notify();
    }
}

/// The watched folders: `watch_dir` first, then `watch_dirs`, without empties or repeats.
fn watched(app: &AppSettings) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for d in std::iter::once(&app.watch_dir).chain(app.watch_dirs.iter()) {
        if !d.is_empty() && !out.iter().any(|x| same_path(x, d)) {
            out.push(d.clone());
        }
    }
    out
}

/// Stores the list both ways: the first in `watch_dir`, all of them in `watch_dirs`.
fn set_watched(app: &mut AppSettings, dirs: Vec<String>) {
    app.watch_dir = dirs.first().cloned().unwrap_or_default();
    app.watch_dirs = dirs;
}
