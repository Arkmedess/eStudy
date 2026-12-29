//! Saldo de cada dia do mês: cheio até hoje, tracejado no que está previsto.

use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_XS, Icon,
};
use iced::advanced::svg::Svg;
use iced::alignment::{Horizontal, Vertical};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineDash, Path, Stroke, Text};
use iced::{Length, Point, Rectangle, Renderer, Size, Theme, mouse};

use super::parts::View;
use crate::shared::plants::blend;

const AXIS: f32 = 24.0;
const EDGE: f32 = 4.0;
const MARKER: f32 = 12.0;
/// Folga no alto para os marcadores.
const HEADROOM: f32 = 1.16;
/// Dias com número no eixo.
const MARKS: [u16; 6] = [1, 5, 10, 15, 20, 25];

/// Entrada ou conta grande marcada na linha.
pub(super) struct Marker {
    /// Dia do mês, a partir de zero.
    pub(super) at: usize,
    pub(super) icon: Icon,
    pub(super) color: CategoryColor,
}

struct Flow {
    markers: Vec<Marker>,
    lived: Vec<i64>,
    planned: Vec<i64>,
    theme: EstudyTheme,
}

pub(super) fn view_flow<'a>(
    (lived, planned): (Vec<i64>, Vec<i64>),
    markers: Vec<Marker>,
    height: Length,
    theme: EstudyTheme,
) -> View<'a> {
    Canvas::new(Flow {
        markers,
        lived,
        planned,
        theme,
    })
    .width(Length::Fill)
    .height(height)
    .into()
}

/// Onde cada dia e cada valor caem na tela.
struct Scale {
    step: f32,
    low: f32,
    high: f32,
    floor: f32,
}

#[allow(clippy::cast_precision_loss)]
fn number(value: i64) -> f32 {
    value as f32
}

fn position(index: usize) -> f32 {
    f32::from(u16::try_from(index).unwrap_or(u16::MAX))
}

impl Scale {
    fn x(&self, index: f32) -> f32 {
        EDGE + index * self.step
    }

    fn y(&self, cents: i64) -> f32 {
        let share = (number(cents) - self.low) / (self.high - self.low);
        self.floor - share * (self.floor - EDGE)
    }
}

impl Flow {
    fn days(&self) -> usize {
        self.lived.len() + self.planned.len().saturating_sub(1)
    }

    fn scale(&self, bounds: Rectangle) -> Scale {
        let values = || self.lived.iter().chain(&self.planned).copied();
        let high = number(values().max().unwrap_or(0)).max(1.0);
        Scale {
            step: (bounds.width - EDGE * 2.0) / position(self.days().max(2) - 1),
            low: number(values().min().unwrap_or(0)).min(0.0),
            high: high * HEADROOM,
            floor: bounds.height - AXIS,
        }
    }

    /// Degraus: o saldo só muda no dia em que algo acontece.
    fn steps(scale: &Scale, values: &[i64], from: usize) -> Vec<Point> {
        let mut points: Vec<Point> = Vec::new();
        for (index, cents) in values.iter().enumerate() {
            let point = Point::new(scale.x(position(from + index)), scale.y(*cents));
            if let Some(last) = points.last().copied() {
                points.push(Point::new(point.x, last.y));
            }
            points.push(point);
        }
        points
    }

    fn balance(&self, at: usize) -> Option<i64> {
        let ahead = || self.planned.get(at + 1 - self.lived.len().min(at + 1));
        self.lived.get(at).or_else(ahead).copied()
    }

    /// Quem cai no mesmo dia fica lado a lado.
    fn draw_markers(&self, frame: &mut Frame, scale: &Scale, width: f32) {
        for (index, marker) in self.markers.iter().enumerate() {
            let Some(cents) = self.balance(marker.at) else {
                continue;
            };
            let before = self.markers[..index].iter();
            let beside = before.filter(|other| other.at == marker.at).count();
            let x = scale.x(position(marker.at)) + position(beside) * (MARKER * 2.0 + 3.0);
            let center = Point::new(
                x.clamp(MARKER + 2.0, width - MARKER - 2.0),
                scale.y(cents).max(MARKER + 2.0),
            );
            frame.fill(&Path::circle(center, MARKER + 2.0), self.theme.card);
            frame.fill(&Path::circle(center, MARKER), marker.color.chip(self.theme));
            let side = MARKER * 1.16;
            let corner = Point::new(center.x - side / 2.0, center.y - side / 2.0);
            let art = Svg::new(marker.icon.cached_handle()).color(marker.color.solid(self.theme));
            frame.draw_svg(Rectangle::new(corner, Size::new(side, side)), art);
        }
    }

    fn draw_axis(&self, frame: &mut Frame, scale: &Scale, width: f32) {
        let zero = scale.y(0);
        frame.stroke(
            &Path::line(Point::new(EDGE, zero), Point::new(width - EDGE, zero)),
            Stroke::default()
                .with_color(self.theme.border_subtle)
                .with_width(1.0),
        );
        let last = u16::try_from(self.days()).unwrap_or(31);
        let today = u16::try_from(self.lived.len()).unwrap_or(1);
        let running = !self.planned.is_empty();
        let far = |day: &u16| !running || day.abs_diff(today) > 2;
        let marks = MARKS.into_iter().chain([last]).filter(far);
        for day in marks {
            self.mark(frame, scale, (day, last), &day.to_string(), false);
        }
        if running {
            self.mark(frame, scale, (today, last), "hoje", true);
        }
    }

    fn mark(&self, frame: &mut Frame, scale: &Scale, at: (u16, u16), label: &str, strong: bool) {
        let (day, last) = at;
        let align_x = match day {
            1 => Horizontal::Left,
            _ if day == last => Horizontal::Right,
            _ => Horizontal::Center,
        };
        let (font, color) = if strong {
            (FONT_SANS_SEMIBOLD, self.theme.text_primary)
        } else {
            (FONT_SANS, self.theme.text_muted)
        };
        frame.fill_text(Text {
            content: label.to_string(),
            position: Point::new(scale.x(f32::from(day) - 1.0), scale.floor + AXIS),
            color,
            size: self.theme.fs(FONT_SIZE_XS).into(),
            font,
            align_x: align_x.into(),
            align_y: Vertical::Bottom,
            ..Text::default()
        });
    }
}

fn trace(points: &[Point]) -> Path {
    Path::new(|builder| {
        let mut points = points.iter();
        if let Some(first) = points.next() {
            builder.move_to(*first);
        }
        for point in points {
            builder.line_to(*point);
        }
    })
}

impl<Message> canvas::Program<Message> for Flow {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let scale = self.scale(bounds);
        let lived = Self::steps(&scale, &self.lived, 0);
        if let (Some(first), Some(last)) = (lived.first(), lived.last()) {
            let mut area = lived.clone();
            area.push(Point::new(last.x, scale.y(0)));
            area.push(Point::new(first.x, scale.y(0)));
            frame.fill(&trace(&area), CategoryColor::Slate.chip(self.theme));
        }
        let from = self.lived.len().saturating_sub(1);
        let planned = Self::steps(&scale, &self.planned, from);
        if let (Some(first), Some(last)) = (planned.first(), planned.last()) {
            let mut area = planned.clone();
            area.push(Point::new(last.x, scale.y(0)));
            area.push(Point::new(first.x, scale.y(0)));
            let faint = blend(self.theme.card, CategoryColor::Slate.chip(self.theme), 0.35);
            frame.fill(&trace(&area), faint);
        }
        let line = Stroke::default()
            .with_color(CategoryColor::Slate.solid(self.theme))
            .with_width(2.0);
        frame.stroke(&trace(&lived), line);
        frame.stroke(
            &trace(&planned),
            Stroke {
                line_dash: LineDash {
                    segments: &[4.0, 4.0],
                    offset: 0,
                },
                ..line
            },
        );
        self.draw_axis(&mut frame, &scale, bounds.width);
        self.draw_markers(&mut frame, &scale, bounds.width);
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::float_cmp)]
    fn the_month_fills_the_width_and_debt_stays_inside() {
        let flow = Flow {
            markers: Vec::new(),
            lived: vec![100, 100, -50],
            planned: vec![-50, 200],
            theme: EstudyTheme::resolve(
                estudy_ui_kit::ThemePreset::OlivaOrganico,
                estudy_ui_kit::ThemeMode::Light,
            ),
        };
        let bounds = Rectangle::with_size(Size::new(308.0, 190.0));
        let scale = flow.scale(bounds);
        assert_eq!(flow.days(), 4);
        let known: Vec<_> = (0..5).map(|at| flow.balance(at)).collect();
        assert_eq!(known, [Some(100), Some(100), Some(-50), Some(200), None]);
        assert_eq!(scale.x(3.0), 304.0);
        let points = Flow::steps(&scale, &flow.lived, 0);
        assert!(points.iter().all(|point| point.y <= scale.floor + 0.01));
        assert!(points.iter().all(|point| point.y >= EDGE));
    }
}
