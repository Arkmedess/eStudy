//! O pinguim: fraque azul, bico curto e nadadeiras que batem quando ele se empolga.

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
    body: BODY,
    loaf: LOAF,
    stance: Stance {
        torso: "",
        head: (60.0, 47.0),
        skull: 1.0,
        turn: 0.0,
        legs: (0.0, 0.0),
        hip: 0.0,
        thick: 0.0,
        hock: 0.0,
        tail: (0.0, 0.0),
        sock: None,
        gait: Gait::Waddle,
    },
    seat: Seat::Webbed,
    eyes: EyeSpot {
        apart: 12.0,
        y: 47.0,
        size: 1.0,
    },
    neck: Some((7.0, 1.12)),
    crown: 0.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: Some("#4d6190"),
    over: Some(flippers),
    outfit: Some(scarf),
    aura: None,
};

/// Deitado de bruços, afinando até os pés.
pub(super) const LOAF: &str =
    "M30 92C31 68 50 57 74 59C98 61 114 76 124 97C127 106 118 112 104 112H60C42 112 29 108 30 92Z";
/// Corpo inteiriço, do topo da cabeça aos pés.
const BODY: &str = "M60 14C82 14 92 34 92 62C92 94 82 111 60 111S28 94 28 62C28 34 38 14 60 14Z";
/// A cabeça sozinha, para quando o corpo não aparece.
const FACE: &str = "M60 14C82 14 92 32 92 50C92 66 79 76 60 76S28 66 28 50C28 32 38 14 60 14Z";
/// O alto do corpo, sem a linha de baixo, para a cabeça virar sem emenda.
const DOME: &str = "M28 62C28 34 38 14 60 14C82 14 92 34 92 62";
/// Máscara clara em coração, que desce até a barriga.
const MASK: &str =
    "M60 36C52 24 34 28 35 46C36 56 39 58 38 80H82C81 58 84 56 85 46C86 28 68 24 60 36Z";

fn marks(fur: &Fur, part: Part) -> String {
    match part {
        Part::Body => format!(
            "<path d=\"M38 64C36 96 46 110 60 110S84 96 82 64Z\" fill=\"{}\"/>",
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
    let mask = head.turned(format!("<path d=\"{MASK}\" fill=\"{}\"/>", fur.belly));
    if head.alone {
        return shape("face", FACE, fur, &mask);
    }
    format!(
        "<path d=\"{DOME}L90 78H30Z\" fill=\"{}\"/>{mask}<path d=\"{DOME}\" fill=\"none\" {}/>",
        fur.base,
        outline(fur.contour)
    )
}

/// O cachecol vermelho dele.
fn scarf() -> String {
    let edge = outline("#8c2f2b");
    format!(
        "<g fill=\"#d8574d\" {edge}><path d=\"M31 74C44 82 76 82 89 74L90 82C76 90 44 90 30 82Z\"/><path d=\"M74 84L80 102L69 103L67 86Z\"/></g>"
    )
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
    blush(glow, 57.0) + &beak
}

/// Uma nadadeira, girada no ombro.
fn flipper(fur: &Fur, turn: f32) -> String {
    format!(
        "<g transform=\"rotate({turn} 32 58)\"><path d=\"M31 54C20 62 15 76 18 88C26 87 33 80 35 70Z\" fill=\"{}\" {}/></g>",
        fur.right,
        outline(fur.contour),
    )
}

/// As nadadeiras que ficam na frente: erguidas na festa e largadas ao lado de quem dorme.
fn flippers(fur: &Fur, at: TailAt, m: Moment) -> String {
    match at {
        TailAt::Cheer => {
            let wave = f32::from(m.step) * 9.0;
            mirrored(&flipper(fur, 84.0 + wave), &flipper(fur, 102.0 - wave))
        }
        TailAt::Asleep => format!(
            "<path d=\"M86 76C101 79 113 90 116 103C104 104 90 99 83 90Z\" fill=\"{}\" {}/>",
            fur.right,
            outline(fur.contour),
        ),
        _ => String::new(),
    }
}

/// As nadadeiras, atrás do corpo, e a ponta do fraque.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    if matches!(at, TailAt::Cheer) {
        // Erguidas, elas passam para a frente do corpo.
        return String::new();
    }
    if matches!(at, TailAt::Asleep) {
        return format!(
            "<g fill=\"{}\" {}><ellipse cx=\"122\" cy=\"104\" rx=\"9\" ry=\"4.6\" transform=\"rotate(-16 122 104)\"/><ellipse cx=\"117\" cy=\"109\" rx=\"10\" ry=\"4.6\"/></g>",
            fur.paw,
            outline("#a9641f"),
        );
    }
    let beat = f32::from([0_u8, 3, 6, 3, 0, 3, 6, 3][usize::from(m.flair % 8)]) * 5.0;
    let open = beat + f32::from(m.tail.unsigned_abs()) * 14.0;
    mirrored(&flipper(fur, open), &flipper(fur, open))
}
