//! What needs no question, folded: every name as it is and as it will be, and the files that are not touched. Only the
//! rows in sight are drawn.

use std::{collections::HashSet, rc::Rc};

use bolttorrent_services::renaming::{Episode, Why};
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled, Window, component::input::Input, div,
    prelude::FluentBuilder as _, px,
};

use super::{
    Key, RenameFilesView, TextBox, cards,
    draw::{SIDE, small},
    plan::{Kind, Outcome, Reading},
};
use crate::theme::{KeyStop as _, Words as _};
use crate::{
    i18n::{L, Lf},
    theme::{self, Palette},
    views::{
        dialogs::{icon_button, input_frame, tip},
        list::viewport::line_key,
    },
};

/// The height of a row until one was drawn.
const ROW: f32 = 34.;

#[derive(Clone, Copy, PartialEq, Hash)]
enum Line {
    /// The folder of this file.
    Folder(usize),
    File(usize),
    /// Subtitles, under their video.
    Mate(usize),
}

impl RenameFilesView {
    pub(super) fn tables(&mut self, r: &Reading, out: &Rc<Outcome>, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let job = self.job.as_ref().expect("drawn while there is one");
        let editing = job.editing.as_ref().map(|e| e.0);
        // What is asked about stands in its question, until it is answered.
        let whole = |kind: Kind| matches!(kind, Kind::NoEpisodes | Kind::NoNumbers | Kind::NumberLeftOut | Kind::Alike);
        let asked: HashSet<usize> = (out.cards.iter())
            .filter(|(c, open)| *open && !whole(c.kind))
            .flat_map(|(c, _)| c.files.iter().copied())
            .filter(|at| Some(*at) != editing)
            .collect();
        let rows: Vec<usize> = r.main.iter().copied().filter(|at| !asked.contains(at)).collect();
        let ready = rows.iter().filter(|at| out.rows[**at].goes()).count();
        let (open, rest_open) = (job.ready, job.rest);
        let title = Lf!("Ready: {ready} of {all}", "Готово: {ready} из {all}", all = r.main.len());
        let hint = L("look at them and correct them", "посмотреть и\u{a0}поправить").to_owned();
        let mut body = div().mt(px(10.)).flex_shrink_0().col();
        if !rows.is_empty() {
            body = body.child(self.fold("rf-ready", title, hint, open, p, cx));
            if open {
                body = body.child(head(p)).child(self.list(&rows, false, r, out, window, p, cx));
            }
        }
        if !r.extra.is_empty() {
            // Where nothing else is there, what gets a name stays in this list too.
            let ready = r.extra.iter().filter(|at| r.main.is_empty() && out.rows[**at].goes()).count();
            let title = match ready {
                0 => Lf!("Not touched: {n}", "Не трогаем: {n}", n = r.extra.len()),
                _ => Lf!("Ready: {ready} of {all}", "Готово: {ready} из {all}", all = r.extra.len()),
            };
            let few: Vec<&str> = r.extra.iter().take(4).map(|at| r.files[*at].name()).collect();
            body = body.child(self.fold("rf-rest", title, few.join(crate::i18n::comma()), rest_open, p, cx));
            if rest_open {
                let extra = r.extra.clone();
                body = body.child(self.list(&extra, true, r, out, window, p, cx));
            }
        }
        body.into_any_element()
    }

    fn fold(&self, id: &'static str, title: String, hint: String, open: bool, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let (hover, press) = (p.raise_2, p.raise_3);
        div()
            .named(id)
            .mx(px(SIDE - 8.))
            .px(px(8.))
            .min_h(px(34.))
            .row(8.)
            .rounded(theme::r(8.))
            .cursor_pointer()
            .key_stop()
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(press))
            .text(13., 18.)
            .child(theme::svg_icon(if open { "chevron-down" } else { "chevron-right" }, 16., p.text_2))
            .child(div().flex_shrink_0().font_weight(FontWeight::SEMIBOLD).font_features(theme::tnum()).child(title))
            .child(div().rest().truncate().text_color(p.text_2).child(hint))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(job) = &mut this.job {
                    let fold = if id == "rf-ready" { &mut job.ready } else { &mut job.rest };
                    *fold = !*fold;
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn list(&mut self, files: &[usize], rest: bool, r: &Reading, out: &Outcome, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let mut lines = Vec::with_capacity(files.len() + 8);
        let mut folder: Option<&[String]> = None;
        for at in files.iter().copied() {
            let own = r.files[at].folder();
            if folder != Some(own) {
                folder = Some(own);
                if !own.is_empty() {
                    lines.push(Line::Folder(at));
                }
            }
            lines.push(Line::File(at));
            if out.rows[at].new.is_some() {
                lines.extend(r.files[at].mates.iter().map(|m| Line::Mate(*m)));
            }
        }
        let editing = self.job.as_ref().and_then(|j| j.editing.as_ref()).map(|e| e.0);
        let keep = editing.and_then(|at| lines.iter().position(|l| *l == Line::File(at)));
        let measured = if rest { self.rest_lines.clone() } else { self.lines.clone() };
        let part = measured.part(&self.scroll, lines.len(), ROW, |i| line_key(lines[i]), keep, window);
        let drawn = lines[part.range.clone()]
            .iter()
            .map(|l| {
                let el = match l {
                    Line::Folder(at) => folder_line(*at, r, out, p),
                    Line::File(at) => self.file_line(*at, editing == Some(*at), r, out, window, p, cx),
                    Line::Mate(at) => mate_line(*at, r, out, p),
                };
                (line_key(l), el)
            })
            .collect();
        measured.list(part, drawn, &self.scroll, cx.entity_id()).into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn file_line(&mut self, at: usize, editing: bool, r: &Reading, out: &Outcome, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let (file, row) = (&r.files[at], &out.rows[at]);
        let off = row.is_left();
        let (ending, kept) = (file.ending(), r.kept(at));
        let group = SharedString::from(format!("rf-row-{at}"));
        let tick = div()
            .named(format!("rf-tick-{at}"))
            .p(px(6.))
            .m(px(-6.))
            .rounded(theme::r(6.))
            .cursor_pointer()
            .key_stop()
            .child(theme::check_box(!off, false, p))
            .on_click(cx.listener(move |this, _, _, cx| this.tick(at, off, cx)));
        let new: AnyElement = if editing {
            let text = row.new.clone().unwrap_or_else(|| file.name().to_owned());
            let text = text.strip_suffix(ending).unwrap_or(&text).to_owned();
            let had = self.fields.contains_key(&Key::Row(at));
            let TextBox::Line(state) = self.field(Key::Row(at), &text, false, window, cx) else {
                unreachable!("one line")
            };
            let handle = gpui_kit::Focusable::focus_handle(&state, cx);
            if !had {
                crate::views::dialogs::focus_later(handle.clone(), window, cx);
            }
            let bad = row.stops().then(|| cards::why(r, out, at));
            div()
                .rest()
                .col()
                .gap(px(3.))
                .ml(px(-9.))
                // Esc drops the name here, not the window.
                .on_action(cx.listener(|this, _: &crate::app::CloseTop, window, cx| {
                    this.stop_editing(true, cx);
                    window.focus(&this.focus.handle, cx);
                }))
                .child(
                    input_frame(handle.is_focused(window), bad.is_some(), p).debug_selector(|| "rf-row-box".into()).child(
                        Input::new(&state).appearance(false).bordered(false).h(px(26.)).px(px(8.)).text_size(theme::fs(13.)),
                    ),
                )
                .children(bad.map(|why| small(why, p).text_color(p.red).pl(px(9.))))
                .into_any_element()
        } else {
            let (words, tone) = match (&row.new, row.why) {
                (Some(new), _) => (new.clone(), p.text),
                (None, Some(Why::Unchanged)) => (L("has this name already", "уже так называется").to_owned(), p.text_3),
                (None, _) if off => (L("not changed", "не меняется").to_owned(), p.text_3),
                _ if r.no_episodes => (L("stays as it is", "останется как есть").to_owned(), p.text_3),
                _ => (L("no number, stays as it is", "нет номера, останется как есть").to_owned(), p.text_3),
            };
            let full = SharedString::from(words.clone());
            let hover = p.raise_2;
            div()
                .named(format!("rf-new-{at}"))
                .relative()
                .rest()
                .row(0.)
                .px(px(6.))
                .mx(px(-6.))
                .py(px(3.))
                .rounded(theme::r(5.))
                .text_color(tone)
                .map(|d| if row.new.is_some() { d.children(name(&words, kept, tone)) } else { d.child(words) })
                .when(!off, |d| {
                    d.cursor_text()
                        .key_stop()
                        .hover(move |s| s.bg(hover))
                        // In the margin: the name has the room.
                        .child(
                            theme::svg_icon("pencil", 12., p.text_3)
                                .absolute()
                                .right(px(-14.))
                                .opacity(0.)
                                .group_hover(group.clone(), |s| s.opacity(1.)),
                        )
                        .tooltip(tip(full))
                        .on_click(cx.listener(move |this, _, _, cx| this.edit(at, cx)))
                })
                .into_any_element()
        };
        let undo = (row.by_hand && !off && !editing).then(|| {
            icon_button(format!("rf-back-{at}"), theme::svg_icon_inherit("undo-2", 16.), 22., 26., 5., p.text_3, p.text, p)
                .tooltip(tip(L("Corrected by hand. Back to the rule of all", "Исправлено вручную. Вернуть общее правило")))
                .on_click(cx.listener(move |this, _, _, cx| this.forget(&[at], cx)))
        });
        let tone = if off { p.text_3 } else { p.text_2 };
        let old = div()
            .id(SharedString::from(format!("rf-old-{at}")))
            .map(now)
            .row(0.)
            .text_color(tone)
            .children(name(file.name(), kept, p.text_3))
            .tooltip(tip(file.name().to_owned()));
        line()
            .group(group)
            .border_t_1()
            .border_color(p.line)
            .min_h(px(ROW))
            .child(div().w(px(16.)).flex_shrink_0().child(tick))
            .child(old)
            .child(arrow(p))
            .child(div().map(will_be).row(6.).child(new).children(undo))
            .into_any_element()
    }
}

fn line() -> Div {
    div().w_full().px(px(SIDE)).row(12.).text(13., 18.)
}

fn arrow(p: &Palette) -> Div {
    theme::svg_icon("arrow-right", 12., p.text_3).flex_shrink_0()
}

/// The two columns: the new names, which people came for, have the more room.
fn now<T: Styled>(d: T) -> T {
    d.flex_grow(2.).flex_shrink(1.).flex_basis(px(0.)).min_w_0()
}

fn will_be<T: Styled>(d: T) -> T {
    d.flex_grow(3.).flex_shrink(1.).flex_basis(px(0.)).min_w_0()
}

/// A name that is cut before `kept`, its ending, where it is too long.
fn name(whole: &str, kept: &str, tone: Hsla) -> [Div; 2] {
    let (stem, kept) = whole.strip_suffix(kept).map_or((whole, ""), |stem| (stem, kept));
    [
        div().min_w_0().truncate().child(stem.to_owned()),
        div().flex_shrink_0().text_color(tone).child(kept.to_owned()),
    ]
}

/// What the two halves are.
fn head(p: &Palette) -> Div {
    line()
        .min_h(px(26.))
        .text(12., 16.)
        .text_color(p.text_3)
        .child(div().w(px(16.)).flex_shrink_0())
        .child(div().map(now).child(L("Now", "Как сейчас")))
        .child(div().w(px(12.)).flex_shrink_0())
        .child(div().map(will_be).child(L("Will be", "Как станет")))
}

fn folder_line(at: usize, r: &Reading, out: &Outcome, p: &Palette) -> AnyElement {
    let parts = &out.rows[at].parts;
    let special = parts.season.is_some_and(|s| s.n == 0) && matches!(parts.episode, Episode::Found { .. });
    let note = special.then(|| {
        L("season 0 in the names, as servers have it for specials", "в\u{a0}имени будет сезон 0, так принято у\u{a0}спецвыпусков")
    });
    line()
        .gap(px(8.))
        .min_h(px(32.))
        .border_t_1()
        .border_color(p.line)
        .text(12., 17.)
        .child(theme::svg_icon("folder-open", 16., p.text_2).flex_shrink_0())
        .child(
            div()
                .flex_shrink(1.)
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_2)
                .child(r.files[at].folder().join(" / ")),
        )
        .children(note.map(|n| div().flex_shrink_0().text_color(p.text_3).child(n)))
        .into_any_element()
}

fn mate_line(at: usize, r: &Reading, out: &Outcome, p: &Palette) -> AnyElement {
    let (old, kept) = (r.files[at].name().to_owned(), r.kept(at));
    let new = out.rows[at].new.clone().unwrap_or_default();
    let half = |id: &str, words: &str| {
        div()
            .id(SharedString::from(format!("rf-mate-{id}-{at}")))
            .row(0.)
            .children(name(words, kept, p.text_3))
            .tooltip(tip(words.to_owned()))
    };
    line()
        .min_h(px(24.))
        .text(12., 17.)
        .text_color(p.text_3)
        .child(div().w(px(16.)).flex_shrink_0())
        .child(half("old", &old).map(now))
        .child(arrow(p))
        .child(half("new", &new).map(will_be))
        .into_any_element()
}
