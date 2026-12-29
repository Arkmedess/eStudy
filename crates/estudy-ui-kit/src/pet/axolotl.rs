//! O axolote: vive na bolha, com brânquias que ondulam; em vez de andar, nada.

use std::fmt::Write as _;

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Mouth, Part, Pattern, Pet, Stance, TailAt, blush, line,
    mirrored, mouth, outline, shape, swing,
};
use crate::pet_motion::Moment;

pub(super) const FUR: Fur = Fur {
    base: "#f9b4c6",
    left: "#e8567f",
    right: "#f9b4c6",
    belly: "#fde3e8",
    paw: "#fbcbd6",
    ear: "#f58bab",
    contour: "#a0506a",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: "",
        head: (99.0, 56.0),
        skull: 0.86,
        turn: 5.0,
        legs: (0.0, 0.0),
        hip: 0.0,
        thick: 8.0,
        hock: 0.0,
        tail: (0.0, 0.0),
        sock: None,
        gait: Gait::Swim,
    },
    seat: Seat::Tucked,
    eyes: EyeSpot {
        apart: 20.0,
        y: 46.0,
        size: 1.05,
    },
    neck: Some((2.0, 1.0)),
    crown: 1.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    over: None,
    outfit: None,
    aura: Some(bubble),
};

const FACE: &str = "M60 20C84 20 96 32 96 47C96 64 80 73 60 73S24 64 24 47C24 32 36 20 60 20Z";

fn marks(fur: &Fur, part: Part) -> String {
    let dots: &[(f32, f32)] = match part {
        Part::Face => &[(50.0, 27.0), (58.0, 24.0), (68.0, 27.0), (76.0, 31.0)],
        Part::Body => &[(37.0, 88.0), (84.0, 86.0), (86.0, 96.0)],
        Part::Loaf => &[(76.0, 66.0), (90.0, 72.0), (102.0, 82.0)],
        Part::Flank => &[(46.0, 66.0), (60.0, 68.0), (74.0, 68.0)],
    };
    dots.iter().fold(String::new(), |mut art, (x, y)| {
        let _ = write!(
            art,
            "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"2.2\" ry=\"1.6\" fill=\"{}\"/>",
            fur.ear
        );
        art
    })
}

/// Um ramo de brânquia, com penugem.
fn gill(fur: &Fur, turn: f32, long: f32) -> String {
    let stalk = format!("M34 44C24 40 {} 38 {} 42", 34.0 - long * 0.7, 34.0 - long);
    let mut art = format!(
        "<g transform=\"rotate({turn} 34 44)\"><path d=\"{stalk}\" fill=\"none\" {}/><path d=\"{stalk}\" fill=\"none\" {}/>",
        line(8.4, fur.contour),
        line(5.0, fur.left),
    );
    for step in 0..4_u8 {
        let x = 30.0 - long * (f32::from(step) + 0.6) / 4.6;
        let _ = write!(
            art,
            "<path d=\"M{x:.1} 41l-4-6M{x:.1} 41l-4 6\" fill=\"none\" {}/>",
            line(2.6, fur.ear)
        );
    }
    art + "</g>"
}

fn skull(fur: &Fur, head: &Head) -> String {
    // Cada ramo ondula um pouco depois do anterior.
    let sway = |lag: u8| {
        let step = (head.flair + lag) % 8;
        let wave = [0_i8, 3, 5, 3, 0, -3, -5, -3][usize::from(step)];
        if head.flair == 0 {
            0.0
        } else {
            f32::from(wave) * 1.6
        }
    };
    let side = |pull: f32| {
        gill(fur, 34.0 + sway(0) + pull, 24.0)
            + &gill(fur, 4.0 + sway(2) + pull, 28.0)
            + &gill(fur, -26.0 + sway(4) + pull, 24.0)
    };
    let belly = format!(
        "<ellipse cx=\"60\" cy=\"66\" rx=\"26\" ry=\"13\" fill=\"{}\"/>",
        fur.belly
    );
    mirrored(&side(head.sway * 7.0), &side(head.sway * -7.0))
        + &shape(
            "face",
            FACE,
            fur,
            &(head.turned(belly) + &marks(fur, Part::Face)),
        )
}

fn snout(fur: &Fur, head: &Head) -> String {
    let grin = if head.mouth == Mouth::Smile {
        format!(
            "<path d=\"M46 55Q60 66 74 55\" fill=\"none\" {}/>",
            line(2.1, fur.contour)
        )
    } else {
        mouth(head, 57.0, fur.contour)
    };
    blush(25.0, 57.0) + &grin
}

/// Rabo largo de ponta redonda, com a nadadeira em volta.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let (path, wide) = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer | TailAt::Low => (
            swing(
                [
                    "M80 102C91 105 100 98 103 85",
                    "M80 102C92 106 102 100 106 88",
                    "M80 102C90 105 98 96 100 82",
                ],
                m,
            ),
            17.0,
        ),
        TailAt::Hanging => (
            swing(
                [
                    "M80 100C92 102 98 111 96 122",
                    "M80 100C93 102 101 110 102 121",
                    "M80 100C94 101 105 108 107 118",
                ],
                m,
            ),
            16.0,
        ),
        TailAt::Asleep => ("M112 95C113 106 102 109 87 109", 12.0),
        // Nadando, o rabo é a continuação do corpo.
        TailAt::Walk => return String::new(),
    };
    [
        (wide + 3.8, fur.contour),
        (wide, fur.ear),
        (wide * 0.58, fur.base),
    ]
    .iter()
    .fold(String::new(), |mut art, (width, color)| {
        let _ = write!(
            art,
            "<path d=\"{path}\" fill=\"none\" {}/>",
            line(*width, color)
        );
        art
    })
}

/// Corpo de quem dorme: enrolado, com o rabo dando a volta até perto do queixo.
pub(super) fn curled(pet: &Pet, m: Moment) -> String {
    const BACK: &str = "M54 88C70 62 112 60 113 86";
    const TAIL: &str = "M113 86C116 107 96 110 70 105";
    let fur = &pet.fur;
    let mut art = String::new();
    for (x, turn) in [(76.0, 12.0), (88.0, 0.0)] {
        let _ = write!(
            art,
            "<g transform=\"translate({x} 82) rotate({turn})\"><path d=\"M0 0V10\" fill=\"none\" {}/><path d=\"M0 0V10\" fill=\"none\" {}/></g>",
            line(12.4, fur.contour),
            line(8.6, fur.base),
        );
    }
    // Os contornos primeiro: assim dorso e rabo se emendam sem risco no meio.
    for (path, width, color) in [
        (BACK, 33.8, fur.contour),
        (TAIL, 19.8, fur.contour),
        (TAIL, 16.0, fur.ear),
        (BACK, 30.0, fur.base),
        (TAIL, 9.0, fur.base),
    ] {
        let _ = write!(
            art,
            "<path d=\"{path}\" fill=\"none\" {}/>",
            line(width, color)
        );
    }
    for (x, y) in [(84.0, 62.0), (96.0, 63.0), (107.0, 71.0)] {
        let _ = write!(
            art,
            "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"2.2\" ry=\"1.6\" fill=\"{}\"/>",
            fur.ear
        );
    }
    let breath = f32::from(m.step) * 0.012 + 1.0;
    format!(
        "<g transform=\"translate(0 {}) scale(1 {breath})\">{art}</g>",
        112.0 * (1.0 - breath)
    )
}

/// Corpo de quem nada: um contorno só, da cabeça à ponta redonda do rabo, e quatro patinhas remando.
pub(super) fn swimming(pet: &Pet, head: &str, m: Moment) -> String {
    let fur = &pet.fur;
    let wave = [0.0, 4.0, 0.0, -4.0][usize::from(m.step % 4)];
    let row = [14.0, 0.0, -14.0, 0.0][usize::from(m.step % 4)];
    let (far, mid, near) = (wave * 1.6, wave, wave * 0.3);
    let whole = format!(
        "M100 50C84 60 66 60 52 {}C40 {} 29 {} 19 {}C7 {} 5 {} 12 {}C22 {} 40 {} 58 86C76 91 96 90 108 78Z",
        54.0 + near,
        49.0 + mid,
        41.0 + far,
        42.0 + far,
        44.0 + far,
        56.0 + far,
        65.0 + far,
        76.0 + mid,
        83.0 + near,
    );
    // A nadadeira é a sobra em volta da carne do rabo.
    let flesh = format!(
        "<path d=\"M110 40C84 62 68 63 54 {}C42 {} 31 {} 22 {}C14 {} 14 {} 19 {}C29 {} 44 {} 62 88L112 96Z\" fill=\"{}\"/><path d=\"M60 88C72 78 92 76 112 72V96H60Z\" fill=\"{}\"/><g fill=\"{}\"><ellipse cx=\"50\" cy=\"66\" rx=\"2.2\" ry=\"1.6\"/><ellipse cx=\"60\" cy=\"70\" rx=\"2.2\" ry=\"1.6\"/><ellipse cx=\"40\" cy=\"{}\" rx=\"2.2\" ry=\"1.6\"/></g>",
        59.0 + near,
        55.0 + mid,
        48.0 + far,
        49.0 + far,
        50.0 + far,
        56.0 + far,
        61.0 + far,
        70.0 + mid,
        76.0 + near,
        fur.base,
        fur.belly,
        fur.ear,
        61.0 + mid,
    );
    let paddle = |x: f32, y: f32, turn: f32| {
        format!(
            "<g transform=\"translate({x} {y}) rotate({turn})\"><path d=\"M-4.6 -4V7Q-4.6 13 0 13T4.6 7V-4Q0 -7 -4.6 -4Z\" fill=\"{}\"/><path d=\"M-4.6 0V7Q-4.6 13 0 13T4.6 7V0\" fill=\"none\" {}/></g>",
            fur.base,
            outline(fur.contour),
        )
    };
    let skin = Fur {
        base: fur.ear,
        ..*fur
    };
    format!(
        "{}{}{}{}{}{head}",
        paddle(95.0, 85.0, 14.0 - row),
        paddle(68.0, 85.0, 16.0 + row),
        shape("swim", &whole, &skin, &flesh),
        paddle(84.0, 87.0, 18.0 + row),
        paddle(57.0, 83.0, 20.0 - row),
    )
}

/// A bolha em que ele mora, encaixada no quadro de cada pose, e as pequenas que sobem dentro dela.
fn bubble(pose: PetPose, m: Moment) -> Aura {
    // Centro e raio em volta do desenho, e o encaixe do conjunto.
    let step = usize::from(m.flair % 8);
    let float = [0.0, 0.5, 1.1, 1.6, 1.8, 1.4, 0.8, 0.3][step];
    let ((x, y), r, place) = match pose {
        PetPose::Peek => (
            (60.0, 56.0),
            63.0,
            "translate(6.5 7) scale(.89)".to_string(),
        ),
        PetPose::Sleep => (
            (65.5, 80.0),
            66.0,
            "translate(18.5 11.7) scale(.71)".to_string(),
        ),
        PetPose::Nap => (
            (65.5, 80.0),
            66.0,
            "translate(16.6 10) scale(.74)".to_string(),
        ),
        PetPose::Walk => (
            (77.0, 62.0),
            75.0,
            format!("translate(14.9 {}) scale(.755)", 10.8 - float),
        ),
        PetPose::Ledge | PetPose::LedgeLook => (
            (60.0, 62.0),
            68.0,
            "translate(10.8 6.2) scale(.82)".to_string(),
        ),
        _ => (
            (60.0, 62.0),
            68.0,
            format!("translate(10.2 {}) scale(.83)", 9.0 - float),
        ),
    };
    let (rx, ry) = (r + float * 0.5, r - float * 0.5);
    let mut behind = format!(
        "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"#9fdcec\" fill-opacity=\".28\" {}/>",
        line(2.2, "#8fcfe2")
    );
    let front = format!(
        "<path d=\"M{} {}Q{} {} {} {}\" fill=\"none\" {} opacity=\".85\"/><circle cx=\"{}\" cy=\"{}\" r=\"2.6\" fill=\"#fff\" opacity=\".85\"/>",
        x - r * 0.77,
        y - r * 0.35,
        x - r * 0.65,
        y - r * 0.7,
        x - r * 0.33,
        y - r * 0.85,
        line(4.6, "#ffffff"),
        x - r * 0.84,
        y - r * 0.14,
    );
    // As pequenas sobem por trás dele, sem passar na frente dos olhos.
    if m.flair > 0 && pose != PetPose::Peek {
        let rise = f32::from(m.flair);
        for (side, small, lag) in [
            (-0.6, 3.6, 0.0),
            (0.62, 2.8, 14.0),
            (-0.45, 2.2, 26.0),
            (0.5, 4.0, 34.0),
        ] {
            let _ = write!(
                behind,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{small}\" fill=\"#dff5fb\" fill-opacity=\".75\" {}/>",
                x + r * side + (rise + lag).sin() * 2.0,
                r.mul_add(0.62, y) - lag - rise * 4.0,
                line(1.3, "#8fcfe2")
            );
        }
    }
    Aura {
        behind,
        front,
        place: Some(place),
    }
}
