//! Mapa pequeno do que está ligado ao assunto aberto.

use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, alignment, mouse};
use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};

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

/// Item sob o ponteiro e o desenho já pronto.
#[derive(Default)]
pub(super) struct MapState {
    hovered: Option<usize>,
    cache: canvas::Cache,
    key: Cell<u64>,
}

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

    fn hit(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Option<usize> {
        let at = cursor.position_in(bounds)?;
        let points = self.positions(bounds);
        points.iter().position(|point| point.distance(at) <= HIT)
    }

    /// Muda sempre que o desenho mudaria.
    fn fingerprint(&self, hovered: Option<usize>, size: Size) -> u64 {
        let mut hasher = DefaultHasher::new();
        hovered.hash(&mut hasher);
        (size.width.to_bits(), size.height.to_bits()).hash(&mut hasher);
        self.text_size.to_bits().hash(&mut hasher);
        for color in [self.center, self.line, self.ink] {
            color.into_rgba8().hash(&mut hasher);
        }
        for node in &self.nodes {
            (&node.label, node.color.into_rgba8()).hash(&mut hasher);
        }
        hasher.finish()
    }

    fn paint(&self, frame: &mut Frame, size: Size, hovered: Option<usize>) {
        let bounds = Rectangle::new(Point::ORIGIN, size);
        let center = frame.center();
        let points = self.positions(bounds);
        for (index, (point, node)) in points.iter().zip(&self.nodes).enumerate() {
            let (color, width) = if hovered == Some(index) {
                (node.color, 2.5)
            } else {
                (self.line, 1.5)
            };
            let line = Stroke::default().with_color(color).with_width(width);
            frame.stroke(&Path::line(center, *point), line);
        }
        let ring = Stroke::default().with_color(self.line).with_width(1.5);
        frame.stroke(&Path::circle(center, 21.0), ring);
        frame.fill(&Path::circle(center, 15.0), self.center);
        for (index, (point, node)) in points.into_iter().zip(&self.nodes).enumerate() {
            let mut radius = DOT;
            if hovered == Some(index) {
                let halo = Color {
                    a: 0.22,
                    ..node.color
                };
                frame.fill(&Path::circle(point, DOT + 7.0), halo);
                radius += 1.5;
            }
            frame.fill(&Path::circle(point, radius), node.color);
            frame.fill_text(Text {
                content: node.label.clone(),
                position: Point::new(point.x, point.y + DOT + 3.0),
                color: self.ink,
                size: self.text_size.into(),
                align_x: alignment::Horizontal::Center.into(),
                ..Text::default()
            });
        }
    }
}

impl<Message: Clone> canvas::Program<Message> for LinkMap<Message> {
    type State = MapState;

    fn update(
        &self,
        state: &mut MapState,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match event {
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over = self.hit(bounds, cursor);
                (over != state.hovered).then(|| {
                    state.hovered = over;
                    canvas::Action::request_redraw()
                })
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let node = self.nodes.get(self.hit(bounds, cursor)?)?;
                Some(canvas::Action::publish(node.open.clone()).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &MapState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = self.fingerprint(state.hovered, bounds.size());
        if state.key.get() != key {
            state.cache.clear();
            state.key.set(key);
        }
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            self.paint(frame, bounds.size(), state.hovered);
        })]
    }

    fn mouse_interaction(
        &self,
        _state: &MapState,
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

#[cfg(test)]
mod tests {
    use super::*;
    use estudy_ui_kit::{EstudyTheme, ThemeMode, ThemePreset};
    use iced::widget::canvas::Program;

    fn map() -> LinkMap<()> {
        let ink = EstudyTheme::resolve(ThemePreset::OlivaOrganico, ThemeMode::Light).text_primary;
        let node = |label: &str| MapNode {
            label: label.to_string(),
            color: ink,
            open: (),
        };
        LinkMap {
            nodes: vec![node("Heaps"), node("Cartões: 1")],
            center: ink,
            line: ink,
            ink,
            text_size: 10.0,
        }
    }

    #[test]
    fn pointing_at_an_item_highlights_it_and_leaving_clears_it() {
        let map = map();
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(200.0, 150.0));
        let mut state = MapState::default();
        let moved = canvas::Event::Mouse(mouse::Event::CursorMoved {
            position: Point::ORIGIN,
        });
        let over_first = mouse::Cursor::Available(map.positions(bounds)[0]);

        let action = map.update(&mut state, &moved, bounds, over_first);
        assert!(action.is_some());
        assert_eq!(state.hovered, Some(0));

        let away = mouse::Cursor::Available(Point::new(1.0, 1.0));
        assert!(map.update(&mut state, &moved, bounds, away).is_some());
        assert_eq!(state.hovered, None);
    }
}
