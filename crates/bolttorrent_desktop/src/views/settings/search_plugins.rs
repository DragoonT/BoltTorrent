//! Settings → Search, before the Torznab indexers: the search plugins (their dialog), the
//! Python that runs them, the query history's length and what the search tabs keep between
//! restarts. The values come from `Backend::search_plugins` when the section opens and go back
//! with `set_plugin_settings`.

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, Hsla, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div, px,
};

use super::{SettingsView, tr, ui};
use crate::{
    api::{PluginSettings, PluginsView},
    i18n::L,
    model::SettingsSection,
    theme::{Palette, glyph},
    views::{
        dialogs::{Btn, Size, btn},
        search::PYTHON_DOWNLOAD,
        search_plugins::python_line,
    },
};

#[derive(Default)]
pub(super) struct Page {
    view: Option<PluginsView>,
    gen_: u64,
    python: Option<Entity<InputState>>,
    history: Option<Entity<InputState>>,
    /// The saved values the boxes showed last.
    synced: (Option<String>, Option<String>),
    history_err: Option<String>,
    subs: Vec<Subscription>,
    /// The Python box's placeholder, in its language.
    py_placeholder: Option<(crate::i18n::Lang, String)>,
}

impl Page {
    /// The section opens again: the boxes show the saved values again, without errors.
    pub(super) fn forget(&mut self) {
        self.synced = (None, None);
        self.history_err = None;
    }
}

/// The history box's text as a length: 0 to 500.
fn history_len(t: &str) -> Result<u32, String> {
    match t.trim().parse::<u32>() {
        Ok(n) if n <= 500 => Ok(n),
        _ => Err(tr(
            "A whole number from 0 to 500".into(),
            "Нужно целое число от 0 до 500".into(),
        )),
    }
}

impl SettingsView {
    pub(super) fn load_plugin_settings(&mut self, cx: &mut Context<Self>) {
        self.read_plugins(false, cx);
    }

    /// Reads the plugins and Python's state; `again`: looks for Python anew (a path was set,
    /// or Python was installed meanwhile), not the answer kept from the last time.
    fn read_plugins(&mut self, again: bool, cx: &mut Context<Self>) {
        self.plug.gen_ += 1;
        let gen_ = self.plug.gen_;
        let call = self.model.read(cx).backend().search_plugins(again);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let Ok(v) = call.await else { return };
            let _ = this.update(cx, |this, cx| {
                if this.plug.gen_ == gen_ {
                    this.plug.view = Some(v);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn save_plugin_settings(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut PluginSettings),
    ) {
        let Some(v) = &self.plug.view else { return };
        let mut next = v.settings.clone();
        edit(&mut next);
        if next == v.settings {
            return;
        }
        let python_changed = next.python_path != v.settings.python_path;
        if let Some(v) = self.plug.view.as_mut() {
            v.settings = next.clone();
        }
        let b = self.model.read(cx).backend();
        let task = self.model.update(cx, |m, cx| {
            m.act(
                L(
                    "Couldn't save the search settings",
                    "Не удалось сохранить настройки поиска",
                ),
                b.set_plugin_settings(next),
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            task.await;
            // The new path is tried at once.
            let _ = this.update(cx, |this, cx| this.read_plugins(python_changed, cx));
        })
        .detach();
        cx.notify();
    }

    fn plug_box(
        &mut self,
        history: bool,
        value: String,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let slot = if history {
            &self.plug.history
        } else {
            &self.plug.python
        };
        let state = match slot {
            Some(s) => s.clone(),
            None => {
                let ph = placeholder.to_owned();
                if !history {
                    self.plug.py_placeholder = Some((crate::i18n::lang(), ph.clone()));
                }
                let s = cx.new(|cx| InputState::new(window, cx).placeholder(ph));
                self.plug.subs.push(cx.subscribe_in(
                    &s,
                    window,
                    move |this, st: &Entity<InputState>, ev: &InputEvent, _, cx| match ev {
                        InputEvent::Blur | InputEvent::PressEnter { .. } => {
                            let t = st.read(cx).value().to_string();
                            if history {
                                match history_len(&t) {
                                    Ok(n) => {
                                        this.plug.history_err = None;
                                        this.save_plugin_settings(cx, |s| s.history_len = n);
                                    }
                                    Err(e) => {
                                        this.plug.history_err = Some(e);
                                        cx.notify();
                                    }
                                }
                            } else {
                                this.save_plugin_settings(cx, |s| {
                                    s.python_path = t.trim().to_owned()
                                });
                            }
                        }
                        InputEvent::Change => {
                            if history && this.plug.history_err.is_some() {
                                let t = st.read(cx).value().to_string();
                                if history_len(&t).is_ok() {
                                    this.plug.history_err = None;
                                }
                            }
                            cx.notify();
                        }
                        _ => {}
                    },
                ));
                if history {
                    self.plug.history = Some(s.clone());
                } else {
                    self.plug.python = Some(s.clone());
                }
                s
            }
        };
        // «Находится сам» follows the language.
        let want = (crate::i18n::lang(), placeholder.to_owned());
        if !history && self.plug.py_placeholder.as_ref() != Some(&want) {
            state.update(cx, |s, cx| s.set_placeholder(want.1.clone(), window, cx));
            self.plug.py_placeholder = Some(want);
        }
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let synced = if history {
            &mut self.plug.synced.1
        } else {
            &mut self.plug.synced.0
        };
        if !focused && synced.as_deref() != Some(value.as_str()) {
            state.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
            *synced = Some(value);
        }
        state
    }

    #[allow(clippy::too_many_arguments)]
    fn plug_toggle(
        &mut self,
        id: &'static str,
        on: bool,
        title: &str,
        hint: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
        flip: fn(&mut PluginSettings),
    ) -> Div {
        ui::toggle_row(
            ui::check_label(
                id,
                on,
                title.to_owned(),
                Some(hint.to_owned().into()),
                p,
                window,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| this.save_plugin_settings(cx, flip))),
            p,
        )
    }

    /// Search plugins, Python, history and tabs; the indexers follow.
    pub(super) fn plugin_blocks(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(v) = self.plug.view.clone() else {
            return div().child(ui::cs(L("Loading…", "Загрузка…"), true, p));
        };
        let s = &v.settings;
        let n = v.plugins.len();
        let on = v.plugins.iter().filter(|x| x.enabled).count();
        let plugins_line = if n == 0 {
            L(
                "None installed. qBittorrent's search plugins work here unchanged.",
                "Не установлены. Поисковые плагины qBittorrent работают здесь без изменений.",
            )
            .to_owned()
        } else {
            tr(format!("{on} of {n} on"), format!("Включено {on} из {n}"))
        };
        let plugins_row = ui::row(p)
            .child(ui::label(
                L("Search plugins", "Поисковые плагины"),
                Some((plugins_line.into(), p.text_3)),
                p,
            ))
            .child(
                btn(
                    "set-plug-open",
                    Btn::Ghost,
                    Size::Sm,
                    Some(glyph::CODE),
                    L("Search plugins…", "Поисковые плагины…"),
                    false,
                    p,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.update(cx, |m, cx| {
                        m.open_settings(false, Some(SettingsSection::Search), cx);
                        m.open_plugins(true, cx);
                    })
                })),
            );

        let (py_line, py_small, py_ok) = python_line(&v);
        let py_text = match py_small {
            Some(sm) if py_ok => tr(format!("{py_line}: {sm}"), format!("{py_line}: {sm}")),
            Some(sm) => format!("{py_line}. {sm}"),
            None => py_line,
        };
        let py_color: Hsla = if py_ok { p.text_3 } else { p.amber };
        let py_state = self.plug_box(
            false,
            s.python_path.clone(),
            L("Found by itself", "Находится сам"),
            window,
            cx,
        );
        let py_focused = py_state.read(cx).focus_handle(cx).is_focused(window);
        let py_label = ui::label(
            L("Python for plugins", "Python для плагинов"),
            Some((SharedString::from(py_text), py_color)),
            p,
        );
        let python_row = if py_ok {
            ui::row(p).child(py_label).child(ui::input_box(
                &py_state,
                py_focused,
                false,
                true,
                Some(260.),
                32.,
                p,
            ))
        } else {
            // Without Python: the box and both ways out under the line (its text says to
            // press «Найти снова» once Python is installed: that is here).
            ui::block(p).child(py_label).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(ui::input_box(
                        &py_state, py_focused, false, true, None, 32., p,
                    ))
                    .child(
                        btn(
                            "set-plug-py-again",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::REFRESH),
                            L("Look again", "Найти снова"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.read_plugins(true, cx))),
                    )
                    .child(
                        btn(
                            "set-plug-py",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::DOWNLOAD),
                            L("Install Python", "Установить Python"),
                            false,
                            p,
                        )
                        .on_click(|_, _, cx| cx.open_url(PYTHON_DOWNLOAD)),
                    ),
            )
        };

        let h_state = self.plug_box(true, s.history_len.to_string(), "50", window, cx);
        let h_focused = h_state.read(cx).focus_handle(cx).is_focused(window);
        let h_line: (SharedString, Hsla) = match &self.plug.history_err {
            Some(e) => (e.clone().into(), p.red),
            None => (
                L(
                    "Recent queries under the search box; 0 keeps none.",
                    "Недавние запросы под строкой поиска; 0 — не запоминать.",
                )
                .into(),
                p.text_3,
            ),
        };
        let bad = self.plug.history_err.is_some();
        let history_row = ui::row(p)
            .child(ui::label(
                L("Queries to remember", "Сколько запросов помнить"),
                Some(h_line),
                p,
            ))
            .child(ui::input_box(
                &h_state,
                h_focused,
                bad,
                false,
                Some(80.),
                32.,
                p,
            ));

        let keep_tabs = self.plug_toggle(
            "set-plug-tabs",
            s.keep_tabs,
            L(
                "Reopen search tabs after a restart",
                "Возвращать вкладки поиска после перезапуска",
            ),
            L(
                "The queries and filters of the open tabs come back.",
                "Запросы и фильтры открытых вкладок вернутся.",
            ),
            p,
            window,
            cx,
            |s| s.keep_tabs = !s.keep_tabs,
        );
        let keep_results = if s.keep_tabs {
            Some(self.plug_toggle(
                "set-plug-results",
                s.keep_results,
                L("…with their results", "…вместе с результатами"),
                L(
                    "Up to 500 results a tab are kept; otherwise a tab offers to search again.",
                    "Хранится до 500 результатов на вкладку; иначе вкладка предложит искать снова.",
                ),
                p,
                window,
                cx,
                |s| s.keep_results = !s.keep_results,
            ))
        } else {
            None
        };
        let middle = self.plug_toggle(
            "set-plug-middle",
            s.middle_click_closes,
            L(
                "Close a search tab with a middle click",
                "Закрывать вкладку поиска средней кнопкой мыши",
            ),
            L("As in a web browser.", "Как в браузере."),
            p,
            window,
            cx,
            |s| s.middle_click_closes = !s.middle_click_closes,
        );
        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Search plugins", "Поисковые плагины"), true, p))
            .child(plugins_row)
            .child(python_row)
            .child(ui::sub(L("Search tabs", "Вкладки поиска"), false, p))
            .child(history_row)
            .child(keep_tabs)
            .children(keep_results)
            .child(middle)
            .child(ui::sub(
                L("Torznab indexers", "Индексаторы Torznab"),
                false,
                p,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_box_takes_0_to_500() {
        assert_eq!(history_len(" 50 "), Ok(50));
        assert_eq!(history_len("0"), Ok(0));
        assert!(history_len("501").is_err() && history_len("x").is_err());
    }
}
