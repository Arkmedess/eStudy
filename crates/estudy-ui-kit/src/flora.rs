//! Retrato das plantas raras e lendárias: um fundo parado e camadas que se mexem por cima.
//!
//! Os desenhos moram em `assets/flora`, todos no mesmo quadro; mexer uma camada não a redesenha.

use std::f32::consts::TAU;

use estudy_domain::{Species, Stage};
use iced::advanced::svg::Svg;
use iced::widget::canvas::{self, Canvas, Event, Frame, Geometry};
use iced::widget::svg;
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse};

use crate::garden_view::drawn;
use crate::motion::Breeze;
use crate::scene::covered_corners;
use crate::theme::RADIUS_CHIP;

/// Largura e altura do quadro dos desenhos.
const STAGE: Size = Size::new(480.0, 300.0);
/// Altura de onde a peça que cai some.
const DROP: f32 = 96.0;
/// O que ainda não acendeu continua visível, bem fraco.
const UNLIT: f32 = 0.38;

/// O que a planta mostra agora.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FloraMood {
    /// Estrelas acesas ou presentes já ganhos, em quem conta os dias.
    pub lit: usize,
    /// Mexe ao abrir e com o ponteiro em cima.
    pub moving: bool,
}

/// Como uma camada se mexe; o número é a vez dela entre as irmãs.
#[derive(Debug, Clone, Copy)]
enum Play {
    /// Halo que respira.
    Glow,
    /// Vaga-lumes: sobem um pouco e apagam.
    Drift(f32),
    /// Pétala ou folha que cai.
    Drop(f32),
    /// Neve sem fim.
    Snow,
    /// Cacho que balança.
    Swing(f32),
    /// Luzinhas em revezamento.
    Blink(f32),
    /// Aparece quando a contagem chega nela.
    Lit(usize),
    /// Olhos que procuram para os lados.
    Glance,
}

/// Lugar e opacidade de uma camada, nas medidas do quadro.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pose {
    x: f32,
    y: f32,
    opacity: f32,
}

impl Play {
    fn at(self, time: f32, lit: usize) -> Pose {
        let rest = Pose {
            x: 0.0,
            y: 0.0,
            opacity: 1.0,
        };
        match self {
            Self::Glow => Pose {
                opacity: 0.45 - 0.35 * (time * 1.5).cos(),
                ..rest
            },
            Self::Drift(turn) => {
                let wave = time * 0.9 + turn * 2.0;
                Pose {
                    x: 5.0 * wave.sin(),
                    y: -6.0 * (wave * 0.7).cos(),
                    opacity: 0.6 + 0.4 * (wave * 1.7).sin(),
                }
            }
            Self::Drop(turn) => {
                let share = (time * 0.16 + turn / 3.0).fract();
                Pose {
                    x: 9.0 * (share * TAU).sin(),
                    y: share * DROP,
                    opacity: (share * std::f32::consts::PI).sin(),
                }
            }
            Self::Snow => Pose {
                y: (time * 20.0).rem_euclid(STAGE.height),
                ..rest
            },
            Self::Swing(turn) => Pose {
                x: 2.2 * (time * 1.3 + turn).sin(),
                ..rest
            },
            Self::Blink(turn) => Pose {
                opacity: 0.55 + 0.45 * (time * 2.6 + turn * TAU / 3.0).sin(),
                ..rest
            },
            Self::Lit(turn) if turn > lit => Pose {
                opacity: UNLIT,
                ..rest
            },
            Self::Lit(_) => rest,
            // Fica um tempo olhando para cada lado; o olhar não desliza.
            Self::Glance => Pose {
                x: match time.rem_euclid(7.0) {
                    t if t < 3.0 => 0.0,
                    t if t < 4.4 => 1.6,
                    t if t < 5.8 => -1.6,
                    _ => 0.0,
                },
                ..rest
            },
        }
    }
}

type Layer = (&'static [u8], Play);

macro_rules! scene {
    ($folder:literal, [$(($file:literal, $play:expr)),* $(,)?]) => {{
        const LAYERS: &[Layer] = &[$((
            include_bytes!(concat!("../assets/flora/", $folder, "/", $file, ".svg")),
            $play,
        )),*];
        const BACKDROP: &[u8] = include_bytes!(concat!("../assets/flora/", $folder, "/fundo.svg"));
        Some((BACKDROP, LAYERS))
    }};
}

/// Árvore com sete estrelas que acendem uma a uma e folhas que caem.
macro_rules! starry {
    ($folder:literal) => {
        scene!(
            $folder,
            [
                ("brilho", Play::Glow),
                ("estrela1", Play::Lit(1)),
                ("estrela2", Play::Lit(2)),
                ("estrela3", Play::Lit(3)),
                ("estrela4", Play::Lit(4)),
                ("estrela5", Play::Lit(5)),
                ("estrela6", Play::Lit(6)),
                ("estrela7", Play::Lit(7)),
                ("cai1", Play::Drop(1.0)),
                ("cai2", Play::Drop(2.0)),
                ("cai3", Play::Drop(3.0)),
            ]
        )
    };
}

/// Fundo e camadas da planta plena, ou da outra forma dela; as comuns não têm retrato próprio.
fn scene_of(species: Species, stage: Stage) -> Option<(&'static [u8], &'static [Layer])> {
    if stage != Stage::Full && species.form(stage).is_none() {
        return None;
    }
    match (species, stage) {
        (Species::Wisteria, _) => scene!(
            "glicinia",
            [
                ("cacho1", Play::Swing(1.0)),
                ("cacho2", Play::Swing(2.0)),
                ("cacho3", Play::Swing(3.0)),
                ("cai1", Play::Drop(1.0)),
                ("cai2", Play::Drop(2.0)),
                ("cai3", Play::Drop(3.0)),
            ]
        ),
        (Species::Maple, _) => scene!(
            "bordo",
            [
                ("brilho", Play::Glow),
                ("cai1", Play::Drop(1.0)),
                ("cai2", Play::Drop(2.0)),
                ("cai3", Play::Drop(3.0)),
            ]
        ),
        (Species::Moonflower, _) => scene!(
            "flor_da_lua",
            [
                ("brilho", Play::Glow),
                ("luz1", Play::Drift(1.0)),
                ("luz2", Play::Drift(2.0)),
            ]
        ),
        (Species::Christmas, _) => scene!(
            "arvore_natal",
            [
                ("brilho", Play::Glow),
                ("presente1", Play::Lit(1)),
                ("presente2", Play::Lit(2)),
                ("presente3", Play::Lit(3)),
                ("presente4", Play::Lit(4)),
                ("presente5", Play::Lit(5)),
                ("presente6", Play::Lit(6)),
                ("presente7", Play::Lit(7)),
                ("pisca1", Play::Blink(1.0)),
                ("pisca2", Play::Blink(2.0)),
                ("pisca3", Play::Blink(3.0)),
                ("neve", Play::Snow),
            ]
        ),
        (Species::Guardian, _) => scene!(
            "guardia_mata",
            [
                ("brilho", Play::Glow),
                ("luz1", Play::Drift(1.0)),
                ("luz2", Play::Drift(2.0)),
                ("olhos", Play::Glance),
            ]
        ),
        (Species::Crown, _) => scene!(
            "flor_coroa",
            [
                ("brilho", Play::Glow),
                ("luz1", Play::Drift(1.0)),
                ("luz2", Play::Drift(2.0)),
            ]
        ),
        (Species::Constellation, Stage::Full) => starry!("arvore_constelacao_florida"),
        (Species::Constellation, _) => starry!("arvore_constelacao"),
        (Species::Cosmic, _) => starry!("arvore_cosmica"),
        _ => None,
    }
}

struct Flora {
    species: Species,
    stage: Stage,
    backdrop: &'static [u8],
    layers: &'static [Layer],
    mood: FloraMood,
    behind: Color,
}

impl Flora {
    /// O quadro cobre o espaço todo; o que sobra na altura sai do céu.
    fn area(bounds: Size) -> Rectangle {
        let scale = (bounds.height / STAGE.height).max(bounds.width / STAGE.width);
        let size = STAGE * scale;
        Rectangle::new(
            Point::new(
                (bounds.width - size.width) / 2.0,
                (bounds.height - size.height) * 0.7,
            ),
            size,
        )
    }

    fn handle(&self, index: usize, art: &'static [u8]) -> svg::Handle {
        drawn(("flora", self.species, self.stage, index), move || {
            String::from_utf8_lossy(art).into_owned()
        })
    }
}

impl<Message> canvas::Program<Message> for Flora {
    type State = Breeze;

    fn update(
        &self,
        breeze: &mut Breeze,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        self.mood
            .moving
            .then(|| breeze.update(event, bounds, cursor))
            .flatten()
    }

    fn draw(
        &self,
        breeze: &Breeze,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let area = Self::area(bounds.size());
        let scale = area.width / STAGE.width;
        let mut frame = Frame::new(renderer, bounds.size());
        frame.draw_svg(area, &self.handle(0, self.backdrop));
        for (index, (art, play)) in self.layers.iter().enumerate() {
            let pose = play.at(breeze.time(), self.mood.lit);
            let handle = self.handle(index + 1, art);
            let mut place = |y: f32| {
                let shifted = area + iced::Vector::new(pose.x * scale, y * scale);
                frame.draw_svg(shifted, Svg::new(handle.clone()).opacity(pose.opacity));
            };
            place(pose.y);
            if matches!(play, Play::Snow) {
                place(pose.y - STAGE.height);
            }
        }
        let (w, h) = (bounds.width.round(), bounds.height.round());
        let corners = drawn(("flora-corners", w.to_bits(), h.to_bits()), || {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}</svg>",
                covered_corners((w, h), RADIUS_CHIP, Color::BLACK)
            )
        });
        frame.draw_svg(
            Rectangle::with_size(bounds.size()),
            Svg::new(corners).color(self.behind),
        );
        vec![frame.into_geometry()]
    }
}

/// Retrato da planta ocupando o espaço, ou `None` se ela não tem cenário próprio nesse estágio.
pub(crate) fn view_flora<'a, Message: 'a>(
    (species, stage): (Species, Stage),
    mood: FloraMood,
    behind: Color,
) -> Option<Element<'a, Message>> {
    let (backdrop, layers) = scene_of(species, stage)?;
    let canvas = Canvas::new(Flora {
        species,
        stage,
        backdrop,
        layers,
        mood,
        behind,
    });
    Some(canvas.width(Length::Fill).height(Length::Fill).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use estudy_domain::Rarity;

    #[test]
    fn only_rare_and_legendary_plants_have_their_own_portrait() {
        for species in Species::ALL {
            let special = species.rarity() != Rarity::Common;
            assert_eq!(
                scene_of(species, Stage::Full).is_some(),
                special,
                "{species:?}"
            );
        }
    }

    #[test]
    fn layers_stay_near_their_place_and_never_vanish_for_good() {
        for species in Species::ALL {
            let layers = Stage::ALL
                .into_iter()
                .filter_map(|stage| scene_of(species, stage))
                .flat_map(|(_, layers)| layers);
            for (art, play) in layers {
                assert!(art.starts_with(b"<svg"), "{species:?}");
                let brightest = (0..400_u16)
                    .map(|tick| play.at(f32::from(tick) * 0.1, 7))
                    .inspect(|pose| {
                        assert!(pose.x.abs() < 12.0 && (0.0..=1.0).contains(&pose.opacity));
                    })
                    .fold(0.0, |top: f32, pose| top.max(pose.opacity));
                assert!(brightest > 0.7, "{species:?}");
            }
        }
    }

    #[test]
    fn a_star_lights_up_only_when_the_count_reaches_it() {
        assert!(Play::Lit(4).at(0.0, 3).opacity < 0.5);
        assert!((Play::Lit(4).at(0.0, 4).opacity - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_portrait_covers_any_card() {
        for (w, h) in [(230.0, 150.0), (560.0, 210.0), (300.0, 320.0)] {
            let area = Flora::area(Size::new(w, h));
            assert!(area.x <= 0.01 && area.y <= 0.01);
            assert!(area.x + area.width >= w - 0.01 && area.y + area.height >= h - 0.01);
        }
    }
}
