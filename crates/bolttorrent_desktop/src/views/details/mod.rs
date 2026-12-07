//! The details drawer (components/Details.tsx with Pieces, FileTree and TorrentOptions): one
//! torrent's overview, files, peers, trackers and options, 460 px wide on the right, over the
//! main area under the title bar. It takes the colour of its torrent's tab. Stub until ported;
//! the tabs go into modules of this folder (overview.rs, files.rs, …).

use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, point, px,
};

use crate::{
    i18n::{L, Lang, lang},
    model::{AppModel, DetailsTab},
    present::state_word,
    theme::{self, glyph, size},
    views::stub,
};

pub struct DetailsView {
    model: Entity<AppModel>,
}

impl DetailsView {
    pub fn new(model: Entity<AppModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        Self { model }
    }
}

fn tab_name(t: DetailsTab) -> &'static str {
    match t {
        DetailsTab::Overview => L("Overview", "Обзор"),
        DetailsTab::Files => L("Files", "Файлы"),
        DetailsTab::Peers => L("Peers", "Пиры"),
        DetailsTab::Trackers => L("Trackers", "Трекеры"),
        DetailsTab::Options => L("Options", "Настройки"),
    }
}

impl Render for DetailsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::colors(cx);
        let m = self.model.read(cx);
        let Some(t) = m.details_torrent() else {
            return div().into_any_element();
        };
        let (k, _) = p.accent(t.kind);
        let tab = m.details_tab.unwrap_or_default();
        let name = t.name.clone();
        let detail = match lang() {
            Lang::En => format!("{} · {} tab", state_word(t), tab_name(tab)),
            Lang::Ru => format!("{} · вкладка «{}»", state_word(t), tab_name(tab)),
        };
        let kind_label = match t.kind {
            crate::api::Kind::Air => L("AIR", "ЭФИР"),
            crate::api::Kind::Intake => L("INTAKE", "ПРИЁМНАЯ"),
        };
        let shadow = gpui_kit::BoxShadow {
            color: if p.dark {
                gpui_kit::black().opacity(0.35)
            } else {
                gpui_kit::hsla(0.58, 0.36, 0.09, 0.14)
            },
            offset: point(px(if p.dark { -20. } else { -16. }), px(0.)),
            blur_radius: px(if p.dark { 60. } else { 48. }),
            spread_radius: px(0.),
            inset: false,
        };
        let hover = p.raise_2;
        div()
            .id("drawer")
            .occlude()
            .absolute()
            .top(px(size::TITLE_BAR))
            .right_0()
            .bottom_0()
            .w(px(size::DRAWER))
            .flex()
            .flex_col()
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line_2)
            .shadow(vec![shadow])
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .pt_4()
                    .pr_3()
                    .pb_2()
                    .child(div().w(px(3.)).h(px(48.)).rounded_r(px(2.)).bg(k))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_family(theme::font_mono())
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(k)
                                    .child(kind_label),
                            )
                            .child(
                                div()
                                    .mt(px(6.))
                                    .font_family(theme::font_display())
                                    .text_size(px(18.))
                                    .line_height(px(24.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text)
                                    .child(name),
                            ),
                    )
                    .child(
                        div()
                            .id("drawer-close")
                            .size(px(30.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .child(theme::icon(glyph::CLOSE, 13., p.text_2))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.model
                                    .update(cx, |m, cx| m.open_details(None, None, cx));
                            })),
                    ),
            )
            .child(div().flex_1().min_h_0().p_4().child(stub(
                L("Details", "Подробности"),
                detail,
                &p,
            )))
            .into_any_element()
    }
}
