//! The row menu (`rowMenu` of List.tsx) and the choices of the two selects, as data: what each
//! entry says and does. The list draws them in one popup (Menu.tsx) and runs the picked one.

use crate::{
    api::{Kind, StateName, Torrent},
    i18n::L,
    model::SortKey,
    theme::glyph,
};

use super::sort::{paused_now, sort_label, sorts};

/// What a row menu entry does to its torrent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAct {
    PauseResume,
    Details,
    OpenFolder,
    Check,
    SaveTorrent,
    AddPeers,
    Options,
    Force,
    CopyMagnet,
    MoveFiles,
    QueueUp,
    QueueDown,
    QueueTop,
    Remove,
}

/// The category filter of the list (`cat` of List.tsx): local to the list, like there.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Cat {
    #[default]
    All,
    None,
    Named(String),
}

impl Cat {
    pub fn passes(&self, t: &Torrent) -> bool {
        match self {
            Cat::All => true,
            Cat::None => t.category.is_none(),
            Cat::Named(c) => t.category.as_deref() == Some(c.as_str()),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Cat::All => L("All categories", "Все категории").to_owned(),
            Cat::None => L("No category", "Без категории").to_owned(),
            Cat::Named(c) => c.clone(),
        }
    }
}

/// What a popup entry does.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Row(RowAct),
    Sort(SortKey),
    Cat(Cat),
}

/// One line of the popup (`MenuItem` of Menu.tsx); `on` marks the chosen value of a select.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub glyph: Option<char>,
    pub hint: Option<&'static str>,
    pub danger: bool,
    pub disabled: bool,
    pub on: bool,
    pub pick: Pick,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Sep,
    Item(Item),
}

impl Entry {
    pub fn item(&self) -> Option<&Item> {
        match self {
            Entry::Item(i) if !i.disabled => Some(i),
            _ => None,
        }
    }
}

fn row(label: &str, g: char, act: RowAct) -> Item {
    Item {
        label: label.to_owned(),
        glyph: Some(g),
        hint: None,
        danger: false,
        disabled: false,
        on: false,
        pick: Pick::Row(act),
    }
}

/// The menu of a row, in the order of `rowMenu`.
pub fn row_menu(t: &Torrent, kind: Kind) -> Vec<Entry> {
    let paused = paused_now(t);
    let pause = if paused {
        if t.state == StateName::Done {
            L("Keep seeding, no limit", "Раздавать дальше, без предела")
        } else {
            L("Resume", "Продолжить")
        }
    } else {
        L("Pause", "Пауза")
    };
    let mut items = vec![
        Entry::Item(Item {
            hint: Some(L("Space", "Пробел")),
            ..row(
                pause,
                if paused { glyph::PLAY } else { glyph::PAUSE },
                RowAct::PauseResume,
            )
        }),
        Entry::Item(Item {
            hint: Some("Enter"),
            ..row(L("Details", "Подробнее"), glyph::INFO, RowAct::Details)
        }),
        Entry::Item(row(
            L("Open folder", "Открыть папку"),
            glyph::FOLDER,
            RowAct::OpenFolder,
        )),
        Entry::Item(row(
            L("Check files", "Проверить файлы"),
            glyph::REFRESH,
            RowAct::Check,
        )),
        Entry::Item(row(
            L("Save .torrent…", "Сохранить .torrent…"),
            glyph::SAVE,
            RowAct::SaveTorrent,
        )),
        Entry::Item(row(
            L("Add peers…", "Добавить пиров…"),
            glyph::PEOPLE,
            RowAct::AddPeers,
        )),
        Entry::Item(row(
            L("Options…", "Настройки раздачи…"),
            glyph::SETTINGS,
            RowAct::Options,
        )),
        Entry::Item(row(
            if t.forced {
                L("Back to the queue", "Вернуть в очередь")
            } else {
                L("Force start", "Запустить вне очереди")
            },
            glyph::PLAY,
            RowAct::Force,
        )),
        Entry::Item(row(
            L("Copy magnet link", "Скопировать magnet-ссылку"),
            glyph::LINK,
            RowAct::CopyMagnet,
        )),
    ];
    if kind == Kind::Intake {
        items.push(Entry::Item(row(
            L("Move files…", "Перенести файлы…"),
            glyph::FOLDER,
            RowAct::MoveFiles,
        )));
    }
    if kind == Kind::Intake && !t.finished && t.queue_pos.is_some() {
        items.push(Entry::Sep);
        items.push(Entry::Item(Item {
            hint: Some("Alt+↑"),
            disabled: t.queue_pos == Some(0),
            ..row(
                L("Move up in queue", "Выше в очереди"),
                glyph::CHEVRON_UP,
                RowAct::QueueUp,
            )
        }));
        items.push(Entry::Item(Item {
            hint: Some("Alt+↓"),
            ..row(
                L("Move down in queue", "Ниже в очереди"),
                glyph::CHEVRON_DOWN,
                RowAct::QueueDown,
            )
        }));
        items.push(Entry::Item(row(
            L("Move to top of queue", "Первой в очереди"),
            glyph::UP,
            RowAct::QueueTop,
        )));
    }
    items.push(Entry::Sep);
    items.push(Entry::Item(Item {
        hint: Some("Del"),
        danger: true,
        ..row(
            if kind == Kind::Air {
                L("Remove from Air…", "Убрать из Эфира…")
            } else {
                L("Remove or delete…", "Убрать или удалить…")
            },
            glyph::DELETE,
            RowAct::Remove,
        )
    }));
    items
}

fn choice(label: String, on: bool, pick: Pick) -> Entry {
    Entry::Item(Item {
        label,
        glyph: None,
        hint: None,
        danger: false,
        disabled: false,
        on,
        pick,
    })
}

/// The choices of the sort select.
pub fn sort_menu(kind: Kind, current: SortKey) -> Vec<Entry> {
    sorts(kind)
        .into_iter()
        .map(|k| choice(sort_label(k).to_owned(), k == current, Pick::Sort(k)))
        .collect()
}

/// The choices of the category select: all, each category, none.
pub fn cat_menu(cats: &[String], current: &Cat) -> Vec<Entry> {
    let mut v = vec![choice(
        Cat::All.label(),
        *current == Cat::All,
        Pick::Cat(Cat::All),
    )];
    for c in cats {
        let cat = Cat::Named(c.clone());
        v.push(choice(c.clone(), *current == cat, Pick::Cat(cat)));
    }
    v.push(choice(
        Cat::None.label(),
        *current == Cat::None,
        Pick::Cat(Cat::None),
    ));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        i18n::{Lang, TEST_LOCK, set_lang},
        views::list::sort::tests::torrent,
    };

    fn labels(v: &[Entry]) -> Vec<String> {
        v.iter()
            .map(|e| match e {
                Entry::Sep => "—".to_owned(),
                Entry::Item(i) => i.label.clone(),
            })
            .collect()
    }

    #[test]
    fn air_menu_has_no_queue_and_removes_from_air() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let t = torrent("x", Kind::Air, StateName::Seeding);
        let got = labels(&row_menu(&t, Kind::Air));
        assert_eq!(
            got,
            [
                "Pause",
                "Details",
                "Open folder",
                "Check files",
                "Save .torrent…",
                "Add peers…",
                "Options…",
                "Force start",
                "Copy magnet link",
                "—",
                "Remove from Air…",
            ]
        );
    }

    #[test]
    fn intake_menu_moves_files_and_in_the_queue() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let mut t = torrent("x", Kind::Intake, StateName::Queued);
        t.queue_pos = Some(0);
        let menu = row_menu(&t, Kind::Intake);
        let got = labels(&menu);
        assert_eq!(got[0], "Pause");
        assert!(got.contains(&"Move files…".to_owned()));
        assert!(got.contains(&"Move to top of queue".to_owned()));
        assert_eq!(got.last().unwrap(), "Remove or delete…");
        let up = menu
            .iter()
            .find_map(|e| match e {
                Entry::Item(i) if i.pick == Pick::Row(RowAct::QueueUp) => Some(i),
                _ => None,
            })
            .unwrap();
        assert!(up.disabled, "the first in line cannot move up");
        let mut done = torrent("d", Kind::Intake, StateName::Done);
        done.finished = true;
        let got = labels(&row_menu(&done, Kind::Intake));
        assert_eq!(got[0], "Keep seeding, no limit");
        assert!(!got.contains(&"Move up in queue".to_owned()));
    }

    #[test]
    fn selects_mark_the_current_choice() {
        let _g = TEST_LOCK.lock();
        set_lang(Lang::En);
        let s = sort_menu(Kind::Air, SortKey::Name);
        assert_eq!(s.len(), 6);
        assert!(matches!(&s[1], Entry::Item(i) if i.on));
        let c = cat_menu(&["Linux".to_owned()], &Cat::None);
        assert_eq!(labels(&c), ["All categories", "Linux", "No category"]);
        assert!(matches!(&c[2], Entry::Item(i) if i.on));
    }
}
