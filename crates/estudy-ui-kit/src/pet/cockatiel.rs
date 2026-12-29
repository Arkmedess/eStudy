//! A calopsita: cara amarela, bochechas laranja, topete que levanta e um assobio.

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Mouth, Pattern, Stance, TailAt, line, mirrored, outline,
    shape,
};
use crate::pet_motion::Moment;

const YELLOW: &str = "#f8e27c";

pub(super) const FUR: Fur = Fur {
    base: "#a9afb8",
    left: "#8f959f",
    right: "#8f959f",
    belly: "#c9ced6",
    paw: "#d99a78",
    ear: "#8f959f",
    contour: "#5b6068",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.88),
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
        apart: 13.0,
        y: 42.0,
        size: 0.95,
    },
    neck: Some((-1.0, 0.95)),
    crown: 2.0,
    marks: |_, _| String::new(),
    skull,
    snout,
    tail,
    sleeve: Some("#a9afb8"),
    aura: Some(whistle),
};

const FACE: &str = "M60 19C79 19 89 31 89 46C89 62 78 72 60 72S31 62 31 46C31 31 41 19 60 19Z";

fn skull(fur: &Fur, head: &Head) -> String {
    // Curiosa ou assobiando, o topete fica em pé.
    let raise = f32::from([0_u8, 2, 4, 5, 5, 4, 2, 1][usize::from(head.flair % 8)]) * 3.6;
    let turn = 14.0 - raise + head.ears * 1.5;
    let feather = |angle: f32, long: f32| {
        format!(
            "<path transform=\"rotate({angle} 60 24)\" d=\"M55 25C51 {} 55 {} 60 {}C64 {} 66 {} 65 25Z\" fill=\"{YELLOW}\" {}/>",
            24.0 - long * 0.4,
            24.0 - long * 0.8,
            24.0 - long,
            24.0 - long * 0.7,
            24.0 - long * 0.35,
            line(1.7, "#a98a2c"),
        )
    };
    let crest =
        feather(turn + 26.0, 20.0) + &feather(turn + 4.0, 26.0) + &feather(turn - 18.0, 23.0);
    let paint = format!("<rect x=\"20\" y=\"10\" width=\"80\" height=\"66\" fill=\"{YELLOW}\"/>");
    crest + &shape("face", FACE, fur, &paint)
}

fn snout(_: &Fur, head: &Head) -> String {
    let cheeks = [40.0, 80.0]
        .map(|x| format!("<circle cx=\"{x}\" cy=\"54\" r=\"6.6\" fill=\"#ee8950\"/>"))
        .concat();
    let edge = line(1.7, "#7d6a5a");
    let gape = if head.mouth == Mouth::Smile {
        if head.flair % 2 == 1 { 3.0 } else { 0.0 }
    } else {
        5.0 * head.gape
    };
    format!(
        "{cheeks}<path d=\"M55.5 56Q60 {} 64.5 56Z\" fill=\"#8c5a52\" {edge}/><path d=\"M53 49Q60 45 67 49Q66 58 60 62Q54 58 53 49Z\" fill=\"#dccbb9\" {edge}/>",
        66.0 + gape
    )
}

/// Rabo comprido e as asas, com a faixa branca.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    if matches!(at, TailAt::Cheer) {
        // Os braços erguidos já são as asas.
        return String::new();
    }
    let edge = outline(fur.contour);
    if matches!(at, TailAt::Asleep) {
        return format!(
            "<path d=\"M104 90C118 94 126 104 128 112C114 113 104 108 96 100Z\" fill=\"{}\" {edge}/>",
            fur.right
        );
    }
    let open = f32::from(m.tail.unsigned_abs()) * 16.0;
    let wing = format!(
        "<g transform=\"rotate({open} 40 66)\"><path d=\"M42 62C29 68 22 84 27 101C37 98 45 86 46 74Z\" fill=\"{}\" {edge}/><path d=\"M33 76C29 83 28 89 30 95\" fill=\"none\" {}/></g>",
        fur.right,
        line(3.2, "#fbfaf5"),
    );
    let drop = if matches!(at, TailAt::Hanging) {
        14.0
    } else {
        0.0
    };
    format!(
        "<path d=\"M66 98C78 104 90 {} 102 {}C100 {} 92 94 82 88Z\" fill=\"{}\" {edge}/>{}",
        108.0 + drop,
        112.0 + drop,
        102.0 + drop,
        fur.left,
        mirrored(&wing, &wing),
    )
}

/// Duas notas que sobem enquanto ela assobia.
fn whistle(pose: PetPose, m: Moment) -> Aura {
    if m.flair == 0 || matches!(pose, PetPose::Sleep | PetPose::Nap | PetPose::Peek) {
        return Aura::default();
    }
    let rise = f32::from(m.flair);
    let note = |x: f32, y: f32| {
        format!(
            "<g transform=\"translate({x} {y})\"><path d=\"M0 0v-11l7-2v10\" fill=\"none\" {}/><ellipse cx=\"-2.4\" cy=\"0\" rx=\"2.8\" ry=\"2.1\" fill=\"#7a6bb5\"/><ellipse cx=\"4.6\" cy=\"-2.8\" rx=\"2.8\" ry=\"2.1\" fill=\"#7a6bb5\"/></g>",
            line(1.9, "#7a6bb5")
        )
    };
    Aura {
        front: note(98.0, 40.0 - rise * 1.6) + &note(107.0, 58.0 - rise * 2.4),
        ..Aura::default()
    }
}
