//! General → «Обновления»: this version and how it stands with a newer one, in a sentence with the
//! one button that is due; what the newer (or this) version brings, which opens in a window of its
//! own (`views::update::news`); and what to do about new versions. The work is
//! `bolttorrent_services::update`; the window's part of it `model_update.rs`.

use gpui_kit::{AnyElement, Context, IntoElement as _, StatefulInteractiveElement as _};

use super::{SettingsView, defaults, ui};
use crate::{
    api::{AppSettings, UpdateFault, UpdateMode, UpdatePhase, UpdatePlace, UpdateView},
    format::{ago, bytes, percent},
    i18n::{L, Lang, lang},
    model::unix_now,
    theme::Palette,
    views::update::{
        foot::release_page,
        say::{Say, Trouble},
        text,
    },
};

/// The row with the version: `--open updates` leads to it.
pub const UPDATE_ROW: &str = "set-update-now";
pub const NOTES_ROW: &str = "set-update-notes";

impl SettingsView {
    pub(super) fn updates(
        &mut self,
        app: &AppSettings,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> ui::Group {
        let m = self.model.read(cx);
        let (v, say) = (m.update.clone(), m.update_say());
        let mode = app.behaviour.updates;
        let default = defaults::window().behaviour.updates;

        // What the state says of a fault itself is not said twice.
        let fault = v
            .fault
            .as_ref()
            .filter(|_| !matches!(say, Say::Trouble(..)))
            .map(fault_words);
        let mut here = ui::Row::new(UPDATE_ROW, format!("BoltTorrent {}", v.current))
            .hint(state_words(&v, &say, unix_now()))
            .error(fault)
            .keywords("update version release github обновление версия выпуск проверить обновить");
        if let Some(button) = self.update_button(&v, &say, mode, p, cx) {
            here = here.control(button);
        }

        // Of the newer version when there is one, else of this one.
        let news = v.found.as_ref().map_or(&v.news, |f| &f.news);
        let first = news.list(lang() == Lang::Ru).first();
        let version = v.found.as_ref().map_or(&v.current, |f| &f.version);
        let title = match lang() {
            Lang::En => format!("What's new in {version}"),
            Lang::Ru => format!("Что нового в\u{a0}{version}"),
        };
        // What it is about in a few words, else its first things.
        let about = first.map(|n| match n.tagline.as_str() {
            "" => {
                let main = n.highlights.iter().take(3).map(|h| text::plain(&h.title));
                main.collect::<Vec<_>>().join(" · ")
            }
            line => line.to_owned(),
        });
        let mut news = ui::Row::new(NOTES_ROW, title)
            .keywords("changelog changes news список изменений новости")
            .control(
                ui::button("set-update-news", Some("newspaper"), L("Show", "Посмотреть"), p).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| {
                            if m.update.found.is_some() {
                                m.show_news(cx)
                            } else {
                                m.open_whats_new(cx)
                            }
                        })
                    }),
                ),
            );
        if let Some(about) = about.filter(|a| !a.is_empty()) {
            news = news.hint(about);
        }

        let modes = [
            (UpdateMode::Auto, L("Install", "Устанавливать")),
            (UpdateMode::Ask, L("Tell me", "Сообщать")),
            (UpdateMode::Off, L("Don't check", "Не проверять")),
        ];
        let what = ui::Row::new("set-update-mode", L("New versions", "Новые версии"))
            .hint(mode_words(mode, v.place))
            .keywords("automatic updates автообновление автоматически сами")
            .control(ui::choice("set-update-mode", &modes, mode, p, |m| {
                Box::new(cx.listener(move |this, _, _, cx| {
                    this.edit_app(cx, |a| a.behaviour.updates = m)
                }))
            }))
            .changed(
                mode != default,
                cx.listener(move |this, _, _, cx| {
                    this.edit_app(cx, |a| a.behaviour.updates = default)
                }),
            );

        ui::Group::new(L("Updates", "Обновления"))
            .icon("package")
            .about(L(
                "BoltTorrent takes new versions from its page on GitHub and checks their signature",
                "BoltTorrent берёт новые версии со своей страницы на GitHub и проверяет их подпись",
            ))
            .row(here)
            .row(news)
            .row(what)
    }

    /// The one thing to do now, if there is one.
    fn update_button(
        &self,
        v: &UpdateView,
        say: &Say,
        mode: UpdateMode,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = "set-update-go";
        let by_hand = |cx: &mut Context<Self>| {
            let page = release_page(self.model.read(cx));
            ui::button(
                id,
                Some("external-link"),
                L("Download from GitHub", "Скачать с\u{a0}GitHub"),
                p,
            )
            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&page)))
            .into_any_element()
        };
        Some(match say {
            Say::Nothing => {
                let checking = v.phase == UpdatePhase::Checking;
                let button =
                    ui::button_if(id, Some("refresh-cw"), L("Check", "Проверить"), !checking, p);
                if checking {
                    button.into_any_element()
                } else {
                    button
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |m, cx| m.check_update(cx))
                        }))
                        .into_any_element()
                }
            }
            Say::Out(_) if v.place == UpdatePlace::Portable => by_hand(cx),
            Say::Out(_) => ui::button(id, Some("download"), L("Download", "Скачать"), p)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.download_update(cx))
                }))
                .into_any_element(),
            // What downloads by itself would begin again in a minute.
            Say::Coming(..) if mode == UpdateMode::Auto => return None,
            Say::Coming(..) => ui::button(id, Some("x"), L("Cancel", "Отменить"), p)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| m.cancel_update(cx))
                }))
                .into_any_element(),
            Say::Ready(_) if v.phase == UpdatePhase::Installing => ui::button_if(
                id,
                Some("refresh-cw"),
                L("Restarting…", "Перезапускаем…"),
                false,
                p,
            )
            .into_any_element(),
            Say::Ready(_) => ui::button(
                id,
                Some("refresh-cw"),
                L("Update and restart", "Обновить и\u{a0}перезапустить"),
                p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| m.install_update(cx))
            }))
            .into_any_element(),
            Say::Trouble(Trouble::Image { .. }, _) => {
                ui::button(id, Some("log-in"), L("Install…", "Установить…"), p)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.model.update(cx, |m, cx| m.open_news(cx))
                    }))
                    .into_any_element()
            }
            Say::Trouble(..) => by_hand(cx),
        })
    }
}

/// How things stand, under the version.
pub fn state_words(v: &UpdateView, say: &Say, now: u64) -> String {
    let size = v.found.as_ref().map(|f| bytes(f.size)).unwrap_or_default();
    let version = say.version().unwrap_or_default();
    match (say, lang()) {
        (Say::Nothing, l) => match (&v.phase, l) {
            (UpdatePhase::Checking, Lang::En) => "Checking…".into(),
            (UpdatePhase::Checking, Lang::Ru) => "Проверяем…".into(),
            (UpdatePhase::Fresh, l) => {
                let at = v.checked_unix.map(|t| ago(t, now)).unwrap_or_default();
                match l {
                    Lang::En => format!("This is the latest version · checked {at}"),
                    Lang::Ru => format!("Это последняя версия · проверено {at}"),
                }
            }
            (_, Lang::En) => "Not checked for a newer version yet".into(),
            (_, Lang::Ru) => "Ещё не проверяли, есть ли версия новее".into(),
        },
        (Say::Out(_), Lang::En) if v.place == UpdatePlace::Portable => format!(
            "Version {version} is out. This is a portable copy: download the new one and replace the files."
        ),
        (Say::Out(_), Lang::Ru) if v.place == UpdatePlace::Portable => format!(
            "Вышла версия {version}. Эта копия переносная: скачайте новую и замените файлы"
        ),
        (Say::Out(_), Lang::En) => format!("Version {version} is out, {size}"),
        (Say::Out(_), Lang::Ru) => format!("Вышла версия {version}, {size}"),
        (Say::Coming(_, part), l) => {
            let part = percent(f64::from(*part));
            match l {
                Lang::En => format!("Downloading version {version}: {part} of {size}"),
                Lang::Ru => format!("Скачиваем версию {version}: {part} из {size}"),
            }
        }
        (Say::Ready(_), Lang::En) => format!(
            "Version {version} is downloaded and checked. BoltTorrent closes for a few seconds, then downloads carry on."
        ),
        (Say::Ready(_), Lang::Ru) => format!(
            "Версия {version} скачана и\u{a0}проверена. BoltTorrent закроется на\u{a0}несколько секунд, загрузки продолжатся"
        ),
        (Say::Trouble(Trouble::Image { .. }, _), _) => L(
            "BoltTorrent runs from the disk image and can't update itself there. Install it into Applications.",
            "BoltTorrent запущен с\u{a0}образа диска и\u{a0}обновляться там не\u{a0}может. Установите его в\u{a0}«Программы»",
        )
        .into(),
        (Say::Trouble(Trouble::NoRight, _), Lang::En) => format!(
            "Version {version} is out, but BoltTorrent may not change its own files in this folder. Download it and install it yourself."
        ),
        (Say::Trouble(Trouble::NoRight, _), Lang::Ru) => format!(
            "Вышла версия {version}, но менять свои файлы в\u{a0}этой папке BoltTorrent не\u{a0}может. Скачайте её и\u{a0}поставьте сами"
        ),
        (Say::Trouble(Trouble::Refused | Trouble::Failed, _), l) => {
            let why = v.fault.as_ref().map(fault_words);
            why.unwrap_or_else(|| match l {
                Lang::En => format!(
                    "Version {version} would not install. Download it and install it yourself."
                ),
                Lang::Ru => format!(
                    "Версия {version} не\u{a0}установилась. Скачайте её и\u{a0}поставьте сами"
                ),
            })
        }
    }
}

fn mode_words(mode: UpdateMode, place: UpdatePlace) -> &'static str {
    match (mode, place) {
        (UpdateMode::Off, _) => L(
            "BoltTorrent never looks by itself. The button above does.",
            "BoltTorrent сам ничего не ищет. Проверить можно кнопкой выше",
        ),
        (_, UpdatePlace::Portable) => L(
            "This is a portable copy: BoltTorrent only tells you about new versions.",
            "Эта копия переносная: о\u{a0}новых версиях BoltTorrent только сообщит",
        ),
        (_, UpdatePlace::Image { .. } | UpdatePlace::NoRight) => L(
            "BoltTorrent can't change its own files here, so it only tells you about new versions.",
            "Менять свои файлы здесь BoltTorrent не\u{a0}может, поэтому о\u{a0}новых версиях только сообщит",
        ),
        (UpdateMode::Auto, _) => L(
            "BoltTorrent downloads them by itself and puts them in when it disturbs nobody: as you quit, at a start, or while the window is hidden.",
            "BoltTorrent сам скачает новую версию и\u{a0}поставит её, когда это не\u{a0}мешает: при выходе, при запуске или пока окно спрятано",
        ),
        (UpdateMode::Ask, _) => L(
            "A button lights up in the title bar. You decide when to download and install.",
            "В\u{a0}заголовке окна загорится кнопка. Когда скачать и\u{a0}поставить, решаете вы",
        ),
    }
}

/// What went wrong and what to do about it.
pub fn fault_words(f: &UpdateFault) -> String {
    match f {
        UpdateFault::Offline(_) => L(
            "Couldn't reach GitHub. Check the connection and try again.",
            "Не удалось связаться с GitHub. Проверьте интернет и повторите.",
        )
        .into(),
        UpdateFault::NoRelease => L(
            "There are no releases on GitHub yet.",
            "На GitHub пока нет готовых выпусков.",
        )
        .into(),
        UpdateFault::Untrusted(_) => L(
            "The update did not pass the signature check, so it was not installed.",
            "Обновление не прошло проверку подписи, поэтому мы его не ставим.",
        )
        .into(),
        UpdateFault::NoSpace => L(
            "Not enough space on the disk with BoltTorrent's data folder.",
            "Мало места на диске, где лежит папка данных BoltTorrent.",
        )
        .into(),
        UpdateFault::Disk(e) => match lang() {
            Lang::En => format!("Couldn't save the update: {e}"),
            Lang::Ru => format!("Не удалось сохранить обновление: {e}"),
        },
        UpdateFault::Moving => L(
            "BoltTorrent is moving files to another folder. Update when that is done.",
            "BoltTorrent переносит файлы в\u{a0}другую папку. Обновите, когда перенос закончится.",
        )
        .into(),
        UpdateFault::NotAllowed => L(
            "The system did not let BoltTorrent change its own files. The version stayed the same.",
            "Система не дала BoltTorrent заменить собственные файлы. Версия осталась прежней.",
        )
        .into(),
        // The installer's exit codes: `bolttorrent_setup::error::code`.
        UpdateFault::Install(Some(3)) => L(
            "BoltTorrent took too long to close, so the version stayed the same. Try again.",
            "BoltTorrent слишком долго закрывался, версия осталась прежней. Попробуйте ещё раз.",
        )
        .into(),
        UpdateFault::Install(Some(8)) => L(
            "Another program holds BoltTorrent's files (an antivirus, perhaps). The version stayed the same.",
            "Файлы BoltTorrent заняты другой программой, например антивирусом. Версия осталась прежней.",
        )
        .into(),
        UpdateFault::Install(Some(6)) => L(
            "Couldn't write BoltTorrent's files. The version stayed the same.",
            "Не удалось записать файлы BoltTorrent. Версия осталась прежней.",
        )
        .into(),
        UpdateFault::Install(Some(11)) => L(
            "The new version did not start, so the previous one was put back.",
            "Новая версия не\u{a0}запустилась, вернулась прежняя.",
        )
        .into(),
        UpdateFault::Install(code) => {
            let code = code.map(|c| format!(" ({c})")).unwrap_or_default();
            match lang() {
                Lang::En => {
                    format!("The update didn't install{code}. The version stayed the same.")
                }
                Lang::Ru => format!("Обновление не установилось{code}. Версия осталась прежней."),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::{FoundUpdate, UpdatePlace},
        i18n::{TEST_LOCK, set_lang},
        views::update::say::say,
    };

    #[test]
    fn the_row_says_where_the_update_stands() {
        let _lang = TEST_LOCK.lock();
        set_lang(Lang::Ru);
        let mut v = UpdateView {
            place: UpdatePlace::Installed,
            found: Some(FoundUpdate {
                version: "2.2.0".into(),
                size: 60 << 20,
                news: Default::default(),
            }),
            ..UpdateView::default()
        };
        let row = |v: &UpdateView, mode| {
            state_words(v, &say(v, &v.phase, mode), 1_800_000_000)
        };
        let words = |v: &UpdateView| row(v, UpdateMode::Ask);
        v.phase = UpdatePhase::Found;
        assert_eq!(words(&v), "Вышла версия 2.2.0, 60,0\u{a0}МБ");
        assert!(row(&v, UpdateMode::Auto).starts_with("Скачиваем"), "it begins by itself");
        v.phase = UpdatePhase::Downloading { done: 15 << 20, total: 60 << 20 };
        assert!(words(&v).starts_with("Скачиваем версию 2.2.0: 25"), "{}", words(&v));
        v.phase = UpdatePhase::Ready;
        v.alone = false;
        assert!(words(&v).contains("не\u{a0}установилась"), "{}", words(&v));
        v.place = UpdatePlace::NoRight;
        assert!(words(&v).contains("не\u{a0}может"));
        v.place = UpdatePlace::Image { can_move: true };
        assert!(words(&v).contains("образа диска"));
        v.place = UpdatePlace::Portable;
        v.alone = true;
        v.phase = UpdatePhase::Found;
        assert!(words(&v).contains("переносная"));
        v.phase = UpdatePhase::Fresh;
        v.found = None;
        v.checked_unix = Some(1_800_000_000 - 300);
        assert_eq!(words(&v), "Это последняя версия · проверено 5 мин назад");
        set_lang(Lang::En);
        assert_eq!(words(&v), "This is the latest version · checked 5 min ago");
    }
}
