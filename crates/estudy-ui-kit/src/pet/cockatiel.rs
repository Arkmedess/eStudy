//! A calopsita: cara amarela, bochechas laranja, topete que levanta e um assobio.

use super::PetPose;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Mouth, Pattern, Stance, TailAt, line, mirrored, outline,
    shape,
};
use super::penguin;
use crate::pet_motion::Moment;

const YELLOW: &str = "#f8e27c";

pub(super) const FUR: Fur = Fur {
    base: "#a9afb8",
    left: "#8f959f",
    right: "#8f959f",
    belly: "#c5cad1",
    paw: "#c98a6a",
    ear: "#8f959f",
    contour: "#5b6068",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.84),
    body: BODY,
    loaf: penguin::LOAF,
    stance: Stance {
        torso: "",
        head: (60.0, 47.0),
        skull: 1.0,
        turn: 0.0,
        legs: (0.0, 0.0),
        hip: 0.0,
        thick: 9.0,
        hock: 0.0,
        tail: (0.0, 0.0),
        sock: None,
        gait: Gait::Waddle,
    },
    seat: Seat::Perched,
    eyes: EyeSpot {
        apart: 12.0,
        y: 39.0,
        size: 1.0,
    },
    neck: Some((-8.0, 0.86)),
    crown: 0.0,
    marks: |_, _| String::new(),
    skull,
    snout,
    tail,
    sleeve: Some("#a9afb8"),
    over: Some(wings),
    outfit: None,
    aura: Some(whistle),
};

const BODY: &str = "M60 52C42 54 34 70 34 84C34 100 45 110 60 110S86 100 86 84C86 70 78 54 60 52Z";
const FACE: &str = "M60 16C78 16 87 28 87 43C87 58 77 66 60 66S33 58 33 43C33 28 42 16 60 16Z";

fn skull(fur: &Fur, head: &Head) -> String {
    // Curiosa ou assobiando, o topete fica em pé; quieta, deita um pouco.
    let raise = f32::from([0_u8, 2, 4, 5, 5, 4, 2, 1][usize::from(head.flair % 8)]) * -3.0;
    let turn = raise + head.ears * 1.5;
    let paint = format!("<rect x=\"20\" y=\"10\" width=\"80\" height=\"66\" fill=\"{YELLOW}\"/>");
    format!(
        "<g transform=\"rotate({turn} 60 24)\" fill=\"#f6d85c\" {}><path d=\"M56 20C50 8 50 -2 54 -9C58 -2 60 6 61 18Z\"/><path d=\"M61 19C60 6 64 -4 71 -10C73 -1 71 10 66 20Z\"/><path d=\"M66 21C70 10 77 4 84 2C83 11 78 19 70 25Z\"/></g>{}",
        line(1.7, "#a98a2c"),
        shape(
            "face",
            FACE,
            &Fur {
                contour: "#8d7a35",
                ..*fur
            },
            &paint
        )
    )
}

fn snout(_: &Fur, head: &Head) -> String {
    let edge = line(1.7, "#7d6a5a");
    let gape = if head.mouth == Mouth::Smile {
        if head.flair % 2 == 1 { 3.0 } else { 0.0 }
    } else {
        6.0 * head.gape
    };
    let lower = if gape > 0.0 {
        format!(
            "<path d=\"M55 53Q60 {} 65 53Z\" fill=\"#8c5a52\" {edge}/>",
            62.0 + gape
        )
    } else {
        String::new()
    };
    format!(
        "<g fill=\"#ee8950\"><ellipse cx=\"41\" cy=\"50\" rx=\"7.5\" ry=\"7\"/><ellipse cx=\"79\" cy=\"50\" rx=\"7.5\" ry=\"7\"/></g>{lower}<path d=\"M53 45Q60 41 67 45Q66 56 60 59Q54 56 53 45Z\" fill=\"#d9c7b5\" {edge}/><path d=\"M54.5 49Q60 52 65.5 49\" fill=\"none\" {}/>",
        line(1.3, "#7d6a5a")
    )
}

/// Rabo comprido, que aparece de lado.
fn tail(fur: &Fur, at: TailAt, _: Moment) -> String {
    let path = match at {
        TailAt::Asleep => "M104 90C118 94 126 104 128 112C114 113 104 108 96 100Z",
        TailAt::Hanging => "M66 96C74 110 84 124 95 132C95 116 90 98 80 86Z",
        _ => "M66 96C75 104 85 110 97 111C95 101 88 92 80 86Z",
    };
    format!(
        "<path d=\"{path}\" fill=\"{}\" {}/>",
        fur.left,
        outline(fur.contour)
    )
}

/// As asas fechadas dos lados, com a faixa branca; animada, ela abre um pouco.
fn wings(fur: &Fur, at: TailAt, m: Moment) -> String {
    if matches!(at, TailAt::Asleep) {
        return format!(
            "<path d=\"M66 76C82 68 104 78 118 98C100 104 78 102 68 92Z\" fill=\"{}\" {}/><path d=\"M74 82C88 78 100 86 108 95\" fill=\"none\" {}/>",
            fur.right,
            outline(fur.contour),
            line(3.4, "#fbfaf5"),
        );
    }
    let wing = |open: f32| {
        format!(
            "<g transform=\"rotate({open} 38 62)\"><path d=\"M38 62C26 72 26 92 38 102C44 92 45 74 38 62Z\" fill=\"{}\" {}/><path d=\"M36 70C32 78 32 88 36 95\" fill=\"none\" {}/></g>",
            fur.right,
            outline(fur.contour),
            line(3.4, "#fbfaf5"),
        )
    };
    if matches!(at, TailAt::Cheer) {
        let wave = f32::from(m.step) * 9.0;
        return mirrored(&wing(106.0 + wave), &wing(124.0 - wave));
    }
    let open = f32::from(m.tail.unsigned_abs()) * 14.0;
    mirrored(&wing(open), &wing(open))
}

/// Duas notas que sobem enquanto ela assobia.
fn whistle(pose: PetPose, m: Moment) -> Aura {
    if m.flair == 0
        || matches!(
            pose,
            PetPose::Sleep | PetPose::Nap | PetPose::Peek | PetPose::Cheer
        )
    {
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
