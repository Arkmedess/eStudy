//! O Cometa: filhote felpudo cor de creme, de orelhas dobradas, estrela na testa e rabo de cometa.

use std::fmt::Write as _;

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Eyes, Fur, Gait, Head, Mouth, Part, Pattern, Stance, TailAt, blush, limb,
    line, mirrored, mouth, outline, shape, spark, swing,
};
use crate::pet_motion::Moment;

const GOLD: &str = "#ffd76a";

pub(super) const FUR: Fur = Fur {
    base: "#fbefd9",
    left: "#e8a448",
    right: "#f4cf92",
    belly: "#fffbf3",
    paw: "#f7d9a3",
    ear: "#ef9f8d",
    contour: "#7a5236",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.92),
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: cat::TORSO,
        head: (106.0, 49.0),
        turn: 5.0,
        legs: (45.0, 92.0),
        thick: 11.0,
        gait: Gait::Step,
    },
    seat: Seat::Upright,
    eyes: EyeSpot {
        apart: 15.0,
        y: 46.0,
        size: 1.12,
    },
    neck: Some((1.0, 1.0)),
    crown: 0.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    aura: Some(orbit),
};

/// Cara redonda e bochechuda, com um tufo de pelo de cada lado.
const FACE: &str = "M60 19C78 18 90 28 91 43C92 50 95 54 92 60L87 61L86 67L79 68C74 74 68 77 60 77S46 74 41 68L34 67L33 61L28 60C25 54 28 50 29 43C30 28 42 18 60 19Z";

/// Peito felpudo e o dorso cor de mel.
fn marks(fur: &Fur, part: Part) -> String {
    match part {
        Part::Face => String::new(),
        Part::Body => format!(
            "<path d=\"M36 62H84C84 74 80 78 76 77L73 84L67 81L60 89L53 81L47 84L44 77C40 78 36 74 36 62Z\" fill=\"{}\"/>",
            fur.belly
        ),
        Part::Loaf => format!(
            "<path d=\"M50 50H124V86C110 72 96 84 88 74C78 82 64 70 50 72Z\" fill=\"{}\"/>",
            fur.right
        ),
        Part::Flank => format!(
            "<path d=\"M26 50H100V66C92 64 88 74 80 70C72 80 62 68 54 75C46 80 36 70 26 80Z\" fill=\"{}\"/>",
            fur.right
        ),
    }
}

fn skull(fur: &Fur, head: &Head) -> String {
    // A orelha pende felpuda ao lado da cara; em alerta, abre.
    let open = (head.ears * -2.0).clamp(-6.0, 10.0);
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 40 22)\"><path d=\"M45 19C34 11 23 17 18 29C14 38 15 45 11 51L17 52L15 59L22 58L23 64C32 61 35 50 36 41C37 32 41 27 45 19Z\" fill=\"{}\" {}/><path d=\"M20 34C18 41 18 46 17 50M27 33C25 42 25 49 23 55\" fill=\"none\" {} opacity=\".7\"/></g>",
            fur.left,
            outline(fur.contour),
            line(1.6, "#b9742a"),
        )
    };
    let paint = format!(
        "<path d=\"M70 34C80 32 88 40 88 50C82 58 70 56 67 48C65 42 66 36 70 34Z\" fill=\"{}\"/><ellipse cx=\"60\" cy=\"63\" rx=\"20\" ry=\"14\" fill=\"{}\"/>",
        fur.right, fur.belly,
    );
    let tuft = format!(
        "<path d=\"M50 21C48 13 53 9 57 13C57 6 65 5 65 12C70 10 73 15 70 21Z\" fill=\"{}\" {}/>",
        fur.base,
        outline(fur.contour),
    );
    tuft + &shape("face", FACE, fur, &head.turned(paint))
        + &head.turned(spark((60.0, 30.0), 9.0, "#c9812f") + &spark((60.0, 30.0), 7.0, GOLD))
        + &mirrored(&ear(open + head.sway * 3.0), &ear(open - head.sway * 3.0))
}

fn snout(fur: &Fur, head: &Head) -> String {
    let ink = fur.contour;
    let tongue = if head.mouth == Mouth::Smile && head.eyes != Eyes::Closed {
        format!(
            "<path d=\"M60.500 65.500h7v4.500q0 3.800-3.500 3.800t-3.500-3.800Z\" fill=\"#ef9088\" {}/>",
            line(1.6, ink)
        )
    } else {
        String::new()
    };
    format!(
        "{}{tongue}{}<path d=\"M52.500 54.500C52.500 51 56 50 60 50S67.500 51 67.500 54.500C67.500 58 63.500 60.500 60 60.500S52.500 58 52.500 54.500Z\" fill=\"{ink}\"/><ellipse cx=\"57.4\" cy=\"53\" rx=\"2\" ry=\"1.2\" fill=\"#fff\" opacity=\".75\"/>",
        blush(22.0, 57.0),
        mouth(head, 64.0, ink),
    )
}

/// O rabo: um facho largo que clareia por dentro, com a estrela na ponta.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let (path, tips) = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer => (
            swing(
                [
                    "M82 102C96 100 100 88 98 72",
                    "M82 102C98 101 105 89 104 72",
                    "M82 102C100 102 110 92 110 75",
                ],
                m,
            ),
            [(98.0, 66.0), (104.0, 66.0), (110.0, 69.0)],
        ),
        TailAt::Low => (
            swing(
                [
                    "M82 106C94 110 104 106 107 97",
                    "M82 106C96 111 106 108 110 99",
                    "M82 106C98 112 108 110 112 101",
                ],
                m,
            ),
            [(108.0, 92.0), (111.0, 94.0), (113.0, 96.0)],
        ),
        TailAt::Hanging => (
            swing(
                [
                    "M80 104C92 106 96 116 92 126",
                    "M80 104C96 104 102 114 100 126",
                    "M80 104C98 103 108 112 108 123",
                ],
                m,
            ),
            [(91.0, 132.0), (99.0, 132.0), (108.0, 129.0)],
        ),
        TailAt::Asleep => (
            "M112 98C108 110 92 110 76 108",
            [(70.0, 106.0), (70.0, 107.0), (70.0, 104.0)],
        ),
        TailAt::Walk if m.step < 2 => ("M36 72C22 70 16 60 17 46", [(17.0, 40.0); 3]),
        TailAt::Walk => ("M36 72C21 73 12 63 11 50", [(11.0, 44.0); 3]),
    };
    let tip = match m.tail {
        ..0 => tips[0],
        0 => tips[1],
        1.. => tips[2],
    };
    let glint = f32::from([0_u8, 1, 2, 3, 3, 2, 1, 1][usize::from(m.flair % 8)]);
    let halo = format!(
        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{GOLD}\" opacity=\".28\"/>",
        tip.0,
        tip.1,
        9.0 + glint
    );
    limb(path, fur.left, 13.0, fur.contour)
        + &format!(
            "<path d=\"{path}\" fill=\"none\" {}/><path d=\"{path}\" fill=\"none\" {}/>",
            line(8.4, "#ffc95e"),
            line(3.6, "#fff3c4"),
        )
        + &halo
        + &spark(tip, 12.0 + glint, "#c9812f")
        + &spark(tip, 10.0 + glint, GOLD)
        + &spark(tip, 3.4, "#ffffff")
}

/// Uma estrela cadente dá a volta nele, passando por trás e pela frente.
fn orbit(pose: PetPose, m: Moment) -> Aura {
    let flat = matches!(pose, PetPose::Sleep | PetPose::Nap | PetPose::Peek);
    if m.flair == 0 || flat {
        return Aura::default();
    }
    let place = |step: f32| {
        let turn = (step / 8.0).mul_add(std::f32::consts::TAU, 0.4);
        (
            52.0_f32.mul_add(turn.cos(), 60.0),
            15.0_f32.mul_add(turn.sin(), 74.0),
        )
    };
    let step = f32::from(m.flair);
    let mut art = String::new();
    for (back, r) in [(0.9, 1.6), (0.6, 2.4), (0.3, 3.2)] {
        let (x, y) = place(step - back);
        let _ = write!(
            art,
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r}\" fill=\"{GOLD}\" opacity=\".55\"/>"
        );
    }
    let (x, y) = place(step);
    art += &spark((x.round(), y.round()), 7.0, "#fff3c4");
    if y > 74.0 {
        Aura {
            front: art,
            ..Aura::default()
        }
    } else {
        Aura {
            behind: art,
            ..Aura::default()
        }
    }
}
