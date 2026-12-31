//! Movimento das paisagens: a brisa que dá o tempo e as peças que se mexem com ela.
//!
//! A brisa sopra um pouco quando a tela abre e volta com o ponteiro em cima. Parada, não pede
//! quadros. Cada peça é um SVG rasterizado uma vez, que só muda de lugar, ângulo ou opacidade.

use estudy_art::Actor;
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

/// Uma [`Actor`] pronta para desenhar em qualquer quadro.
#[derive(Debug)]
pub(crate) struct Sprite {
    handle: svg::Handle,
    tint: Option<Color>,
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
            tint: actor.tint.as_deref().and_then(|tint| tint.parse().ok()),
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
            color: self.tint,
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
}
