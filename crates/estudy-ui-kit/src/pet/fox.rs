//! A raposa: orelhas grandes de ponta escura, bochechas claras e rabo farto.

use super::cat;
use super::legs::Seat;
use super::parts::{
    Build, EyeSpot, Fur, Gait, Head, INK, Pattern, Stance, TailAt, blush, limb, line, mirrored,
    mouth, outline, shape, swing,
};
use crate::pet_motion::Moment;

pub(super) const FUR: Fur = Fur {
    base: "#e58a48",
    left: "#e58a48",
    right: "#e58a48",
    belly: "#fff4e4",
    paw: "#6b4334",
    ear: "#6b4334",
    contour: "#7d4426",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: "M40 76C39 66 47 61 58 62C71 63 82 65 93 62C105 60 112 66 110 76C108 85 98 88 88 86C76 84 68 82 58 85C48 87 41 84 40 76Z",
        head: (111.0, 50.0),
        skull: 0.8,
        turn: 6.0,
        legs: (51.0, 96.0),
        hip: 78.0,
        thick: 8.0,
        hock: 4.5,
        tail: (6.0, -3.0),
        sock: Some("#6b3b29"),
        gait: Gait::Step,
    },
    seat: Seat::Upright,
    eyes: EyeSpot {
        apart: 14.0,
        y: 47.0,
        size: 0.95,
    },
    neck: None,
    crown: 0.0,
    marks: |_, _| String::new(),
    skull,
    snout,
    tail,
    sleeve: None,
    over: None,
    outfit: None,
    aura: None,
};

const FACE: &str = "M60 21C80 20 94 31 95 46C95 56 82 62 74 68C68 74 65 76 60 76S52 74 46 68C38 62 25 56 25 46C26 31 40 20 60 21Z";
/// Bochechas e focinho claros, com a testa laranja descendo entre os olhos.
const CHEEKS: &str =
    "M20 50C32 48 42 52 48 57C53 61 56 59 60 55C64 59 67 61 72 57C78 52 88 48 100 50V82H20Z";
/// Grossura do rabo.
const BUSH: f32 = 17.0;

fn skull(fur: &Fur, head: &Head) -> String {
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 40 30)\"><path d=\"M29 39C24 24 24 9 31 5C39 4 51 16 57 24Z\" fill=\"{}\" {o}/><path d=\"M26.5 17C26.3 11 27.6 7 31 5C35 4.5 40 8 44.5 12C38 12 31 14 26.5 17Z\" fill=\"{}\"/><path d=\"M35 32C32 24 32 18 34.5 17C38 17 44 22 47 25Z\" fill=\"{}\"/></g>",
            fur.base,
            fur.ear,
            fur.belly,
            o = outline(fur.contour),
        )
    };
    let cheeks = format!("<path d=\"{CHEEKS}\" fill=\"{}\"/>", fur.belly);
    mirrored(&ear(-head.ears), &ear(-head.ears)) + &shape("face", FACE, fur, &head.turned(cheeks))
}

fn snout(fur: &Fur, head: &Head) -> String {
    format!(
        "{}{}<path d=\"M55 61.5C55 59.5 57 59 60 59S65 59.5 65 61.5C65 64 62 66 60 66S55 64 55 61.5Z\" fill=\"{INK}\"/><ellipse cx=\"58.4\" cy=\"61\" rx=\"1.4\" ry=\".8\" fill=\"#fff\" opacity=\".7\"/>",
        blush(22.0, 57.0),
        mouth(head, 67.5, fur.ink()),
    )
}

/// Os caminhos começam na ponta, para o branco dela ser só o primeiro trecho do traço.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let path = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer => swing(
            [
                "M98 68C110 82 102 104 80 103",
                "M102 70C112 84 103 105 80 103",
                "M106 74C113 88 104 106 80 103",
            ],
            m,
        ),
        TailAt::Low => swing(
            [
                "M106 92C105 104 94 106 80 103",
                "M107 94C105 105 94 106 80 103",
                "M108 96C105 106 94 106 80 103",
            ],
            m,
        ),
        TailAt::Hanging => swing(
            [
                "M91 132C102 120 98 104 80 103",
                "M98 131C106 118 100 104 80 103",
                "M104 128C109 114 101 104 80 103",
            ],
            m,
        ),
        TailAt::Asleep => swing(
            [
                "M66 103C82 106 100 106 109 95",
                "M66 102C82 106 100 106 109 95",
                "M66 100C82 105 100 106 109 95",
            ],
            m,
        ),
        TailAt::Walk if m.step < 2 => "M13 54C9 68 22 77 38 73",
        TailAt::Walk => "M12 60C10 72 22 79 38 74",
    };
    limb(path, fur.base, BUSH, fur.contour)
        + &format!(
            "<path d=\"{path}\" fill=\"none\" stroke-dasharray=\"9 400\" {}/>",
            line(BUSH, fur.belly)
        )
}
