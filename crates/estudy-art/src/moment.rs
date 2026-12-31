//! Linha do tempo dos pets, igual para qualquer aparência e em qualquer aparelho.
//!
//! O tempo vira um [`Moment`] de poucos valores, e cada pet só precisa saber se desenhar nele.
//! Entre dois momentos nada é redesenhado.

use estudy_domain::Rarity;

use crate::pet::PetPose;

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
/// Quadro dos trechos contínuos, como o pulo.
const FRAME: f32 = 0.033;
/// Folga para o quadro cair depois da virada, e não um instante antes dela.
const PAST: f32 = 0.002;
/// Quadro atual de um ciclo de quadros de `each` segundos, e quanto falta para o próximo.
fn cycle<T: Copy>(time: f32, each: f32, frames: &[T]) -> (T, f32) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = (time / each).floor() as usize;
    let left = each - time.rem_euclid(each) + PAST;
    (frames[count % frames.len()], left)
}

/// O que se mexe sozinho em cada pose, e em quantos segundos muda.
#[must_use]
pub fn alone(pose: PetPose, time: f32) -> (Moment, f32) {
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
#[must_use]
pub fn petted(pose: PetPose, time: f32, base: Moment) -> (Moment, f32) {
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
#[must_use]
pub fn flair(rarity: Rarity, time: f32, touched: bool) -> (u8, f32) {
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
