//! A Nébula: bicho do espaço de três olhos, com um pedaço de céu na barriga e um planeta em volta.

use std::fmt::Write as _;

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Eyes, Fur, Gait, Head, Mouth, Part, Pattern, Stance, TailAt, blush, limb,
    line, mirrored, mouth, outline, shape, spark, swing,
};
use crate::pet_motion::Moment;

const GLOW: &str = "#fff2b0";

pub(super) const FUR: Fur = Fur {
    base: "#8f82e6",
    left: "#8f82e6",
    right: "#8f82e6",
    belly: "#2a2460",
    paw: "#c3baf7",
    ear: "#f2b8d8",
    contour: "#41357e",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.9),
    body: cat::BODY,
    loaf: cat::LOAF,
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
        gait: Gait::Hover,
    },
    seat: Seat::Tucked,
    eyes: EyeSpot {
        apart: 16.0,
        y: 46.0,
        size: 1.6,
    },
    neck: Some((3.0, 1.0)),
    crown: -1.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    over: Some(sky),
    outfit: None,
    aura: Some(planet),
};

/// O anel do planeta.
const RING: &str = "#f2b8d8";
const FACE: &str = "M60 17C80 17 91 28 91 44C91 52 87 56 84 63C80 73 72 77 60 77S40 73 36 63C33 56 29 52 29 44C29 28 40 17 60 17Z";

/// O céu da barriga e as pintas acesas.
fn marks(_: &Fur, part: Part) -> String {
    let dots: &[(f32, f32, f32, &str)] = match part {
        Part::Face => &[
            (44.0, 25.0, 1.7, GLOW),
            (51.0, 21.0, 1.7, GLOW),
            (76.0, 25.0, 1.7, GLOW),
        ],
        Part::Body | Part::Flank => &[],
        Part::Loaf => &[
            (76.0, 66.0, 2.0, GLOW),
            (90.0, 70.0, 2.6, GLOW),
            (103.0, 80.0, 2.0, GLOW),
            (92.0, 84.0, 1.5, "#f2b8d8"),
        ],
    };
    dots.iter()
        .fold(String::new(), |mut art, (x, y, r, color)| {
            let _ = write!(
                art,
                "<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"{color}\"/>"
            );
            art
        })
}

fn skull(fur: &Fur, head: &Head) -> String {
    let flap = f32::from([0_i8, 2, 4, 2, 0, -2, -3, -2][usize::from(head.flair % 8)]) * 1.4;
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 40 30)\"><path d=\"M42 26C28 6 12 0 4 8C-2 20 6 38 20 44C30 47 38 42 42 26Z\" fill=\"{}\" {}/><path d=\"M36 28C26 15 15 10 9 14C6 22 12 32 22 36C29 38 34 36 36 28Z\" fill=\"{}\"/><circle cx=\"6\" cy=\"9\" r=\"6.5\" fill=\"{GLOW}\" opacity=\".3\"/><circle cx=\"6\" cy=\"9\" r=\"3.6\" fill=\"{GLOW}\"/></g>",
            fur.base,
            outline(fur.contour),
            fur.ear,
        )
    };
    let rest = head.ears * -1.4;
    let paint = format!(
        "<ellipse cx=\"60\" cy=\"62\" rx=\"24\" ry=\"15\" fill=\"{}\"/><ellipse cx=\"60\" cy=\"20\" rx=\"7\" ry=\"5\" fill=\"#6a5cc4\"/>",
        fur.paw
    );
    mirrored(
        &ear(rest + flap + head.sway * 6.0),
        &ear(rest + flap - head.sway * 6.0),
    ) + &shape(
        "face",
        FACE,
        fur,
        &(head.turned(paint) + &marks(fur, Part::Face)),
    )
}

/// O terceiro olho, o segundo brilho dos outros dois e o sorriso com um dentinho.
fn snout(fur: &Fur, head: &Head) -> String {
    let ink = fur.contour;
    let (dx, dy) = head.gaze;
    let third = match head.eyes {
        Eyes::Open => format!(
            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"4.2\" ry=\"4.8\" fill=\"#2a1e19\"/><g fill=\"#fff\"><circle cx=\"{}\" cy=\"{}\" r=\"1.5\"/><circle cx=\"{}\" cy=\"{sy}\" r=\"1.3\"/><circle cx=\"{}\" cy=\"{sy}\" r=\"1.3\"/></g>",
            dx.mul_add(0.6, 60.0),
            dy.mul_add(0.6, 31.0),
            dx.mul_add(0.6, 61.3),
            dy.mul_add(0.6, 29.0),
            42.0 + dx,
            74.0 + dx,
            sy = 49.5 + dy,
        ),
        Eyes::Happy => format!(
            "<path d=\"M56 32.5q4-5 8 0\" fill=\"none\" {}/>",
            line(2.4, ink)
        ),
        Eyes::Closed | Eyes::Half => {
            format!(
                "<path d=\"M56 31q4 3.6 8 0\" fill=\"none\" {}/>",
                line(2.2, ink)
            )
        }
    };
    let grin = if head.mouth == Mouth::Smile {
        format!(
            "<path d=\"M50 60Q60 69 70 60\" fill=\"none\" {}/><path d=\"M55.5 63.6l1.7 3 2-2.2\" fill=\"#fff\" {}/>",
            line(2.0, ink),
            line(1.2, ink),
        )
    } else {
        mouth(head, 60.0, ink)
    };
    format!(
        "{third}{}<ellipse cx=\"60\" cy=\"55\" rx=\"2.6\" ry=\"1.7\" fill=\"{ink}\"/>{grin}",
        blush(24.0, 58.0)
    )
}

/// Rabo que termina enrolado.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let path = match at {
        TailAt::Asleep => "M112 98C108 110 94 110 80 108",
        TailAt::Hanging => swing(
            [
                "M80 102C94 106 98 118 90 126C84 131 80 124 86 121",
                "M80 102C98 104 104 117 97 126C91 131 87 124 92 120",
                "M80 102C100 102 110 114 104 124C98 130 93 123 98 119",
            ],
            m,
        ),
        _ => swing(
            [
                "M82 102C95 103 103 95 100 83C98 77 91 80 93 86",
                "M82 102C98 104 108 96 106 84C104 78 97 80 99 86",
                "M82 102C100 105 112 98 111 86C109 79 102 81 104 87",
            ],
            m,
        ),
    };
    limb(path, fur.base, 7.0, fur.contour)
}

/// As estrelas do céu da barriga, que piscam em revezamento.
fn sky(_: &Fur, at: TailAt, m: Moment) -> String {
    if matches!(at, TailAt::Asleep) {
        // Deitada, o anel repousa em volta das costas, com o planeta parado nele.
        return format!(
            "<path d=\"M58 78A36 11 0 0 0 128 82\" fill=\"none\" {}/>{}{}{}",
            line(3.4, RING),
            orb((107.0, 91.0)),
            spark((82.0, 107.0), 2.2, "#fff6c8"),
            spark((68.0, 106.0), 1.8, "#ffffff"),
        );
    }
    let glow =
        |lag: u8| [1.0, 0.8, 0.5, 0.35, 0.5, 0.8, 1.0, 1.0][usize::from((m.flair + lag) % 8)];
    [
        ((54.0, 90.0), 2.6, "#fff6c8", 0),
        ((66.0, 86.0), 2.0, "#ffffff", 3),
        ((63.0, 99.0), 2.8, "#f2b8d8", 5),
    ]
    .into_iter()
    .fold(String::new(), |mut art, (at, r, color, lag)| {
        let _ = write!(
            art,
            "<g opacity=\"{}\">{}</g>",
            glow(lag),
            spark(at, r, color)
        );
        art
    })
}

fn orb((x, y): (f32, f32)) -> String {
    format!(
        "<g transform=\"translate({x:.1} {y:.1})\"><circle r=\"6\" fill=\"#f0a05a\" {}/><path d=\"M-5 -1.5q5 2.5 10 0\" fill=\"none\" {}/></g>",
        line(1.6, "#99561f"),
        line(1.6, "#fbd6a4"),
    )
}

/// O anel e o planeta que gira nele: some por trás e volta pela frente.
fn planet(pose: PetPose, m: Moment) -> Aura {
    if matches!(pose, PetPose::Sleep | PetPose::Nap) {
        return Aura {
            behind: format!(
                "<path d=\"M58 78A36 11 0 0 1 128 82\" fill=\"none\" {}/>",
                line(3.4, RING)
            ),
            ..Aura::default()
        };
    }
    if matches!(pose, PetPose::Peek | PetPose::Read) {
        return Aura::default();
    }
    let ring = |sweep: u8| {
        format!(
            "<path d=\"M6 74A54 15 0 0 {sweep} 114 74\" fill=\"none\" {}/>",
            line(3.4, RING)
        )
    };
    let turn = (f32::from(m.flair) / 8.0).mul_add(std::f32::consts::TAU, 2.8);
    let (x, y) = (
        54.0_f32.mul_add(turn.cos(), 60.0),
        15.0_f32.mul_add(turn.sin(), 74.0),
    );
    let orb = orb((x, y));
    let (mut behind, mut front) = (ring(1), ring(0));
    if turn.sin() > 0.0 {
        front += &orb;
    } else {
        behind += &orb;
    }
    if pose == PetPose::Walk {
        // Acompanha o corpo, que vai à frente do centro do quadro.
        let ahead = |art: String| format!("<g transform=\"translate(13 -6)\">{art}</g>");
        (behind, front) = (ahead(behind), ahead(front));
    }
    Aura {
        behind,
        front,
        ..Aura::default()
    }
}
