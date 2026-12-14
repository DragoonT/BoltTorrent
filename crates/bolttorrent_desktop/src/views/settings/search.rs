//! Search: the Torznab indexers (Jackett, Prowlarr), edited here and saved together; API keys
//! are hidden until shown.

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    AppContext as _, AsyncWindowContext, Context, Div, Entity, Focusable as _, FontWeight,
    InteractiveElement as _, ParentElement as _, SharedString, StatefulInteractiveElement as _,
    Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use super::{IdxRow, Load, SettingsView, is_http_url, tr, ui};
use crate::{
    api::Indexer,
    i18n::L,
    model::ToastTone,
    theme::{Palette, glyph},
    views::dialogs::{Btn, Size, btn, field_err, wait},
};

const URL_PLACEHOLDER: &str = "http://127.0.0.1:9117/api/v2.0/indexers/all/results/torznab";

impl SettingsView {
    pub(super) fn load_indexers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.idx = Some(Load::Loading);
        self.idx_reveal.clear();
        self.idx_errors.clear();
        self.idx_busy = false;
        let gen_ = self.load_gen;
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().indexers();
            m.act(
                L(
                    "Couldn't read the indexers",
                    "Не удалось прочитать индексаторы",
                ),
                call,
                cx,
            )
        });
        cx.spawn_in(
            window,
            async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
                let got = task.await;
                let _ = this.update_in(cx, |this, window, cx| {
                    if this.load_gen != gen_ {
                        return;
                    }
                    // Without the saved list an empty editor could overwrite it: offer a retry.
                    match got {
                        Some(list) => {
                            this.idx_subs.clear();
                            let rows = list.iter().map(|x| this.idx_row(x, window, cx)).collect();
                            this.idx_saved = list;
                            this.idx = Some(Load::Ready(rows));
                        }
                        None => this.idx = Some(Load::Failed),
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// The boxes of one indexer, filled from it.
    fn idx_row(&mut self, x: &Indexer, window: &mut Window, cx: &mut Context<Self>) -> IdxRow {
        let mut make = |value: &str, placeholder: &str, masked: bool, cx: &mut Context<Self>| {
            let v = value.to_owned();
            let ph = placeholder.to_owned();
            let s: Entity<InputState> = cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(masked)
                    .placeholder(ph)
                    .default_value(v)
            });
            self.idx_subs.push(cx.subscribe_in(
                &s,
                window,
                |this, s, ev: &InputEvent, window, cx| match ev {
                    // A box's error goes as soon as it is typed in (it is checked again on
                    // saving); Enter saves the list, as the button does.
                    InputEvent::Change => {
                        this.idx_typed(s);
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        if !this.idx_busy && this.idx_values(cx) != this.idx_saved {
                            this.idx_submit(window, cx);
                        }
                    }
                    _ => {}
                },
            ));
            s
        };
        IdxRow {
            enabled: x.enabled,
            name: make(&x.name, "Jackett", false, cx),
            url: make(&x.url, URL_PLACEHOLDER, false, cx),
            key: make(
                &x.api_key,
                L("if the indexer asks for one", "если индексатор его просит"),
                true,
                cx,
            ),
        }
    }

    /// The list as typed now.
    fn idx_values(&self, cx: &Context<Self>) -> Vec<Indexer> {
        match &self.idx {
            Some(Load::Ready(rows)) => rows
                .iter()
                .map(|r| Indexer {
                    name: r.name.read(cx).value().to_string(),
                    url: r.url.read(cx).value().to_string(),
                    api_key: r.key.read(cx).value().to_string(),
                    enabled: r.enabled,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn idx_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let blank = Indexer {
            name: String::new(),
            url: String::new(),
            api_key: String::new(),
            enabled: true,
        };
        let row = self.idx_row(&blank, window, cx);
        let name = row.name.clone();
        if let Some(Load::Ready(rows)) = &mut self.idx {
            rows.push(row);
        }
        name.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    /// The box `s` was typed in: its error goes.
    fn idx_typed(&mut self, s: &Entity<InputState>) {
        if let Some(Load::Ready(rows)) = &self.idx
            && let Some((i, r)) = rows
                .iter()
                .enumerate()
                .find(|(_, r)| r.name == *s || r.url == *s)
        {
            self.idx_errors.remove(&(i, r.url == *s));
        }
    }

    fn idx_remove(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Load::Ready(rows)) = &mut self.idx
            && i < rows.len()
        {
            rows.remove(i);
            // The lines below move up: every key is hidden again, as its button now says.
            for r in rows.iter() {
                r.key.update(cx, |s, cx| s.set_masked(true, window, cx));
            }
        }
        self.idx_reveal.clear();
        self.idx_errors.clear();
        cx.notify();
    }

    /// Checks every indexer, then saves the list; the first box with a problem gets the focus.
    fn idx_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.idx_values(cx);
        let mut errors = std::collections::HashMap::new();
        let mut names = std::collections::HashSet::new();
        let mut first: Option<(usize, bool)> = None;
        for (i, x) in list.iter().enumerate() {
            let n = x.name.trim().to_lowercase();
            if n.is_empty() {
                errors.insert(
                    (i, false),
                    L(
                        "Name it, for example Jackett.",
                        "Дайте название, например Jackett.",
                    )
                    .to_owned(),
                );
            } else if names.contains(&n) {
                errors.insert(
                    (i, false),
                    L("Another indexer has this name.", "Такое название уже есть.").to_owned(),
                );
            }
            names.insert(n);
            if errors.contains_key(&(i, false)) && first.is_none() {
                first = Some((i, false));
            }
            if !is_http_url(x.url.trim()) {
                errors.insert(
                    (i, true),
                    L(
                        "Paste the Torznab address: it starts with http:// or https://.",
                        "Вставьте адрес Torznab: он начинается с http:// или https://.",
                    )
                    .to_owned(),
                );
                if first.is_none() {
                    first = Some((i, true));
                }
            }
        }
        self.idx_errors = errors;
        if let Some((i, url)) = first {
            if let Some(Load::Ready(rows)) = &self.idx
                && let Some(r) = rows.get(i)
            {
                let s = if url { r.url.clone() } else { r.name.clone() };
                s.update(cx, |s, cx| s.focus(window, cx));
            }
            cx.notify();
            return;
        }
        let next: Vec<Indexer> = list
            .into_iter()
            .map(|x| Indexer {
                name: x.name.trim().to_owned(),
                url: x.url.trim().to_owned(),
                api_key: x.api_key.trim().to_owned(),
                enabled: x.enabled,
            })
            .collect();
        self.idx_busy = true;
        cx.notify();
        let send = next.clone();
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_indexers(send);
            m.act(
                L(
                    "Couldn't save the indexers",
                    "Не удалось сохранить индексаторы",
                ),
                call,
                cx,
            )
        });
        cx.spawn_in(
            window,
            async move |this: WeakEntity<Self>, cx: &mut AsyncWindowContext| {
                let ok = task.await.is_some();
                let _ = this.update_in(cx, |this, window, cx| {
                    this.idx_busy = false;
                    if ok {
                        // The trimmed values go back in the boxes.
                        if let Some(Load::Ready(rows)) = &this.idx {
                            for (r, x) in rows.iter().zip(&next) {
                                r.name
                                    .update(cx, |s, cx| s.set_value(x.name.clone(), window, cx));
                                r.url
                                    .update(cx, |s, cx| s.set_value(x.url.clone(), window, cx));
                                r.key
                                    .update(cx, |s, cx| s.set_value(x.api_key.clone(), window, cx));
                            }
                        }
                        this.idx_saved = next;
                        this.model.update(cx, |m, cx| {
                            m.toast(
                                L("Indexers saved", "Индексаторы сохранены"),
                                ToastTone::Ok,
                                None,
                                None,
                                cx,
                            )
                        });
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    pub(super) fn indexers(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let rows_len = match &self.idx {
            Some(Load::Ready(rows)) => rows.len(),
            Some(Load::Failed) => {
                return div().flex().flex_col().child(
                    ui::empty(
                        glyph::WARNING,
                        L(
                            "Couldn't read the indexers.",
                            "Не удалось прочитать индексаторы.",
                        ),
                        p,
                    )
                    .child(
                        btn(
                            "set-idx-retry",
                            Btn::Ghost,
                            Size::Sm,
                            Some(glyph::REFRESH),
                            L("Try again", "Повторить"),
                            false,
                            p,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.load_gen += 1;
                            this.load_indexers(window, cx);
                        })),
                    ),
                );
            }
            _ => {
                return wait(
                    "set-idx-wait",
                    L("Reading the indexers…", "Читаем индексаторы…"),
                    p,
                );
            }
        };
        let values = self.idx_values(cx);
        let dirty = values != self.idx_saved;
        let mut body = div().flex().flex_col().child(ui::cs(
            L(
                "Search asks Torznab indexers, such as Jackett or Prowlarr running on this computer. In Jackett, copy an indexer's Torznab feed address and the API key from the top of its page. Search and what you download from it use the regular internet and go to Intake, never to Air.",
                "Поиск опрашивает индексаторы Torznab — например, Jackett или Prowlarr на этом компьютере. В Jackett скопируйте адрес Torznab-ленты индексатора и API-ключ сверху его страницы. Поиск и скачанное из него идут через обычный интернет и попадают в Приёмную, не в Эфир.",
            ),
            true,
            p,
        ));
        if rows_len == 0 {
            body = body.child(ui::empty(
                glyph::SEARCH,
                L(
                    "No indexers yet. Add one to search from BoltTorrent.",
                    "Индексаторов пока нет. Добавьте, чтобы искать из BoltTorrent.",
                ),
                p,
            ));
        }
        for (i, x) in values.iter().enumerate().take(rows_len) {
            body = body.child(self.idx_card(i, x, p, window, cx));
        }
        let can_save = dirty && !self.idx_busy;
        let mut save = btn(
            "set-idx-save",
            Btn::Primary,
            Size::Sm,
            Some(glyph::SAVE),
            L("Save indexers", "Сохранить индексаторы"),
            !can_save,
            p,
        );
        if can_save {
            save = save.on_click(cx.listener(|this, _, window, cx| this.idx_submit(window, cx)));
        }
        body.child(
            ui::bar(false)
                .child(
                    btn(
                        "set-idx-add",
                        Btn::Ghost,
                        Size::Sm,
                        Some(glyph::ADD),
                        L("Add indexer", "Добавить индексатор"),
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.idx_add(window, cx))),
                )
                .child(div().flex_1())
                .when(dirty, |this| {
                    this.child(
                        div()
                            .text_size(crate::theme::fs(12.))
                            .text_color(p.amber)
                            .child(L("Unsaved changes", "Изменения не сохранены")),
                    )
                })
                .child(save),
        )
    }

    /// `.idx`: one indexer's card.
    fn idx_card(
        &mut self,
        i: usize,
        x: &Indexer,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(Load::Ready(rows)) = &self.idx else {
            return div();
        };
        let (name_s, url_s, key_s) = (
            rows[i].name.clone(),
            rows[i].url.clone(),
            rows[i].key.clone(),
        );
        let shown = self.idx_reveal.contains(&i);
        let name_err = self.idx_errors.get(&(i, false)).cloned();
        let url_err = self.idx_errors.get(&(i, true)).cloned();
        let focused = |s: &Entity<InputState>, cx: &Context<Self>| {
            s.read(cx).focus_handle(cx).is_focused(window)
        };
        let name_box = ui::input_box(
            &name_s,
            focused(&name_s, cx),
            name_err.is_some(),
            false,
            None,
            32.,
            p,
        );
        let url_box = ui::input_box(
            &url_s,
            focused(&url_s, cx),
            url_err.is_some(),
            true,
            None,
            32.,
            p,
        );
        let key_box = ui::input_box(&key_s, focused(&key_s, cx), false, true, None, 32., p);
        let remove_label = if x.name.is_empty() {
            L("Remove this indexer", "Удалить этот индексатор").to_owned()
        } else {
            tr(format!("Remove {}", x.name), format!("Удалить {}", x.name))
        };
        let label = |t: &str| {
            div()
                .text_size(crate::theme::fs(12.))
                .line_height(crate::theme::fs(16.))
                .text_color(p.text_2)
                .child(t.to_owned())
        };
        let field = |l: &str, control: Div, err: Option<String>| {
            div()
                .mt(px(8.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(label(l))
                .child(control)
                .when_some(err, |this, e| this.child(field_err(e, p).mt(px(0.))))
        };
        let show_label = if shown {
            L("Hide", "Скрыть")
        } else {
            L("Show", "Показать")
        };
        let show_tip = if shown {
            L("Hide the API key", "Скрыть API-ключ")
        } else {
            L("Show the API key", "Показать API-ключ")
        };
        div()
            .mt(px(12.))
            .pt(px(8.))
            .px(px(14.))
            .pb(px(14.))
            .border_1()
            .border_color(p.line_2)
            .rounded(crate::theme::r(10.))
            .bg(p.raise)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .id(SharedString::from(format!("set-idx-on-{i}")))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .cursor_pointer()
                            .child(ui::check_box(x.enabled, p))
                            .child(
                                div()
                                    .text_size(crate::theme::fs(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(L(
                                        "Search in this indexer",
                                        "Искать в этом индексаторе",
                                    )),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(Load::Ready(rows)) = &mut this.idx
                                    && let Some(r) = rows.get_mut(i)
                                {
                                    r.enabled = !r.enabled;
                                }
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        ui::icon_btn(
                            SharedString::from(format!("set-idx-del-{i}")),
                            glyph::DELETE,
                            remove_label,
                            p,
                        )
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.idx_remove(i, window, cx)),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(div().flex_shrink_0().w(px(170.)).child(field(
                        L("Name", "Название"),
                        div().flex().child(name_box),
                        name_err,
                    )))
                    .child(div().flex_1().min_w_0().child(field(
                        L("Torznab address", "Адрес Torznab"),
                        div().flex().child(url_box),
                        url_err,
                    ))),
            )
            .child(field(
                L("API key", "API-ключ"),
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(key_box)
                    .child(
                        btn(
                            SharedString::from(format!("set-idx-show-{i}")),
                            Btn::Ghost,
                            Size::Sm,
                            None,
                            show_label,
                            false,
                            p,
                        )
                        .tooltip(crate::views::dialogs::tip(show_tip))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                let now = this.idx_reveal.contains(&i);
                                if now {
                                    this.idx_reveal.retain(|k| *k != i);
                                } else {
                                    this.idx_reveal.push(i);
                                }
                                if let Some(Load::Ready(rows)) = &this.idx
                                    && let Some(r) = rows.get(i)
                                {
                                    r.key.update(cx, |s, cx| s.set_masked(now, window, cx));
                                }
                                cx.notify();
                            },
                        )),
                    ),
                None,
            ))
    }
}
