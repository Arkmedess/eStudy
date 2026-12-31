//! Peças que se mexem numa cena: o desenho, o lugar e o movimento de cada uma.

/// Como uma peça se mexe. Em `time = 0` todas estão no lugar em que foram desenhadas.
#[derive(Debug, Clone, Copy)]
pub enum Motion {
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
pub struct Offset {
    /// Para a direita.
    pub x: f32,
    /// Para baixo.
    pub y: f32,
    /// Giro, em radianos.
    pub turn: f32,
    /// De 0 a 1.
    pub opacity: f32,
}

impl Motion {
    /// Onde a peça que mora na altura `home` está depois de `time` segundos.
    #[must_use]
    pub fn at(self, time: f32, home: f32) -> Offset {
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
pub struct Actor {
    /// Desenho, com `(0, 0)` no ponto de apoio.
    pub art: String,
    /// Quadro que contém o desenho: `[x, y, largura, altura]`. Quem gira usa um quadro centrado.
    pub frame: [f32; 4],
    /// Ponto de apoio na cena.
    pub at: (f32, f32),
    /// Giro inicial, em graus.
    pub turn: f32,
    /// Cor única do desenho, em `#rrggbb`. Sem ela, a borda de uma peça clara escurece na mistura com o fundo.
    pub tint: Option<String>,
    /// Como se mexe.
    pub motion: Motion,
}

impl Actor {
    /// A peça parada, para compor um desenho só.
    #[must_use]
    pub fn still(&self) -> String {
        let (x, y) = self.at;
        format!(
            "<g transform=\"translate({x} {y}) rotate({})\">{}</g>",
            self.turn, self.art
        )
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
