//! A capivara: corpo de barril, focinho alto e quadrado, orelhas pequenas e nenhum rabo à vista.

use super::legs::Seat;
use super::parts::{
    Build, EyeSpot, Fur, Gait, Head, INK, Part, Pattern, Stance, blush, line, mirrored, mouth,
    outline, shape,
};

pub(super) const FUR: Fur = Fur {
    base: "#b98a60",
    left: "#9d6f48",
    right: "#8f633f",
    belly: "#d5ae84",
    paw: "#80583a",
    ear: "#7a5237",
    contour: "#573a27",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: "M60 58C34 58 21 78 21 95C21 109 34 112 60 112S99 109 99 95C99 78 86 58 60 58Z",
    loaf: "M26 86C26 60 50 50 76 51C108 52 122 70 122 91C122 108 106 112 74 112S26 108 26 86Z",
    stance: Stance {
        torso: "M31 75C28 56 42 47 62 48C80 48 96 50 106 55C114 62 114 82 106 91C96 97 82 96 68 96C48 97 33 95 31 75Z",
        head: (112.0, 54.0),
        skull: 0.84,
        turn: 1.5,
        legs: (48.0, 95.0),
        hip: 84.0,
        thick: 10.5,
        hock: 2.0,
        tail: (0.0, 0.0),
        sock: None,
        gait: Gait::Step,
    },
    seat: Seat::Upright,
    eyes: EyeSpot {
        apart: 17.5,
        y: 39.0,
        size: 0.92,
    },
    neck: Some((8.0, 1.16)),
    crown: 0.0,
    marks,
    skull,
    snout,
    tail: |_, _, _| String::new(),
    sleeve: None,
    over: None,
    outfit: None,
    aura: None,
};

const FACE: &str = "M60 19C78 19 89 25 90 39C91 48 94 54 94 63C94 76 83 80 60 80S26 76 26 63C26 54 29 48 30 39C31 25 42 19 60 19Z";

/// Pelo grosso, em riscos curtos.
fn marks(fur: &Fur, part: Part) -> String {
    let hairs = match part {
        Part::Face => "M53 22l1.5 5M60 20v6M67 22l-1.5 5",
        Part::Body => "M31 84l-1.5 5M37 92l-1.5 5M31 100l-1 5M89 84l1.5 5M83 92l1.5 5M89 100l1 5",
        Part::Loaf => {
            "M84 62l3 4M97 66l3 4M106 77l2.5 4.5M92 78l3 4M80 74l3 4M108 91l1 5M96 91l2 4.5"
        }
        Part::Flank => {
            "M38 64l-2 4.5M50 60l-2 4.5M44 74l-2 4.5M57 71l-2 4.5M68 61l-2 4.5M70 78l-2 4.5M58 85l-2 4.5M36 82l-2 4.5"
        }
    };
    format!(
        "<path d=\"{hairs}\" fill=\"none\" {}/>",
        line(2.4, fur.left)
    )
}

fn skull(fur: &Fur, head: &Head) -> String {
    // Sem rabo, são as orelhas que abanam.
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 37 30)\"><ellipse cx=\"34\" cy=\"21\" rx=\"6.6\" ry=\"8\" fill=\"{}\" {}/><ellipse cx=\"34\" cy=\"21.5\" rx=\"3\" ry=\"4.2\" fill=\"{}\"/></g>",
            fur.base,
            outline(fur.contour),
            fur.ear,
        )
    };
    let rest = -12.0 - head.ears;
    mirrored(
        &ear(head.sway.mul_add(16.0, rest)),
        &ear(head.sway.mul_add(-16.0, rest)),
    ) + &shape("face", FACE, fur, &head.turned(marks(fur, Part::Face)))
}

fn snout(fur: &Fur, head: &Head) -> String {
    format!(
        "{}<path d=\"M38 58C38 49 46 46.5 60 46.5S82 49 82 58V66C82 74 74 77 60 77S38 74 38 66Z\" fill=\"{}\" {}/><path d=\"M51 52.5v3M69 52.5v3\" fill=\"none\" {}/>{}",
        blush(23.5, 52.0),
        fur.left,
        line(1.4, fur.right),
        line(4.2, INK),
        mouth(head, 65.5, fur.ink()),
    )
}
