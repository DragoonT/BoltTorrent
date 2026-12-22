//! The RSS window: its two pages over the whole width, the articles beside the feeds and the rules.

use std::rc::Rc;

use gpui_kit::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::{Field, RssView, Tab, fx_tab};
use crate::{
    api::Kind,
    app::FindTorrent,
    i18n::L,
    theme::{self, Palette, glyph},
    views::{
        dialogs::{Btn, DIALOG_EDGE, Frame, Size, btn, dialog, dialog_top, tinted},
        have::Have,
        popup,
    },
};

impl Render for RssView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.model.read(cx).rss_open;
        let opened = self.focus.sync(open, window, cx);
        self.ensure_inputs(window, cx);
        if !open && self.shown {
            self.shown = false;
            self.era += 1;
            self.confirm = None;
            self.add_open = false;
            self.popup = None;
            self.menus.close();
        }
        // The feeds and rules stay as they were while the dialog leaves.
        let Some(at) = self.presence.tick_open(open, window, cx) else {
            self.have = Have::default();
            return div().into_any_element();
        };
        let rev = self.model.read(cx).rss_rev;
        if open && (opened || !self.shown) {
            self.shown = true;
            self.failed = false;
            self.greet = true;
            self.rev = rev;
            self.load(cx);
            // Unsaved rule edits survive closing the window; only a clean list is read again.
            if !self.dirty() {
                self.load_rules(cx);
            }
        } else if open && rev != self.rev {
            self.rev = rev;
            self.load(cx);
        }
        self.have.follow(self.model.read(cx));
        self.fill_boxes(open, window, cx);

        let p = tinted(&theme::colors(cx), Kind::Intake);
        let footer = (self.tab == Tab::Rules).then(|| self.rules_footer(&p, cx));
        // The window's height less the dialog's header, footer and its room around it: the card
        // is as high with a footer as without one.
        let room = window.viewport_size().height.as_f32() - dialog_top() - DIALOG_EDGE;
        let body_h = (room - if footer.is_some() { 184. } else { 122. })
            .clamp(340., if footer.is_some() { 580. } else { 642. });
        let main = self.page(window, &p, cx);
        if self.greet && self.feeds.is_some() {
            self.greet = false;
            self.focus_dialog = true;
            cx.notify();
        }
        let lines = self.menu_lines(cx);
        let menu = popup::layer(self.popup.as_ref(), lines, |v: &mut Self| &mut v.popup, &p, window, cx);
        let body = div()
            .h(px(body_h))
            .flex()
            .flex_col()
            .child(self.tabs(&p, cx))
            .child(main)
            .children(menu);
        let card = dialog(
            Frame {
                id: "rss",
                width: 1060.,
                title: L("RSS feeds", "RSS-ленты").into(),
                sub: None,
                body: body.into_any_element(),
                footer,
                at,
                body_scrolls: false,
            },
            &self.focus.handle,
            &p,
            window,
            cx,
            Rc::new(|this: &mut Self, window, cx| this.close(window, cx)),
        );
        // Ctrl+F: the part of a title to look for. Around the card, so it is heard wherever the
        // focus is in it.
        div()
            .absolute()
            .inset_0()
            .on_action(cx.listener(|this, _: &FindTorrent, window, cx| {
                if this.tab == Tab::Items
                    && let Some(i) = &this.inputs
                {
                    i.filter.update(cx, |s, cx| {
                        s.focus(window, cx);
                        s.select_all(window, cx);
                    });
                }
            }))
            .child(card)
            .into_any_element()
    }
}

impl RssView {
    /// The boxes follow the chosen rule and what was asked of them; then whatever asked for the
    /// focus gets it.
    fn fill_boxes(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        let rule = self.rule().cloned();
        if let Some(i) = &self.inputs {
            if self.clear_add {
                self.clear_add = false;
                i.add_url.update(cx, |s, cx| s.set_value("", window, cx));
            }
            if let Some(v) = self.pending_url.take() {
                i.add_url.update(cx, |s, cx| s.set_value(v, window, cx));
            }
            let renamed = self.pending_rename.take();
            let whole = renamed.is_some();
            if let Some(v) = renamed {
                i.rename.update(cx, |s, cx| s.set_value(v, window, cx));
            }
            if self.clear_folder_box {
                self.clear_folder_box = false;
                i.new_folder.update(cx, |s, cx| s.set_value("", window, cx));
            }
            if self.editing != self.rule_id {
                if let Some(r) = &rule {
                    let days = match r.ignore_days {
                        0 => String::new(),
                        n => n.to_string(),
                    };
                    for (s, v) in [
                        (&i.name, r.name.clone()),
                        (&i.must, r.must_contain.clone()),
                        (&i.not, r.must_not_contain.clone()),
                        (&i.episodes, r.episode_filter.clone()),
                        (&i.days, days),
                        (&i.tags, r.tags.join(", ")),
                    ] {
                        s.update(cx, |s, cx| s.set_value(v, window, cx));
                    }
                }
                self.editing = rule.map(|r| r.id);
            }
            if let Some(f) = self.focus_next.take().filter(|_| open) {
                let h = match f {
                    Field::AddUrl => i.add_url.clone(),
                    Field::Name => i.name.clone(),
                    Field::Must => i.must.clone(),
                    Field::Not => i.not.clone(),
                    Field::Episodes => i.episodes.clone(),
                    Field::Rename => i.rename.clone(),
                    Field::NewFolder => i.new_folder.clone(),
                };
                if f == Field::AddUrl {
                    self.feeds_scroll.scroll_to_bottom();
                }
                window.defer(cx, move |window, cx| {
                    h.update(cx, |s, cx| {
                        s.focus(window, cx);
                        if whole {
                            s.select_all(window, cx);
                        }
                    });
                });
                self.focus_dialog = false;
            }
        }
        if std::mem::take(&mut self.focus_dialog) && open {
            // The articles take the keys: the arrows walk them as soon as the window is open.
            let rows = self.tab == Tab::Items && !self.order.rows.is_empty();
            let h = if rows { self.walk.focus.clone() } else { self.focus.handle.clone() };
            window.defer(cx, move |window, cx| window.focus(&h, cx));
        }
        if self.show_test {
            self.show_test = false;
            self.ed_scroll.scroll_to_bottom();
        }
    }

    /// The two pages.
    fn tabs(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let tab = |id, label, n, t: Tab, cx: &mut Context<Self>| {
            fx_tab(id, label, n, self.tab == t, p).on_click(cx.listener(move |this, _, _, cx| {
                this.tab = t;
                this.add_open = false;
                cx.notify();
            }))
        };
        div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(4.))
            .border_b_1()
            .border_color(p.line)
            .child(tab("rss-tab-items", L("Items", "Записи"), self.items.len(), Tab::Items, cx))
            .child(tab(
                "rss-tab-rules",
                L("Rules", "Правила"),
                self.rules.as_ref().map_or(0, Vec::len),
                Tab::Rules,
                cx,
            ))
    }

    fn page(&mut self, window: &mut Window, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let inner = (window.viewport_size().width.as_f32() - 2. * DIALOG_EDGE).min(1060.) - 2. * 24.;
        match self.tab {
            Tab::Rules => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .pt(px(12.))
                .child(self.render_rules(window, p, cx))
                .into_any_element(),
            Tab::Items => {
                if let Some(first) = self.instead(window, p, cx) {
                    return div().flex_1().min_h_0().flex().flex_col().pt(px(12.)).child(first).into_any_element();
                }
                let side_w = (232. * super::text_scale().sqrt()).round();
                let side = self.rail(side_w, window, p, cx);
                let main = self.items_pane(inner - side_w - 20., window, p, cx);
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap(px(20.))
                    .child(side)
                    .child(main)
                    .into_any_element()
            }
        }
    }

    /// The rules' page: the note that they are not saved yet, and the button.
    fn rules_footer(&self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let dirty = self.dirty();
        let note = div().flex_1().min_w_0().when(dirty, |d| {
            d.text_size(theme::fs(12.)).text_color(p.amber).child(L(
                "Rule changes aren't saved yet",
                "Изменения правил ещё не сохранены",
            ))
        });
        let save = btn("rss-save", Btn::Primary, Size::Md, Some(glyph::SAVE), L("Save rules", "Сохранить правила"), !dirty, p)
            .when(dirty, |b| b.on_click(cx.listener(|this, _, _, cx| this.save_rules(cx))));
        vec![note.into_any_element(), save.into_any_element()]
    }
}
