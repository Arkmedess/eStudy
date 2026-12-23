//! Grade da semana fixa: arrastar cria, puxar a borda muda a duração.

use std::cell::Cell;
use std::hash::{DefaultHasher, Hash, Hasher};

use estudy_domain::{DAY_WINDOW_END, DAY_WINDOW_START, RoutineBlock};
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_XS, RADIUS_CHIP,
    RADIUS_CONTROL,
};
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Font, Point, Rectangle, Renderer, Size, Theme, alignment, mouse};

use super::routine::RoutineMessage;
use super::week::{category_of, short_clock, shorten};

const DAY_NAMES: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];
/// Horários andam de meia em meia hora.
const STEP: u16 = 30;
/// Faixa, em cada borda do bloco, que muda a duração.
const EDGE: f32 = 7.0;
const COLUMN_GAP: f32 = 6.0;
/// Recuo de um bloco desenhado sobre outro no mesmo horário.
const OVERLAP: f32 = 14.0;
const INK_LEFT: f32 = 9.0;
const INK_TOP: f32 = 6.0;
/// Largura média de uma letra, em múltiplos do corpo.
const LETTER: f32 = 0.56;

/// Grade desenhada em `Canvas`, com o bloco escolhido em destaque.
pub(super) struct RoutineGrid<F> {
    pub(super) blocks: Vec<RoutineBlock>,
    pub(super) selected: Option<usize>,
    pub(super) theme: EstudyTheme,
    pub(super) send: F,
}

/// O que o ponteiro segura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Grip {
    Empty { day: usize },
    Whole(usize),
    Top(usize),
    Bottom(usize),
}

/// Arraste em curso, com os minutos de onde partiu e onde está.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Drag {
    grip: Grip,
    from: u16,
    at: u16,
}

#[derive(Default)]
pub(super) struct GridState {
    drag: Option<Drag>,
    cache: canvas::Cache,
    key: Cell<u64>,
}

/// Medidas da grade no tamanho atual.
struct Sheet {
    gutter: f32,
    header: f32,
    column: f32,
    height: f32,
    from: u16,
    to: u16,
}

impl Sheet {
    fn y(&self, minute: u16) -> f32 {
        let share = f32::from(minute.saturating_sub(self.from)) / f32::from(self.to - self.from);
        share.mul_add(self.height, self.header)
    }

    fn x(&self, day: u16) -> f32 {
        f32::from(day).mul_add(self.column + COLUMN_GAP, self.gutter)
    }

    fn day_at(&self, x: f32) -> Option<usize> {
        let right = |day: u16| self.x(day) + self.column;
        (0_u16..7)
            .find(|day| x >= self.x(*day) && x <= right(*day))
            .map(usize::from)
    }

    /// Meia hora sob a altura `y`, sempre dentro da grade.
    fn slot_at(&self, y: f32) -> u16 {
        (self.from..self.to)
            .step_by(usize::from(STEP))
            .take_while(|minute| self.y(*minute) <= y)
            .last()
            .unwrap_or(self.from)
    }
}

impl<F> RoutineGrid<F> {
    /// Horas exibidas: das 7h às 23h, ou mais quando um bloco passa disso.
    fn hours_shown(&self) -> (u16, u16) {
        let first = self.blocks.iter().map(|block| block.start).min();
        let last = self.blocks.iter().map(|block| block.end).max();
        let from = first.unwrap_or(DAY_WINDOW_START).min(DAY_WINDOW_START) / 60 * 60;
        let to = last.unwrap_or(DAY_WINDOW_END).max(DAY_WINDOW_END);
        (from, to.div_ceil(60) * 60)
    }

    fn sheet(&self, size: Size) -> Sheet {
        let (from, to) = self.hours_shown();
        let gutter = self.theme.fs(38.0);
        let header = self.theme.fs(FONT_SIZE_BASE) + 14.0;
        Sheet {
            gutter,
            header,
            column: ((size.width - gutter - 6.0 * COLUMN_GAP) / 7.0).max(1.0),
            height: (size.height - header).max(1.0),
            from,
            to,
        }
    }

    /// Horário de um bloco, já com o arraste em curso.
    fn span(&self, index: usize, drag: Option<Drag>) -> (u16, u16) {
        let block = &self.blocks[index];
        let (start, end) = (block.start, block.end);
        let Some(Drag { grip, from, at }) = drag else {
            return (start, end);
        };
        let (first, last) = self.hours_shown();
        match grip {
            Grip::Top(held) if held == index => (at.min(end.saturating_sub(STEP)), end),
            Grip::Bottom(held) if held == index => (start, (at + STEP).max(start + STEP)),
            Grip::Whole(held) if held == index => {
                let length = end - start;
                let start = (start + at)
                    .saturating_sub(from)
                    .clamp(first, last - length);
                (start, start + length)
            }
            _ => (start, end),
        }
    }

    /// Área de um bloco em um dia; o que cruza com um anterior fica recuado.
    fn area(&self, sheet: &Sheet, index: usize, day: u16, drag: Option<Drag>) -> Rectangle {
        let (start, end) = self.span(index, drag);
        let under = self.blocks[..index]
            .iter()
            .filter(|block| block.weekdays[usize::from(day)])
            .filter(|block| block.start < end && block.end > start)
            .fold(0.0, |total, _| total + OVERLAP)
            .min(sheet.column / 2.0);
        Rectangle {
            x: sheet.x(day) + 2.0 + under,
            y: sheet.y(start) + 1.0,
            width: sheet.column - 4.0 - under,
            height: sheet.y(end) - sheet.y(start) - 2.0,
        }
    }

    fn grip_at(&self, sheet: &Sheet, at: Point) -> Option<Grip> {
        let day = sheet.day_at(at.x).filter(|_| at.y >= sheet.header)?;
        let column = u16::try_from(day).unwrap_or(0);
        let hit = (0..self.blocks.len()).rev().find_map(|index| {
            let area = self.area(sheet, index, column, None);
            (self.blocks[index].weekdays[day] && area.contains(at)).then_some((index, area))
        });
        Some(match hit {
            Some((index, area)) if at.y > area.y + area.height - EDGE => Grip::Bottom(index),
            Some((index, area)) if at.y < area.y + EDGE => Grip::Top(index),
            Some((index, _)) => Grip::Whole(index),
            None => Grip::Empty { day },
        })
    }

    /// O que o arraste pede ao terminar. Sem mover, é um clique.
    fn finish(&self, drag: Drag) -> Option<RoutineMessage> {
        match drag.grip {
            Grip::Empty { .. } if drag.from == drag.at => Some(RoutineMessage::Select(None)),
            Grip::Empty { day } => {
                let (start, end) = drawn(drag);
                Some(RoutineMessage::Draw { day, start, end })
            }
            Grip::Whole(index) | Grip::Top(index) | Grip::Bottom(index) => {
                let block = &self.blocks[index];
                let id = block.id()?;
                let (start, end) = self.span(index, Some(drag));
                Some(if (start, end) == (block.start, block.end) {
                    RoutineMessage::Select(Some(id))
                } else {
                    RoutineMessage::Span { id, start, end }
                })
            }
        }
    }

    fn fingerprint(&self, drag: Option<Drag>, size: Size) -> u64 {
        let mut hasher = DefaultHasher::new();
        (drag, self.selected).hash(&mut hasher);
        for number in [size.width, size.height, self.theme.font_scale] {
            number.to_bits().hash(&mut hasher);
        }
        for color in [self.theme.card, self.theme.accent, self.theme.text_primary] {
            color.into_rgba8().hash(&mut hasher);
        }
        for block in &self.blocks {
            (&block.title, block.weekdays, block.start, block.end).hash(&mut hasher);
            (block.kind.label(), block.open).hash(&mut hasher);
        }
        hasher.finish()
    }

    fn paint(&self, frame: &mut Frame, drag: Option<Drag>) {
        let sheet = self.sheet(frame.size());
        self.paint_sheet(frame, &sheet);
        for day in 0_u16..7 {
            for index in 0..self.blocks.len() {
                if self.blocks[index].weekdays[usize::from(day)] {
                    let area = self.area(&sheet, index, day, drag);
                    self.paint_block(frame, index, area, self.span(index, drag));
                }
            }
        }
        if let Some((drag, day)) = drag.and_then(|drag| match drag.grip {
            Grip::Empty { day } if drag.from != drag.at => Some((drag, day)),
            _ => None,
        }) {
            let (start, end) = drawn(drag);
            let left = sheet.x(u16::try_from(day).unwrap_or(0));
            let area = Rectangle {
                x: left + 2.0,
                y: sheet.y(start) + 1.0,
                width: sheet.column - 4.0,
                height: sheet.y(end) - sheet.y(start) - 2.0,
            };
            fill(frame, area, RADIUS_CHIP, self.theme.accent_subtle);
            self.outline(frame, area);
            let hours = format!("{}–{}", short_clock(start), short_clock(end));
            self.write(
                frame,
                area,
                0.0,
                &hours,
                self.theme.accent,
                FONT_SANS_SEMIBOLD,
            );
        }
    }

    fn paint_sheet(&self, frame: &mut Frame, sheet: &Sheet) {
        let theme = self.theme;
        for (day, name) in (0_u16..7).zip(DAY_NAMES) {
            let column = Rectangle {
                x: sheet.x(day),
                y: sheet.header,
                width: sheet.column,
                height: sheet.height,
            };
            fill(frame, column, RADIUS_CONTROL, theme.bg);
            frame.fill_text(Text {
                content: name.to_string(),
                position: Point::new(column.center_x(), 0.0),
                color: theme.text_primary,
                size: theme.fs(FONT_SIZE_BASE).into(),
                font: FONT_SANS_SEMIBOLD,
                align_x: alignment::Horizontal::Center.into(),
                ..Text::default()
            });
        }
        let line = Stroke::default().with_color(theme.border_subtle);
        for hour in (sheet.from / 60 + 1)..(sheet.to / 60) {
            if hour % 2 != 0 {
                continue;
            }
            let y = sheet.y(hour * 60);
            for day in 0_u16..7 {
                let left = Point::new(sheet.x(day), y);
                let right = Point::new(left.x + sheet.column, y);
                frame.stroke(&Path::line(left, right), line);
            }
            frame.fill_text(Text {
                content: format!("{hour}h"),
                position: Point::new(0.0, y),
                color: theme.text_muted,
                size: theme.fs(FONT_SIZE_XS).into(),
                font: FONT_SANS,
                align_y: alignment::Vertical::Center,
                ..Text::default()
            });
        }
    }

    fn paint_block(
        &self,
        frame: &mut Frame,
        index: usize,
        area: Rectangle,
        (start, end): (u16, u16),
    ) {
        let block = &self.blocks[index];
        let category = category_of(Some(block.kind));
        let ink = category.solid(self.theme);
        // Em que dá para estudar fica só com o contorno: o tempo não está tomado.
        if block.open {
            fill(frame, area, RADIUS_CHIP, self.theme.card);
            let shape = Path::rounded_rectangle(area.position(), area.size(), RADIUS_CHIP.into());
            frame.stroke(&shape, Stroke::default().with_color(ink).with_width(1.2));
        } else {
            fill(frame, area, RADIUS_CHIP, category.chip(self.theme));
        }
        if self.selected == Some(index) {
            self.outline(frame, area);
        }
        let line = self.theme.fs(FONT_SIZE_XS) * 1.35;
        self.write(frame, area, 0.0, &block.title, ink, FONT_SANS_SEMIBOLD);
        if area.height >= line.mul_add(2.0, INK_TOP) {
            let hours = format!("{}–{}", short_clock(start), short_clock(end));
            self.write(frame, area, line, &hours, ink, FONT_SANS);
        }
    }

    fn outline(&self, frame: &mut Frame, area: Rectangle) {
        let shape = Path::rounded_rectangle(area.position(), area.size(), RADIUS_CHIP.into());
        let line = Stroke::default().with_color(self.theme.accent);
        frame.stroke(&shape, line.with_width(2.0));
    }

    /// Escreve no canto do bloco; o que não cabe na largura termina em reticências.
    fn write(
        &self,
        frame: &mut Frame,
        area: Rectangle,
        below: f32,
        text: &str,
        color: Color,
        font: Font,
    ) {
        let size = self.theme.fs(FONT_SIZE_XS);
        // Em um bloco de meia hora o nome sobe, para não passar da borda.
        let top = INK_TOP.min((area.height - size * 1.3) / 2.0).max(0.0);
        let room = (area.width - 2.0 * INK_LEFT) / (size * LETTER);
        let fits = (1_u8..=60).filter(|count| f32::from(*count) <= room);
        frame.fill_text(Text {
            content: shorten(text, fits.count()),
            position: Point::new(area.x + INK_LEFT, area.y + top + below),
            color,
            size: size.into(),
            font,
            ..Text::default()
        });
    }
}

fn fill(frame: &mut Frame, area: Rectangle, radius: f32, color: Color) {
    let shape = Path::rounded_rectangle(area.position(), area.size(), radius.into());
    frame.fill(&shape, color);
}

/// Trecho desenhado no espaço vazio, para cima ou para baixo.
fn drawn(drag: Drag) -> (u16, u16) {
    (drag.from.min(drag.at), drag.from.max(drag.at) + STEP)
}

impl<Message, F> canvas::Program<Message> for RoutineGrid<F>
where
    F: Fn(RoutineMessage) -> Message,
{
    type State = GridState;

    fn update(
        &self,
        state: &mut GridState,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let sheet = self.sheet(bounds.size());
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let at = cursor.position_in(bounds)?;
                let grip = self.grip_at(&sheet, at)?;
                let from = sheet.slot_at(at.y);
                state.drag = Some(Drag {
                    grip,
                    from,
                    at: from,
                });
                Some(canvas::Action::capture())
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let drag = state.drag.as_mut()?;
                let at = sheet.slot_at(cursor.position()?.y - bounds.y);
                (drag.at != at).then(|| {
                    drag.at = at;
                    canvas::Action::request_redraw()
                })
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let message = self.finish(state.drag.take()?)?;
                Some(canvas::Action::publish((self.send)(message)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &GridState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = self.fingerprint(state.drag, bounds.size());
        if state.key.get() != key {
            state.cache.clear();
            state.key.set(key);
        }
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            self.paint(frame, state.drag);
        })]
    }

    fn mouse_interaction(
        &self,
        state: &GridState,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        let under = || {
            let at = cursor.position_in(bounds)?;
            self.grip_at(&self.sheet(bounds.size()), at)
        };
        match state.drag.map(|drag| drag.grip).or_else(under) {
            Some(Grip::Top(_) | Grip::Bottom(_)) => mouse::Interaction::ResizingVertically,
            Some(Grip::Whole(_)) if state.drag.is_some() => mouse::Interaction::Grabbing,
            Some(Grip::Whole(_)) => mouse::Interaction::Pointer,
            Some(Grip::Empty { .. }) => mouse::Interaction::Crosshair,
            None => mouse::Interaction::default(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use estudy_domain::{RoutineKind, routine_blocks};
    use estudy_ui_kit::{ThemeMode, ThemePreset};
    use iced::widget::canvas::Program;

    const BOUNDS: Rectangle = Rectangle {
        x: 40.0,
        y: 80.0,
        width: 900.0,
        height: 700.0,
    };

    fn grid() -> RoutineGrid<fn(RoutineMessage) -> RoutineMessage> {
        let monday = "2026-12-21".parse().unwrap();
        let work = RoutineBlock::new(RoutineKind::Work, 1, 13 * 60, 17 * 60);
        let events = work
            .change(&[], monday, "2026-12-21T09:00:00Z".parse().unwrap())
            .save;
        RoutineGrid {
            blocks: routine_blocks(&events),
            selected: None,
            theme: EstudyTheme::resolve(ThemePreset::OlivaOrganico, ThemeMode::Light),
            send: |message| message,
        }
    }

    /// Aperta em um ponto, arrasta até outro e solta.
    fn drag(from: (u16, f32), to: f32) -> Option<RoutineMessage> {
        let grid = grid();
        let sheet = grid.sheet(BOUNDS.size());
        let x = BOUNDS.x + sheet.x(from.0) + 30.0;
        let mut state = GridState::default();
        let mut send = |event, y: f32| {
            let cursor = mouse::Cursor::Available(Point::new(x, BOUNDS.y + y));
            let action = grid.update(&mut state, &canvas::Event::Mouse(event), BOUNDS, cursor);
            action.and_then(|action| action.into_inner().0)
        };
        let button = mouse::Button::Left;
        send(mouse::Event::ButtonPressed(button), from.1);
        let position = Point::ORIGIN;
        send(mouse::Event::CursorMoved { position }, to);
        send(mouse::Event::ButtonReleased(button), to)
    }

    #[test]
    fn dragging_empty_space_draws_a_block() {
        let sheet = grid().sheet(BOUNDS.size());
        let made = drag((4, sheet.y(18 * 60) + 2.0), sheet.y(19 * 60) + 2.0);
        assert_eq!(
            made,
            Some(RoutineMessage::Draw {
                day: 4,
                start: 18 * 60,
                end: 19 * 60 + 30
            })
        );
    }

    #[test]
    fn pulling_the_lower_edge_changes_the_end_for_every_day() {
        let grid = grid();
        let sheet = grid.sheet(BOUNDS.size());
        let pulled = drag((1, sheet.y(17 * 60) - 4.0), sheet.y(18 * 60) - 4.0);
        assert!(matches!(
            pulled,
            Some(RoutineMessage::Span {
                start: 780,
                end: 1080,
                ..
            })
        ));
    }

    #[test]
    fn a_plain_click_selects_the_block_or_nothing() {
        let sheet = grid().sheet(BOUNDS.size());
        let middle = sheet.y(15 * 60);
        assert!(matches!(
            drag((1, middle), middle),
            Some(RoutineMessage::Select(Some(_)))
        ));
        assert_eq!(
            drag((2, middle), middle),
            Some(RoutineMessage::Select(None))
        );
    }
}
