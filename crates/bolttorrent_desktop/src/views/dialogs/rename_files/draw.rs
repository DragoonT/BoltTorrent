//! The window: its head, the example, "Write the rule yourself", its foot.

use std::rc::Rc;

use bolttorrent_services::renaming::{Choice, DEFAULT_PATTERN, How, Parts, PatternFault};
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window, component::input::Input, div,
    prelude::FluentBuilder as _, px,
};

use super::{
    Job, Key, RenameFilesView, SHORT_PATTERN, Said, TextBox, files_n, marks,
    plan::{ByHand, Fault, Kind, Outcome, Reading, pattern_of, shown, words},
    pool, refusal,
};
use crate::theme::{KeyStop as _, Words as _};
use crate::{
    api::ContentHint,
    format::count,
    i18n::{L, Lf},
    motion,
    theme::{self, Palette},
    views::{
        dialogs::{self, At, Btn, Frame, Size, btn, icon_button, input_frame, tip},
        settings::ui::{segment, segmented},
    },
};

const WIDTH: f32 = 860.;
/// It keeps its height whatever is unfolded: nothing under the pointer jumps.
const HEIGHT: f32 = 640.;
/// From the edge of the window to what is in it.
pub(super) const SIDE: f32 = 24.;

/// Small words that can be pressed, with a drawing before them.
pub(super) fn quiet(id: impl Into<SharedString>, icon: &'static str, label: &str, p: &Palette) -> Stateful<Div> {
    let ink = p.text;
    div()
        .named(id)
        .flex_shrink_0()
        .row(6.)
        .rounded(theme::r(4.))
        .cursor_pointer()
        .key_stop()
        .text(13., 18.)
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_2)
        .hover(move |s| s.text_color(ink))
        .child(theme::svg_icon_inherit(icon, 16.))
        .child(label.to_owned())
}

/// A ground a little lighter than the window's.
pub(super) fn plate(p: &Palette) -> Div {
    div().rounded(theme::r(10.)).bg(p.raise).when(!p.dark, |d| d.border_1().border_color(p.line))
}

pub(super) fn small(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text(12., 17.).text_color(p.text_2).child(text.into())
}

impl RenameFilesView {
    pub(super) fn draw(&mut self, at: At, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        // The box of a row that lost the keys is done.
        if let Some((row, _, had)) = self.job.as_ref().and_then(|j| j.editing.clone()) {
            let has = self.fields.get(&Key::Row(row)).is_some_and(|f| f.text.focused(window, cx));
            if had && !has {
                self.stop_editing(false, cx);
            } else if has && let Some(job) = &mut self.job {
                job.editing = job.editing.take().map(|(at, before, _)| (at, before, true));
            }
        }
        let job = self.job.as_ref().expect("drawn while there is one");
        let (name, out) = (job.name.clone(), job.out.clone());
        let reading = job.reading.clone();
        let sub = reading.as_ref().map_or(name.clone(), |r| self.sub(&name, r, cx));
        let body = match &reading {
            Some(r) if !out.rows.is_empty() || out.fault.is_some() => {
                let body = self.body(r, &out, window, p, cx);
                if let Some(job) = &mut self.job {
                    job.sync = false;
                }
                body
            }
            _ => div()
                .px(px(SIDE))
                .child(dialogs::wait("rf-wait", L("Loading the file list…", "Загружаем список файлов…"), p))
                .into_any_element(),
        };
        let footer = self.foot(&out, p, cx);
        dialogs::question(
            Frame {
                id: "rename-files",
                width: WIDTH,
                title: L("Rename files", "Переименовать файлы").into(),
                sub: Some(sub.into()),
                body: div()
                    .relative()
                    .h(px(HEIGHT))
                    .min_h_0()
                    .flex_shrink(1.)
                    .flex()
                    .flex_col()
                    .child(body)
                    .children(dialogs::scroll_thumb(&self.scroll, p.line_2))
                    .into_any_element(),
                footer: Some(footer),
                at,
                body_scrolls: true,
            },
            &self.focus.handle,
            p,
            window,
            cx,
            Rc::new(|this: &mut Self, _, cx| this.leave(cx)),
            Rc::new(|this: &mut Self, _, cx| this.submit(cx)),
        )
    }

    fn sub(&self, name: &str, r: &Reading, cx: &Context<Self>) -> String {
        let hash = &self.job.as_ref().expect("drawn while there is one").ask.hash;
        let video = self.model.read(cx).torrent(hash).is_some_and(|t| t.content == ContentHint::Video);
        let (n, mates) = (r.main.len(), r.files.iter().filter(|f| f.video.is_some()).count());
        match (video, mates) {
            (true, 0) => Lf!("{name} · videos: {n}", "{name} · видео {n}"),
            (true, _) => Lf!(
                "{name} · videos: {n}, subtitles and sound tracks: {mates}",
                "{name} · видео {n}, субтитров и\u{a0}дорожек {mates}",
            ),
            _ => Lf!("{name} · {files}", "{name} · {files}", files = files_n(r.files.len())),
        }
    }

    fn body(&mut self, r: &Reading, out: &Rc<Outcome>, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let top = self.top(out, p, cx);
        let by_hand = self.job.as_ref().is_some_and(|j| j.by_hand).then(|| self.by_hand(r, out, window, p, cx));
        let example = (!r.files.is_empty() && !out.rows.is_empty()).then(|| self.example(r, out, window, p, cx));
        let cards = (!out.rows.is_empty()).then(|| self.cards(r, out, window, p, cx));
        let tables = (!out.rows.is_empty()).then(|| self.tables(r, out, window, p, cx));
        let inner = |el: AnyElement| div().flex_shrink_0().px(px(SIDE)).child(el);
        div()
            .named("rf-scroll")
            .track_scroll(&self.scroll)
            .key_scroll(&self.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pt(px(8.))
            .pb(px(16.))
            .flex()
            .flex_col()
            .child(inner(top))
            .children(by_hand.map(inner))
            .children(example.map(inner))
            .children(cards.map(inner))
            .children(tables)
            .into_any_element()
    }

    /// The kinds of names that are ready, and the way to a rule of one's own.
    fn top(&mut self, out: &Outcome, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let job = self.job.as_ref().expect("drawn while there is one");
        let own = job.want.by_hand.is_some() && !out.learned;
        let now = match &out.choice.how {
            How::Auto { pattern } if !own => pattern.as_str(),
            _ => "",
        };
        let mut kinds = segmented(p);
        for (id, label, pattern) in [
            ("rf-media", L("For a media library", "Для медиатеки"), DEFAULT_PATTERN),
            ("rf-short", L("Short", "Коротко"), SHORT_PATTERN),
        ] {
            kinds = kinds.child(
                segment(id, label, now == pattern, p).on_click(cx.listener(move |this, _, _, cx| this.take_kind(pattern, cx))),
            );
        }
        if ![DEFAULT_PATTERN, SHORT_PATTERN].contains(&now) {
            let label = if own { L("Your own rule", "Своё правило") } else { L("By your example", "По вашему примеру") };
            kinds = kinds.child(segment("rf-own", label, true, p));
        }
        let open = job.by_hand;
        let link = quiet(
            "rf-by-hand",
            if open { "chevron-down" } else { "chevron-right" },
            L("Write the rule yourself", "Написать правило самому"),
            p,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(job) = &mut this.job {
                job.by_hand = !job.by_hand;
                job.sync = true;
                cx.notify();
            }
        }));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .child(kinds)
            .child(link)
            .into_any_element()
    }

    fn example(&mut self, r: &Reading, out: &Outcome, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let job = self.job.as_ref().expect("drawn while there is one");
        let at = job.example;
        let row = &out.rows[at];
        let all = pool(r, &job.want, out);
        let place = all.iter().position(|i| *i == at);
        let stops = row.stops().then(|| super::cards::why(r, out, at));
        let whole = match &job.want.example {
            Some((of, typed)) if *of == at => typed.clone(),
            _ => row.new.clone().unwrap_or_else(|| r.files[at].name().to_owned()),
        };
        let ending = r.files[at].ending().to_owned();
        let stem = whole.strip_suffix(&ending).unwrap_or(&whole).to_owned();
        let show = out.choice.show.clone().unwrap_or_else(|| r.show().to_owned());
        // The parts are those of an episode: a program or a track has none of them.
        let parts = if r.no_episodes { Parts::default() } else { row.parts };
        let marks = if r.no_episodes { Vec::new() } else { marks::of_new(r, at, &parts, &show, &stem) };
        let said = match (&stops, out.alone) {
            (Some(why), _) => small(why.clone(), p).text_color(p.red),
            (None, _) if r.no_episodes && !out.learned && (r.named().len() < 2 || r.main.is_empty() && !out.alone) => {
                small(L("Correct this name.", "Поправьте это имя."), p)
            }
            (None, false) if r.no_episodes && !out.learned && job.want.choice == Choice::default() => small(
                L(
                    "Correct this name. If there is a number in it, the others change the same way.",
                    "Поправьте это имя. Если в\u{a0}нём есть номер, остальные изменятся так же.",
                ),
                p,
            ),
            (None, true) => small(
                L(
                    "One name does not tell how to name the others, so only this file gets it.",
                    "По одному имени не понять, как назвать остальные, поэтому так будет назван только этот файл.",
                ),
                p,
            ),
            (None, false) => small(learned(out), p),
        };
        let TextBox::Line(state) = self.field(Key::Example, &stem, false, window, cx) else {
            unreachable!("the example has one line")
        };
        let focused = gpui_kit::Focusable::focus_handle(&state, cx).is_focused(window);

        let arrow = |id: &'static str, icon: &'static str, words: &'static str, forward: bool, cx: &mut Context<Self>| {
            icon_button(id, theme::svg_icon_inherit(icon, 16.), 24., 28., 6., p.text_2, p.text, p)
                .debug_selector(move || id.into())
                .tooltip(tip(words))
                .on_click(cx.listener(move |this, _, _, cx| this.turn_example(forward, cx)))
        };
        let steps = (all.len() > 1).then(|| {
            let n = all.len();
            let words = match place {
                Some(i) => Lf!("example {i} of {n}", "пример {i} из {n}", i = i + 1),
                None => L("another example", "другой пример").to_owned(),
            };
            div()
                .flex_shrink_0()
                .row(6.)
                .child(arrow("rf-ex-back", "chevron-left", L("The example before", "Предыдущий пример"), false, cx))
                .child(small(words, p).font_features(theme::tnum()))
                .child(arrow("rf-ex-next", "chevron-right", L("Another example", "Другой пример"), true, cx))
        });
        let head = |words: &'static str| small(words, p).font_weight(FontWeight::MEDIUM).flex_1().min_w(px(90.));
        let new = input_frame(focused, stops.is_some(), p)
            .debug_selector(|| "rf-example".into())
            .mx(px(-12.))
            .px(px(11.))
            .pt(px(5.))
            .child(
                div()
                    .relative()
                    .h(px(marks::height() + 5.))
                    .child(
                        Input::new(&state)
                            .appearance(false)
                            .bordered(false)
                            .h(marks::line())
                            .px_0()
                            .py_0()
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(theme::fs(marks::LETTERS)),
                    )
                    .child(marks::over_box(&state, marks, ending, p)),
            );
        plate(p)
            .mt(px(12.))
            .px(px(20.))
            .pt(px(10.))
            .pb(px(10.))
            .col()
            .child(
                div()
                    .row(8.)
                    .min_h(px(24.))
                    .child(head(L("As it is now", "Как сейчас")))
                    .children(steps),
            )
            .child(div().mt(px(4.)).child(marks::old_line(r, at, &parts, p)))
            .child(
                div()
                    .mt(px(6.))
                    .mb(px(6.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(16.))
                    .gap_y(px(2.))
                    .child(head(L("As it should be", "Как должно быть")))
                    .child(
                        quiet("rf-suggest", "sparkles", L("Suggest", "Подсказать"), p)
                            .tooltip(tip(L(
                                "The names as the program would make them",
                                "Имена, какими их сделала бы программа",
                            )))
                            .on_click(cx.listener(|this, _, _, cx| this.suggest(cx))),
                    )
                    .child(
                        quiet("rf-former", "undo-2", L("Former name", "Прежнее имя"), p)
                            .tooltip(tip(L(
                                "Put the name of today into the box, to correct it by hand",
                                "Поставить в поле нынешнее имя, чтобы поправить его самому",
                            )))
                            .on_click(cx.listener(|this, _, window, cx| this.former(window, cx))),
                    ),
            )
            .child(new)
            .child(said.mt(px(8.)).debug_selector(|| "rf-said".into()))
            .into_any_element()
    }

    // ---- the rule by hand --------------------------------------------------------------------

    fn by_hand(&mut self, r: &Reading, out: &Outcome, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let job = self.job.as_ref().expect("drawn while there is one");
        let own = job.want.by_hand.clone().filter(|_| !out.learned);
        let expression = own.as_ref().is_some_and(|b| b.expression);
        let becomes = own.as_ref().map_or_else(|| shown(pattern_of(&out.choice.how)), |b| b.becomes.clone());
        let now = own.as_ref().and_then(|b| b.now.clone());
        let written = now.is_some();
        let now = now.unwrap_or_else(|| match (&out.choice.how, out.rows.get(job.example)) {
            (How::Mask { now, .. }, _) => shown(now),
            (_, Some(row)) => ByHand::now_of(r, job.example, &row.parts),
            _ => String::new(),
        });
        let last = job.last_box;
        let fault = out.fault.clone();
        let bad = |now: bool| fault.as_ref().filter(|f| f.in_now == now);
        let how = match (written, out.fits) {
            (true, Some(n)) => {
                Lf!("fits {n} of {all}", "подошло {n} из {all}", all = r.named().len())
            }
            (true, None) => String::new(),
            _ => L("the program reads the names itself", "программа разбирает сама").to_owned(),
        };
        let mut boxed = |this: &mut Self, key: Key, id: &'static str, text: &str, fault: Option<&Fault>| {
            let TextBox::Line(state) = this.field(key, text, false, window, cx) else { unreachable!("one line") };
            let focused = gpui_kit::Focusable::focus_handle(&state, cx).is_focused(window);
            div()
                .rest()
                .col()
                .child(
                    input_frame(focused, fault.is_some(), p).debug_selector(move || id.into()).child(
                        Input::new(&state)
                            .appearance(false)
                            .bordered(false)
                            .h(px(30.))
                            .px(px(10.))
                            .text_size(theme::fs(13.)),
                    ),
                )
                .children(fault.map(|f| dialogs::field_err(fault_words(&f.what), p).mt(px(3.))))
        };
        let now_box = boxed(self, Key::Now, "rf-now", &now, bad(true));
        let becomes_box = boxed(self, Key::Becomes, "rf-becomes", &becomes, bad(false));
        let word_w = px(64. * theme::fs(13.).as_f32() / 13.);
        let line = |words: &'static str, boxed: Div| {
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(small(words, p).font_weight(FontWeight::MEDIUM).flex_shrink_0().min_w(word_w).pt(px(7.)))
                .child(boxed)
        };
        let all = words();
        let mut parts = div().flex().flex_wrap().items_center().gap(px(4.));
        // What "becomes" is made of has no "any".
        let some = if last == Key::Now { &all[..] } else { &all[..all.len() - 1] };
        if !(expression && last == Key::Now) {
            for (own, word) in some.iter().copied() {
                parts = parts.child(
                    btn(format!("rf-part-{own}"), Btn::Ghost, Size::Sm, None, word, false, p)
                        .font_weight(FontWeight::MEDIUM)
                        .on_click(cx.listener(move |this, _, window, cx| this.put_part(word, window, cx))),
                );
            }
        }
        let episode = all[2].1;
        let help = if expression {
            Lf!(
                "The expression has to fit the whole name with its ending. What it finds in round brackets is {one}, {two} below.",
                "Выражение должно подходить ко всему имени вместе с\u{a0}окончанием. То, что оно нашло в\u{a0}круглых скобках, ниже пишется как {one}, {two}.",
                one = "{1}",
                two = "{2}",
            )
        } else {
            Lf!(
                "A word in braces stands for what is in the name of each file. {two} writes 01 instead of 1. Names that are not like “Now” are read by the program itself.",
                "Вместо слова в\u{a0}скобках встанет то, что в\u{a0}имени каждого файла. {two} пишет 01 вместо 1. Имена, которые не похожи на «Сейчас», программа разберёт сама.",
                two = format!("{{{episode}:2}}"),
            )
        };
        let tick = dialogs::check(
            "rf-expression",
            expression,
            false,
            div().text(12., 17.).child(L("Regular expression", "Регулярное выражение")),
            p,
        )
        .debug_selector(|| "rf-expression".into())
        .on_click(cx.listener(|this, _, _, cx| this.turn_expression(cx)));
        let back = own.is_some().then(|| {
            quiet("rf-back", "undo-2", L("As it was", "Вернуть как было"), p)
                .on_click(cx.listener(|this, _, _, cx| this.take_kind(DEFAULT_PATTERN, cx)))
        });
        let panel = plate(p)
            .mt(px(10.))
            .px(px(14.))
            .py(px(12.))
            .col()
            .gap(px(8.))
            .child(line(L("Now", "Сейчас"), now_box))
            .child(line(L("Becomes", "Станет"), becomes_box))
            .child(
                div().pl(word_w + px(10.)).col().gap(px(8.)).child(parts).child(small(help, p)).child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(20.))
                        .gap_y(px(6.))
                        .child(tick)
                        .child(small(how, p).font_features(theme::tnum()).flex_1().min_w(px(120.)))
                        .children(back),
                ),
            );
        motion::enter_fade(panel, "rf-by-hand-in", motion::PAGE).into_any_element()
    }

    fn turn_expression(&mut self, cx: &mut Context<Self>) {
        self.change(cx, |job, _| {
            let becomes = shown(pattern_of(&job.want.choice.how));
            let by_hand = job.want.by_hand.get_or_insert(ByHand { becomes, ..ByHand::default() });
            by_hand.expression = !by_hand.expression;
            // The words of one mean nothing in the other: a rule that leaves every name as it is stands there to begin
            // with. The ending is put behind it.
            if by_hand.expression {
                by_hand.now = Some(r"(.+)\.\w+".to_owned());
                by_hand.becomes = "{1}".to_owned();
            } else {
                by_hand.now = None;
                by_hand.becomes = shown(DEFAULT_PATTERN);
            }
        });
    }

    // ---- the foot ----------------------------------------------------------------------------

    fn foot(&mut self, out: &Outcome, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let waits = self.waits();
        let job = self.job.as_ref().expect("drawn while there is one");
        let words = |text: String| div().id("rf-words").rest().line_clamp(3).text_ellipsis().text(13., 18.).text_color(p.text_2).child(text);
        let bad = |text: String| {
            div()
                .id("rf-why")
                .rest()
                .row(8.)
                .child(theme::svg_icon("triangle-alert", 16., p.red).flex_shrink_0())
                .child(words(text).text_color(p.text))
        };
        let state = if job.busy {
            div()
                .id("rf-why")
                .rest()
                .row(8.)
                .child(dialogs::spinner("rf-busy", 16., p))
                .child(words(L("Renaming…", "Переименовываем…").to_owned()))
        } else {
            match &job.said {
                // The file and the reason in the foot, the whole of it with its folders in the tooltip.
                Some(Said::Failed(raw)) => bad(refusal::short(raw))
                    .tooltip(tip(crate::present::engine_text(raw)))
                    .child(div().size_0().debug_selector(|| "rf-refused".into())),
                Some(Said::Changed) => bad(
                    L(
                        "The files have changed meanwhile. Look at the new names once more.",
                        "Файлы за это время изменились. Посмотрите на новые имена ещё раз.",
                    )
                    .to_owned(),
                ),
                None => match how_it_stands(job, out) {
                    (true, text) => bad(text),
                    (false, text) => words(text),
                },
            }
        };
        let go = if waits || out.goes == 0 {
            L("Rename", "Переименовать").to_owned()
        } else {
            Lf!("Rename {files}", "Переименовать {files}", files = files_n(out.goes))
        };
        // While thousands are planned anew the words stay: the button only waits.
        let planning = job.done < job.turn && out.goes > 0 && !out.stopped();
        let go = if planning { Lf!("Rename {files}", "Переименовать {files}", files = files_n(out.goes)) } else { go };
        vec![
            state.debug_selector(|| "rf-state".into()).into_any_element(),
            btn("rf-cancel", Btn::Ghost, Size::Md, None, L("Cancel", "Отмена"), false, p)
                .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
                .into_any_element(),
            btn("rf-go", Btn::Primary, Size::Md, None, go, waits, p)
                .when(!waits, |b| b.on_click(cx.listener(|this, _, _, cx| this.submit(cx))))
                .into_any_element(),
        ]
    }
}

/// The line of the foot, and whether it says why "Rename" waits.
fn how_it_stands(job: &Job, out: &Outcome) -> (bool, String) {
    if job.reading.is_none() || out.rows.is_empty() && out.fault.is_none() {
        return (false, String::new());
    }
    if out.fault.is_some() {
        return (true, L("There is a mistake in the rule", "В\u{a0}правиле ошибка").to_owned());
    }
    if out.stopped() {
        let mut all = Vec::new();
        let same = out.count(Kind::Same) + out.count(Kind::NumberLeftOut);
        if same > 0 {
            all.push(Lf!("Same names: {same}", "Одинаковые имена: {same}"));
        }
        let long = out.count(Kind::Long);
        if long > 0 {
            all.push(Lf!("Too long: {long}", "Слишком длинные: {long}"));
        }
        let not = out.count(Kind::NotAllowed);
        if not > 0 {
            all.push(Lf!("Not allowed: {not}", "Недопустимые: {not}"));
        }
        return (true, all.join(" · "));
    }
    if job.reading.as_ref().is_some_and(|r| r.no_episodes) {
        let all = out.rows.iter().all(|r| r.goes() || r.is_left());
        let text = match out.goes {
            0 => L("Nothing to rename yet", "Переименовывать пока нечего"),
            _ if all => L("The files stay in their folders", "Файлы останутся в\u{a0}своих папках"),
            _ => L("The other files keep their names", "Остальные файлы останутся с\u{a0}прежними именами"),
        };
        return (false, text.to_owned());
    }
    let left = out.count(Kind::Number) + out.count(Kind::NoNumbers) + out.more;
    let text = match (out.goes, left) {
        (0, 0) => L("Nothing to change: the names are like this already", "Менять нечего: имена уже такие"),
        (0, _) => L("Nothing to rename yet", "Переименовывать пока нечего"),
        (_, 1) => L("The file without a number keeps its name", "Файл без номера останется с\u{a0}прежним именем"),
        (_, 2..) => L("The files without a number keep their names", "Файлы без номера останутся с\u{a0}прежними именами"),
        _ => L("The files stay in their folders", "Файлы останутся в\u{a0}своих папках"),
    };
    (false, text.to_owned())
}

/// What the corrected name has taught, where it is not to be seen in the name itself.
fn learned(out: &Outcome) -> String {
    let mut all = Vec::new();
    let c = &out.choice;
    if c.season != 1 {
        all.push(Lf!("Files that name no season get season {n}.", "Файлы без номера сезона получат сезон {n}.", n = c.season));
    }
    for (found, shift) in &c.seasons {
        let from = found.unwrap_or(c.season);
        if let Some(to) = shift.season {
            all.push(Lf!("Season {from} becomes season {to}.", "Сезон {from} станет сезоном {to}."));
        }
        let n = shift.by.unsigned_abs();
        if shift.by < 0 {
            all.push(Lf!("{n} is taken off each number of season {from}.", "Из каждого номера сезона {from} вычитается {n}."));
        } else if shift.by > 0 {
            all.push(Lf!("{n} is added to each number of season {from}.", "К\u{a0}каждому номеру сезона {from} прибавляется {n}."));
        }
    }
    if c.subtract > 0 {
        all.push(Lf!("{n} is taken off each number.", "Из каждого номера вычитается {n}.", n = c.subtract));
    }
    // The words between the parts stand in every name.
    let mut left = pattern_of(&c.how).strip_suffix(".{ext}").unwrap_or(pattern_of(&c.how));
    let mut own = Vec::new();
    while !left.is_empty() {
        let end = left.find('{').unwrap_or(left.len());
        let word = left[..end].trim_matches(|c: char| !c.is_alphanumeric());
        if word.chars().filter(|c| c.is_alphabetic()).count() > 1 || word.contains(|c: char| c.is_ascii_digit()) {
            own.push(word.to_owned());
        }
        left = left[end..].find('}').map_or("", |i| &left[end + i + 1..]);
    }
    for word in own {
        all.push(Lf!("“{word}” will be in every name.", "«{word}» будет во всех именах."));
    }
    if all.is_empty() {
        return L("Correct this name, and the others change the same way.", "Поправьте это имя, остальные изменятся так же.")
            .to_owned();
    }
    all.join(" ")
}

/// A mistake in the rule in plain words.
fn fault_words(what: &PatternFault) -> String {
    let own = |name: &str| words().iter().find(|w| w.0 == name).map_or(name.to_owned(), |w| w.1.to_owned());
    match what {
        PatternFault::Empty => L("Write something here.", "Напишите здесь что-нибудь.").to_owned(),
        PatternFault::Open => Lf!("There is a {brace} that is not closed.", "Скобка {brace} не закрыта.", brace = "{"),
        PatternFault::Unknown(name) => {
            Lf!("There is no part “{name}”.", "Части «{name}» нет.", name = own(name))
        }
        PatternFault::Twice(name) => {
            Lf!("The part “{name}” is there twice.", "Часть «{name}» стоит здесь дважды.", name = own(name))
        }
        PatternFault::Folder => L(
            "Files stay in their folders, so a name has no / and no \\ in it.",
            "Файлы остаются в\u{a0}своих папках, поэтому в\u{a0}имени не бывает / и\u{a0}\\.",
        )
        .to_owned(),
        PatternFault::Expression(e) => expression_words(e),
    }
}

fn expression_words(e: &str) -> String {
    let has = |what: &str| e.contains(what);
    if has("unclosed group") {
        L("A round bracket is not closed.", "Круглая скобка не закрыта.")
    } else if has("unopened group") {
        L("There is a closing round bracket too many.", "Лишняя закрывающая круглая скобка.")
    } else if has("unclosed character class") {
        L("A square bracket is not closed.", "Квадратная скобка не закрыта.")
    } else if has("repetition operator missing expression") || has("repetition quantifier expects") {
        L("There is nothing before *, + or ? that could be repeated.", "Перед *, + или ? нечего повторять.")
    } else if has("size limit") || has("exceeds") {
        L("This expression is too large.", "Это выражение слишком большое.")
    } else if has("look-around") || has("backreferences") {
        L(
            "Looking ahead or back and repeating a group by its number do not work here.",
            "Просмотр вперёд и\u{a0}назад и\u{a0}ссылки на группы здесь не работают.",
        )
    } else if has("incomplete escape") || has("unrecognized escape") {
        L("After \\ stands something that means nothing.", "После \\ стоит то, что ничего не значит.")
    } else {
        L("This expression cannot be read.", "Это выражение не разобрать.")
    }
    .to_owned()
}

pub(super) fn chars_n(n: usize) -> String {
    count(n as u64, ["character", "characters"], ["знак", "знака", "знаков"])
}

/// The small buttons in a question.
pub(super) fn act(id: impl Into<SharedString>, label: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    btn(id, Btn::Ghost, Size::Sm, None, label, false, p)
}
