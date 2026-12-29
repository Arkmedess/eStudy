//! Movimento comum a todos os pets: uma linha do tempo por pose, igual para qualquer aparência.
//!
//! O tempo vira um [`Moment`] de poucos valores, e cada pet só precisa saber se desenhar nele.
//! Entre dois momentos nada é redesenhado.

use estudy_domain::Rarity;
use iced::time::{Duration, Instant};
use iced::widget::canvas::{self, Event, Frame, Geometry};
use iced::{Element, Length, Point, Rectangle, Renderer, Theme, mouse, window};

use crate::motion::redraw;
use crate::pet::{PetLook, PetPose, pet_handle};

/// Pálpebras por cima do que a pose pede.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Lids {
    /// Como na pose.
    #[default]
    Rest,
    /// Piscando.
    Shut,
    /// Espiando de olho entreaberto.
    Peek,
}

/// Instante do movimento; o padrão é o desenho parado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Moment {
    /// Passo do ciclo da pose: respiração, passada, bocejo ou braços.
    pub step: u8,
    /// Folha do livro no ar, de `1` a `3`.
    pub leaf: u8,
    /// Olhos.
    pub lids: Lids,
    /// Rabo: `-1`, `0` ou `1`.
    pub tail: i8,
    /// Para onde olha, em cada eixo de `-1` a `1`.
    pub gaze: (i8, i8),
    /// Orelhas em pé.
    pub perk: bool,
    /// Virado para a esquerda.
    pub flip: bool,
    /// Passo do movimento próprio dos raros e lendários, de `0` (parado) a `7`.
    pub flair: u8,
}

const BLINK_EVERY: f32 = 4.6;
const BLINK: f32 = 0.14;
const BREATH: f32 = 0.8;
const WAG: f32 = 0.16;
const HOP: f32 = 0.36;
/// Quadro dos trechos contínuos, como o pulo.
const FRAME: f32 = 0.033;
/// Folga para o quadro cair depois da virada, e não um instante antes dela.
const PAST: f32 = 0.002;
/// Altura do pulo em relação à largura do pet; cabe na folga acima das orelhas.
const LIFT: f32 = 0.045;
/// Distância, em larguras do pet, em que ele percebe o ponteiro.
const SIGHT: f32 = 2.4;

/// Quadro atual de um ciclo de quadros de `each` segundos, e quanto falta para o próximo.
fn cycle<T: Copy>(time: f32, each: f32, frames: &[T]) -> (T, f32) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = (time / each).floor() as usize;
    let left = each - time.rem_euclid(each) + PAST;
    (frames[count % frames.len()], left)
}

/// O que se mexe sozinho em cada pose, e em quantos segundos muda.
fn alone(pose: PetPose, time: f32) -> (Moment, f32) {
    let rest = Moment::default();
    match pose {
        PetPose::Sleep | PetPose::Nap => {
            let (step, left) = cycle(time, BREATH, &[0, 1, 2, 1]);
            (Moment { step, ..rest }, left)
        }
        PetPose::Read => {
            let (side, left) = cycle(time, 1.3, &[0, -1, 0, 1]);
            let gaze = (side, 0);
            (Moment { gaze, ..rest }, left)
        }
        PetPose::Yawn => {
            let (step, left) = cycle(time, 0.6, &[0, 0, 1, 2, 2, 2, 1, 0]);
            (Moment { step, ..rest }, left)
        }
        PetPose::Cheer => {
            let (step, _) = cycle(time, 0.18, &[0, 1]);
            (Moment { step, ..rest }, FRAME)
        }
        PetPose::Walk => {
            let (step, left) = cycle(time, 0.12, &[0, 1, 2, 3]);
            (Moment { step, ..rest }, left)
        }
        _ => {
            let at = time.rem_euclid(BLINK_EVERY);
            let open = BLINK_EVERY - BLINK;
            if at < open {
                (rest, open - at)
            } else {
                let lids = Lids::Shut;
                (Moment { lids, ..rest }, BLINK_EVERY - at)
            }
        }
    }
}

/// O que o ponteiro em cima acrescenta, `time` segundos depois de chegar.
fn petted(pose: PetPose, time: f32, base: Moment) -> (Moment, f32) {
    let sleeping = matches!(pose, PetPose::Sleep | PetPose::Nap);
    let (tail, left) = cycle(time, if sleeping { WAG * 2.0 } else { WAG }, &[0, 1, 0, -1]);
    let mut moment = Moment {
        tail,
        perk: true,
        ..base
    };
    let mut wait = left;
    if sleeping {
        moment.lids = Lids::Peek;
    } else if pose == PetPose::Read {
        let (leaf, turn) = cycle(time, 0.13, &[1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        moment.leaf = leaf;
        wait = wait.min(turn);
    }
    (moment, wait)
}

/// Movimento que só os raros e os lendários têm: em surtos, para a tela descansar entre eles.
///
/// Com o ponteiro em cima, não para.
fn flair(rarity: Rarity, time: f32, touched: bool) -> (u8, f32) {
    /// Segundos de cada passo, passos por surto e segundos de um surto ao outro.
    const fn rhythm(rarity: Rarity) -> Option<(f32, u8, f32)> {
        match rarity {
            Rarity::Common => None,
            Rarity::Rare => Some((0.15, 8, 5.2)),
            Rarity::Legendary => Some((0.13, 24, 7.4)),
        }
    }
    let Some((each, steps, every)) = rhythm(rarity) else {
        return (0, f32::MAX);
    };
    let length = each * f32::from(steps);
    // O primeiro surto espera um pouco, para o pet aparecer parado.
    let into = if touched {
        time.rem_euclid(length)
    } else {
        time.rem_euclid(every) - (every - length)
    };
    if into < 0.0 {
        return (0, -into + PAST);
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let step = (into / each) as u8;
    (step % 8, each - into.rem_euclid(each) + PAST)
}

/// Quanto ele sai do chão, em larguras.
fn lift(pose: PetPose, time: f32, hover: Option<f32>) -> f32 {
    match (pose, hover) {
        (PetPose::Cheer, _) => (time * 7.0).sin().abs() * LIFT,
        (PetPose::Sleep | PetPose::Nap | PetPose::Read | PetPose::Walk, _) | (_, None) => 0.0,
        (_, Some(since)) if since < HOP => (since / HOP * std::f32::consts::PI).sin() * LIFT,
        _ => 0.0,
    }
}

/// Relógio de um pet em cena.
#[derive(Debug, Default)]
pub(crate) struct PetClock {
    start: Option<Instant>,
    time: f32,
    /// Quando o ponteiro chegou, no tempo do pet.
    touched: Option<f32>,
    gaze: (i8, i8),
    /// Janela em segundo plano: ele espera.
    away: bool,
}

impl PetClock {
    /// Trata o evento do pet que ocupa `area`; devolve quando pedir outro quadro.
    pub(crate) fn update(
        &mut self,
        event: &Event,
        (rarity, pose, area): (Rarity, PetPose, Rectangle),
        cursor: mouse::Cursor,
    ) -> Option<window::RedrawRequest> {
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let before = (self.touched.is_some(), self.gaze);
                self.notice(area, cursor);
                let changed = before != (self.touched.is_some(), self.gaze);
                changed.then_some(window::RedrawRequest::NextFrame)
            }
            Event::Window(window::Event::Unfocused) => {
                self.away = true;
                None
            }
            Event::Window(window::Event::Focused) => {
                self.away = false;
                Some(window::RedrawRequest::NextFrame)
            }
            Event::Window(window::Event::RedrawRequested(now)) if !self.away => {
                let start = *self.start.get_or_insert(*now);
                self.time = now.duration_since(start).as_secs_f32();
                let wait = self.wait(rarity, pose).max(FRAME / 2.0);
                Some(window::RedrawRequest::At(
                    *now + Duration::from_secs_f32(wait),
                ))
            }
            _ => None,
        }
    }

    fn notice(&mut self, area: Rectangle, cursor: mouse::Cursor) {
        if cursor.is_over(area) {
            self.touched.get_or_insert(self.time);
        } else {
            self.touched = None;
        }
        self.gaze = cursor
            .position()
            .map_or((0, 0), |point| glance(area, point));
    }

    fn hover(&self) -> Option<f32> {
        self.touched.map(|since| self.time - since)
    }

    fn wait(&self, rarity: Rarity, pose: PetPose) -> f32 {
        let (base, mut wait) = alone(pose, self.time);
        wait = wait.min(flair(rarity, self.time, self.touched.is_some()).1);
        if let Some(since) = self.hover() {
            wait = wait.min(petted(pose, since, base).1);
            if since < HOP {
                wait = FRAME;
            }
        }
        wait
    }

    /// O desenho de agora e quanto ele sai do chão, em larguras.
    pub(crate) fn now(&self, rarity: Rarity, pose: PetPose) -> (Moment, f32) {
        let (mut moment, _) = alone(pose, self.time);
        if let Some(since) = self.hover() {
            moment = petted(pose, since, moment).0;
        }
        moment.flair = flair(rarity, self.time, self.touched.is_some()).0;
        if !matches!(pose, PetPose::Read | PetPose::Walk) && self.gaze != (0, 0) {
            moment.gaze = self.gaze;
        }
        (moment, lift(pose, self.time, self.hover()))
    }
}

/// Lado para onde olhar quando o ponteiro está por perto.
fn glance(area: Rectangle, point: Point) -> (i8, i8) {
    let eyes = Point::new(area.center_x(), area.y + area.height * 0.4);
    let (dx, dy) = (point.x - eyes.x, point.y - eyes.y);
    if dx.hypot(dy) > area.width * SIGHT {
        return (0, 0);
    }
    let side = |distance: f32| {
        let dead = area.width * 0.18;
        i8::from(distance > dead) - i8::from(distance < -dead)
    };
    (side(dx), side(dy))
}

struct Alive {
    look: PetLook,
    pose: PetPose,
}

impl<Message> canvas::Program<Message> for Alive {
    type State = PetClock;

    fn update(
        &self,
        clock: &mut PetClock,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if self.look.still {
            return None;
        }
        clock
            .update(event, (self.look.rarity(), self.pose, bounds), cursor)
            .map(redraw)
    }

    fn draw(
        &self,
        clock: &PetClock,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let (moment, lift) = if self.look.still {
            (Moment::default(), 0.0)
        } else {
            clock.now(self.look.rarity(), self.pose)
        };
        let mut frame = Frame::new(renderer, bounds.size());
        let area = Rectangle::new(Point::new(0.0, -lift * bounds.width), bounds.size());
        frame.draw_svg(area, &pet_handle(self.look, self.pose, moment));
        vec![frame.into_geometry()]
    }
}

/// O pet na largura dada; a altura acompanha a pose. Ele respira, pisca e reage ao ponteiro.
#[must_use]
pub fn view_pet<'a, Message: 'a>(look: PetLook, pose: PetPose, width: f32) -> Element<'a, Message> {
    canvas::Canvas::new(Alive { look, pose })
        .width(Length::Fixed(width))
        .height(Length::Fixed(pose.height(width)))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rectangle = Rectangle {
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 80.0,
    };

    #[test]
    fn every_pose_starts_still_and_asks_for_few_frames() {
        for pose in PetPose::ALL {
            assert_eq!(alone(pose, 0.0).0, Moment::default(), "{pose:?}");
            let (mut time, mut frames) = (0.0, 0);
            while time < 20.0 {
                time += alone(pose, time).1.max(FRAME / 2.0);
                frames += 1;
            }
            let busy = matches!(pose, PetPose::Cheer | PetPose::Walk);
            assert!(busy || frames <= 40, "{pose:?} pediu {frames} quadros");
        }
    }

    #[test]
    fn the_pointer_wakes_the_tail_and_leaving_calms_it() {
        let mut clock = PetClock::default();
        let start = Instant::now();
        let near = mouse::Cursor::Available(AREA.center());
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: AREA.center(),
        });
        let frame = |at: f32| {
            Event::Window(window::Event::RedrawRequested(
                start + Duration::from_secs_f32(at),
            ))
        };
        let spot = (Rarity::Common, PetPose::Sit, AREA);
        clock.update(&frame(0.0), spot, near);
        assert!(clock.update(&moved, spot, near).is_some());
        clock.update(&frame(0.2), spot, near);
        let (moment, lift) = clock.now(Rarity::Common, PetPose::Sit);
        assert!(moment.perk && moment.tail == 1 && lift > 0.0);

        clock.update(&moved, spot, mouse::Cursor::Unavailable);
        assert_eq!(
            clock.now(Rarity::Common, PetPose::Sit),
            (Moment::default(), 0.0)
        );
    }

    #[test]
    fn a_window_in_the_background_stops_the_clock() {
        let mut clock = PetClock::default();
        let spot = (Rarity::Common, PetPose::Sleep, AREA);
        let away = mouse::Cursor::Unavailable;
        clock.update(&Event::Window(window::Event::Unfocused), spot, away);
        let frame = Event::Window(window::Event::RedrawRequested(Instant::now()));
        assert!(clock.update(&frame, spot, away).is_none());
        assert!(
            clock
                .update(&Event::Window(window::Event::Focused), spot, away)
                .is_some()
        );
    }

    #[test]
    fn only_the_special_ones_have_a_move_of_their_own() {
        let steps = |rarity, touched| {
            (0..200_u16)
                .filter(|tick| flair(rarity, f32::from(*tick) * 0.05, touched).0 > 0)
                .count()
        };
        assert_eq!(steps(Rarity::Common, true), 0);
        assert_eq!(flair(Rarity::Legendary, 0.0, false).0, 0);
        assert!(steps(Rarity::Rare, false) < steps(Rarity::Legendary, false));
        // Fora do carinho, passa mais tempo parado do que se mexendo.
        assert!(steps(Rarity::Legendary, false) < 100);
        assert!(steps(Rarity::Legendary, true) > 150);
    }

    #[test]
    fn he_looks_only_at_a_close_pointer() {
        assert_eq!(glance(AREA, Point::new(240.0, 130.0)), (1, 0));
        assert_eq!(glance(AREA, Point::new(40.0, 40.0)), (-1, -1));
        assert_eq!(glance(AREA, Point::new(900.0, 130.0)), (0, 0));
    }
}
