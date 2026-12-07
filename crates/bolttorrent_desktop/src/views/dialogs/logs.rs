//! The app log (components/Logs.tsx): the engine's log lines as they come, with a level filter,
//! a search, a pause of the stream and a copy of what is shown. The lines are in
//! `AppModel::log_lines`; the list sticks to the bottom unless the reader scrolled up.

use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AppContext as _, ClipboardItem, Context, Entity, Focusable as _, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{LogLevel, LogLine},
    format::clock,
    i18n::{L, Lang, lang},
    model::{AppModel, ToastTone},
    theme::{self, Palette, glyph},
    views::dialogs::{Btn, DialogFocus, Frame, Size, btn, dialog, glyph_el},
};

const LEVELS: [LogLevel; 5] = [
    LogLevel::Error,
    LogLevel::Warn,
    LogLevel::Info,
    LogLevel::Debug,
    LogLevel::Trace,
];

fn rank(l: LogLevel) -> usize {
    LEVELS.iter().position(|x| *x == l).unwrap_or(0)
}

fn level_name(l: LogLevel) -> &'static str {
    match l {
        LogLevel::Error => L("error", "ошибка"),
        LogLevel::Warn => L("warning", "внимание"),
        LogLevel::Info => L("info", "инфо"),
        LogLevel::Debug => L("debug", "отладка"),
        LogLevel::Trace => L("trace", "трасса"),
    }
}

/// "15:49:12": the local time of a line.
fn time(ms: u64) -> String {
    clock(ms / 1000, true)
}

/// The lines that pass the level (`min`: index in `LEVELS`) and the search.
pub fn filter<'a>(lines: &'a [LogLine], min: usize, q: &str) -> Vec<&'a LogLine> {
    let needle = q.trim().to_lowercase();
    lines
        .iter()
        .filter(|l| {
            rank(l.level) <= min
                && (needle.is_empty()
                    || l.text.to_lowercase().contains(&needle)
                    || l.target.contains(&needle))
        })
        .collect()
}

pub struct LogsView {
    model: Entity<AppModel>,
    focus: DialogFocus,
    /// Index in `LEVELS` of the least important level shown: ERROR, WARN, INFO or DEBUG (all).
    min: usize,
    query: Option<Entity<InputState>>,
    q: String,
    _sub: Option<Subscription>,
    /// The lines when the stream was paused; None while it runs.
    frozen: Option<Vec<LogLine>>,
    scroll: ScrollHandle,
    /// How many lines the last frame showed, and whether it sat at the bottom.
    shown: usize,
    at_bottom: bool,
}

impl LogsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            focus: DialogFocus::new(cx),
            min: 2,
            query: None,
            q: String::new(),
            _sub: None,
            frozen: None,
            scroll: ScrollHandle::new(),
            shown: 0,
            at_bottom: true,
        }
    }

    fn ensure_query(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(q) = &self.query {
            return q.clone();
        }
        let q = cx.new(|cx| InputState::new(window, cx).placeholder(L("Search", "Найти")));
        self._sub = Some(cx.subscribe(&q, |this, q, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                this.q = q.read(cx).value().to_string();
                cx.notify();
            }
        }));
        self.query = Some(q.clone());
        q
    }

    fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.open_logs(false, cx));
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let text = {
            let m = self.model.read(cx);
            let lines = self.frozen.as_deref().unwrap_or(&m.log_lines);
            filter(lines, self.min, &self.q)
                .iter()
                .map(|l| {
                    format!(
                        "{} {} {}: {}",
                        time(l.at_ms),
                        l.level.as_str(),
                        l.target,
                        l.text
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.model.update(cx, |m, cx| {
            m.toast(
                L("Log copied", "Журнал скопирован"),
                ToastTone::Ok,
                None,
                None,
                cx,
            );
        });
    }
}

/// One button of `.seg.seg-sm`.
fn seg(
    id: &'static str,
    label: &'static str,
    on: bool,
    p: &Palette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let hover = p.text;
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px(px(10.))
        .py(px(3.))
        .rounded(px(6.))
        .text_size(px(12.))
        .line_height(px(18.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .cursor_pointer()
        .map(|this| {
            if on {
                let this = this.text_color(p.text);
                if p.dark {
                    this.bg(p.raise_3)
                } else {
                    this.bg(gpui_kit::white())
                }
            } else {
                this.text_color(p.text_2)
                    .hover(move |s| s.text_color(hover))
            }
        })
        .child(label)
}

fn level_color(l: LogLevel, p: &Palette) -> Hsla {
    match l {
        LogLevel::Error => p.red,
        LogLevel::Warn => p.amber,
        LogLevel::Info => p.blue,
        LogLevel::Debug | LogLevel::Trace => p.text_3,
    }
}

impl Render for LogsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let open = self.model.read(cx).logs_open;
        let opened = self.focus.sync(open, window, cx);
        let query = self.ensure_query(window, cx);
        if !open {
            self.frozen = None;
            return div().into_any_element();
        }
        if opened {
            self.at_bottom = true;
            self.shown = 0;
        }
        let m = self.model.read(cx);
        let lines = self.frozen.as_deref().unwrap_or(&m.log_lines);
        let total = lines.len();
        let shown = filter(lines, self.min, &self.q);
        let n = shown.len();

        // Stick to the bottom unless the reader scrolled up (more than 80 px from the end).
        let off = self.scroll.offset().y.as_f32();
        let max = self.scroll.max_offset().y.as_f32();
        if n != self.shown {
            if self.at_bottom || opened {
                self.scroll.scroll_to_bottom();
            }
            self.shown = n;
        } else {
            self.at_bottom = max + off < 80.;
        }

        let mut rows = div()
            .id("logs-box")
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .h(window.viewport_size().height * 0.52)
            .py(px(6.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.line)
            .bg(p.bg)
            .font_family(theme::font_mono())
            .text_size(px(12.))
            .line_height(px(18.));
        if shown.is_empty() {
            rows = rows.child(
                div()
                    .px(px(12.))
                    .pt(px(8.))
                    .font_family(theme::font_text())
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(p.text_3)
                    .child(L(
                        "No messages match this filter.",
                        "Сообщений с таким фильтром нет.",
                    )),
            );
        }
        let hover = p.raise;
        for (i, l) in shown.iter().enumerate() {
            let lc = level_color(l.level, &p);
            let xc = if l.level == LogLevel::Error {
                p.red
            } else {
                p.text
            };
            rows = rows.child(
                div()
                    .id(("lg", i))
                    .flex()
                    .gap(px(10.))
                    .px(px(12.))
                    .py(px(1.))
                    .hover(move |s| s.bg(hover))
                    .child(
                        div()
                            .w(px(64.))
                            .flex_shrink_0()
                            .text_color(p.text_3)
                            .child(time(l.at_ms)),
                    )
                    .child(
                        div()
                            .w(px(72.))
                            .flex_shrink_0()
                            .text_color(lc)
                            .child(level_name(l.level)),
                    )
                    .child(
                        div()
                            .w(px(210.))
                            .flex_shrink_0()
                            .truncate()
                            .text_color(p.text_3)
                            .child(l.target.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(xc)
                            .child(l.text.clone()),
                    ),
            );
        }

        let focused = query.focus_handle(cx).contains_focused(window, cx);
        let paused = self.frozen.is_some();
        let segs: [(&'static str, &'static str); 4] = [
            ("lv-0", L("Errors", "Ошибки")),
            ("lv-1", L("+ warnings", "+ внимание")),
            ("lv-2", L("+ info", "+ инфо")),
            ("lv-3", L("All", "Всё")),
        ];
        let mut seg_box = div()
            .flex()
            .flex_shrink_0()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(8.))
            .bg(p.raise_2);
        for (i, (id, label)) in segs.into_iter().enumerate() {
            seg_box = seg_box.child(seg(id, label, self.min == i, &p).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.min = i;
                    cx.notify();
                },
            )));
        }
        let bar = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .mb(px(10.))
            .child(seg_box)
            .child(
                // `.search`
                div()
                    .id("logs-search")
                    .flex_shrink_0()
                    .w(px(170.))
                    .h(px(30.))
                    .rounded(px(6.))
                    .bg(p.raise_2)
                    .border_1()
                    .border_color(if focused {
                        p.k
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .pl(px(10.))
                    .pr(px(4.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(p.text_3)
                    .child(glyph_el(glyph::SEARCH, 12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .text_color(p.text)
                            .child(
                                Input::new(&query)
                                    .appearance(false)
                                    .bordered(false)
                                    .h(px(26.))
                                    .px_0()
                                    .text_size(px(13.)),
                            ),
                    ),
            )
            .child(div().flex_1())
            .child(
                btn(
                    "logs-pause",
                    Btn::Ghost,
                    Size::Sm,
                    Some(if paused { glyph::PLAY } else { glyph::PAUSE }),
                    if paused {
                        L("Resume", "Продолжить")
                    } else {
                        L("Pause stream", "Остановить поток")
                    },
                    false,
                    &p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.frozen = match this.frozen.take() {
                        Some(_) => None,
                        None => Some(this.model.read(cx).log_lines.clone()),
                    };
                    cx.notify();
                })),
            );

        let sum: SharedString = match lang() {
            Lang::En => format!("{n} of {total}"),
            Lang::Ru => format!("{n} из {total}"),
        }
        .into();
        let footer = vec![
            div()
                .flex_1()
                .text_size(px(13.))
                .text_color(p.text_2)
                .child(sum)
                .into_any_element(),
            btn(
                "logs-copy",
                Btn::Ghost,
                Size::Md,
                Some(glyph::COPY),
                L("Copy", "Скопировать"),
                false,
                &p,
            )
            .on_click(cx.listener(|this, _, _, cx| this.copy(cx)))
            .into_any_element(),
            btn(
                "logs-close",
                Btn::Ghost,
                Size::Md,
                None,
                L("Close", "Закрыть"),
                false,
                &p,
            )
            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .into_any_element(),
        ];

        let body = div().flex().flex_col().child(bar).child(rows);
        dialog(
            Frame {
                id: "logs",
                width: 980.,
                title: L("App log", "Журнал программы").into(),
                sub: Some(
                    L(
                        "Engine messages, live. Set the detail level in Settings → Log.",
                        "Сообщения движка вживую. Подробность меняется в настройках, раздел «Журнал».",
                    )
                    .into(),
                ),
                body: body.into_any_element(),
                footer: Some(footer),
            },
            &self.focus.handle,
            &p,
            window,
            cx,
            Rc::new(|this: &mut Self, window, cx| this.close(window, cx)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(level: LogLevel, target: &str, text: &str) -> LogLine {
        LogLine {
            at_ms: 0,
            level,
            target: target.into(),
            text: text.into(),
        }
    }

    #[test]
    fn level_and_search_filter() {
        let lines = vec![
            line(LogLevel::Error, "core", "Disk full"),
            line(LogLevel::Warn, "tracker_comms", "timed out"),
            line(LogLevel::Info, "core", "started"),
            line(LogLevel::Debug, "core", "tick"),
        ];
        assert_eq!(filter(&lines, 0, "").len(), 1);
        assert_eq!(filter(&lines, 2, "").len(), 3);
        assert_eq!(filter(&lines, 3, "").len(), 4);
        assert_eq!(filter(&lines, 3, "DISK").len(), 1);
        assert_eq!(filter(&lines, 3, "tracker").len(), 1);
    }
}
