//! Movimento das paisagens: a brisa que dá o tempo e as peças que se mexem com ela.
//!
//! A brisa sopra um pouco quando a tela abre e volta com o ponteiro em cima. Parada, não pede
//! quadros. Cada peça é um SVG rasterizado uma vez, que só muda de lugar, ângulo ou opacidade.

use iced::advanced::svg::Svg;
use iced::time::{Duration, Instant};
use iced::widget::canvas::{self, Event, Frame};
use iced::widget::svg;
use iced::{Color, Point, Radians, Rectangle, Size, mouse, window};

/// Quadros da brisa: 30 por segundo bastam para um movimento lento.
const FRAME: Duration = Duration::from_millis(33);
/// Quanto a paisagem se mexe sozinha ao aparecer.
const GREETING: Duration = Duration::from_secs(5);
/// Segundos que o vento leva para pegar ou parar.
const EASE: f32 = 0.9;

/// Vento sobre uma paisagem.
#[derive(Debug, Default)]
pub struct Breeze {
    over: bool,
    since: Option<Instant>,
    last: Option<Instant>,
    speed: f32,
    time: f32,
}

impl Breeze {
    /// Tempo soprado até agora, em segundos.
    #[must_use]
    pub const fn time(&self) -> f32 {
        self.time
    }

    /// Trata um evento da paisagem em `bounds`; devolve o pedido do próximo quadro, se houver.
    pub fn update<Message>(
        &mut self,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        self.request(event, bounds, cursor).map(redraw)
    }

    /// Como [`Self::update`], para quem junta pedidos de mais de um relógio.
    pub(crate) fn request(
        &mut self,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<window::RedrawRequest> {
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over = cursor.is_over(bounds);
                let arrived = over && !self.over;
                self.over = over;
                arrived.then_some(window::RedrawRequest::NextFrame)
            }
            Event::Window(window::Event::Unfocused) => {
                self.over = false;
                None
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                self.blow(*now).map(window::RedrawRequest::At)
            }
            _ => None,
        }
    }

    /// Avança até `now`; devolve quando pedir o próximo quadro, se ainda houver vento.
    fn blow(&mut self, now: Instant) -> Option<Instant> {
        let since = *self.since.get_or_insert(now);
        let blowing = self.over || now.duration_since(since) < GREETING;
        if !blowing && self.speed <= 0.0 {
            self.last = None;
            return None;
        }
        let elapsed = self
            .last
            .map_or(Duration::ZERO, |last| now.duration_since(last))
            .as_secs_f32()
            .min(0.1);
        let step = elapsed / EASE;
        self.speed = (self.speed + if blowing { step } else { -step }).clamp(0.0, 1.0);
        self.time += elapsed * self.speed;
        self.last = Some(now);
        Some(now + FRAME)
    }
}

/// Ação do `Canvas` para o quadro pedido.
pub(crate) fn redraw<Message>(request: window::RedrawRequest) -> canvas::Action<Message> {
    match request {
        window::RedrawRequest::At(at) => canvas::Action::request_redraw_at(at),
        _ => canvas::Action::request_redraw(),
    }
}

/// Como uma peça se mexe. Em `time = 0` todas estão no lugar em que foram desenhadas.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Motion {
    /// Nuvem: vai e volta devagar.
    Wander(f32),
    /// Pássaro ou borboleta: voa para um lado e para o outro, subindo e descendo.
    Fly(f32),
    /// Barco na água.
    Bob,
    /// Fileira de ondas.
    Slide(f32),
    /// Estrela ou janela que apaga e acende, no ritmo dado.
    Twinkle(f32),
    /// Luminária presa pelo alto.
    Sway(f32),
    /// Fumaça.
    Rise,
    /// Pétala que cai e volta por cima, na altura dada.
    Fall(f32),
    /// Parada: entra na fila só para ficar na frente de uma peça que se mexe.
    Still,
    /// Cortina de luz: ondula devagar e respira.
    Curtain(f32),
    /// Bolha que sobe e volta por baixo, na altura dada.
    Float(f32),
    /// Navio que vai e volta pela rota, balançando.
    Sail(f32),
    /// Pulo seco, como nos jogos antigos.
    Hop(f32),
}

/// Deslocamento, giro e opacidade em um instante.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Offset {
    x: f32,
    y: f32,
    turn: f32,
    opacity: f32,
}

impl Motion {
    fn at(self, time: f32, home: f32) -> Offset {
        let still = Offset {
            x: 0.0,
            y: 0.0,
            turn: 0.0,
            opacity: 1.0,
        };
        let wave = |pace: f32| (time * pace).sin();
        match self {
            Self::Wander(reach) => Offset {
                x: reach * wave(0.2),
                ..still
            },
            Self::Fly(reach) => Offset {
                x: reach * wave(0.45),
                y: reach * 0.12 * wave(1.9),
                ..still
            },
            Self::Bob => Offset {
                y: 2.4 * wave(1.5),
                turn: 0.045 * wave(1.1),
                ..still
            },
            Self::Slide(reach) => Offset {
                x: reach * wave(0.8),
                ..still
            },
            Self::Twinkle(pace) => Offset {
                opacity: 0.6 + 0.4 * (time * pace).cos(),
                ..still
            },
            Self::Sway(pace) => Offset {
                turn: 0.08 * wave(pace),
                ..still
            },
            Self::Rise => Offset {
                y: -3.0 * wave(1.8).abs(),
                opacity: 1.0 - 0.45 * wave(1.8).abs(),
                ..still
            },
            Self::Fall(height) => Offset {
                x: 18.0 * wave(0.9),
                y: (home + 10.0 + time * 15.0).rem_euclid(height + 20.0) - 10.0 - home,
                turn: 0.8 * time,
                opacity: 1.0,
            },
            Self::Still => still,
            Self::Curtain(reach) => Offset {
                x: reach * wave(0.42),
                opacity: 0.78 + 0.22 * (time * 0.75).cos(),
                ..still
            },
            Self::Float(height) => Offset {
                x: 5.0 * wave(1.6),
                y: (home + 10.0 - time * 22.0).rem_euclid(height + 20.0) - 10.0 - home,
                ..still
            },
            Self::Sail(reach) => Offset {
                x: reach * wave(0.3),
                y: 2.4 * wave(1.5),
                turn: 0.06 * wave(1.1),
                ..still
            },
            Self::Hop(height) => Offset {
                y: -height * (wave(2.6).max(0.0) * 6.0).round() / 6.0,
                ..still
            },
        }
    }
}

/// Peça que se mexe: o desenho em volta da própria origem e o lugar dela na cena.
#[derive(Debug, Clone)]
pub(crate) struct Actor {
    /// Desenho, com `(0, 0)` no ponto de apoio.
    pub art: String,
    /// Quadro que contém o desenho: `[x, y, largura, altura]`. Quem gira usa um quadro centrado.
    pub frame: [f32; 4],
    pub at: (f32, f32),
    /// Giro inicial, em graus.
    pub turn: f32,
    /// Cor única do desenho. Sem ela, a borda de uma peça clara escurece na mistura com o fundo.
    pub tint: Option<Color>,
    pub motion: Motion,
}

impl Actor {
    /// A peça parada, para compor um desenho só.
    pub(crate) fn still(&self) -> String {
        let (x, y) = self.at;
        format!(
            "<g transform=\"translate({x} {y}) rotate({})\">{}</g>",
            self.turn, self.art
        )
    }
}

/// Uma [`Actor`] pronta para desenhar em qualquer quadro.
#[derive(Debug)]
pub(crate) struct Sprite {
    handle: svg::Handle,
    actor: Actor,
}

impl Sprite {
    pub(crate) fn new(actor: Actor) -> Self {
        let [x, y, w, h] = actor.frame;
        let art = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x} {y} {w} {h}\">{}</svg>",
            actor.art
        );
        Self {
            handle: svg::Handle::from_memory(art.into_bytes()),
            actor,
        }
    }

    /// Desenha a peça no instante `time`; `scale` leva das medidas da cena às da tela.
    pub(crate) fn draw(&self, frame: &mut Frame, time: f32, scale: f32) {
        let actor = &self.actor;
        let [x, y, w, h] = actor.frame;
        let offset = actor.motion.at(time, actor.at.1);
        let area = Rectangle::new(
            Point::new(
                (actor.at.0 + offset.x + x) * scale,
                (actor.at.1 + offset.y + y) * scale,
            ),
            Size::new(w * scale, h * scale),
        );
        let art = Svg {
            color: actor.tint,
            rotation: Radians(actor.turn.to_radians() + offset.turn),
            opacity: offset.opacity,
            ..Svg::new(self.handle.clone())
        };
        frame.draw_svg(area, art);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Motion; 13] = [
        Motion::Wander(60.0),
        Motion::Fly(60.0),
        Motion::Bob,
        Motion::Slide(20.0),
        Motion::Twinkle(1.4),
        Motion::Sway(1.4),
        Motion::Rise,
        Motion::Fall(200.0),
        Motion::Still,
        Motion::Curtain(30.0),
        Motion::Float(200.0),
        Motion::Sail(34.0),
        Motion::Hop(26.0),
    ];

    /// Sopra de `from` a `to` segundos; diz se o último quadro ainda pediu outro.
    fn run(breeze: &mut Breeze, start: Instant, (from, to): (u32, u32)) -> bool {
        (from * 30..to * 30)
            .map(|frame| breeze.blow(start + FRAME * frame).is_some())
            .last()
            .unwrap_or_default()
    }

    #[test]
    fn the_breeze_greets_rests_and_returns_with_the_pointer() {
        let mut breeze = Breeze::default();
        let start = Instant::now();
        assert!(run(&mut breeze, start, (0, 4)));
        assert!(!run(&mut breeze, start, (4, 8)));
        let parked = breeze.time();
        assert!(parked > 3.0);

        breeze.over = true;
        assert!(run(&mut breeze, start, (8, 20)));
        assert!(breeze.time() > parked + 9.0);

        breeze.over = false;
        assert!(!run(&mut breeze, start, (20, 23)));
    }

    #[test]
    fn every_motion_starts_where_it_was_drawn_and_keeps_close() {
        for motion in ALL {
            let start = motion.at(0.0, 80.0);
            assert!(start.x.abs() + start.y.abs() + start.turn.abs() < 1e-3);
            assert!((start.opacity - 1.0).abs() < 1e-3, "{motion:?}");
            for tick in 0..600_u16 {
                let offset = motion.at(f32::from(tick) * 0.1, 80.0);
                assert!(offset.x.abs() <= 60.0 && offset.y.abs() <= 130.0);
                assert!((0.15..=1.0).contains(&offset.opacity), "{motion:?}");
            }
        }
    }
}
