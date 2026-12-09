//! Remove torrents (`RemoveDialog` of components/Overlays.tsx): one or several from the list,
//! and for Intake optionally with the downloaded files. Air's files are never deleted.

use std::rc::Rc;

use gpui_kit::{
    AsyncApp, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Kind, Torrent},
    format::bytes,
    i18n::{L, Lang, count, lang},
    model::{AppModel, ToastTone},
    theme::{self, glyph},
    views::dialogs::{Btn, DialogFocus, Frame, Shown, Size, btn, check, dialog, rich},
};

pub struct RemoveView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    shown: Shown<Vec<Torrent>>,
    with_files: bool,
    /// The hashes the dialog was opened for: a new set unticks the box.
    for_hashes: Option<Vec<String>>,
}

impl RemoveView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            shown: Shown::default(),
            with_files: false,
            for_hashes: None,
        }
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.ask_remove(None, cx));
    }

    fn remove(&mut self, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let with_files = self.with_files;
        let list: Vec<(String, String, Kind)> = {
            let m = model.read(cx);
            let hashes = m.removing.clone().unwrap_or_default();
            m.snap
                .as_deref()
                .map(|s| {
                    s.torrents
                        .iter()
                        .filter(|t| hashes.contains(&t.info_hash))
                        .map(|t| (t.info_hash.clone(), t.name.clone(), t.kind))
                        .collect()
                })
                .unwrap_or_default()
        };
        model.update(cx, |m, cx| {
            m.ask_remove(None, cx);
            m.set_picked(Vec::new(), cx);
        });
        cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
            let total = list.len();
            let mut failed = 0;
            for (hash, name, kind) in list {
                let what = match lang() {
                    Lang::En => format!("Couldn't remove “{name}”"),
                    Lang::Ru => format!("Не удалось убрать «{name}»"),
                };
                let task = model.update(cx, |m, cx| {
                    let call = m
                        .backend()
                        .remove(&hash, kind == Kind::Intake && with_files);
                    m.act(what, call, cx)
                });
                if task.await.is_none() {
                    failed += 1;
                }
            }
            let done = total - failed;
            if done > 0 {
                let text = match (lang(), with_files) {
                    (Lang::En, true) => format!("Deleted with files: {done}"),
                    (Lang::Ru, true) => format!("Удалено с файлами: {done}"),
                    (Lang::En, false) => format!("Removed from the list: {done}"),
                    (Lang::Ru, false) => format!("Убрано из списка: {done}"),
                };
                model.update(cx, |m, cx| {
                    m.toast(text, ToastTone::Ok, None, None, cx);
                });
            }
        })
        .detach();
    }
}

impl Render for RemoveView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let hashes = m.removing.clone();
        let list: Vec<_> = m
            .snap
            .as_deref()
            .map(|s| {
                s.torrents
                    .iter()
                    .filter(|t| hashes.as_ref().is_some_and(|h| h.contains(&t.info_hash)))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let open = hashes.is_some() && !list.is_empty();
        self.focus.sync(open, window, cx);
        if open && hashes != self.for_hashes {
            self.for_hashes = hashes;
            self.with_files = false;
        }
        // On its way out it shows the torrents it was asked about, the box as it was ticked.
        let Some((list, at)) = self.shown.tick(open.then_some(list), window, cx) else {
            self.for_hashes = None;
            return div().into_any_element();
        };

        let air = list.iter().all(|t| t.kind == Kind::Air);
        let one = (list.len() == 1).then(|| &list[0]);
        let name = match one {
            Some(t) => match lang() {
                Lang::En => format!("“{}”", t.name),
                Lang::Ru => format!("«{}»", t.name),
            },
            None => count(
                list.len() as u64,
                ["torrent", "torrents"],
                ["раздачу", "раздачи", "раздач"],
            ),
        };
        let with_files = self.with_files;
        let title = match (lang(), air, with_files) {
            (Lang::En, true, _) => format!("Remove {name} from Air?"),
            (Lang::Ru, true, _) => format!("Убрать {name} из Эфира?"),
            (Lang::En, false, true) => format!("Delete {name} and the downloaded files?"),
            (Lang::Ru, false, true) => format!("Удалить {name} вместе с файлами?"),
            (Lang::En, false, false) => format!("Remove {name} from the list?"),
            (Lang::Ru, false, false) => format!("Убрать {name} из списка?"),
        };
        let intake_bytes: u64 = list
            .iter()
            .filter(|t| t.kind == Kind::Intake)
            .map(|t| t.progress_bytes)
            .sum();
        let size = bytes(intake_bytes);

        let mut body = div().flex().flex_col();
        if let Some(t) = one {
            // `.dlg-sub2`
            body = body.child(
                div()
                    .mt(px(-6.))
                    .mb(px(6.))
                    .text_size(theme::fs(13.))
                    .line_height(theme::fs(18.))
                    .text_color(p.text_2)
                    .child(t.name.clone()),
            );
        }
        // `.dlg-p`
        let para = div().mt(px(6.)).mb(px(14.)).text_color(p.text_2);
        if air {
            let folder = one.map(|t| t.folder.clone());
            let text = match (lang(), &folder) {
                (Lang::En, Some(_)) => "Seeding stops. The files in ",
                (Lang::Ru, Some(_)) => "Раздача остановится. Файлы в ",
                (Lang::En, None) => "Seeding stops. The files",
                (Lang::Ru, None) => "Раздача остановится. Файлы",
            };
            let rest = L(
                " stay where they are — BoltTorrent never deletes them. Its upload count is lost.",
                " останутся на месте — BoltTorrent их никогда не удаляет. Счётчик отданного пропадёт.",
            );
            let folder = folder.unwrap_or_default();
            let parts = [
                (text, None),
                (folder.as_str(), Some((p.text, FontWeight::SEMIBOLD))),
                (rest, None),
            ];
            body = body.child(para.child(rich(&parts, p.text_2)));
        } else {
            let mut text = match lang() {
                Lang::En => format!(
                    "Downloads stop and leave the list. What's already downloaded ({size}) stays on disk unless you tick the box below."
                ),
                Lang::Ru => format!(
                    "Загрузки остановятся и пропадут из списка. Уже скачанное ({size}) останется на диске, если не отметить ниже."
                ),
            };
            if list.iter().any(|t| t.kind == Kind::Air) {
                text.push_str(L(
                    " Files of Air torrents are never deleted.",
                    " Файлы раздач Эфира не удаляются никогда.",
                ));
            }
            let label = match lang() {
                Lang::En => format!(
                    "Also delete the downloaded files ({size}) — they skip the Recycle Bin and can't be restored"
                ),
                Lang::Ru => format!(
                    "Удалить и скачанные файлы ({size}) — без корзины, вернуть будет нельзя"
                ),
            };
            body = body.child(para.child(text)).child(
                div()
                    .when(with_files, |d| {
                        d.px(px(10.))
                            .py(px(8.))
                            .rounded(theme::r(8.))
                            .bg(p.red.opacity(0.08))
                            .border_1()
                            .border_color(p.red.opacity(0.28))
                    })
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        check("rm-files", with_files, false, label, &p)
                            .flex_1()
                            .min_w_0()
                            .text_color(if with_files { p.red } else { p.text })
                            .font_weight(FontWeight::SEMIBOLD)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.with_files = !this.with_files;
                                cx.notify();
                            })),
                    )
                    .when(with_files, |d| {
                        d.child(
                            crate::theme::svg_icon("triangle-alert", 15., p.red).flex_shrink_0(),
                        )
                    }),
            );
        }

        let footer = vec![
            btn(
                "rm-cancel",
                Btn::Ghost,
                Size::Md,
                None,
                L("Cancel", "Отмена"),
                false,
                &p,
            )
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .into_any_element(),
            btn(
                "rm-go",
                if with_files {
                    Btn::Danger
                } else {
                    Btn::Primary
                },
                Size::Md,
                Some(glyph::DELETE),
                if with_files {
                    L("Delete with files", "Удалить с файлами")
                } else {
                    L("Remove", "Убрать")
                },
                false,
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| this.remove(cx)))
            .into_any_element(),
        ];

        dialog(
            Frame {
                id: "remove",
                width: 500.,
                title: title.into(),
                sub: None,
                body: body.into_any_element(),
                footer: Some(footer),
                at,
            },
            &self.focus.handle,
            &p,
            window,
            cx,
            Rc::new(|this: &mut Self, window, cx| this.close(window, cx)),
        )
    }
}
