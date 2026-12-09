//! What the entries of the row menu do, for every view that shows it: Tablo's list and the
//! Classic table run the same engine calls, so a fix in one reaches both.

use std::sync::Arc;

use gpui_kit::{AsyncApp, ClipboardItem, Context, Entity, Task, WeakEntity};

use crate::{
    api::{Backend, Call, Torrent},
    i18n::L,
    model::{AppModel, DetailsTab, ToastTone},
};

use super::{menu::RowAct, sort::paused_now};

/// One engine call through `AppModel::act` (its failure becomes a toast).
pub(crate) fn call<V: 'static, T: Send + 'static>(
    model: &Entity<AppModel>,
    what: &str,
    make: impl FnOnce(&Arc<dyn Backend>) -> Call<T>,
    cx: &mut Context<V>,
) -> Task<Option<T>> {
    let what = what.to_owned();
    model.update(cx, |m, cx| {
        let b = m.backend();
        let call = make(&b);
        m.act(what, call, cx)
    })
}

/// Pauses a running torrent, resumes a paused or finished one.
pub(crate) fn toggle_pause<V: 'static>(model: &Entity<AppModel>, t: &Torrent, cx: &mut Context<V>) {
    let paused = paused_now(t);
    set_paused(model, &t.info_hash, !paused, cx);
}

pub(crate) fn set_paused<V: 'static>(
    model: &Entity<AppModel>,
    hash: &str,
    paused: bool,
    cx: &mut Context<V>,
) {
    let h = hash.to_owned();
    call(
        model,
        if paused {
            L("Couldn't pause", "Не удалось поставить на паузу")
        } else {
            L("Couldn't resume", "Не удалось продолжить")
        },
        move |b| b.set_paused(&h, paused),
        cx,
    )
    .detach();
}

pub(crate) fn reveal<V: 'static>(model: &Entity<AppModel>, t: &Torrent, cx: &mut Context<V>) {
    let folder = t.folder.clone();
    call(
        model,
        L("Couldn't open the folder", "Не удалось открыть папку"),
        move |b| b.reveal(&folder),
        cx,
    )
    .detach();
}

pub(crate) fn move_in_queue<V: 'static>(
    model: &Entity<AppModel>,
    hash: &str,
    pos: u32,
    cx: &mut Context<V>,
) {
    let h = hash.to_owned();
    call(
        model,
        L(
            "Couldn't move it in the queue",
            "Не удалось сдвинуть в очереди",
        ),
        move |b| b.move_in_queue(&h, pos),
        cx,
    )
    .detach();
}

/// Runs one entry of the row menu on a torrent.
pub(crate) fn run_row<V: 'static>(
    model: &Entity<AppModel>,
    act: RowAct,
    hash: &str,
    cx: &mut Context<V>,
) {
    let Some(t) = model.read(cx).torrent(hash).cloned() else {
        return;
    };
    let h = t.info_hash.clone();
    let model = model.clone();
    match act {
        RowAct::PauseResume => toggle_pause(&model, &t, cx),
        RowAct::Details => model.update(cx, |m, cx| m.open_details(Some(h), None, cx)),
        RowAct::OpenFolder => reveal(&model, &t, cx),
        RowAct::Check => call(
            &model,
            L("Couldn't start the check", "Не удалось начать проверку"),
            move |b| b.recheck(&h),
            cx,
        )
        .detach(),
        RowAct::SaveTorrent => crate::views::dialogs::save_torrent_dialog(
            model,
            h,
            &t.name,
            crate::views::dialogs::save_dir(&t.folder),
            false,
            cx,
        ),
        RowAct::AddPeers => model.update(cx, |m, cx| m.ask_add_peers(Some(h), cx)),
        RowAct::Options => model.update(cx, |m, cx| {
            m.open_details(Some(h), Some(DetailsTab::Options), cx)
        }),
        RowAct::Force => {
            let forced = t.forced;
            call(
                &model,
                L(
                    "Couldn't change forced start",
                    "Не удалось изменить запуск вне очереди",
                ),
                move |b| b.set_forced(&h, !forced),
                cx,
            )
            .detach()
        }
        RowAct::CopyMagnet => {
            let task = call(
                &model,
                L(
                    "Couldn't make the magnet link",
                    "Не удалось получить magnet-ссылку",
                ),
                move |b| b.magnet_link(&h),
                cx,
            );
            cx.spawn(async move |_: WeakEntity<V>, cx: &mut AsyncApp| {
                if let Some(link) = task.await {
                    model.update(cx, |m, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(link));
                        m.toast(
                            L("Magnet link copied", "Magnet-ссылка скопирована"),
                            ToastTone::Ok,
                            None,
                            None,
                            cx,
                        );
                    });
                }
            })
            .detach();
        }
        RowAct::MoveFiles => {
            crate::views::dialogs::move_storage_dialog(model, h, |_, _, _| {}, cx);
        }
        RowAct::QueueUp => {
            let pos = t.queue_pos.unwrap_or(0);
            if pos > 0 {
                move_in_queue(&model, &h, pos - 1, cx)
            }
        }
        RowAct::QueueDown => move_in_queue(&model, &h, t.queue_pos.unwrap_or(0) + 1, cx),
        RowAct::QueueTop => move_in_queue(&model, &h, 0, cx),
        RowAct::Remove => model.update(cx, |m, cx| m.ask_remove(Some(vec![h]), cx)),
    }
}
