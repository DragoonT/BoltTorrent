//! The inspector (Tablo): the selected torrent at a glance in the right column. Its share in a
//! big figure, the piece map (or the copies given away in Air), a few facts, the busiest peers
//! and the main actions. The tabs open the details drawer on that tab.

use gpui_kit::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::{
    api::{ContentHint, Kind, StateName, Torrent},
    format::{bytes, duration, ratio, speed},
    i18n::{L, Lang, lang},
    model::DetailsTab,
    present::copies,
    theme::{self, Palette, glyph},
    views::tablo::{
        anim,
        figure::{figure, split_sign, with_unit},
        meters::{self, BarStyle},
    },
};

use super::{SideView, tip};

/// The piece map: lines, cells a line, the height of a line and the air between lines. Air
/// shows the copies given away the same way, one line a copy.
const MAP_LINES: usize = 5;
const MAP_CELLS: usize = 64;
const MAP_LINE_H: f32 = 6.;
const MAP_GAP: f32 = 6.;
/// The figure and its unit.
const BIG: f32 = 44.;
const UNIT: f32 = 15.;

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

/// A fact: label on the left, value on the right, a dashed rule under it; a `mono` value is a
/// path or a hash, often cut short: it shows in full on hover.
fn fact(label: &str, value: String, mono: bool, p: &Palette) -> Div {
    let shown = div()
        .min_w_0()
        .truncate()
        .when(mono, |d| {
            d.font_family(theme::font_mono()).text_size(theme::fs(11.5))
        })
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text)
        .child(value.clone());
    let shown = if mono {
        shown
            .id(SharedString::from(format!("fact-{label}")))
            .tooltip(tip(value))
            .into_any_element()
    } else {
        shown.into_any_element()
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .py(px(5.))
        .border_b_1()
        .border_dashed()
        .border_color(p.line_2)
        .text_size(theme::fs(12.))
        .text_color(p.text_2)
        .child(div().flex_shrink_0().child(label.to_owned()))
        .child(shown)
}

/// A round 40 px button with a hairline (`.t-rb.big`); a play triangle sits a pixel toward its
/// point, where it looks centred.
fn round(id: String, g: char, p: &Palette) -> gpui_kit::Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
    let press = anim::pressed(hover_bg, hover_fg);
    div()
        .id(SharedString::from(id))
        .flex_shrink_0()
        .size(px(40.))
        .rounded_full()
        .border_1()
        .border_color(p.line_2)
        .bg(p.bg_2)
        .flex()
        .items_center()
        .justify_center()
        .when(g == glyph::PLAY, |d| d.pl(px(1.)))
        .text_color(p.text_2)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(move |s| s.bg(press).text_color(hover_fg))
        .child(theme::icon_inherit(g, 14.))
}

impl SideView {
    pub(super) fn inspector(
        &self,
        t: Torrent,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let h = t.info_hash.clone();
        let air = t.kind == Kind::Air;
        let checking = t.state == StateName::Checking;
        let downloading = t.state == StateName::Downloading;
        let paused = matches!(t.state, StateName::Paused | StateName::Done);
        let share = if checking {
            t.check_fraction.unwrap_or(0.) as f64
        } else if t.selected_bytes > 0 {
            t.progress_bytes as f64 / t.selected_bytes as f64
        } else {
            0.
        };
        let c = copies(&t);
        let show_share = checking || (!air && !t.finished);
        let (digits, digits_unit) = if show_share {
            (format!("{:.0}", (share * 100.).floor()), "%".to_owned())
        } else {
            split_sign(&ratio(c))
        };

        let what = t
            .category
            .clone()
            .unwrap_or_else(|| content_word(t.content).to_owned());
        let eyebrow = format!(
            "{} · {} · {}",
            L("SELECTED", "ВЫБРАНО"),
            if air {
                L("AIR", "ЭФИР")
            } else {
                L("INTAKE", "ПРИЁМНАЯ")
            },
            what.to_uppercase()
        );

        let story = if air {
            let swarm = match (t.seeders, t.leechers, lang()) {
                (Some(s), Some(l), Lang::En) => {
                    format!(" · swarm: {s} seeding, {l} downloading")
                }
                (Some(s), Some(l), Lang::Ru) => format!(" · рой: {s} раздают, {l} качают"),
                _ => String::new(),
            };
            match lang() {
                Lang::En => format!(
                    "{} sent of {}{swarm}",
                    bytes(t.uploaded_bytes),
                    bytes(t.total_bytes)
                ),
                Lang::Ru => format!(
                    "Отдано {} из {}{swarm}",
                    bytes(t.uploaded_bytes),
                    bytes(t.total_bytes)
                ),
            }
        } else if !t.finished {
            let eta = t
                .eta_secs
                .filter(|_| downloading)
                .map(|s| match lang() {
                    Lang::En => format!(" · {} left", duration(s)),
                    Lang::Ru => format!(" · осталось {}", duration(s)),
                })
                .unwrap_or_default();
            let sp = if t.down_bps > 0 {
                format!(" · ↓ {}", speed(t.down_bps))
            } else {
                String::new()
            };
            match lang() {
                Lang::En => format!(
                    "{} of {}{eta}{sp}",
                    bytes(t.progress_bytes),
                    bytes(t.selected_bytes)
                ),
                Lang::Ru => format!(
                    "{} из {}{eta}{sp}",
                    bytes(t.progress_bytes),
                    bytes(t.selected_bytes)
                ),
            }
        } else {
            let limit = t.ratio_limit.map_or_else(
                || L("no limit", "без предела").to_owned(),
                |r| ratio(r as f64),
            );
            let sp = if t.up_bps > 0 {
                format!(" · ↑ {}", speed(t.up_bps))
            } else {
                String::new()
            };
            match lang() {
                Lang::En => format!("Seeded {} of {limit}{sp}", ratio(c)),
                Lang::Ru => format!("Роздано {} из {limit}{sp}", ratio(c)),
            }
        };

        // The map is as wide as the column lets it be, and reads like a page. Without a piece
        // map it glides to the latest share (and the copies to the latest count) instead of
        // jumping at every update.
        let miss = p.piece_miss;
        let map: AnyElement = if air && !checking {
            // One line per copy given away, five copies at most.
            let c = anim::glide(
                window,
                cx,
                SharedString::from(format!("insp-copies-{h}")),
                c as f32,
            );
            let mut lines = div().flex().flex_col().gap(px(MAP_GAP));
            for k in 0..MAP_LINES {
                let f = (c - k as f32).clamp(0., 1.);
                lines = lines.child(meters::meter(f, MAP_LINE_H, p.text, miss).w_full());
            }
            lines.into_any_element()
        } else {
            let n = MAP_CELLS * MAP_LINES;
            let fill = anim::glide(
                window,
                cx,
                SharedString::from(format!("insp-fill-{h}")),
                share as f32,
            );
            let cells = if t.finished {
                vec![1.; n]
            } else if checking {
                meters::cells_from_left(fill, n)
            } else {
                match &self.sel_haves {
                    Some((hash, haves)) if *hash == h && haves.pieces > 0 => {
                        meters::cells_of(haves, n)
                    }
                    _ => meters::cells_from_left(fill, n),
                }
            };
            meters::piece_bar(
                SharedString::from(format!("insp-map-{h}")),
                cells,
                BarStyle {
                    lines: MAP_LINES,
                    line_h: MAP_LINE_H,
                    gap: MAP_GAP,
                    on: p.text,
                    miss,
                    flash: downloading.then_some(p.k),
                },
                window,
                cx,
            )
            .w_full()
            .into_any_element()
        };

        let mut facts = div().flex().flex_col();
        if air {
            facts = facts
                .child(fact(L("Upload", "Отдача"), speed(t.up_bps), false, p))
                .child(fact(
                    L("First full copy", "Первая копия"),
                    t.first_copy_unix
                        .map_or_else(|| "—".to_owned(), |u| crate::format::clock(u, false)),
                    false,
                    p,
                ))
                .child(fact(L("Folder", "Папка"), t.folder.clone(), true, p))
                .child(fact(
                    L("Info hash", "Хеш"),
                    format!(
                        "{}…{}",
                        &h[..h.len().min(8)],
                        &h[h.len().saturating_sub(4)..]
                    ),
                    true,
                    p,
                ));
        } else {
            let swarm = match (t.seeders, t.leechers) {
                (Some(s), Some(l)) => format!(" · {} {s}↑ {l}↓", L("swarm", "рой")),
                _ => String::new(),
            };
            let limit = t
                .ratio_limit
                .map_or_else(|| "∞".to_owned(), |r| ratio(r as f64));
            facts = facts
                .child(fact(
                    L("Peers", "Пиры"),
                    format!("{}{swarm}", t.peers_connected),
                    false,
                    p,
                ))
                .child(fact(
                    L("Ratio", "Отдано"),
                    format!("{} → {limit}", ratio(c)),
                    false,
                    p,
                ))
                .child(fact(L("Folder", "Папка"), t.folder.clone(), true, p));
        }

        // A peer by its client's name, or by its address (in mono) when it gave none.
        let peers: Vec<(String, bool, u64)> = match &self.sel_peers {
            Some((hash, list)) if *hash == h => {
                let mut v: Vec<(String, bool, u64)> = list
                    .iter()
                    .filter(|pd| pd.state == "live")
                    .map(|pd| {
                        (
                            pd.client.clone().unwrap_or_else(|| pd.addr.clone()),
                            pd.client.is_none(),
                            if air { pd.up_bps } else { pd.down_bps },
                        )
                    })
                    .filter(|(_, _, bps)| *bps > 0)
                    .collect();
                v.sort_by_key(|(_, _, bps)| std::cmp::Reverse(*bps));
                v.truncate(3);
                v
            }
            _ => Vec::new(),
        };

        let tabs = [
            (DetailsTab::Overview, L("Overview", "Обзор").to_owned()),
            (DetailsTab::Files, L("Files", "Файлы").to_owned()),
            (
                DetailsTab::Peers,
                format!("{} {}", L("Peers", "Пиры"), t.peers_connected),
            ),
            (DetailsTab::Trackers, L("Trackers", "Трекеры").to_owned()),
        ];
        let mut tab_row = div()
            .flex()
            .gap(px(14.))
            .border_b_1()
            .border_color(p.line)
            .text_size(theme::fs(12.))
            .font_weight(FontWeight::MEDIUM);
        for (i, (tab, label)) in tabs.into_iter().enumerate() {
            let on = i == 0;
            let hash = h.clone();
            let (hover, line) = (p.text, p.line_2);
            tab_row = tab_row.child(
                div()
                    .id(SharedString::from(format!("insp-tab-{i}")))
                    .pb(px(7.))
                    .text_color(if on { p.text } else { p.text_3 })
                    // Every tab has the underline's room: one baseline, and a press shows it
                    // without moving anything.
                    .border_b_2()
                    .border_color(if on {
                        p.k
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .cursor_pointer()
                    .hover(move |s| s.text_color(hover))
                    .when(!on, |d| {
                        d.active(move |s| s.text_color(hover).border_color(line))
                    })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hash.clone();
                        this.model
                            .update(cx, |m, cx| m.open_details(Some(hash), Some(tab), cx));
                    })),
            );
        }

        let digits_el = with_unit(
            figure("insp-led", &digits, BIG, p.text, window, cx),
            BIG,
            digits_unit,
            UNIT,
            p.text_2,
        );

        let (hf, hs, hp, hd) = (h.clone(), h.clone(), h.clone(), h.clone());
        let folder = t.folder.clone();
        let pause_hover = theme::mix(p.k, gpui_kit::white(), 0.88);
        let pause_press = anim::pressed(pause_hover, p.k_ink);
        let actions = div()
            .mt_auto()
            .pt(px(4.))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                round(format!("insp-folder-{hf}"), glyph::FOLDER, p)
                    .tooltip(tip(L("Open folder", "Открыть папку")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let folder = folder.clone();
                        this.model.update(cx, |m, cx| {
                            let call = m.backend().reveal(&folder);
                            m.act(
                                L("Couldn't open the folder", "Не удалось открыть папку"),
                                call,
                                cx,
                            )
                            .detach();
                        });
                    })),
            )
            .child(if air {
                round(format!("insp-check-{hs}"), glyph::REFRESH, p)
                    .tooltip(tip(L("Check the files", "Проверить файлы")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hs.clone();
                        this.model.update(cx, |m, cx| {
                            let call = m.backend().recheck(&hash);
                            m.act(
                                L("Couldn't start the check", "Не удалось начать проверку"),
                                call,
                                cx,
                            )
                            .detach();
                        });
                    }))
            } else {
                round(format!("insp-play-{hs}"), glyph::PLAY, p)
                    .tooltip(tip(L("Play while it downloads", "Смотреть, пока качается")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hs.clone();
                        this.model.update(cx, |m, cx| {
                            let call = m.backend().open_in_player(&hash, None);
                            m.act(
                                L("Couldn't start the player", "Не удалось открыть плеер"),
                                call,
                                cx,
                            )
                            .detach();
                        });
                    }))
            })
            .child(
                div()
                    .id(SharedString::from(format!("insp-pause-{hp}")))
                    .flex_1()
                    .h(px(40.))
                    .rounded_full()
                    .bg(p.k)
                    .text_color(p.k_ink)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(7.))
                    .text_size(theme::fs(13.))
                    .font_weight(FontWeight::BOLD)
                    .cursor_pointer()
                    // The list's primary button: a lighter lime on hover, a step deeper pressed.
                    .hover(move |s| s.bg(pause_hover))
                    .active(move |s| s.bg(pause_press))
                    .child(theme::icon_inherit(
                        if paused { glyph::PLAY } else { glyph::PAUSE },
                        13.,
                    ))
                    .child(if paused {
                        L("Resume", "Продолжить")
                    } else {
                        L("Pause", "Пауза")
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hp.clone();
                        this.model.update(cx, |m, cx| {
                            let call = m.backend().set_paused(&hash, !paused);
                            m.act(
                                if paused {
                                    L("Couldn't resume", "Не удалось продолжить")
                                } else {
                                    L("Couldn't pause", "Не удалось поставить на паузу")
                                },
                                call,
                                cx,
                            )
                            .detach();
                        });
                    })),
            )
            .child(
                round(format!("insp-more-{hd}"), glyph::MORE, p)
                    .tooltip(tip(L("All details (Enter)", "Все подробности (Enter)")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hd.clone();
                        this.model
                            .update(cx, |m, cx| m.open_details(Some(hash), None, cx));
                    })),
            );

        let (close_hover, close_press) = (p.text, p.raise_2);
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(11.))
            .px(px(16.))
            .py(px(15.))
            .rounded(theme::r(18.))
            .bg(p.bg_2)
            .border_1()
            .border_color(p.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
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
                    .child(
                        // An 11 px cross that takes clicks on a 30 px circle around it, which
                        // shows on press; it lays out as the cross alone.
                        anim::hit_area("insp-close".into(), "insp-close-hit".into(), 5., 5.)
                            .text_color(p.text_3)
                            .child(
                                div()
                                    .id("insp-close-face")
                                    .size(px(20.))
                                    .m(px(-4.5))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .group_hover("insp-close-hit", move |s| {
                                        s.text_color(close_hover)
                                    })
                                    .group_active("insp-close-hit", move |s| {
                                        s.text_color(close_hover).bg(close_press)
                                    })
                                    .child(theme::icon_inherit(glyph::CLOSE, 11.)),
                            )
                            .tooltip(tip(L(
                                "Back to the tab's overview",
                                "Вернуться к обзору вкладки",
                            )))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.update(cx, |m, cx| m.select(None, cx));
                            })),
                    ),
            )
            .child(
                div()
                    .id("insp-name")
                    .text_size(theme::fs(17.))
                    .line_height(theme::fs(21.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .line_clamp(2)
                    .child(t.name.clone())
                    // Past two lines the name is cut: it shows whole on hover.
                    .tooltip(tip(t.name.clone())),
            )
            .child(digits_el)
            .child(
                div()
                    .text_size(theme::fs(11.5))
                    .line_height(theme::fs(15.))
                    .text_color(if t.error.is_some() { p.red } else { p.text_2 })
                    .child(t.error.clone().unwrap_or(story)),
            )
            .child(tab_row)
            .child(map)
            .child(facts)
            .when(!peers.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .children(peers.into_iter().map(|(client, addr, bps)| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .text_size(theme::fs(12.))
                                .text_color(p.text_2)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .when(addr, |d| {
                                            d.font_family(theme::font_mono())
                                                .text_size(theme::fs(11.5))
                                        })
                                        .text_color(p.text)
                                        .child(client),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(speed(bps)),
                                )
                        })),
                )
            })
            .child(actions)
            .into_any_element()
    }
}
