//! The Options tab (`TorrentOptions` of TorrentOptions.tsx): the name in the list, category and
//! tags, this torrent's own limits, seeding after download, super seeding, forced start and,
//! for Intake, moving the files.

use std::rc::Rc;

use gpui_kit::Focusable as _;
use gpui_kit::component::input::InputState;
use gpui_kit::{
    AnyElement, AsyncApp, Context, Div, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, PathPromptOptions, StatefulInteractiveElement as _, Styled as _,
    WeakEntity, Window, div, px,
};

use crate::{
    api::{Kind, Torrent},
    i18n::L,
    model::ToastTone,
    theme::{Palette, glyph},
};

use super::{
    DetailsView, OnPick, Popup, l2,
    ui::{self, Variant, button, check_box},
};

/// "" or anything that is not a positive number means "no limit".
pub fn num(s: &str) -> Option<u32> {
    let s = s.trim();
    match s.parse::<f64>() {
        Ok(n) if !s.is_empty() && n.is_finite() && n > 0. => {
            Some(n.round().min(u32::MAX as f64) as u32)
        }
        _ => None,
    }
}

/// Tags as typed: comma separated, blanks dropped.
pub fn tag_list(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `.to-f`: a label over a control, with an optional hint under it.
fn field(label: &str, control: impl IntoElement, hint: Option<&str>, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .mb(px(10.))
        .min_w_0()
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_2)
                .child(label.to_owned()),
        )
        .child(control)
        .children(hint.map(|h| {
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(p.text_3)
                .child(h.to_owned())
        }))
}

/// `.to-apply`: a button at the right end of its own line.
fn apply_line(b: impl IntoElement) -> Div {
    div().flex().justify_end().mt(px(2.)).mb(px(8.)).child(b)
}

/// `.chk` with `.set-check`: a tick, a bold title and a quiet explanation.
fn check_row(
    id: &'static str,
    on: bool,
    title: &str,
    text: &str,
    p: &Palette,
) -> gpui_kit::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .child(check_box(on, false, p))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(px(12.))
                        .line_height(px(16.8))
                        .text_color(p.text_3)
                        .child(text.to_owned()),
                ),
        )
}

fn value(s: &Entity<InputState>, cx: &Context<DetailsView>) -> String {
    s.read(cx).value().to_string()
}

impl DetailsView {
    pub(super) fn render_options(
        &mut self,
        t: &Torrent,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(i) = &self.inputs else {
            return div().into_any_element();
        };
        let (name_s, tags_s, up_s, down_s, peers_s, seed_s) = (
            i.name.clone(),
            i.tags.clone(),
            i.up.clone(),
            i.down.clone(),
            i.peers.clone(),
            i.seed_time.clone(),
        );
        let intake = t.kind == Kind::Intake;
        let name = value(&name_s, cx);
        let tags = value(&tags_s, cx);
        let (up, down, peers, seed) = (
            num(&value(&up_s, cx)),
            num(&value(&down_s, cx)),
            num(&value(&peers_s, cx)),
            num(&value(&seed_s, cx)),
        );
        let tag_v = tag_list(&tags);
        let meta_dirty = name != t.display_name.clone().unwrap_or_default()
            || self.category != t.category.clone().unwrap_or_default()
            || tag_v != t.tags;
        let limits_dirty =
            up != t.up_limit_kib || down != t.down_limit_kib || peers != t.peer_limit;
        let kib_hint = L(
            "KiB/s; empty = only the overall limit",
            "КиБ/с; пусто — только общий предел",
        );
        let boxed = |s: &Entity<InputState>, cx: &Context<Self>| {
            let focused = s.read(cx).focus_handle(cx).is_focused(window);
            ui::input(s, focused, p)
        };

        let mut body = div()
            .pt(px(14.))
            .px(px(16.))
            .pb(px(20.))
            .flex()
            .flex_col()
            .child(ui::h4(
                L("Name and category", "Название и категория"),
                4.,
                p,
            ))
            .child(field(
                L("Name in the list", "Название в списке"),
                boxed(&name_s, cx),
                Some(L(
                    "Files on disk keep their names.",
                    "Файлы на диске не переименовываются.",
                )),
                p,
            ));

        // The category: the engine's list, and the torrent's own if it is not in it.
        let mut cats: Vec<String> = self
            .model
            .read(cx)
            .snap
            .as_deref()
            .map(|s| {
                s.settings
                    .categories
                    .iter()
                    .map(|c| c.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        if !self.category.is_empty() && !cats.contains(&self.category) {
            cats.push(self.category.clone());
        }
        let cur = self.category.clone();
        let mut choices = vec![(L("No category", "Без категории").to_owned(), cur.is_empty())];
        choices.extend(cats.iter().map(|c| (c.clone(), *c == cur)));
        let cats_rc = Rc::new(cats);
        let pick: OnPick = Rc::new(move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
            this.category = if i == 0 {
                String::new()
            } else {
                cats_rc.get(i - 1).cloned().unwrap_or_default()
            };
            cx.notify();
        });
        let label = if cur.is_empty() {
            L("No category", "Без категории").to_owned()
        } else {
            cur.clone()
        };
        // Half of the 428 px row, less half the gap.
        let half = (428. - 12.) / 2.;
        let select = self.select_with_popup(
            "to-cat",
            &label,
            false,
            false,
            half,
            Popup::Category,
            choices,
            pick,
            window,
            p,
            cx,
        );
        body = body.child(
            div()
                .flex()
                .gap(px(12.))
                .child(
                    div()
                        .w(px(half))
                        .child(field(L("Category", "Категория"), select, None, p)),
                )
                .child(div().flex_1().min_w_0().child(field(
                    L("Tags", "Метки"),
                    boxed(&tags_s, cx),
                    Some(L("Separate with commas", "Через запятую")),
                    p,
                ))),
        );
        if meta_dirty {
            let h = t.info_hash.clone();
            let (name, cat, tags) = (name.trim().to_owned(), self.category.clone(), tag_v.clone());
            body = body.child(apply_line(
                button(
                    "to-save",
                    Variant::Primary,
                    true,
                    None,
                    L("Save", "Сохранить"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let (h, name, cat, tags) = (h.clone(), name.clone(), cat.clone(), tags.clone());
                    this.fire(
                        L(
                            "Couldn't save the name and category",
                            "Не удалось сохранить название и категорию",
                        ),
                        move |b| {
                            b.set_torrent_meta(
                                &h,
                                (!name.is_empty()).then_some(name),
                                (!cat.is_empty()).then_some(cat),
                                tags,
                            )
                        },
                        cx,
                    );
                })),
            ));
        }

        body = body.child(ui::h4(
            L("Limits for this torrent", "Пределы этой раздачи"),
            18.,
            p,
        ));
        let mut limits = div()
            .flex()
            .gap(px(12.))
            .child(div().flex_1().min_w_0().child(field(
                L("Upload", "Отдача"),
                boxed(&up_s, cx),
                Some(kib_hint),
                p,
            )));
        if intake {
            limits = limits.child(div().flex_1().min_w_0().child(field(
                L("Download", "Приём"),
                boxed(&down_s, cx),
                Some(kib_hint),
                p,
            )));
        }
        limits = limits.child(div().flex_1().min_w_0().child(field(
            L("Peers at most", "Пиров не больше"),
            boxed(&peers_s, cx),
            Some(L("Empty = the default", "Пусто — как по умолчанию")),
            p,
        )));
        body = body.child(limits);
        if limits_dirty {
            let h = t.info_hash.clone();
            let down = if intake { down } else { None };
            body = body.child(apply_line(
                button(
                    "to-limits",
                    Variant::Primary,
                    true,
                    None,
                    L("Apply limits", "Применить пределы"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        L("Couldn't set the limits", "Не удалось задать пределы"),
                        move |b| b.set_torrent_limits(&h, up, down, peers),
                        cx,
                    );
                })),
            ));
        }

        if intake {
            body = body.child(ui::h4(
                L("Seeding after download", "Раздача после загрузки"),
                18.,
                p,
            ));
            let mut inline = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(div().w(px(120.)).child(boxed(&seed_s, cx)));
            if seed != t.seed_time_limit_mins {
                let (h, ratio) = (t.info_hash.clone(), t.ratio_limit);
                inline = inline.child(
                    button(
                        "to-seed",
                        Variant::Primary,
                        true,
                        None,
                        L("Apply", "Применить"),
                        false,
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let h = h.clone();
                        this.fire(
                            L(
                                "Couldn't set the seeding time",
                                "Не удалось задать время раздачи",
                            ),
                            move |b| b.set_seed_limits(&h, ratio, seed),
                            cx,
                        );
                    })),
                );
            }
            body = body.child(field(
                L("Stop after, minutes", "Остановить через, минут"),
                inline,
                Some(L(
                    "Seeding stops at the ratio limit (on Overview) or after this time, whichever comes first. Empty = no time limit.",
                    "Раздача остановится на пределе раздачи (на «Обзоре») или через это время — что наступит раньше. Пусто — без предела по времени.",
                )),
                p,
            ));
        }

        if t.kind == Kind::Air || t.finished {
            let (h, on) = (t.info_hash.clone(), t.super_seeding);
            body = body
                .child(ui::h4(L("Seeding", "Раздача"), 18., p))
                .child(
                    check_row(
                        "to-super",
                        on,
                        L("Super seeding", "Суперсид"),
                        L(
                            "For a new release with few seeds: each peer gets one rare piece at a time, so every piece leaves you about once and the peers trade the rest among themselves.",
                            "Для нового релиза, где мало раздающих: каждый пир получает по одному редкому куску, так что каждый кусок уходит от вас примерно один раз, а остальным пиры обмениваются сами.",
                        ),
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let h = h.clone();
                        this.fire(
                            L(
                                "Couldn't switch super seeding",
                                "Не удалось переключить суперсид",
                            ),
                            move |b| b.set_super_seeding(&h, !on),
                            cx,
                        );
                    })),
                );
        }

        let (h, forced) = (t.info_hash.clone(), t.forced);
        body = body.child(ui::h4(L("Queue", "Очередь"), 18., p)).child(
            check_row(
                "to-force",
                forced,
                L("Force start", "Запускать вне очереди"),
                L(
                    "Runs now and ignores the download and seeding queues until you pause it.",
                    "Работает сразу и не ждёт очереди загрузок и раздач, пока вы не поставите паузу.",
                ),
                p,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let h = h.clone();
                this.fire(
                    L(
                        "Couldn't change forced start",
                        "Не удалось изменить принудительный запуск",
                    ),
                    move |b| b.set_forced(&h, !forced),
                    cx,
                );
            })),
        );

        if intake {
            let moving = self.moving;
            let mut mv = button(
                "to-move",
                Variant::Ghost,
                true,
                Some(glyph::FOLDER),
                if moving {
                    L("Moving…", "Переносим…")
                } else {
                    L("Move…", "Перенести…")
                },
                moving,
                p,
            );
            if !moving {
                let h = t.info_hash.clone();
                mv = mv.on_click(cx.listener(move |this, _, _, cx| this.move_files(h.clone(), cx)));
            }
            body = body
                .child(ui::h4(L("Where the files are", "Где лежат файлы"), 18., p))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .py(px(6.))
                        .pl(px(12.))
                        .pr(px(4.))
                        .rounded(px(8.))
                        .bg(p.raise_2)
                        .text_size(px(12.))
                        .child(
                            div()
                                .id("to-folder")
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(t.folder.clone())
                                .tooltip(ui::tip(t.folder.clone())),
                        )
                        .child(mv),
                );
        }
        body.into_any_element()
    }

    /// Asks for a folder and moves the files there.
    fn move_files(&mut self, hash: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        let model = self.model.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let picked = match rx.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Err(e)) => {
                    model.update(cx, |m, cx| {
                        m.failed(
                            L(
                                "Couldn't open the folder picker",
                                "Не удалось открыть выбор папки",
                            ),
                            &e,
                            cx,
                        )
                    });
                    None
                }
                _ => None,
            };
            let Some(dir) = picked else { return };
            let to = dir.to_string_lossy().into_owned();
            let _ = this.update(cx, |this, cx| {
                this.moving = true;
                cx.notify();
            });
            let task = model.update(cx, |m, cx| {
                let call = m.backend().move_storage(&hash, to.clone());
                m.act(
                    L("Couldn't move the files", "Не удалось перенести файлы"),
                    call,
                    cx,
                )
            });
            let ok = task.await.is_some();
            let _ = this.update(cx, |this, cx| {
                this.moving = false;
                cx.notify();
            });
            if ok {
                let text = l2(format!("Moved to {to}"), format!("Перенесено в {to}"));
                model.update(cx, |m, cx| {
                    m.toast(text, ToastTone::Ok, None, None, cx);
                });
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_and_bad_numbers_mean_no_limit() {
        assert_eq!(num(""), None);
        assert_eq!(num("  "), None);
        assert_eq!(num("0"), None);
        assert_eq!(num("-5"), None);
        assert_eq!(num("abc"), None);
        assert_eq!(num("12.6"), Some(13));
        assert_eq!(num(" 500 "), Some(500));
    }

    #[test]
    fn tags_split_on_commas() {
        assert_eq!(tag_list(" linux, iso ,, "), vec!["linux", "iso"]);
        assert!(tag_list("").is_empty());
    }
}
