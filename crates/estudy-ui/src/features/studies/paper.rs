//! Folha pautada da anotação que ainda não começou.

use iced::widget::canvas::{self, Geometry, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Theme, mouse};

/// Distância entre as linhas da pauta.
const LINE_GAP: f32 = 34.0;
/// Onde passa a linha vertical da margem.
const MARGIN: f32 = 38.0;

/// Linhas de caderno que ocupam a sobra da página.
pub(super) struct RuledPaper {
    /// Cor da pauta.
    pub line: Color,
    /// Cor da linha da margem.
    pub margin: Color,
}

impl<Message> canvas::Program<Message> for RuledPaper {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let mut y = LINE_GAP;
        while y < bounds.height {
            let rule = Path::line(Point::new(0.0, y), Point::new(bounds.width, y));
            frame.stroke(&rule, Stroke::default().with_color(self.line));
            y += LINE_GAP;
        }
        let edge = Path::line(Point::new(MARGIN, 0.0), Point::new(MARGIN, bounds.height));
        frame.stroke(&edge, Stroke::default().with_color(self.margin));
        vec![frame.into_geometry()]
    }
}
