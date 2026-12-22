//! The question before torrents leave the list: one or several, and for downloads optionally with
//! their files. Air's files are never deleted.
//!
//! Without the files it is a small thing that can be taken back (`AppModel::removed`), and looks
//! so. With them it cannot: then, and only then, there is red in it, the button says how much
//! goes, and Enter does not press it. What is asked stands still while it is read: the numbers
//! are those it opened with, and ticking the box moves nothing.

use std::rc::Rc;

use gpui_kit::{
    AsyncApp, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _, Styled as _,
    WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{Kind, RemoveMode, Torrent},
    format::bytes,
    i18n::{L, Lang, count, here, lang},
    model::{AppModel, ToastTone},
    theme::{self, KeyStop as _, Palette},
    views::{
        dialogs::{
            Btn, DialogFocus, Frame, OnClose, Shown, Size, btn, check, dialog, question,
            scroll_thumb,
        },
        list::actions::{names_of, report_batch, told_removed},
    },
};

pub struct RemoveView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    shown: Shown<Vec<Torrent>>,
    with_files: bool,
    /// The hashes the dialog was opened for: a new set unticks the box.
    for_hashes: Option<Vec<String>>,
    /// The torrents as they were when it opened.
    asked: Vec<Torrent>,
    scroll: ScrollHandle,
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
            asked: Vec::new(),
            scroll: ScrollHandle::new(),
        }
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.ask_remove(None, cx));
    }

    fn remove(&mut self, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let with_files = self.with_files;
        let recycles;
        let list: Vec<(String, Kind)> = {
            let m = model.read(cx);
            recycles = to_bin(m);
            let hashes = m.removing.clone().unwrap_or_default();
            m.snap
                .as_deref()
                .map(|s| {
                    s.torrents
                        .iter()
                        .filter(|t| hashes.contains(&t.info_hash))
                        .map(|t| (t.info_hash.clone(), t.kind))
                        .collect()
                })
                .unwrap_or_default()
        };
        model.update(cx, |m, cx| {
            m.ask_remove(None, cx);
            m.set_picked(Vec::new(), cx);
        });
        // What goes with its files (Intake, when asked) and what only leaves the list.
        let (with, without): (Vec<_>, Vec<_>) = list
            .into_iter()
            .partition(|(_, kind)| *kind == Kind::Intake && with_files);
        let hashes = |l: Vec<(String, Kind)>| l.into_iter().map(|(h, _)| h).collect::<Vec<_>>();
        let (with, without) = (hashes(with), hashes(without));
        let backend = model.read(cx).backend();
        let names = names_of(model.read(cx), &without);
        cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
            if !with.is_empty() {
                let result = backend.remove_many(with, true).await;
                // Those whose files stayed are told by `report_batch`.
                let gone = result.as_ref().map_or(0, |b| b.done.len() - b.left.len());
                model.update(cx, |m, cx| {
                    report_batch(m, L("Couldn't remove", "Не удалось убрать"), result, None, cx);
                    if gone > 0 {
                        m.toast(deleted_text(gone, recycles), ToastTone::Ok, None, None, cx);
                    }
                });
            }
            // These can come back, so they are told of by themselves, with the way back.
            if !without.is_empty() {
                let result = backend.remove_many(without, false).await;
                model.update(cx, |m, cx| told_removed(m, result, names, cx));
            }
        })
        .detach();
    }
}

/// Whether deleted files go to the Recycle Bin (Settings → Downloads).
pub(crate) fn to_bin(m: &AppModel) -> bool {
    (m.snap.as_deref()).is_some_and(|s| s.settings.adding.remove_mode == RemoveMode::RecycleBin)
}

/// The toast after removing with the files: how many (`bin`: they are in the Recycle Bin).
pub(crate) fn deleted_text(n: usize, bin: bool) -> String {
    match (lang(), bin) {
        (Lang::En, false) => format!("Deleted with files: {n}"),
        (Lang::Ru, false) => format!("Удалено с файлами: {n}"),
        (Lang::En, true) => here(format!("Removed, files in the Recycle Bin: {n}")),
        (Lang::Ru, true) => format!("Удалено, файлы в\u{a0}корзине: {n}"),
    }
}

/// The words of the question for `n` torrents: what happens to their files, as the box says now.
/// Two lines at most in either state, so that a tick moves nothing under the pointer.
struct Words {
    title: String,
    /// A sentence a line.
    text: Vec<&'static str>,
    go: String,
}

/// What the question is about: how many torrents, whether all of them are Air's (whose files are
/// never deleted) or some are, how much is on the disk, whether the files go to the bin.
#[derive(Clone, Copy)]
struct About {
    n: usize,
    air: bool,
    some_air: bool,
    /// The only one is a download not finished yet.
    unfinished: bool,
    bytes: u64,
    bin: bool,
}

fn words(a: About, with_files: bool) -> Words {
    let ru = lang() == Lang::Ru;
    let one = a.n == 1;
    let many = count(
        a.n as u64,
        ["torrent", "torrents"],
        ["раздачу", "раздачи", "раздач"],
    );
    let title = match (with_files, one) {
        (false, true) => L("Remove from the list?", "Убрать из списка?").to_owned(),
        (true, true) => L("Delete with the files?", "Удалить вместе с файлами?").to_owned(),
        (false, false) if ru => format!("Убрать {many} из списка?"),
        (false, false) => format!("Remove {many} from the list?"),
        (true, false) if ru => format!("Удалить {many} вместе с файлами?"),
        (true, false) => format!("Delete {many} with the files?"),
    };
    let mut text = match (with_files, a.bin) {
        (true, true) => vec![L("The files go to the Recycle Bin.", "Файлы уйдут в\u{a0}корзину.")],
        (true, false) => vec![
            L("The files skip the Recycle Bin.", "Файлы удаляются мимо корзины."),
            L("They can't be restored.", "Вернуть их будет нельзя."),
        ],
        (false, _) => vec![
            match (a.air, one && a.unfinished) {
                (true, _) => L(
                    "The files stay on the disk, BoltTorrent never deletes them.",
                    "Файлы останутся на\u{a0}диске, BoltTorrent их не\u{a0}удаляет.",
                ),
                (_, true) => L(
                    "What is downloaded stays on the disk.",
                    "Скачанное останется на\u{a0}диске.",
                ),
                _ => L("The files stay on the disk.", "Файлы останутся на\u{a0}диске."),
            },
            if one {
                L("The torrent can be brought back right away.", "Раздачу можно будет сразу вернуть.")
            } else {
                L("The torrents can be brought back right away.", "Раздачи можно будет сразу вернуть.")
            },
        ],
    };
    if with_files && a.some_air {
        text.push(L(
            "Files seeded through the VPN stay on the disk.",
            "Файлы, которые раздаются через VPN, останутся на\u{a0}диске.",
        ));
    }
    let size = bytes(a.bytes);
    let go = match (with_files, a.bin) {
        (false, _) => L("Remove", "Убрать").to_owned(),
        (true, true) => L("Move to the Recycle Bin", "Удалить в\u{a0}корзину").to_owned(),
        (true, false) if ru => format!("Удалить {size} навсегда"),
        (true, false) => format!("Delete {size} for good"),
    };
    Words { title, text, go }
}

/// The torrents by name with their sizes, when there are several: four and a half in sight, the
/// half says that there are more.
fn names(list: &[Torrent], scroll: &ScrollHandle, p: &Palette) -> gpui_kit::Div {
    let row = theme::fs(13.) * 2.;
    let inside = row * list.len().min(4) as f32 + if list.len() > 4 { row / 2. } else { px(0.) };
    let mut rows = div()
        .id("rm-names")
        .track_scroll(scroll)
        .key_scroll(scroll)
        .h(inside)
        .overflow_y_scroll()
        .flex()
        .flex_col();
    for t in list {
        rows = rows.child(
            div()
                .flex_shrink_0()
                .h(row)
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(div().flex_1().min_w_0().truncate().child(t.name.clone()))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(p.text_3)
                        .font_features(theme::tnum())
                        .child(bytes(t.progress_bytes)),
                ),
        );
    }
    div()
        .relative()
        .rounded(theme::r(8.))
        .border_1()
        .border_color(p.line)
        .bg(p.bg)
        .py(px(4.))
        .overflow_hidden()
        .text_size(theme::fs(13.))
        .child(rows)
        .children(scroll_thumb(scroll, p.line_2))
}

impl Render for RemoveView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let bin = to_bin(m);
        let hashes = m.removing.clone();
        let ticked = m.remove_ticked;
        let there: Vec<Torrent> = match &hashes {
            Some(hashes) => hashes.iter().filter_map(|h| m.torrent(h).cloned()).collect(),
            None => Vec::new(),
        };
        let open = hashes.is_some() && !there.is_empty();
        let opened = self.focus.sync(open, window, cx);
        // Every opening starts unticked (but for Shift+Del), also one for the same torrents
        // while the last one is still fading out: deleting the files is never carried over.
        if open && (opened || hashes != self.for_hashes) {
            let shrank = !opened
                && self.for_hashes.as_ref().is_some_and(|was| there.iter().all(|t| was.contains(&t.info_hash)));
            self.for_hashes = hashes;
            if !shrank {
                self.with_files = ticked;
                self.scroll = ScrollHandle::new();
                self.asked = there.clone();
            }
        }
        // What is asked does not change while it is read: the sizes are those it opened with.
        self.asked.retain(|t| there.iter().any(|x| x.info_hash == t.info_hash) || !open);
        let asked = self.asked.clone();
        let Some((list, at)) = self.shown.tick(open.then_some(asked), window, cx) else {
            self.for_hashes = None;
            self.asked = Vec::new();
            return div().into_any_element();
        };

        let intake = |t: &&Torrent| t.kind == Kind::Intake;
        let about = About {
            n: list.len(),
            air: list.iter().all(|t| t.kind == Kind::Air),
            some_air: list.iter().any(|t| t.kind == Kind::Air),
            unfinished: list.iter().all(|t| !t.finished),
            bytes: list.iter().filter(intake).map(|t| t.progress_bytes).sum(),
            bin,
        };
        let with_files = self.with_files && !about.air;
        let said = words(about, with_files);
        // Red is for what cannot be taken back.
        let for_good = with_files && !bin;

        let mut body = div().flex().flex_col().gap(px(12.)).pt(px(4.)).pb(px(8.));
        body = match list.as_slice() {
            [one] => body.child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(one.name.clone()),
            ),
            many => body.child(names(many, &self.scroll, &p)),
        };
        // Room for the longer of the two texts: nothing moves when the box is ticked.
        let lines = if about.some_air && !about.air { 3. } else { 2. };
        body = body.child(
            div()
                .min_h(theme::fs(20.) * lines)
                .line_height(theme::fs(20.))
                .text_color(if for_good { p.red } else { p.text_2 })
                .children(said.text.into_iter().map(|line| div().child(line))),
        );
        if !about.air {
            // The size stands in the label only when there is one: a download that has nothing
            // yet may still have made its files.
            let label = match (lang(), about.bytes) {
                (_, 0) => L("Delete the files too", "Удалить и файлы").to_owned(),
                (Lang::En, b) => format!("Delete the files too, {}", bytes(b)),
                (Lang::Ru, b) => format!("Удалить и файлы, {}", bytes(b)),
            };
            let mut tick = p;
            if for_good {
                (tick.k, tick.k_ink) = (p.red, theme::ink_for(p.red));
            }
            body = body.child(
                check("rm-files", with_files, false, label, &tick)
                    .debug_selector(|| "rm-files".into())
                    .mx(px(-10.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(theme::r(8.))
                    .when(for_good, |d| d.bg(p.red.opacity(0.1)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.with_files = !this.with_files;
                        cx.notify();
                    })),
            );
        }

        let look = match (with_files, bin) {
            (false, _) => Btn::Solid,
            (true, true) => Btn::Caution,
            (true, false) => Btn::Danger,
        };
        let footer = vec![
            btn("rm-cancel", Btn::Ghost, Size::Md, None, L("Cancel", "Отмена"), false, &p)
                .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
                .into_any_element(),
            btn("rm-go", look, Size::Md, None, said.go, false, &p)
                .on_click(cx.listener(|this, _, _, cx| this.remove(cx)))
                .into_any_element(),
        ];
        let frame = Frame {
            id: "remove",
            width: super::QUESTION_W,
            title: said.title.into(),
            sub: None,
            body: body.into_any_element(),
            footer: Some(footer),
            at,
            body_scrolls: false,
        };
        let close: OnClose<Self> = Rc::new(|this, window, cx| this.close(window, cx));
        if for_good {
            // Enter answers a question, but never this one: files that cannot be restored take a
            // press of the button itself, with the pointer or after Tab went to it.
            return dialog(frame, &self.focus.handle, &p, window, cx, close);
        }
        let go: OnClose<Self> = Rc::new(|this, _, cx| this.remove(cx));
        question(frame, &self.focus.handle, &p, window, cx, close, go)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every state of the question in both languages: a tick changes what is said, never how
    /// much room it takes by more than a line, and only a deletion for good says so.
    #[test]
    fn the_words_say_what_happens_to_the_files() {
        let _g = crate::i18n::TEST_LOCK.lock();
        let about = About {
            n: 1,
            air: false,
            some_air: false,
            unfinished: false,
            bytes: 4_400_000_000,
            bin: false,
        };
        crate::i18n::set_lang(Lang::Ru);
        let w = words(about, true);
        assert_eq!(w.title, "Удалить вместе с файлами?");
        assert!(w.text.concat().contains("нельзя") && w.go.starts_with("Удалить 4,") && w.go.ends_with("навсегда"));
        let w = words(About { bin: true, ..about }, true);
        assert!(w.text.concat().contains("корзину") && !w.go.contains("навсегда"));
        let w = words(About { n: 40, ..about }, false);
        assert_eq!(w.title, "Убрать 40 раздач из списка?");
        assert!(w.text.concat().contains("вернуть"));
        let w = words(About { n: 3, some_air: true, ..about }, true);
        assert!(w.text.concat().contains("VPN"), "{:?}", w.text);
        crate::i18n::set_lang(Lang::En);
        assert_eq!(words(about, false).go, "Remove");
        assert_eq!(words(About { n: 40, ..about }, true).title, "Delete 40 torrents with the files?");
    }
}
