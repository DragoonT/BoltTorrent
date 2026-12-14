//! Appearance («Оформление»): theme presets of each look, accent, fonts, text size, density.
//! The values live in `crate::appearance::Appearance`; changes go through
//! `AppModel::set_appearance` and show at once.
//!
//! Top to bottom: light/dark (the same switch as in General), the dark and the light presets
//! of the window's look as cards with a sample, the accent (the preset's own, a swatch or any
//! colour), the three fonts with a searchable list of the installed ones, text size, density,
//! corners and Mica, and a bar to reset, export or import the whole appearance.

use std::{ops::Range, path::PathBuf};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    AppContext as _, AsyncApp, Context, Div, Entity, Focusable as _, FontWeight, Hsla,
    InteractiveElement as _, IntoElement as _, MouseButton, ParentElement as _, PathPromptOptions,
    ScrollEvent, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Subscription, UniformListScrollHandle, WeakEntity, Window, div, prelude::FluentBuilder as _,
    px, uniform_list,
};

use super::{SettingsView, ui};
use crate::{
    api::{AppSettings, Kind, ThemePref},
    appearance::{self as ap, Appearance, Corners, Density, FontSlot, MotionPref, TEXT_SIZES},
    i18n::{L, Lang, lang},
    model::ToastTone,
    prefs::Look,
    theme::{self, Palette, Preset, glyph},
    views::dialogs::{Btn, Size, btn, tip},
};

/// The page's own state, kept in `SettingsView`.
#[derive(Default)]
pub(super) struct Page {
    /// The font slot whose list is open.
    picking: Option<FontSlot>,
    search: Option<Entity<InputState>>,
    /// The language of the search box's placeholder.
    search_lang: Option<Lang>,
    query: String,
    hex: Option<Entity<InputState>>,
    /// The colour box holds something that is not a colour.
    hex_bad: bool,
    /// The saved accent the colour box was last filled with.
    hex_synced: Option<Option<String>>,
    fonts: UniformListScrollHandle,
    subs: Vec<Subscription>,
}

/// Whether the list moved for this wheel event (it has already taken it): it could still go
/// that way before. A list without overflow, or at its end, leaves the event to the page.
fn list_takes_wheel(h: &UniformListScrollHandle, e: &ScrollEvent, window: &Window) -> bool {
    let st = h.0.borrow();
    let Some(size) = st.last_item_size else {
        return false;
    };
    let max = (size.contents.height - size.item.height).max(px(0.));
    let dy = e.delta.pixel_delta(window.line_height()).y;
    let before = st.base_handle.offset().y - dy;
    if max <= px(0.5) {
        false
    } else if dy < px(0.) {
        before > -max + px(0.5)
    } else if dy > px(0.) {
        before < px(-0.5)
    } else {
        false
    }
}

/// A preset card's width: four fit in a row at the narrowest window.
const CARD_W: f32 = 146.;
/// The height of a line of the font list.
const FONT_ROW_H: f32 = 34.;

impl SettingsView {
    pub(super) fn appearance(
        &mut self,
        _app: &AppSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (a, look, theme_now) = {
            let m = self.model.read(cx);
            (m.prefs.appearance.clone(), m.look(), m.prefs.theme)
        };
        let look_name = match look {
            Look::Tablo => L("Tablo", "Табло"),
            Look::Classic => L("Classic", "Классика"),
        };

        let mut body = div().flex().flex_col();
        body = body
            .child(ui::cs(
                match lang() {
                    Lang::En => format!(
                        "{look_name}: pick a dark and a light theme. The Theme switch decides which of them is on screen; every change shows at once."
                    ),
                    Lang::Ru => format!(
                        "{look_name}: выберите тёмную и светлую тему. Переключатель «Тема» решает, какая из них на экране; всё меняется сразу."
                    ),
                },
                true,
                p,
            ))
            .child(
                ui::row(p)
                    .mt(px(8.))
                    .child(ui::label(L("Theme", "Тема"), None, p))
                    .child(self.mode_seg(theme_now, p, cx)),
            );
        for dark in [true, false] {
            let title = if dark {
                L("Dark themes", "Тёмные темы")
            } else {
                L("Light themes", "Светлые темы")
            };
            // Both heads are as tall as the «on screen» pill, which only one of them shows: the
            // cards under them stay put when the theme flips.
            let mut head = ui::sub(title, false, p).min_h(px(PILL_H));
            if dark == p.dark {
                head = head.child(now_pill(p));
            }
            // Four to a row; a short row keeps the cards as wide as a full one.
            let mut grid = div().flex().gap(px(10.));
            let mut n = 0;
            for pr in theme::presets(look, dark) {
                let on = theme::chosen(&a, look, dark).key == pr.key;
                grid = grid.child(self.preset_card(pr, on, &a, p, cx));
                n += 1;
            }
            for _ in n..4 {
                grid = grid.child(div().flex_1().min_w(px(CARD_W - 16.)));
            }
            body = body.child(head).child(grid);
        }
        body = body
            .child(ui::sub(L("Accent", "Акцент"), false, p))
            .child(self.accent_block(&a, look, p, window, cx))
            .child(ui::sub(L("Fonts", "Шрифты"), false, p));
        for slot in FontSlot::ALL {
            body = body.child(self.font_row(slot, &a, p, window, cx));
        }
        body.child(ui::sub(
            L("Size and density", "Размер и плотность"),
            false,
            p,
        ))
        .child(self.sizes(&a, p, window, cx))
        .child(
            ui::bar(false)
                .pt(px(16.))
                .child(
                    btn(
                        "set-look-reset",
                        Btn::Ghost,
                        Size::Sm,
                        Some(glyph::REFRESH),
                        L("Reset appearance", "Сбросить оформление"),
                        a == Appearance::default(),
                        p,
                    )
                    .when(a != Appearance::default(), |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.reset_appearance(cx)))
                    }),
                )
                .child(div().flex_1())
                .child(
                    btn(
                        "set-look-export",
                        Btn::Ghost,
                        Size::Sm,
                        Some(glyph::SAVE),
                        L("Export…", "Экспорт…"),
                        false,
                        p,
                    )
                    .tooltip(tip(L(
                        "Save the appearance as a .json file",
                        "Сохранить оформление в файл .json",
                    )))
                    .on_click(cx.listener(|this, _, _, cx| this.export_appearance(cx))),
                )
                .child(
                    btn(
                        "set-look-import",
                        Btn::Ghost,
                        Size::Sm,
                        Some(glyph::OPEN),
                        L("Import…", "Импорт…"),
                        false,
                        p,
                    )
                    .tooltip(tip(L(
                        "Load an appearance saved with Export",
                        "Загрузить оформление, сохранённое кнопкой «Экспорт»",
                    )))
                    .on_click(cx.listener(|this, _, _, cx| this.import_appearance(cx))),
                ),
        )
    }

    // ---- changing ------------------------------------------------------------------------------

    fn edit_appearance(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Appearance)) {
        self.model.update(cx, |m, cx| {
            let mut a = m.prefs.appearance.clone();
            edit(&mut a);
            m.set_appearance(a, cx);
        });
    }

    /// Light, dark or as Windows: saved like the switch in General.
    fn set_mode(&mut self, t: ThemePref, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| m.set_theme(t, cx));
        self.edit_app(cx, |a| a.theme = t);
    }

    fn reset_appearance(&mut self, cx: &mut Context<Self>) {
        self.look_page.picking = None;
        self.look_page.hex_bad = false;
        self.model.update(cx, |m, cx| {
            let before = m.prefs.appearance.clone();
            m.set_appearance(Appearance::default(), cx);
            m.toast_undo(
                L("The appearance is reset", "Оформление сброшено"),
                move |m, cx| m.set_appearance(before.clone(), cx),
                cx,
            );
        });
    }

    fn pick_font(&mut self, slot: FontSlot, family: Option<String>, cx: &mut Context<Self>) {
        self.edit_appearance(cx, |a| a.set_font(slot, family));
    }

    // ---- light and dark, presets ---------------------------------------------------------------

    fn mode_seg(&mut self, now: ThemePref, p: &Palette, cx: &mut Context<Self>) -> Div {
        let mut seg = ui::seg(p);
        for (t, svg, label) in [
            (
                ThemePref::System,
                "monitor",
                L("Match Windows", "Как в Windows"),
            ),
            (ThemePref::Dark, "moon", L("Dark", "Тёмная")),
            (ThemePref::Light, "sun", L("Light", "Светлая")),
        ] {
            seg = seg.child(
                ui::seg_item_icon(
                    format!("set-look-mode-{}", t.as_str()),
                    svg,
                    label,
                    t == now,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.set_mode(t, cx))),
            );
        }
        seg
    }

    /// A preset as a card: its colours in a small sample of the window, its name and swatches.
    /// A click picks it for its mode and, when the other mode is on screen, switches to it.
    fn preset_card(
        &mut self,
        pr: &'static Preset,
        on: bool,
        a: &Appearance,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let q = Palette::of(
            &pr.tokens,
            pr.dark,
            Kind::Intake,
            false,
            pr.look,
            a.accent(pr.look),
        );
        let fill = if pr.look == Look::Classic {
            q.green
        } else {
            q.k
        };
        let bar = |w: f32, c: Hsla| div().w(px(w)).h(px(4.)).rounded_full().bg(c);
        let sample = div()
            .h(px(66.))
            .p(px(9.))
            .bg(q.bg)
            .flex()
            .flex_col()
            .gap(px(7.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .font_family(theme::font_display())
                            .text_size(theme::fs(15.))
                            .line_height(theme::fs(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(q.text)
                            .child("Aa"),
                    )
                    .child(bar(30., q.text_3))
                    .child(div().flex_1())
                    .child(
                        div()
                            .h(px(16.))
                            .px(px(7.))
                            .rounded_full()
                            .bg(q.k)
                            .flex()
                            .items_center()
                            .text_size(theme::fs(9.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(q.k_ink)
                            .child(L("12%", "12 %")),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .rounded(theme::r(5.))
                    .bg(theme::over(q.raise, q.bg))
                    .border_1()
                    .border_color(theme::over(q.line, q.bg))
                    .px(px(7.))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex()
                            .gap(px(5.))
                            .child(bar(44., q.text_2))
                            .child(bar(18., q.text_3)),
                    )
                    .child(
                        div()
                            .h(px(4.))
                            .rounded_full()
                            .bg(q.piece_miss)
                            .child(div().w(px(70.)).h_full().rounded_full().bg(fill)),
                    ),
            );
        // The swatches: the tab colour, the second colour (Classic's green Air, Tablo's cool
        // white), amber and red.
        let second = if pr.look == Look::Classic {
            q.green
        } else {
            q.blue
        };
        let mut strip = div().h(px(5.)).flex();
        for c in [q.k, second, q.amber, q.red] {
            strip = strip.child(div().flex_1().h_full().bg(c));
        }
        let (look, dark, key) = (pr.look, pr.dark, pr.key);
        let shown_dark = p.dark;
        // Hover and press darken the border a step each, as on the other cards.
        let (hover, press) = (p.line_2, p.text_3);
        div()
            .id(SharedString::from(format!("set-preset-{key}")))
            .relative()
            .flex_1()
            .min_w(px(CARD_W - 16.))
            .rounded(theme::r(10.))
            .overflow_hidden()
            .border_1()
            .border_color(if on { p.k } else { p.line })
            .bg(p.raise)
            .cursor_pointer()
            .when(!on, |d| {
                d.hover(move |s| s.border_color(hover))
                    .active(move |s| s.border_color(press))
            })
            .child(sample)
            .child(strip)
            .child(
                div()
                    .px(px(9.))
                    .py(px(7.))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::fs(12.5))
                            .line_height(theme::fs(16.))
                            // One weight: the picked card is told by its colour and check.
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if on { p.text } else { p.text_2 })
                            .child(pr.name()),
                    )
                    .when(on, |d| {
                        d.child(
                            div()
                                .flex_shrink_0()
                                .size(px(16.))
                                .rounded_full()
                                .bg(p.k)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(theme::icon(glyph::CHECK, 10., p.k_ink)),
                        )
                    }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edit_appearance(cx, |a| a.set_preset(look, dark, key));
                if dark != shown_dark {
                    this.set_mode(
                        if dark {
                            ThemePref::Dark
                        } else {
                            ThemePref::Light
                        },
                        cx,
                    );
                }
            }))
    }

    // ---- accent --------------------------------------------------------------------------------

    fn accent_block(
        &mut self,
        a: &Appearance,
        look: Look,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let saved = a.accent(look);
        let own = theme::chosen(a, look, p.dark).tokens;
        let own_color: Hsla = gpui_kit::rgba(match look {
            Look::Classic => own.blue,
            Look::Tablo => own.green,
        })
        .into();

        let ring = |id: SharedString, on: bool, inner: Div| {
            div()
                .id(id)
                .flex_shrink_0()
                .size(px(30.))
                .rounded_full()
                .border_2()
                .border_color(if on {
                    p.text
                } else {
                    gpui_kit::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(inner)
        };
        let mut row = div().flex().flex_wrap().items_center().gap(px(6.));
        let own_on = saved.is_none();
        let hover = p.line_2;
        row = row.child(
            div()
                .id("set-accent-own")
                .flex_shrink_0()
                .h(px(30.))
                .pl(px(5.))
                .pr(px(11.))
                .mr(px(6.))
                .rounded_full()
                .border_2()
                .border_color(if own_on { p.text } else { p.line_2 })
                .flex()
                .items_center()
                .gap(px(7.))
                .cursor_pointer()
                .when(!own_on, |d| d.hover(move |s| s.border_color(hover)))
                .child(
                    // Classic's own accent is two colours: blue Intake, green Air.
                    div()
                        .flex()
                        .child(div().size(px(16.)).rounded_full().bg(own_color))
                        .when(look == Look::Classic, |d| {
                            d.child(
                                div()
                                    .ml(px(-6.))
                                    .size(px(16.))
                                    .rounded_full()
                                    .border_2()
                                    .border_color(p.raise)
                                    .bg(Hsla::from(gpui_kit::rgba(own.green))),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(theme::fs(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if own_on { p.text } else { p.text_2 })
                        .child(L("Theme's own", "Из темы")),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    // The box shows the chosen colour again, without an error about its text
                    // (also when the choice was already this one).
                    this.look_page.hex_bad = false;
                    this.look_page.hex_synced = None;
                    this.edit_appearance(cx, |a| a.set_accent(look, None));
                    cx.notify();
                })),
        );
        for (en, ru, rgb) in theme::SWATCHES {
            row = row.child(
                ring(
                    format!("set-accent-{rgb:06x}").into(),
                    saved == Some(rgb),
                    div()
                        .size(px(22.))
                        .rounded_full()
                        .bg(Hsla::from(gpui_kit::rgb(rgb))),
                )
                .tooltip(tip(L(en, ru)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.look_page.hex_bad = false;
                    this.look_page.hex_synced = None;
                    this.edit_appearance(cx, |a| a.set_accent(look, Some(rgb)));
                    cx.notify();
                })),
            );
        }
        let hex = self.hex_box(window, cx);
        let focused = hex.read(cx).focus_handle(cx).is_focused(window);
        let saved_text = a.accent_text(look).map(str::to_owned);
        if !focused && self.look_page.hex_synced.as_ref() != Some(&saved_text) {
            let v = saved_text.clone().unwrap_or_default();
            hex.update(cx, |s, cx| s.set_value(v, window, cx));
            self.look_page.hex_synced = Some(saved_text);
            self.look_page.hex_bad = false;
        }
        let preview = ap::parse_hex(hex.read(cx).value().trim()).or(saved);
        let bad = self.look_page.hex_bad;
        let own_row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .text_size(theme::fs(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_2)
                    .child(L("Your own colour", "Свой цвет")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .size(px(22.))
                            .rounded_full()
                            .border_1()
                            .border_color(if preview.is_some() { p.text } else { p.line_2 })
                            .bg(preview.map_or(gpui_kit::transparent_black(), |c| {
                                Hsla::from(gpui_kit::rgb(c))
                            })),
                    )
                    .child(ui::input_box(&hex, focused, bad, true, Some(96.), 30., p)),
            );
        let line = if bad {
            ui::block_small(
                L(
                    "A colour is written #RRGGBB, for example #FF5D8F.",
                    "Цвет записывается как #RRGGBB, например #FF5D8F.",
                ),
                p.red,
            )
        } else {
            ui::block_small(
                match look {
                    Look::Tablo => L(
                        "The colour of the switch, selection, buttons and bars. Too pale for paper, it turns into the ink of a dark pill, like the lime.",
                        "Цвет переключателя, выделения, кнопок и полос. Слишком светлый для «бумаги» становится надписью на тёмной плашке, как лайм.",
                    ),
                    Look::Classic => L(
                        "The theme's own: blue Intake, green Air. A colour of your own paints both tabs; the colours of states stay.",
                        "Свой у темы: синяя Приёмная, зелёный Эфир. Выбранный цвет красит обе вкладки; цвета состояний раздач остаются.",
                    ),
                },
                p.text_3,
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .px(px(16.))
            .py(px(13.))
            .mb(px(8.))
            .rounded(theme::r(10.))
            .bg(p.raise)
            .border_1()
            .border_color(p.line)
            .child(row)
            .child(own_row)
            .child(line)
    }

    /// The box for a colour of one's own, made once.
    fn hex_box(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(h) = &self.look_page.hex {
            return h.clone();
        }
        let st = cx.new(|cx| InputState::new(window, cx).placeholder("#RRGGBB"));
        self.look_page.subs.push(cx.subscribe_in(
            &st,
            window,
            |this, _, ev: &InputEvent, _, cx| match ev {
                InputEvent::Change => this.hex_typed(false, cx),
                InputEvent::Blur | InputEvent::PressEnter { .. } => this.hex_typed(true, cx),
                InputEvent::Focus => {}
            },
        ));
        self.look_page.hex = Some(st.clone());
        st
    }

    /// Six digits show at once; a short "#abc" counts once the box is left. What is not a
    /// colour is told under the swatches when the box is left or can no longer become one.
    fn hex_typed(&mut self, done: bool, cx: &mut Context<Self>) {
        let Some(hex) = &self.look_page.hex else {
            return;
        };
        let text = hex.read(cx).value().to_string();
        let t = text.trim();
        let digits = t.trim_start_matches('#');
        let look = self.model.read(cx).look();
        // An emptied box, once left, shows the colour in effect again.
        if done && t.is_empty() {
            self.look_page.hex_synced = None;
            cx.notify();
        }
        let bad = match ap::parse_hex(t) {
            _ if t.is_empty() => false,
            Some(rgb) if digits.len() == 6 || done => {
                if self.model.read(cx).prefs.appearance.accent(look) != Some(rgb) {
                    self.edit_appearance(cx, |a| a.set_accent(look, Some(rgb)));
                }
                false
            }
            Some(_) => false,
            None => done || digits.len() > 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()),
        };
        if bad != self.look_page.hex_bad {
            self.look_page.hex_bad = bad;
            cx.notify();
        }
    }

    // ---- fonts ---------------------------------------------------------------------------------

    fn font_row(
        &mut self,
        slot: FontSlot,
        a: &Appearance,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let now = slot_font(slot);
        let (title, sample, size) = match slot {
            FontSlot::Text => (
                L("Interface", "Интерфейс"),
                L("Seeding 4 files to 12 peers", "Раздаётся 4 файла, 12 пиров"),
                14.,
            ),
            FontSlot::Display => (
                L("Big figures and headings", "Крупные цифры и заголовки"),
                L("1.24 GB/s · Settings", "1,24 ГБ/с · Настройки"),
                19.,
            ),
            FontSlot::Mono => (
                L("Monospaced", "Моноширинный"),
                "a3f9 0c12 · 192.168.1.10:51413",
                13.,
            ),
        };
        let missing = a.font(slot).filter(|f| !f.eq_ignore_ascii_case(now));
        let open = self.look_page.picking == Some(slot);
        let hover = p.line_2;
        let picker = div()
            .id(SharedString::from(format!("set-font-{}", slot.key())))
            .flex_shrink_0()
            .max_w(px(230.))
            .h(px(32.))
            .px(px(10.))
            .rounded(theme::r(7.))
            .bg(p.raise_2)
            .border_1()
            .border_color(if open { p.k } else { p.line_2 })
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .hover(move |s| s.border_color(hover))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_family(now)
                    .text_size(theme::fs(13.))
                    .text_color(p.text)
                    .child(now),
            )
            .child(theme::icon(
                if open {
                    glyph::CHEVRON_UP
                } else {
                    glyph::CHEVRON_DOWN
                },
                12.,
                p.text_2,
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                let pg = &mut this.look_page;
                pg.picking = if pg.picking == Some(slot) {
                    None
                } else {
                    Some(slot)
                };
                cx.notify();
            }));
        let label = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(ui::title(title, p))
            .child(
                div()
                    .truncate()
                    .font_family(now)
                    .text_size(theme::fs(size))
                    .line_height(theme::fs(size + 6.))
                    .when(slot == FontSlot::Display, |d| {
                        d.font_weight(FontWeight::SEMIBOLD)
                    })
                    .text_color(p.text_2)
                    .child(sample),
            )
            .when_some(missing, |d, f| {
                d.child(ui::small(
                    match lang() {
                        Lang::En => format!("“{f}” is not installed; {now} stands in."),
                        Lang::Ru => format!("Шрифта «{f}» нет в системе — вместо него {now}."),
                    },
                    p.amber,
                ))
            });
        let mut out = div().flex().flex_col().child(
            ui::row(p)
                .when(open, |r| r.mb(px(0.)).rounded_b(theme::r(0.)))
                .child(label)
                .child(picker),
        );
        if open {
            out = out.child(self.font_picker(slot, now, a, p, window, cx));
        }
        out
    }

    /// The open list of a font slot: quick choices, a search box and every installed family,
    /// each name in itself.
    fn font_picker(
        &mut self,
        slot: FontSlot,
        now: &'static str,
        a: &Appearance,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let all = theme::installed_fonts(cx);
        let mut chips = div().flex().flex_wrap().items_center().gap(px(6.));
        for (family, save) in quick_fonts(slot, all) {
            let on = match &save {
                None => a.font(slot).is_none(),
                Some(f) => a.font(slot).is_some_and(|g| g.eq_ignore_ascii_case(f)),
            };
            let label = if save.is_none() {
                match lang() {
                    Lang::En => format!("{family} · default"),
                    Lang::Ru => format!("{family} · по умолчанию"),
                }
            } else {
                family.to_owned()
            };
            chips = chips.child(
                ui::chip(
                    SharedString::from(format!("set-font-q-{}-{family}", slot.key())),
                    label,
                    on,
                    p,
                )
                .font_family(family)
                .on_click(
                    cx.listener(move |this, _, _, cx| this.pick_font(slot, save.clone(), cx)),
                ),
            );
        }

        let search = self.font_search(window, cx);
        let q = self.look_page.query.trim().to_lowercase();
        let names: Vec<&'static str> = all
            .iter()
            .map(String::as_str)
            .filter(|n| !n.starts_with('@'))
            .filter(|n| q.is_empty() || n.to_lowercase().contains(&q))
            .collect();
        let count = names.len();
        let pal = *p;
        let list = uniform_list(
            "set-font-list",
            count,
            cx.processor(move |_, range: Range<usize>, _, cx| {
                range
                    .filter_map(|i| names.get(i).copied())
                    .map(|name| {
                        let on = name == now;
                        div()
                            .id(SharedString::from(format!("set-font-item-{name}")))
                            .h(px(FONT_ROW_H))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .rounded(theme::r(6.))
                            .cursor_pointer()
                            .when(on, |d| d.bg(pal.raise_2))
                            .hover(move |s| s.bg(pal.raise_2))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_family(name)
                                    .text_size(theme::fs(15.))
                                    .text_color(if on { pal.text } else { pal.text_2 })
                                    .child(name),
                            )
                            .when(on, |d| d.child(theme::icon(glyph::CHECK, 13., pal.k)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.pick_font(slot, Some(name.to_owned()), cx)
                            }))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.look_page.fonts)
        .h(px(FONT_ROW_H * 6.5));

        let found = match lang() {
            Lang::En => format!("{count} fonts"),
            Lang::Ru => format!("Шрифтов: {count}"),
        };
        div()
            .mb(px(8.))
            .px(px(12.))
            .pt(px(12.))
            .pb(px(8.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .rounded_b(theme::r(10.))
            .bg(p.raise)
            .border_1()
            .border_t_0()
            .border_color(p.line)
            .child(chips)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_1()
                            .h(px(32.))
                            .px(px(9.))
                            .rounded(theme::r(8.))
                            .bg(p.raise_2)
                            .border_1()
                            .border_color(p.line_2)
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(theme::svg_icon("search", 13., p.text_3))
                            .child(
                                div().flex_1().min_w_0().child(
                                    Input::new(&search)
                                        .appearance(false)
                                        .bordered(false)
                                        .h(px(28.))
                                        .px_0()
                                        .text_size(theme::fs(13.)),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(theme::fs(12.))
                            .text_color(p.text_3)
                            .child(found),
                    ),
            )
            .child(if count == 0 {
                ui::none(
                    L(
                        "No installed font has that name.",
                        "Такого шрифта нет в системе.",
                    ),
                    p,
                )
                .into_any_element()
            } else {
                // The wheel over the list moves the list alone; at its end the page goes on.
                // Every scrolled box under the pointer takes a wheel event, inner ones first
                // (they paint later), so without this the page slid away under the pointer.
                let fonts = self.look_page.fonts.clone();
                div()
                    .on_scroll(move |e: &ScrollEvent, window, cx| {
                        if list_takes_wheel(&fonts, e, window) {
                            cx.stop_propagation();
                        }
                    })
                    .child(list)
                    .into_any_element()
            })
    }

    fn font_search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let placeholder = L("Find a font…", "Найти шрифт…");
        if let Some(s) = self.look_page.search.clone() {
            // Only when the language changed: setting it redraws the box every time.
            if self.look_page.search_lang != Some(lang()) {
                s.update(cx, |st, cx| st.set_placeholder(placeholder, window, cx));
                self.look_page.search_lang = Some(lang());
            }
            return s;
        }
        self.look_page.search_lang = Some(lang());
        let st = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        self.look_page.subs.push(cx.subscribe_in(
            &st,
            window,
            |this, st, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.look_page.query = st.read(cx).value().to_string();
                    this.look_page
                        .fonts
                        .scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
                    cx.notify();
                }
            },
        ));
        self.look_page.search = Some(st.clone());
        st
    }

    // ---- sizes ---------------------------------------------------------------------------------

    fn sizes(
        &mut self,
        a: &Appearance,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut text = ui::seg(p);
        // A size between the choices (from an imported file) lights the nearest one.
        let near = TEXT_SIZES
            .iter()
            .copied()
            .min_by_key(|n| (i64::from(*n) - i64::from(a.text_size)).abs())
            .unwrap_or(a.text_size);
        for n in TEXT_SIZES {
            text =
                text.child(
                    ui::seg_item(
                        format!("set-text-{n}"),
                        format!("{n}\u{a0}%"),
                        near == n,
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit_appearance(cx, |a| a.text_size = n)
                    })),
                );
        }
        let mut density = ui::seg(p);
        for d in Density::ALL {
            let label = match d {
                Density::Compact => L("Compact", "Плотно"),
                Density::Normal => L("Normal", "Обычно"),
                Density::Comfortable => L("Roomy", "Просторно"),
            };
            density = density.child(
                ui::seg_item(format!("set-density-{d:?}"), label, a.density == d, p).on_click(
                    cx.listener(move |this, _, _, cx| this.edit_appearance(cx, |a| a.density = d)),
                ),
            );
        }
        let mut corners = ui::seg(p);
        for c in Corners::ALL {
            let label = match c {
                Corners::Rounded => L("Rounded", "Круглые"),
                Corners::Soft => L("Soft", "Мягкие"),
                Corners::Square => L("Square", "Прямые"),
            };
            corners = corners.child(
                ui::seg_item(format!("set-corners-{c:?}"), label, a.corners == c, p).on_click(
                    cx.listener(move |this, _, _, cx| this.edit_appearance(cx, |a| a.corners = c)),
                ),
            );
        }
        let mut motion = ui::seg(p);
        for m in MotionPref::ALL {
            let label = match m {
                MotionPref::System => L("As Windows", "Как в Windows"),
                MotionPref::Full => L("All", "Вся"),
                MotionPref::Reduced => L("Less", "Меньше"),
            };
            motion = motion.child(
                ui::seg_item(format!("set-motion-{m:?}"), label, a.motion == m, p).on_click(
                    cx.listener(move |this, _, _, cx| this.edit_appearance(cx, |a| a.motion = m)),
                ),
            );
        }
        let has_mica = crate::sys::windows_build() >= crate::app::MICA_BUILD;
        let mica_text = if has_mica {
            L(
                "Windows 11's backdrop shows a hint of the wallpaper's colour through the window.",
                "Фон Windows 11: сквозь окно чуть проступает цвет обоев.",
            )
        } else {
            L(
                "This version of Windows has no Mica; the window stays opaque.",
                "В этой версии Windows нет Mica — окно остаётся непрозрачным.",
            )
        };
        div()
            .flex()
            .flex_col()
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Text size", "Размер текста"),
                        Some((
                            L(
                                "Big figures grow less, so the tiles keep their room.",
                                "Крупные цифры растут меньше — плиткам хватает места.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(text),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Density", "Плотность"),
                        Some((
                            L(
                                "The height of the rows in the list and the table.",
                                "Высота строк в списке и таблице.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(density),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Corners", "Углы"),
                        Some((
                            L(
                                "Of cards, buttons, fields and menus.",
                                "У карточек, кнопок, полей и меню.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(corners),
            )
            .child(
                ui::row(p)
                    .child(ui::label(
                        L("Motion", "Анимация"),
                        Some((
                            L(
                                "«As Windows» follows «Show animations». «Less» keeps the fades and drops the movement.",
                                "«Как в Windows» — по настройке «Показывать анимацию». «Меньше» — без движения, только плавная смена.",
                            )
                            .into(),
                            p.text_3,
                        )),
                        p,
                    ))
                    .child(motion),
            )
            .child(ui::toggle_row(
                ui::check_label(
                    "set-smooth-scroll",
                    a.smooth_scroll,
                    L("Smooth scrolling", "Плавная прокрутка"),
                    // With less motion (the choice above, or Windows') the wheel steps at once
                    // whatever this says (app.rs, `sync_theme`).
                    Some(
                        if cx.reduce_motion() {
                            L(
                                "Not now: with less motion (above, or Windows' «Show animations» off) the wheel moves a step at once.",
                                "Сейчас не действует: при сокращённой анимации (выше или «Показывать анимацию» в Windows) колесо прокручивает сразу на шаг.",
                            )
                        } else {
                            L(
                                "The mouse wheel glides to its place instead of jumping a notch at a time.",
                                "Колесо мыши плавно доводит список до места, а не прыгает на щелчок.",
                            )
                        }
                        .into(),
                    ),
                    p,
                    window,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit_appearance(cx, |a| a.smooth_scroll = !a.smooth_scroll)
                })),
                p,
            ))
            .child(ui::toggle_row(
                ui::check_label(
                    "set-mica",
                    a.mica && has_mica,
                    L("Mica backdrop", "Фон Mica"),
                    Some(mica_text.into()),
                    p,
                    window,
                    cx,
                )
                .map(|d| {
                    if has_mica {
                        d.on_click(cx.listener(|this, _, _, cx| {
                            this.edit_appearance(cx, |a| a.mica = !a.mica)
                        }))
                    } else {
                        // Nothing to switch here: no pointer, no hover, quiet.
                        let line = p.line;
                        d.cursor_default()
                            .opacity(0.6)
                            .hover(move |s| s.border_color(line))
                            .active(move |s| s.border_color(line))
                    }
                }),
                p,
            ))
    }

    // ---- export and import ---------------------------------------------------------------------

    fn export_appearance(&mut self, cx: &mut Context<Self>) {
        let a = self.model.read(cx).prefs.appearance.clone();
        let dir = std::env::var_os("USERPROFILE")
            .map(|h| PathBuf::from(h).join("Documents"))
            .filter(|d| d.is_dir())
            .unwrap_or_else(std::env::temp_dir);
        let rx = cx.prompt_for_new_path(&dir, Some("bolttorrent-theme.json"));
        let model = self.model.clone();
        cx.spawn(async move |_: WeakEntity<Self>, cx: &mut AsyncApp| {
            let path = match rx.await {
                Ok(Ok(Some(path))) => path,
                Ok(Err(e)) => {
                    let what = L(
                        "Couldn't open the save dialog",
                        "Не удалось открыть сохранение",
                    );
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                    return;
                }
                _ => return,
            };
            let written = serde_json::to_string_pretty(&a)
                .map_err(anyhow::Error::from)
                .and_then(|text| std::fs::write(&path, text).map_err(anyhow::Error::from));
            model.update(cx, |m, cx| match written {
                Ok(()) => {
                    let text = match lang() {
                        Lang::En => format!("Appearance saved to {}", path.display()),
                        Lang::Ru => format!("Оформление сохранено в {}", path.display()),
                    };
                    m.toast(text, ToastTone::Info, None, None, cx);
                }
                Err(e) => m.failed(
                    L(
                        "Couldn't save the appearance",
                        "Не удалось сохранить оформление",
                    ),
                    &e,
                    cx,
                ),
            });
        })
        .detach();
    }

    fn import_appearance(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let model = self.model.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let path = match rx.await {
                Ok(Ok(Some(paths))) => match paths.into_iter().next() {
                    Some(p) => p,
                    None => return,
                },
                Ok(Err(e)) => {
                    let what = L(
                        "Couldn't open the file picker",
                        "Не удалось открыть выбор файла",
                    );
                    model.update(cx, |m, cx| m.failed(what, &e, cx));
                    return;
                }
                _ => return,
            };
            let read = std::fs::read_to_string(&path)
                .map_err(anyhow::Error::from)
                .and_then(|t| Appearance::from_json(&t).map_err(anyhow::Error::msg));
            match read {
                Ok(a) => {
                    let _ = this.update(cx, |this, _| {
                        this.look_page.picking = None;
                        this.look_page.hex_bad = false;
                    });
                    model.update(cx, |m, cx| {
                        m.set_appearance(a, cx);
                        m.toast(
                            L("Appearance loaded", "Оформление загружено"),
                            ToastTone::Info,
                            None,
                            None,
                            cx,
                        );
                    });
                }
                Err(e) => model.update(cx, |m, cx| {
                    m.failed(
                        L(
                            "Couldn't load the appearance",
                            "Не удалось загрузить оформление",
                        ),
                        &e,
                        cx,
                    )
                }),
            }
        })
        .detach();
    }
}

/// The family a slot shows now: the user's, or the default when it is not installed.
fn slot_font(slot: FontSlot) -> &'static str {
    match slot {
        FontSlot::Text => theme::font_text(),
        FontSlot::Display => theme::font_display(),
        FontSlot::Mono => theme::font_mono(),
    }
}

/// The quick choices of a slot, the installed ones: the family shown, and what is saved (none
/// for the default).
fn quick_fonts(slot: FontSlot, names: &'static [String]) -> Vec<(&'static str, Option<String>)> {
    let (default, choices): (&'static str, &[&[&str]]) = match slot {
        FontSlot::Text => (
            theme::INTER,
            &[
                &["Segoe UI Variable Text", "Segoe UI Variable"],
                &["Segoe UI"],
                &[theme::INTER_DISPLAY],
            ],
        ),
        FontSlot::Display => (
            theme::INTER_DISPLAY,
            &[
                &[theme::INTER],
                &["Segoe UI Variable Display", "Segoe UI Variable"],
                &["Segoe UI"],
            ],
        ),
        FontSlot::Mono => (
            theme::default_mono(),
            &[
                &["Cascadia Mono"],
                &["Cascadia Code"],
                &["Consolas"],
                &["Courier New"],
            ],
        ),
    };
    let mut out = vec![(default, None)];
    for c in choices {
        if let Some(f) = theme::first_font(names, c)
            && !f.eq_ignore_ascii_case(default)
        {
            out.push((f, Some(f.to_owned())));
        }
    }
    out
}

/// The height of the «on screen» pill.
const PILL_H: f32 = 16.;

/// «сейчас»: the mode on screen.
fn now_pill(p: &Palette) -> Div {
    div()
        .ml(px(2.))
        .px(px(7.))
        .h(px(PILL_H))
        .rounded_full()
        .bg(p.k.opacity(0.16))
        .flex()
        .items_center()
        .text_size(theme::fs(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if p.dark { p.k } else { p.text })
        .child(L("on screen", "на экране"))
}
