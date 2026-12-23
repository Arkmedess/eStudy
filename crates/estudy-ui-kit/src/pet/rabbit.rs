//! O coelho: orelhas compridas, dentinhos e rabo de pompom.

use super::cat;
use super::parts::{
    Build, EyeSpot, Fur, Head, INK, Mouth, Pattern, TailAt, blush, line, mirrored, mouth, outline,
    shape,
};
use crate::pet_motion::Moment;

pub(super) const FUR: Fur = Fur {
    base: "#f3e6d6",
    left: "#f3e6d6",
    right: "#dcc6af",
    belly: "#fffaf2",
    paw: "#fffaf2",
    ear: "#f3b3ae",
    contour: INK,
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.85),
    body: cat::BODY,
    loaf: cat::LOAF,
    flank: "M30 78C30 54 50 50 70 53H92C110 57 118 66 118 80C118 94 108 99 92 99H54C38 99 30 94 30 78Z",
    eyes: EyeSpot {
        apart: 16.0,
        y: 50.0,
        size: 1.05,
    },
    neck: Some((4.0, 1.0)),
    marks: |_, _| String::new(),
    skull,
    snout,
    tail,
};

const FACE: &str = "M60 25C76 25 87 35 90 50C93 67 80 77 60 77S27 67 30 50C33 35 44 25 60 25Z";

fn skull(fur: &Fur, head: &Head) -> String {
    let ear = |transform: String| {
        format!(
            "<g transform=\"{transform}\"><path d=\"M40 40C34 22 32 1 41-6C51-11 58 11 55 36Z\" fill=\"{}\" {}/><path d=\"M43 30C39 16 38 2 43-1C48-2 51 13 50 30Z\" fill=\"{}\"/></g>",
            fur.left,
            outline(fur.contour),
            fur.ear,
        )
    };
    let ears = if head.laid {
        // Dormindo, as duas caem para trás, sobre as costas.
        let fold = head.ears * 3.0;
        ear(format!("translate(12 0) rotate({} 48 34)", 66.0 + fold))
            + &ear(format!("translate(26 4) rotate({} 48 34)", 82.0 + fold))
    } else {
        let turn = |sway: f32| format!("rotate({} 48 34)", -5.0 - head.ears + sway);
        mirrored(&ear(turn(head.sway * 6.0)), &ear(turn(head.sway * -6.0)))
    };
    ears + &shape("face", FACE, fur, "")
}

fn snout(fur: &Fur, head: &Head) -> String {
    let teeth = if head.mouth == Mouth::Smile {
        format!(
            "<path d=\"M56.6 64h6.8v5q-3.4 1.6-6.8 0ZM60 64.5v5\" fill=\"#fff\" {}/>",
            line(1.4, INK)
        )
    } else {
        String::new()
    };
    format!(
        "{}{teeth}<path d=\"M56.8 57.5h6.4q-1 3-3.2 3.2-2.2-.2-3.2-3.2Z\" fill=\"#e58b88\" {}/>{}",
        blush(23.0, 60.0),
        line(1.4, INK),
        mouth(head, 63.0, fur.ink()),
    )
}

/// Pompom que treme para os lados.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let (x, y) = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer | TailAt::Low => (92.0, 100.0),
        TailAt::Hanging => (91.0, 101.0),
        TailAt::Asleep => (113.0, 97.0),
        TailAt::Walk => (30.0, 72.0),
    };
    format!(
        "<path transform=\"translate({} {y})\" d=\"M-4-10A6 6 0 0 1 6-9A6 6 0 0 1 11 0A6 6 0 0 1 6 9A6 6 0 0 1-4 10A6 6 0 0 1-11 3A6 6 0 0 1-10-5A6 6 0 0 1-4-10Z\" fill=\"{}\" {}/>",
        f32::from(m.tail).mul_add(2.5, x),
        fur.belly,
        outline(fur.contour),
    )
}
