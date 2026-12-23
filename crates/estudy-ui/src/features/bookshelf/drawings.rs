//! Enfeites da estante, anel do dia e trilha de progresso.

use super::binding::shade;
use estudy_ui_kit::{CategoryColor, EstudyTheme, IllustratedIcon, RADIUS_PILL};
use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke};
use iced::{
    Color, Element, Length, Point, Radians, Rectangle, Renderer, Size, Theme, Vector, mouse,
};

/// Enfeite que ocupa a sobra de um vão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Decor {
    /// Planta que cresce com a leitura da semana (`0..=3`).
    Plant(u8),
    Lamp,
    Mug,
    Picture,
    Stack,
    /// O pet do app.
    Pet,
}

impl Decor {
    pub(super) const fn size(self) -> Size {
        match self {
            Self::Plant(_) => Size::new(58.0, 100.0),
            Self::Lamp => Size::new(58.0, 104.0),
            Self::Mug => Size::new(40.0, 46.0),
            Self::Picture => Size::new(124.0, 88.0),
            Self::Stack => Size::new(84.0, 40.0),
            Self::Pet => Size::new(62.0, 62.0),
        }
    }
}

/// Mistura duas cores; `share` é o quanto da segunda entra.
pub(super) fn mix(base: Color, other: Color, share: f32) -> Color {
    let blend = |a: f32, b: f32| a + (b - a) * share;
    let mut color = base;
    color.r = blend(base.r, other.r);
    color.g = blend(base.g, other.g);
    color.b = blend(base.b, other.b);
    color
}

fn round(frame: &mut Frame, at: Point, size: Size, radius: f32, color: Color) {
    frame.fill(&Path::rounded_rectangle(at, size, radius.into()), color);
}

pub(super) fn draw_decor(frame: &mut Frame, decor: Decor, area: Rectangle, theme: EstudyTheme) {
    let at = area.position();
    let colors = theme.landscape();
    match decor {
        Decor::Plant(growth) => plant(frame, area, growth, theme),
        Decor::Lamp => lamp(frame, area, theme),
        Decor::Mug => {
            let blue = mix(CategoryColor::Slate.solid(theme), theme.card, 0.45);
            round(
                frame,
                at + Vector::new(2.0, 18.0),
                Size::new(28.0, 28.0),
                6.0,
                blue,
            );
            let stripe = at + Vector::new(2.0, 27.0);
            frame.fill_rectangle(stripe, Size::new(28.0, 4.0), theme.book_ink());
            let saucer = Size::new(36.0, 3.0);
            round(
                frame,
                at + Vector::new(-2.0, 44.0),
                saucer,
                1.5,
                shade(blue, 0.8),
            );
            let handle = Path::circle(at + Vector::new(31.0, 30.0), 7.0);
            frame.stroke(&handle, Stroke::default().with_width(3.5).with_color(blue));
            for x in [11.0, 21.0] {
                let steam = Path::new(|path| {
                    path.move_to(at + Vector::new(x, 14.0));
                    path.quadratic_curve_to(
                        at + Vector::new(x - 5.0, 8.0),
                        at + Vector::new(x + 1.0, 1.0),
                    );
                });
                let faint = Color {
                    a: 0.35,
                    ..theme.text_muted
                };
                frame.stroke(&steam, Stroke::default().with_width(1.5).with_color(faint));
            }
        }
        Decor::Picture => {
            round(
                frame,
                at,
                area.size(),
                7.0,
                mix(colors.wood, theme.card, 0.2),
            );
            let inner = at + Vector::new(6.0, 6.0);
            let size = Size::new(area.width - 12.0, area.height - 12.0);
            round(frame, inner, size, 3.0, colors.sky);
            let sun = inner + Vector::new(size.width - 20.0, 17.0);
            frame.fill(&Path::circle(sun, 8.0), theme.sun_color());
            hill(frame, inner, size, (0.62, 0.36, 0.70), colors.far);
            hill(frame, inner, size, (0.86, 0.62, 0.80), colors.near);
            for (x, radius) in [(20.0, 7.0), (31.0, 5.0)] {
                let crown = inner + Vector::new(x, size.height - 18.0);
                frame.fill_rectangle(crown, Size::new(1.5, 11.0), colors.wood);
                frame.fill(&Path::circle(crown, radius), colors.leaf);
            }
            let mat = Path::rectangle(inner, size);
            let line = Stroke::default().with_width(2.0).with_color(theme.card);
            frame.stroke(&mat, line);
        }
        Decor::Stack => {
            let books = [
                (6.0, 27.0, 76.0, 0),
                (0.0, 14.0, 74.0, 2),
                (10.0, 2.0, 66.0, 1),
            ];
            for (x, y, width, cloth) in books {
                let corner = at + Vector::new(x, y);
                round(
                    frame,
                    corner,
                    Size::new(width, 12.0),
                    3.0,
                    theme.book_cloth(cloth),
                );
                frame.fill_rectangle(
                    corner + Vector::new(6.0, 5.5),
                    Size::new(width - 14.0, 1.0),
                    Color {
                        a: 0.5,
                        ..theme.book_ink()
                    },
                );
            }
        }
        Decor::Pet => {
            let handle = IllustratedIcon::MascotMochi.cached_handle_for_mode(theme.mode);
            frame.draw_svg(area, &handle);
        }
    }
}

fn hill(
    frame: &mut Frame,
    at: Point,
    size: Size,
    (left, peak, right): (f32, f32, f32),
    color: Color,
) {
    let (w, h) = (size.width, size.height);
    let shape = Path::new(|path| {
        path.move_to(at + Vector::new(0.0, h * left));
        path.quadratic_curve_to(
            at + Vector::new(w * 0.45, h * (peak - 0.2)),
            at + Vector::new(w, h * right),
        );
        path.line_to(at + Vector::new(w, h));
        path.line_to(at + Vector::new(0.0, h));
        path.close();
    });
    frame.fill(&shape, color);
}

fn plant(frame: &mut Frame, area: Rectangle, growth: u8, theme: EstudyTheme) {
    let at = area.position();
    let colors = theme.landscape();
    let stem = Path::new(|path| {
        path.move_to(at + Vector::new(28.0, 74.0));
        path.quadratic_curve_to(at + Vector::new(23.0, 52.0), at + Vector::new(31.0, 32.0));
    });
    frame.stroke(
        &stem,
        Stroke::default().with_width(2.5).with_color(colors.wood),
    );
    let leaves: [(f32, f32, f32); 6] = [
        (31.0, 27.0, 13.0),
        (17.0, 45.0, 10.0),
        (43.0, 47.0, 10.0),
        (23.0, 24.0, 8.0),
        (43.0, 27.0, 8.0),
        (28.0, 57.0, 7.0),
    ];
    let shown = 3 + usize::from(growth.min(3));
    for (i, (x, y, radius)) in leaves.into_iter().take(shown).enumerate() {
        let tone = if i % 2 == 0 { colors.leaf } else { colors.near };
        frame.fill(&Path::circle(at + Vector::new(x, y), radius), tone);
    }
    let coral = mix(CategoryColor::Coral.solid(theme), theme.card, 0.3);
    let pot = Path::new(|path| {
        path.move_to(at + Vector::new(12.0, 74.0));
        path.line_to(at + Vector::new(46.0, 74.0));
        path.line_to(at + Vector::new(40.0, 100.0));
        path.line_to(at + Vector::new(18.0, 100.0));
        path.close();
    });
    frame.fill(&pot, coral);
    round(
        frame,
        at + Vector::new(9.0, 70.0),
        Size::new(40.0, 7.0),
        2.0,
        coral,
    );
    let under_rim = at + Vector::new(12.5, 77.0);
    frame.fill_rectangle(under_rim, Size::new(33.0, 2.5), shade(coral, 0.8));
}

fn lamp(frame: &mut Frame, area: Rectangle, theme: EstudyTheme) {
    let at = area.position();
    let light = theme.sun_color();
    let brass = theme.landscape().wood;
    frame.fill(
        &Path::circle(at + Vector::new(29.0, 36.0), 30.0),
        Color { a: 0.18, ..light },
    );
    round(
        frame,
        at + Vector::new(26.0, 40.0),
        Size::new(6.0, 56.0),
        2.0,
        brass,
    );
    round(
        frame,
        at + Vector::new(14.0, 95.0),
        Size::new(30.0, 9.0),
        4.0,
        brass,
    );
    let dome = Path::new(|path| {
        path.move_to(at + Vector::new(15.0, 12.0));
        path.line_to(at + Vector::new(43.0, 12.0));
        path.line_to(at + Vector::new(52.0, 42.0));
        path.line_to(at + Vector::new(6.0, 42.0));
        path.close();
    });
    frame.fill(&dome, light);
    let trim = at + Vector::new(6.0, 39.0);
    frame.fill_rectangle(trim, Size::new(46.0, 3.0), shade(light, 0.82));
    let beam = Path::new(|path| {
        path.move_to(at + Vector::new(8.0, 42.0));
        path.line_to(at + Vector::new(50.0, 42.0));
        path.line_to(at + Vector::new(64.0, 104.0));
        path.line_to(at + Vector::new(-6.0, 104.0));
        path.close();
    });
    frame.fill(&beam, Color { a: 0.07, ..light });
}

/// Anel com a parte do melhor dia já lida hoje.
struct Ring {
    share: f32,
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for Ring {
    type State = ();

    fn draw(
        &self,
        (): &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let centre = frame.center();
        let radius = bounds.width.min(bounds.height) / 2.0 - 5.0;
        let line = |color| {
            Stroke::default()
                .with_width(8.0)
                .with_color(color)
                .with_line_cap(LineCap::Round)
        };
        frame.stroke(&Path::circle(centre, radius), line(self.theme.card));
        if self.share > 0.0 {
            let start = -std::f32::consts::FRAC_PI_2;
            let arc = Path::new(|path| {
                path.arc(canvas::path::Arc {
                    center: centre,
                    radius,
                    start_angle: Radians(start),
                    end_angle: Radians(start + self.share.min(1.0) * std::f32::consts::TAU),
                });
            });
            frame.stroke(&arc, line(self.theme.success));
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn view_ring<'a, Message: 'a>(
    share: f32,
    side: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    canvas::Canvas::new(Ring { share, theme })
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .into()
}

/// Progresso com marcas de oitavo e a fita onde a leitura parou.
struct Road {
    share: f32,
    color: Color,
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for Road {
    type State = ();

    fn draw(
        &self,
        (): &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let width = bounds.width - 6.0;
        let track = Point::new(3.0, 9.0);
        round(
            &mut frame,
            track,
            Size::new(width, 9.0),
            RADIUS_PILL.min(4.5),
            self.theme.surface_soft,
        );
        let done = width * self.share.clamp(0.0, 1.0);
        if done > 0.0 {
            round(
                &mut frame,
                track,
                Size::new(done.max(9.0), 9.0),
                4.5,
                self.color,
            );
        }
        for step in 1..8_u8 {
            let x = track.x + width * f32::from(step) / 8.0;
            frame.fill_rectangle(Point::new(x, track.y), Size::new(1.5, 9.0), self.theme.card);
        }
        if done > 0.0 {
            let x = track.x + done;
            let ribbon = Path::new(|path| {
                path.move_to(Point::new(x - 5.0, 0.0));
                path.line_to(Point::new(x + 5.0, 0.0));
                path.line_to(Point::new(x + 5.0, 23.0));
                path.line_to(Point::new(x, 17.0));
                path.line_to(Point::new(x - 5.0, 23.0));
                path.close();
            });
            frame.fill(&ribbon, self.theme.sun_color());
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn view_road<'a, Message: 'a>(
    share: f32,
    color: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    canvas::Canvas::new(Road {
        share,
        color,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(24.0))
    .into()
}
