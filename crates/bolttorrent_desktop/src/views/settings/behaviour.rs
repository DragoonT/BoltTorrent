//! qBittorrent's Options → Behaviour, as far as it is not elsewhere already: the questions
//! before removing and quitting, the lock and its password, the speeds in the title, sleep
//! while seeding, the session started paused, Mark-of-the-Web, Windows' default apps; and the
//! log file of Log. The tray, starting minimized and the status bar keep their places
//! (Windows, Layout): this page links to them. The number and text boxes of this page and of
//! Advanced are owned here (`owns`, `value`, `spec`, `save`).

use std::rc::Rc;

use gpui_kit::{
    Context, Div, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};
use bolttorrent_services::log_file::AgeUnit;

use super::{Key, SettingsView, carry, fmt_num, tr, ui};
use crate::{
    api::{AppSettings, EngineBehaviour, EngineSettings},
    i18n::{L, Lang, lang, plural},
    model::ToastTone,
    theme::{Palette, glyph},
    views::dialogs::{Btn, OnPick, Size, btn, select},
};

/// The number boxes of this page and of Advanced.
pub(super) fn owns(key: Key) -> bool {
    matches!(
        key,
        Key::ConnTimeout
            | Key::RwTimeout
            | Key::RefreshMs
            | Key::ShutdownSecs
            | Key::LogBackupKib
            | Key::LogKeep
    )
}

/// The saved value behind one of them.
pub(super) fn value(key: Key, s: &EngineSettings, app: &AppSettings) -> Option<u32> {
    let secs = |v: Option<u64>| v.map(|v| v.min(u64::from(u32::MAX)) as u32);
    match key {
        Key::ConnTimeout => secs(s.behaviour.peer_connect_timeout_secs),
        Key::RwTimeout => secs(s.behaviour.peer_read_write_timeout_secs),
        Key::RefreshMs => Some(app.behaviour.refresh_ms),
        Key::ShutdownSecs => app.behaviour.shutdown_timeout_secs,
        Key::LogBackupKib => Some(app.behaviour.log_file.backup_kib),
        Key::LogKeep => Some(app.behaviour.log_file.keep),
        _ => None,
    }
}

/// (min, max, what to say outside the range).
pub(super) fn spec(key: Key) -> (u32, u32, String) {
    let range = |min: u32, max: u32, empty: (&str, &str)| {
        (
            min,
            max,
            tr(
                format!(
                    "Enter a whole number from {} to {}, or leave it empty {}.",
                    fmt_num(min.into()),
                    fmt_num(max.into()),
                    empty.0
                ),
                format!(
                    "Целое число от {} до {}, или пусто — {}.",
                    fmt_num(min.into()),
                    fmt_num(max.into()),
                    empty.1
                ),
            ),
        )
    };
    let default = ("for the default", "по умолчанию");
    match key {
        Key::ConnTimeout | Key::RwTimeout => range(1, 3600, default),
        Key::RefreshMs => range(500, 60_000, default),
        Key::ShutdownSecs => range(
            1,
            3600,
            ("to wait as long as it takes", "ждать сколько нужно"),
        ),
        Key::LogBackupKib => range(1, 1024 * 1024, default),
        Key::LogKeep => range(1, 365, default),
        _ => (0, 0, String::new()),
    }
}

impl SettingsView {
    /// Saves one of this module's number boxes (empty: the default).
    pub(super) fn save_behaviour_number(
        &mut self,
        key: Key,
        v: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        match key {
            Key::ConnTimeout => {
                self.edit_engine_behaviour(cx, |b| b.peer_connect_timeout_secs = v.map(u64::from))
            }
            Key::RwTimeout => self
                .edit_engine_behaviour(cx, |b| b.peer_read_write_timeout_secs = v.map(u64::from)),
            Key::RefreshMs => self.edit_app(cx, |a| {
                a.behaviour.refresh_ms =
                    v.unwrap_or(bolttorrent_services::behaviour::DEFAULT_REFRESH_MS)
            }),
            Key::ShutdownSecs => self.edit_app(cx, |a| a.behaviour.shutdown_timeout_secs = v),
            Key::LogBackupKib => self.edit_app(cx, |a| {
                a.behaviour.log_file.backup_kib = v.unwrap_or(65);
            }),
            Key::LogKeep => self.edit_app(cx, |a| a.behaviour.log_file.keep = v.unwrap_or(1)),
            _ => {}
        }
    }

    /// The engine's Behaviour options as they are now, with some changed («Отменить» in the
    /// toast puts the fields that changed back).
    pub(super) fn edit_engine_behaviour(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut EngineBehaviour),
    ) {
        let Some(s) = self.engine(cx) else { return };
        let mut b = s.behaviour.clone();
        edit(&mut b);
        if b == s.behaviour {
            return;
        }
        self.send_engine_behaviour(s.behaviour, b, cx);
    }

    /// Sends `new` over `old`, and offers to take it back. (Apart from `edit_engine_behaviour`:
    /// a closure made in a generic fn would make the next call generic again.)
    fn send_engine_behaviour(
        &mut self,
        old: EngineBehaviour,
        new: EngineBehaviour,
        cx: &mut Context<Self>,
    ) {
        let next = new.clone();
        self.call(
            L(
                "Couldn't save the settings",
                "Не удалось сохранить настройки",
            ),
            cx,
            move |bk| bk.set_engine_behaviour(next),
        );
        self.saved(
            move |this, cx| this.edit_engine_behaviour(cx, move |b| *b = carry(b, &new, &old)),
            cx,
        );
    }

    /// The DHT nodes box (Advanced): one `host:port` a line or comma; empty: the built-in ones.
    pub(super) fn commit_dht_nodes(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.engine(cx) else { return };
        let nodes = match super::dht_nodes(&self.text_of(Key::DhtNodes, cx)) {
            Ok(nodes) => nodes,
            Err(e) => {
                self.set_error(Key::DhtNodes, Some(e), cx);
                return;
            }
        };
        self.set_error(Key::DhtNodes, None, cx);
        if nodes != s.behaviour.dht_bootstrap {
            self.edit_engine_behaviour(cx, move |b| b.dht_bootstrap = nodes);
        }
    }

    /// Enter in the password box: the lock's new password (its hash is kept, not the text).
    pub(super) fn commit_lock_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.text_of(Key::LockPw, cx);
        if typed.chars().count() < 4 {
            self.set_error(
                Key::LockPw,
                Some(L("Use at least 4 characters.", "Нужно хотя бы 4 символа.").to_owned()),
                cx,
            );
            return;
        }
        let hash = bolttorrent_services::behaviour::hash_password(&typed);
        self.reset(Key::LockPw, String::new(), window, cx);
        self.edit_app(cx, move |a| a.behaviour.lock_hash = Some(hash));
        self.model.update(cx, |m, cx| {
            m.toast(
                L(
                    "Password set. Ctrl+Alt+L locks the window.",
                    "Пароль задан. Ctrl+Alt+L блокирует окно.",
                )
                .to_owned(),
                ToastTone::Ok,
                None,
                None,
                cx,
            )
        });
    }

    /// Lock password row (General → Confirmations & Window).
    pub(super) fn lock_row(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let b = &app.behaviour;
        let has = b.lock_hash.is_some();
        let placeholder = if has {
            L("New password", "Новый пароль")
        } else {
            L("Password", "Пароль")
        };
        if !self.fields.contains_key(&Key::LockPw) {
            // Made once, as a password box.
            let state = self.field(Key::LockPw, None, placeholder, window, cx);
            state.update(cx, |s, cx| s.set_masked(true, window, cx));
        }
        let (boxed, error) = self.input(
            Key::LockPw,
            None,
            placeholder,
            false,
            Some(180.),
            32.,
            p,
            window,
            cx,
        );
        let hint = match (error, has) {
            (Some(e), _) => (SharedString::from(e), p.red),
            (None, true) => (
                L(
                    "Set. Ctrl+Alt+L or Tools → Lock covers the window until the password is typed. Enter saves a new one.",
                    "Задан. Ctrl+Alt+L или «Сервис → Заблокировать» закрывает окно, пока не введён пароль. Enter сохраняет новый.",
                )
                .into(),
                p.text_3,
            ),
            (None, false) => (
                L(
                    "Type a password and press Enter. Only its hash is kept.",
                    "Введите пароль и нажмите Enter. Хранится только его хеш.",
                )
                .into(),
                p.text_3,
            ),
        };
        let mut lock_row = div().flex().items_center().gap(px(8.)).child(boxed);
        if has {
            lock_row = lock_row.child(
                btn(
                    "set-lock-clear",
                    Btn::Caution,
                    Size::Sm,
                    None,
                    L("Remove", "Убрать"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| a.behaviour.lock_hash = None)
                })),
            );
        }
        ui::row(p)
            .child(ui::label(
                L("Lock password", "Пароль блокировки"),
                Some(hint),
                p,
            ))
            .child(lock_row)
    }

    /// Log → "Log file": qBittorrent's file with its backups and their age.
    pub(super) fn log_file(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let lf = &app.behaviour.log_file;
        let dir = lf.dir(std::path::Path::new(&app.data_dir));
        let dir_text = dir.join(bolttorrent_services::log_file::FILE_NAME);
        let mut body = div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Log file", "Файл журнала"), false, p))
            .child(ui::toggle_row(
                ui::check_label(
                    "set-log-file",
                    lf.enabled,
                    L("Write the log to a file", "Записывать журнал в файл"),
                    Some(dir_text.display().to_string().into()),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| {
                        a.behaviour.log_file.enabled = !a.behaviour.log_file.enabled
                    })
                })),
                p,
            ));
        if !lf.enabled {
            return body;
        }
        let dir_s = dir.display().to_string();
        body = body
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Log folder", "Папка журнала"),
                        Some((dir_s.clone().into(), p.text_3)),
                        p,
                    ))
                    .child(
                        ui::icon_btn(
                            "set-log-dir",
                            glyph::FOLDER,
                            L("Open the folder", "Открыть папку"),
                            p,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let dir = dir_s.clone();
                            this.call(
                                L("Couldn't open the folder", "Не удалось открыть папку"),
                                cx,
                                move |b| b.reveal(&dir),
                            );
                        })),
                    ),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "set-log-backup",
                    lf.backup,
                    L(
                        "Start a new file past a size",
                        "Начинать новый файл по размеру",
                    ),
                    Some(
                        L(
                            "The full file is kept next to it as a backup.",
                            "Полный файл остаётся рядом как резервная копия.",
                        )
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_app(cx, |a| {
                        a.behaviour.log_file.backup = !a.behaviour.log_file.backup
                    })
                })),
                p,
            ));
        if lf.backup {
            body = body.child(
                self.number_row(
                    Key::LogBackupKib,
                    L("Back up after", "Копия после"),
                    L(
                        "65 KB, as qBittorrent does by default.",
                        "65 КБ — как в qBittorrent по умолчанию.",
                    )
                    .into(),
                    Some(lf.backup_kib),
                    L("KB", "КБ"),
                    "65",
                    p,
                    window,
                    cx,
                ),
            );
        }
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-log-delete",
                lf.delete_old,
                L("Delete old backups", "Удалять старые копии"),
                Some(
                    L(
                        "Backups older than the age below go when a new one starts.",
                        "Копии старше указанного срока удаляются, когда начинается новая.",
                    )
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.edit_app(cx, |a| {
                    a.behaviour.log_file.delete_old = !a.behaviour.log_file.delete_old
                })
            })),
            p,
        ));
        if lf.delete_old {
            let units = [AgeUnit::Days, AgeUnit::Months, AgeUnit::Years];
            let labels: Vec<String> = units
                .iter()
                .map(|u| {
                    // In agreement with the number beside it: 1 month, 2 months.
                    let n = u64::from(lf.keep);
                    match u {
                        AgeUnit::Days => plural(n, ["day", "days"], ["день", "дня", "дней"]),
                        AgeUnit::Months => plural(
                            n,
                            ["month", "months"],
                            ["месяц", "месяца", "месяцев"],
                        ),
                        AgeUnit::Years => plural(n, ["year", "years"], ["год", "года", "лет"]),
                    }
                    .to_owned()
                })
                .collect();
            let chosen = units.iter().position(|u| *u == lf.unit).unwrap_or(1);
            let pick: OnPick<Self> = Rc::new(move |this: &mut Self, i, _, cx| {
                let Some(u) = units.get(i).copied() else {
                    return;
                };
                this.edit_app(cx, move |a| a.behaviour.log_file.unit = u);
            });
            let open = self.menus.open == Some("set-log-unit");
            let unit = select(
                "set-log-unit",
                &labels,
                chosen,
                30.,
                p,
                window,
                cx,
                |this: &mut Self| &mut this.menus,
                pick,
                open,
            );
            let row = self.number_row(
                Key::LogKeep,
                L("Older than", "Старше"),
                match lang() {
                    Lang::En => "Counted from the backup's last change.",
                    Lang::Ru => "Считается от последнего изменения копии.",
                }
                .into(),
                Some(lf.keep),
                "",
                "1",
                p,
                window,
                cx,
            );
            body = body.child(row.child(unit));
        }
        body
    }
}
