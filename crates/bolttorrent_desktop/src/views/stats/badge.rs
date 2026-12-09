use gpui_kit::{
    Background, Bounds, Div, FontWeight, ParentElement as _, PathBuilder, Pixels, Styled as _,
    Window, canvas, div, linear_color_stop, linear_gradient, point, px, rgb,
};

use crate::{
    i18n::L,
    theme::{self, Palette},
};

#[derive(Clone, Copy)]
pub(super) enum Badge {
    FirstSeed,
    Terabyte,
    Rescuer,
    Marathon,
}

impl Badge {
    pub(super) fn render(self, earned: bool, progress: String, p: &Palette) -> Div {
        let name = match self {
            Self::FirstSeed => L("First seed", "Первая раздача"),
            Self::Terabyte => L("Terabyte", "Терабайт"),
            Self::Rescuer => L("Rescuer", "Спасатель"),
            Self::Marathon => L("Marathon", "Марафон"),
        };
        let panel = p.bg_2;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(6.))
            .text_center()
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds: Bounds<Pixels>, (), window, _| {
                        self.paint(earned, bounds, panel, window);
                    },
                )
                .w(px(74.))
                .h(px(84.)),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(p.text_2)
                    .child(progress),
            )
    }

    fn paint(
        self,
        earned: bool,
        bounds: Bounds<Pixels>,
        panel: gpui_kit::Hsla,
        window: &mut Window,
    ) {
        let at = |x, y| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
        let mut paint = |path: PathBuilder, color: Background| {
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        };
        let polygon = |vertices: &[(f32, f32)]| {
            let mut path = PathBuilder::fill();
            let (x, y) = vertices[0];
            path.move_to(at(x, y));
            for &(x, y) in &vertices[1..] {
                path.line_to(at(x, y));
            }
            path.close();
            path
        };
        let hexagon = |radius: f32| {
            let vertices: [(f32, f32); 6] = std::array::from_fn(|i| {
                let angle = std::f32::consts::FRAC_PI_3 * i as f32;
                (37. + radius * angle.sin(), 42. - radius * angle.cos())
            });
            polygon(&vertices)
        };
        // Blend the path colors against the panel to fade the overlapping layers together.
        let tone = |hex| {
            let color = rgb(hex).into();
            if earned {
                color
            } else {
                theme::mix(color, panel, 0.5)
            }
        };
        let gradient = |angle, from, to| {
            linear_gradient(
                angle,
                linear_color_stop(tone(from), 0.),
                linear_color_stop(tone(to), 1.),
            )
        };
        let (light, dark) = match self {
            Self::FirstSeed => (0xff8a1f, 0xd44a00),
            Self::Terabyte => (0xffb02e, 0xe06a00),
            Self::Rescuer => (0xff6a3d, 0xc2280f),
            Self::Marathon if earned => (0xff9a53, 0xbf4918),
            Self::Marathon => (0x8a8f98, 0x4b4f57),
        };
        paint(hexagon(37.), gradient(145., 0xf4f4f5, 0x8d9199));
        paint(hexagon(32.7), tone(0x5c4d48).into());
        paint(hexagon(32.), gradient(180., light, dark));

        let mut glare = PathBuilder::fill();
        glare.move_to(at(11., 32.));
        glare.curve_to(at(63., 32.), at(37., 14.));
        glare.line_to(at(63., 24.));
        glare.line_to(at(37., 10.));
        glare.line_to(at(11., 24.));
        glare.close();
        paint(
            glare,
            linear_gradient(
                180.,
                linear_color_stop(tone(0xffffff).opacity(0.35), 0.),
                linear_color_stop(tone(0xffffff).opacity(0.), 1.),
            ),
        );

        let silver = gradient(145., 0xffffff, 0xb8bcc4);
        match self {
            Self::FirstSeed => paint(
                polygon(&[
                    (37., 26.),
                    (47., 39.),
                    (41., 39.),
                    (41., 54.),
                    (33., 54.),
                    (33., 39.),
                    (27., 39.),
                ]),
                silver,
            ),
            Self::Terabyte => {
                let mut letters = PathBuilder::stroke(px(2.7));
                letters.move_to(at(23., 38.));
                letters.line_to(at(27., 35.));
                letters.line_to(at(27., 49.));
                letters.move_to(at(31., 36.));
                letters.line_to(at(41., 36.));
                letters.move_to(at(36., 36.));
                letters.line_to(at(36., 49.));
                letters.move_to(at(45., 48.));
                letters.line_to(at(45., 36.));
                letters.line_to(at(49., 36.));
                letters.cubic_bezier_to(at(49., 42.), at(54., 36.), at(54., 42.));
                letters.line_to(at(45., 42.));
                letters.move_to(at(49., 42.));
                letters.cubic_bezier_to(at(49., 48.), at(56., 42.), at(56., 48.));
                letters.line_to(at(45., 48.));
                paint(letters, silver);
            }
            Self::Rescuer => {
                let mut star = PathBuilder::fill();
                star.move_to(at(37., 25.));
                star.cubic_bezier_to(at(52., 42.), at(39., 37.), at(41., 40.));
                star.cubic_bezier_to(at(37., 59.), at(41., 44.), at(39., 47.));
                star.cubic_bezier_to(at(22., 42.), at(35., 47.), at(33., 44.));
                star.cubic_bezier_to(at(37., 25.), at(33., 40.), at(35., 37.));
                star.close();
                paint(star, silver);
            }
            Self::Marathon if earned => paint(
                polygon(&[
                    (24., 41.),
                    (33., 49.),
                    (48., 34.),
                    (52., 38.),
                    (33., 57.),
                    (20., 45.),
                ]),
                silver,
            ),
            Self::Marathon => {
                let mut shackle = PathBuilder::stroke(px(3.));
                shackle.move_to(at(32., 41.));
                shackle.line_to(at(32., 35.));
                shackle.cubic_bezier_to(at(42., 35.), at(32., 28.5), at(42., 28.5));
                shackle.line_to(at(42., 41.));
                paint(shackle, silver);
                let mut body = PathBuilder::fill();
                body.move_to(at(32., 40.));
                body.line_to(at(42., 40.));
                body.curve_to(at(45., 43.), at(45., 40.));
                body.line_to(at(45., 50.));
                body.curve_to(at(42., 53.), at(45., 53.));
                body.line_to(at(32., 53.));
                body.curve_to(at(29., 50.), at(29., 53.));
                body.line_to(at(29., 43.));
                body.curve_to(at(32., 40.), at(29., 40.));
                body.close();
                paint(body, silver);
            }
        }
    }
}
