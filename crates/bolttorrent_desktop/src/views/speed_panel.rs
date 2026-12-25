//! The speed menu as sliders (`views::speed_menu` is the same as a list, and keeps either on
//! screen): Quiet mode as a switch, a slider for the download and one for the upload with the
//! speeds of «Edit speeds…» as notches, each with its number, which can be typed, and what holds
//! the speed when it is not the user's own limit. It stays open while one tries: a limit holds
//! once the slider is let go, and «Back to…» brings the one there was when the panel opened.
//!
//! The keys: ↑ ↓ between the lines, ← → by a notch, a digit begins the number, Enter does what a
//! press does, Ctrl+Z goes back, Esc closes.

use gpui_kit::component::input::{Escape, Input, InputEvent, InputState};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, DismissEvent, Div, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};

use crate::{
    api::{EngineSettings, SpeedMode},
    app::{BringBack, CloseTop},
    format::speed,
    i18n::{L, Lf},
    model::{AppModel, SettingsSection, SpeedList},
    theme::{self, Palette, Words as _},
    views::{
        dialogs::{field_err, input_frame},
        list::{MENU, MenuBack, MenuClose, MenuInto, MenuNext, MenuPick, MenuPrev},
        settings::ui::switch_at,
        speed_menu::{self, Again, edit_label, kib, quiet_limits, settings_label, typed},
        speed_slider::{Slid, SpeedSlider},
    },
};

/// From a line's edge to what is in it, and how long the sliders are.
const SIDE: f32 = 10.;
const LINE_W: f32 = 312.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Quiet,
    Down,
    Up,
    List,
    Edit,
    Settings,
}

impl Spot {
    const ALL: [Spot; 6] = [Spot::Quiet, Spot::Down, Spot::Up, Spot::List, Spot::Edit, Spot::Settings];

    /// Which slider it is.
    fn way(self) -> Option<bool> {
        match self {
            Spot::Down => Some(false),
            Spot::Up => Some(true),
            _ => None,
        }
    }
}

/// What held one way when the panel opened, once it was changed in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Was {
    limit: Option<u32>,
    /// Quiet mode held it, and ended with the change.
    quiet: bool,
}

struct Typing {
    up: bool,
    input: Entity<InputState>,
    /// What is wrong, and with which text.
    error: Option<(String, String)>,
    _sub: Subscription,
}

pub struct SpeedPanel {
    model: Entity<AppModel>,
    focus: FocusHandle,
    again: Again,
    /// The download's and the upload's.
    sliders: [Entity<SpeedSlider>; 2],
    /// The line the keys are on.
    at: Option<Spot>,
    typing: Option<Typing>,
    was: [Option<Was>; 2],
    /// Which of the two was changed last.
    last: Option<bool>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<DismissEvent> for SpeedPanel {}

impl Focusable for SpeedPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// How long the sliders are, in the user's text size.
fn line_w() -> f32 {
    LINE_W * theme::fs(13.).as_f32() / 13.
}

/// Quiet mode holds this way now.
fn quiets(s: &EngineSettings, up: bool) -> bool {
    s.speed_mode == SpeedMode::Quiet && (up || s.alt.down_kib.is_some())
}

/// The limit that holds this way now, whoever set it.
fn holds(s: &EngineSettings, up: bool) -> Option<u32> {
    let (u, d) = s.limits_now();
    if up { u } else { d }
}

/// What is said under a slider: how fast it is now and, while the hand is on a limit, how much of
/// that it would take off.
fn said(bps: u64, limit: Option<u32>, moves: bool) -> (String, bool) {
    if bps == 0 {
        return (L("nothing goes now", "сейчас ничего не идёт").to_owned(), false);
    }
    let over = limit.map_or(0, |k| bps.saturating_sub(u64::from(k) * 1024));
    if moves && over > 0 {
        return (
            Lf!("now {speed}, {over} of it over the limit", "сейчас {speed}, из них {over} сверх предела", speed = speed(bps), over = speed(over)),
            true,
        );
    }
    (Lf!("now {speed}", "сейчас {speed}", speed = speed(bps)), false)
}

fn limit_text(k: Option<u32>) -> String {
    k.map_or_else(|| L("No limit", "Без предела").to_owned(), kib)
}

/// The schedule's hours are on and hold other speeds than the user's own.
fn schedule_text(s: &EngineSettings) -> Option<String> {
    let now = s.schedule_now.as_ref()?;
    Some(match &now.until {
        Some(t) => Lf!("Until {t} the limits are the schedule's", "До\u{a0}{t} действуют пределы расписания"),
        None => L("Today the limits are the schedule's", "Сегодня действуют пределы расписания").to_owned(),
    })
}

impl SpeedPanel {
    pub fn new(model: Entity<AppModel>, again: Again, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let line = line_w();
        let sliders = ["speed-down", "speed-up"].map(|name| cx.new(|_| SpeedSlider::new(name, line)));
        let mut subs = vec![cx.observe(&model, |this, _, cx| this.follow(cx))];
        for (i, s) in sliders.iter().enumerate() {
            subs.push(cx.subscribe(s, move |this, _, e: &Slid, cx| match e {
                Slid::Moves => cx.notify(),
                Slid::Set(k) => this.set(i == 1, *k, cx),
            }));
        }
        let mut this = SpeedPanel {
            model,
            focus: cx.focus_handle(),
            again,
            sliders,
            at: None,
            typing: None,
            was: [None; 2],
            last: None,
            _subs: subs,
        };
        this.follow(cx);
        this
    }

    /// The sliders show what there is.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let m = self.model.read(cx);
        let Some(s) = m.engine_now() else { return };
        let own = speed_menu::lists(m);
        let live = m.snap.as_ref().map_or([0; 2], |s| [s.down_bps, s.up_bps]);
        for (up, steps) in [(false, &own.down), (true, &own.up)] {
            let i = usize::from(up);
            self.sliders[i].update(cx, |sl, cx| {
                sl.set_width(line_w(), cx);
                sl.set(steps, holds(&s, up), quiets(&s, up), live[i], cx)
            });
        }
        cx.notify();
    }

    /// A limit that was let go of, or typed.
    fn set(&mut self, up: bool, k: Option<u32>, cx: &mut Context<Self>) {
        let Some(s) = self.model.read(cx).engine_now() else { return };
        let was = Was { limit: if up { s.upload_limit_kib } else { s.download_limit_kib }, quiet: quiets(&s, up) };
        if was == (Was { limit: k, quiet: false }) {
            return;
        }
        let i = usize::from(up);
        self.was[i].get_or_insert(was);
        if self.was[i] == Some(Was { limit: k, quiet: false }) {
            // Back by hand to where it was.
            self.was[i] = None;
        }
        self.last = Some(up);
        self.model.update(cx, |m, cx| m.set_speed_limit(up, k, cx));
        self.follow(cx);
    }

    /// To what held this way when the panel opened.
    fn back(&mut self, up: bool, cx: &mut Context<Self>) {
        let Some(was) = self.was[usize::from(up)].take() else { return };
        self.sliders[usize::from(up)].update(cx, |s, cx| s.forget(cx));
        self.model.update(cx, |m, cx| {
            let Some(s) = m.engine_now() else { return };
            let (u, d) = if up { (was.limit, s.download_limit_kib) } else { (s.upload_limit_kib, was.limit) };
            m.put_speed_limits(u, d, was.quiet.then_some(SpeedMode::Quiet), cx);
        });
        self.follow(cx);
    }

    // ---- the number ------------------------------------------------------------------------------

    /// The number becomes a box; `first`: the key that began it.
    fn write(&mut self, up: bool, first: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let limit = self.sliders[usize::from(up)].read(cx).limit();
        let text = first.clone().unwrap_or_else(|| limit.map(kib).unwrap_or_default());
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(L("No limit", "Без предела"))
                .default_value(text)
        });
        let _sub = cx.subscribe_in(&input, window, move |this, input, e: &InputEvent, window, cx| match e {
            InputEvent::Change => {
                let text = input.read(cx).value().to_string();
                if let Some(t) = &mut this.typing
                    && t.error.as_ref().is_some_and(|(_, of)| *of != text)
                {
                    t.error = None;
                    cx.notify();
                }
            }
            InputEvent::PressEnter { .. } => {
                if this.take_typed(cx) {
                    window.focus(&this.focus, cx);
                }
            }
            // A press elsewhere takes it too, if it is a speed.
            InputEvent::Blur => {
                this.take_typed(cx);
                this.typing = None;
                cx.notify();
            }
            _ => {}
        });
        input.update(cx, |s, cx| {
            let end = s.value().len();
            s.focus(window, cx);
            s.set_selected_range(if first.is_some() { end } else { 0 }..end, cx);
        });
        self.at = Some(if up { Spot::Up } else { Spot::Down });
        self.typing = Some(Typing { up, input, error: None, _sub });
        cx.notify();
    }

    /// The speed in the box holds; false: it is none, and the box says why.
    fn take_typed(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(t) = &mut self.typing else { return true };
        let text = t.input.read(cx).value().trim().to_owned();
        let k = if text.is_empty() {
            Ok(None)
        } else {
            typed(&text).map(Some)
        };
        cx.notify();
        match k {
            Ok(k) => {
                let up = t.up;
                self.typing = None;
                self.sliders[usize::from(up)].update(cx, |s, cx| s.forget(cx));
                // As it stood: a limit of the file may be finer than its words.
                let now = self.sliders[usize::from(up)].read(cx).limit();
                if now.map(kib) != k.map(kib) {
                    self.set(up, k, cx);
                }
                true
            }
            Err(why) => {
                t.error = Some((why, text));
                false
            }
        }
    }

    // ---- the keys --------------------------------------------------------------------------------

    fn stand(&mut self, at: Option<Spot>, cx: &mut Context<Self>) {
        if self.at == at {
            return;
        }
        self.at = at;
        for up in [false, true] {
            let on = at.and_then(Spot::way) == Some(up);
            self.sliders[usize::from(up)].update(cx, |s, cx| s.light(on, cx));
        }
        cx.notify();
    }

    fn walk(&mut self, by: i32, cx: &mut Context<Self>) {
        let n = Spot::ALL.len() as i32;
        let now = self.at.and_then(|s| Spot::ALL.iter().position(|x| *x == s));
        let to = now.map_or(if by > 0 { 0 } else { n - 1 }, |i| (i as i32 + by).rem_euclid(n));
        self.stand(Some(Spot::ALL[to as usize]), cx);
    }

    fn slide(&mut self, by: i32, cx: &mut Context<Self>) {
        if let Some(up) = self.at.and_then(Spot::way) {
            self.sliders[usize::from(up)].update(cx, |s, cx| s.step(by, cx));
        }
    }

    fn pick(&mut self, at: Spot, window: &mut Window, cx: &mut Context<Self>) {
        match at {
            Spot::Quiet => {
                self.was = [None; 2];
                self.model.update(cx, |m, cx| m.toggle_quiet(cx));
            }
            Spot::Down | Spot::Up => self.write(at == Spot::Up, None, window, cx),
            Spot::List => {
                self.model.update(cx, |m, cx| m.set_speed_list(true, cx));
                (self.again.clone())(window, cx);
            }
            // The panel goes first: a dialog takes the focus for itself.
            Spot::Edit | Spot::Settings => {
                self.leave(cx);
                let model = self.model.clone();
                window.defer(cx, move |_, cx| {
                    model.update(cx, |m, cx| match at {
                        Spot::Edit => m.edit_speeds(SpeedList::Down, cx),
                        _ => m.open_settings(true, Some(SettingsSection::Speed), cx),
                    });
                });
            }
        }
    }

    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.typing.is_some() {
            return;
        }
        let Some(up) = self.at.and_then(Spot::way) else { return };
        let k = &e.keystroke;
        let digit = k.key_char.as_ref().filter(|c| c.chars().all(|c| c.is_ascii_digit()) && !c.is_empty());
        let end = match k.key.as_str() {
            "home" => -1000,
            "end" => 1000,
            _ => 0,
        };
        if let Some(d) = digit {
            self.write(up, Some(d.clone()), window, cx);
        } else if end != 0 {
            self.slide(end, cx);
        } else {
            return;
        }
        cx.stop_propagation();
    }

    // ---- drawing ---------------------------------------------------------------------------------

    fn quiet(&self, s: &EngineSettings, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let on = s.speed_mode == SpeedMode::Quiet;
        self.line("speed-quiet", Spot::Quiet, p, cx)
            .py(px(8.))
            .child(theme::svg_icon_inherit("feather", 16.).text_color(if on { p.amber } else { p.text_2 }))
            .child(
                div()
                    .rest()
                    .col()
                    .child(L("Quiet mode", "Тихий режим"))
                    .child(div().text(12., 17.).text_color(p.text_3).truncate().child(quiet_limits(s))),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(theme::fs(11.))
                    .text_color(p.text_3)
                    .child(crate::keys::shown("Ctrl+Shift+Q")),
            )
            .child(switch_at("speed-quiet", on, p, window, cx))
            .into_any_element()
    }

    /// A line that is pressed as a line of a menu is.
    fn line(&self, id: &'static str, at: Spot, p: &Palette, cx: &mut Context<Self>) -> gpui_kit::Stateful<Div> {
        let (hover, press) = (p.raise_2, p.raise_3);
        div()
            .named(id)
            .w_full()
            .row(10.)
            .px(px(SIDE))
            .min_h(theme::menu_line(p))
            .rounded(theme::r(5.))
            .cursor_default()
            .when(self.at == Some(at), |d| d.bg(hover))
            .active(move |s| s.bg(press))
            // One light: the pointer takes it from the keys.
            .on_mouse_move(cx.listener(move |this, _, _, cx| this.stand(Some(at), cx)))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                if !on && this.at == Some(at) {
                    this.stand(None, cx);
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| this.pick(at, window, cx)))
    }

    fn way(&self, up: bool, s: &EngineSettings, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let i = usize::from(up);
        let (limit, moves) = {
            let s = self.sliders[i].read(cx);
            (s.limit(), s.moves())
        };
        let live = self.model.read(cx).snap.as_ref().map_or(0, |s| if up { s.up_bps } else { s.down_bps });
        let (now, over) = said(live, limit, moves);
        let quiet = quiets(s, up) && !moves;
        let typing = self.typing.as_ref().filter(|t| t.up == up);
        let (hover, name) = (p.raise_2, if up { "speed-up-number" } else { "speed-down-number" });
        let number: AnyElement = match typing {
            Some(t) => input_frame(true, t.error.is_some(), p)
                .debug_selector(move || name.into())
                .rounded(theme::r(6.))
                .w(theme::fs(128.))
                .h(theme::ctl(26.))
                .px(px(8.))
                .row(0.)
                .on_action(cx.listener(|this, _: &Escape, window, cx| {
                    // Out of the box, the panel stays; nothing of it is taken.
                    this.typing = None;
                    window.focus(&this.focus, cx);
                    cx.notify();
                }))
                .child(
                    Input::new(&t.input)
                        .appearance(false)
                        .bordered(false)
                        .h(theme::ctl(24.))
                        .px_0()
                        .text_size(theme::fs(13.)),
                )
                .into_any_element(),
            None => div()
                .named(name)
                .h(theme::ctl(26.))
                .px(px(8.))
                .mr(px(-8.))
                .row(6.)
                .rounded(theme::r(6.))
                .cursor_text()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if limit.is_some() { p.amber } else { p.text })
                .hover(move |s| s.bg(hover))
                .tooltip(crate::views::tip::tip(L("Press to type a speed", "Нажмите, чтобы ввести скорость")))
                .on_click(cx.listener(move |this, _, window, cx| this.write(up, None, window, cx)))
                .child(limit_text(limit))
                .into_any_element(),
        };
        let back = self.was[i].map(|w| {
            let name = if up { "speed-up-back" } else { "speed-down-back" };
            let to = if w.quiet { L("Quiet mode", "Тихий режим").to_owned() } else { limit_text(w.limit) };
            div()
                .named(name)
                .flex_shrink_0()
                .row(4.)
                .px(px(6.))
                .mr(px(-6.))
                .rounded(theme::r(5.))
                .text_color(p.text_2)
                .hover({
                    let text = p.text;
                    move |s| s.bg(hover).text_color(text)
                })
                .cursor_pointer()
                .tooltip(crate::views::tip::tip(format!("{} ({})", L("Back to what it was", "Вернуть, как было"), crate::keys::shown("Ctrl+Z"))))
                .on_click(cx.listener(move |this, _, _, cx| this.back(up, cx)))
                .child(theme::svg_icon_inherit("undo-2", 12.))
                .child(div().whitespace_nowrap().child(to))
        });
        div()
            .col()
            .px(px(SIDE))
            .pt(px(8.))
            .pb(px(10.))
            .child(
                div()
                    .row(10.)
                    .child(theme::svg_icon_inherit(if up { "arrow-up" } else { "arrow-down" }, 16.).text_color(p.text_2))
                    .child(
                        div()
                            .rest()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(if up { L("Upload", "Отдача") } else { L("Download", "Приём") }),
                    )
                    .child(number),
            )
            .children(typing.and_then(|t| t.error.as_ref()).map(|(why, _)| field_err(why.clone(), p)))
            .child(div().mt(px(4.)).ml(px(-SpeedSlider::AIR)).child(self.sliders[i].clone()))
            .child(
                div()
                    .row(8.)
                    .mt(px(4.))
                    .min_h(theme::fs(20.))
                    .text(12., 18.)
                    .text_color(if over { p.amber } else { p.text_3 })
                    .child(div().rest().truncate().child(if quiet {
                        Lf!("{now} · held by Quiet mode", "{now} · держит Тихий режим")
                    } else {
                        now
                    }))
                    .children(back),
            )
            .into_any_element()
    }

    fn foot(&self, id: &'static str, icon: &'static str, label: &'static str, at: Spot, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        self.line(id, at, p, cx)
            .child(theme::svg_icon_inherit(icon, 16.).text_color(p.text_2))
            .child(div().rest().truncate().child(SharedString::from(label)))
            .into_any_element()
    }
}

impl Render for SpeedPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let Some(s) = self.model.read(cx).engine_now() else { return div().into_any_element() };
        let rule = || div().h(px(1.)).mx(px(6.)).my(px(4.)).bg(p.line);
        let line = line_w();
        let typing = self.typing.is_some();
        div()
            .named("speed-panel")
            .track_focus(&self.focus)
            .key_context(if typing { "SpeedTyping" } else { MENU })
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.leave(cx)))
            .on_action(cx.listener(|this, _: &MenuPrev, _, cx| this.walk(-1, cx)))
            .on_action(cx.listener(|this, _: &MenuNext, _, cx| this.walk(1, cx)))
            .on_action(cx.listener(|this, _: &MenuInto, _, cx| this.slide(1, cx)))
            .on_action(cx.listener(|this, _: &MenuBack, _, cx| this.slide(-1, cx)))
            .on_action(cx.listener(|this, _: &MenuPick, window, cx| {
                if let Some(at) = this.at {
                    this.pick(at, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MenuClose, _, cx| this.escape(cx)))
            .on_action(cx.listener(|this, _: &CloseTop, _, cx| this.escape(cx)))
            .on_action(cx.listener(|this, _: &BringBack, _, cx| {
                if let Some(up) = this.last {
                    this.back(up, cx);
                }
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| this.key(e, window, cx)))
            .w(px(line + 2. * SIDE + 10.))
            .p(px(4.))
            .col()
            .bg(p.menu)
            .border_1()
            .border_color(p.line_2)
            .rounded(theme::r(8.))
            .shadow(p.shadow_sm())
            .text(13., 18.)
            .text_color(p.text)
            .child(self.quiet(&s, &p, window, cx))
            .children(schedule_text(&s).map(|t| {
                div()
                    .row(10.)
                    .px(px(SIDE))
                    .pb(px(6.))
                    .text(12., 17.)
                    .text_color(p.amber)
                    .child(theme::svg_icon_inherit("calendar-clock", 16.))
                    .child(div().rest().child(t))
            }))
            .child(rule())
            .child(self.way(false, &s, &p, cx))
            .child(self.way(true, &s, &p, cx))
            .child(rule())
            .child(self.foot("speed-as-list", "list", L("Show as a list", "Показать списком"), Spot::List, &p, cx))
            .child(self.foot("speed-edit", "pencil", edit_label(), Spot::Edit, &p, cx))
            .child(self.foot("speed-settings", "gauge", settings_label(), Spot::Settings, &p, cx))
            .into_any_element()
    }
}

impl SpeedPanel {
    /// Esc: a slider under the hand goes back first, then the panel goes.
    fn escape(&mut self, cx: &mut Context<Self>) {
        let mut held = false;
        for s in &self.sliders {
            held |= s.update(cx, |s, cx| s.moves() && s.forget(cx));
        }
        if !held {
            self.leave(cx);
        }
    }

    /// It goes. What the wheel or the keys chose holds, though they have not rested yet.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        for s in &self.sliders {
            s.update(cx, |s, cx| s.let_go(cx));
        }
        cx.emit(DismissEvent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, own_lang, set_lang};

    #[test]
    fn it_says_what_a_limit_would_take_off_while_the_hand_is_on_it() {
        let _g = own_lang();
        set_lang(Lang::En);
        let mb = 1024 * 1024;
        let said = |bps, limit, moves| {
            let (text, over) = said(bps, limit, moves);
            (text.replace('\u{a0}', " "), over)
        };
        assert_eq!(said(0, Some(1024), true), ("nothing goes now".into(), false));
        assert_eq!(said(8 * mb, None, true), ("now 8.0 MB/s".into(), false));
        assert_eq!(said(8 * mb, Some(5 * 1024), true), ("now 8.0 MB/s, 3.0 MB/s of it over the limit".into(), true));
        // Once it holds, the speed comes down by itself in a second or two.
        assert_eq!(said(8 * mb, Some(5 * 1024), false), ("now 8.0 MB/s".into(), false));
        assert_eq!(said(4 * mb, Some(5 * 1024), true), ("now 4.0 MB/s".into(), false));
    }
}
