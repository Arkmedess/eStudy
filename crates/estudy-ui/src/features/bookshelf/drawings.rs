//! Enfeites da biblioteca, trilha de progresso e o ano em quadradinhos.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_ui_kit::{CategoryColor, EstudyTheme, IllustratedIcon, RADIUS_PILL};
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use std::collections::BTreeMap;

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

/// Dourado das estrelas, escuro o bastante para ser lido sobre o cartão.
pub(super) fn gold(theme: EstudyTheme) -> Color {
    mix(theme.sun_color(), theme.warning, 0.45)
}

/// Fita de marcar página, com o corte em V.
fn ribbon(at: Point, size: Size) -> Path {
    Path::new(|path| {
        path.move_to(at);
        path.line_to(at + Vector::new(size.width, 0.0));
        path.line_to(at + Vector::new(size.width, size.height));
        path.line_to(at + Vector::new(size.width / 2.0, size.height * 0.75));
        path.line_to(at + Vector::new(0.0, size.height));
        path.close();
    })
}

/// A fita sozinha, para pendurar na capa.
struct Tape(EstudyTheme);

impl<Message> canvas::Program<Message> for Tape {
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
        let color = mix(self.0.sun_color(), self.0.warning, 0.15);
        frame.fill(&ribbon(Point::ORIGIN, bounds.size()), color);
        vec![frame.into_geometry()]
    }
}

pub(super) fn view_ribbon<'a, Message: 'a>(theme: EstudyTheme) -> Element<'a, Message> {
    canvas::Canvas::new(Tape(theme))
        .width(Length::Fixed(10.0))
        .height(Length::Fixed(18.0))
        .into()
}

/// O pet do app, no fim da prateleira.
pub(super) fn view_pet<'a, Message: 'a>(side: f32, theme: EstudyTheme) -> Element<'a, Message> {
    estudy_ui_kit::widgets::illustrated_svg_themed(IllustratedIcon::MascotMochi, side, theme)
}

/// Planta em vaso, desenhada em 66 × 104.
struct Plant(EstudyTheme);

impl<Message> canvas::Program<Message> for Plant {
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
        frame.scale(bounds.height / 104.0);
        let theme = self.0;
        let clay = CategoryColor::Coral.solid(theme);
        let pot = Path::new(|path| {
            path.move_to(Point::new(18.0, 72.0));
            path.line_to(Point::new(48.0, 72.0));
            path.line_to(Point::new(44.0, 104.0));
            path.line_to(Point::new(22.0, 104.0));
            path.close();
        });
        frame.fill(&pot, clay);
        let rim = mix(clay, theme.text_primary, 0.18);
        round(
            &mut frame,
            Point::new(15.0, 68.0),
            Size::new(36.0, 9.0),
            2.0,
            rim,
        );
        let colors = theme.landscape();
        let tips = [
            (-26.0, -30.0),
            (-14.0, -44.0),
            (0.0, -52.0),
            (14.0, -42.0),
            (26.0, -28.0),
        ];
        for (i, (x, y)) in tips.into_iter().enumerate() {
            let root = Point::new(33.0, 70.0);
            let leaf = Path::new(|path| {
                path.move_to(root);
                path.quadratic_curve_to(
                    root + Vector::new(x * 0.2 - 4.0, y * 0.8),
                    root + Vector::new(x, y - 4.0),
                );
                path.quadratic_curve_to(root + Vector::new(x * 1.1 + 4.0, y * 0.3), root);
            });
            let tone = if i % 2 == 0 {
                colors.leaf
            } else {
                mix(colors.leaf, colors.near, 0.6)
            };
            frame.fill(&leaf, tone);
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn view_plant<'a, Message: 'a>(height: f32, theme: EstudyTheme) -> Element<'a, Message> {
    canvas::Canvas::new(Plant(theme))
        .width(Length::Fixed(height * 66.0 / 104.0))
        .height(Length::Fixed(height))
        .into()
}

/// Um quadrado por dia do ano, mais forte quanto mais páginas.
struct Year {
    first: NaiveDate,
    pages: BTreeMap<NaiveDate, u32>,
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for Year {
    type State = ();

    fn draw(
        &self,
        (): &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        const GAP: f32 = 3.0;
        let mut frame = Frame::new(renderer, bounds.size());
        let cell = Size::new(
            (bounds.width + GAP) / 53.0 - GAP,
            (bounds.height + GAP) / 7.0 - GAP,
        );
        let best = self.pages.values().copied().max().unwrap_or(1).max(1);
        let lead = self.first.weekday().num_days_from_monday();
        for at in 0..366_u16 {
            let day = self.first + Duration::days(i64::from(at));
            if day.year() != self.first.year() {
                break;
            }
            let slot = u32::from(at) + lead;
            #[allow(clippy::cast_precision_loss)]
            let corner = Point::new(
                (slot / 7) as f32 * (cell.width + GAP),
                (slot % 7) as f32 * (cell.height + GAP),
            );
            let soft = self.theme.surface_soft;
            let color = self.pages.get(&day).map_or(soft, |pages| {
                #[allow(clippy::cast_precision_loss)]
                let share = (*pages as f32 / best as f32 * 4.0).ceil() / 4.0;
                mix(soft, self.theme.success, 0.2 + 0.8 * share)
            });
            round(&mut frame, corner, cell, 3.0, color);
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn view_year<'a, Message: 'a>(
    pages: BTreeMap<NaiveDate, u32>,
    first: NaiveDate,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    canvas::Canvas::new(Year {
        first,
        pages,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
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
            let ribbon = ribbon(Point::new(x - 5.0, 0.0), Size::new(10.0, 23.0));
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
