//! O axolote: brânquias que ondulam, sorriso largo e bolhas que sobem.

use std::fmt::Write as _;

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Eyes, Fur, Gait, Head, Mouth, Part, Pattern, Stance, TailAt, blush, line,
    mirrored, mouth, shape, swing,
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
    scale: Some(0.86),
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: cat::TORSO,
        head: (104.0, 52.0),
        turn: 3.0,
        legs: (45.0, 92.0),
        thick: 10.0,
        gait: Gait::Step,
    },
    seat: Seat::Plush,
    eyes: EyeSpot {
        apart: 20.0,
        y: 47.0,
        size: 1.0,
    },
    neck: Some((2.0, 1.0)),
    crown: 2.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    aura: Some(bubbles),
};

const FACE: &str = "M60 21C84 21 97 33 97 48C97 65 81 74 60 74S23 65 23 48C23 33 36 21 60 21Z";

fn marks(fur: &Fur, part: Part) -> String {
    let dots: &[(f32, f32)] = match part {
        Part::Face => &[(50.0, 28.0), (58.0, 25.0), (68.0, 28.0), (76.0, 32.0)],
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
    let stalk = format!("M32 45C22 41 {} 39 {} 43", 32.0 - long * 0.7, 32.0 - long);
    let mut art = format!(
        "<g transform=\"rotate({turn} 32 45)\"><path d=\"{stalk}\" fill=\"none\" {}/><path d=\"{stalk}\" fill=\"none\" {}/>",
        line(8.2, fur.contour),
        line(4.8, fur.left),
    );
    for step in 0..4_u8 {
        let x = 28.0 - long * (f32::from(step) + 0.6) / 4.6;
        let _ = write!(
            art,
            "<path d=\"M{x:.1} 42l-4-6M{x:.1} 42l-4 6\" fill=\"none\" {}/>",
            line(2.4, fur.ear)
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
        gill(fur, 32.0 + sway(0) + pull, 20.0)
            + &gill(fur, 4.0 + sway(2) + pull, 23.0)
            + &gill(fur, -24.0 + sway(4) + pull, 19.0)
    };
    let belly = format!(
        "<ellipse cx=\"60\" cy=\"68\" rx=\"27\" ry=\"13\" fill=\"{}\"/>",
        fur.belly
    );
    mirrored(&side(head.sway * 7.0), &side(head.sway * -7.0))
        + &shape("face", FACE, fur, &(belly + &marks(fur, Part::Face)))
}

fn snout(fur: &Fur, head: &Head) -> String {
    let grin = if head.mouth == Mouth::Smile && head.eyes != Eyes::Closed {
        format!(
            "<path d=\"M47 57Q60 67 73 57\" fill=\"none\" {}/>",
            line(2.1, fur.contour)
        )
    } else {
        mouth(head, 57.0, fur.contour)
    };
    blush(27.0, 58.0) + &grin
}

/// Rabo de remo.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let path = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer | TailAt::Low => swing(
            [
                "M80 98C94 104 104 96 106 80C113 94 108 112 92 113C85 113 80 110 77 106Z",
                "M80 98C96 104 108 97 112 82C118 96 112 113 95 114C87 114 81 111 77 107Z",
                "M80 98C98 105 112 99 118 86C121 100 114 115 96 115C88 115 81 112 77 108Z",
            ],
            m,
        ),
        TailAt::Hanging => swing(
            [
                "M78 100C92 102 96 114 90 130C102 124 106 106 94 98Z",
                "M78 100C94 102 100 114 97 130C108 122 110 104 96 97Z",
                "M78 100C96 101 105 112 105 127C114 117 113 101 98 96Z",
            ],
            m,
        ),
        TailAt::Asleep => "M106 90C116 98 108 109 84 109C100 116 124 112 121 96Z",
        TailAt::Walk if m.step < 2 => "M40 70C26 70 16 64 10 54C8 70 20 88 38 84Z",
        TailAt::Walk => "M40 70C26 72 14 68 7 60C8 75 22 90 38 84Z",
    };
    format!(
        "<path d=\"{path}\" fill=\"{}\" {}/>",
        fur.base,
        line(1.9, fur.contour),
    )
}

fn bubbles(pose: PetPose, m: Moment) -> Aura {
    if m.flair == 0 || matches!(pose, PetPose::Peek) {
        return Aura::default();
    }
    let step = f32::from(m.flair);
    let front = [(14.0, 104.0, 4.4), (106.0, 98.0, 3.4), (100.0, 62.0, 2.8), (20.0, 58.0, 2.6)]
        .into_iter()
        .fold(String::new(), |mut art, (x, y, r)| {
            let (px, py) = (x + (step + y).sin() * 2.0, y - step * 5.0);
            let _ = write!(
                art,
                "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"{r}\" fill=\"#dff5fb\" fill-opacity=\".7\" {}/>",
                line(1.3, "#7fc4da")
            );
            art
        });
    Aura {
        front,
        ..Aura::default()
    }
}
