//! Moldura da janela: o app desenha a própria barra, então também cuida de mover e redimensionar.

use iced::mouse::Interaction;
use iced::widget::{column, mouse_area, row, space};
use iced::window::Direction;
use iced::{Element, Length, Point};

use super::top_bar::BAR_HEIGHT;
use crate::app::AppMessage;

/// Fina o bastante para não cobrir a barra de rolagem, que encosta na borda.
const EDGE: f32 = 4.0;
/// Os cantos pegam um pouco mais, por serem alvos menores.
const CORNER: f32 = 10.0;
/// Quanto o ponteiro anda, com o botão apertado, até o clique virar arraste.
const DRAG_START: f32 = 4.0;

/// Clique na faixa do topo. O arraste só começa quando o ponteiro anda: começando já no aperto,
/// o sistema ficaria com o segundo clique, o que maximiza.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum BarPress {
    #[default]
    Released,
    Held,
    From(Point),
}

impl BarPress {
    fn on_move(self, now: Point) -> AppMessage {
        match self {
            Self::From(start) if start.distance(now) >= DRAG_START => AppMessage::WindowDrag,
            Self::From(_) => AppMessage::WindowBar(self),
            Self::Released | Self::Held => AppMessage::WindowBar(Self::From(now)),
        }
    }
}

/// Faixa atrás da tela: só recebe o clique que nenhum botão ou texto do topo quis.
pub(crate) fn view_drag_strip<'a>(press: BarPress) -> Element<'a, AppMessage> {
    let strip = mouse_area(space().width(Length::Fill).height(BAR_HEIGHT))
        .on_press(AppMessage::WindowBar(BarPress::Held))
        .on_release(AppMessage::WindowBar(BarPress::Released))
        .on_double_click(AppMessage::WindowToggleMaximize);
    if press == BarPress::Released {
        return strip.into();
    }
    strip
        .on_move(move |now| press.on_move(now))
        .on_exit(AppMessage::WindowDrag)
        .into()
}

/// Bordas e cantos que mudam o tamanho; o miolo deixa o clique passar.
pub(crate) fn view_resize_edges<'a>() -> Element<'a, AppMessage> {
    let side = |direction| edge(direction, EDGE.into(), Length::Fill);
    let corner = |direction| edge(direction, CORNER.into(), CORNER.into());
    let line = |left, middle, right| {
        row![
            corner(left),
            edge(middle, Length::Fill, EDGE.into()),
            corner(right)
        ]
    };
    column![
        line(Direction::NorthWest, Direction::North, Direction::NorthEast),
        row![
            side(Direction::West),
            space().width(Length::Fill),
            side(Direction::East)
        ]
        .height(Length::Fill),
        line(Direction::SouthWest, Direction::South, Direction::SouthEast)
            .align_y(iced::Alignment::End),
    ]
    .into()
}

fn edge<'a>(direction: Direction, width: Length, height: Length) -> Element<'a, AppMessage> {
    mouse_area(space().width(width).height(height))
        .on_press(AppMessage::WindowResize(direction))
        .interaction(pointer(direction))
        .into()
}

const fn pointer(direction: Direction) -> Interaction {
    match direction {
        Direction::North | Direction::South => Interaction::ResizingVertically,
        Direction::East | Direction::West => Interaction::ResizingHorizontally,
        Direction::NorthEast | Direction::SouthWest => Interaction::ResizingDiagonallyUp,
        Direction::NorthWest | Direction::SouthEast => Interaction::ResizingDiagonallyDown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shaky_click_does_not_drag_the_window() {
        let start = Point::new(200.0, 20.0);
        let press = BarPress::From(start);

        assert!(matches!(
            BarPress::Held.on_move(start),
            AppMessage::WindowBar(BarPress::From(from)) if from == start
        ));
        assert!(matches!(
            press.on_move(Point::new(202.0, 21.0)),
            AppMessage::WindowBar(kept) if kept == press
        ));
        assert!(matches!(
            press.on_move(Point::new(205.0, 20.0)),
            AppMessage::WindowDrag
        ));
    }
}
