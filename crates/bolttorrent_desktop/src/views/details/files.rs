//! The Files tab (`Files` of Details.tsx with FileTree.tsx): the tree with ticks and folder
//! totals, progress per file, the priority of each file (Intake), Play in the owner's player,
//! and Apply / Discard for a changed selection.
//!
//! The window has no player of its own: Play opens the file in the owner's player through the
//! local stream server, like "Open playlist in player" does for the whole torrent.

use std::{collections::BTreeSet, rc::Rc};

use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::{
    api::{FileRow, Kind, Priority, Torrent},
    format::{bytes, count, percent},
    i18n::{L, Lang, lang},
    theme::{Palette, glyph},
};

use super::{
    DetailsView, OnPick, Popup, l2,
    ui::{self, Variant, button, check_box, icon, icon_button},
};
use crate::views::tree::{Node, TreeFile, build};

fn file_svg(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "mkv" | "mp4" | "webm" | "avi" | "mov" | "m4v" | "ts" | "wmv" => "film",
        "mp3" | "flac" | "ogg" | "opus" | "wav" | "m4a" | "aac" => "music",
        _ => "file",
    }
}

/// What one frame of the tree reads.
struct TreeCtx<'a> {
    rows: &'a [FileRow],
    sel: &'a BTreeSet<u32>,
    editable: bool,
    hash: String,
    p: &'a Palette,
}

impl DetailsView {
    pub(super) fn render_files(
        &mut self,
        t: &Torrent,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (Some(rows), Some(sel)) = (self.files.clone(), self.sel.clone()) else {
            return div()
                .pt(px(14.))
                .px(px(16.))
                .pb(px(20.))
                .child(ui::note(
                    L("Loading the file list…", "Загружаем список файлов…"),
                    p,
                ))
                .into_any_element();
        };
        let editable = t.kind == Kind::Intake;
        let files: Vec<TreeFile> = rows
            .iter()
            .map(|f| TreeFile {
                index: f.index,
                path: f.path.clone(),
                length: f.length,
                have: Some(f.have_bytes),
            })
            .collect();
        let any_media = files.iter().any(|f| {
            f.path
                .last()
                .is_some_and(|n| bolttorrent_services::is_media(n))
        });
        let top = build(files);

        let mut head = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(16.))
            .mb(px(4.))
            .text_size(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(p.text_3)
                    .child(if editable {
                        L(
                            "Untick what you don't need — those files won't download. High priority files come first. ▶ plays a file while it downloads.",
                            "Снимите галочки с ненужного — эти файлы не будут скачиваться. Файлы с высоким приоритетом качаются первыми. ▶ — смотреть, пока качается.",
                        )
                    } else {
                        L(
                            "Air seeds the files as they are and changes nothing on disk.",
                            "Эфир раздаёт файлы как есть, ничего не меняя на диске.",
                        )
                    }),
            );
        if any_media {
            let h = t.info_hash.clone();
            head = head.child(
                button(
                    "dt-playlist",
                    Variant::Ghost,
                    true,
                    Some(glyph::OPEN),
                    L("Open playlist in player", "Плейлист в плеере"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        L("Couldn't open the player", "Не удалось открыть плеер"),
                        move |b| b.open_in_player(&h, None),
                        cx,
                    );
                })),
            );
        }

        let tc = TreeCtx {
            rows: &rows,
            sel: &sel,
            editable,
            hash: t.info_hash.clone(),
            p,
        };
        let mut tree = div().flex().flex_col().text_size(px(13.));
        for d in &top.dirs {
            for row in self.folder_rows(d, 0, &tc, window, cx) {
                tree = tree.child(row);
            }
        }
        for f in &top.files {
            tree = tree.child(self.file_row(f, 0, &tc, window, cx));
        }
        div()
            .pt(px(4.))
            .flex()
            .flex_col()
            .child(head)
            .child(tree)
            .into_any_element()
    }

    /// `.dt-apply`: the bar under the tree while the ticks differ from the engine's.
    pub(super) fn render_files_apply(
        &self,
        t: &Torrent,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if t.kind != Kind::Intake || !self.dirty {
            return None;
        }
        let sel = self.sel.as_ref()?;
        let rows = self.files.as_ref()?;
        let size: u64 = rows
            .iter()
            .filter(|f| sel.contains(&f.index))
            .map(|f| f.length)
            .sum();
        let n = count(
            sel.len() as u64,
            ["file", "files"],
            ["файл", "файла", "файлов"],
        );
        let s = bytes(size);
        let empty = sel.is_empty();
        let h = t.info_hash.clone();
        let pick: Vec<u32> = sel.iter().copied().collect();
        let mut apply = button(
            "dt-apply",
            Variant::Primary,
            false,
            None,
            L("Apply", "Применить"),
            empty,
            p,
        );
        if !empty {
            apply = apply.on_click(cx.listener(move |this, _, _, cx| {
                let (h, pick) = (h.clone(), pick.clone());
                let task = this.call(
                    L(
                        "Couldn't change the file selection",
                        "Не удалось сменить выбор файлов",
                    ),
                    move |b| b.set_files(&h, pick),
                    cx,
                );
                cx.spawn(
                    async move |this: gpui_kit::WeakEntity<Self>, cx: &mut gpui_kit::AsyncApp| {
                        if task.await.is_some() {
                            let _ = this.update(cx, |this, cx| {
                                this.dirty = false;
                                this.reload_files(cx);
                            });
                        }
                    },
                )
                .detach();
            }));
        }
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .py(px(12.))
                .px(px(16.))
                .bg(p.surface)
                .border_t_1()
                .border_color(p.line)
                .text_size(px(13.))
                .child(div().flex_1().text_color(p.text_2).child(l2(
                    format!("{n} selected, {s}"),
                    format!("Выбрано {n}, {s}"),
                )))
                .child(
                    button(
                        "dt-discard",
                        Variant::Ghost,
                        false,
                        None,
                        L("Discard", "Отменить"),
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dirty = false;
                        this.sel = this
                            .files
                            .as_ref()
                            .map(|r| r.iter().filter(|f| f.included).map(|f| f.index).collect());
                        this.reload_files(cx);
                        cx.notify();
                    })),
                )
                .child(apply)
                .into_any_element(),
        )
    }

    fn set_ticks(&mut self, files: Vec<u32>, on: bool, cx: &mut Context<Self>) {
        let Some(sel) = &mut self.sel else { return };
        for i in files {
            if on {
                sel.insert(i);
            } else {
                sel.remove(&i);
            }
        }
        self.dirty = true;
        cx.notify();
    }

    fn folder_rows(
        &self,
        node: &Node,
        depth: usize,
        tc: &TreeCtx,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let p = tc.p;
        let open = self.open_dirs.get(&node.id).copied().unwrap_or(depth < 2);
        let files = node.all();
        let on: Vec<&TreeFile> = files
            .iter()
            .copied()
            .filter(|f| tc.sel.contains(&f.index))
            .collect();
        let size: u64 = on.iter().map(|f| f.length).sum();
        let have: u64 = on.iter().map(|f| f.have.unwrap_or(0)).sum();
        let show_progress = files.iter().any(|f| f.have.is_some());
        let all_on = on.len() == files.len();
        let some_on = !on.is_empty();
        let indices: Vec<u32> = files.iter().map(|f| f.index).collect();
        let id = node.id.clone();
        let hover = p.raise;
        let tw_hover = p.raise_2;

        let name = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .min_w_0()
            .child(
                crate::theme::svg_icon(if open { "folder-open" } else { "folder" }, 13., p.text_3)
                    .mr(px(2.)),
            )
            .child(div().min_w_0().truncate().child(node.name.clone()));
        let label: AnyElement = if tc.editable {
            div()
                .id(SharedString::from(format!("ft-chk-{}", node.id)))
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .cursor_pointer()
                .child(check_box(all_on, some_on, p))
                .child(name)
                .on_click(
                    cx.listener(move |this, _, _, cx| this.set_ticks(indices.clone(), !all_on, cx)),
                )
                .into_any_element()
        } else {
            name.flex_1().into_any_element()
        };
        let sz = if show_progress && size > 0 {
            format!("{} · {}", percent(have as f64 / size as f64), bytes(size))
        } else {
            bytes(size)
        };
        let row = div()
            .id(SharedString::from(format!("ft-d-{}", node.id)))
            .flex()
            .items_center()
            .gap(px(8.))
            .py(px(3.))
            .pr(px(12.))
            .pl(px(depth as f32 * 18.))
            .min_h(px(30.))
            .font_weight(FontWeight::SEMIBOLD)
            .hover(move |s| s.bg(hover))
            .child(
                div()
                    .id(SharedString::from(format!("ft-tw-{}", node.id)))
                    .size(px(24.))
                    .ml(px(-4.))
                    .flex_shrink_0()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(p.text_3)
                    .cursor_pointer()
                    .hover(move |s| s.bg(tw_hover))
                    .child(icon(
                        if open {
                            glyph::CHEVRON_DOWN
                        } else {
                            glyph::CHEVRON_RIGHT
                        },
                        9.,
                    ))
                    .tooltip(ui::tip(if open {
                        L("Collapse", "Свернуть")
                    } else {
                        L("Expand", "Развернуть")
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_dirs.insert(id.clone(), !open);
                        cx.notify();
                    })),
            )
            .child(label)
            .child(size_cell(sz, p).min_w(px(64.)))
            .into_any_element();
        let mut out = vec![row];
        if open {
            for d in &node.dirs {
                out.extend(self.folder_rows(d, depth + 1, tc, window, cx));
            }
            for f in &node.files {
                out.push(self.file_row(f, depth + 1, tc, window, cx));
            }
        }
        out
    }

    fn file_row(
        &self,
        f: &TreeFile,
        depth: usize,
        tc: &TreeCtx,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = tc.p;
        let name = f.path.last().cloned().unwrap_or_default();
        let on = tc.sel.contains(&f.index);
        let share = match f.have {
            Some(h) if f.length > 0 => Some(h as f64 / f.length as f64),
            _ => None,
        };
        let hover = p.raise;
        let idx = f.index;
        let label: AnyElement = if tc.editable {
            div()
                .id(SharedString::from(format!("ft-chk-f{idx}")))
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .cursor_pointer()
                .child(check_box(on, false, p))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(crate::theme::svg_icon(file_svg(&name), 12., p.text_3))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_color(if on { p.text } else { p.text_3 })
                                .child(name.clone()),
                        ),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.set_ticks(vec![idx], !on, cx)))
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(crate::theme::svg_icon(file_svg(&name), 12., p.text_3))
                .child(div().min_w_0().truncate().child(name.clone()))
                .into_any_element()
        };
        let mut row = div()
            .id(SharedString::from(format!("ft-f-{idx}")))
            .flex()
            .items_center()
            .gap(px(8.))
            .py(px(3.))
            .pr(px(12.))
            .pl(px(depth as f32 * 18. + 24.))
            .min_h(px(30.))
            .hover(move |s| s.bg(hover))
            .child(label);
        if let Some(s) = share.filter(|_| on) {
            row = row.child(
                div()
                    .id(SharedString::from(format!("ft-p-{idx}")))
                    .w(px(70.))
                    .h(px(4.))
                    .flex_shrink_0()
                    .rounded(px(2.))
                    .bg(p.raise_3)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(px(70. * s.clamp(0., 1.) as f32))
                            .bg(if s >= 1. { p.green } else { p.blue }),
                    )
                    .tooltip(ui::tip(percent(s))),
            );
        }
        if let Some(act) = self.file_actions(f, &name, on, tc, window, cx) {
            row = row.child(act);
        }
        row.child(size_cell(bytes(f.length), p).w(px(64.)))
            .into_any_element()
    }

    /// `.ft-act`: the priority (Intake, ticked files) and Play for media files.
    fn file_actions(
        &self,
        f: &TreeFile,
        name: &str,
        on: bool,
        tc: &TreeCtx,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let p = tc.p;
        let media = on && bolttorrent_services::is_media(name);
        let row = tc.rows.iter().find(|r| r.index == f.index);
        let prio = (tc.editable && on).then_some(()).and(row).map(|r| {
            let hi = r.priority == Priority::High;
            let idx = f.index;
            let pick: OnPick = Rc::new(move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
                let Some(h) = this.hash.clone() else { return };
                let to = if i == 1 {
                    Priority::High
                } else {
                    Priority::Normal
                };
                let task = this.call(
                    L(
                        "Couldn't change the priority",
                        "Не удалось сменить приоритет",
                    ),
                    move |b| b.set_file_priority(&h, vec![idx], to),
                    cx,
                );
                cx.spawn(
                    async move |this: gpui_kit::WeakEntity<Self>, cx: &mut gpui_kit::AsyncApp| {
                        task.await;
                        let _ = this.update(cx, |this, cx| this.reload_files(cx));
                    },
                )
                .detach();
            });
            let width = match lang() {
                Lang::En => 70.,
                Lang::Ru => 86.,
            };
            self.select_with_popup(
                &format!("ft-prio-{idx}"),
                if hi {
                    L("High", "Высокий")
                } else {
                    L("Normal", "Обычный")
                },
                true,
                hi,
                width,
                Popup::Priority(idx),
                vec![
                    (L("Normal", "Обычный").to_owned(), !hi),
                    (L("High", "Высокий").to_owned(), hi),
                ],
                pick,
                window,
                p,
                cx,
            )
        });
        if !media && prio.is_none() {
            return None;
        }
        let has_prio = prio.is_some();
        let mut act: Div = div().flex().items_center().flex_shrink_0();
        if has_prio {
            act = act.min_w(px(128.)).gap(px(6.));
        }
        if let Some(prio) = prio {
            act = act.child(prio);
        }
        if media {
            let h = tc.hash.clone();
            let idx = f.index;
            let tip = l2(format!("Play “{name}”"), format!("Смотреть «{name}»"));
            act = act.child(
                icon_button(
                    SharedString::from(format!("ft-play-{idx}")),
                    glyph::PLAY,
                    true,
                    &tip,
                    p,
                )
                .pl(px(1.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        L("Couldn't open the player", "Не удалось открыть плеер"),
                        move |b| b.open_in_player(&h, Some(idx)),
                        cx,
                    );
                })),
            );
        }
        Some(act.into_any_element())
    }
}

/// `.ft-sz`: a size at the end of a row.
fn size_cell(text: String, p: &Palette) -> Div {
    div()
        .ml_auto()
        .flex_shrink_0()
        .flex()
        .justify_end()
        .whitespace_nowrap()
        .text_size(px(12.))
        .font_weight(FontWeight::NORMAL)
        .text_color(p.text_3)
        .child(text)
}

#[cfg(test)]
mod tests {
    #[test]
    fn media_is_known_by_its_extension() {
        assert!(bolttorrent_services::is_media("01 — part 1.MKV"));
        assert!(bolttorrent_services::is_media("song.flac"));
        assert!(!bolttorrent_services::is_media("readme.txt"));
        assert!(!bolttorrent_services::is_media("mkv"));
    }
}
