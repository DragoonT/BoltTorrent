//! I2P for Intake in Settings → Network (qBittorrent 5.3: Connection → I2P and the Advanced
//! I2P options): the switch, the SAM bridge, mixed mode, I2P PEX, the tunnels, and what the
//! SAM session is doing with our `.b32.i2p` address. The values come from `Backend::i2p` when
//! the section opens and go back with `set_i2p`.

use std::collections::HashMap;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    AppContext as _, AsyncApp, ClipboardItem, Context, Div, Entity, Focusable as _, Hsla,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Subscription,
    WeakEntity, Window, div,
};

use super::{SettingsView, Turns, newest, tr, ui};
use crate::{
    api::{I2pSettings, I2pView},
    i18n::L,
    theme::Palette,
    views::dialogs::{Btn, Size, btn},
};

/// The boxes of the I2P block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum I2pBox {
    Host,
    Port,
    InQty,
    OutQty,
    InLen,
    OutLen,
    InVar,
    OutVar,
}

/// What the block keeps between frames.
#[derive(Default)]
pub(super) struct I2pPage {
    view: Option<I2pView>,
    gen_: u64,
    boxes: HashMap<I2pBox, Entity<InputState>>,
    synced: HashMap<I2pBox, String>,
    errors: HashMap<I2pBox, String>,
    subs: Vec<Subscription>,
    pub(super) turns: Turns<I2pSettings>,
    /// The settings couldn't be read (the block would stay empty for good).
    failed: bool,
}

impl I2pPage {
    /// The section opens again: the boxes show the saved values again, without errors.
    pub(super) fn forget(&mut self) {
        self.synced.clear();
        self.errors.clear();
    }
}

fn box_value(b: I2pBox, s: &I2pSettings) -> String {
    match b {
        I2pBox::Host => s.sam_host.clone(),
        I2pBox::Port => s.sam_port.to_string(),
        I2pBox::InQty => s.inbound_quantity.to_string(),
        I2pBox::OutQty => s.outbound_quantity.to_string(),
        I2pBox::InLen => s.inbound_length.to_string(),
        I2pBox::OutLen => s.outbound_length.to_string(),
        I2pBox::InVar => s.inbound_length_variance.to_string(),
        I2pBox::OutVar => s.outbound_length_variance.to_string(),
    }
}

/// A whole number from `lo` to `hi`, or the error in the reader's words.
fn number(t: &str, lo: i32, hi: i32) -> Result<i32, String> {
    match t.trim().replace('−', "-").parse::<i32>() {
        Ok(n) if (lo..=hi).contains(&n) => Ok(n),
        _ => Err(tr(
            format!("A whole number from {lo} to {hi}"),
            format!("Нужно целое число от {lo} до {hi}"),
        )),
    }
}

/// Checks a box's text and writes it into `s`.
fn apply_box(b: I2pBox, t: &str, s: &mut I2pSettings) -> Result<(), String> {
    use bolttorrent_core::i2p::{LENGTH, QUANTITY, VARIANCE};
    let t = t.trim();
    let q = || number(t, QUANTITY.0.into(), QUANTITY.1.into()).map(|n| n as u8);
    let l = || number(t, LENGTH.0.into(), LENGTH.1.into()).map(|n| n as u8);
    let v = || number(t, VARIANCE.0.into(), VARIANCE.1.into()).map(|n| n as i8);
    match b {
        I2pBox::Host => {
            if t.is_empty() || t.contains(char::is_whitespace) || t.contains(['/', '?', '#']) {
                return Err(L(
                    "An address or a computer name, like 127.0.0.1",
                    "Нужен адрес или имя компьютера, например 127.0.0.1",
                )
                .to_owned());
            }
            s.sam_host = t.to_owned();
        }
        I2pBox::Port => s.sam_port = number(t, 1, 65535)? as u16,
        I2pBox::InQty => s.inbound_quantity = q()?,
        I2pBox::OutQty => s.outbound_quantity = q()?,
        I2pBox::InLen => s.inbound_length = l()?,
        I2pBox::OutLen => s.outbound_length = l()?,
        I2pBox::InVar => s.inbound_length_variance = v()?,
        I2pBox::OutVar => s.outbound_length_variance = v()?,
    }
    Ok(())
}

impl SettingsView {
    /// Reads the I2P settings and state (when Network opens, and after a change).
    pub(super) fn load_i2p(&mut self, cx: &mut Context<Self>) {
        self.i2p.gen_ += 1;
        let gen_ = self.i2p.gen_;
        let call = self.model.read(cx).backend().i2p();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let got = call.await;
            let _ = this.update(cx, |this, cx| {
                if this.i2p.gen_ == gen_ {
                    match got {
                        Ok(v) => {
                            this.i2p.view = Some(v);
                            this.i2p.failed = false;
                        }
                        Err(_) => this.i2p.failed = this.i2p.view.is_none(),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn save_i2p(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut I2pSettings)) {
        let Some(view) = &self.i2p.view else { return };
        let mut next = view.settings.clone();
        edit(&mut next);
        if next == view.settings {
            return;
        }
        if let Some(v) = self.i2p.view.as_mut() {
            v.settings = next.clone();
        }
        // One save at a time (each may restart the session), and a reading on its way would
        // show the old value. While Network is open its state is read again every few seconds
        // (`poll_status`): the SAM session comes up a while after the restart.
        self.i2p.gen_ += 1;
        if let Some(next) = self.i2p.turns.ask(next, newest) {
            self.send_i2p(next, cx);
        }
        cx.notify();
    }

    fn send_i2p(&mut self, next: I2pSettings, cx: &mut Context<Self>) {
        let task = self.model.update(cx, |m, cx| {
            let call = m.backend().set_i2p(next);
            m.act(
                L(
                    "Couldn't save the I2P settings",
                    "Не удалось сохранить настройки I2P",
                ),
                call,
                cx,
            )
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            task.await;
            let _ = this.update(cx, |this, cx| match this.i2p.turns.done() {
                Some(next) => this.send_i2p(next, cx),
                None => this.load_i2p(cx),
            });
        })
        .detach();
    }

    fn i2p_box(
        &mut self,
        b: I2pBox,
        value: String,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if !self.i2p.boxes.contains_key(&b) {
            let placeholder = placeholder.to_owned();
            let state = cx.new(|cx| InputState::new(window, cx));
            state.update(cx, |s, cx| s.set_placeholder(placeholder, window, cx));
            self.i2p.subs.push(cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &InputEvent, _, cx| match ev {
                    InputEvent::Blur | InputEvent::PressEnter { .. } => this.commit_i2p(b, cx),
                    InputEvent::Change => {
                        if this.i2p.errors.contains_key(&b) {
                            let t = this.i2p_text(b, cx);
                            if apply_box(b, &t, &mut I2pSettings::default()).is_ok() {
                                this.i2p.errors.remove(&b);
                            }
                        }
                        cx.notify();
                    }
                    InputEvent::Focus => {}
                },
            ));
            self.i2p.boxes.insert(b, state);
        }
        let state = self.i2p.boxes[&b].clone();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        if !focused && self.i2p.synced.get(&b) != Some(&value) {
            state.update(cx, |s, cx| s.set_value(value.clone(), window, cx));
            self.i2p.synced.insert(b, value);
            self.i2p.errors.remove(&b);
        }
        state
    }

    fn i2p_text(&self, b: I2pBox, cx: &Context<Self>) -> String {
        self.i2p
            .boxes
            .get(&b)
            .map(|s| s.read(cx).value().to_string())
            .unwrap_or_default()
    }

    fn commit_i2p(&mut self, b: I2pBox, cx: &mut Context<Self>) {
        let Some(view) = &self.i2p.view else { return };
        let t = self.i2p_text(b, cx);
        let mut next = view.settings.clone();
        match apply_box(b, &t, &mut next) {
            Err(e) => {
                self.i2p.errors.insert(b, e);
                cx.notify();
            }
            Ok(()) => {
                self.i2p.errors.remove(&b);
                self.save_i2p(cx, move |s| *s = next);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn i2p_toggle(
        &mut self,
        id: &'static str,
        on: bool,
        title: &str,
        hint: &str,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
        flip: fn(&mut I2pSettings),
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
            .on_click(cx.listener(move |this, _, _, cx| this.save_i2p(cx, flip))),
            p,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn i2p_row(
        &mut self,
        b: I2pBox,
        title: &str,
        hint: String,
        placeholder: &str,
        width: f32,
        s: &I2pSettings,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = self.i2p_box(b, box_value(b, s), placeholder, window, cx);
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.i2p.errors.get(&b).cloned();
        let line: (SharedString, Hsla) = match &error {
            Some(e) => (e.clone().into(), p.red),
            None => (hint.into(), p.text_3),
        };
        ui::row(p)
            .child(ui::label(title.to_owned(), Some(line), p))
            .child(ui::input_box(
                &state,
                focused,
                error.is_some(),
                true,
                Some(width),
                32.,
                p,
            ))
    }

    /// Network page, at the end: I2P for Intake.
    pub(super) fn i2p_block(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(view) = self.i2p.view.clone() else {
            if self.i2p.failed {
                return div().child(self.read_failed(
                    "set-i2p-retry",
                    L(
                        "Couldn't read the I2P settings.",
                        "Не удалось прочитать настройки I2P.",
                    ),
                    p,
                    cx,
                    |this, cx| this.load_i2p(cx),
                ));
            }
            return div();
        };
        let (s, st) = (&view.settings, &view.state);

        let enable = self.i2p_toggle(
            "set-i2p-on",
            s.enabled,
            L("Enable I2P (experimental)", "Включить I2P (экспериментально)"),
            L(
                "Downloads find peers in the I2P network through an I2P router (i2pd, or Java I2P with SAM turned on). Air never uses I2P.",
                "Загрузки находят пиров в сети I2P через маршрутизатор I2P (i2pd или Java I2P с включённым SAM). Эфир I2P не использует.",
            ),
            p,
            window,
            cx,
            |s| s.enabled = !s.enabled,
        );

        let (state_text, state_color) = if !s.enabled {
            (L("Off.", "Выключено.").to_owned(), p.text_3)
        } else if st.connected {
            let addr = st.b32.clone().unwrap_or_default();
            let ver = st.version.clone().unwrap_or_else(|| "3".to_owned());
            (
                tr(
                    format!("Connected (SAM {ver}). Your address: {addr}"),
                    format!("Подключено (SAM {ver}). Ваш адрес: {addr}"),
                ),
                p.green,
            )
        } else if let Some(e) = &st.error {
            (
                tr(
                    format!("Not connected: {e}. Check that the I2P router runs and SAM is on."),
                    format!(
                        "Нет связи: {e}. Проверьте, что маршрутизатор I2P запущен и SAM включён."
                    ),
                ),
                p.amber,
            )
        } else {
            (
                L(
                    "Connecting to the router…",
                    "Подключаемся к маршрутизатору…",
                )
                .to_owned(),
                p.text_3,
            )
        };
        let mut status = ui::row(p).child(ui::label(
            L("I2P router", "Маршрутизатор I2P"),
            Some((state_text.into(), state_color)),
            p,
        ));
        if s.enabled
            && st.connected
            && let Some(addr) = st.b32.clone()
        {
            status = status.child(
                btn(
                    "set-i2p-copy",
                    Btn::Ghost,
                    Size::Sm,
                    None,
                    L("Copy address", "Копировать адрес"),
                    false,
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(addr.clone()));
                    let said = tr(format!("Copied {addr}"), format!("Скопировано: {addr}"));
                    this.model.update(cx, |m, cx| {
                        m.toast(said, crate::model::ToastTone::Info, None, None, cx)
                    });
                })),
            );
        }

        let host = self.i2p_row(
            I2pBox::Host,
            L("SAM host", "Адрес SAM"),
            L(
                "The computer with the I2P router; usually this one, 127.0.0.1.",
                "Компьютер с маршрутизатором I2P; обычно этот же, 127.0.0.1.",
            )
            .to_owned(),
            "127.0.0.1",
            180.,
            s,
            p,
            window,
            cx,
        );
        let port = self.i2p_row(
            I2pBox::Port,
            L("SAM port", "Порт SAM"),
            L("7656 by default.", "По умолчанию 7656.").to_owned(),
            "7656",
            96.,
            s,
            p,
            window,
            cx,
        );
        let mixed = self.i2p_toggle(
            "set-i2p-mixed",
            s.mixed_mode,
            L("Mixed mode", "Смешанный режим"),
            L(
                "I2P and ordinary peers for every download. Off: a download whose trackers are all .i2p uses only I2P, the others never use it.",
                "I2P и обычные пиры для всех загрузок. Если выключить, загрузка только с трекерами .i2p идёт лишь через I2P, остальные его не используют.",
            ),
            p,
            window,
            cx,
            |s| s.mixed_mode = !s.mixed_mode,
        );
        let pex = self.i2p_toggle(
            "set-i2p-pex",
            s.pex,
            L("I2P peer exchange", "Обмен пирами в I2P"),
            L(
                "Learn of I2P peers from the I2P peers you are connected to.",
                "Узнавать о пирах I2P от подключённых пиров I2P.",
            ),
            p,
            window,
            cx,
            |s| s.pex = !s.pex,
        );

        let quantity_hint = L(
            "From 1 to 16. More tunnels are steadier and take more traffic.",
            "От 1 до 16. Больше туннелей — стабильнее, но больше трафика.",
        );
        let length_hint = L(
            "Hops, from 0 to 7. Longer is more anonymous and slower.",
            "Узлов, от 0 до 7. Длиннее — анонимнее, но медленнее.",
        );
        let variance_hint = L(
            "From −7 to 7: up to that many hops are added to the length at random (taken away when negative).",
            "От −7 до 7: к длине случайно добавляется до стольких узлов (при минусе — убирается).",
        );
        let rows = [
            (
                I2pBox::InQty,
                L("Inbound tunnels", "Входящих туннелей"),
                quantity_hint,
                "3",
            ),
            (
                I2pBox::OutQty,
                L("Outbound tunnels", "Исходящих туннелей"),
                quantity_hint,
                "3",
            ),
            (
                I2pBox::InLen,
                L("Inbound tunnel length", "Длина входящих туннелей"),
                length_hint,
                "3",
            ),
            (
                I2pBox::OutLen,
                L("Outbound tunnel length", "Длина исходящих туннелей"),
                length_hint,
                "3",
            ),
            (
                I2pBox::InVar,
                L("Inbound length variance", "Разброс длины входящих"),
                variance_hint,
                "0",
            ),
            (
                I2pBox::OutVar,
                L("Outbound length variance", "Разброс длины исходящих"),
                variance_hint,
                "0",
            ),
        ];
        let mut tunnels = div().flex().flex_col();
        for (b, title, hint, placeholder) in rows {
            tunnels = tunnels.child(self.i2p_row(
                b,
                title,
                hint.to_owned(),
                placeholder,
                96.,
                s,
                p,
                window,
                cx,
            ));
        }

        div()
            .flex()
            .flex_col()
            .child(ui::sub(L("Intake · I2P", "Приёмная · I2P"), false, p))
            .child(enable)
            .child(status)
            .child(host)
            .child(port)
            .child(mixed)
            .child(pex)
            .child(ui::sub(
                L("Intake · I2P tunnels", "Приёмная · туннели I2P"),
                false,
                p,
            ))
            .child(tunnels)
            .child(ui::cs(
                L(
                    "Only for Intake. While I2P is on (or being turned on or off), a change restarts the download session; downloads go on where they were. Your I2P address stays the same: its key is kept in the data folder.",
                    "Только для Приёмной. Пока I2P включён (и когда его включают или выключают), изменение перезапускает сессию загрузок, загрузки продолжатся с того же места. Ваш адрес I2P не меняется: его ключ хранится в папке данных.",
                ),
                false,
                p,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_check_what_is_typed() {
        let mut s = I2pSettings::default();
        apply_box(I2pBox::Port, " 7657 ", &mut s).unwrap();
        assert_eq!(s.sam_port, 7657);
        assert!(apply_box(I2pBox::Port, "0", &mut s).is_err());
        assert!(apply_box(I2pBox::Host, "", &mut s).is_err());
        assert!(apply_box(I2pBox::Host, "http://x/", &mut s).is_err());
        apply_box(I2pBox::Host, "router.lan", &mut s).unwrap();
        assert!(apply_box(I2pBox::InQty, "0", &mut s).is_err());
        apply_box(I2pBox::OutQty, "16", &mut s).unwrap();
        assert!(apply_box(I2pBox::InLen, "8", &mut s).is_err());
        apply_box(I2pBox::OutLen, "0", &mut s).unwrap();
        apply_box(I2pBox::InVar, "−3", &mut s).unwrap();
        assert_eq!(s.inbound_length_variance, -3);
        assert!(apply_box(I2pBox::OutVar, "8", &mut s).is_err());
        s.validate().unwrap();
    }
}
