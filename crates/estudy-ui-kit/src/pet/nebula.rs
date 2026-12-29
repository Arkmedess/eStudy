//! A Nébula: alienígena lilás de barriga turquesa, com antenas acesas e um planetinha de estimação.

use std::fmt::Write as _;

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Mouth, Part, Pattern, Stance, TailAt, blush, limb, line,
    mirrored, mouth, outline, shape, swing,
};
use crate::pet_motion::Moment;

const GLOW: &str = "#8ff0de";

pub(super) const FUR: Fur = Fur {
    base: "#b99be4",
    left: "#9474cc",
    right: "#b99be4",
    belly: "#a9ebe0",
    paw: "#a586d8",
    ear: "#7fd9cd",
    contour: "#4a2f78",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.88),
    body: BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: cat::TORSO,
        head: (107.0, 49.0),
        turn: 5.0,
        legs: (45.0, 92.0),
        thick: 9.5,
        gait: Gait::Waddle,
    },
    seat: Seat::Plush,
    eyes: EyeSpot {
        apart: 17.0,
        y: 48.0,
        size: 1.62,
    },
    neck: Some((2.0, 1.0)),
    crown: 3.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    aura: Some(planet),
};

const BODY: &str = "M60 60C46 60 37 78 35 92C33 107 43 113 60 113S87 107 85 92C83 78 74 60 60 60Z";
/// Cabeça larga e achatada, com o queixo pequeno.
const FACE: &str = "M60 23C82 20 101 31 101 47C101 63 80 76 60 76S19 63 19 47C19 31 38 20 60 23Z";

/// Sardas que brilham no escuro.
fn marks(_: &Fur, part: Part) -> String {
    let dots: &[(f32, f32, f32)] = match part {
        Part::Face => &[
            (52.0, 30.0, 1.6),
            (60.0, 28.0, 2.2),
            (68.0, 30.0, 1.6),
            (60.0, 34.0, 1.3),
        ],
        Part::Body => &[(40.0, 86.0, 1.6), (80.0, 86.0, 1.6), (82.0, 94.0, 1.2)],
        Part::Loaf => &[
            (74.0, 66.0, 2.0),
            (88.0, 70.0, 2.6),
            (102.0, 80.0, 2.0),
            (92.0, 82.0, 1.5),
        ],
        Part::Flank => &[],
    };
    dots.iter().fold(String::new(), |mut art, (x, y, r)| {
        let _ = write!(
            art,
            "<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"{GLOW}\"/>"
        );
        art
    })
}

fn skull(fur: &Fur, head: &Head) -> String {
    let wave = f32::from([0_i8, 2, 4, 2, 0, -2, -4, -2][usize::from(head.flair % 8)]) * 2.0;
    let pulse = f32::from(head.flair % 4);
    let antenna = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 46 26)\"><path d=\"M47 26C46 14 42 7 33 4\" fill=\"none\" {}/><circle cx=\"32\" cy=\"4\" r=\"{}\" fill=\"{GLOW}\" opacity=\".35\"/><circle cx=\"32\" cy=\"4\" r=\"4.6\" fill=\"{GLOW}\" {}/></g>",
            line(3.0, fur.contour),
            8.0 + pulse,
            line(1.7, fur.contour),
        )
    };
    // Barbatana curta e pontuda no lugar da orelha.
    let flap = head.ears * 1.6;
    let fin = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 26 48)\"><path d=\"M27 37C18 34 9 35 2 40C7 44 7 47 5 51C12 51 14 55 14 59C20 59 25 57 28 54Z\" fill=\"{}\" {}/><path d=\"M25 42C19 40 14 40 10 42C14 46 17 49 18 53C22 53 25 51 26 49Z\" fill=\"{}\"/></g>",
            fur.left,
            outline(fur.contour),
            fur.ear,
        )
    };
    let rest = head.ears * -1.2;
    mirrored(
        &(antenna(rest + wave) + &fin(flap + head.sway * 8.0)),
        &(antenna(rest - wave) + &fin(flap - head.sway * 8.0)),
    ) + &shape("face", FACE, fur, &marks(fur, Part::Face))
}

/// Sorriso torto, com um dentinho de fora.
fn snout(fur: &Fur, head: &Head) -> String {
    let ink = fur.contour;
    let grin = if head.mouth == Mouth::Smile {
        format!(
            "<path d=\"M50 61Q59 69 71 59\" fill=\"none\" {}/><path d=\"M64 64L67.8 62L67.6 66.6Z\" fill=\"#fff\" {}/>",
            line(2.1, ink),
            line(1.2, ink),
        )
    } else {
        mouth(head, 60.0, ink)
    };
    blush(29.0, 59.0) + &grin
}

/// Rabo fino, com uma luz na ponta.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let (path, tips) = match at {
        TailAt::Asleep => (
            "M112 98C108 110 94 110 80 108",
            [(77.0, 107.0), (77.0, 107.0), (77.0, 105.0)],
        ),
        TailAt::Hanging => (
            swing(
                [
                    "M78 104C92 106 96 116 90 126",
                    "M78 104C96 104 102 114 98 126",
                    "M78 104C98 103 108 112 106 123",
                ],
                m,
            ),
            [(89.0, 129.0), (97.0, 129.0), (106.0, 126.0)],
        ),
        _ => (
            swing(
                [
                    "M78 104C96 108 104 98 96 90C92 84 96 78 102 78",
                    "M78 104C98 108 108 98 101 89C97 83 101 77 107 77",
                    "M78 104C100 107 112 98 107 89C104 83 108 78 113 79",
                ],
                m,
            ),
            [(104.0, 78.0), (109.0, 77.0), (115.0, 79.0)],
        ),
    };
    let (x, y) = match m.tail {
        ..0 => tips[0],
        0 => tips[1],
        1.. => tips[2],
    };
    limb(path, fur.base, 4.6, fur.contour)
        + &format!(
            "<circle cx=\"{x}\" cy=\"{y}\" r=\"8\" fill=\"{GLOW}\" opacity=\".3\"/><circle cx=\"{x}\" cy=\"{y}\" r=\"4.6\" fill=\"{GLOW}\" {}/>",
            line(1.7, fur.contour),
        )
}

/// O planetinha gira em volta: some por trás e volta pela frente.
fn planet(pose: PetPose, m: Moment) -> Aura {
    if matches!(
        pose,
        PetPose::Sleep | PetPose::Nap | PetPose::Peek | PetPose::Read
    ) {
        return Aura::default();
    }
    let turn = (f32::from(m.flair) / 8.0).mul_add(std::f32::consts::TAU, 0.6);
    let (x, y) = (
        51.0_f32.mul_add(turn.cos(), 60.0),
        13.0_f32.mul_add(turn.sin(), 88.0),
    );
    let art = format!(
        "<g transform=\"translate({x:.1} {y:.1})\"><circle r=\"6.4\" fill=\"#f2a56b\" {}/><path d=\"M-5 -2q5 2.5 10 0\" fill=\"none\" {}/><path d=\"M-9.5 3Q0 -1 9.5 -3\" fill=\"none\" {}/></g>",
        line(1.6, "#9a5630"),
        line(1.6, "#fbd6a4"),
        line(1.8, "#8a6fc4"),
    );
    if turn.sin() > 0.0 {
        Aura {
            front: art,
            ..Aura::default()
        }
    } else {
        Aura {
            behind: art,
            ..Aura::default()
        }
    }
}
