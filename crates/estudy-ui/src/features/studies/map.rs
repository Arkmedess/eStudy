//! Mapa pequeno do que está ligado ao assunto aberto.

use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Theme, alignment, mouse};

/// Um item ligado: nome, cor e o que abrir ao clicar.
pub(super) struct MapNode<Message> {
    pub(super) label: String,
    pub(super) color: Color,
    pub(super) open: Message,
}

/// Desenho radial com o assunto no centro.
pub(super) struct LinkMap<Message> {
    pub(super) nodes: Vec<MapNode<Message>>,
    pub(super) center: Color,
    pub(super) line: Color,
    pub(super) ink: Color,
    pub(super) text_size: f32,
}

/// Raio de cada item e folga do clique.
const DOT: f32 = 8.0;
const HIT: f32 = 20.0;

impl<Message> LinkMap<Message> {
    /// Posições em elipse, começando no alto.
    fn positions(&self, bounds: Rectangle) -> Vec<Point> {
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let (rx, ry) = (bounds.width / 2.0 - 46.0, bounds.height / 2.0 - 26.0);
        let count = u16::try_from(self.nodes.len().max(1)).unwrap_or(u16::MAX);
        let step = std::f32::consts::TAU / f32::from(count);
        (0..count)
            .take(self.nodes.len())
            .map(|i| {
                let angle = step.mul_add(f32::from(i), -std::f32::consts::FRAC_PI_2);
                Point::new(
                    rx.mul_add(angle.cos(), center.x),
                    ry.mul_add(angle.sin(), center.y),
                )
            })
            .collect()
    }

    fn hit(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<&MapNode<Message>> {
        let at = cursor.position_in(bounds)?;
        let found = self.positions(bounds).into_iter().zip(&self.nodes);
        found
            .filter(|(point, _)| point.distance(at) <= HIT)
            .map(|(_, node)| node)
            .next()
    }
}

impl<Message: Clone> canvas::Program<Message> for LinkMap<Message> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return None;
        };
        let node = self.hit(bounds, cursor)?;
        Some(canvas::Action::publish(node.open.clone()).and_capture())
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let points = self.positions(bounds);
        for point in &points {
            let line = Stroke::default().with_color(self.line).with_width(1.5);
            frame.stroke(&Path::line(center, *point), line);
        }
        frame.fill(&Path::circle(center, 16.0), self.center);
        for (point, node) in points.into_iter().zip(&self.nodes) {
            frame.fill(&Path::circle(point, DOT), node.color);
            frame.fill_text(Text {
                content: node.label.clone(),
                position: Point::new(point.x, point.y + DOT + 2.0),
                color: self.ink,
                size: self.text_size.into(),
                align_x: alignment::Horizontal::Center.into(),
                ..Text::default()
            });
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &(),
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.hit(bounds, cursor).is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
