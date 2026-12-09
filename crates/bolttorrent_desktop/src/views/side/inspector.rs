//! The inspector (Tablo): the selected torrent at a glance in the right column. Its share in
//! dot-matrix digits, the piece map (or the copies given away in Air), a few facts, the busiest
//! peers and the main actions. The tabs open the details drawer on that tab.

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
    theme::{self, Palette, glyph, size},
    views::dots::{self, DotStyle},
};

use super::{SideView, tip};

/// Columns and rows of the inspector's piece map.
const MAP_COLS: usize = 28;
const MAP_ROWS: usize = 6;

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

/// "3.6×" in the digits' own alphabet.
fn copies_digits(c: f64) -> String {
    if c >= 10. {
        format!("{c:.0}×")
    } else {
        format!("{c:.1}×")
    }
}

/// A fact: label on the left, value on the right, a dashed rule under it.
fn fact(label: &str, value: String, mono: bool, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .py(px(5.))
        .border_b_1()
        .border_dashed()
        .border_color(p.line_2)
        .text_size(px(12.))
        .text_color(p.text_2)
        .child(div().flex_shrink_0().child(label.to_owned()))
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(mono, |d| {
                    d.font_family(theme::font_mono()).text_size(px(11.5))
                })
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text)
                .child(value),
        )
}

/// A round 40 px button with a hairline (`.t-rb.big`).
fn round(id: String, g: char, p: &Palette) -> gpui_kit::Stateful<Div> {
    let (hover_bg, hover_fg) = (p.raise_2, p.text);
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
        .text_color(p.text_2)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .active(|s| s.opacity(0.82))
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
        let digits = if show_share {
            format!("{:.0}%", (share * 100.).floor())
        } else {
            copies_digits(c)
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

        // The map is as wide as the column lets it be.
        let inner = size::SIDE - 34.;
        let pitch = (inner / MAP_COLS as f32).floor().min(10.);
        let miss = p.piece_miss;
        let map: AnyElement = if air && !checking {
            // One row of dots per copy given away, five copies at most.
            let mut rows = div().flex().flex_col();
            for k in 0..5 {
                let f = (c - k as f64).clamp(0., 1.) as f32;
                rows = rows.child(dots::copies(f, 1, MAP_COLS, 1, pitch, p.text, miss));
            }
            rows.into_any_element()
        } else {
            let n = MAP_COLS * MAP_ROWS;
            let cells = if t.finished {
                vec![1.; n]
            } else if checking {
                dots::cells_from_left(share as f32, n)
            } else {
                match &self.sel_haves {
                    Some((hash, haves)) if *hash == h && haves.pieces > 0 => {
                        dots::cells_of(haves, n)
                    }
                    _ => dots::cells_from_left(share as f32, n),
                }
            };
            // Row by row here, so the map reads like a page.
            let by_rows: Vec<f32> = (0..n)
                .map(|i| {
                    let (col, row) = (i / MAP_ROWS, i % MAP_ROWS);
                    cells[row * MAP_COLS + col]
                })
                .collect();
            dots::piece_strip(
                SharedString::from(format!("insp-map-{h}")),
                by_rows,
                dots::StripStyle {
                    cols: MAP_COLS,
                    rows: MAP_ROWS,
                    pitch,
                    on: p.text,
                    miss,
                    flash: downloading.then_some(p.k),
                },
                window,
                cx,
            )
            .into_any_element()
        };

        let mut facts = div().flex().flex_col();
        if air {
            facts = facts
                .child(fact(L("Upload", "Отдача"), speed(t.up_bps), true, p))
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
                    true,
                    p,
                ))
                .child(fact(
                    L("Ratio", "Отдано"),
                    format!("{} → {limit}", ratio(c)),
                    true,
                    p,
                ))
                .child(fact(L("Folder", "Папка"), t.folder.clone(), true, p));
        }

        let peers: Vec<(String, u64)> = match &self.sel_peers {
            Some((hash, list)) if *hash == h => {
                let mut v: Vec<(String, u64)> = list
                    .iter()
                    .filter(|pd| pd.state == "live")
                    .map(|pd| {
                        (
                            pd.client.clone().unwrap_or_else(|| pd.addr.clone()),
                            if air { pd.up_bps } else { pd.down_bps },
                        )
                    })
                    .filter(|(_, bps)| *bps > 0)
                    .collect();
                v.sort_by_key(|(_, bps)| std::cmp::Reverse(*bps));
                v.truncate(3);
                v
            }
            _ => Vec::new(),
        };

        let tabs = [
            (DetailsTab::Overview, L("OVERVIEW", "ОБЗОР").to_owned()),
            (DetailsTab::Files, L("FILES", "ФАЙЛЫ").to_owned()),
            (
                DetailsTab::Peers,
                format!("{} {}", L("PEERS", "ПИРЫ"), t.peers_connected),
            ),
            (DetailsTab::Trackers, L("TRACKERS", "ТРЕКЕРЫ").to_owned()),
        ];
        let mut tab_row = div()
            .flex()
            .gap(px(14.))
            .border_b_1()
            .border_color(p.line)
            .font_family(theme::font_mono())
            .text_size(px(10.5));
        for (i, (tab, label)) in tabs.into_iter().enumerate() {
            let on = i == 0;
            let hash = h.clone();
            let hover = p.text;
            tab_row = tab_row.child(
                div()
                    .id(SharedString::from(format!("insp-tab-{i}")))
                    .pb(px(7.))
                    .text_color(if on { p.text } else { p.text_3 })
                    .when(on, |d| d.border_b_2().border_color(p.k))
                    .cursor_pointer()
                    .hover(move |s| s.text_color(hover))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let hash = hash.clone();
                        this.model
                            .update(cx, |m, cx| m.open_details(Some(hash), Some(tab), cx));
                    })),
            );
        }

        let digits_el = dots::dot_text(
            "insp-led",
            &digits,
            DotStyle::new(8., p.text).panel(p.text.opacity(if p.dark { 0.055 } else { 0.08 })),
            window,
            cx,
        );

        let (hf, hs, hp, hd) = (h.clone(), h.clone(), h.clone(), h.clone());
        let folder = t.folder.clone();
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
                    .text_size(px(13.))
                    .font_weight(FontWeight::BOLD)
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .active(|s| s.opacity(0.8))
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

        let close_hover = p.text;
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(11.))
            .px(px(16.))
            .py(px(15.))
            .rounded(px(18.))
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
                            .font_family(theme::font_mono())
                            .text_size(px(10.))
                            .text_color(p.text_3)
                            .child(eyebrow),
                    )
                    .child(
                        div()
                            .id("insp-close")
                            .flex_shrink_0()
                            .text_color(p.text_3)
                            .cursor_pointer()
                            .hover(move |s| s.text_color(close_hover))
                            .child(theme::icon_inherit(glyph::CLOSE, 11.))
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
                    .text_size(px(17.))
                    .line_height(px(21.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text)
                    .line_clamp(2)
                    .child(t.name.clone()),
            )
            .child(digits_el)
            .child(
                div()
                    .text_size(px(11.5))
                    .line_height(px(15.))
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
                        .children(peers.into_iter().map(|(client, bps)| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .text_size(px(11.5))
                                .text_color(p.text_2)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .font_family(theme::font_mono())
                                        .text_color(p.text)
                                        .child(client),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .font_family(theme::font_mono())
                                        .child(speed(bps)),
                                )
                        })),
                )
            })
            .child(actions)
            .into_any_element()
    }
}
