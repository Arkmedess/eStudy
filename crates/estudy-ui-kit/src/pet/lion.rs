//! O leão: juba em gomos, que estufa quando ele se mostra, e rabo com tufo.

use std::fmt::Write as _;

use super::cat;
use super::legs::Seat;
use super::parts::{
    Build, EyeSpot, Fur, Gait, Head, INK, Pattern, Stance, TailAt, blush, limb, line, mirrored,
    mouth, outline, shape, swing,
};
use crate::pet_motion::Moment;

pub(super) const FUR: Fur = Fur {
    base: "#f2c472",
    left: "#b9622f",
    right: "#e9b45f",
    belly: "#fdeecb",
    paw: "#fbe6b8",
    ear: "#c98a4a",
    contour: "#6d4324",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.96),
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: "M42 75C40 63 49 58 62 59C74 60 80 56 92 52C108 49 117 60 115 75C113 89 101 95 89 92C79 88 71 84 61 87C50 90 44 86 42 75Z",
        head: (108.0, 46.0),
        skull: 0.8,
        turn: 4.0,
        legs: (54.0, 97.0),
        hip: 78.0,
        thick: 12.5,
        hock: 4.0,
        tail: (8.0, -3.0),
        sock: None,
        gait: Gait::Step,
    },
    seat: Seat::Tucked,
    eyes: EyeSpot {
        apart: 12.6,
        y: 45.0,
        size: 0.92,
    },
    neck: Some((17.0, 1.0)),
    crown: -6.0,
    marks: |_, _| String::new(),
    skull,
    snout,
    tail,
    sleeve: None,
    over: None,
    outfit: None,
    aura: None,
};

/// A mesma cara do protótipo, já no tamanho que cabe na juba.
const FACE: &str = "M60.0 20.5C78.0 20.5 87.9 30.4 87.9 44.8C87.9 52.0 84.3 55.6 81.6 61.9C78.0 70.9 70.8 74.5 60.0 74.5C52.8 74.5 42.0 70.9 38.4 61.9C35.7 55.6 32.1 52.0 32.1 44.8C32.1 30.4 42.0 20.5 60.0 20.5Z";

/// Gomos em volta da cara; `puff` estufa a juba.
fn mane(fur: &Fur, puff: f32) -> String {
    let ring = |count: u8, reach: (f32, f32), r: f32, color: &str, edge: &str| {
        (0..count).fold(String::new(), |mut art, step| {
            let turn = f32::from(step) * std::f32::consts::TAU / f32::from(count);
            let _ = write!(
                art,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r}\" fill=\"{color}\" {edge}/>",
                60.0 + (reach.0 + puff) * turn.cos(),
                47.0 + (reach.1 + puff) * turn.sin(),
            );
            art
        })
    };
    ring(14, (34.0, 34.0), 12.0, fur.left, &outline(fur.contour))
        + &format!(
            "<ellipse cx=\"60\" cy=\"47\" rx=\"37\" ry=\"37\" fill=\"{}\"/>",
            fur.left
        )
        + &ring(12, (29.0, 29.0), 9.0, "#d17f3d", "")
}

fn skull(fur: &Fur, head: &Head) -> String {
    let puff = f32::from([0_u8, 1, 3, 4, 4, 3, 2, 1][usize::from(head.flair % 8)]) * 0.55;
    let ear = format!(
        "<g transform=\"rotate({} 40 28)\"><circle cx=\"34\" cy=\"24\" r=\"8\" fill=\"{}\" {}/><circle cx=\"34.6\" cy=\"25\" r=\"4\" fill=\"{}\"/></g>",
        -head.ears,
        fur.base,
        outline(fur.contour),
        fur.ear,
    );
    let muzzle = format!(
        "<ellipse cx=\"60\" cy=\"62.8\" rx=\"18\" ry=\"12.6\" fill=\"{}\"/>",
        fur.belly
    );
    mane(fur, puff) + &mirrored(&ear, &ear) + &shape("face", FACE, fur, &head.turned(muzzle))
}

fn snout(fur: &Fur, head: &Head) -> String {
    format!(
        "{}<path d=\"M54.4 53.5q5.6-2.8 11.2 0q-.8 5-5.6 5.8q-4.8-.8-5.6-5.8Z\" fill=\"{INK}\"/>{}",
        blush(19.0, 57.0),
        mouth(head, 62.0, fur.ink()),
    )
}

fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let (path, tuft) = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer => (
            swing(
                [
                    "M82 103C94 102 101 95 102 84",
                    "M82 103C96 103 105 96 107 84",
                    "M82 103C98 104 109 98 112 87",
                ],
                m,
            ),
            [(102.0, 80.0), (107.0, 80.0), (112.0, 83.0)],
        ),
        TailAt::Low => (
            swing(
                [
                    "M82 106C92 110 100 109 106 103",
                    "M82 106C94 111 103 110 109 104",
                    "M82 106C96 111 105 111 112 105",
                ],
                m,
            ),
            [(108.0, 100.0), (111.0, 101.0), (113.0, 102.0)],
        ),
        TailAt::Hanging => (
            swing(
                [
                    "M80 104C90 106 94 114 91 124",
                    "M80 104C94 104 100 112 99 124",
                    "M80 104C98 103 106 110 107 121",
                ],
                m,
            ),
            [(90.0, 129.0), (99.0, 129.0), (108.0, 126.0)],
        ),
        TailAt::Asleep => (
            "M112 98C108 110 92 110 78 108",
            [(74.0, 105.0), (74.0, 106.0), (74.0, 103.0)],
        ),
        TailAt::Walk if m.step < 2 => ("M36 72C24 70 18 62 19 50", [(19.0, 46.0); 3]),
        TailAt::Walk => ("M36 72C23 72 14 65 13 54", [(13.0, 50.0); 3]),
    };
    let (x, y) = match m.tail {
        ..0 => tuft[0],
        0 => tuft[1],
        1.. => tuft[2],
    };
    limb(path, fur.right, 6.5, fur.contour)
        + &format!(
            "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"6.4\" ry=\"7.4\" fill=\"{}\" {}/>",
            fur.left,
            line(1.8, fur.contour),
        )
}
