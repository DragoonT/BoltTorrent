//! The dialogs of the window: add (gate), create, remove, add peers and the log. Each is a view
//! that draws nothing while closed; the model's fields say which is open (`gate`, `create_open`,
//! `removing`, `add_peers_for`, `logs_open`). Settings, RSS and search have modules of their own.
//!
//! What they share is here, drawn the way Dialog.tsx, ui.tsx and app.css draw it: the frame
//! (`.smoke` + `.dlg`: header with title, sub and close button, content, footer), `.btn`,
//! `.chk`, `.select`, `.input`, `.spin`, `.g-folder`, `.g-err`, `.cs` and `.field-err`.

pub mod add_peers;
pub mod create;
pub mod gate;
pub mod logs;
pub mod remove;

use std::{f32::consts::PI, path::PathBuf, rc::Rc, time::Duration};

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, AnyView, App, AsyncApp, Context, Div, Entity,
    FocusHandle, FontWeight, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement as _, PathBuilder, PathPromptOptions, Pixels, Point,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window,
    anchored, canvas, deferred, div, point, prelude::FluentBuilder as _, px,
};

use crate::{
    api::Kind,
    app::CloseTop,
    i18n::{L, Lang, lang},
    model::{AppModel, ToastTone},
    theme::{self, Palette, glyph, size as sz},
    views::smoke,
};

/// The palette with `--k` of a tab (`.gate-air`, `.gate-intake`): the add dialog takes the
/// colour of the tab it adds to, Create is always green.
pub fn tinted(p: &Palette, kind: Kind) -> Palette {
    let mut p = *p;
    (p.k, p.k_ink) = p.accent(kind);
    p
}

/// Text with some of its parts in another colour or weight (`<b>` inside a paragraph); it wraps
/// as one paragraph. Each part: the text and, for a highlighted one, its colour and weight.
pub fn rich(parts: &[(&str, Option<(Hsla, FontWeight)>)], base: Hsla) -> gpui_kit::StyledText {
    let mut text = String::new();
    let mut runs = Vec::new();
    for (s, look) in parts {
        if s.is_empty() {
            continue;
        }
        text.push_str(s);
        let (color, weight) = look.unwrap_or((base, FontWeight::NORMAL));
        runs.push(gpui_kit::TextRun {
            len: s.len(),
            font: gpui_kit::Font {
                weight,
                ..gpui_kit::font(theme::font_text())
            },
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    }
    gpui_kit::StyledText::new(text).with_runs(runs)
}

/// What a dialog does when it closes: the close button, a click on the smoke and Esc.
pub type OnClose<V> = Rc<dyn Fn(&mut V, &mut Window, &mut Context<V>)>;

/// The focus a dialog keeps while it is open (`@restart/ui` moves the focus into the modal and
/// gives it back when it closes). Call `sync` at the top of `render`.
pub struct DialogFocus {
    pub handle: FocusHandle,
    open: bool,
    restore: Option<FocusHandle>,
}

impl DialogFocus {
    pub fn new<V: 'static>(cx: &mut Context<V>) -> Self {
        Self {
            handle: cx.focus_handle(),
            open: false,
            restore: None,
        }
    }

    /// Notes whether the dialog is open; returns true on the frame it opens. Moving the focus
    /// waits for the end of the frame: the dialog's card must be drawn first.
    pub fn sync<V: 'static>(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> bool {
        if open == self.open {
            return false;
        }
        self.open = open;
        if open {
            self.restore = window
                .focused(cx)
                .filter(|f| !self.handle.contains(f, window));
            let h = self.handle.clone();
            window.defer(cx, move |window, cx| window.focus(&h, cx));
        } else if let Some(back) = self.restore.take() {
            window.defer(cx, move |window, cx| window.focus(&back, cx));
        }
        open
    }
}

/// The parts of one dialog (`Dialog` of Dialog.tsx).
pub struct Frame {
    pub id: &'static str,
    pub width: f32,
    pub title: SharedString,
    pub sub: Option<SharedString>,
    pub body: AnyElement,
    /// The items of `.dlg-f`, in order (a `.g-sum` first takes the free space).
    pub footer: Option<Vec<AnyElement>>,
}

/// `.smoke` + `.dlg-wrap` + `.dlg`: the dimmed window, the card in its middle. A click on the
/// smoke, the close button and Esc (which an input lets through) close it.
pub fn dialog<V: 'static>(
    f: Frame,
    focus: &FocusHandle,
    p: &Palette,
    window: &Window,
    cx: &mut Context<V>,
    close: OnClose<V>,
) -> AnyElement {
    let id = f.id;
    let (c1, c2, c3, c4) = (close.clone(), close.clone(), close.clone(), close);
    let caps = 3. * sz::CAPTION_BUTTON;
    let max_h = (window.viewport_size().height - px(48.)).max(px(200.));
    let hover = p.raise_2;
    let header = div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.))
        .pt(px(20.))
        .pr(px(20.))
        .pb(px(4.))
        .pl(px(24.))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .font_family(theme::font_display())
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(f.title),
                )
                .when_some(f.sub, |this, sub| {
                    this.child(
                        div()
                            .mt(px(2.))
                            // `.fx-dlg .dlg-sub` (RSS and search, 1060 px wide): the whole
                            // width, wrapped; the others keep one line of 520 px.
                            .map(|this| {
                                if f.width >= 1000. {
                                    this
                                } else {
                                    this.max_w(px(520.)).truncate()
                                }
                            })
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .text_color(p.text_2)
                            .child(sub),
                    )
                }),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id}-close")))
                .flex_shrink_0()
                .size(px(30.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.text_2)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(theme::icon(glyph::CLOSE, 13., p.text_2))
                .tooltip(tip(L("Close (Esc)", "Закрыть (Esc)")))
                .on_click(cx.listener(move |this, _, window, cx| c1(this, window, cx))),
        );
    let card = div()
        .id(SharedString::from(format!("{id}-dlg")))
        .track_focus(focus)
        .on_action(cx.listener(move |this, _: &CloseTop, window, cx| c2(this, window, cx)))
        .occlude()
        .w(px(f.width))
        .min_w_0()
        .max_w_full()
        .max_h(max_h)
        .flex()
        .flex_col()
        .bg(p.surface)
        .border_1()
        .border_color(p.line_2)
        .rounded(px(12.))
        .shadow(p.shadow())
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(p.text)
        .child(header)
        .child(
            div()
                .id(SharedString::from(format!("{id}-c")))
                .flex_shrink(1.)
                .min_h_0()
                .overflow_y_scroll()
                .px(px(24.))
                .py(px(8.))
                .child(f.body),
        )
        .when_some(f.footer, |this, footer| {
            this.child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(10.))
                    .pt(px(14.))
                    .px(px(24.))
                    .pb(px(20.))
                    .children(footer),
            )
        });
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(
            smoke(id, p)
                // Clicks on the smoke close the dialog; the window buttons keep working.
                .child(
                    div()
                        .id(SharedString::from(format!("{id}-out-bar")))
                        .absolute()
                        .top_0()
                        .left_0()
                        .right(px(caps))
                        .h(px(sz::TITLE_BAR))
                        .on_click(cx.listener(move |this, _, window, cx| c3(this, window, cx))),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id}-out")))
                        .absolute()
                        .top(px(sz::TITLE_BAR))
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .on_click(cx.listener(move |this, _, window, cx| c4(this, window, cx))),
                ),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(24.))
                .child(card),
        )
        .into_any_element()
}

// ---- controls -----------------------------------------------------------------------------

/// A tooltip with one line of text (the `title` of the React buttons).
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text: SharedString = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    Primary,
    /// The default `.btn-ghost`.
    Ghost,
    Quiet,
    Danger,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

/// `.btn` with its variant and size; a disabled one is dimmed and takes no hover (attach the
/// click only when it is enabled).
pub fn btn(
    id: impl Into<SharedString>,
    v: Btn,
    size: Size,
    g: Option<char>,
    label: impl Into<SharedString>,
    disabled: bool,
    p: &Palette,
) -> Stateful<Div> {
    let white = gpui_kit::white();
    let black = gpui_kit::black();
    let (bg, fg, hover_bg, hover_fg): (Hsla, Hsla, Hsla, Hsla) = match v {
        Btn::Primary => (p.k, p.k_ink, theme::mix(p.k, white, 0.88), p.k_ink),
        Btn::Ghost => (p.raise_2, p.text, p.raise_3, p.text),
        Btn::Quiet => (gpui_kit::transparent_black(), p.text_2, p.raise_2, p.text),
        Btn::Danger => (p.red, white, theme::mix(p.red, black, 0.85), white),
    };
    let (h, pad, font) = match size {
        Size::Sm => (28., 10., 12.),
        Size::Md => (32., 14., 13.),
        Size::Lg => (36., 22., 14.),
    };
    div()
        .id(id.into())
        .flex_shrink_0()
        .h(px(h))
        .px(px(pad))
        .rounded(px(6.))
        .flex()
        .items_center()
        .gap(px(8.))
        .whitespace_nowrap()
        .text_size(px(font))
        .line_height(px(font))
        .font_weight(FontWeight::SEMIBOLD)
        .bg(bg)
        .text_color(fg)
        .map(|this| {
            if disabled {
                this.opacity(0.45)
            } else {
                this.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            }
        })
        .when_some(g, |this, g| this.child(glyph_el(g, 13.)))
        .child(label.into())
}

/// A glyph in the colour of the text around it.
pub fn glyph_el(g: char, size: f32) -> Div {
    div()
        .flex_shrink_0()
        .font_family(theme::icon_font())
        .text_size(px(size))
        .line_height(px(size))
        .font_weight(FontWeight::NORMAL)
        .child(g.to_string())
}

/// `.chk`: an 18 px box and its label; `mixed` draws the dash of a part-checked folder.
pub fn check(
    id: impl Into<SharedString>,
    checked: bool,
    mixed: bool,
    label: impl IntoElement,
    p: &Palette,
) -> Stateful<Div> {
    let on = checked || mixed;
    div()
        .id(id.into())
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .child(
            div()
                .flex_shrink_0()
                .size(px(18.))
                .rounded(px(4.))
                .border_1()
                .flex()
                .items_center()
                .justify_center()
                .map(|this| {
                    if on {
                        this.bg(p.k).border_color(p.k).text_color(p.k_ink)
                    } else {
                        this.border_color(p.line_2)
                            .text_color(gpui_kit::transparent_black())
                    }
                })
                .child(glyph_el(
                    if mixed && !checked {
                        glyph::MINIMIZE
                    } else {
                        glyph::CHECK
                    },
                    10.,
                )),
        )
        .child(div().whitespace_nowrap().child(label))
}

/// `.input` (and `.g-mask input`, `.field textarea`): the frame around a gpui-component input
/// drawn without its own look.
pub fn input_frame(focused: bool, bad: bool, p: &Palette) -> Div {
    div()
        .rounded(px(6.))
        .bg(p.raise_2)
        .border_1()
        .border_color(if bad {
            p.red
        } else if focused {
            p.k
        } else {
            p.line_2
        })
        .text_size(px(13.))
        .text_color(p.text)
}

/// `.cs`: the quiet hint under a control.
pub fn hint(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .mt(px(8.))
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(p.text_3)
        .child(text.into())
}

/// `.field-err`.
pub fn field_err(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .mt(px(6.))
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(p.red)
        .child(text.into())
}

/// `.field > span`: the label over a control.
pub fn field(label: impl Into<SharedString>, control: impl IntoElement, p: &Palette) -> Div {
    div()
        .mt(px(12.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(p.text_2)
        .child(div().child(label.into()))
        .child(control)
}

/// `.g-err` (`info`: `.g-err.g-info`): a tinted note with an icon.
pub fn note(info: bool, text: impl Into<SharedString>, p: &Palette) -> Div {
    let c = if info { p.blue } else { p.red };
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .py(px(10.))
        .mb(px(8.))
        .rounded(px(8.))
        .bg(c.opacity(0.12))
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(c)
        .child(glyph_el(if info { glyph::INFO } else { glyph::ERROR }, 14.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(p.text)
                .child(text.into()),
        )
}

/// `.g-folder` (`ok`/`bad` tint its border, icon and line): a folder icon, a bold line and a
/// small one, and buttons on the right.
pub fn folder_box(
    state: Option<bool>,
    line: impl Into<SharedString>,
    small: Option<SharedString>,
    buttons: Vec<AnyElement>,
    p: &Palette,
) -> Div {
    let (border, icon_c, small_c) = match state {
        Some(true) => (p.green.opacity(0.5), p.green, p.text_3),
        Some(false) => (p.red.opacity(0.55), p.red, p.red),
        None => (p.line_2, p.text_2, p.text_3),
    };
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(12.))
        .py(px(10.))
        .mb(px(8.))
        .rounded(px(8.))
        .border_1()
        .border_color(border)
        .child(theme::icon(glyph::FOLDER, 18., icon_c))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(line.into()),
                )
                .when_some(small, |this, s| {
                    this.child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(small_c)
                            .child(s),
                    )
                }),
        )
        .children(buttons)
}

/// `.g-wait`: the spinner and what is being waited for.
pub fn wait(id: &'static str, text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(18.))
        .px(px(4.))
        .text_color(p.text_2)
        .child(spinner(id, 18., p))
        .child(text.into())
}

/// `.spin`: a ring of `--raise-3` with a quarter in the tab colour, turning once in 0.8 s.
pub fn spinner(id: &'static str, size: f32, p: &Palette) -> AnyElement {
    let (ring, arc) = (p.raise_3, p.k);
    div()
        .flex_shrink_0()
        .size(px(size))
        .with_animation(
            id,
            Animation::new(Duration::from_millis(800)).repeat(),
            move |this, t| {
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |b, _, window, _| {
                            let r = b.size.width.as_f32() / 2. - 1.;
                            let c = point(
                                b.origin.x + b.size.width / 2.,
                                b.origin.y + b.size.height / 2.,
                            );
                            stroke_arc(window, c, r, 0., 2. * PI, ring);
                            let start = t * 2. * PI - PI / 2.;
                            stroke_arc(window, c, r, start, start + PI / 2., arc);
                        },
                    )
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

fn stroke_arc(window: &mut Window, c: Point<Pixels>, r: f32, from: f32, to: f32, color: Hsla) {
    let steps = (((to - from).abs() / (2. * PI)) * 48.).ceil().max(4.) as usize;
    let mut b = PathBuilder::stroke(px(2.));
    for i in 0..=steps {
        let a = from + (to - from) * i as f32 / steps as f32;
        let at = point(c.x + px(r * a.cos()), c.y + px(r * a.sin()));
        if i == 0 {
            b.move_to(at);
        } else {
            b.line_to(at);
        }
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

// ---- select -------------------------------------------------------------------------------

/// Which `.select` of a dialog has its list open, and the mouse-down that last closed one (so
/// the click on the box that closed it does not open it again).
#[derive(Default)]
pub struct Menus {
    pub open: Option<&'static str>,
    closed_at: Option<(&'static str, Point<Pixels>)>,
}

impl Menus {
    /// Esc closes an open list before the dialog.
    pub fn close(&mut self) -> bool {
        self.closed_at = None;
        self.open.take().is_some()
    }
}

/// What picking a choice does.
pub type OnPick<V> = Rc<dyn Fn(&mut V, usize, &mut Window, &mut Context<V>)>;

/// `.select`: the chosen label and a chevron, as wide as the longest choice (like a native
/// select); a click opens the list of choices under it.
#[allow(clippy::too_many_arguments)]
pub fn select<V: 'static>(
    id: &'static str,
    choices: &[String],
    chosen: usize,
    height: f32,
    p: &Palette,
    cx: &mut Context<V>,
    menus: impl Fn(&mut V) -> &mut Menus + Copy + 'static,
    pick: OnPick<V>,
    is_open: bool,
) -> AnyElement {
    let longest = choices.iter().map(|c| c.chars().count()).max().unwrap_or(4) as f32;
    let width = (longest * 6.6 + 32.).round();
    let label = choices.get(chosen).cloned().unwrap_or_default();
    let boxed = div()
        .id(SharedString::from(format!("{id}-sel")))
        .flex_shrink_0()
        .min_w(px(width))
        .h(px(height))
        .pl(px(8.))
        .pr(px(6.))
        .rounded(px(6.))
        .border_1()
        .border_color(if is_open { p.k } else { p.line })
        .bg(p.raise_2)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text)
        .cursor_pointer()
        .child(div().whitespace_nowrap().child(label))
        .child(glyph_el(glyph::CHEVRON_DOWN, 9.).text_color(p.text_2))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                let m = menus(this);
                if m.closed_at == Some((id, e.position)) {
                    m.closed_at = None;
                } else if m.open == Some(id) {
                    m.open = None;
                } else {
                    m.open = Some(id);
                }
                cx.notify();
            }),
        );
    let mut out = div().relative().flex_shrink_0().child(boxed);
    if is_open {
        let hover = p.raise_2;
        let mut card = div()
            .id(SharedString::from(format!("{id}-list")))
            .occlude()
            .on_mouse_down_out(cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                let m = menus(this);
                if m.open == Some(id) {
                    m.open = None;
                    m.closed_at = Some((id, e.position));
                    cx.notify();
                }
            }))
            .min_w(px(width))
            .flex()
            .flex_col()
            .p(px(4.))
            .bg(p.menu)
            .border_1()
            .border_color(p.line_2)
            .rounded(px(8.))
            .shadow(p.shadow_sm())
            .text_size(px(13.))
            .font_weight(FontWeight::NORMAL);
        for (i, c) in choices.iter().enumerate() {
            let on = i == chosen;
            let pick = pick.clone();
            card = card.child(
                div()
                    .id(SharedString::from(format!("{id}-opt-{i}")))
                    .h(px(28.))
                    .px(px(8.))
                    .rounded(px(5.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .text_color(if on { p.k } else { p.text })
                    .hover(move |s| s.bg(hover))
                    .child(
                        div()
                            .w(px(12.))
                            .when(on, |this| this.child(glyph_el(glyph::CHECK, 10.))),
                    )
                    .child(c.clone())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        menus(this).open = None;
                        pick(this, i, window, cx);
                        cx.notify();
                    })),
            );
        }
        out = out.child(div().absolute().top(px(height + 2.)).left_0().child(
            deferred(anchored().snap_to_window_with_margin(px(4.)).child(card)).with_priority(3),
        ));
    }
    out.into_any_element()
}

/// The name of a path's last part.
pub fn leaf(path: &str) -> &str {
    path.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
}

/// A name that Windows accepts for a file.
pub fn file_safe(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let s = s.trim().trim_end_matches('.').to_owned();
    if s.is_empty() {
        "torrent".to_owned()
    } else {
        s
    }
}

/// Where "Save .torrent…" starts: Downloads, else the torrent's folder.
pub fn save_dir(folder: &str) -> PathBuf {
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let d = PathBuf::from(home).join("Downloads");
        if d.is_dir() {
            return d;
        }
    }
    let f = PathBuf::from(folder);
    if !folder.is_empty() && f.is_dir() {
        f
    } else {
        PathBuf::from(".")
    }
}

/// Where a save dialog opens: the user's Downloads, else the home folder.
pub fn downloads_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:\\"));
    let d = home.join("Downloads");
    if d.is_dir() { d } else { home }
}

/// Asks where to save a `.torrent` file and exports either an existing torrent (`cached == false`)
/// or a previewed torrent from the gate cache (`cached == true`).
pub fn save_torrent_dialog<V: 'static>(
    model: Entity<AppModel>,
    hash: String,
    name: &str,
    dir: PathBuf,
    cached: bool,
    cx: &mut Context<V>,
) {
    let file = format!("{}.torrent", file_safe(name));
    let rx = cx.prompt_for_new_path(&dir, Some(&file));
    cx.spawn(async move |_: WeakEntity<V>, cx: &mut AsyncApp| {
        let what = L(
            "Couldn't save the .torrent",
            "Не удалось сохранить .torrent",
        );
        let to = match rx.await {
            Ok(Ok(Some(path))) => path.to_string_lossy().into_owned(),
            Ok(Err(e)) => {
                model.update(cx, |m, cx| m.failed(what, &e, cx));
                return;
            }
            _ => return,
        };
        let task = model.update(cx, |m, cx| {
            let call = if cached {
                m.backend().save_cached_torrent(&hash, to.clone())
            } else {
                m.backend().save_torrent(&hash, to.clone())
            };
            m.act(what, call, cx)
        });
        if task.await.is_some() {
            let text = match lang() {
                Lang::En => format!("Saved: {to}"),
                Lang::Ru => format!("Сохранено: {to}"),
            };
            model.update(cx, |m, cx| {
                m.toast(text, ToastTone::Ok, None, None, cx);
            });
        }
    })
    .detach();
}

/// Asks for a folder and moves a torrent's files there, reporting progress via `on_moving`.
pub fn move_storage_dialog<V: 'static>(
    model: Entity<AppModel>,
    hash: String,
    on_moving: impl Fn(&mut V, bool, &mut Context<V>) + 'static,
    cx: &mut Context<V>,
) {
    let rx = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: None,
    });
    cx.spawn(async move |this: WeakEntity<V>, cx: &mut AsyncApp| {
        let picked = match rx.await {
            Ok(Ok(Some(paths))) => paths.into_iter().next(),
            Ok(Err(e)) => {
                model.update(cx, |m, cx| {
                    m.failed(
                        L(
                            "Couldn't open the folder picker",
                            "Не удалось открыть выбор папки",
                        ),
                        &e,
                        cx,
                    )
                });
                None
            }
            _ => None,
        };
        let Some(dir) = picked else { return };
        let to = dir.to_string_lossy().into_owned();
        let _ = this.update(cx, |this, cx| on_moving(this, true, cx));
        let task = model.update(cx, |m, cx| {
            let call = m.backend().move_storage(&hash, to.clone());
            m.act(
                L("Couldn't move the files", "Не удалось перенести файлы"),
                call,
                cx,
            )
        });
        let ok = task.await.is_some();
        let _ = this.update(cx, |this, cx| on_moving(this, false, cx));
        if ok {
            let text = match lang() {
                Lang::En => format!("Moved to {to}"),
                Lang::Ru => format!("Перенесено в {to}"),
            };
            model.update(cx, |m, cx| {
                m.toast(text, ToastTone::Ok, None, None, cx);
            });
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_and_safe_names() {
        assert_eq!(leaf("C:\\Movies\\Sintel\\"), "Sintel");
        assert_eq!(leaf("D:/a/b.mkv"), "b.mkv");
        assert_eq!(file_safe("a:b?c"), "a_b_c");
        assert_eq!(file_safe("  "), "torrent");
    }
}
