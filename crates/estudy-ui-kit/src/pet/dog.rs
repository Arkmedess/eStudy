//! O cachorro: orelhas caídas por cima da cara e focinho claro com nariz grande.

use super::cat;
use super::legs::Seat;
use super::parts::{
    Build, EyeSpot, Eyes, Fur, Gait, Head, INK, Mouth, Pattern, Stance, TailAt, blush, limb, line,
    mirrored, mouth, outline, shape, swing,
};
use crate::pet_motion::Moment;

pub(super) const FUR: Fur = Fur {
    base: "#e2ab6c",
    left: "#9a5f38",
    right: "#c98d50",
    belly: "#fdf1dc",
    paw: "#fdf1dc",
    ear: "#7f4c2c",
    contour: "#6f4329",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: "M44 74C42 62 49 56 61 57H92C105 55 113 63 111 76C109 88 99 93 89 90C80 86 72 81 63 84C52 88 46 84 44 74Z",
        head: (109.0, 41.0),
        skull: 0.86,
        turn: 5.0,
        legs: (55.0, 95.0),
        hip: 76.0,
        thick: 10.5,
        hock: 4.5,
        tail: (9.0, -7.0),
        sock: None,
        gait: Gait::Step,
    },
    seat: Seat::Upright,
    eyes: EyeSpot {
        apart: 14.0,
        y: 44.0,
        size: 1.0,
    },
    neck: Some((3.0, 1.0)),
    crown: -1.0,
    marks: |_, _| String::new(),
    skull,
    snout,
    tail,
    sleeve: None,
    over: None,
    outfit: None,
    aura: None,
};

const FACE: &str = "M60 17C80 17 91 28 91 44C91 52 87 56 84 63C80 73 72 77 60 77S40 73 36 63C33 56 29 52 29 44C29 28 40 17 60 17Z";
/// Faixa clara da testa que se abre no focinho.
const BLAZE: &str = "<path d=\"M60 14C56 26 56 40 51 47C43 50 39 56 39 63C39 74 48 80 60 80S81 74 81 63C81 56 77 50 69 47C64 40 64 26 60 14Z\" fill=\"";

fn skull(fur: &Fur, head: &Head) -> String {
    // A orelha pende da testa; em alerta, abre para o lado.
    let open = (head.ears * -2.0).clamp(-6.0, 8.0);
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 40 22)\"><path d=\"M46 19C36 12 26 16 21 29C17 40 17 51 24 55C32 57 35 48 37 40C39 32 43 28 46 19Z\" fill=\"{}\" {}/></g>",
            fur.left,
            outline(fur.contour),
        )
    };
    let blaze = format!("{BLAZE}{}\"/>", fur.belly);
    shape("face", FACE, fur, &head.turned(blaze))
        + &mirrored(&ear(open + head.sway * 3.0), &ear(open - head.sway * 3.0))
}

fn snout(fur: &Fur, head: &Head) -> String {
    let tongue = if head.mouth == Mouth::Smile && head.eyes != Eyes::Closed {
        format!(
            "<path d=\"M56.4 64.5h7.2v4q0 4-3.6 4t-3.6-4Z\" fill=\"#ea8f8a\" {}/>",
            line(1.7, INK)
        )
    } else {
        String::new()
    };
    format!(
        "{}{tongue}{}<path d=\"M53 53.5C53 50.5 56 49.6 60 49.6S67 50.5 67 53.5C67 57 63 59.6 60 59.6S53 57 53 53.5Z\" fill=\"{INK}\"/><ellipse cx=\"57.6\" cy=\"52.4\" rx=\"1.9\" ry=\"1.1\" fill=\"#fff\" opacity=\".7\"/>",
        blush(20.0, 55.0),
        mouth(head, 63.0, fur.ink()),
    )
}

fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let path = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer => swing(
            [
                "M82 102C92 100 97 91 93 79",
                "M82 102C96 101 103 92 101 79",
                "M82 102C98 103 109 96 110 83",
            ],
            m,
        ),
        TailAt::Low => swing(
            [
                "M82 106C92 109 100 107 104 100",
                "M82 106C94 110 103 109 108 103",
                "M82 106C96 111 106 111 112 106",
            ],
            m,
        ),
        TailAt::Hanging => swing(
            [
                "M80 104C90 105 94 113 91 123",
                "M80 104C94 104 100 112 100 122",
                "M80 104C98 102 107 109 109 118",
            ],
            m,
        ),
        TailAt::Asleep => swing(
            [
                "M112 98C108 109 98 109 86 108",
                "M112 98C108 109 98 109 86 106",
                "M112 98C108 108 98 107 87 101",
            ],
            m,
        ),
        TailAt::Walk if m.step < 2 => "M36 72C25 69 20 60 23 48",
        TailAt::Walk => "M36 72C23 71 15 63 16 51",
    };
    limb(path, fur.right, 9.5, fur.contour)
}
