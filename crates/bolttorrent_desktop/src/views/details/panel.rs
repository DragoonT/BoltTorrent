//! Tablo's details panel: the selected torrent in the right column, where the inspector stood
//! (round 8, «Панель»). The list stays in view
//! and ↑ ↓ there change the torrent; the panel follows the selection. A click in the panel gives
//! it the focus: Esc then closes its own select or menu first, and ↑ ↓ go on to the list.
//!
//! Top: the kind and what it is, the name, the state in a line, the big copies figure (the
//! share while it downloads) with sent, size and peers beside it. Underline tabs: Overview
//! (the upload chart from the half hour to the month, the copy milestones, the facts, where it
//! lies, the .torrent file), Journal, Peers, Trackers, Files (only with more than one file),
//! Options. Bottom: round buttons and the wide button, whose label follows the state
//! ([`MainAct`]); only a finished download's «Открыть папку» and an error's way out are lit
//! with the accent (round 13, «Ярко только по делу»).

use std::rc::Rc;

use crate::theme::KeyStop as _;
use gpui_kit::{
    AnimationExt as _, AnyElement, ClickEvent, ClipboardItem, Context, Div, FontWeight, Hsla,
    InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{ContentHint, CopyMark, Kind, StateName, Torrent},
    format::{ago, bytes, duration, local, percent, ratio, speed},
    i18n::{L, Lf, count, longer},
    miles::{self, Place, Rank, left_to, mile},
    model::{DetailsTab, UiEvent},
    present::copies,
    stops::Stop,
    theme::{self, Palette, glyph},
    views::explain::{Explain, Term},
    views::tablo::{
        anim,
        figure::{figure, split_sign, with_unit},
        figures_width, meters,
    },
};

use super::{
    DetailsView, OnPick, Popup,
    trackers::tracker_sub,
    ui,
    ui::text_width,
    unix_now,
};

/// The big figure and its unit.
const BIG: f32 = 40.;
const UNIT: f32 = 14.;
/// The width of a fact's label.
const LABEL_W: f32 = 96.;

/// The status line under the name: its dot, and the gap after the dot and after the word.
const STATUS_DOT: f32 = 8.;
const STATUS_GAP: f32 = 7.;

fn content_word(c: ContentHint) -> &'static str {
    match c {
        ContentHint::Video => L("video", "видео"),
        ContentHint::Audio => L("audio", "аудио"),
        ContentHint::Image => L("images", "картинки"),
        ContentHint::Archive => L("archive", "архив"),
        ContentHint::Disk => L("disk image", "образ"),
        ContentHint::Book => L("book", "книга"),
        ContentHint::App => L("app", "программа"),
        ContentHint::Other => L("files", "файлы"),
    }
}

fn peers_n(n: u32) -> String {
    count(u64::from(n), ["peer", "peers"], ["пир", "пира", "пиров"])
}

/// The panel's status line of `t` (no place in the line of the queued): its word, and what goes
/// after it.
#[cfg(test)]
pub(crate) fn status_words(t: &Torrent, p: &Palette) -> (String, String) {
    let (_, _, word, rest) = status(t, None, p);
    (word, rest)
}

/// The state in a line: the dot's colour (and whether it glows), the word, and what goes after.
/// `place` is the place in line among the queued torrents, as the list counts it.
fn status(t: &Torrent, place: Option<u32>, p: &Palette) -> (Hsla, bool, String, String) {
    let air = t.kind == Kind::Air;
    if let Some(e) = t.error.as_ref().filter(|_| t.asked.is_none()) {
        let word = if air {
            L("Not sharing", "Не отдаёт")
        } else {
            L("Error", "Ошибка")
        };
        return (p.red, false, word.into(), crate::present::engine_text(e));
    }
    // Issue #9: a check that reads nothing now, waiting its turn or paused midway.
    if let Some((word, rest)) = crate::present::check_aside(t) {
        return (p.text_3, false, word.into(), rest.into());
    }
    // Issue #42: a file somebody asked about is read now, whatever the torrent does.
    if t.file_check.is_some()
        && let Some((word, what)) = crate::present::check_now(t)
    {
        return (p.text_2, false, word.into(), what);
    }
    if let Some(r) = t.direct.as_ref().and_then(|d| d.retry.as_ref()) {
        let word = L("The connection broke", "Связь прервалась");
        return (p.amber, false, word.into(), crate::present::asked_again(r));
    }
    match t.state {
        // The cause and what goes with it (issue #39). Its share is the big figure right under
        // the line.
        StateName::Paused | StateName::Done => {
            let stop = Stop::of(t).unwrap_or(Stop::ByHand);
            (p.text_3, false, stop.word().into(), stop.aside(t))
        }
        // Issue #9: the file it reads now and how far into it (the big figure is the percent).
        StateName::Checking => match crate::present::check_now(t) {
            Some((word, what)) => (p.text_2, false, word.into(), what),
            None => (
                p.text_2,
                false,
                L("Checking the files", "Проверка файлов").into(),
                percent(f64::from(t.check_fraction.unwrap_or(0.))),
            ),
        },
        StateName::Moving => (
            p.text_2,
            false,
            L("Moving the files", "Перенос файлов").into(),
            percent(f64::from(t.check_fraction.unwrap_or(0.))),
        ),
        StateName::WaitingAdapter => (
            p.amber,
            false,
            L("Waiting for the VPN adapter", "Ждёт адаптер VPN").into(),
            L("seeding goes on once it is back", "вернётся — раздача продолжится").into(),
        ),
        StateName::WaitingNetwork => (
            p.amber,
            false,
            L("Waiting for the network", "Ждёт сеть").into(),
            String::new(),
        ),
        // A big list loads in steps at a start: nothing of it is lost meanwhile.
        StateName::Loading => (
            p.text_2,
            false,
            L("Waiting to load", "Ещё не открыта").into(),
            L("the list loads in steps", "список открывается по частям").into(),
        ),
        StateName::Queued => (
            p.text_3,
            false,
            L("Queued", "В очереди").into(),
            place
                .map(|q| Lf!("number {q}", "№ {q}"))
                .unwrap_or_default(),
        ),
        StateName::Downloading => {
            let mut rest = if t.down_bps > 0 {
                format!("↓ {}", speed(t.down_bps))
            } else {
                L("nothing is coming", "ничего не приходит").to_owned()
            };
            // Issue #32: its files on the disk are not checked yet.
            if let Some(unread) = crate::present::rest_words(t) {
                rest += &format!(" · {unread}");
            }
            (
                p.k,
                t.down_bps > 0,
                L("Downloading", "Качается").into(),
                rest,
            )
        }
        StateName::Seeding | StateName::Error => {
            let word = if air {
                L("Sharing", "Отдаёт")
            } else {
                L("Seeding", "Раздаётся")
            };
            if t.up_bps > 0 {
                (
                    p.k,
                    true,
                    word.into(),
                    format!("↑ {} · {}", speed(t.up_bps), peers_n(t.peers_connected)),
                )
            } else if t.peers_connected > 0 {
                (
                    p.text_3,
                    false,
                    L("Connected", "На связи").into(),
                    Lf!(
                        "{peers}, nobody is downloading now",
                        "{peers}, сейчас никто не качает",
                        peers = peers_n(t.peers_connected),
                    ),
                )
            } else {
                (
                    p.text_3,
                    false,
                    L("Waiting for peers", "Ждёт пиров").into(),
                    L("nobody is connected", "никто не подключён").into(),
                )
            }
        }
    }
}

/// A section: its heading (and what goes at its right), then its body.
pub(super) fn sec(title: &str, right: Option<AnyElement>, top: f32, p: &Palette) -> Div {
    sec_with(title, None, right, top, p)
}

/// [`sec`] with a «?» after its title.
fn sec_with(
    title: &str,
    help: Option<Explain>,
    right: Option<AnyElement>,
    top: f32,
    p: &Palette,
) -> Div {
    div().mt(px(top)).flex().flex_col().gap(px(8.)).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(theme::fs(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(title.to_owned()),
                    )
                    .children(help),
            )
            .children(right),
    )
}

/// The rows of a section of facts: label and value, hairlines between them.
pub(super) fn rows(items: Vec<AnyElement>, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(p.line)
        .children(items)
}

pub(super) fn row(label: &str, value: impl IntoElement, p: &Palette) -> Div {
    row_with(label, None, value, p)
}

/// [`row`] with a «?» after its label.
/// The width of the labels' column, in the user's text size: «Доступность» with its «?» at 125 %
/// lay over its value.
pub(super) fn label_w() -> f32 {
    (LABEL_W * text_scale() * longer(&[("Availability", "Доступность")])).round()
}

fn row_with(
    label: &str,
    help: Option<Explain>,
    value: impl IntoElement,
    p: &Palette,
) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .min_h(px(31.))
        .py(px(6.))
        .border_b_1()
        .border_color(p.line)
        .text_size(theme::fs(12.5))
        .line_height(theme::fs(17.))
        .child(
            div()
                .w(px(label_w()))
                .flex_shrink_0()
                .flex()
                .items_start()
                .gap(px(2.))
                .text_color(p.text_2)
                .child(label.to_owned())
                .children(help.map(|h| div().my(px(1.)).child(h))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(p.text)
                .font_features(theme::tnum())
                .child(value),
        )
}

/// A value and a quieter tail: "41 GB · 3.4 copies".
/// When it was added: how long ago within a day, the date alone further back. Together they said
/// the day twice («вт, 22 дек · сегодня в 07:49»).
pub(super) fn added_words(at: u64, now: u64) -> String {
    if now.saturating_sub(at) < 86_400 {
        ago(at, now)
    } else {
        crate::format::day(local(at).date_naive())
    }
}

/// A line of a section with buttons at its end. In a column this narrow (`tight`) the label
/// stands over it: beside it two letters of the folder were left.
pub(super) fn line(
    label: &str,
    value: AnyElement,
    buttons: Vec<AnyElement>,
    tight: bool,
    p: &Palette,
) -> AnyElement {
    let label = div().flex_shrink_0().text_color(p.text_2).child(label.to_owned());
    let value = div().flex_1().min_w_0().child(value);
    let line = div()
        .min_h(px(36.))
        .py(px(4.))
        .border_b_1()
        .border_color(p.line)
        .text_size(theme::fs(12.5));
    if tight {
        line.flex().flex_col().child(label).child(
            div().flex().items_center().gap(px(10.)).child(value).children(buttons),
        )
    } else {
        // The gap of `row`: the values of all the sections stand on one edge.
        line.flex()
            .items_center()
            .gap(px(12.))
            .child(label.w(px(label_w())))
            .child(value)
            .children(buttons)
    }
    .into_any_element()
}

/// A path or a hash, the whole of it in the tooltip.
pub(super) fn mono(id: &'static str, s: String, p: &Palette) -> AnyElement {
    div()
        .id(id)
        .truncate()
        .font_family(theme::font_mono())
        .text_size(theme::fs(11.5))
        .text_color(p.text)
        .child(s.clone())
        .tooltip(ui::tip(s))
        .into_any_element()
}

/// A 28 px icon button with an icon of the set.
pub(super) fn ib(id: String, icon: &str, tip: &str, p: &Palette) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    let press = p.raise_3;
    div()
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id)
        .flex_shrink_0()
        .size(px(28.))
        .rounded(theme::r(8.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_2)
        .cursor_pointer()
        .key_stop()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(move |s| s.bg(press).text_color(hover_fg))
        .child(theme::svg_icon_inherit(icon, 16.))
        .tooltip(ui::tip(tip.to_owned()))
}

/// A round 40 px button; a play triangle sits a pixel toward its point.
pub(super) fn round(id: String, g: char, p: &Palette) -> Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_3, p.text);
    let press = anim::pressed(hover_bg, hover_fg);
    div()
        .id(SharedString::from(id))
        .flex_shrink_0()
        .size(px(40.))
        .rounded_full()
        .bg(p.raise_2)
        .flex()
        .items_center()
        .justify_center()
        .when(g == glyph::PLAY, |d| d.pl(px(1.)))
        .text_color(p.text_2)
        .cursor_pointer()
        .key_stop()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(move |s| s.bg(press).text_color(hover_fg))
        .child(theme::icon_inherit(g, 16.))
}

/// The disc at the head of the wide button, and the room round it.
const DISC: f32 = 30.;
const DISC_PAD: f32 = 5.;

/// What stands round the words of Pause and Resume: the disc, its gap and the button's padding.
pub(super) const PLAYER_FACE: f32 = DISC_PAD + DISC + 10. + 16.;

/// The wide 40 px button of the foot. Loud ([`MainAct::loud`]): the accent with its ink. Pause
/// and Resume are a key of a player: a filled pill with the sign on a disc of its own, light for
/// Pause, the accent for Resume, and at its end what the press would stop or start (`tail`).
/// No outline: the fill says it is a button.
pub(super) fn main_button(
    id: String,
    act: MainAct,
    label: &str,
    tail: Option<String>,
    p: &Palette,
) -> Stateful<Div> {
    let loud = act.loud();
    let (bg, fg, hover, disc) = match act {
        MainAct::OpenFolder | MainAct::Mend | MainAct::Again | MainAct::Rest => (
            p.k,
            p.k_ink,
            theme::mix(p.k, gpui_kit::white(), 0.88),
            None,
        ),
        MainAct::Pause => (p.raise_3, p.text, p.text.opacity(0.17), Some((p.text, p.bg_2))),
        MainAct::Resume => (p.k.opacity(0.16), p.text, p.k.opacity(0.24), Some((p.k, p.k_ink))),
    };
    let press = anim::pressed(hover, fg);
    let sign = theme::icon_inherit(act.glyph(), 16.);
    div()
        .id(SharedString::from(id))
        .flex_1()
        .min_w_0()
        .h(px(40.))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .flex()
        .items_center()
        .map(|d| match disc {
            Some(_) => d.pl(px(DISC_PAD)).pr(px(16.)).gap(px(10.)),
            None => d.justify_center().px(px(12.)).gap(px(7.)),
        })
        .text_size(theme::fs(13.))
        .font_weight(if loud {
            FontWeight::BOLD
        } else {
            FontWeight::SEMIBOLD
        })
        .whitespace_nowrap()
        .cursor_pointer()
        .tab_index(0)
        .focus_visible(theme::key_wash)
        .key_spot()
        .hover(move |s| s.bg(hover))
        .active(move |s| s.bg(press))
        .child(match disc {
            Some((ground, ink)) => div()
                .flex_shrink_0()
                .size(px(DISC))
                .rounded_full()
                .bg(ground)
                .text_color(ink)
                .flex()
                .items_center()
                .justify_center()
                .when(act == MainAct::Resume, |d| d.pl(px(1.)))
                .child(sign),
            None => sign,
        })
        .child(div().min_w_0().truncate().child(label.to_owned()))
        .when_some(tail, |d, tail| {
            d.child(
                div()
                    .ml_auto()
                    .flex_shrink_0()
                    .text_size(theme::fs(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .font_features(theme::tnum())
                    .text_color(p.text_2)
                    .child(tail),
            )
        })
}

/// The big figure of the panel's head with its unit, and the facts beside it: value over label.
/// They go from the right when the column has no room for them (125 % text in a 300 px column ran
/// them together).
#[allow(clippy::too_many_arguments)]
pub(super) fn head_figures(
    digits: String,
    unit: String,
    ink: Hsla,
    facts: Vec<(String, String)>,
    room: Option<f32>,
    p: &Palette,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) -> Div {
    let side = |v: String, label: String| {
        div()
            .flex()
            .flex_col()
            .pb(px(1.))
            .min_w_0()
            .child(
                div()
                    .text_size(theme::fs(14.))
                    .line_height(theme::fs(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .font_features(theme::tnum())
                    .whitespace_nowrap()
                    .child(v),
            )
            .child(
                div()
                    .text_size(theme::fs(11.5))
                    .line_height(theme::fs(14.))
                    .text_color(p.text_3)
                    .whitespace_nowrap()
                    .child(label),
            )
    };
    let mut used = figures_width(window, &digits, theme::fs(BIG), FontWeight::SEMIBOLD)
        + 4.
        + text_width(window, &unit, theme::fs(UNIT), FontWeight::MEDIUM)
        + 6.;
    let mut sides = Vec::new();
    for (v, label) in facts {
        let w = figures_width(window, &v, theme::fs(14.), FontWeight::SEMIBOLD)
            .max(figures_width(window, &label, theme::fs(11.5), FontWeight::NORMAL));
        if used + 18. + w > room.unwrap_or(f32::MAX) {
            break;
        }
        used += 18. + w;
        sides.push(side(v, label));
    }
    let fig = with_unit(
        figure("panel-fig", &digits, BIG, ink, window, cx),
        BIG,
        unit,
        UNIT,
        p.text_2,
    );
    div().flex().items_end().gap(px(18.)).child(fig).children(sides)
}

/// What the wide button at the foot of the panel does: it follows the torrent's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainAct {
    Pause,
    Resume,
    /// A finished download that stands: its files are what is left to look at. «Продолжить
    /// раздачу» moves into «⋯» (the row menu's first line).
    OpenFolder,
    /// A torrent in error: the way out its error names (`DetailsView::mend`).
    Mend,
    /// A file from a link (issue #46) that failed: its server is asked again.
    Again,
    /// A download pointed at a folder that holds a part of its files: "Download the rest here"
    /// (it does not resume without being told so, issue #14).
    Rest,
}

/// `shown_tabs` of this torrent; a file from a link (issue #46) has its own few.
pub(super) fn tabs_of(t: &Torrent, files: Option<usize>, sources: bool) -> Vec<DetailsTab> {
    match t.direct {
        Some(_) => super::direct::TABS.to_vec(),
        None => shown_tabs(files, sources),
    }
}

impl MainAct {
    pub fn of(t: &Torrent) -> Self {
        let paused = matches!(t.state, StateName::Paused | StateName::Done);
        if t.state == StateName::Error && t.direct.is_some() {
            MainAct::Again
        } else if t.state == StateName::Error {
            MainAct::Mend
        } else if t.found_part.is_some() {
            MainAct::Rest
        } else if paused && t.kind == Kind::Intake && t.finished {
            MainAct::OpenFolder
        } else if paused {
            MainAct::Resume
        } else {
            MainAct::Pause
        }
    }

    /// All of it in the accent only when there is something to do; Pause and Resume are never
    /// the loudest thing on screen.
    pub fn loud(self) -> bool {
        matches!(self, MainAct::OpenFolder | MainAct::Mend | MainAct::Again | MainAct::Rest)
    }

    pub fn glyph(self) -> char {
        match self {
            MainAct::Pause => glyph::PAUSE,
            MainAct::Resume => glyph::PLAY,
            MainAct::OpenFolder | MainAct::Mend => glyph::FOLDER_OPEN,
            MainAct::Rest | MainAct::Again => glyph::DOWNLOAD,
        }
    }
}

/// The user's text size against the design's (1.0 at 100 %, 1.25 at 125 %).
pub fn text_scale() -> f32 {
    theme::fs(16.).as_f32() / 16.
}

/// The tabs the panel shows for a torrent: Files only with more than one file, HTTP sources only
/// when it has some (or the user is about to add the first one, from Trackers): a tab most
/// torrents have nothing in took the words from all the others.
pub fn shown_tabs(files: Option<usize>, sources: bool) -> Vec<DetailsTab> {
    DetailsTab::SHOWN
        .into_iter()
        .filter(|&k| k != DetailsTab::Files || files.is_some_and(|n| n > 1))
        .filter(|&k| k != DetailsTab::Sources || sources)
        .collect()
}

impl DetailsView {
    /// The panel follows the selection and its tab: a new torrent loads afresh (the file list
    /// too, to know whether Files has a tab), a new tab restarts the loads.
    fn follow_panel(&mut self, want: Option<String>, tab: DetailsTab, cx: &mut Context<Self>) {
        if !self.panel {
            self.panel = true;
            // From the drawer or the pane: the loads start over in the panel's way.
            self.hash = None;
        }
        if want != self.hash {
            self.save_boxes(cx);
            self.hash = want;
            self.reset_for_torrent();
            self.tab = tab;
            self.scroll.set_offset(point(px(0.), px(0.)));
            if self.hash.is_some() {
                self.restart(cx);
                self.load_info(cx);
                if tab != DetailsTab::Files {
                    self.reload_files(cx);
                }
            }
        } else if self.tab != tab {
            self.set_tab(tab, cx);
        }
    }

    /// Turns the panel to a tab, for this torrent and the next ones.
    fn panel_to(&mut self, tab: DetailsTab, cx: &mut Context<Self>) {
        self.model.update(cx, |m, cx| {
            m.panel_tab = tab;
            cx.notify();
        });
        self.set_tab(tab, cx);
    }

    /// Turns to a tab wherever the details are drawn.
    pub(super) fn turn_to(&mut self, tab: DetailsTab, cx: &mut Context<Self>) {
        if self.panel {
            self.panel_to(tab, cx);
        } else if self.docked {
            // Classic's pane and the details' own window show the model's tab.
            let tab = crate::model::PaneTab::of(tab);
            self.model.update(cx, |m, cx| m.set_pane_tab(tab, cx));
        } else {
            self.set_tab(tab, cx);
        }
    }

    pub(super) fn render_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.docked = true;
        if super::many::panel_speaks_of_many(self.model.read(cx)) {
            return self.render_many(window, cx);
        }
        let (t, tab) = {
            let m = self.model.read(cx);
            (m.selected_torrent().cloned(), m.panel_tab)
        };
        let want = t.as_ref().map(|t| t.info_hash.clone());
        let files_n = self.files.as_ref().map(Vec::len);
        let tabs = t.as_ref().map_or_else(
            || shown_tabs(files_n, false),
            |t| tabs_of(t, files_n, self.has_sources(t)),
        );
        // A tab the torrent has not got (Files of a single file) shows the Overview.
        let tab = if tabs.contains(&tab) || (files_n.is_none() && tab == DetailsTab::Files) {
            tab
        } else {
            DetailsTab::Overview
        };
        self.follow_panel(want, tab, cx);
        let Some(t) = t else {
            return div().size_full().into_any_element();
        };
        let mut p = theme::colors(cx);
        (p.k, p.k_ink) = p.accent(t.kind);
        self.measure_room(window, cx);

        // Asked for while it shows already: it lights up once and fades.
        let called = self.model.read(cx).details_called;
        let called = (called > 0 && !cx.reduce_motion()).then(|| {
            div()
                .absolute()
                .inset_0()
                .rounded(theme::r(18.))
                .bg(p.text.opacity(0.10))
                .with_animation(
                    ("panel-called", called),
                    gpui_kit::Animation::new(std::time::Duration::from_millis(600)),
                    |d, v| d.opacity((1. - v).powi(2)),
                )
        });

        let frame = self.panel_frame(&p, cx);
        self.panel_page(frame, &t, &tabs, &p, window, cx)
            .children(called)
            .into_any_element()
    }

    /// All of one torrent in `frame`: the column's card, or the drawer where there is no column.
    pub(super) fn panel_page(
        &mut self,
        frame: Stateful<Div>,
        t: &Torrent,
        tabs: &[DetailsTab],
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if self.tab == DetailsTab::Options {
            self.fill_inputs(t, window, cx);
            self.take_rename(t, window, cx);
        } else if self.tab == DetailsTab::Trackers || self.tab == DetailsTab::Files {
            self.ensure_inputs(window, cx);
        }
        if std::mem::take(&mut self.clear_trackers_box)
            && let Some(i) = &self.inputs
        {
            i.trackers
                .update(cx, |s, cx| s.set_value(String::new(), window, cx));
        }

        let cause = if self.tab == DetailsTab::Overview { self.cause(t, cx) } else { None };
        let body = match self.tab {
            DetailsTab::Overview if t.direct.is_some() => {
                let d = t.direct.clone().unwrap_or_default();
                self.file_overview(t, &d, p, window, cx)
            }
            DetailsTab::Overview => self.panel_overview(t, cause.as_ref(), p, window, cx),
            DetailsTab::Journal => self.render_log(t, p, window, cx),
            DetailsTab::Files => self.render_files(t, window, p, cx),
            DetailsTab::Peers => self.panel_peers(t, window, p, cx),
            DetailsTab::Trackers => self.render_trackers(t, window, p, cx),
            DetailsTab::Options => self.render_options(t, window, p, cx),
            DetailsTab::Sources => self.render_sources(t, window, p, cx),
        };
        let files_apply = (self.tab == DetailsTab::Files)
            .then(|| self.render_files_apply(t, p, cx))
            .flatten();
        let head = self.log_head(p, window, cx);
        frame
            .child(self.panel_top(t, cause.is_some(), p, window, cx))
            .child(self.panel_tabs(t, tabs, window, p, cx))
            .children(head)
            .child(self.panel_scroll(body, p, cx))
            .children(files_apply)
            .child(self.panel_foot(t, p, window, cx))
    }

    /// Esc closes an open select or a menu first, then leaves a text box (Options puts back what
    /// was there); after that it is the window's: the selection goes, or the drawer.
    pub(super) fn esc_in_panel(
        &mut self,
        _: &crate::app::CloseTop,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.popup.is_some() {
            self.close_select();
            cx.notify();
        } else if !self.close_peer_menu(cx)
            && !self.close_comment_menu(cx)
            && !self.close_file_menu(cx)
            && !self.drop_picked_files(cx)
            && !self.esc_in_field(window, cx)
        {
            cx.propagate();
        }
    }

    /// How much room the column has: its width less the panel's hairlines and padding.
    pub(super) fn measure_room(&mut self, window: &Window, cx: &Context<Self>) {
        let column = self.model.read(cx).prefs.layout.tablo.inspector_width(
            crate::chrome::room(window).width.as_f32(),
            crate::layout::LIST_MIN,
        );
        self.room = Some(column - 2. - 32.);
    }

    /// The card everything of the panel stands in.
    pub(super) fn panel_frame(&self, p: &Palette, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("panel")
            .relative()
            // A click in the panel gives it the focus (not the window's root), so Esc reaches
            // its open select or peer menu first, and ↑ ↓ still move through the list.
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                let down = match e.keystroke.key.as_str() {
                    "down" => true,
                    "up" => false,
                    _ => return,
                };
                let m = &e.keystroke.modifiers;
                let plain = !(m.shift || m.control || m.alt || m.platform);
                let ours = this.focus.is_focused(window) || this.tabs_focus.is_focused(window);
                if plain && ours && this.popup.is_none() {
                    cx.stop_propagation();
                    this.model.update(cx, |_, cx| {
                        cx.emit(crate::views::list::StepList(down))
                    });
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(theme::r(18.))
            .bg(p.bg_2)
            .border_1()
            .border_color(p.line)
            .text_size(theme::fs(13.))
            .on_action(cx.listener(Self::esc_in_panel))
    }

    /// What scrolls between the panel's head and its foot.
    pub(super) fn panel_scroll(
        &self,
        body: impl IntoElement,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("panel-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .key_scroll(&self.scroll)
                    .pb(px(22.))
                    .child(body),
            )
            .children(crate::views::dialogs::scroll_thumb(&self.scroll, p.line_2))
            .children(self.log_newest(p, cx))
    }

    /// `told`: the plate under the tabs says why it stands, so the status line does not.
    fn panel_top(
        &mut self,
        t: &Torrent,
        told: bool,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let air = t.kind == Kind::Air;
        let what = t
            .category
            .clone()
            .unwrap_or_else(|| content_word(t.content).to_owned());
        // The panel is called as the command that opens it («Подробнее»). Only seeding through a
        // VPN is worth naming: the rest is as in any client.
        let eyebrow = format!(
            "{}{} · {}",
            L("DETAILS", "ПОДРОБНЕЕ"),
            if air { L(" · AIR", " · ЭФИР") } else { "" },
            what.to_uppercase()
        );
        let place = {
            let m = self.model.read(cx);
            crate::views::list::sort::queue_numbers(&m.list_torrents())
                .into_iter()
                .find(|(h, _)| *h == t.info_hash)
                .map(|(_, n)| n)
        };
        let (dot, glow, word, mut rest) = status(t, place, p);
        let red = t.error.is_some();
        let stands = matches!(t.state, StateName::Paused | StateName::Queued | StateName::WaitingNetwork)
            || t.check_waits()
            || t.state == StateName::Downloading && t.down_bps == 0;
        // An error has its plate there, with all of its words.
        if self.tab == DetailsTab::Overview && red || told && stands {
            rest.clear();
        }
        // What follows the state's word goes to a line of its own where the whole status would be
        // cut on one ("· в очереди пров…"); once it did for this torrent in this room, it stays.
        let split = self.room.is_some_and(|room| {
            let key = (t.info_hash.clone(), room.to_bits());
            if self.status_split.as_ref() == Some(&key) {
                return true;
            }
            let size = theme::fs(12.5);
            let one_line = STATUS_DOT + 2. * STATUS_GAP
                + text_width(window, &word, size, FontWeight::SEMIBOLD)
                + figures_width(window, &format!("· {rest}"), size, FontWeight::NORMAL);
            // Each of the two is laid out in whole pixels.
            let split = !rest.is_empty() && one_line + 2. > room;
            if split {
                self.status_split = Some(key);
            }
            split
        });

        // The big figure: the copies given away, or the share while it downloads, or while its
        // files are checked or moved. A dash for a share that waits for a check: the one it had
        // would read as found, 0 % as lost.
        let unknown = crate::present::share_unknown(t);
        let checking = t.share_is_of_files() && !unknown;
        let share_view = checking || (!air && !t.finished);
        let file = t.direct.is_some();
        let (digits, unit) = if file && t.finished {
            split_sign(&percent(1.))
        } else if share_view && unknown {
            ("—".to_owned(), String::new())
        } else if share_view {
            let f = if checking {
                f64::from(t.check_fraction.unwrap_or(0.))
            } else {
                t.progress_bytes as f64 / t.selected_bytes.max(1) as f64
            };
            // Rounded as the row does it: 41 % there is 41 % here.
            split_sign(&percent(f))
        } else {
            split_sign(&ratio(copies(t)))
        };
        let peers_word = crate::i18n::plural(
            u64::from(t.peers_connected),
            ["peer", "peers"],
            ["пир", "пира", "пиров"],
        );
        let size = bytes(t.selected_bytes);
        let fetches = share_view && !checking && !unknown;
        let mut facts: Vec<(String, String)> = Vec::new();
        if fetches {
            // What a person opens the panel for stands first: how long still.
            if let Some(eta) = t.eta_secs.filter(|_| t.down_bps > 0) {
                facts.push((crate::format::eta(eta), L("left", "осталось").to_owned()));
            }
            let of = Lf!("of {size}", "из {size}");
            facts.push((bytes(t.progress_bytes), of));
        } else {
            // While the files of a download are checked nothing of its upload is asked about.
            if file && !t.finished {
                facts.push((bytes(t.progress_bytes), L("so far", "скачано").to_owned()));
            } else if air || t.finished && !file {
                facts.push((bytes(t.uploaded_bytes), L("sent", "отдано").to_owned()));
            }
            if !file || t.finished {
                facts.push((size, L("size", "размер").to_owned()));
            }
        }
        if !file {
            facts.push((t.peers_connected.to_string(), peers_word.to_owned()));
        }
        // The dash is dim: there is no figure to read, and in white it looked like an empty bar.
        let ink = if share_view && unknown { p.text_3 } else { p.text };
        let figures = head_figures(digits, unit, ink, facts, self.room, p, window, cx);

        div()
            .flex_shrink_0()
            .pt(px(15.))
            .px(px(16.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::fs(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_3)
                            .child(eyebrow),
                    )
                    // The drawer lies over the list for a moment: a window of its own is the
                    // column's.
                    .when(self.panel, |d| d.child(
                        ib(
                            "panel-detach".into(),
                            "external-link",
                            L("Open in a window of its own", "Открыть в отдельном окне"),
                            p,
                        )
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.defer(|cx| {
                                crate::views::popout::toggle(cx, crate::layout::Panel::Details)
                            });
                        })),
                    ))
                    .child(
                        ib(
                            "panel-close".into(),
                            "x",
                            if self.panel {
                                L("Back to the tab's overview (Esc)", "Снять выбор (Esc)")
                            } else {
                                L("Close (Esc)", "Закрыть (Esc)")
                            },
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let column = this.panel;
                            this.model.update(cx, |m, cx| {
                                if column {
                                    m.select(None, cx);
                                } else {
                                    m.open_details(None, None, cx);
                                }
                            });
                        })),
                    ),
            )
            .child(
                div()
                    .id("panel-name")
                    .text_size(theme::fs(17.))
                    .line_height(theme::fs(21.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(t.name.clone())
                    .tooltip(ui::tip(t.name.clone())),
            )
            .child({
                let first = div()
                    .flex()
                    .items_center()
                    .gap(px(STATUS_GAP))
                    .min_w_0()
                    .child(crate::motion::status_dot(STATUS_DOT, dot, glow))
                    .child(
                        div()
                            .flex_shrink_0()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if red { p.red } else { p.text })
                            .whitespace_nowrap()
                            .child(word),
                    );
                // On a line of its own it may take two: words, not only figures, stand here.
                let rest_el = (!rest.is_empty()).then(|| {
                    div()
                        .debug_selector(|| "panel-status-rest".to_owned())
                        .min_w_0()
                        .map(|d| if split { d.line_clamp(2).text_ellipsis() } else { d.truncate() })
                        .font_features(theme::tnum())
                        .child(rest.clone())
                });
                let tip = crate::stops::hint(t).unwrap_or_else(|| rest.clone());
                div()
                    .id("panel-status")
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .min_w_0()
                    .text_size(theme::fs(12.5))
                    .line_height(theme::fs(16.))
                    .text_color(p.text_2)
                    .map(|d| {
                        if split {
                            // Under the word, past the dot.
                            d.child(first).children(
                                rest_el.map(|r| r.pl(px(STATUS_DOT + STATUS_GAP))),
                            )
                        } else {
                            d.child(first.when_some(rest_el, |f, r| {
                                f.child(
                                    div()
                                        .flex()
                                        .min_w_0()
                                        .child(div().flex_shrink_0().child("·\u{a0}"))
                                        .child(r),
                                )
                            }))
                        }
                    })
                    .when(!tip.is_empty(), |d| d.tooltip(ui::tip(tip)))
            })
            .child(figures.mt(px(4.)))
            .into_any_element()
    }

    fn panel_tabs(
        &self,
        t: &Torrent,
        tabs: &[DetailsTab],
        window: &mut Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focused = self.tabs_focus.is_focused(window);
        let shown = tabs.to_vec();
        let files_n = self.files.as_ref().map(Vec::len);
        let bad = t.trackers.iter().any(|x| x.error.is_some());
        // The peers are counted at the top already; a tracker in trouble gets a mark.
        let mark = |k: DetailsTab, counts: bool| -> Option<(String, bool)> {
            match k {
                DetailsTab::Trackers if bad => Some(("!".into(), true)),
                DetailsTab::Files if counts => files_n.map(|n| (n.to_string(), false)),
                _ => None,
            }
        };
        let (name_size, mark_size) = (theme::fs(12.5), theme::fs(11.));
        let more = L("More", "Ещё");
        let word = |s: &str, w: &Window| text_width(w, s, name_size, FontWeight::MEDIUM);
        let widths = |counts: bool| -> Vec<(DetailsTab, f32)> {
            let of = |k: DetailsTab, w: &Window| {
                let mark = mark(k, counts)
                    .map(|(s, _)| 5. + figures_width(w, &s, mark_size, FontWeight::NORMAL));
                word(super::tab_name(k), w) + mark.unwrap_or(0.)
            };
            tabs.iter().map(|k| (*k, of(*k, window))).collect()
        };
        // «Ещё», its arrow, and the mark of a tracker that may be under it.
        let bang = if bad { 5. + text_width(window, "!", mark_size, FontWeight::NORMAL) } else { 0. };
        let more_w = word(more, window) + 3. + theme::icon_size(12.) + bang;
        let room = self.room.unwrap_or(f32::MAX);
        // With less room the files' count goes and the gaps close up; then the tabs asked for
        // least often go under «Ещё». The words stay words, and the open one is always there.
        let (full, plain) = (widths(true), widths(false));
        let (counts, gap, kept) = if strip_width(&full, 13.) <= room {
            (true, 13., tabs.to_vec())
        } else if strip_width(&plain, 10.) <= room {
            (false, 10., tabs.to_vec())
        } else {
            (false, 12., tabs_beside_more(&plain, self.tab, 12., more_w, room))
        };
        let mut strip = div()
            .id("panel-tabs")
            .track_focus(&self.tabs_focus)
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, _, cx| {
                let right = match e.keystroke.key.as_str() {
                    "right" => true,
                    "left" => false,
                    _ => return,
                };
                cx.stop_propagation();
                let next = super::step_tab(&shown, this.tab, right);
                this.turn_to(next, cx);
            }))
            .flex_shrink_0()
            // 12 px over the words, 4 of them inside: the keyboard's ring stands there.
            .mt(px(8.))
            .pt(px(4.))
            .px(px(16.))
            .border_b_1()
            .border_color(p.line)
            .flex()
            .gap(px(gap))
            .overflow_x_scroll();
        let item = |id: SharedString, on: bool| {
            let (hover, line) = (p.text, p.line_2);
            div()
                .id(id)
                .flex_shrink_0()
                .pb(px(8.))
                .mb(px(-1.))
                .flex()
                .items_baseline()
                .gap(px(5.))
                .whitespace_nowrap()
                .text_size(name_size)
                .line_height(theme::fs(15.))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .border_b_2()
                .hover(move |s| s.text_color(hover))
                .map(|this| {
                    if on {
                        this.text_color(p.text).border_color(p.k)
                    } else {
                        this.text_color(p.text_3)
                            .border_color(gpui_kit::transparent_black())
                            .active(move |s| s.text_color(hover).border_color(line))
                    }
                })
        };
        let note = |(text, err): (String, bool)| {
            div()
                .text_size(mark_size)
                .font_features(theme::tnum())
                .text_color(if err { p.red } else { p.text_3 })
                .child(text)
        };
        for k in kept.iter().copied() {
            let on = self.tab == k;
            strip = strip.child(
                item(SharedString::from(format!("panel-tab-{k:?}")), on)
                    .debug_selector(move || format!("panel-tab-{k:?}"))
                    .children(theme::tab_wash(on && focused))
                    .child(super::tab_name(k))
                    .children(mark(k, counts).map(note))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&this.tabs_focus, cx);
                        this.turn_to(k, cx);
                    })),
            );
        }
        let under: Vec<DetailsTab> = tabs.iter().copied().filter(|k| !kept.contains(k)).collect();
        if !under.is_empty() {
            let open = self.popup == Some(Popup::MoreTabs);
            let trigger = item("panel-tab-more".into(), false)
                .debug_selector(|| "panel-tab-more".into())
                .when(open, |d| d.text_color(p.text))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(3.))
                        .child(more)
                        .child(theme::icon_inherit(glyph::CHEVRON_DOWN, 12.)),
                )
                .children((bad && under.contains(&DetailsTab::Trackers)).then(|| note(("!".into(), true))));
            let choices = under
                .iter()
                .map(|k| {
                    let name = super::tab_name(*k);
                    let label = match mark(*k, true) {
                        Some((s, true)) => format!("{name} {s}"),
                        Some((s, false)) => format!("{name} · {s}"),
                        None => name.to_owned(),
                    };
                    (label, false)
                })
                .collect();
            let pick: OnPick = Rc::new(move |this: &mut Self, i: usize, cx: &mut Context<Self>| {
                if let Some(k) = under.get(i) {
                    this.turn_to(*k, cx);
                }
            });
            let top = theme::fs(15.).as_f32() + 12.;
            strip = strip.child(self.with_choices(
                "panel-tab-more",
                trigger,
                (120., top, false),
                Popup::MoreTabs,
                choices,
                pick,
                window,
                p,
                cx,
            ));
        }
        strip.into_any_element()
    }

    /// The foot: round buttons, the wide one ([`MainAct`]) and «⋯». A finished download that
    /// stands opens its folder with the wide button, so its round ones are ▷, which seeds on, the
    /// player (when there is something to play) and ↻; elsewhere they are the folder and the
    /// player (a download that plays) or ↻. ▷ is «go on» everywhere, the player has a clapperboard.
    /// In a column too narrow for the wide button's words the round ones go from the right:
    /// «⋯» has them all.
    fn panel_foot(
        &self,
        t: &Torrent,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let act = MainAct::of(t);
        let h = t.info_hash.clone();
        let playable = crate::views::list::menu::playable(t);
        let folder_btn = |id: String, folder: String, cx: &mut Context<Self>| {
            round(id, glyph::FOLDER_OPEN, p)
                .tooltip(ui::tip(L("Open folder", "Открыть папку")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let f = folder.clone();
                    this.fire(
                        L("Couldn't open the folder", "Не удалось открыть папку"),
                        move |b| b.reveal(&f),
                        cx,
                    );
                }))
        };
        let play_btn = |h: String, tip: &str, cx: &mut Context<Self>| {
            round(format!("panel-play-{h}"), glyph::PLAYER, p)
                .debug_selector(|| "panel-play".into())
                .tooltip(ui::tip(tip.to_owned()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        L("Couldn't start the player", "Не удалось открыть плеер"),
                        move |b| b.open_in_player(&h, None),
                        cx,
                    );
                }))
        };
        let check_btn = |h: String, cx: &mut Context<Self>| {
            round(format!("panel-check-{h}"), glyph::RECHECK, p)
                .tooltip(ui::tip(L("Check the files", "Проверить файлы")))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.fire(
                        L("Couldn't start the check", "Не удалось начать проверку"),
                        move |b| b.recheck(&h),
                        cx,
                    );
                }))
        };
        let mut rounds = Vec::new();
        if t.direct.is_some() {
            // Nothing to check and nothing to seed.
            if act != MainAct::OpenFolder {
                rounds.push(folder_btn(format!("panel-folder-{h}"), t.folder.clone(), cx));
            }
            if playable {
                rounds.push(play_btn(h.clone(), L("Play in your player", "Смотреть в плеере"), cx));
            }
        } else if act == MainAct::OpenFolder {
            let hs = h.clone();
            rounds.push(
                round(format!("panel-seed-{h}"), glyph::PLAY, p)
                    .debug_selector(|| "panel-seed".into())
                    .tooltip(ui::tip(crate::views::list::menu::pause_label(t)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        crate::views::list::actions::set_paused(&this.model, vec![hs.clone()], false, cx);
                    })),
            );
            if playable {
                rounds.push(play_btn(
                    h.clone(),
                    L("Play in your player", "Смотреть в плеере"),
                    cx,
                ));
            }
            rounds.push(check_btn(h.clone(), cx));
        } else {
            rounds.push(folder_btn(
                format!("panel-folder-{h}"),
                t.folder.clone(),
                cx,
            ));
            rounds.push(if t.kind == Kind::Intake && playable {
                play_btn(
                    h.clone(),
                    L("Play while it downloads", "Смотреть, пока качается"),
                    cx,
                )
            } else {
                check_btn(h.clone(), cx)
            });
        }

        let whole = match act {
            MainAct::Pause => L("Pause", "Пауза"),
            MainAct::Resume => L("Resume", "Продолжить"),
            MainAct::OpenFolder => L("Open folder", "Открыть папку"),
            MainAct::Mend | MainAct::Again => Self::mend_label(t),
            MainAct::Rest => crate::views::dialogs::use_folder::rest_label(),
        };
        // The same in fewer words, for a column too narrow for all of them.
        let short = match act {
            MainAct::Mend | MainAct::Again => super::mend_short(t),
            MainAct::Rest => crate::views::dialogs::use_folder::short_rest_label(),
            _ => whole,
        };
        // Its sign, gap and padding beside the words; 46 px a round button.
        let face = if matches!(act, MainAct::Pause | MainAct::Resume) {
            PLAYER_FACE
        } else {
            16. + 7. + 24.
        };
        let room = self.room.unwrap_or(f32::MAX);
        let wide = |s: &str| text_width(window, s, theme::fs(13.), FontWeight::BOLD) + face;
        let label = if wide(whole) + 4. > room - 46. { short } else { whole };
        let words = wide(label);
        while !rounds.is_empty() && words > room - 46. * (rounds.len() + 1) as f32 {
            rounds.pop();
        }
        // What a pause would stop, where there is room for it: the speed now.
        let now = if t.kind == Kind::Intake && !t.finished {
            (t.down_bps, "↓")
        } else {
            (t.up_bps, "↑")
        };
        let tail = (act == MainAct::Pause && now.0 > 0)
            .then(|| format!("{} {}", now.1, speed(now.0)))
            .filter(|s| {
                let w = figures_width(window, s, theme::fs(12.), FontWeight::MEDIUM) + 12.;
                words + w <= room - 46. * (rounds.len() + 1) as f32
            });
        let wide = main_button(format!("panel-pause-{h}"), act, label, tail, p)
            .when(label != whole, |d| d.tooltip(ui::tip(whole)));
        let wide = match act {
            MainAct::Mend | MainAct::Again => {
                let t2 = t.clone();
                wide.debug_selector(|| "panel-mend".into())
                    .on_click(cx.listener(move |this, _, _, cx| this.mend(&t2, cx)))
            }
            MainAct::OpenFolder => {
                let f = t.folder.clone();
                wide.debug_selector(|| "panel-open".into())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let f = f.clone();
                        this.fire(
                            L("Couldn't open the folder", "Не удалось открыть папку"),
                            move |b| b.reveal(&f),
                            cx,
                        );
                    }))
            }
            MainAct::Rest => {
                let hr = h.clone();
                wide.debug_selector(|| "panel-rest".into())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let h = hr.clone();
                        this.model.update(cx, |m, cx| {
                            crate::views::dialogs::use_folder::download_rest(m, h, cx)
                        });
                    }))
            }
            MainAct::Pause | MainAct::Resume => {
                let (hp, paused) = (h.clone(), act == MainAct::Resume);
                wide.debug_selector(|| "panel-pause".into())
                    .on_click(cx.listener(move |this, _, _, cx| {
                    crate::views::list::actions::set_paused(&this.model, vec![hp.clone()], !paused, cx);
                }))
            }
        };

        let (hm, hk) = (h.clone(), h.clone());
        div()
            .flex_shrink_0()
            .pt(px(10.))
            .pb(px(14.))
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(6.))
            .border_t_1()
            .border_color(p.line)
            .children(rounds)
            .child(wide)
            .child(
                round(format!("panel-more-{h}"), glyph::MORE, p)
                    .tooltip(ui::tip(L("More", "Ещё")))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            let h = hm.clone();
                            let at = ev.position;
                            this.model
                                .update(cx, |_, cx| cx.emit(UiEvent::RowMenu(h, at)));
                        }),
                    )
                    // The pointer opened it as it went down; Enter and Space come as a click.
                    .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                        if matches!(ev, ClickEvent::Keyboard(_)) {
                            let (h, at) = (hk.clone(), ev.position());
                            this.model
                                .update(cx, |_, cx| cx.emit(UiEvent::RowMenu(h, at)));
                        }
                    })),
            )
            .into_any_element()
    }

    // ---- Peers -------------------------------------------------------------------------------

    /// The column at its narrowest (a window near its smallest size).
    pub(super) fn tight(&self) -> bool {
        self.room.is_some_and(|r| r < 270. * text_scale())
    }

    /// The peers in the column's width: who (the client, the address under it), how much it has
    /// and what comes from it, with all of it so far under that.
    fn panel_peers(
        &mut self,
        t: &Torrent,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div().px(px(16.)).pt(px(12.)).pb(px(16.)).flex().flex_col();
        let Some(rows) = &self.peers else {
            return body
                .child(ui::note(L("Loading peers…", "Загружаем пиров…"), p).mt_0())
                .into_any_element();
        };
        let live = rows.iter().filter(|x| x.state == "live").count();
        let known = rows.len();
        let all = self.peers_all;
        let h = t.info_hash.clone();
        // A narrow column: the share is a number without its bar, so the peer keeps its room.
        let narrow = self.room.is_some_and(|r| r < 330. * text_scale());
        let connected = Lf!("Connected {live}", "На связи {live}");
        // The rest are those the trackers told of: a switch, where there are any.
        let whom: AnyElement = if known > live {
            let mut seg = ui::seg(p);
            for (id, label, to) in [
                ("panel-peers-live", connected, false),
                ("panel-peers-all", Lf!("All {known}", "Все {known}"), true),
            ] {
                seg = seg.child(
                    ui::seg_button(id, &label, all == to, p)
                        .debug_selector(move || id.to_owned())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.peers_all = to;
                            cx.notify();
                        })),
                );
            }
            seg.into_any_element()
        } else {
            div().text_color(p.text_2).child(connected).into_any_element()
        };
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .mb(px(10.))
            .min_h(px(28.))
            .text_size(theme::fs(12.5))
            .font_features(theme::tnum())
            .child(whom)
            .child(
                ib(
                    "panel-add-peers".into(),
                    "user-plus",
                    L("Add peers…", "Добавить пиров…"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let h = h.clone();
                    this.model.update(cx, |m, cx| m.ask_add_peers(Some(h), cx));
                })),
            );
        let intake = t.kind == Kind::Intake && !t.finished;
        let key = if intake {
            super::peers::PeerSort::Down
        } else {
            super::peers::PeerSort::Up
        };
        let shown = super::peers::sorted(rows, key, false, all);
        if shown.is_empty() {
            let text = if t.state == StateName::Downloading {
                L("Nobody is connected yet.", "Пока ни с кем нет связи.")
            } else if t.state == StateName::Seeding {
                L(
                    "No one has connected yet. The trackers share our address: peers come when someone starts downloading.",
                    "Пока никто не подключился. Трекеры раздают наш адрес: пиры приходят, когда кто-то начинает качать.",
                )
            } else {
                L("The torrent isn't running.", "Раздача не запущена.")
            };
            return body
                .child(head)
                .child(ui::note(text, p).mt_0())
                .into_any_element();
        }
        let has_w = if narrow { 40. } else { 34. * text_scale() + 5. + 24. };
        let th = |s: &str, w: Option<f32>| {
            div()
                .when_some(w, |d, w| d.w(px(w)).flex_shrink_0().flex().justify_end())
                .when(w.is_none(), |d| d.flex_1().min_w_0())
                .child(s.to_owned())
        };
        let table = div().flex().flex_col().child(
            div()
                .flex()
                .gap(px(8.))
                .pb(px(6.))
                .border_b_1()
                .border_color(p.line)
                .text_size(theme::fs(11.5))
                .text_color(p.text_3)
                .child(th(L("Peer", "Пир"), None))
                .child(th(L("Has", "Есть"), Some(has_w)))
                .child(th(
                    if intake {
                        L("Gives ↓", "Даёт ↓")
                    } else {
                        L("We send ↑", "Отдаём ↑")
                    },
                    Some(76.),
                )),
        );
        // Two lines: who, how much it has and how fast it is; under it where it is and how much
        // came or went in all. The rest (the port, the host's name, the transport, the flags) is
        // in the address's hint, and what can be done with it under a right click.
        let rows = self.peer_list(&shown, 46., window, cx, |i, x, cx| {
            let live = x.state == "live";
            let who = match &x.client {
                Some(c) => div().truncate().text_color(p.text).child(c.clone()),
                None => div()
                    .truncate()
                    .text_color(p.text_3)
                    .child(L("no name", "без имени")),
            };
            let has = x.progress.unwrap_or(0.).clamp(0., 1.);
            let (now, total) = if intake {
                (x.down_bps, x.downloaded_bytes)
            } else {
                (x.up_bps, x.uploaded_bytes)
            };
            let first = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .font_features(theme::tnum())
                .child(who.flex_1().min_w_0())
                .child(
                    div()
                        .w(px(has_w))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(5.))
                        .text_size(theme::fs(11.5))
                        .text_color(p.text_2)
                        .when(!narrow, |d| {
                            d.child(
                                meters::meter(has, 4., p.text, p.piece_miss)
                                    .w(px(24.))
                                    .flex_shrink_0(),
                            )
                        })
                        // One width for all, so the bars stand under each other.
                        .child(
                            div()
                                .w(px(34. * text_scale()))
                                .flex_shrink_0()
                                .flex()
                                .justify_end()
                                .whitespace_nowrap()
                                .child(percent(f64::from(has))),
                        ),
                )
                .child(
                    div()
                        .w(px(76.))
                        .flex_shrink_0()
                        .flex()
                        .justify_end()
                        .whitespace_nowrap()
                        // Nothing in place of nothing: a column of dashes reads as data.
                        .children((now > 0).then(|| speed(now))),
                );
            // The lock's place is kept on every line, so the addresses start in one column.
            let lock = if x.encrypted {
                theme::svg_icon("lock-keyhole", 12., p.green).into_any_element()
            } else {
                div().w(px(10.)).flex_shrink_0().into_any_element()
            };
            let country = x.country.as_ref().map(|c| {
                div()
                    .id(SharedString::from(format!("panel-cc-{i}")))
                    .flex_shrink_0()
                    .font_family(theme::font_mono())
                    .text_color(p.text_2)
                    .child(c.clone())
                    .tooltip(ui::tip(super::peer_extra::country_tip(c)))
            });
            let second = div()
                .flex()
                .items_center()
                .gap(px(4.))
                .text_size(theme::fs(11.))
                .text_color(p.text_3)
                .font_features(theme::tnum())
                .child(lock)
                .children(country)
                .child(
                    div()
                        .id(SharedString::from(format!("panel-addr-{i}")))
                        .debug_selector(move || format!("panel-addr-{i}"))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(theme::font_mono())
                        .child(shown_address(&x))
                        .tooltip(ui::tip(peer_tip(&x))),
                )
                // When it is called back (issue #51) says more than what it once moved.
                .children(match super::peers::call_words(&x, narrow) {
                    Some(call) => Some(
                        div()
                            .debug_selector(move || format!("panel-call-{i}"))
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .child(call),
                    ),
                    None => (total > 0)
                        .then(|| div().flex_shrink_0().whitespace_nowrap().child(bytes(total))),
                });
            let menu_peer = x.clone();
            div()
                .id(SharedString::from(format!("panel-peer-{i}")))
                .debug_selector(move || format!("panel-peer-{i}"))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        this.open_peer_menu(ev.position, &menu_peer, cx)
                    }),
                )
                .py(px(6.))
                .border_b_1()
                .border_color(p.line)
                .text_size(theme::fs(12.5))
                .line_height(theme::fs(16.))
                .when(!live, |d| d.opacity(0.6))
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(first)
                .child(second)
                .into_any_element()
        });
        body.child(head)
            .child(table.child(rows))
            .children(self.peer_menu_layer(window, p, cx))
            .into_any_element()
    }

    // ---- Overview ----------------------------------------------------------------------------

    /// The map of the pieces is worth its place only while they come or are checked.
    fn shows_pieces(&self, t: &Torrent) -> bool {
        (t.kind == Kind::Intake && !t.finished) || t.state == StateName::Checking
    }

    /// Whether the torrent has a tab of HTTP sources (Air never uses them).
    pub(super) fn has_sources(&self, t: &Torrent) -> bool {
        t.kind == Kind::Intake
            && (t.web_seeds > 0 || self.first_source.as_deref() == Some(&t.info_hash))
    }

    /// Whether the torrent does anything now; one that stands shows no empty chart and no empty
    /// map of its pieces.
    fn at_work(t: &Torrent) -> bool {
        !matches!(
            t.state,
            StateName::Paused | StateName::Done | StateName::Queued | StateName::Error
        )
    }

    fn panel_overview(
        &mut self,
        t: &Torrent,
        cause: Option<&crate::why::Why>,
        p: &Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let air = t.kind == Kind::Air;
        let downloading = !air && !t.finished;
        let mut body = div().px(px(16.)).pt(px(14.)).pb(px(18.)).flex().flex_col();
        if let Some(e) = &t.error {
            // What went wrong. The way out its error names is the wide button below.
            let again = self.mend_buttons(t, false, p, cx);
            let room = self.room_wanted(t, cx);
            body = body.child(
                div()
                    .debug_selector(|| "panel-error".into())
                    .mb(px(14.))
                    .py(px(9.))
                    .px(px(12.))
                    .rounded(theme::r(10.))
                    .bg(p.red.opacity(0.1))
                    .flex()
                    .flex_col()
                    .gap(px(9.))
                    .text_size(theme::fs(12.5))
                    .line_height(theme::fs(17.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(div().text_color(p.red).child(crate::present::engine_text(e)))
                            .children(room.map(|r| div().text_color(p.text_2).child(r))),
                    )
                    .child(again),
            );
        }
        if let Some(cause) = cause {
            body = body.child(div().mb(px(14.)).child(self.why_plate(t, cause, false, p, cx)));
        }
        // The wide button below downloads the rest: the plate offers another folder.
        if let Some(plate) = self.found_plate(t, false, p, cx) {
            body = body.child(div().mb(px(14.)).child(plate));
        }
        let mut first = true;
        let mut top = || {
            let v = if first { 0. } else { 22. };
            first = false;
            v
        };
        // What a person comes for first, the technical facts last. A download: how it goes and
        // where it lies. A film that is here: where it lies. A release in Air: its copies.
        let chart = self.has_chart(t, Self::at_work(t));
        if !downloading && !air {
            body = body.child(self.panel_where(t, p, top(), cx));
        }
        if air {
            body = body.child(self.panel_miles(t, p, top(), cx));
        }
        if chart {
            body = body.child(self.panel_chart(t, p, top(), window, cx));
        }
        if downloading {
            body = body.child(self.panel_where(t, p, top(), cx));
        } else if !air {
            body = body.child(self.panel_miles(t, p, top(), cx));
        }
        body = body.child(self.panel_facts(t, p, top(), cx));
        if air {
            body = body.child(self.panel_where(t, p, top(), cx));
        }
        let some_pieces = self.haves.as_ref().is_some_and(|h| h.bits.iter().any(|b| *b > 0));
        if self.shows_pieces(t) && (some_pieces || Self::at_work(t)) {
            body = body.child(self.panel_pieces(t, p, top()));
        }
        body = body.child(self.panel_about(t, p, top(), cx));
        body.children(self.comment_menu_layer(window, p, cx))
            .into_any_element()
    }

    /// «Вехи», the road of copies: the step being walked with its neighbours, the way to the
    /// next milestone in words, what lies past it (the answer to «а что дальше?») and what is
    /// behind, the older tenfolds folded into one line.
    fn panel_miles(
        &self,
        t: &Torrent,
        p: &Palette,
        top: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let now = unix_now();
        let at = Place::of(copies(t));
        let scale = text_scale();
        // What it has grown into: the block's one spot of colour.
        let rank = at.rank().map(|r| {
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_size(theme::fs(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text)
                .child(meters::rank_mark(
                    r,
                    true,
                    crate::views::achievements::accent(p),
                ))
                .child(r.name())
                .into_any_element()
        });

        // The milestones under the ends of their steps; the next one stands out.
        let (behind, ahead) = at.beside();
        let wide = behind.iter().chain(&ahead).any(|&m| m >= 10_000);
        let pip = if wide { 52. } else { 38. } * scale;
        let tick = |m: u32, on: bool| {
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(4.))
                .pr(px(1.))
                .whitespace_nowrap()
                .text_color(p.text_3)
                // What the next milestone makes of it stands right at its number.
                .when_some(Rank::opened_by(m).filter(|_| on), |d, r| {
                    d.child(theme::svg_icon(r.icon(), 12., p.text_3)).child(r.name())
                })
                .child(
                    div()
                        .when(on, |d| {
                            d.text_color(p.text).font_weight(FontWeight::SEMIBOLD)
                        })
                        .child(mile(m)),
                )
        };
        let ticks = div()
            .flex()
            .gap(px(meters::STEP_GAP))
            .text_size(theme::fs(10.5))
            .line_height(theme::fs(12.))
            .font_features(theme::tnum())
            .children(behind.iter().map(|&m| tick(m, false).w(px(pip)).flex_shrink_0()))
            .children(at.next.map(|m| tick(m, true).flex_1()))
            .children(ahead.iter().map(|&m| tick(m, false).w(px(pip)).flex_shrink_0()));

        let caption = |s: &str| {
            div()
                .pb(px(2.))
                .text_size(theme::fs(11.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_3)
                .child(s.to_owned())
        };
        // The numbers' column, wider on the far stretch of the road.
        let later = at.later();
        let far = (later.iter().copied().chain(t.copy_marks.iter().map(|m| m.copies)))
            .max()
            .unwrap_or(0);
        let num_w = match far {
            100_000.. => 64.,
            10_000.. => 56.,
            _ => 44.,
        } * scale;
        // A milestone's line: the number, what it makes of the torrent, and its fact.
        let line = |m: u32, reached: bool, what: AnyElement, fact: String| {
            div()
                .debug_selector(move || format!("panel-mile-{m}"))
                .flex()
                .items_center()
                .gap(px(8.))
                .min_h(theme::fs(23.))
                .text_size(theme::fs(12.))
                .font_features(theme::tnum())
                .child(
                    div()
                        .w(px(num_w))
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if reached { p.text } else { p.text_2 })
                        .child(mile(m)),
                )
                .child(div().flex_1().min_w_0().child(what))
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_color(p.text_3)
                        .child(fact),
                )
        };
        let grows = |r: Rank, reached: bool| {
            let (mark, name) = if reached {
                (p.text_2, p.text)
            } else {
                (p.text_3, p.text_2)
            };
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_color(name)
                .child(meters::rank_mark(r, reached, mark))
                .child(r.name())
                .into_any_element()
        };

        // What its share limit lets it reach; past that the way ends by the user's own choice.
        let limit = miles::stops_at(t);
        let cut = |m: u32| limit.is_some_and(|l| l < f64::from(m));
        let stop = limit.filter(|_| !at.next.is_some_and(cut) && later.iter().any(|&m| cut(m)));
        let mut next = div().flex().flex_col();
        let reachable: Vec<u32> = later.into_iter().filter(|&m| !cut(m)).collect();
        let ahead_of_it = !reachable.is_empty() || stop.is_some();
        for m in reachable {
            let left = bytes(left_to(m, t.selected_bytes, t.uploaded_bytes));
            next = next.child(line(
                m,
                false,
                Rank::opened_by(m).map_or_else(|| div().into_any_element(), |r| grows(r, false)),
                Lf!("{left} more", "ещё {left}"),
            ));
        }
        next = next.when_some(stop, |d, l| {
            d.child(
                div()
                    .text_size(theme::fs(12.))
                    .line_height(theme::fs(17.))
                    .text_color(p.text_3)
                    .child(Lf!(
                        "At {ratio} seeding stops: the limit is in Options",
                        "На\u{a0}{ratio} раздача остановится: предел задан в\u{a0}«Параметрах»",
                        ratio = ratio(l),
                    )),
            )
        });

        // The milestones behind, the newest first; those before this tenfold wait in one line.
        let marks: Vec<CopyMark> = t.copy_marks.iter().rev().copied().collect();
        let this = 10u32.pow(at.last.max(1).ilog10());
        let fresh = marks.iter().filter(|m| m.copies >= this).count();
        let older = &marks[fresh..];
        let open = self.miles_open || older.len() < 2;
        let tight = self.tight();
        let shown = if open { marks.len() } else { fresh };
        let mut reached = div().flex().flex_col();
        for (i, m) in marks.iter().enumerate().take(shown) {
            // The narrowest column has the day without its hour, and one unit of the time it took.
            let when = m.at_unix.map_or_else(
                || L("earlier", "раньше").to_owned(),
                |at| if tight { crate::format::when(at, now) } else { ago(at, now) },
            );
            // How long the way from the milestone before it took, when both days are known.
            let before = marks.get(i + 1).map_or(Some(t.added_unix), |b| b.at_unix);
            let took = m
                .at_unix
                .zip(before)
                .map(|(a, b)| a.saturating_sub(b))
                .filter(|&s| s >= 60)
                // After ten days the hours say nothing.
                .map(|s| match s {
                    0..3_600 => s,
                    3_600..86_400 if tight => s / 3_600 * 3_600,
                    86_400.. if tight || s >= 10 * 86_400 => s / 86_400 * 86_400,
                    _ => s,
                })
                .map(duration)
                .map(|s| Lf!("in {s}", "за {s}"));
            let what = match Rank::opened_by(m.copies) {
                Some(r) => grows(r, true),
                None => div()
                    .truncate()
                    .text_color(p.text_3)
                    .children(took)
                    .into_any_element(),
            };
            reached = reached.child(line(m.copies, true, what, when));
        }
        if older.len() >= 2 {
            let (from, to) = (older[older.len() - 1].copies, older[0].copies);
            let hover = p.text;
            let label = if open {
                L("Show less", "Свернуть").to_owned()
            } else {
                let n = older.len() as u64;
                Lf!(
                    "Earlier: {milestones}, {from} to {to}",
                    "Раньше: {milestones}, от {from} до {to}",
                    milestones = count(n, ["milestone", "milestones"], ["веха", "вехи", "вех"]),
                    from = mile(from),
                    to = mile(to),
                )
            };
            reached = reached.child(
                div()
                    .id("panel-miles-older")
                    .debug_selector(|| "panel-miles-older".into())
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .min_h(theme::fs(23.))
                    .text_size(theme::fs(12.))
                    .text_color(p.text_3)
                    .cursor_pointer()
                    .key_stop()
                    .hover(move |s| s.text_color(hover))
                    .child(div().min_w_0().child(label))
                    .child(theme::svg_icon_inherit(
                        if open { "chevron-up" } else { "chevron-down" },
                        12.,
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.miles_open = !this.miles_open;
                        cx.notify();
                    })),
            );
        }

        let (way, why) = miles::way(t, now);
        let help = Explain::new("pn-miles", &[Term::Miles], p);
        sec_with(L("Copies", "Копии"), Some(help), rank, top, p)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(meters::road(&at, pip, 6., p).w_full())
                    .child(ticks),
            )
            .child(
                div()
                    .text_size(theme::fs(12.))
                    .line_height(theme::fs(17.))
                    .text_color(p.text_2)
                    .font_features(theme::tnum())
                    .child(way)
                    .children(why.map(|w| div().text_color(p.text_3).child(w))),
            )
            .when(ahead_of_it, |d| {
                d.child(
                    div()
                        .pt(px(4.))
                        .child(caption(L("What comes next", "Дальше")))
                        .child(next),
                )
            })
            .when(!marks.is_empty(), |d| {
                d.child(
                    div()
                        .pt(px(4.))
                        .child(caption(L("Reached", "Пройдено")))
                        .child(reached),
                )
            })
            .into_any_element()
    }

    /// The facts the top does not already say.
    fn panel_facts(
        &self,
        t: &Torrent,
        p: &Palette,
        top: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let now = unix_now();
        // What it has of how much, its share and the time left stand at the top of the panel.
        let mut items: Vec<AnyElement> = Vec::new();
        // qBittorrent's Availability: the copies the connected peers hold between them.
        // A download has them under its pieces.
        if let Some(a) = t.availability.filter(|_| !self.shows_pieces(t)) {
            items.push(
                row_with(
                    L("Availability", "Доступность"),
                    Some(Explain::new("pn-avail-fact", &[Term::Availability], p)),
                    super::peer_extra::copies_text(a),
                    p,
                )
                .into_any_element(),
            );
        }
        let swarm: AnyElement = match t.seeders {
            Some(s) => {
                let l = t.leechers.unwrap_or(0);
                let say = |n: u32, en: [&str; 2], ru: [&str; 3]| {
                    format!("{n} {}", crate::i18n::plural(u64::from(n), en, ru))
                };
                div()
                    .child(format!(
                        "{} · {}",
                        say(s, ["seeding", "seeding"], ["раздаёт", "раздают", "раздают"]),
                        say(
                            l,
                            ["downloading", "downloading"],
                            ["качает", "качают", "качают"]
                        ),
                    ))
                    .into_any_element()
            }
            None => div()
                .text_color(p.text_3)
                .child(L("the tracker doesn't say", "трекер не сообщает"))
                .into_any_element(),
        };
        let help = Explain::new("pn-swarm", &[Term::Seed, Term::Peer], p).note(L(
            "Here is everyone the tracker counts, not only those you are connected to.",
            "Здесь все, кого насчитал трекер, а не только те, с кем вы соединены.",
        ));
        items.push(row_with(L("Swarm", "В рое"), Some(help), swarm, p).into_any_element());
        if let Some(tr) = t
            .trackers
            .iter()
            .find(|x| x.error.is_none() && x.contacted)
            .or_else(|| t.trackers.first())
        {
            items.push(
                row(
                    L("Tracker", "Трекер"),
                    // What it said has a line of its own: beside the host it was cut.
                    div()
                        .flex()
                        .flex_col()
                        .child(tr.host.clone())
                        .child(div().text_color(p.text_3).child(tracker_sub(tr))),
                    p,
                )
                .into_any_element(),
            );
        }
        let bad = t.trackers.iter().filter(|x| x.error.is_some()).count();
        if bad > 0 && t.trackers.len() > 1 {
            let amber = p.amber;
            items.push(
                row(
                    "",
                    div()
                        .id("panel-bad-trackers")
                        .text_color(amber)
                        .cursor_pointer()
                        .key_stop()
                        .underline()
                        .child(Lf!("{bad} not answering. Show", "Не отвечают: {bad}. Показать"))
                        .on_click(
                            cx.listener(|this, _, _, cx| this.turn_to(DetailsTab::Trackers, cx)),
                        ),
                    p,
                )
                .into_any_element(),
            );
        }
        items.push(row(L("Added", "Добавлена"), added_words(t.added_unix, now), p).into_any_element());
        if let Some(at) = t.finished_unix.filter(|_| t.kind == Kind::Intake) {
            items.push(row(L("Downloaded", "Скачана"), ago(at, now), p).into_any_element());
        }
        if t.seeding_secs > 0 && (t.kind == Kind::Air || t.finished) {
            items.push(
                row(L("Seeding for", "Раздаётся"), duration(t.seeding_secs), p).into_any_element(),
            );
        }
        if t.kind == Kind::Intake {
            items.push(self.seed_to_row(t, p, cx));
        }
        sec(L("Torrent", "Раздача"), None, top, p).child(rows(items, p)).into_any_element()
    }

    /// The pieces it has, and what the connected peers have of them, in words; where some piece is
    /// rare, the bar that shows which.
    fn panel_pieces(&self, t: &Torrent, p: &Palette, top: f32) -> AnyElement {
        let help = Explain::new("pn-pieces", &[Term::Piece, Term::Availability], p);
        let copies = t.availability.filter(|_| t.peers_connected > 0);
        let said = copies.map(|c| {
            if c < 1. {
                Lf!(
                    "the peers together have {percent}",
                    "у пиров вместе {percent}",
                    percent = percent(f64::from(c)),
                )
            } else {
                let n = c.floor() as u64;
                let of = count(n, ["copy", "copies"], ["копия", "копии", "копий"]);
                Lf!("the peers have {of} of each", "у пиров {of} каждого")
            }
        });
        let rare = copies.is_some_and(|c| c < 2.);
        sec_with(L("Pieces", "Куски"), Some(help), None, top, p)
            .child(self.piece_map_of(t, said, p))
            .children(rare.then(|| self.availability_bar(p)).flatten())
            .into_any_element()
    }

    /// What a download on a full disk still needs against what is free there.
    fn room_wanted(&self, t: &Torrent, cx: &mut Context<Self>) -> Option<String> {
        if !crate::views::fixes::disk_full(t) {
            return None;
        }
        let free = self.model.update(cx, |m, cx| m.free_space_of(&t.folder, cx))?;
        let disk = crate::views::fixes::disk_of(&t.folder);
        let (free, need) = (bytes(free), bytes(t.selected_bytes.saturating_sub(t.progress_bytes)));
        Some(Lf!(
            "{free} is free on disk {disk}, and {need} is still to come.",
            "На диске {disk} свободно {free}, а скачать осталось {need}.",
        ))
    }

    /// How far it is seeded after the download, changed right there.
    fn seed_to_row(&self, t: &Torrent, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let steps = [(Some(1.), "1×"), (Some(2.), "2×"), (Some(3.), "3×"), (None, "∞")];
        let same = |a: Option<f32>, b: Option<f32>| match (a, b) {
            (None, None) => true,
            (Some(a), Some(b)) => (a - b).abs() < 1e-3,
            _ => false,
        };
        let mut seg = ui::seg(p);
        for (i, (to, label)) in steps.into_iter().enumerate() {
            let of = t.clone();
            let mut b = ui::seg_button(
                SharedString::from(format!("panel-ratio-{i}")),
                label,
                same(t.ratio_limit, to),
                p,
            )
            .debug_selector(move || format!("panel-ratio-{i}"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_ratio(&of, to, cx);
            }));
            if to.is_none() {
                b = b.tooltip(ui::tip(L("no limit", "без предела")));
            }
            seg = seg.child(b);
        }
        // Another limit than these (its own, 0) is said in words over them.
        let own = (!steps.iter().any(|s| same(s.0, t.ratio_limit)))
            .then(|| super::many::seed_to(t.ratio_limit));
        let value = div()
            .debug_selector(|| "panel-seed-seg".into())
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(own)
            .child(seg.w_full());
        let label = div()
            .debug_selector(|| "panel-seed-label".into())
            .flex_shrink_0()
            .text_color(p.text_2)
            .child(L("Seed up to", "Раздавать до"));
        let row = div()
            .debug_selector(|| "panel-seed-to".into())
            .py(px(6.))
            .border_b_1()
            .border_color(p.line)
            .text_size(theme::fs(12.5));
        if self.tight() {
            row.flex().flex_col().gap(px(6.)).child(label).child(value).into_any_element()
        } else {
            row.flex()
                .items_center()
                .gap(px(12.))
                .child(label.w(px(label_w())))
                .child(value.flex_1().min_w_0())
                .into_any_element()
        }
    }

    /// How many files it has and how many of them are wanted; a press opens them.
    fn files_row(
        &self,
        t: &Torrent,
        files: &[crate::api::FileRow],
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (all, wanted) = (files.len(), files.iter().filter(|f| f.included).count());
        let mut said = if wanted == all {
            count(all as u64, ["file", "files"], ["файл", "файла", "файлов"])
        } else {
            Lf!("{wanted} of {all} chosen", "выбрано {wanted} из {all}")
        };
        if t.selected_bytes != t.total_bytes {
            let (a, b) = (bytes(t.selected_bytes), bytes(t.total_bytes));
            said += &Lf!(" · {a} of {b}", " · {a} из {b}");
        }
        let open = ib("panel-to-files".into(), "chevron-right", L("Show the files", "Показать файлы"), p)
            .debug_selector(|| "panel-to-files".into())
            .on_click(cx.listener(|this, _, _, cx| this.turn_to(DetailsTab::Files, cx)))
            .into_any_element();
        let value = div().text_color(p.text).font_features(theme::tnum()).child(said);
        line(L("Files", "Файлы"), value.into_any_element(), vec![open], self.tight(), p)
    }

    /// Where it lies: the folder, and its file, or how many there are.
    pub(super) fn panel_where(
        &self,
        t: &Torrent,
        p: &Palette,
        top: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (f1, f2) = (t.folder.clone(), t.folder.clone());
        let tight = self.tight();
        let line = |label: &str, value, buttons| line(label, value, buttons, tight, p);
        let mut items = vec![line(
            L("Folder", "Папка"),
            mono("panel-folder-path", t.folder.clone(), p),
            vec![
                ib(
                    "panel-reveal".into(),
                    "folder-open",
                    L("Open folder", "Открыть папку"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let f = f1.clone();
                    this.fire(
                        L("Couldn't open the folder", "Не удалось открыть папку"),
                        move |b| b.reveal(&f),
                        cx,
                    );
                }))
                .into_any_element(),
                ib(
                    "panel-copy-path".into(),
                    if self.path_copied { "check" } else { "copy" },
                    L("Copy the path", "Скопировать путь"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(f2.clone()));
                    this.flash(|this, v| this.path_copied = v, cx);
                }))
                .into_any_element(),
            ],
        )];
        if let Some(f) = self
            .files
            .as_ref()
            .filter(|f| f.len() == 1)
            .and_then(|f| f.first())
        {
            let name = f.path.last().cloned().unwrap_or_default();
            items.push(line(
                L("File", "Файл"),
                div()
                    .id("panel-file")
                    .flex()
                    .gap(px(6.))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_color(p.text_3)
                            .font_features(theme::tnum())
                            .child(bytes(f.length)),
                    )
                    .tooltip(ui::tip(f.path.join(std::path::MAIN_SEPARATOR_STR)))
                    .into_any_element(),
                Vec::new(),
            ));
        }
        if let Some(files) = self.files.as_ref().filter(|f| f.len() > 1) {
            items.push(self.files_row(t, files, p, cx));
        }
        sec(L("Location", "Где лежит"), None, top, p)
            .child(rows(items, p))
            .into_any_element()
    }

    /// The technical rest: the hash, the links and the facts of the .torrent file.
    fn panel_about(&self, t: &Torrent, p: &Palette, top: f32, cx: &mut Context<Self>) -> AnyElement {
        let (h1, h2, h3) = (t.info_hash.clone(), t.info_hash.clone(), t.info_hash.clone());
        let (folder, name) = (t.folder.clone(), t.name.clone());
        let tight = self.tight();
        let line = |label: &str, value, buttons| line(label, value, buttons, tight, p);
        let mut items: Vec<AnyElement> = Vec::new();
        items.push(line(
            L("Hash", "Хеш"),
            mono("panel-hash", t.info_hash.clone(), p),
            vec![
                ib(
                    "panel-copy-hash".into(),
                    if self.hash_copied { "check" } else { "copy" },
                    L("Copy hash", "Скопировать хеш"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(h1.clone()));
                    this.flash(|this, v| this.hash_copied = v, cx);
                }))
                .into_any_element(),
            ],
        ));
        items.push(line(
            L("Link", "Ссылка"),
            div()
                .truncate()
                .text_color(p.text_2)
                .child("magnet, .torrent")
                .into_any_element(),
            vec![
                ib(
                    "panel-magnet".into(),
                    if self.magnet_copied {
                        "check"
                    } else {
                        "magnet"
                    },
                    L("Copy magnet link", "Скопировать magnet-ссылку"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.copy_magnet(h2.clone(), cx)))
                .into_any_element(),
                ib(
                    "panel-save-torrent".into(),
                    "save",
                    L("Save .torrent…", "Сохранить .torrent…"),
                    p,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.save_torrent(h3.clone(), &folder, &name, cx)
                }))
                .into_any_element(),
            ],
        ));
        let title = L("About the torrent", "О торренте");
        let Some(info) = &self.info else {
            return sec(title, None, top, p).child(rows(items, p)).into_any_element();
        };
        if let Some(at) = info.creation_unix {
            let d = local(at);
            items.push(
                row(
                    L("Created", "Создана"),
                    format!(
                        "{} {}",
                        crate::format::day(d.date_naive()),
                        chrono::Datelike::year(&d)
                    ),
                    p,
                )
                .into_any_element(),
            );
        }
        if let Some(by) = &info.created_by {
            items.push(row(L("Created with", "Чем создана"), by.clone(), p).into_any_element());
        }
        let pieces = count(
            u64::from(info.pieces),
            ["piece", "pieces"],
            ["кусок", "куска", "кусков"],
        );
        let len = bytes(info.piece_length);
        items.push(
            row(
                L("Pieces", "Куски"),
                Lf!("{pieces} of {len}", "{pieces} по {len}"),
                p,
            )
            .into_any_element(),
        );
        if t.web_seeds > 0 {
            items.push(
                row(
                    L("HTTP sources", "HTTP-источники"),
                    t.web_seeds.to_string(),
                    p,
                )
                .into_any_element(),
            );
        }
        if info.private {
            let what = L("yes: no DHT and no peer exchange", "да: без DHT и обмена пирами");
            items.push(row(L("Private", "Закрытая"), what, p).into_any_element());
        }
        for (k, v) in super::v2::v2_facts(&t.info_hash, info) {
            items.push(row(k, v, p).into_any_element());
        }
        // The comment under its label, the column's whole width: beside a 96 px label a link of
        // a tracker's forum would break into a letter or two a line.
        if let Some(c) = self.comment_text("pn-comment", p, cx) {
            items.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .py(px(6.))
                    .border_b_1()
                    .border_color(p.line)
                    .text_size(theme::fs(12.5))
                    .line_height(theme::fs(17.))
                    .child(div().text_color(p.text_2).child(L("Comment", "Комментарий")))
                    .child(div().text_color(p.text).child(c))
                    .into_any_element(),
            );
        }
        sec(title, None, top, p).child(rows(items, p)).into_any_element()
    }
}

/// The address of a peer without its port, which tells nobody anything (the hint has it): whole
/// where the host's name was cut. An I2P peer goes by the short form of its name.
fn shown_address(x: &crate::api::PeerDetail) -> String {
    if x.addr.ends_with(".b32.i2p") {
        return x.host.clone().unwrap_or_else(|| x.addr.clone());
    }
    match x.addr.parse::<std::net::SocketAddr>() {
        Ok(at) => at.ip().to_string(),
        Err(_) => x.addr.clone(),
    }
}

/// A peer's row tooltip in the narrow panel: its address and what the wide tables show in
/// their own columns (relevance, contribution, files, flags).
fn peer_tip(x: &crate::api::PeerDetail) -> String {
    use super::peer_extra::{files_text, pct1};
    // The transport too: the line leaves it out.
    let mut lines = vec![match x.conn_kind.as_deref() {
        Some(k) if k.eq_ignore_ascii_case("utp") => format!("{} · uTP", x.addr),
        Some(k) => format!("{} · {}", x.addr, k.to_uppercase()),
        None => x.addr.clone(),
    }];
    if let Some(h) = &x.host {
        lines.push(h.clone());
    }
    lines.extend(super::peers::call_words(x, false));
    if let Some(r) = x.relevance {
        lines.push(Lf!("Relevance {percent}", "Нужность {percent}", percent = pct1(f64::from(r))));
    }
    if x.uploaded_bytes > 0 {
        let c = pct1(f64::from(x.contribution));
        lines.push(Lf!("Our contribution {c}", "Наш вклад {c}"));
    }
    let files = files_text(x);
    if !files.is_empty() {
        lines.push(Lf!("Files: {files}", "Файлы: {files}"));
    }
    if !x.flags.is_empty() {
        lines.push(super::peer_extra::flags_legend(&x.flags));
    }
    lines.join("\n")
}

/// How wide the strip of these tabs is with `gap` between them.
fn strip_width(tabs: &[(DetailsTab, f32)], gap: f32) -> f32 {
    tabs.iter().map(|t| t.1).sum::<f32>() + gap * tabs.len().saturating_sub(1) as f32
}

/// The tabs that stay in the strip of a column too narrow for all of them, in the strip's order:
/// the open one and, of the others, the most wanted that fit beside «Ещё».
fn tabs_beside_more(
    tabs: &[(DetailsTab, f32)],
    open: DetailsTab,
    gap: f32,
    more: f32,
    room: f32,
) -> Vec<DetailsTab> {
    /// From the most wanted to the least.
    const WANTED: [DetailsTab; 7] = [
        DetailsTab::Overview,
        DetailsTab::Files,
        DetailsTab::Options,
        DetailsTab::Peers,
        DetailsTab::Trackers,
        DetailsTab::Journal,
        DetailsTab::Sources,
    ];
    let width = |k: DetailsTab| tabs.iter().find(|t| t.0 == k).map(|t| t.1 + gap);
    let mut left = room - more - width(open).unwrap_or(0.);
    let mut kept = vec![open];
    for k in WANTED.into_iter().filter(|k| *k != open) {
        if let Some(w) = width(k).filter(|w| *w <= left) {
            left -= w;
            kept.push(k);
        }
    }
    tabs.iter().map(|t| t.0).filter(|k| kept.contains(k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_it_was_added_is_said_once() {
        let _g = crate::i18n::TEST_LOCK.lock();
        crate::i18n::set_lang(crate::i18n::Lang::Ru);
        let now = 1_800_000_000;
        let days = |s: &str| ["сегодня", "вчера", "янв"].iter().filter(|d| s.contains(**d)).count();
        for back in [10, 600, 3 * 3600, 20 * 3600, 5 * 86_400] {
            let said = added_words(now - back, now);
            assert!(days(&said) <= 1 && !said.contains('·'), "{said}");
        }
        assert!(added_words(now - 3 * 3600, now).contains(" в "), "the hour, while it says something");
        crate::i18n::set_lang(crate::i18n::Lang::En);
    }

    #[test]
    fn a_peer_goes_by_its_address_without_the_port() {
        let of = |addr: &str, host: Option<&str>| {
            shown_address(&crate::api::PeerDetail {
                addr: addr.into(),
                host: host.map(Into::into),
                ..Default::default()
            })
        };
        assert_eq!(of("213.31.170.240:51413", Some("213-31-170-240.pool.example")), "213.31.170.240");
        assert_eq!(of("[2001:db8::7]:6881", None), "2001:db8::7");
        assert_eq!(of("cpfrxck5abcqrkq.b32.i2p", Some("cpfrxck5…qrkq.b32.i2p")), "cpfrxck5…qrkq.b32.i2p");
        assert_eq!(of("odd", None), "odd");
    }

    #[test]
    fn files_have_a_tab_only_when_there_are_several() {
        assert!(!shown_tabs(None, false).contains(&DetailsTab::Files));
        assert!(!shown_tabs(Some(1), false).contains(&DetailsTab::Files));
        // A torrent without HTTP sources has no tab of them.
        assert!(!shown_tabs(Some(1), false).contains(&DetailsTab::Sources));
        assert!(shown_tabs(Some(1), true).contains(&DetailsTab::Sources));
        assert!(shown_tabs(Some(3), false).contains(&DetailsTab::Files));
        assert_eq!(
            shown_tabs(Some(1), false)[..2],
            [DetailsTab::Overview, DetailsTab::Journal]
        );
        assert_eq!(shown_tabs(Some(3), false)[1], DetailsTab::Files, "wanted most after it");
    }

    /// In a narrow column the words stay words: the open tab always, the others by how often
    /// they are wanted, in the strip's own order.
    #[test]
    fn what_does_not_fit_goes_under_more() {
        use DetailsTab::*;
        let tabs = DetailsTab::SHOWN.map(|k| (k, 50.));
        // 40 for «Ещё», then 60 for each with its gap.
        let of = |open, room| tabs_beside_more(&tabs, open, 10., 40., room);
        assert_eq!(of(Overview, 220.), [Overview, Files, Options]);
        assert_eq!(of(Overview, 219.), [Overview, Files]);
        assert_eq!(of(Journal, 220.), [Overview, Files, Journal]);
        assert_eq!(of(Sources, 100.), [Sources]);
        assert_eq!(of(Sources, 10.), [Sources], "whatever the room");
        assert_eq!(of(Overview, 460.).len(), 7);
        assert_eq!(strip_width(&tabs, 10.), 410.);
        // A torrent of one file has no such tab, and none stands in for it.
        let one: Vec<_> = tabs.into_iter().filter(|t| t.0 != Files).collect();
        assert_eq!(tabs_beside_more(&one, Overview, 10., 40., 220.), [Overview, Peers, Options]);
    }

    /// «Ярко только по делу»: the wide button names what it does now, and only a finished
    /// download's folder and an error's way out wear the accent.
    #[test]
    fn the_wide_button_follows_the_state_and_is_loud_only_when_needed() {
        use crate::views::list::sort::tests::torrent;
        let at = |kind, state, finished| {
            let mut t = torrent("x", kind, state);
            t.finished = finished;
            MainAct::of(&t)
        };
        assert_eq!(at(Kind::Intake, StateName::Downloading, false), MainAct::Pause);
        assert_eq!(at(Kind::Intake, StateName::Queued, false), MainAct::Pause);
        assert_eq!(at(Kind::Intake, StateName::Paused, false), MainAct::Resume);
        assert_eq!(at(Kind::Intake, StateName::Seeding, true), MainAct::Pause);
        assert_eq!(at(Kind::Intake, StateName::Paused, true), MainAct::OpenFolder);
        assert_eq!(at(Kind::Intake, StateName::Done, true), MainAct::OpenFolder);
        assert_eq!(at(Kind::Air, StateName::Seeding, true), MainAct::Pause);
        // Air's files are its own: a stopped seed starts again.
        assert_eq!(at(Kind::Air, StateName::Paused, true), MainAct::Resume);
        assert_eq!(at(Kind::Air, StateName::Error, true), MainAct::Mend);
        assert_eq!(at(Kind::Intake, StateName::Error, false), MainAct::Mend);
        // A part of its files found in a folder: it goes on only by downloading the rest there.
        let mut part = torrent("p", Kind::Intake, StateName::Paused);
        part.found_part = Some(Default::default());
        assert_eq!(MainAct::of(&part), MainAct::Rest);
        for (act, loud) in [
            (MainAct::Pause, false),
            (MainAct::Resume, false),
            (MainAct::OpenFolder, true),
            (MainAct::Mend, true),
            (MainAct::Rest, true),
        ] {
            assert_eq!(act.loud(), loud, "{act:?}");
        }
    }
}
