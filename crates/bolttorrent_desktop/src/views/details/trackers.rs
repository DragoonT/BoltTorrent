//! The Trackers tab: a verdict first (do they answer), with the button that asks them now; then
//! each tracker with its sign, what it last said, the swarm it counted and when it is asked next:
//! a table in Classic's wide pane (`tracker_table.rs`), a line under the name elsewhere.
//! Its address is in the hint of its name, its bin at the end of the line. The box for new ones
//! opens when it is asked for.

use gpui_kit::Focusable as _;
use gpui_kit::{
    AnyElement, AsyncApp, Context, Div, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, WeakEntity,
    Window, div, prelude::FluentBuilder as _, px,
};

use crate::views::after::After as _;
use crate::views::list::viewport::line_key;
use crate::theme::Words as _;
use crate::{
    api::{Kind, RemovedTracker, StateName, Torrent, Tracker, TrackerRow},
    format::duration,
    i18n::{L, Lf, count, plural},
    present::{TrackerState, human_error, tracker_summary},
    theme::{self, Palette, glyph},
};

use super::{
    DetailsView, tracker_table,
    trackers_picked::{Trackers, lines_of},
    ui::{self, Variant, button, icon_button},
};

/// The second line of a tracker: its error in plain words, or when it last answered.
pub fn tracker_sub(x: &Tracker) -> String {
    if x.updating {
        return L("updating…", "обновляется…").to_owned();
    }
    if let Some(e) = &x.error {
        return human_error(e);
    }
    match x.last_ok_secs {
        Some(s) if s < 60 => L("replied just now", "ответил только что").to_owned(),
        Some(s) => {
            let d = duration(s);
            Lf!("replied {d} ago", "ответил {d} назад")
        }
        None if x.contacted => L("waiting for a reply", "ждём ответа").to_owned(),
        None => L("not contacted yet", "ещё не спрашивали").to_owned(),
    }
}

/// [`tracker_sub`] where the tracker's name stands beside it: an error names it again.
pub(super) fn short_error(x: &Tracker) -> String {
    let said = tracker_sub(x);
    said.strip_prefix(&format!("{}{}", x.host, crate::i18n::colon())).map(str::to_owned).unwrap_or(said)
}

/// What the words of a tracker leave out: when it answered, or its error in its own words, a
/// warning, and why "Announce now" waits.
pub(super) fn status_hint(x: &Tracker) -> String {
    let said = x.error.clone().unwrap_or_else(|| tracker_sub(x).into());
    let why = x.waits_by_hand.then(|| {
        L(
            "The tracker does not want to be asked sooner. BoltTorrent asks it as soon as it may.",
            "Трекер просит не обращаться к нему раньше. BoltTorrent спросит его, как только будет можно.",
        )
        .into()
    });
    std::iter::once(said).chain(x.warning.clone()).chain(why).collect::<Vec<_>>().join("\n")
}

/// "Announce now" was pressed, and the tracker allows it later (issue #152): until when it waits.
pub(super) fn waits_words(x: &Tracker) -> Option<String> {
    let d = duration(x.next_announce_secs.filter(|_| x.waits_by_hand && !x.updating)?);
    Some(Lf!("Waits, the tracker allows it in {d}", "Ждёт: трекер разрешит через {d}"))
}

/// What to say after "Announce now" for these torrents: that they are asked, or, when not one of
/// their trackers allows it now, when the first of them does.
pub(crate) fn announce_said<'a>(torrents: impl IntoIterator<Item = &'a Torrent>) -> String {
    held_back(torrents)
        .unwrap_or_else(|| L("Asking the trackers now", "Спрашиваем трекеры сейчас").to_owned())
}

/// The second half of [`announce_said`]; None: somebody is asked now.
pub(crate) fn held_back<'a>(torrents: impl IntoIterator<Item = &'a Torrent>) -> Option<String> {
    let mut soonest = None;
    for x in torrents.into_iter().flat_map(|t| &t.trackers) {
        if !x.holds_back() {
            return None;
        }
        soonest = Some(soonest.map_or(x.min_announce_secs, |s: u32| s.min(x.min_announce_secs)));
    }
    let d = duration(u64::from(soonest?));
    Some(Lf!(
        "The trackers allow it only in {d}. BoltTorrent will ask them then.",
        "Трекеры разрешат это только через {d}. Тогда BoltTorrent и\u{a0}спросит их.",
    ))
}

/// Under the name of a tracker: the swarm it counted while it works, or that it tells no numbers
/// and what it sent; else what is wrong with it.
fn line_of(x: &Tracker) -> String {
    if x.state() != TrackerState::Working {
        return short_error(x);
    }
    match (x.seeders, x.sent_peers) {
        (Some(s), _) => {
            let l = x.leechers.unwrap_or(0);
            Lf!(
                "{s} seeding · {l} downloading",
                "{s} {ru_word} · {l} {ru_word2}",
                ru_word = plural(u64::from(s), ["", ""], ["раздаёт", "раздают", "раздают"]),
                ru_word2 = plural(u64::from(l), ["", ""], ["качает", "качают", "качают"]),
            )
        }
        (None, Some(n)) if x.silent() => Lf!(
            "doesn't report numbers · sent {peers}",
            "не сообщает чисел · прислал {peers}",
            peers = count(u64::from(n), ["peer", "peers"], ["пира", "пиров", "пиров"]),
        ),
        (None, None) if x.silent() => L("doesn't report numbers", "не сообщает чисел").to_owned(),
        _ => short_error(x),
    }
}

/// How the trackers of a torrent do, in a sentence.
fn verdict(t: &Torrent, dht: bool) -> String {
    let n = t.trackers.len();
    if n == 0 {
        return match (t.private, dht) {
            (true, _) => L(
                "No trackers, and a private torrent finds no peers without one.",
                "Трекеров нет, а без них закрытая раздача пиров не найдёт.",
            ),
            (_, true) => L(
                "No trackers. Peers are looked for through the DHT.",
                "Трекеров нет. Пиров ищем через DHT.",
            ),
            (_, false) => L(
                "No trackers, and the DHT is off: there is nowhere to ask for peers.",
                "Трекеров нет, и DHT выключен: спросить о пирах негде.",
            ),
        }
        .to_owned();
    }
    if !matches!(t.state, StateName::Seeding | StateName::Downloading | StateName::Checking) {
        return if t.state == StateName::Paused {
            L("Not contacted while paused.", "На паузе трекеры не опрашиваются.")
        } else {
            L("Not contacted now.", "Сейчас трекеры не опрашиваются.")
        }
        .to_owned();
    }
    let s = tracker_summary(&t.trackers);
    match s.state {
        TrackerState::Working if s.working == n && n > 1 => {
            let of = plural(n as u64, [""; 2], ["трекер", "трекера", "трекеров"]);
            Lf!("All {n} trackers respond.", "Все {n} {of} отвечают.")
        }
        TrackerState::Working if n > 1 => {
            let k = s.working;
            let answer = plural(k as u64, [""; 2], ["Отвечает", "Отвечают", "Отвечают"]);
            let of = plural(k as u64, [""; 2], ["трекер", "трекера", "трекеров"]);
            Lf!("{k} of {n} trackers respond.", "{answer} {k} {of} из {n}.")
        }
        TrackerState::Working => L("The tracker responds.", "Трекер отвечает.").to_owned(),
        TrackerState::Updating => L("Asking them…", "Спрашиваем…").to_owned(),
        TrackerState::NotContacted => {
            L("Not contacted yet.", "Ещё не опрашивались.").to_owned()
        }
        TrackerState::NotWorking | TrackerState::Disabled if n > 1 => {
            L("No tracker responds.", "Ни один трекер не отвечает.").to_owned()
        }
        TrackerState::NotWorking | TrackerState::Disabled => {
            L("The tracker does not respond.", "Трекер не отвечает.").to_owned()
        }
    }
}

/// The sign of a tracker's state; amber only where it fails.
pub(super) fn sign(x: &Tracker, p: &Palette) -> Div {
    let (icon, color, solid) = match x.state() {
        TrackerState::Working => ("circle-check", p.text_3, false),
        TrackerState::NotWorking => ("triangle-alert", p.amber, true),
        TrackerState::Updating => ("refresh-cw", p.text_3, false),
        TrackerState::NotContacted | TrackerState::Disabled => ("circle-dashed", p.text_3, false),
    };
    // As high as the line of the name beside it.
    div()
        .flex_shrink_0()
        .h(theme::fs(20.))
        .flex()
        .items_center()
        .child(theme::svg_icon_as(icon, 16., color, solid))
}

impl DetailsView {
    /// Takes a tracker off the torrent, by its address, and offers it back in a toast.
    fn remove_tracker(&mut self, hash: String, row: &TrackerRow, cx: &mut Context<Self>) {
        let (h, id, url) = (hash.clone(), row.id, row.url.clone());
        let task = self.call(
            L("Couldn't remove the tracker", "Не удалось убрать трекер"),
            move |b| b.swarm().remove_tracker(&h, id),
            cx,
        );
        cx.after(task, move |this, gone, cx| {
            if this.hash.as_deref() == Some(hash.as_str()) {
                this.load_trackers(cx);
            }
            if let Some(gone) = gone {
                this.offer_tracker(hash, &url, gone, cx);
            }
        });
    }

    /// "Tracker … removed" with «Undo»: back to the place it had.
    fn offer_tracker(
        &mut self,
        hash: String,
        url: &str,
        gone: RemovedTracker,
        cx: &mut Context<Self>,
    ) {
        let host = bolttorrent_core::host_of(url);
        self.offer_back(
            Lf!("Tracker {host} removed", "Трекер {host} убран"),
            L(
                "Couldn't put the tracker back",
                "Не удалось вернуть трекер",
            ),
            hash.clone(),
            move |s| s.restore_tracker(&hash, gone.clone()),
            Self::load_trackers,
            cx,
        );
    }

    pub(super) fn render_trackers(
        &mut self,
        t: &Torrent,
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Each tracker stands here once, its address behind its name. Only an address with no
        // line of its own is listed under them.
        let own: Vec<Option<(usize, TrackerRow)>> = own_rows(t, self.tracker_rows.as_deref());
        let shown: Vec<u64> = own.iter().flatten().map(|(_, r)| r.id).collect();
        let dht = self.model.read(cx).snap.as_deref().is_some_and(|s| match t.kind {
            Kind::Air => s.settings.dht,
            Kind::Intake => s.settings.intake_dht,
        });
        let (h, said) = (t.info_hash.clone(), announce_said([t]));
        let ask = (!t.trackers.is_empty()).then(|| {
            button(
                "dt-announce",
                Variant::Ghost,
                true,
                Some(glyph::ANNOUNCE),
                L("Announce now", "Обновить трекеры"),
                false,
                p,
            )
            .debug_selector(|| "dt-announce".into())
            .on_click(cx.listener(move |this, _, _, cx| {
                let h = h.clone();
                this.fire_then_toast(
                    L("Couldn't announce", "Не удалось обратиться к трекерам"),
                    move |s| s.reannounce(&h),
                    said.clone(),
                    cx,
                );
            }))
        });
        let top = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x(px(10.))
            .gap_y(px(8.))
            .pb(px(12.))
            .child(
                div()
                    .debug_selector(|| "dt-verdict".into())
                    .min_w_0()
                    .text(13., 18.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .child(verdict(t, dht)),
            )
            .children(ask);
        let editor = self.render_tracker_editor(t, &shown, window, p, cx);
        // Classic's pane, where there is room for the numbers under one another.
        let pane = self.pane_width(window, cx);
        let wide = self.docked && !self.panel && pane >= tracker_table::least_width();
        let wide = wide && !t.trackers.is_empty();
        self.extra.trackers_by = wide.then(|| self.model.read(cx).prefs.layout.trackers);
        if wide {
            let table = self.tracker_table(t, &own, pane, window, p, cx);
            return div()
                .pt(px(14.))
                .pb(px(20.))
                .col()
                .child(top.px(px(16.)).pb(px(6.)))
                .child(self.pick_keys::<Trackers>(table, cx))
                .child(div().px(px(16.)).child(editor))
                .into_any_element();
        }
        let known = lines_of(t);
        let key = |i: usize| line_key(&known[i]);
        let rows = self.lines_in_sight(&self.tracker_lines, known.len(), 52., key, window, cx, |i, cx| {
            let x = &t.trackers[i];
            let (h, own) = (t.info_hash.clone(), own[i].clone());
            let address = own.as_ref().map_or(&*x.host, |(_, r)| &r.url).to_owned();
            let next = waits_words(x).or_else(|| {
                let d = duration(x.next_announce_secs.filter(|_| !x.updating)?);
                Some(Lf!("in {d}", "через {d}"))
            });
            let sub = div()
                .id(SharedString::from(format!("dt-tr-sub-{i}")))
                .flex_auto()
                .min_w_0()
                .line_clamp(2)
                .text_ellipsis()
                .font_features(theme::tnum())
                .child(line_of(x))
                .tooltip(ui::tip(status_hint(x)));
            let row = div()
                .id(SharedString::from(format!("dt-tr-line-{i}")))
                .debug_selector(move || format!("dt-tr-line-{i}"));
            // Its ground reaches the panel's edges, the words stay where they are.
            self.picks::<Trackers>(row, known[i].clone(), p, cx).mx(px(-16.)).px(px(16.)).child(
                div()
                    .py(px(7.))
                    .flex()
                    .gap(px(8.))
                    .border_b_1()
                    .border_color(p.line)
                    .child(sign(x, p))
                    .child(
                        div()
                            .rest()
                            .col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .row(10.)
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("dt-tr-host-{i}")))
                                            .rest()
                                            .truncate()
                                            .line_height(theme::fs(20.))
                                            .text_color(p.text)
                                            .child(SharedString::from(x.host.clone()))
                                            .tooltip(ui::tip(address)),
                                    )
                                    .children(own.map(|(index, row)| {
                                        self.remove_tracker_button(h, index, row, false, p, cx).my(px(-4.))
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x(px(10.))
                                    .text(12., 17.)
                                    .text_color(p.text_3)
                                    .child(sub)
                                    .children(next.map(|n| {
                                        div()
                                            .flex_shrink_0()
                                            .whitespace_nowrap()
                                            .font_features(theme::tnum())
                                            .child(n)
                                    })),
                            ),
                    ),
            )
            .into_any_element()
        });
        let list = div()
            .col()
            .when(!t.trackers.is_empty(), |d| d.border_t_1().border_color(p.line))
            .text(13., 18.6)
            .child(rows);
        div()
            .max_w(px(760.))
            .pt(px(14.))
            .px(px(16.))
            .pb(px(20.))
            .col()
            .child(top)
            .child(self.pick_keys::<Trackers>(list, cx))
            .child(editor)
            .into_any_element()
    }

    /// The bin of a tracker's address: `index` is its place among the addresses.
    pub(super) fn remove_tracker_button(
        &self,
        h: String,
        index: usize,
        row: TrackerRow,
        small: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let url = row.url.clone();
        icon_button(
            SharedString::from(format!("dt-url-rm-{index}")),
            glyph::DELETE,
            small,
            &Lf!("Remove {url}", "Убрать {url}"),
            p,
        )
        .debug_selector(move || format!("dt-url-rm-{index}"))
        .on_click(cx.listener(move |this, ev: &gpui_kit::ClickEvent, _, cx| {
            // Not the line's click as well.
            cx.stop_propagation();
            // The second click of a double one lands on the tracker that moved up into this
            // place.
            if ev.click_count() < 2 {
                this.remove_tracker(h.clone(), &row, cx);
            }
        }))
    }

    /// The addresses without a line of their own above (`shown` have one), and the ways to add:
    /// trackers, whose box opens on being asked for, and the first HTTP source.
    fn render_tracker_editor(
        &mut self,
        t: &Torrent,
        shown: &[u64],
        window: &Window,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut col = div().mt(px(12.)).col().gap(px(8.));
        for (index, r) in self.tracker_rows.iter().flatten().enumerate() {
            if shown.contains(&r.id) {
                continue;
            }
            col = col.child(
                div()
                    .row(8.)
                    .min_w_0()
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-url-{index}")))
                            .rest()
                            .truncate()
                            .font_family(theme::font_mono())
                            .text_size(theme::fs(12.))
                            .child(r.url.clone())
                            .tooltip(ui::tip(r.url.clone())),
                    )
                    .child(self.remove_tracker_button(t.info_hash.clone(), index, r.clone(), false, p, cx)),
            );
        }
        if self.extra.adding_trackers
            && let Some(i) = &self.inputs
        {
            let state = i.trackers.clone();
            let text = state.read(cx).value().to_string();
            let urls: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
            let focused = state.read(cx).focus_handle(cx).is_focused(window);
            let empty = urls.is_empty();
            let h = t.info_hash.clone();
            let mut add = button(
                "dt-add-trackers",
                Variant::Primary,
                true,
                None,
                L("Add", "Добавить"),
                empty,
                p,
            );
            if !empty {
                add = add.on_click(cx.listener(move |this, _, _, cx| {
                    let (hash, h, urls) = (h.clone(), h.clone(), urls.clone());
                    let task = this.call(
                        L("Couldn't add the trackers", "Не удалось добавить трекеры"),
                        move |b| b.swarm().add_trackers(&h, urls),
                        cx,
                    );
                    cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                        if task.await.is_some() {
                            let _ = this.update(cx, |this, cx| {
                                // Another torrent's box by now keeps what is typed in it.
                                if this.hash.as_deref() == Some(hash.as_str()) {
                                    this.clear_trackers_box = true;
                                    this.extra.adding_trackers = false;
                                    this.load_trackers(cx);
                                    cx.notify();
                                }
                            });
                        }
                    })
                    .detach();
                }));
            }
            let cancel = button(
                "dt-add-cancel",
                Variant::Ghost,
                true,
                None,
                L("Cancel", "Отмена"),
                false,
                p,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.clear_trackers_box = true;
                this.extra.adding_trackers = false;
                cx.notify();
            }));
            return col
                .child(ui::textarea(&state, focused, p))
                .child(div().flex().justify_end().gap(px(8.)).child(cancel).child(add))
                .into_any_element();
        }
        let mut ways = div().flex().flex_wrap().gap(px(8.)).child(
            button(
                "dt-new-trackers",
                Variant::Ghost,
                true,
                Some(glyph::ADD),
                L("Add trackers…", "Добавить трекеры…"),
                false,
                p,
            )
            .debug_selector(|| "dt-new-trackers".into())
            .on_click(cx.listener(|this, _, window, cx| {
                this.extra.adding_trackers = true;
                if let Some(i) = &this.inputs {
                    let f = i.trackers.focus_handle(cx);
                    window.focus(&f, cx);
                }
                cx.notify();
            })),
        );
        // The tab of HTTP sources shows once there is one; the way to the first is here.
        if t.kind == Kind::Intake && !self.has_sources(t) {
            let h = t.info_hash.clone();
            ways = ways.child(
                button(
                    "dt-first-source",
                    Variant::Quiet,
                    true,
                    Some(glyph::ADD),
                    L("Add an HTTP source…", "Добавить HTTP-источник…"),
                    false,
                    p,
                )
                .debug_selector(|| "dt-first-source".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.first_source = Some(h.clone());
                    this.turn_to(super::DetailsTab::Sources, cx);
                })),
            );
        }
        col.child(ways).into_any_element()
    }
}

/// The address behind each tracker's line with its place among the addresses, where it is plain
/// which one that is: one line and one address with that host.
pub(super) fn own_rows(t: &Torrent, rows: Option<&[TrackerRow]>) -> Vec<Option<(usize, TrackerRow)>> {
    let rows = rows.unwrap_or_default();
    t.trackers
        .iter()
        .map(|x| {
            let mut of_host = rows
                .iter()
                .enumerate()
                .filter(|(_, r)| *bolttorrent_core::host_of(&r.url) == *x.host);
            let one = of_host.next().filter(|_| of_host.next().is_none())?;
            let alone = t.trackers.iter().filter(|y| y.host == x.host).count() == 1;
            alone.then(|| (one.0, one.1.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, own_lang, set_lang};

    /// Issue #152: what is said after "Announce now", and what the tab says while it waits.
    #[test]
    fn an_announce_that_waits_is_said_only_when_nobody_is_asked() {
        use crate::views::list::sort::tests::torrent;
        let _g = own_lang();
        set_lang(Lang::En);
        let held = |secs| Tracker { min_announce_secs: secs, next_announce_secs: Some(1700), ..tr() };
        let mut t = torrent("a", Kind::Intake, StateName::Seeding);
        t.trackers = vec![held(480), held(600)];
        let said = "The trackers allow it only in 8\u{a0}min. BoltTorrent will ask them then.";
        assert_eq!(announce_said([&t]), said);
        // One that may be asked is asked; so is one that failed.
        t.trackers[0].min_announce_secs = 0;
        assert_eq!(announce_said([&t]), "Asking the trackers now");
        t.trackers[0] = Tracker { error: Some("down".into()), ..held(480) };
        assert_eq!(held_back([&t]), None);
        t.trackers.clear();
        assert_eq!(held_back([&t]), None);

        let waits = Tracker { waits_by_hand: true, next_announce_secs: Some(480), ..held(480) };
        assert_eq!(waits_words(&waits).as_deref(), Some("Waits, the tracker allows it in 8\u{a0}min"));
        assert!(status_hint(&waits).contains("does not want to be asked sooner"));
        assert_eq!(waits_words(&Tracker { updating: true, ..waits }), None);
        assert_eq!(waits_words(&held(480)), None);
    }

    fn tr() -> Tracker {
        Tracker {
            host: "bt.example.org".into(),
            seeders: None,
            leechers: None,
            last_ok_secs: None,
            next_announce_secs: None,
            error: None,
            contacted: false,
            updating: false,
            warning: None,
            sent_peers: None,
            min_announce_secs: 0,
            waits_by_hand: false,
        }
    }

    #[test]
    fn a_trackers_line_knows_its_address_only_when_it_is_plain() {
        use crate::{
            api::{Kind, StateName},
            views::list::sort::tests::torrent,
        };
        let row = |id, url: &str| TrackerRow {
            id,
            url: url.into(),
            masked: false,
            tier: 0,
            place: None,
        };
        let mut t = torrent("x", Kind::Intake, StateName::Seeding);
        let at = |host: &str| Tracker {
            host: host.into(),
            ..tr()
        };
        t.trackers = vec![at("a.org"), at("b.org")];
        let rows = [
            row(1, "udp://b.org:1337/announce"),
            row(2, "http://a.org/ann?uk=…"),
            row(3, "udp://b.org:80/announce"),
        ];
        let own = own_rows(&t, Some(&rows));
        assert_eq!(own[0].as_ref().map(|(i, r)| (*i, r.id)), Some((1, 2)));
        assert_eq!(own[1], None, "two addresses of one host stay in the list");
        assert_eq!(own_rows(&t, None), [None, None]);
    }

    /// The verdict over the list: whether they answer is the question the tab is opened with.
    #[test]
    fn the_verdict_says_whether_they_answer() {
        use crate::views::list::sort::tests::torrent;
        let _g = own_lang();
        set_lang(Lang::Ru);
        let mut t = torrent("x", Kind::Intake, StateName::Downloading);
        let good = Tracker { contacted: true, last_ok_secs: Some(5), ..tr() };
        let bad = Tracker { contacted: true, error: Some("timed out".into()), ..tr() };
        assert_eq!(verdict(&t, true), "Трекеров нет. Пиров ищем через DHT.");
        assert!(verdict(&t, false).contains("DHT выключен"));
        t.private = true;
        assert!(verdict(&t, true).contains("закрытая"));
        for (trackers, said) in [
            (vec![good.clone()], "Трекер отвечает."),
            (vec![good.clone(), good.clone()], "Все 2 трекера отвечают."),
            (vec![good.clone(), bad.clone(), bad.clone()], "Отвечает 1 трекер из 3."),
            (vec![good.clone(), good.clone(), bad.clone()], "Отвечают 2 трекера из 3."),
            (vec![bad.clone()], "Трекер не отвечает."),
            (vec![bad.clone(), bad], "Ни один трекер не отвечает."),
            (vec![tr()], "Ещё не опрашивались."),
        ] {
            t.trackers = trackers;
            assert_eq!(verdict(&t, true), said);
        }
        t.state = StateName::Paused;
        assert_eq!(verdict(&t, true), "На паузе трекеры не опрашиваются.");
        t.state = StateName::Queued;
        assert_eq!(verdict(&t, true), "Сейчас трекеры не опрашиваются.");
        set_lang(Lang::En);
    }

    /// Issue #56: an answer without numbers is told apart from no answer.
    #[test]
    fn a_line_says_when_a_tracker_tells_no_numbers() {
        let _g = own_lang();
        set_lang(Lang::En);
        let mut x = Tracker { contacted: true, last_ok_secs: Some(600), sent_peers: Some(12), ..tr() };
        assert_eq!(line_of(&x), "doesn't report numbers · sent 12 peers");
        set_lang(Lang::Ru);
        assert_eq!(line_of(&x), "не сообщает чисел · прислал 12 пиров");
        x.sent_peers = Some(1);
        assert_eq!(line_of(&x), "не сообщает чисел · прислал 1 пира");
        set_lang(Lang::En);
        x.sent_peers = None;
        assert_eq!(line_of(&x), "doesn't report numbers");
        (x.seeders, x.leechers) = (Some(4), Some(0));
        assert_eq!(line_of(&x), "4 seeding · 0 downloading");
        x.error = Some("timed out".into());
        assert_eq!(line_of(&x), "the tracker did not answer in time");
        assert_eq!(line_of(&tr()), "not contacted yet");
    }

    #[test]
    fn trackers_say_what_they_did() {
        let _g = own_lang();
        set_lang(Lang::En);
        assert_eq!(tracker_sub(&tr()), "not contacted yet");
        let mut x = tr();
        x.contacted = true;
        assert_eq!(tracker_sub(&x), "waiting for a reply");
        x.last_ok_secs = Some(30);
        assert_eq!(tracker_sub(&x), "replied just now");
        x.last_ok_secs = Some(600);
        assert_eq!(tracker_sub(&x), "replied 10\u{a0}min ago");
        x.error = Some("retracker.local · failed to lookup address".into());
        assert_eq!(
            tracker_sub(&x),
            "retracker.local: the tracker's address was not found"
        );
    }
}
