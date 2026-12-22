//! Before share limits are saved: how many downloads they would remove at once. "Delete with files"
//! chosen in Settings takes every download already stopped at its limit, in the same second; that is
//! asked first (`ask`). So is a limit given to torrents themselves that they are past already (`ask_for`).

use std::{cell::RefCell, rc::Rc};

use futures::channel::oneshot;
use gpui_kit::{AsyncApp, Context, Task, WeakEntity};

use crate::{
    api::{RemoveMode, SeedLimits, ShareTry, Torrent, TorrentTry},
    format::bytes,
    i18n::{L, Lang, count, lang},
    model::{AppModel, ToastRun},
    views::session_ctl::Confirm,
};

/// Whether these limits can remove anything at all: their action does, a category's (as it
/// would be), or a torrent's own.
pub fn possible(m: &AppModel, next: &ShareTry) -> bool {
    next.share.action.removes()
        || (next.categories.iter().flatten())
            .any(|c| c.rules.share.action.is_some_and(|a| a.removes()))
        || (m.snap.as_deref())
            .is_some_and(|s| s.torrents.iter().any(|t| t.share_action.removes()))
}

/// Asks, when the limits would remove downloads at once. True: save them. "Only from now on"
/// keeps those downloads first; `quiet` does so without asking ("Reset all").
pub fn ask(m: &mut AppModel, next: ShareTry, quiet: bool, cx: &mut Context<AppModel>) -> Task<bool> {
    let what = L(
        "Couldn't change the share limits",
        "Не удалось сменить пределы раздачи",
    );
    let call = m.backend().would_remove(next);
    let due = m.act(what, call, cx);
    cx.spawn(async move |this: WeakEntity<AppModel>, cx: &mut AsyncApp| {
        let Some(due) = due.await else { return false };
        if due.is_empty() {
            return true;
        }
        let files = due.iter().any(|(_, files)| *files);
        let keep = if quiet {
            true
        } else {
            let (tx, answer) = oneshot::channel();
            let n = due.len();
            if this.update(cx, |m, cx| question(m, n, files, tx, cx)).is_err() {
                return false;
            }
            match answer.await {
                Ok(keep) => keep,
                // Cancelled: the question went with its buttons.
                Err(_) => return false,
            }
        };
        if !keep {
            return true;
        }
        let hashes = due.into_iter().map(|(hash, _)| hash).collect();
        let Ok(kept) = this.update(cx, |m, cx| {
            let call = m.backend().keep_at_limit(hashes);
            m.act(what, call, cx)
        }) else {
            return false;
        };
        kept.await.is_some()
    })
}

/// A torrent as it would be with these limits of its own.
pub fn with_limits(t: &Torrent, limits: SeedLimits) -> TorrentTry {
    TorrentTry { info_hash: t.info_hash.clone(), limits, category: t.category.clone() }
}

/// Asks, when limits given to torrents themselves would take some of them off the list at once, with
/// their files or without. True: go on.
pub fn ask_for(m: &mut AppModel, next: Vec<TorrentTry>, cx: &mut Context<AppModel>) -> Task<bool> {
    let done = |t: &TorrentTry| m.torrent(&t.info_hash).is_some_and(|t| t.finished);
    if !next.iter().any(done) {
        return Task::ready(true);
    }
    let what = L("Couldn't change the share limits", "Не удалось сменить пределы раздачи");
    let call = m.backend().would_remove_these(next);
    let due = m.act(what, call, cx);
    cx.spawn(async move |this: WeakEntity<AppModel>, cx: &mut AsyncApp| {
        let Some(due) = due.await else { return false };
        if due.is_empty() {
            return true;
        }
        let (tx, answer) = oneshot::channel();
        if this.update(cx, |m, cx| question_for(m, &due, tx, cx)).is_err() {
            return false;
        }
        // Cancelled: the question went with its buttons.
        answer.await.is_ok()
    })
}

/// What becomes of the files of `one` or several.
fn files_go(files: bool, bin: bool, one: bool) -> &'static str {
    let say = |en1, en: &'static str, ru1, ru| if one { L(en1, ru1) } else { L(en, ru) };
    match (files, bin) {
        (false, _) => say(
            " Its files stay on the disk.",
            " Their files stay on the disk.",
            " Её\u{a0}файлы останутся на\u{a0}диске.",
            " Их\u{a0}файлы останутся на\u{a0}диске.",
        ),
        // Nobody is asked at a share limit, so nothing is deleted for good (`Deletion::attended`).
        (true, true) => say(
            " Its files go to the Recycle Bin; what doesn't fit there stays on disk.",
            " Their files go to the Recycle Bin; what doesn't fit there stays on disk.",
            " Её файлы окажутся в\u{a0}корзине, а\u{a0}что туда не\u{a0}поместится, останется на\u{a0}диске.",
            " Их файлы окажутся в\u{a0}корзине, а\u{a0}что туда не\u{a0}поместится, останется на\u{a0}диске.",
        ),
        (true, false) => say(
            " Its files can't be restored.",
            " Their files can't be restored.",
            " Вернуть её файлы будет нельзя.",
            " Вернуть их файлы будет нельзя.",
        ),
    }
}

/// The question about the torrents a limit of their own takes: which one or how many, and how much.
fn question_for(
    m: &mut AppModel,
    due: &[(String, bool)],
    tx: oneshot::Sender<()>,
    cx: &mut Context<AppModel>,
) {
    let bin = (m.snap.as_deref()).is_some_and(|s| s.settings.adding.remove_mode == RemoveMode::RecycleBin);
    // With "with files" for some of them, the question is about those: they are what is lost.
    let files = due.iter().any(|(_, files)| *files);
    let list: Vec<&Torrent> =
        due.iter().filter(|(_, f)| *f == files).filter_map(|(h, _)| m.torrent(h)).collect();
    let size = bytes(list.iter().map(|t| t.selected_bytes).sum());
    let many = |n: usize| count(n as u64, ["download", "downloads"], ["загрузку", "загрузки", "загрузок"]);
    let (title, what) = match (list.as_slice(), lang()) {
        ([_], Lang::En) => (
            if files { "Delete the download with its files?" } else { "Remove the download from the list?" }.to_owned(),
            format!("{size}. It has already reached this limit, so it goes at once."),
        ),
        ([_], Lang::Ru) => (
            if files { "Удалить загрузку вместе с\u{a0}файлами?" } else { "Убрать загрузку из\u{a0}списка?" }.to_owned(),
            format!("{size}. Она уже дошла до\u{a0}этого предела, поэтому уйдёт сразу."),
        ),
        (list, Lang::En) => (
            match files {
                true => format!("Delete {} with their files?", many(list.len())),
                false => format!("Remove {} from the list?", many(list.len())),
            },
            format!("{size} in all. They have already reached this limit, so they go at once."),
        ),
        (list, Lang::Ru) => (
            match files {
                true => format!("Удалить {} вместе с\u{a0}файлами?", many(list.len())),
                false => format!("Убрать {} из\u{a0}списка?", many(list.len())),
            },
            format!("Всего {size}. Они уже дошли до\u{a0}этого предела, поэтому уйдут сразу."),
        ),
    };
    let text = format!("{what}{}", files_go(files, bin, list.len() == 1));
    let about = match list.as_slice() {
        [one] => Some(one.name.clone()),
        _ => None,
    };
    let tx = RefCell::new(Some(tx));
    m.win.confirm = Some(Confirm {
        title,
        about,
        text,
        ok: if files { L("Delete", "Удалить") } else { L("Remove", "Убрать") }.to_owned(),
        danger: files && !bin,
        run: Rc::new(move |_, _| {
            if let Some(tx) = tx.borrow_mut().take() {
                let _ = tx.send(());
            }
        }),
        other: None,
    });
    cx.notify();
}

/// The question about `n` downloads; the answer says whether to keep them.
fn question(
    m: &mut AppModel,
    n: usize,
    files: bool,
    tx: oneshot::Sender<bool>,
    cx: &mut Context<AppModel>,
) {
    let bin = (m.snap.as_deref())
        .is_some_and(|s| s.settings.adding.remove_mode == RemoveMode::RecycleBin);
    let list = count(
        n as u64,
        ["download", "downloads"],
        ["загрузку", "загрузки", "загрузок"],
    );
    let title = match (lang(), files) {
        (Lang::En, true) => format!("Delete {list} with files now?"),
        (Lang::En, false) => format!("Remove {list} from the list now?"),
        (Lang::Ru, true) => format!("Удалить {list} вместе с\u{a0}файлами сейчас?"),
        (Lang::Ru, false) => format!("Убрать {list} из списка сейчас?"),
    };
    let one = n == 1;
    let say = |en1, en: &'static str, ru1, ru| if one { L(en1, ru1) } else { L(en, ru) };
    let why = say(
        "It has already reached its limit, so this setting takes it at once.",
        "They have already reached their limit, so this setting takes them at once.",
        "Она уже дошла до\u{a0}своего предела, поэтому настройка сработает для неё сразу.",
        "Они уже дошли до\u{a0}своего предела, поэтому настройка сработает для них сразу.",
    );
    let gone = if files { files_go(files, bin, one) } else { "" };
    let later = say(
        " “Only from now on” leaves it as it is.",
        " “Only from now on” leaves them as they are.",
        " «Только с\u{a0}этого момента» оставит её как есть.",
        " «Только с\u{a0}этого момента» оставит их как есть.",
    );
    let tx = Rc::new(RefCell::new(Some(tx)));
    let answer = move |keep: bool| -> ToastRun {
        let tx = tx.clone();
        Rc::new(move |_, _| {
            if let Some(tx) = tx.borrow_mut().take() {
                let _ = tx.send(keep);
            }
        })
    };
    m.win.confirm = Some(Confirm {
        title,
        about: None,
        text: format!("{why}{gone}{later}"),
        ok: if files {
            L("Delete", "Удалить")
        } else {
            L("Remove", "Убрать")
        }
        .to_owned(),
        danger: files && !bin,
        run: answer(false),
        other: Some((
            L("Only from now on", "Только с\u{a0}этого момента").to_owned(),
            answer(true),
        )),
    });
    cx.notify();
}
