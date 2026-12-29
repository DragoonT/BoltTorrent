//! The questions: only what the program is not sure of, each with the answer that is ready. One that is answered folds into a line.

use std::rc::Rc;

use bolttorrent_services::renaming::Why;
use gpui_kit::base::input::{Enter, IndentInline, OutdentInline};
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window,
    component::input::{Input, Textarea},
    div,
    prelude::FluentBuilder as _,
    px,
};

use super::{
    Key, RenameFilesView, TextBox,
    draw::{act, chars_n, plate, quiet, small},
    files_n,
    plan::{self, Card, Kind, Number, Outcome, Reading, Ready},
};
use crate::theme::Words as _;
use crate::{
    format::bytes,
    i18n::{L, Lf, count, plural},
    theme::{self, Palette},
    views::dialogs::input_frame,
};

/// Why the name of file `at` cannot be, for its own line.
pub(super) fn why(r: &Reading, out: &Outcome, at: usize) -> String {
    let name = out.rows[at].new.as_deref().unwrap_or_default();
    match out.rows[at].why {
        Some(Why::Meets(other)) => {
            let other = r.files[other].name();
            Lf!("“{other}” would have the same name.", "Такое же имя вышло бы у «{other}».")
        }
        Some(Why::TooLong) => {
            let n = chars_n(r.too_long(at, name).max(1));
            Lf!("The name is {n} too long.", "Имя длиннее, чем можно, на {n}.")
        }
        Some(Why::EndingLost) => {
            L("The file would lose its ending.", "Файл остался бы без своего окончания.").to_owned()
        }
        Some(Why::NotAllowed) => {
            let stem = name.strip_suffix(r.files[at].ending()).unwrap_or(name);
            if stem.trim().is_empty() {
                L("The name is empty.", "Имя пустое.").to_owned()
            } else if let Some(sign) = stem.chars().find(|c| r#"<>:"/\|?*"#.contains(*c)) {
                Lf!("“{sign}” is not allowed in the name of a file.", "Знак «{sign}» в\u{a0}именах файлов не разрешён.")
            } else {
                L("A file cannot have this name.", "Так файл называться не может.").to_owned()
            }
        }
        _ => String::new(),
    }
}

impl RenameFilesView {
    pub(super) fn cards(&mut self, r: &Reading, out: &Rc<Outcome>, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let typing = self.typing_in(window, cx);
        let editing = self.job.as_ref().and_then(|j| j.editing.as_ref()).map(|e| e.0);
        let example = self.job.as_ref().and_then(|j| j.want.example.as_ref()).map(|e| e.0);
        // What is wrong with a name is said where it is being typed.
        let elsewhere = |c: &Card| {
            // On the way to 41 it is 4, which another file has.
            let on_the_way = c.kind == Kind::Twice
                && typing.is_some_and(|key| !key.is_of(c) && key.asked().is_some_and(|at| c.files.contains(&at)));
            on_the_way ||
            editing.is_some_and(|at| c.files.contains(&at)) || !matches!(c.kind, Kind::NoNumbers | Kind::NoEpisodes) && c.files.len() == 1 && example == Some(c.files[0])
        };
        let mut before = std::collections::HashMap::new();
        let mut cards = Vec::new();
        let mut open = 0;
        for (card, asks) in out.cards.iter().filter(|(c, _)| !elsewhere(c)) {
            open += usize::from(*asks && card.kind != Kind::NoEpisodes);
            // The question stays while somebody types in it.
            if *asks || typing.is_some_and(|key| key.is_of(card)) {
                let nth = before.entry(plan::season_of(&out.choice, &out.rows[card.files[0]].parts)).or_insert(0);
                cards.push(self.question(card, r, out, *nth, window, p, cx));
                *nth += usize::from(*asks && card.kind == Kind::Number);
            } else {
                cards.push(self.answered(card, r, out, p, cx));
            }
        }
        let head = div().mt(px(18.)).mb(px(8.)).row(8.).text(14., 20.).font_weight(FontWeight::SEMIBOLD);
        let head = if open > 0 {
            head.child(L("Your help is needed", "Нужна ваша помощь"))
                .child(div().font_weight(FontWeight::NORMAL).text_color(p.text_2).child(open.to_string()))
        } else {
            head.child(theme::svg_icon("check", 16., p.text)).child(L("Everything is clear", "Всё разобрано"))
        };
        let more = (out.more > 0).then(|| {
            small(
                count(
                    out.more as u64,
                    [
                        "more file has no number and keeps its name. It is in the list below.",
                        "more files have no number and keep their names. They are in the list below.",
                    ],
                    [
                        "файл без номера останется при своём имени. Он в\u{a0}списке ниже.",
                        "файла без номера останутся при своих именах. Они в\u{a0}списке ниже.",
                        "файлов без номера останутся при своих именах. Они в\u{a0}списке ниже.",
                    ],
                ),
                p,
            )
            .px(px(4.))
        });
        // Of what has no episodes nothing was sorted out.
        let head = (open > 0 || !r.no_episodes).then(|| head.mb_0().debug_selector(|| "rf-questions".into()));
        div()
            .when(head.is_none() && !cards.is_empty(), |d| d.mt(px(12.)))
            .col()
            .gap(px(8.))
            .children(head)
            .children(cards)
            .children(more)
            .into_any_element()
    }

    fn answered(&self, card: &Card, r: &Reading, out: &Outcome, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let first = card.files[0];
        let row = &out.rows[first];
        let words = match (card.kind, card.files.len()) {
            (Kind::Alike | Kind::Twice, _) if self.job.as_ref().is_some_and(|j| j.want.left.contains(&first)) => {
                L("The numbers stay as they are", "Номера остались как есть").to_owned()
            }
            (Kind::Alike, _) => L("The folders are counted one after another", "Папки считаются одна за другой").to_owned(),
            (_, 2..) => L("The names differ now", "Имена теперь разные").to_owned(),
            _ => match &row.new {
                Some(new) => new.clone(),
                None => Lf!("Stays: {name}", "Останется: {name}", name = r.files[first].name()),
            },
        };
        let files = card.files.clone();
        let id = format!("rf-again-{first}");
        plate(p)
            .px(px(14.))
            .py(px(8.))
            .row(10.)
            .text(13., 18.)
            .child(theme::svg_icon("check", 16., p.text))
            .child(div().rest().truncate().text_color(p.text_2).child(words))
            .child(
                quiet(id, "pencil", L("Change", "Изменить"), p)
                    .on_click(cx.listener(move |this, _, _, cx| this.forget(&files, cx))),
            )
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn question(
        &mut self,
        card: &Card,
        r: &Reading,
        out: &Outcome,
        nth: usize,
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let first = card.files[0];
        let head = |icon: &'static str, tone, words: String| {
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .text(13., 18.)
                .font_weight(FontWeight::SEMIBOLD)
                .child(theme::svg_icon(icon, 16., tone).flex_shrink_0().mt(px((theme::fs(18.).as_f32() - 16.) / 2.)))
                .child(div().rest().child(words))
        };
        let body = plate(p).px(px(14.)).py(px(12.)).col().gap(px(8.));
        let buttons = || div().flex().flex_wrap().items_center().gap(px(8.));
        let old = |at: usize| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text(13., 18.)
                .text_color(p.text_2)
                .child(div().min_w_0().truncate().child(r.files[at].name().to_owned()))
                .child(div().flex_shrink_0().text_color(p.text_3).child(bytes(r.files[at].length)))
        };
        let body = match card.kind {
            Kind::NumberLeftOut => body
                .child(head(
                    "triangle-alert",
                    p.red,
                    L("There is no episode number in the names", "В\u{a0}имени нет номера серии").to_owned(),
                ))
                .child(small(
                    L(
                        "Without it many files would get one and the same name.",
                        "Без него у\u{a0}многих файлов вышло бы одно и то же имя.",
                    ),
                    p,
                ))
                .child(buttons().child(
                    act("rf-number-back", L("Put the number back", "Вернуть номер серии"), p)
                        .on_click(cx.listener(|this, _, _, cx| this.suggest(cx))),
                )),
            Kind::NoEpisodes => body
                .child(head("info", p.text_2, L("There are no episodes here", "Серий здесь нет").to_owned()))
                .child(small(
                    L(
                        "So there is nothing to make names from. Correct the name above, or write the rule yourself.",
                        "Поэтому предложить имена не из чего. Поправьте имя выше или напишите правило сами.",
                    ),
                    p,
                ))
                .child(buttons().child(
                    act("rf-own-rule", L("Write the rule", "Написать правило"), p).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(job) = &mut this.job {
                            (job.by_hand, job.sync) = (true, true);
                        }
                        // It opens at the top.
                        this.scroll.set_offset(Default::default());
                        cx.notify();
                    })),
                )),
            Kind::NoNumbers => body
                .child(head(
                    "circle-question-mark",
                    p.amber,
                    L("No numbers of episodes were found", "Номера серий не нашлись").to_owned(),
                ))
                .child(small(
                    L(
                        "Write above what this one file should be called, and the others follow it. Or open the list below and name them one by one.",
                        "Напишите выше, как назвать этот один файл, и остальные назовутся по нему. Или откройте список ниже и\u{a0}назовите файлы по одному.",
                    ),
                    p,
                )),
            Kind::Number => {
                let told = self.job.as_ref().and_then(|j| j.want.numbers.get(&first).copied());
                let ready = self.job.as_ref().and_then(|j| plan::ready(r, &j.want, out, first, nth));
                let number = told.map_or(String::new(), |n| n.first.to_string());
                let field = self.small_box(Key::Number(first), format!("rf-number-{first}"), &number, window, p, cx);
                let mut line = buttons().child(field);
                match (told, ready) {
                    (Some(_), _) => {
                        let new = out.rows[first].new.clone().unwrap_or_default();
                        line = line.child(small(new, p).flex_1().min_w(px(200.)));
                    }
                    (None, ready) => {
                        if let Some(ready) = ready {
                            let n = ready.number();
                            let because = match ready {
                                Ready::InName(_) => L("this number is in the name", "это число есть в\u{a0}имени"),
                                Ready::Missing(_) => L("this number is missing", "этого номера не хватает"),
                                Ready::Next(_) => L("the next after the last", "следующая после последней"),
                            };
                            line = line
                                .child(
                                    act(format!("rf-ready-{first}"), Lf!("Episode {n}", "Серия {n}"), p).on_click(
                                        cx.listener(move |this, _, _, cx| {
                                            this.change(cx, |job, _| {
                                                job.answer(first);
                                                let number = Number { season: None, first: n, last: n };
                                                job.want.numbers.insert(first, number);
                                            })
                                        }),
                                    ),
                                )
                                .child(small(because, p));
                        }
                        line = line
                            .child(div().flex_1())
                            .child(small(L("else the name stays", "иначе имя останется прежним"), p));
                    }
                }
                body.child(head(
                    "circle-question-mark",
                    p.amber,
                    L("Which episode is this?", "Какая это серия?").to_owned(),
                ))
                .child(old(first))
                .child(line)
            }
            Kind::Alike => {
                let mut body = body
                    .child(head(
                        "circle-question-mark",
                        p.amber,
                        L("The same numbers in several folders", "Одни и\u{a0}те же номера в\u{a0}нескольких папках").to_owned(),
                    ))
                    .child(small(
                        L(
                            "A media library would take them for the same episodes. From which number does each folder go on?",
                            "Медиатека примет их за одни и\u{a0}те же серии. С\u{a0}какого номера продолжить каждую папку?",
                        ),
                        p,
                    ));
                for part in card.files.chunk_by(|a, b| r.files[*a].folder() == r.files[*b].folder()).take(8) {
                    let at = part[0];
                    let begins = part
                        .iter()
                        .filter_map(|at| {
                            let told = self.job.as_ref().and_then(|j| j.want.numbers.get(at)).map(|n| n.first);
                            told.or(out.rows[*at].number.map(|n| n.1))
                        })
                        .min()
                        .unwrap_or(1);
                    let field =
                        self.small_box(Key::First(at), format!("rf-first-{at}"), &begins.to_string(), window, p, cx);
                    body = body.child(
                        div()
                            .row(10.)
                            .child(field)
                            .child(theme::svg_icon("folder-open", 16., p.text_3))
                            .child(div().min_w_0().truncate().text(13., 18.).child(r.files[at].folder().join(" / ")))
                            .child(small(files_n(part.len()), p).flex_shrink_0()),
                    );
                }
                let (files, all) = (card.files.clone(), card.clone());
                body.child(
                    buttons()
                        .child(act("rf-count-on", L("Count on", "Продолжить счёт"), p).on_click(cx.listener(
                            move |this, _, _, cx| {
                                this.change(cx, |job, r| {
                                    job.answer(files[0]);
                                    let on = plan::counted_on(r, &job.out.rows, &files);
                                    job.want.numbers.extend(on);
                                })
                            },
                        )))
                        .child(act("rf-alike", L("Leave them so", "Оставить так"), p).on_click(cx.listener(
                            move |this, _, _, cx| {
                                let card = all.clone();
                                this.change(cx, |job, _| job.leave_alike(card))
                            },
                        ))),
                )
            }
            Kind::Twice => {
                let (n, all) = (card.files.len(), card.clone());
                let words = if n == 2 {
                    L("Two files have one number", "У\u{a0}двух файлов один номер").to_owned()
                } else {
                    let ru_files = plural(n as u64, ["", ""], ["файла", "файлов", "файлов"]);
                    Lf!("{files} have one number", "Один номер у\u{a0}{n} {ru_files}", files = files_n(n))
                };
                let mut body = body.child(head("circle-question-mark", p.amber, words)).child(small(
                    L("A media library would show only one of them.", "Медиатека показала бы только один из них."),
                    p,
                ));
                for at in card.files.iter().copied().take(12) {
                    let new = out.rows[at].new.clone().unwrap_or_default();
                    let stem = new.strip_suffix(r.files[at].ending()).unwrap_or(&new).to_owned();
                    let name = self.name_box(at, &stem, false, false, window, p, cx);
                    body = body.child(div().col().gap(px(4.)).child(old(at)).child(div().row(0.).child(name)));
                }
                body.child(buttons().child(
                    act(format!("rf-alike-{first}"), L("Leave them so", "Оставить так"), p).on_click(cx.listener(
                        move |this, _, _, cx| {
                            let card = all.clone();
                            this.change(cx, |job, _| job.leave_alike(card))
                        },
                    )),
                ))
            }
            Kind::Same => {
                let n = card.files.len();
                let words = if n == 2 {
                    L("Two files would get one name", "Два файла получили бы одно имя").to_owned()
                } else {
                    let ru_files = plural(n as u64, ["", ""], ["файла", "файлов", "файлов"]);
                    Lf!("{files} would get one name", "Одно имя вышло бы у\u{a0}{n} {ru_files}", files = files_n(n))
                };
                let mut body = body.child(head("triangle-alert", p.red, words));
                for at in card.files.iter().copied().take(12) {
                    let row = &out.rows[at];
                    let left = row.is_left();
                    let name = match (&row.new, left) {
                        (Some(new), _) => {
                            let ending = r.files[at].ending();
                            let stem = new.strip_suffix(ending).unwrap_or(new).to_owned();
                            self.name_box(at, &stem, false, false, window, p, cx)
                        }
                        (None, _) => div()
                            .rest()
                            .text(13., 18.)
                            .text_color(p.text_3)
                            .child(L("stays as it is", "останется как есть")),
                    };
                    // One that has this name already is not renamed: there is nothing to leave.
                    let turn = (row.new.is_some() || left).then(|| {
                        let label = if left { L("Rename it", "Переименовать") } else { L("Leave it", "Не трогать") };
                        act(format!("rf-leave-{at}"), label, p)
                            .on_click(cx.listener(move |this, _, _, cx| this.tick(at, left, cx)))
                    });
                    body = body
                        .child(div().col().gap(px(4.)).child(old(at)).child(div().row(8.).child(name).children(turn)));
                }
                // The first keeps its name; one that is not renamed has it already.
                let stays = card.files.iter().copied().find(|at| out.rows[*at].new.is_none()).unwrap_or(first);
                let others: Vec<usize> =
                    card.files.iter().copied().filter(|at| *at != stays && out.rows[*at].new.is_some()).collect();
                let label = match others.len() {
                    1 => L("Add (2) to one of them", "Одному добавить (2)"),
                    _ => L("Number them: (2), (3)…", "Добавить номера: (2), (3)…"),
                };
                let label = if n == 2 && others.first() == card.files.get(1) {
                    L("Add (2) to the second", "Второму добавить (2)")
                } else {
                    label
                };
                body.when(!others.is_empty(), |b| {
                    b.child(buttons().child(act(format!("rf-two-{first}"), label, p).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.change(cx, |job, r| {
                                job.answer(others[0]);
                                for (i, at) in others.iter().enumerate() {
                                    let Some(new) = &job.out.rows[*at].new else { continue };
                                    let ending = r.files[*at].ending();
                                    let stem = new.strip_suffix(ending).unwrap_or(new);
                                    let name = format!("{stem} ({}){ending}", i + 2);
                                    job.want.numbers.remove(at);
                                    job.want.choice.typed.insert(r.files[*at].index as usize, name);
                                }
                            })
                        },
                    ))))
                })
            }
            Kind::Long | Kind::NotAllowed => {
                let row = &out.rows[first];
                let new = row.new.clone().unwrap_or_default();
                let ending = r.files[first].ending();
                let stem = new.strip_suffix(ending).unwrap_or(&new).to_owned();
                let words = match why(r, out, first) {
                    // Its subtitles have the longer ending.
                    none if none.is_empty() && card.kind == Kind::Long => {
                        let n = chars_n(r.too_long(first, &new).max(1));
                        Lf!("The name is {n} too long.", "Имя длиннее, чем можно, на {n}.")
                    }
                    none if none.is_empty() => {
                        L("A name was corrected here", "Имя здесь поправлено").to_owned()
                    }
                    why => why,
                };
                let words = words.trim_end_matches(crate::i18n::STOPS).to_owned();
                let field = self.name_box(first, &stem, card.kind == Kind::Long, true, window, p, cx);
                let answer = if card.kind == Kind::Long {
                    act(format!("rf-cut-{first}"), L("Shorten", "Укоротить"), p).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.change(cx, |job, r| {
                                job.answer(first);
                                let Some(new) = &job.out.rows[first].new else { return };
                                let name = format!("{}{}", r.shortened(first, new), r.files[first].ending());
                                job.want.choice.typed.insert(r.files[first].index as usize, name);
                            })
                        },
                    ))
                } else {
                    act(format!("rf-undo-{first}"), L("Put it back", "Вернуть"), p)
                        .on_click(cx.listener(move |this, _, _, cx| this.forget(&[first], cx)))
                };
                let leave = act(format!("rf-leave-{first}"), L("Leave it", "Не трогать"), p)
                    .on_click(cx.listener(move |this, _, _, cx| this.tick(first, false, cx)));
                body.child(head("triangle-alert", p.red, words))
                    .child(old(first))
                    .child(field)
                    .child(buttons().child(answer).child(leave))
            }
        };
        body.debug_selector(move || format!("rf-card-{first}")).into_any_element()
    }

    /// A box for a number.
    fn small_box(&mut self, key: Key, id: String, text: &str, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> Div {
        let TextBox::Line(state) = self.field(key, text, false, window, cx) else { unreachable!("one line") };
        let focused = gpui_kit::Focusable::focus_handle(&state, cx).is_focused(window);
        input_frame(focused, false, p).debug_selector(move || id.clone()).flex_shrink_0().w(px(60.)).child(
            Input::new(&state).appearance(false).bordered(false).h(px(28.)).px(px(8.)).text_size(theme::fs(13.)),
        )
    }

    /// A box for the name of a file, its ending beside it.
    #[allow(clippy::too_many_arguments)]
    fn name_box(&mut self, at: usize, stem: &str, long: bool, bad: bool, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> Div {
        let boxed = self.field(Key::Name(at), stem, long, window, cx);
        let focused = boxed.focused(window, cx);
        let frame = input_frame(focused, bad, p).debug_selector(move || format!("rf-name-{at}"));
        match boxed {
            TextBox::Line(state) => frame.rest().child(
                Input::new(&state).appearance(false).bordered(false).h(px(30.)).px(px(10.)).text_size(theme::fs(13.)),
            ),
            // Tab goes on and Enter is done with it, as in a box of one line.
            TextBox::Area(state) => frame
                .w_full()
                .capture_action(cx.listener(|_, _: &IndentInline, window, cx| {
                    cx.stop_propagation();
                    window.focus_next(cx);
                }))
                .capture_action(cx.listener(|_, _: &OutdentInline, window, cx| {
                    cx.stop_propagation();
                    window.focus_prev(cx);
                }))
                .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                    cx.stop_propagation();
                    this.entered(window, cx);
                }))
                .child(
                Textarea::new(&state)
                    .appearance(false)
                    .bordered(false)
                    .text(13., 19.)
                    .h(px(4. * theme::fs(19.).as_f32() + 16.)),
            ),
        }
    }
}
