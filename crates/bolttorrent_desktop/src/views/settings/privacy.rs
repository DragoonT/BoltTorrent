//! Privacy (the IP blocklist, banned peers, Intake's SOCKS5 proxy) and Folders (watch folders,
//! where finished downloads move, categories).

use gpui_kit::{
    AnyElement, AsyncWindowContext, Context, Div, IntoElement as _, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::{Key, SettingsView, fmt_num, same_path, tr, ui};
use crate::{
    api::{AppSettings, Category, EngineSettings},
    i18n::{L, plural},
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn, field_err, leaf},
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

    pub(super) fn folders(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let move_line = s.move_completed_to.clone().unwrap_or_else(|| {
            L(
                "Off: files stay where they were downloaded. Air's files are never moved.",
                "Выключено: файлы остаются там, куда скачались. Файлы Эфира не переносятся никогда.",
            )
            .to_owned()
        });
        let move_what = L(
            "Couldn't change where finished downloads go",
            "Не удалось сменить папку готовых загрузок",
        );
        let mut acts = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                btn(
                    "set-move-pick",
                    Btn::Ghost,
                    Size::Sm,
                    Some(glyph::FOLDER),
                    L("Choose…", "Выбрать…"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pick_path(true, cx, move |this, f, cx| {
                        this.save_engine(move_what, cx, |o| o.move_completed_to = Some(f))
                    });
                })),
            );
        if s.move_completed_to.is_some() {
            acts = acts.child(
                ui::icon_btn(
                    "set-move-off",
                    glyph::CANCEL,
                    L(
                        "Don't move finished downloads",
                        "Не переносить готовые загрузки",
                    ),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.save_engine(move_what, cx, |o| o.move_completed_to = None)
                })),
            );
        }
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Watch folders", "Папки слежения"), true, p))
            .child(self.watch_folders(app, s, p, window, cx))
            .child(ui::sub(
                L("Intake · finished downloads", "Приёмная · готовые загрузки"),
                false,
                p,
            ))
            .child(
                ui::row(p)
                    .child(ui::label(
                        L(
                            "Move finished downloads to",
                            "Переносить готовые загрузки в",
                        ),
                        Some((move_line.into(), p.text_3)),
                        p,
                    ))
                    .child(acts),
            )
            .child(self.disk_options(s, p, window, cx))
            .child(self.categories(&s.categories, p, window, cx))
    }

    /// `WatchFolders`. The app keeps the folders in `watch_dirs` with the first also in
    /// `watch_dir` (the demo keeps the first apart): the list is both, without repeats, and a
    /// change saves the whole list both ways.
    fn watch_folders(
        &mut self,
        app: &AppSettings,
        s: &EngineSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let dirs = watched(app);
        let mut list = ui::list(true, p).when(!app.watch_enabled, |this| this.opacity(0.6));
        if dirs.is_empty() {
            list = list.child(ui::none(
                L(
                    "No folders yet. Add one below.",
                    "Папок пока нет. Добавьте ниже.",
                ),
                p,
            ));
        }
        let last = dirs.len().saturating_sub(1);
        for (i, d) in dirs.iter().enumerate() {
            let label = tr(
                format!("Stop watching {d}"),
                format!("Перестать следить за {d}"),
            );
            // The folder, then its own options under it (`watch_opts.rs`).
            let options = self.watch_options(i, d, s, p, window, cx);
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .when(i != last, |this| this.border_b_1().border_color(p.line))
                    .child(
                        ui::item(true, p)
                            .child(crate::theme::icon(glyph::FOLDER, 14., p.text_3))
                            .child(ui::item_text(d.clone(), None, false, p))
                            .child(
                                ui::icon_btn(
                                    SharedString::from(format!("set-watch-del-{i}")),
                                    glyph::DELETE,
                                    label,
                                    p,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.edit_app(cx, |a| {
                                            let mut dirs = watched(a);
                                            if i < dirs.len() {
                                                dirs.remove(i);
                                            }
                                            set_watched(a, dirs);
                                        })
                                    },
                                )),
                            ),
                    )
                    .child(options),
            );
        }
        ui::group(p)
            .child(
                ui::check_label(
                    "set-watch-on",
                    app.watch_enabled,
                    L(
                        "Add .torrent files from watched folders",
                        "Добавлять .torrent из папок слежения",
                    ),
                    Some(
                        L(
                            "Each new .torrent in these folders is added to Intake and starts downloading to the download folder, or as a folder's own options below say.",
                            "Каждый новый .torrent в этих папках сам добавится в Приёмную и начнёт качаться в папку загрузок — или как скажут настройки папки ниже.",
                        )
                        .to_owned()
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.watch_enabled = !a.watch_enabled)
                })),
            )
            .child(list)
            .child(div().ml(px(28.)).child(self.watch_after(s, p, cx)))
            .child(
                ui::bar(true).child(
                    btn(
                        "set-watch-add",
                        Btn::Ghost,
                        Size::Sm,
                        Some(glyph::ADD),
                        L("Add folder…", "Добавить папку…"),
                        false,
                        p,
                    )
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
                ),
            )
    }

    /// `Categories`: the list with a folder each, and a line to add one.
    fn categories(
        &mut self,
        list: &[Category],
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut ul = ui::list(false, p);
        if list.is_empty() {
            ul = ul.child(ui::none(L("No categories yet.", "Категорий пока нет."), p));
        }
        let last = list.len().saturating_sub(1);
        for (i, c) in list.iter().enumerate() {
            let name = c.name.clone();
            let folder_line: SharedString = c
                .folder
                .clone()
                .unwrap_or_else(|| L("download folder", "папка загрузок").to_owned())
                .into();
            let mut row = ui::item(i == last, p)
                .child(ui::item_text(c.name.clone(), Some(folder_line), false, p))
                .child(
                    ui::icon_btn(
                        SharedString::from(format!("set-cat-dir-{i}")),
                        glyph::FOLDER,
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
                row = row.child(
                    ui::icon_btn(
                        SharedString::from(format!("set-cat-nodir-{i}")),
                        glyph::CANCEL,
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
            row = row.child(
                ui::icon_btn(
                    SharedString::from(format!("set-cat-del-{i}")),
                    glyph::DELETE,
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
            ul = ul.child(row);
        }

        let (name_box, _) = self.input(
            Key::CatName,
            None,
            L("New category", "Новая категория"),
            false,
            None,
            28.,
            p,
            window,
            cx,
        );
        let name_box = if self.cat_error.is_some() {
            name_box.border_color(p.red)
        } else {
            name_box
        };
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
            .mt(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(name_box)
            .child(
                btn(
                    "set-cat-folder",
                    Btn::Ghost,
                    Size::Sm,
                    Some(glyph::FOLDER),
                    folder_label,
                    false,
                    p,
                )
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
                ui::icon_btn(
                    "set-cat-folder-off",
                    glyph::CANCEL,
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
            ui::tint_btn(
                "set-cat-add",
                Some(glyph::ADD),
                L("Add category", "Добавить категорию"),
                p,
            )
            .on_click(cx.listener(|this, _, window, cx| this.add_category(window, cx))),
        );

        ui::group(p)
            .child(ui::title(L("Categories", "Категории"), p))
            .child(ui::small(
                L(
                    "Sort Intake downloads by kind. A category with a folder saves new downloads there.",
                    "Помогают разложить загрузки Приёмной. Категория с папкой сохраняет новые загрузки туда.",
                ),
                p.text_3,
            ))
            .child(ul)
            .child(add)
            .when_some(self.cat_error.clone(), |this, e| this.child(field_err(e, p)))
    }

    fn edit_categories(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Vec<Category>)) {
        let Some(s) = self.engine(cx) else { return };
        let mut next = s.categories.clone();
        edit(&mut next);
        self.call(
            L(
                "Couldn't save the categories",
                "Не удалось сохранить категории",
            ),
            cx,
            move |b| b.set_categories(next),
        );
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
