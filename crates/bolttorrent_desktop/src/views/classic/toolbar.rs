//! The toolbar (`.t-tool`, 48 px): add, magnet | start, pause, remove | up and down the queue |
//! the filter box (Ctrl+F) | the speed limits | Settings. The buttons that act on torrents wake
//! up with the selection. Below 1100 px the middle buttons keep only their icons.

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, Focusable as _, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{SpeedMode, StateName},
    format::speed,
    i18n::{L, Lang, lang},
    model::{Gate, SettingsSection, UiEvent},
    prefs::Look,
    theme,
    views::list::{SearchEscape, sort::paused_now},
};

use super::{
    ClassicView, Frame, TOOL_H,
    ui::{Btn, kbd, tip, tok, tool_button, vsep},
};

/// Below this window width the toolbar gets compact.
const NARROW: f32 = 1100.;
/// The search box's own key context (Esc empties it), shared with Tablo's.
const SEARCH: &str = "TorrentSearch";

fn placeholder() -> &'static str {
    L("Filter torrents", "Фильтр раздач")
}

impl ClassicView {
    /// The filter box's state and its wiring to `AppModel::search`, made on the first draw.
    fn ensure_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(s) = &self.search {
            return s.clone();
        }
        let initial = self.model.read(cx).search.clone();
        let state = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(placeholder());
            if !initial.is_empty() {
                s.set_value(initial, window, cx);
            }
            s
        });
        self.subs.push(
            cx.subscribe_in(&state, window, |this, state, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    let v = state.read(cx).value().to_string();
                    this.model.update(cx, |m, cx| {
                        if m.search != v {
                            m.set_search(v, cx)
                        }
                    });
                }
            }),
        );
        // Another tab or "Show all" empties it; the placeholder follows the language.
        self.subs.push(
            cx.observe_in(&self.model, window, |this, model, window, cx| {
                let Some(state) = this.search.clone() else {
                    return;
                };
                let want = model.read(cx).search.clone();
                let relabel = this.search_lang != Some(lang());
                this.search_lang = Some(lang());
                state.update(cx, |s, cx| {
                    if s.value().as_ref() != want.as_str() {
                        s.set_value(want, window, cx);
                    }
                    if relabel {
                        s.set_placeholder(placeholder(), window, cx);
                    }
                });
            }),
        );
        // Ctrl+F.
        self.subs.push(cx.subscribe_in(
            &self.model,
            window,
            |this, model, ev: &UiEvent, window, cx| match ev {
                UiEvent::FocusSearch => {
                    if model.read(cx).look() != Look::Classic {
                        return;
                    }
                    if let Some(s) = this.search.clone() {
                        s.update(cx, |s, cx| s.focus(window, cx));
                    }
                }
            },
        ));
        self.search = Some(state.clone());
        self.search_lang = Some(lang());
        state
    }

    pub(super) fn render_toolbar(
        &mut self,
        f: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::colors(cx);
        let tk = tok(&p);
        // The layout may ask for icons only (Settings → «Раскладка»).
        let labels = self.layout(cx).labels;
        let small = window.viewport_size().width.as_f32() < NARROW;
        let narrow = small || !labels;
        let targets = self.targets(cx);
        let can_start = targets.iter().any(paused_now);
        let can_pause = targets
            .iter()
            .any(|t| !paused_now(t) && t.state != StateName::Error);
        let can_remove = !targets.is_empty();
        let queue = self
            .cursor(cx)
            .and_then(|t| t.queue_pos.filter(|_| !t.finished));
        let (can_up, can_down) = (queue.is_some_and(|q| q > 0), queue.is_some());
        let mode = f.mode;
        let m = self.model.read(cx);
        let settings = m.snap.as_deref().map(|s| s.settings.clone());

        let label = |full: &'static str| (!narrow).then_some(full);

        let add = tool_button(
            "cl-add",
            Btn::Primary,
            "plus",
            match (labels, narrow) {
                (false, _) => None,
                (true, true) => Some(L("Add", "Добавить")),
                (true, false) => Some(L("Add torrent", "Добавить торрент")),
            },
            true,
            &p,
        )
        .tooltip(tip(L(
            "Add a .torrent file or a link (Ctrl+O)",
            "Добавить .torrent-файл или ссылку (Ctrl+O)",
        )))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.model.update(cx, |m, cx| {
                m.open_gate(
                    Some(Gate {
                        kind: mode,
                        source: None,
                    }),
                    cx,
                )
            })
        }));
        let magnet = tool_button(
            "cl-magnet",
            Btn::Outline,
            "link",
            labels.then_some(L("Magnet", "Магнет")),
            true,
            &p,
        )
        .tooltip(tip(L(
            "Add the links from the clipboard; several open \"Add links\" (Ctrl+Shift+O)",
            "Добавить ссылки из буфера обмена; несколько — в «Добавить ссылки» (Ctrl+Shift+O)",
        )))
        .on_click(cx.listener(|this, _, _, cx| {
            crate::views::list::actions::add_from_clipboard(&this.model, cx)
        }));

        let act = |id: &'static str,
                   icon: &'static str,
                   full: &'static str,
                   hint: &'static str,
                   on: bool| {
            let kind = if narrow { Btn::Icon } else { Btn::Plain };
            tool_button(id, kind, icon, label(full), on, &p).tooltip(tip(hint))
        };
        let start = act(
            "cl-start",
            "play",
            L("Start", "Старт"),
            L(
                "Resume the selected torrents",
                "Запустить выбранные раздачи",
            ),
            can_start,
        )
        .when(can_start, |b| {
            b.on_click(cx.listener(|this, _, _, cx| this.start_selected(cx)))
        });
        let pause = act(
            "cl-pause",
            "pause",
            L("Pause", "Пауза"),
            L(
                "Pause the selected torrents",
                "Поставить выбранные на паузу",
            ),
            can_pause,
        )
        .when(can_pause, |b| {
            b.on_click(cx.listener(|this, _, _, cx| this.pause_selected(cx)))
        });
        let remove = act(
            "cl-remove",
            "trash",
            L("Remove", "Удалить"),
            L(
                "Remove the selected torrents (Del)",
                "Удалить выбранные раздачи (Del)",
            ),
            can_remove,
        )
        .when(can_remove, |b| {
            b.on_click(cx.listener(|this, _, _, cx| this.remove_selected(cx)))
        });
        let up = tool_button("cl-q-up", Btn::Icon, "arrow-up", None, can_up, &p)
            .tooltip(tip(L("Up in the queue (Alt+↑)", "Выше в очереди (Alt+↑)")))
            .when(can_up, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.queue_selected(true, cx)))
            });
        let down = tool_button("cl-q-down", Btn::Icon, "arrow-down", None, can_down, &p)
            .tooltip(tip(L(
                "Down in the queue (Alt+↓)",
                "Ниже в очереди (Alt+↓)",
            )))
            .when(can_down, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.queue_selected(false, cx)))
            });

        // The filter box.
        let state = self.ensure_search(window, cx);
        let focused = state.focus_handle(cx).is_focused(window);
        let empty = state.read(cx).value().trim().is_empty();
        let find = div()
            .id("cl-find")
            .key_context(SEARCH)
            .on_action(cx.listener(|this, _: &SearchEscape, window, cx| {
                this.model
                    .update(cx, |m, cx| m.set_search(String::new(), cx));
                window.focus(&this.table_focus, cx);
            }))
            .ml_auto()
            .flex_shrink_0()
            .w(px(if small { 180. } else { 250. }))
            .h(px(32.))
            .rounded(theme::r(8.))
            .bg(tk.card)
            .border_1()
            .border_color(if focused { p.k.opacity(0.7) } else { p.line })
            .flex()
            .items_center()
            .gap(px(8.))
            .pl(px(10.))
            .pr(px(8.))
            .text_color(p.text_3)
            .child(theme::svg_icon_inherit("search", 14.))
            .child(
                div().flex_1().min_w_0().text_color(p.text).child(
                    Input::new(&state)
                        .appearance(false)
                        .bordered(false)
                        .h(px(28.))
                        .px_0()
                        .text_size(theme::fs(12.5)),
                ),
            )
            .when(!focused && empty, |d| d.child(kbd("Ctrl F", &p)));

        // The speed limits; a click opens them in Settings.
        let kib = |k: Option<u32>| k.map_or_else(|| "∞".to_owned(), |k| speed(k as u64 * 1024));
        let (down_l, up_l, quiet) = match &settings {
            Some(s) if s.speed_mode == SpeedMode::Quiet => {
                (kib(s.download_limit_kib), speed(s.quiet_upload_bps), true)
            }
            Some(s) => (kib(s.download_limit_kib), kib(s.upload_limit_kib), false),
            None => ("∞".to_owned(), "∞".to_owned(), false),
        };
        let hover_bg = p.raise_2;
        let value = |text: String, c| {
            div()
                .text_color(c)
                .font_weight(FontWeight::MEDIUM)
                .child(text)
        };
        let limits = div()
            .id("cl-limits")
            .flex_shrink_0()
            .h(px(32.))
            .rounded(theme::r(8.))
            .border_1()
            .border_color(if quiet {
                p.amber.opacity(0.45)
            } else {
                p.line_2
            })
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .text_color(p.text_2)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .active(|s| s.opacity(0.85))
            .child(
                div()
                    .flex()
                    .gap(px(4.))
                    .child("↓")
                    .child(value(down_l, p.text)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(4.))
                    .child("↑")
                    .child(value(up_l, if quiet { p.amber } else { p.text })),
            )
            .tooltip(tip(match (quiet, lang()) {
                (true, Lang::En) => "Quiet upload is on. Speed limits are in Settings",
                (true, Lang::Ru) => "Включена тихая отдача. Пределы скорости — в настройках",
                (false, Lang::En) => "Speed limits: click to change them in Settings",
                (false, Lang::Ru) => "Пределы скорости: нажмите, чтобы изменить в настройках",
            }))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |m, cx| {
                    m.open_settings(true, Some(SettingsSection::Speed), cx)
                });
            }));

        let settings_btn = tool_button("cl-settings", Btn::Icon, "settings", None, true, &p)
            .tooltip(tip(L("Settings (Ctrl+,)", "Настройки (Ctrl+,)")))
            .on_click(cx.listener(|this, _, _, cx| {
                this.model
                    .update(cx, |m, cx| m.open_settings(true, None, cx));
            }));

        div()
            .h(px(TOOL_H))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(12.))
            .bg(p.bg_2)
            .border_b_1()
            .border_color(p.line)
            .child(add)
            .child(magnet)
            .child(vsep(&p))
            .child(start)
            .child(pause)
            .child(remove)
            .child(vsep(&p))
            .child(up)
            .child(down)
            .child(find)
            .child(limits)
            .child(settings_btn)
            .into_any_element()
    }
}
