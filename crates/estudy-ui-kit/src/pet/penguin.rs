//! O pinguim: fraque azul, bico curto e nadadeiras que batem quando ele se empolga.

use super::cat;
use super::legs::Seat;
use super::parts::{
    Build, EyeSpot, Fur, Gait, Head, Part, Pattern, Stance, TailAt, blush, line, mirrored, outline,
    shape,
};
use super::parts::{Eyes, Mouth};
use crate::pet_motion::Moment;

pub(super) const FUR: Fur = Fur {
    base: "#4d6190",
    left: "#41527a",
    right: "#41527a",
    belly: "#fdfbf4",
    paw: "#f0a040",
    ear: "#41527a",
    contour: "#28324a",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: cat::TORSO,
        head: (107.0, 49.0),
        turn: 5.0,
        legs: (45.0, 92.0),
        thick: 11.0,
        gait: Gait::Waddle,
    },
    seat: Seat::Webbed,
    eyes: EyeSpot {
        apart: 12.5,
        y: 44.0,
        size: 0.95,
    },
    neck: Some((1.0, 1.0)),
    crown: 0.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: Some("#4d6190"),
    aura: None,
};

const FACE: &str = "M60 14C80 14 91 28 91 46C91 63 79 74 60 74S29 63 29 46C29 28 40 14 60 14Z";
/// Máscara clara em coração.
const MASK: &str =
    "M60 32C52 20 35 25 35 43C35 62 46 72 60 74C74 72 85 62 85 43C85 25 68 20 60 32Z";

fn marks(fur: &Fur, part: Part) -> String {
    match part {
        Part::Body => format!(
            "<ellipse cx=\"60\" cy=\"92\" rx=\"22\" ry=\"31\" fill=\"{}\"/>",
            fur.belly
        ),
        Part::Loaf => format!(
            "<ellipse cx=\"60\" cy=\"112\" rx=\"40\" ry=\"16\" fill=\"{}\"/>",
            fur.belly
        ),
        Part::Face | Part::Flank => String::new(),
    }
}

fn skull(fur: &Fur, head: &Head) -> String {
    let mask = format!("<path d=\"{MASK}\" fill=\"{}\"/>", fur.belly);
    shape("face", FACE, fur, &head.turned(mask))
}

fn snout(_: &Fur, head: &Head) -> String {
    let edge = line(1.7, "#a9641f");
    let beak = if head.mouth == Mouth::Smile {
        format!(
            "<path d=\"M52 53Q60 48.5 68 53Q64 62 60 62.5Q56 62 52 53Z\" fill=\"#f3ab3f\" {edge}/><path d=\"M53.5 54.5Q60 57 66.5 54.5\" fill=\"none\" {}/>",
            line(1.3, "#a9641f")
        )
    } else {
        format!(
            "<path d=\"M53 58Q60 {} 67 58Z\" fill=\"#c9574f\" {edge}/><path d=\"M52 53Q60 47 68 53Q66 58 60 58Q54 58 52 53Z\" fill=\"#f3ab3f\" {edge}/>",
            62.0 + 10.0 * head.gape
        )
    };
    let glow = if head.eyes == Eyes::Closed {
        18.0
    } else {
        19.0
    };
    blush(glow, 56.0) + &beak
}

/// As nadadeiras, atrás do corpo, e a ponta do fraque.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    if matches!(at, TailAt::Cheer) {
        // Os braços erguidos já são as asas.
        return String::new();
    }
    if matches!(at, TailAt::Asleep) {
        return format!(
            "<path d=\"M106 92C118 96 122 104 120 111C110 111 102 107 98 101Z\" fill=\"{}\" {}/>",
            fur.right,
            outline(fur.contour),
        );
    }
    let beat = f32::from([0_u8, 3, 6, 3, 0, 3, 6, 3][usize::from(m.flair % 8)]) * 5.0;
    let open = beat + f32::from(m.tail.unsigned_abs()) * 14.0;
    let flipper = format!(
        "<g transform=\"rotate({open} 38 70)\"><path d=\"M40 66C28 72 20 84 20 98C30 98 39 92 44 82Z\" fill=\"{}\" {}/></g>",
        fur.right,
        outline(fur.contour),
    );
    mirrored(&flipper, &flipper)
}
