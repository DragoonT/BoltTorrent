//! «Уведомления» (Notifications) and «RSS» in Settings: qBittorrent 5.3's notification
//! switches, "Run external program" on torrent added and finished with its parameters, e-mail
//! on download completion with a test e-mail, and the RSS options (fetching, the interval,
//! articles per feed, auto-download, the smart episode filter). The values come from
//! `Backend::alerts` / `rss_options` when the section opens and go back whole with each change.

use std::collections::HashMap;

use gpui_kit::component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, Hsla, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div, prelude::FluentBuilder as _, px,
};

use super::{Key, SettingsView, Turns, newest, tr, ui};
use crate::{
    api::{Alerts, AppSettings, MailSecurity, RssOptions},
    i18n::L,
    theme::{self, Palette, glyph},
    views::dialogs::{Btn, Size, btn, input_frame, spinner},
};

/// A switch kept in the window's own settings: id, value, title, hint, the field.
type AppToggle = (
    &'static str,
    bool,
    &'static str,
    &'static str,
    fn(&mut AppSettings) -> &mut bool,
);

/// What the settings search finds Notifications by.
pub const ALERTS_KEYWORDS: &str = "notifications notify added finished complete error tracker io e-mail email mail smtp ssl tls starttls password test external program run console parameters уведомления добавлена готова ошибка трекер почта письмо пароль проверка программа запуск консоль параметры";
/// What the settings search finds RSS by.
pub const RSS_KEYWORDS: &str = "rss feeds articles refresh interval auto download smart episode filter repack proper ленты статьи обновление автозагрузка умный фильтр эпизодов";

/// The one-line boxes of the two pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ABox {
    OnAdded,
    From,
    To,
    Server,
    User,
    Password,
    RssMins,
    MaxArticles,
}

/// What the pages keep between frames.
#[derive(Default)]
pub(super) struct AlertsPage {
    alerts: Option<Alerts>,
    rss: Option<RssOptions>,
    /// The settings couldn't be read (else «Loading…» would stay for good).
    failed: bool,
    gen_: u64,
    boxes: HashMap<ABox, Entity<InputState>>,
    synced: HashMap<ABox, String>,
    errors: HashMap<ABox, String>,
    subs: Vec<Subscription>,
    filters: Option<Entity<TextareaState>>,
    filters_synced: Option<String>,
    filters_error: Option<String>,
    /// A test e-mail under way, then its answer: Ok(to whom) or Err(why).
    testing: bool,
    test_result: Option<Result<String, String>>,
    /// The placeholder each box shows, in its language (the password's changes once one is
    /// saved).
    placeholders: HashMap<ABox, (crate::i18n::Lang, String)>,
    /// The SMTP password typed last in this session: the box empties once it is saved, and a
    /// test e-mail sent right after must still use it.
    typed_pw: Option<String>,
    turns: Turns<(Alerts, Option<String>)>,
    rss_turns: Turns<RssOptions>,
}

impl AlertsPage {
    /// The section opens again: the boxes show the saved values again, without errors.
    pub(super) fn forget(&mut self) {
        self.synced.clear();
        self.errors.clear();
        self.filters_synced = None;
        self.filters_error = None;
        if !self.testing {
            self.test_result = None;
        }
    }
}

/// The saved value a box shows.
fn box_value(b: ABox, a: &Alerts, r: &RssOptions, app: &AppSettings) -> String {
    match b {
        ABox::OnAdded => a.run_on_added.clone().unwrap_or_default(),
        ABox::From => a.mail.from.clone(),
        ABox::To => a.mail.to.clone(),
        ABox::Server => a.mail.server.clone(),
        ABox::User => a.mail.username.clone(),
        ABox::Password => String::new(),
        ABox::RssMins => app.rss_refresh_mins.to_string(),
        ABox::MaxArticles => r.max_articles.to_string(),
    }
}

/// An address box: something@something, or several separated by commas.
fn addresses_ok(t: &str, many: bool) -> bool {
    let parts: Vec<&str> = t
        .split([',', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    !parts.is_empty()
        && (many || parts.len() == 1)
        && parts.iter().all(|p| {
            let addr = p
                .rsplit_once('<')
                .map_or(*p, |(_, a)| a.trim_end_matches('>'));
            addr.split_once('@')
                .is_some_and(|(u, d)| !u.is_empty() && d.contains('.') && !d.ends_with('.'))
        })
}

/// The parameters qBittorrent's "Run external program" offers, with their meaning.
pub fn parameters() -> [(&'static str, &'static str); 13] {
    [
        ("%N", L("torrent name", "название раздачи")),
        ("%L", L("category", "категория")),
        (
            "%G",
            L("tags (separated by commas)", "метки (через запятую)"),
        ),
        (
            "%F",
            L(
                "content path (the file, or the torrent's folder)",
                "путь к содержимому (файл или папка раздачи)",
            ),
        ),
        (
            "%R",
            L(
                "root path (the torrent's own folder)",
                "корневой путь (своя папка раздачи)",
            ),
        ),
        ("%D", L("save path", "папка сохранения")),
        ("%C", L("number of files", "число файлов")),
        ("%Z", L("torrent size (bytes)", "размер раздачи (байты)")),
        ("%T", L("current tracker", "текущий трекер")),
        ("%I", L("info hash v1", "инфо-хеш v1")),
        (
            "%J",
            L(
                "info hash v2 (\u{201c}-\u{201d} when none)",
                "инфо-хеш v2 («-», если нет)",
            ),
        ),
        ("%K", L("torrent ID", "ID раздачи")),
        ("%H", L("info hash", "инфо-хеш")),
    ]
}

impl SettingsView {
    /// Reads the notification and RSS settings (when either section opens, after a change).
    pub(super) fn load_alerts(&mut self, cx: &mut Context<Self>) {
        self.alerts.gen_ += 1;
        let gen_ = self.alerts.gen_;
        let b = self.model.read(cx).backend();
        let call: crate::api::Call<(Alerts, RssOptions)> =
            Box::pin(futures::future::try_join(b.alerts(), b.rss_options()));
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| {
                if this.alerts.gen_ == gen_ {
                    match got {
                        Ok((a, r)) => {
                            this.alerts.alerts = Some(a);
                            this.alerts.rss = Some(r);
                            this.alerts.failed = false;
                        }
                        Err(_) => {
                            this.alerts.failed =
                                this.alerts.alerts.is_none() || this.alerts.rss.is_none();
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// «Loading…», or what failed and «Try again».
    fn alerts_waiting(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        if self.alerts.failed {
            return div().child(self.read_failed(
                "set-alerts-retry",
                L(
                    "Couldn't read the notification and RSS settings.",
                    "Не удалось прочитать настройки уведомлений и RSS.",
                ),
                p,
                cx,
                |this, cx| this.load_alerts(cx),
            ));
        }
        div().child(ui::cs(L("Loading…", "Загрузка…"), false, p))
    }

    /// Saves the notification settings with one change (`password`: a new SMTP password).
    fn save_alerts(
        &mut self,
        cx: &mut Context<Self>,
        password: Option<String>,
        edit: impl FnOnce(&mut Alerts),
    ) {
        let Some(cur) = self.alerts.alerts.clone() else {
            return;
        };
        let mut next = cur.clone();
        edit(&mut next);
        if next == cur && password.is_none() {
            return;
        }
        if let Some(pw) = &password {
            next.mail.password = (!pw.is_empty()).then(String::new);
        }
        self.alerts.alerts = Some(next.clone());
        // One save at a time, the newest last (a new password waiting is kept), and a reading
        // on its way would show the old value.
        self.alerts.gen_ += 1;
        let merge = |(_, old_pw): (Alerts, Option<String>), (new, new_pw): (Alerts, Option<String>)| {
            (new, new_pw.or(old_pw))
        };
        if let Some(job) = self.alerts.turns.ask((next, password), merge) {
            self.send_alerts(job, cx);
        }
        cx.notify();
    }

    fn send_alerts(&mut self, (next, password): (Alerts, Option<String>), cx: &mut Context<Self>) {
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_alerts(next, password);
            m.act(
                L(
                    "Couldn't save the notification settings",
                    "Не удалось сохранить настройки уведомлений",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            task.await;
            let _ = this.update(cx, |this, cx| match this.alerts.turns.done() {
                Some(job) => this.send_alerts(job, cx),
                None if !this.alerts.rss_turns.busy() => this.load_alerts(cx),
                None => {}
            });
        })
        .detach();
    }

    /// Saves the RSS options with one change.
    fn save_rss(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut RssOptions)) {
        let Some(cur) = self.alerts.rss.clone() else {
            return;
        };
        let mut next = cur.clone();
        edit(&mut next);
        if next == cur {
            return;
        }
        self.alerts.rss = Some(next.clone());
        self.alerts.gen_ += 1;
        if let Some(next) = self.alerts.rss_turns.ask(next, newest) {
            self.send_rss(next, cx);
        }
        cx.notify();
    }

    fn send_rss(&mut self, next: RssOptions, cx: &mut Context<Self>) {
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_rss_options(next);
            m.act(
                L(
                    "Couldn't save the RSS settings",
                    "Не удалось сохранить настройки RSS",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            task.await;
            let _ = this.update(cx, |this, cx| match this.alerts.rss_turns.done() {
                Some(next) => this.send_rss(next, cx),
                None if !this.alerts.turns.busy() => this.load_alerts(cx),
                None => {}
            });
        })
        .detach();
    }

    fn a_box(
        &mut self,
        b: ABox,
        value: String,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if !self.alerts.boxes.contains_key(&b) {
            let state = cx.new(|cx| InputState::new(window, cx).masked(b == ABox::Password));
            self.alerts.subs.push(cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &InputEvent, _, cx| match ev {
                    InputEvent::Blur | InputEvent::PressEnter { .. } => this.commit_a(b, cx),
                    // The error goes once the text is right (a program's, once it is allowed).
                    InputEvent::Change => {
                        let keep = b == ABox::OnAdded
                            && bolttorrent_services::check_program(this.a_text(b, cx).trim()).is_err();
                        if !keep && this.alerts.errors.remove(&b).is_some() {
                            cx.notify();
                        }
                    }
                    InputEvent::Focus => {}
                },
            ));
            self.alerts.boxes.insert(b, state);
        }
        let state = self.alerts.boxes[&b].clone();
        // The placeholder of the current language, and of the password's state.
        let want = (crate::i18n::lang(), placeholder.to_owned());
        if self.alerts.placeholders.get(&b) != Some(&want) {
            state.update(cx, |s, cx| s.set_placeholder(want.1.clone(), window, cx));
            self.alerts.placeholders.insert(b, want);
        }
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        if !focused && self.alerts.synced.get(&b) != Some(&value) {
            state.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
            self.alerts.synced.insert(b, value);
            self.alerts.errors.remove(&b);
        }
        state
    }

    fn a_text(&self, b: ABox, cx: &Context<Self>) -> String {
        self.alerts
            .boxes
            .get(&b)
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default()
    }

    /// A box was left (or Enter pressed): check and save.
    fn commit_a(&mut self, b: ABox, cx: &mut Context<Self>) {
        let t = self.a_text(b, cx).trim().to_owned();
        let bad = |this: &mut Self, e: &str, cx: &mut Context<Self>| {
            this.alerts.errors.insert(b, e.to_owned());
            cx.notify();
        };
        match b {
            ABox::OnAdded => {
                // A program the app would refuse stays in the box with the reason, instead of
                // a toast and the old command back.
                if let Err(e) = bolttorrent_services::check_program(&t) {
                    return bad(self, &e, cx);
                }
                let next = (!t.is_empty()).then_some(t);
                self.save_alerts(cx, None, |a| a.run_on_added = next);
            }
            ABox::From => {
                if !t.is_empty() && !addresses_ok(&t, false) {
                    return bad(
                        self,
                        L(
                            "One address, like bolttorrent@example.org",
                            "Один адрес, например bolttorrent@example.org",
                        ),
                        cx,
                    );
                }
                self.save_alerts(cx, None, |a| a.mail.from = t);
            }
            ABox::To => {
                if !t.is_empty() && !addresses_ok(&t, true) {
                    return bad(
                        self,
                        L(
                            "Addresses separated by commas, like me@example.org, family@example.org",
                            "Адреса через запятую, например me@example.org, family@example.org",
                        ),
                        cx,
                    );
                }
                self.save_alerts(cx, None, |a| a.mail.to = t);
            }
            ABox::Server => {
                let port_ok = match t.rsplit_once(':') {
                    Some((h, p)) if !h.contains(':') || h.ends_with(']') => {
                        p.parse::<u16>().is_ok_and(|p| p > 0)
                    }
                    _ => true,
                };
                if t.contains(char::is_whitespace) || !port_ok {
                    return bad(
                        self,
                        L(
                            "A server like smtp.example.org, or smtp.example.org:587",
                            "Сервер вроде smtp.example.org или smtp.example.org:587",
                        ),
                        cx,
                    );
                }
                self.save_alerts(cx, None, |a| a.mail.server = t);
            }
            ABox::User => self.save_alerts(cx, None, |a| a.mail.username = t),
            ABox::Password => {
                // an empty box keeps the saved password; the cross button removes it
                let typed = self.a_text(b, cx);
                if !typed.is_empty() {
                    self.alerts.typed_pw = Some(typed.clone());
                    self.save_alerts(cx, Some(typed), |_| {});
                    // the next frame empties the box (it is no longer focused then)
                    self.alerts.synced.remove(&b);
                }
            }
            ABox::RssMins => match t.parse::<u32>() {
                Ok(n) if (1..=10_080).contains(&n) => {
                    self.edit_app(cx, move |a| a.rss_refresh_mins = n);
                }
                _ => bad(
                    self,
                    L(
                        "Minutes, from 1 to 10080 (a week)",
                        "Минуты, от 1 до 10080 (неделя)",
                    ),
                    cx,
                ),
            },
            ABox::MaxArticles => match t.parse::<u32>() {
                Ok(n) if n <= bolttorrent_services::MAX_MAX_ARTICLES => {
                    self.save_rss(cx, move |r| r.max_articles = n);
                }
                _ => bad(
                    self,
                    &tr(
                        format!(
                            "A whole number from 0 to {}",
                            bolttorrent_services::MAX_MAX_ARTICLES
                        ),
                        format!(
                            "Целое число от 0 до {}",
                            bolttorrent_services::MAX_MAX_ARTICLES
                        ),
                    ),
                    cx,
                ),
            },
        }
    }

    /// A row with a box on the right and its hint (or error) under the title.
    #[allow(clippy::too_many_arguments)]
    fn a_row(
        &mut self,
        b: ABox,
        title: &str,
        hint: String,
        placeholder: &str,
        width: f32,
        value: String,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = self.a_box(b, value, placeholder, window, cx);
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.alerts.errors.get(&b).cloned();
        let line: (SharedString, Hsla) = match &error {
            Some(e) => (e.clone().into(), p.red),
            None => (hint.into(), p.text_3),
        };
        ui::row(p)
            .child(ui::label(title.to_owned(), Some(line), p))
            .child(ui::input_box(
                &state,
                focused,
                error.is_some(),
                b != ABox::Password,
                Some(width),
                32.,
                p,
            ))
    }

    /// A switch of the notification settings.
    #[allow(clippy::too_many_arguments)]
    fn a_toggle(
        &mut self,
        id: &'static str,
        on: bool,
        title: &str,
        hint: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
        flip: fn(&mut Alerts),
    ) -> Div {
        ui::toggle_row(
            ui::check_label(
                id,
                on,
                title.to_owned(),
                Some(hint.to_owned().into()),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| this.save_alerts(cx, None, flip))),
            p,
        )
    }

    fn send_test(&mut self, cx: &mut Context<Self>) {
        let Some(a) = self.alerts.alerts.clone() else {
            return;
        };
        // The box, or what was typed in it last (it empties once the password is saved, and
        // the press on this button is what made it save).
        let typed = self.a_text(ABox::Password, cx);
        let password = (!typed.is_empty())
            .then_some(typed)
            .or_else(|| self.alerts.typed_pw.clone());
        self.alerts.testing = true;
        self.alerts.test_result = None;
        let call = self
            .model
            .read(cx)
            .backend()
            .send_test_mail(a.mail, password);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = call.await;
            let _ = this.update(cx, |this, cx| {
                this.alerts.testing = false;
                this.alerts.test_result = Some(r.map_err(|e| format!("{e:#}")));
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// «Уведомления»: the switches, the programs, the e-mail.
    pub(super) fn notifications(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(a) = self.alerts.alerts.clone() else {
            return self.alerts_waiting(p, cx);
        };
        let r = self.alerts.rss.clone().unwrap_or_default();
        let mut body = div().flex().flex_col();

        // ---- notifications ------------------------------------------------------------------
        body = body.child(ui::sub(
            L("Windows notifications", "Уведомления Windows"),
            true,
            p,
        ));
        body = body.child(self.a_toggle(
            "set-al-show",
            a.show,
            L("Show notifications", "Показывать уведомления"),
            L(
                "Off: BoltTorrent shows no Windows notifications at all; the switches below wait.",
                "Выключено: BoltTorrent совсем не показывает уведомлений Windows; переключатели ниже ждут.",
            ),
            p,
            window,
            cx,
            |a| a.show = !a.show,
        ));
        let dim = !a.show;
        let app_toggles: [AppToggle; 2] = [
            (
                "set-notify-done",
                app.notify_done,
                L("Download finished", "Загрузка завершена"),
                L(
                    "For each finished Intake download, with buttons to open its folder.",
                    "О каждой готовой загрузке Приёмной, с кнопкой «Открыть папку».",
                ),
                |a| &mut a.notify_done,
            ),
            (
                "set-notify-adapter",
                app.notify_adapter,
                L("Air stopped", "Эфир встал"),
                L(
                    "When the adapter disappears and Air stops seeding.",
                    "Когда адаптер пропал и Эфир перестал раздавать.",
                ),
                |a| &mut a.notify_adapter,
            ),
        ];
        body = body.child(
            self.a_toggle(
                "set-al-added",
                a.added,
                L("Torrent added", "Раздача добавлена"),
                L(
                    "For every torrent added to Intake or Air, also by RSS, watch folders and links.",
                    "О каждой раздаче, добавленной в Приёмную или Эфир, в том числе из RSS, папок слежения и по ссылкам.",
                ),
                p,
                window,
                cx,
                |a| a.added = !a.added,
            )
            .when(dim, |d| d.opacity(0.55)),
        );
        for (id, on, title, text, flag) in app_toggles {
            body = body.child(
                ui::toggle_row(
                    ui::check_label(id, on, title, Some(text.to_owned().into()), p, window, cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit_app(cx, |a| {
                                let f = flag(a);
                                *f = !*f;
                            })
                        }),
                    ),
                    p,
                )
                .when(dim, |d| d.opacity(0.55)),
            );
        }
        body = body.child(
            self.a_toggle(
                "set-al-io",
                a.io_errors,
                L("Torrent errors", "Ошибки раздач"),
                L(
                    "When a torrent stops on a file or disk error (read, write, missing files).",
                    "Когда раздача встала из-за ошибки файлов или диска (чтение, запись, нет файлов).",
                ),
                p,
                window,
                cx,
                |a| a.io_errors = !a.io_errors,
            )
            .when(dim, |d| d.opacity(0.55)),
        );
        body = body.child(
            self.a_toggle(
                "set-al-tracker",
                a.tracker_errors,
                L("Tracker errors", "Ошибки трекеров"),
                L(
                    "When a tracker answers with an error; at most once an hour for a torrent.",
                    "Когда трекер ответил ошибкой; не чаще раза в час для одной раздачи.",
                ),
                p,
                window,
                cx,
                |a| a.tracker_errors = !a.tracker_errors,
            )
            .when(dim, |d| d.opacity(0.55)),
        );

        // ---- external programs --------------------------------------------------------------
        body = body.child(ui::sub(
            L("Run external program", "Запуск внешней программы"),
            false,
            p,
        ));
        body = body.child(
            self.a_row(
                ABox::OnAdded,
                L("On torrent added", "При добавлении раздачи"),
                L(
                    "Empty means off. A command line with parameters, see below.",
                    "Пусто — выключено. Командная строка с параметрами, см. ниже.",
                )
                .to_owned(),
                "\"C:\\Tools\\added.exe\" \"%N\" \"%L\"",
                380.,
                box_value(ABox::OnAdded, &a, &r, app),
                p,
                window,
                cx,
            ),
        );
        body = body.child(self.text_block(
            Key::RunOnDone,
            L("On torrent finished", "При завершении загрузки"),
            L(
                "Empty means off. %F is the content path, as in qBittorrent; the save folder is %D.",
                "Пусто — выключено. %F — путь к содержимому, как в qBittorrent; папка сохранения — %D.",
            )
            .to_owned()
            .into(),
            app.run_on_done.clone(),
            "\"C:\\Tools\\done.exe\" \"%N\" \"%F\"",
            None,
            p,
            window,
            cx,
        ));
        let script_warning = [
            a.run_on_added.as_deref().unwrap_or(""),
            app.run_on_done.as_deref().unwrap_or(""),
        ]
        .into_iter()
        .find_map(bolttorrent_services::program_warning);
        if let Some(w) = script_warning {
            body = body.child(ui::block_small(w, p.amber).mb(px(6.)));
        }
        body = body.child(self.a_toggle(
            "set-al-console",
            a.console,
            L("Show console window", "Показывать окно консоли"),
            L(
                "For a .cmd, .bat or another console program. Off: it runs without a window.",
                "Для .cmd, .bat и других консольных программ. Выключено: они работают без окна.",
            ),
            p,
            window,
            cx,
            |a| a.console = !a.console,
        ));
        let mut help = div()
            .mt(px(4.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(ui::title(
                L(
                    "Supported parameters (case sensitive)",
                    "Параметры (с учётом регистра)",
                ),
                p,
            ));
        let params = parameters();
        let mut grid = div().mt(px(6.)).flex().flex_wrap().gap_y(px(3.));
        for (k, v) in params {
            grid = grid.child(
                div()
                    .w(px(330.))
                    .flex()
                    .gap(px(8.))
                    .text_size(theme::fs(12.))
                    .line_height(theme::fs(17.))
                    .child(
                        div()
                            .w(px(26.))
                            .flex_shrink_0()
                            .font_family(theme::font_mono())
                            .text_color(p.text)
                            .child(k),
                    )
                    .child(div().text_color(p.text_2).child(v)),
            );
        }
        help = help.child(grid).child(ui::block_small(
            L(
                "Each value stays one argument even with spaces; quotes around a parameter (\"%N\") work too. The values also come as BOLTTORRENT_NAME, BOLTTORRENT_FOLDER, BOLTTORRENT_HASH, BOLTTORRENT_CONTENT, BOLTTORRENT_CATEGORY and BOLTTORRENT_TAGS. cmd.exe, PowerShell and other shells are refused as the program: point it at your own .exe, .cmd or .bat. Script hosts (python, wscript, bash, node…) get no names or paths in their arguments, only in these variables, because they can run an argument as code.",
                "Каждое значение остаётся одним аргументом, даже с пробелами; кавычки вокруг параметра, например \"%N\", тоже работают. Значения приходят и в переменных BOLTTORRENT_NAME, BOLTTORRENT_FOLDER, BOLTTORRENT_HASH, BOLTTORRENT_CONTENT, BOLTTORRENT_CATEGORY и BOLTTORRENT_TAGS. cmd.exe, PowerShell и другие оболочки программой не принимаются: укажите свой .exe, .cmd или .bat. Интерпретаторы скриптов (python, wscript, bash, node…) получают названия и пути только в этих переменных, не в аргументах: аргумент они могут выполнить как код.",
            ),
            p.text_3,
        ).mt(px(6.)));
        body = body.child(
            div()
                .mb(px(8.))
                .px(px(16.))
                .py(px(13.))
                .rounded(theme::r(10.))
                .bg(p.raise)
                .border_1()
                .border_color(p.line)
                .child(help),
        );

        // ---- e-mail -------------------------------------------------------------------------
        body = body.child(ui::sub(
            L("E-mail on download completion", "Письмо о готовой загрузке"),
            false,
            p,
        ));
        body = body.child(self.a_toggle(
            "set-al-mail",
            a.mail.enabled,
            L("Send an e-mail when a download finishes", "Присылать письмо, когда загрузка готова"),
            L(
                "Name, size, folder and how long it took. Sent over the regular network, never through Air's adapter.",
                "Название, размер, папка и сколько качалось. Уходит через обычную сеть, никогда через адаптер Эфира.",
            ),
            p,
            window,
            cx,
            |a| a.mail.enabled = !a.mail.enabled,
        ));
        body = body.child(self.a_row(
            ABox::From,
            L("From", "От кого"),
            L("The sender's address.", "Адрес отправителя.").to_owned(),
            "bolttorrent@example.org",
            320.,
            box_value(ABox::From, &a, &r, app),
            p,
            window,
            cx,
        ));
        body = body.child(
            self.a_row(
                ABox::To,
                L("To", "Кому"),
                L(
                    "One or more addresses, separated by commas.",
                    "Один или несколько адресов через запятую.",
                )
                .to_owned(),
                "me@example.org, family@example.org",
                320.,
                box_value(ABox::To, &a, &r, app),
                p,
                window,
                cx,
            ),
        );
        body = body.child(self.a_row(
            ABox::Server,
            L("SMTP server", "SMTP-сервер"),
            tr(
                format!(
                    "Without a port: {} for this security.",
                    a.mail.security.default_port()
                ),
                format!(
                    "Без порта: {} для этой защиты.",
                    a.mail.security.default_port()
                ),
            ),
            "smtp.example.org:587",
            320.,
            box_value(ABox::Server, &a, &r, app),
            p,
            window,
            cx,
        ));
        let mut sec = ui::seg(p);
        for (i, (v, label)) in [
            (MailSecurity::None, L("None", "Нет")),
            (MailSecurity::StartTls, "STARTTLS"),
            (MailSecurity::Tls, "SSL/TLS"),
        ]
        .into_iter()
        .enumerate()
        {
            let now = a.mail.security;
            sec = sec.child(
                ui::seg_item(format!("set-al-sec-{i}"), label, v == now, p).on_click(cx.listener(
                    move |this, _, _, cx| this.save_alerts(cx, None, move |a| a.mail.security = v),
                )),
            );
        }
        body = body.child(
            ui::row(p)
                .child(ui::label(
                    L("Secure connection", "Защищённое соединение"),
                    Some((
                        L(
                            "STARTTLS: port 587 or 25. SSL/TLS: port 465. None only for a server on this computer or network.",
                            "STARTTLS — порт 587 или 25. SSL/TLS — порт 465. «Нет» — только для сервера на этом компьютере или в своей сети.",
                        )
                        .into(),
                        p.text_3,
                    )),
                    p,
                ))
                .child(sec),
        );
        body = body.child(self.a_toggle(
            "set-al-auth",
            a.mail.auth,
            L("Authentication", "Вход на сервер"),
            L(
                "The password is kept encrypted for your Windows user (DPAPI), never as plain text.",
                "Пароль хранится зашифрованным для вашей учётной записи Windows (DPAPI), а не открытым текстом.",
            ),
            p,
            window,
            cx,
            |a| a.mail.auth = !a.mail.auth,
        ));
        if a.mail.auth {
            body = body.child(self.a_row(
                ABox::User,
                L("Username", "Имя пользователя"),
                L("Often the whole address.", "Часто это весь адрес.").to_owned(),
                "me@example.org",
                320.,
                box_value(ABox::User, &a, &r, app),
                p,
                window,
                cx,
            ));
            let saved = a.mail.password.is_some();
            let mut pw = self.a_row(
                ABox::Password,
                L("Password", "Пароль"),
                if saved {
                    L(
                        "Saved. Type a new one to replace it.",
                        "Сохранён. Введите новый, чтобы заменить.",
                    )
                } else {
                    L("Not saved yet.", "Пока не сохранён.")
                }
                .to_owned(),
                if saved {
                    "••••••••"
                } else {
                    ""
                },
                if saved { 284. } else { 320. },
                String::new(),
                p,
                window,
                cx,
            );
            if saved {
                pw = pw.child(
                    ui::icon_btn(
                        "set-al-pw-x",
                        glyph::CANCEL,
                        L("Forget the password", "Забыть пароль"),
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.alerts.typed_pw = None;
                        this.save_alerts(cx, Some(String::new()), |_| {})
                    })),
                );
            }
            body = body.child(pw);
        }
        let mut test = div().mb(px(8.)).flex().items_center().gap(px(10.)).child(
            btn(
                "set-al-test",
                Btn::Ghost,
                Size::Md,
                None,
                L("Send test e-mail", "Отправить проверочное письмо"),
                self.alerts.testing,
                p,
            )
            .when(!self.alerts.testing, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.send_test(cx)))
            }),
        );
        if self.alerts.testing {
            test = test.child(spinner("set-al-testing", 14., p));
        }
        match &self.alerts.test_result {
            Some(Ok(to)) => {
                test = test.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(theme::fs(12.))
                        .text_color(p.green)
                        .child(crate::views::dialogs::glyph_el(glyph::CHECK, 11.))
                        .child(tr(format!("Sent to {to}"), format!("Отправлено: {to}"))),
                )
            }
            Some(Err(e)) => {
                test = test.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(theme::fs(12.))
                        .line_height(theme::fs(16.))
                        .text_color(p.red)
                        .child(tr(format!("Not sent: {e}"), format!("Не отправлено: {e}"))),
                )
            }
            None => {}
        }
        body.child(test)
    }

    /// The smart filter's expressions, one a line; saved when the box is left.
    fn filters_box(
        &mut self,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if self.alerts.filters.is_none() {
            let state = cx.new(|cx| TextareaState::new(window, cx).rows(4).soft_wrap(false));
            self.alerts.subs.push(cx.subscribe_in(
                &state,
                window,
                |this, s, ev: &InputEvent, _, cx| match ev {
                    InputEvent::Blur => {
                        let text = s.read(cx).value().to_string();
                        let list: Vec<String> = text
                            .lines()
                            .map(|l| l.trim().to_owned())
                            .filter(|l| !l.is_empty())
                            .collect();
                        match bolttorrent_services::validate_smart_filters(&list) {
                            Ok(()) => {
                                this.alerts.filters_error = None;
                                this.save_rss(cx, move |r| r.smart_filters = list);
                            }
                            Err(e) => {
                                this.alerts.filters_error = Some(e.to_string());
                                cx.notify();
                            }
                        }
                    }
                    InputEvent::Change if this.alerts.filters_error.take().is_some() => {
                        cx.notify();
                    }
                    _ => {}
                },
            ));
            self.alerts.filters = Some(state);
        }
        let Some(state) = self.alerts.filters.clone() else {
            unreachable!("the box was just made")
        };
        let focused = state.read(cx).focus_handle(cx).contains_focused(window, cx);
        if !focused && self.alerts.filters_synced.as_deref() != Some(value) {
            state.update(cx, |s, cx| s.set_value(value.to_owned(), window, cx));
            self.alerts.filters_synced = Some(value.to_owned());
        }
        state
    }

    /// «RSS»: fetching, the interval, articles per feed, auto-download, the smart filter.
    pub(super) fn rss_settings(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (Some(a), Some(r)) = (self.alerts.alerts.clone(), self.alerts.rss.clone()) else {
            return self.alerts_waiting(p, cx);
        };
        let mut body = div().flex().flex_col();
        body = body.child(ui::sub(L("Reader", "Чтение лент"), true, p));
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-rss-fetch",
                r.fetching,
                L("Enable fetching RSS feeds", "Проверять RSS-ленты"),
                Some(
                    L(
                        "Off: feeds are checked only when you press Refresh in the RSS window.",
                        "Выключено: ленты проверяются, только когда вы нажмёте «Обновить» в окне RSS.",
                    )
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.save_rss(cx, |r| r.fetching = !r.fetching))),
            p,
        ));
        body = body.child(self.a_row(
            ABox::RssMins,
            L("Feeds refresh interval", "Как часто проверять ленты"),
            L(
                "Minutes. A feed that keeps failing waits twice as long each time, at most a day.",
                "В минутах. Лента, которая не открывается, ждёт каждый раз вдвое дольше, но не больше суток.",
            )
            .to_owned(),
            "30",
            120.,
            box_value(ABox::RssMins, &a, &r, app),
            p,
            window,
            cx,
        ));
        body = body.child(
            self.a_row(
                ABox::MaxArticles,
                L(
                    "Maximum number of articles per feed",
                    "Сколько записей хранить в ленте",
                ),
                L(
                    "The newest are kept. 0 keeps none.",
                    "Хранятся самые новые. 0 — не хранить.",
                )
                .to_owned(),
                "300",
                120.,
                box_value(ABox::MaxArticles, &a, &r, app),
                p,
                window,
                cx,
            ),
        );

        body = body.child(ui::sub(L("Downloader", "Автозагрузка"), false, p));
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-rss-auto",
                r.auto_download,
                L(
                    "Enable auto downloading of RSS torrents",
                    "Скачивать по правилам RSS",
                ),
                Some(
                    L(
                        "The rules add matching items to Intake by themselves. Air never uses RSS.",
                        "Правила сами добавляют подходящие записи в Приёмную. Эфир RSS не использует.",
                    )
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(
                cx.listener(|this, _, _, cx| this.save_rss(cx, |r| r.auto_download = !r.auto_download)),
            ),
            p,
        ));
        body = body.child(ui::toggle_row(
            ui::check_label(
                "set-rss-repack",
                r.download_repacks,
                L(
                    "Download REPACK/PROPER episodes",
                    "Скачивать эпизоды REPACK/PROPER",
                ),
                Some(
                    L(
                        "The smart episode filter takes a repack of an episode it already took.",
                        "Умный фильтр эпизодов возьмёт исправленный выпуск уже скачанного эпизода.",
                    )
                    .into(),
                ),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.save_rss(cx, |r| r.download_repacks = !r.download_repacks)
            })),
            p,
        ));
        let filters = self.filters_box(&r.smart_filters.join("\n"), window, cx);
        let focused = filters.focus_handle(cx).contains_focused(window, cx);
        let err = self.alerts.filters_error.clone();
        let is_default = r.smart_filters
            == bolttorrent_services::DEFAULT_SMART_FILTERS
                .iter()
                .map(|s| (*s).to_owned())
                .collect::<Vec<_>>();
        body = body.child(
            ui::block(p)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(ui::title(
                            L("Smart episode filter", "Умный фильтр эпизодов"),
                            p,
                        ))
                        .when(!is_default, |d| {
                            d.child(
                                btn(
                                    "set-rss-filters-reset",
                                    Btn::Ghost,
                                    Size::Sm,
                                    None,
                                    L("As in qBittorrent", "Как в qBittorrent"),
                                    false,
                                    p,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    // The defaults are right: an error about the old text goes.
                                    this.alerts.filters_error = None;
                                    this.save_rss(cx, |r| {
                                        r.smart_filters = bolttorrent_services::DEFAULT_SMART_FILTERS
                                            .iter()
                                            .map(|s| (*s).to_owned())
                                            .collect()
                                    })
                                })),
                            )
                        }),
                )
                .child(
                    // The press stays here, as in `ui::input`: the card would take the focus
                    // back from the box on its way up.
                    gpui_kit::InteractiveElement::on_mouse_down(
                        input_frame(focused, err.is_some(), p).font_family(theme::font_mono()),
                        gpui_kit::MouseButton::Left,
                        |_, _, cx| cx.stop_propagation(),
                    )
                    .child(
                            Textarea::new(&filters)
                                .appearance(false)
                                .bordered(false)
                                .font_family(theme::font_mono())
                                .text_size(theme::fs(12.5))
                                .line_height(theme::fs(19.))
                                .h(px(4. * 19. + 16.)),
                        ),
                )
                .child(match err {
                    Some(e) => ui::block_small(e, p.red),
                    None => ui::block_small(
                        L(
                            "Regular expressions, one a line, that find the episode in a title: S01E02, 1x02, a date like 2026.12.11. A rule with the smart filter takes each episode once. Saved when you leave the box.",
                            "Регулярные выражения по одному в строке: по ним в названии находится эпизод — S01E02, 1x02, дата вроде 2026.12.11. Правило с умным фильтром берёт каждый эпизод один раз. Сохраняется, когда уходите из поля.",
                        ),
                        p.text_3,
                    ),
                }),
        );
        body.child(
            div().mt(px(12.)).flex().child(
                btn(
                    "set-rss-open",
                    Btn::Ghost,
                    Size::Md,
                    Some(glyph::PAGE),
                    L("Open RSS feeds and rules…", "Открыть RSS-ленты и правила…"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| {
                        m.open_settings(false, None, cx);
                        m.open_rss(true, cx);
                    })
                })),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_boxes() {
        assert!(addresses_ok("me@example.org", false));
        assert!(addresses_ok("BoltTorrent <sb@example.org>", false));
        assert!(!addresses_ok("a@example.org, b@example.org", false));
        assert!(addresses_ok("a@example.org; b@example.org", true));
        assert!(!addresses_ok("me@localhost", true));
        assert!(!addresses_ok("not an address", true));
        assert!(!addresses_ok("", true));
    }

    #[test]
    fn every_parameter_is_explained() {
        let keys: Vec<&str> = parameters().iter().map(|(k, _)| *k).collect();
        for k in [
            "%N", "%L", "%G", "%F", "%R", "%D", "%C", "%Z", "%T", "%I", "%J", "%K",
        ] {
            assert!(keys.contains(&k), "{k}");
        }
    }
}
