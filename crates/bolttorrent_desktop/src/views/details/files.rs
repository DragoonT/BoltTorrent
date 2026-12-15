//! The Files tab (`Files` of Details.tsx with FileTree.tsx): the tree with ticks and folder
//! totals, progress per file, the priority of each file (Intake), Play in the owner's player,
//! and Apply / Discard for a changed selection.
//!
//! The window has no player of its own: Play opens the file in the owner's player through the
//! local stream server, like "Open playlist in player" does for the whole torrent.

use std::{collections::BTreeSet, rc::Rc};

use gpui_kit::{
    AnyElement, Context, Div, Focusable as _, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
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

/// The files whose path holds every word of the filter (any case, in any order).
pub fn matching(rows: &[FileRow], q: &str) -> Vec<u32> {
    let words: Vec<String> = q.split_whitespace().map(str::to_lowercase).collect();
    rows.iter()
        .filter(|f| {
            let path = f.path.join("/").to_lowercase();
            words.iter().all(|w| path.contains(w.as_str()))
        })
        .map(|f| f.index)
        .collect()
}

/// What one frame of the tree reads.
struct TreeCtx<'a> {
    /// The rows by file index: a row looks its file up once, not through the whole list
    /// (which made a torrent of thousands of files quadratic).
    rows: std::collections::HashMap<u32, &'a FileRow>,
    sel: &'a BTreeSet<u32>,
    editable: bool,
    hash: String,
    /// The torrent's folder on disk (Copy path).
    folder: String,
    p: &'a Palette,
    /// The column is narrow (Tablo's panel): a file takes two lines, its name and size on the
    /// first, its progress, priority and Play under them.
    narrow: bool,
    /// The width of the actions' place at the end of a row, the same in every row so the
    /// progress bars stand in one column: the priority and Play (Intake), Play alone (a
    /// torrent with media), or none.
    act_w: f32,
    /// The torrent has media: a row without Play keeps its place empty, so every priority
    /// stands in one column.
    play_slot: bool,
}

impl DetailsView {
    pub(super) fn render_files(
        &mut self,
        t: &Torrent,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.ensure_inputs(window, cx);
        let q_box = self.inputs.as_ref().map(|i| i.files_q.clone());
        if std::mem::take(&mut self.clear_files_q)
            && let Some(q) = &q_box
        {
            q.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        }
        let q = q_box
            .as_ref()
            .map(|q| q.read(cx).value().trim().to_lowercase())
            .unwrap_or_default();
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
        // Below ~540 px (at 100 %) the name would get no room beside the bar, the priority,
        // Play and the size.
        let narrow = self
            .room
            .is_some_and(|r| r < 540. * super::panel::text_scale());

        let mut head = div()
            .flex()
            .when(narrow, |d| d.flex_col().items_start())
            .when(!narrow, |d| d.items_center())
            .gap(px(if narrow { 8. } else { 10. }))
            .px(px(16.))
            .mb(px(4.))
            .text_size(crate::theme::fs(12.))
            .child(
                div()
                    .when(!narrow, |d| d.flex_1())
                    .min_w_0()
                    .text_size(crate::theme::fs(12.))
                    .line_height(crate::theme::fs(17.))
                    .text_color(p.text_3)
                    .child(if editable {
                        L(
                            "Untick what you don't need — those files won't download. High priority files come first. ▶ plays a file while it downloads. The pencil renames a file or a folder on disk.",
                            "Снимите галочки с ненужного — эти файлы не будут скачиваться. Файлы с высоким приоритетом качаются первыми. ▶ — смотреть, пока качается. Карандаш переименовывает файл или папку на диске.",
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

        // Many files: a filter, and ticks for what it shows. A filter shows the matches as a
        // flat list of paths, so none hides in a closed folder.
        let found = matching(&rows, &q);
        let tools = (rows.len() > 1).then(|| {
            self.files_tools(
                &rows,
                &found,
                &q,
                editable,
                narrow,
                q_box.as_ref(),
                window,
                p,
                cx,
            )
        });

        let tc = TreeCtx {
            rows: rows.iter().map(|r| (r.index, r)).collect(),
            sel: &sel,
            editable,
            hash: t.info_hash.clone(),
            folder: t.folder.clone(),
            p,
            narrow,
            act_w: match (editable, any_media) {
                (true, _) => 128.,
                (false, true) => 26.,
                (false, false) => 0.,
            },
            play_slot: any_media,
        };
        let mut tree = div().flex().flex_col().text_size(crate::theme::fs(13.));
        if q.is_empty() {
            for d in &top.dirs {
                for row in self.folder_rows(d, 0, &tc, window, cx) {
                    tree = tree.child(row);
                }
            }
            for f in &top.files {
                tree = tree.child(self.file_row(f, 0, &tc, window, cx));
            }
        } else if found.is_empty() {
            tree = tree.child(
                div()
                    .px(px(16.))
                    .pt(px(6.))
                    .child(ui::note(L("No file matches.", "Таких файлов нет."), p)),
            );
        } else {
            let found: std::collections::HashSet<u32> = found.iter().copied().collect();
            for f in rows.iter().filter(|f| found.contains(&f.index)) {
                let flat = TreeFile {
                    index: f.index,
                    path: vec![f.path.join("/")],
                    length: f.length,
                    have: Some(f.have_bytes),
                };
                tree = tree.child(self.file_row(&flat, 0, &tc, window, cx));
            }
        }
        div()
            .pt(px(4.))
            .flex()
            .flex_col()
            .child(head)
            .children(tools)
            .child(tree)
            .into_any_element()
    }

    /// The filter box, the count it finds, and (Intake) ticks for every file it shows.
    #[allow(clippy::too_many_arguments)]
    fn files_tools(
        &self,
        rows: &[FileRow],
        found: &[u32],
        q: &str,
        editable: bool,
        narrow: bool,
        q_box: Option<&gpui_kit::Entity<gpui_kit::component::input::InputState>>,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Narrow: the filter box takes the whole width, the count and the ticks go under it.
        let mut boxed = None;
        let mut bar = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(8.))
            .px(px(16.))
            .pt(px(4.))
            .pb(px(8.));
        if let Some(b) = q_box {
            let focused = b.focus_handle(cx).is_focused(window);
            let field = div()
                .when(narrow, |d| d.w_full())
                .when(!narrow, |d| d.w(px(240.)).flex_shrink_0())
                .child(ui::input(b, focused, p));
            if narrow {
                boxed = Some(div().px(px(16.)).pt(px(4.)).child(field));
                bar = bar.pt(px(8.));
            } else {
                bar = bar.child(field);
            }
        }
        let shown = if q.is_empty() {
            count(
                rows.len() as u64,
                ["file", "files"],
                ["файл", "файла", "файлов"],
            )
        } else {
            l2(
                format!("{} of {}", found.len(), rows.len()),
                format!("{} из {}", found.len(), rows.len()),
            )
        };
        bar = bar.child(
            // Never narrower than its words: short of room the ticks wrap under it rather
            // than the count running into them.
            div()
                .flex_grow(1.)
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(crate::theme::fs(12.))
                .font_features(crate::theme::tnum())
                .text_color(p.text_3)
                .child(shown),
        );
        if editable && !found.is_empty() {
            let (on, off) = (found.to_vec(), found.to_vec());
            let (tick, untick) = if q.is_empty() {
                (L("Tick all", "Отметить все"), L("Untick all", "Снять все"))
            } else {
                (
                    L("Tick these", "Отметить найденные"),
                    L("Untick these", "Снять с найденных"),
                )
            };
            // The two ticks stay together, wrapping as one.
            bar = bar.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .gap(px(8.))
                    .child(
                        button("ft-all", Variant::Ghost, true, None, tick, false, p).on_click(
                            cx.listener(move |this, _, _, cx| this.set_ticks(on.clone(), true, cx)),
                        ),
                    )
                    .child(
                        button("ft-none", Variant::Ghost, true, None, untick, false, p).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.set_ticks(off.clone(), false, cx)
                            }),
                        ),
                    ),
            );
        }
        match boxed {
            Some(b) => div()
                .flex()
                .flex_col()
                .child(b)
                .child(bar)
                .into_any_element(),
            None => bar.into_any_element(),
        }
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
                .text_size(crate::theme::fs(13.))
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
        window: &mut Window,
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

        // The folder's path in the torrent: its id counts the folders down to it.
        let depth_in_torrent = node.id.matches('.').count();
        let folder_path: Option<Vec<String>> = files
            .first()
            .and_then(|f| f.path.get(..depth_in_torrent))
            .filter(|p| p.last() == Some(&node.name))
            .map(<[String]>::to_vec);
        let renaming = folder_path
            .as_ref()
            .filter(|_| tc.editable)
            .and_then(|path| self.rename_field(path, window, p, cx));
        let copy = folder_path.as_ref().filter(|_| renaming.is_none()).map(|path| {
            self.copy_path_button(
                format!("ft-cp-{}", node.id),
                super::copy_path::disk_path(&tc.folder, path),
                p,
                cx,
            )
        });
        let pencil = folder_path
            .filter(|_| tc.editable && renaming.is_none())
            .map(|path| self.rename_button(format!("ft-ren-{}", node.id), path, true, p, cx));
        let name = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .min_w_0()
            .child(
                crate::theme::svg_icon(if open { "folder-open" } else { "folder" }, 16., p.text_3)
                    .mr(px(2.)),
            )
            .child(div().min_w_0().truncate().child(node.name.clone()))
            .children(pencil)
            .children(copy);
        let label: AnyElement = if let Some(field) = renaming {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(check_box(all_on, some_on, p))
                .child(field)
                .into_any_element()
        } else if tc.editable {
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
                    .rounded(crate::theme::r(4.))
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
                        12.,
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
        window: &mut Window,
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
        // The file's own path (a filtered list shows it flattened).
        let real = tc
            .rows
            .get(&idx)
            .map_or_else(|| f.path.clone(), |r| r.path.clone());
        let renaming = tc
            .editable
            .then(|| self.rename_field(&real, window, p, cx))
            .flatten();
        let label: AnyElement = if let Some(field) = renaming {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(check_box(on, false, p))
                .child(field)
                .into_any_element()
        } else if tc.editable {
            let pencil =
                self.rename_button(format!("ft-ren-f{idx}"), real.clone(), false, p, cx);
            let copy = self.copy_path_button(
                format!("ft-cp-f{idx}"),
                super::copy_path::disk_path(&tc.folder, &real),
                p,
                cx,
            );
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
                        )
                        .child(pencil)
                        .child(copy),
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
                .child(self.copy_path_button(
                    format!("ft-cp-f{idx}"),
                    super::copy_path::disk_path(&tc.folder, &real),
                    p,
                    cx,
                ))
                .into_any_element()
        };
        let bar = share.filter(|_| on).map(|s| {
            div()
                .id(SharedString::from(format!("ft-p-{idx}")))
                .map(|d| {
                    if tc.narrow {
                        d.flex_1().min_w(px(40.))
                    } else {
                        d.flex_shrink_0().w(px(70.))
                    }
                })
                .py(px(4.))
                .child(
                    crate::views::tablo::meters::meter(
                        s as f32,
                        4.,
                        if s >= 1. { p.k } else { p.text },
                        p.piece_miss,
                    )
                    .w_full(),
                )
                .tooltip(ui::tip(percent(s)))
        });
        let act = self.file_actions(f, &name, on, tc, window, cx);
        let row = div()
            .id(SharedString::from(format!("ft-f-{idx}")))
            .py(px(3.))
            .pr(px(12.))
            .pl(px(depth as f32 * 18. + 24.))
            .min_h(px(30.))
            .hover(move |s| s.bg(hover));
        if tc.narrow {
            // The name over its progress: the tick and the icon stand before the name, so the
            // second line starts under the name.
            let under = if tc.editable {
                16. + 10. + 12. + 6.
            } else {
                12. + 6.
            };
            let second = (bar.is_some() || act.is_some()).then(|| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(under))
                    .children(bar)
                    .when(act.is_some(), |d| d.child(div().ml_auto().children(act)))
            });
            return row
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .min_h(px(24.))
                        .child(label)
                        .child(size_cell(bytes(f.length), p)),
                )
                .children(second)
                .into_any_element();
        }
        row.flex()
            .items_center()
            .gap(px(8.))
            .child(label)
            .children(bar)
            .when(tc.act_w > 0., |d| {
                d.child(
                    div()
                        .flex_shrink_0()
                        .w(px(tc.act_w))
                        .flex()
                        .justify_end()
                        .children(act),
                )
            })
            .child(size_cell(bytes(f.length), p).w(px(64.)))
            .into_any_element()
    }

    /// `.ft-act`: the priority (Intake, ticked files) and Play for media files.
    fn file_actions(
        &self,
        f: &TreeFile,
        name: &str,
        on: bool,
        tc: &TreeCtx,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let p = tc.p;
        let media = on && bolttorrent_services::is_media(name);
        let row = tc.rows.get(&f.index).copied();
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
            act = act.gap(px(6.));
        }
        if let Some(prio) = prio {
            act = act.child(prio);
        }
        if has_prio && !media && tc.play_slot {
            // Play's place, empty (the 26 px button).
            act = act.child(div().w(px(26.)).flex_shrink_0());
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
        .text_size(crate::theme::fs(12.))
        .font_weight(FontWeight::NORMAL)
        .font_features(crate::theme::tnum())
        .text_color(p.text_3)
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filter_wants_every_word_somewhere_in_the_path() {
        let row = |i: u32, path: &[&str]| FileRow {
            index: i,
            path: path.iter().map(|s| s.to_string()).collect(),
            length: 1,
            have_bytes: 0,
            included: true,
            priority: Priority::Normal,
        };
        let rows = [
            row(0, &["Season 1", "E01.mkv"]),
            row(1, &["Season 1", "E01.srt"]),
            row(2, &["Season 2", "E01.MKV"]),
        ];
        assert_eq!(matching(&rows, ""), vec![0, 1, 2]);
        assert_eq!(matching(&rows, "mkv"), vec![0, 2]);
        assert_eq!(matching(&rows, "mkv season 2"), vec![2]);
        assert_eq!(matching(&rows, "SRT"), vec![1]);
        assert!(matching(&rows, "flac").is_empty());
    }

    #[test]
    fn media_is_known_by_its_extension() {
        assert!(bolttorrent_services::is_media("01 — part 1.MKV"));
        assert!(bolttorrent_services::is_media("song.flac"));
        assert!(!bolttorrent_services::is_media("readme.txt"));
        assert!(!bolttorrent_services::is_media("mkv"));
    }
}
