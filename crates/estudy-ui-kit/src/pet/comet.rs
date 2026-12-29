//! O Cometa: filhote viajante que flutua sobre a lua, de capa ao vento.

use std::fmt::Write as _;

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Part, Pattern, Stance, TailAt, blush, limb, line,
    mirrored, mouth, outline, shape, swing,
};
use crate::pet_motion::Moment;

const GOLD: &str = "#ffd76a";

pub(super) const FUR: Fur = Fur {
    base: "#fdfcf8",
    left: "#e0a566",
    right: "#7f93c6",
    belly: "#ffffff",
    paw: "#fdfcf8",
    ear: "#a9b9dc",
    contour: "#5a6480",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: "M50 76C48 65 55 60 65 60H92C104 58 111 65 109 77C107 88 98 92 89 90C80 87 74 84 66 87C56 90 51 85 50 76Z",
        head: (103.0, 45.0),
        skull: 0.86,
        turn: 5.0,
        legs: (60.0, 95.0),
        hip: 78.0,
        thick: 9.5,
        hock: 4.0,
        tail: (14.0, -4.0),
        sock: None,
        gait: Gait::Step,
    },
    seat: Seat::Tucked,
    eyes: EyeSpot {
        apart: 14.0,
        y: 44.0,
        size: 1.0,
    },
    neck: Some((3.0, 1.0)),
    crown: -1.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    over: Some(cape_in_the_wind),
    outfit: Some(collar),
    aura: Some(moon),
};

const CAPE: &str = "#34437c";
const HEM: &str = "#1f2a57";
const FACE: &str = "M60 17C80 17 91 28 91 44C91 52 87 56 84 63C80 73 72 77 60 77S40 73 36 63C33 56 29 52 29 44C29 28 40 17 60 17Z";

/// A mancha azul, que pega um olho e o lado do corpo.
fn marks(fur: &Fur, part: Part) -> String {
    let (x, y, rx, ry) = match part {
        Part::Face => (76.0, 42.0, 15.0, 16.0),
        Part::Body => (80.0, 84.0, 13.0, 11.0),
        Part::Loaf => (98.0, 72.0, 18.0, 15.0),
        Part::Flank => (52.0, 68.0, 14.0, 12.0),
    };
    format!(
        "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{}\"/>",
        fur.ear
    )
}

fn skull(fur: &Fur, head: &Head) -> String {
    // A orelha pende da testa, uma de cada cor; em alerta, abre para o lado.
    let open = (head.ears * -2.0).clamp(-6.0, 8.0);
    let ear = |turn: f32, fill: &str, edge: &str| {
        format!(
            "<g transform=\"rotate({turn} 42 22)\"><path d=\"M45 19C34 10 23 17 17 33C13 45 15 55 21 57C30 58 33 48 36 40C38 32 42 27 45 19Z\" fill=\"{fill}\" {}/></g>",
            outline(edge),
        )
    };
    let paint = marks(fur, Part::Face)
        + &format!(
            "<ellipse cx=\"60\" cy=\"66\" rx=\"16\" ry=\"11\" fill=\"{}\"/>",
            fur.belly
        );
    shape("face", FACE, fur, &head.turned(paint))
        + &mirrored(
            &ear(open + head.sway * 3.0, fur.left, "#7d5730"),
            &ear(open - head.sway * 3.0, fur.right, "#46557f"),
        )
}

fn snout(_: &Fur, head: &Head) -> String {
    const NOSE: &str = "#3c4560";
    format!(
        "{}<path d=\"M53 53.5C53 50.5 56 49.6 60 49.6S67 50.5 67 53.5C67 57 63 59.6 60 59.6S53 57 53 53.5Z\" fill=\"{NOSE}\"/><ellipse cx=\"57.6\" cy=\"52.4\" rx=\"1.9\" ry=\"1.1\" fill=\"#fff\" opacity=\".6\"/>{}",
        blush(20.0, 55.0),
        mouth(head, 63.0, NOSE),
    )
}

/// Estrela de cinco pontas arredondadas.
fn star((x, y): (f32, f32), r: f32, color: &str) -> String {
    let mut path = String::new();
    for step in 0..10_u8 {
        let turn =
            f32::from(step).mul_add(std::f32::consts::PI / 5.0, -std::f32::consts::FRAC_PI_2);
        let far = if step % 2 == 0 { r } else { r * 0.45 };
        let _ = write!(
            path,
            "{}{:.1} {:.1}",
            if step == 0 { 'M' } else { 'L' },
            x + far * turn.cos(),
            y + far * turn.sin()
        );
    }
    format!(
        "<path d=\"{path}Z\" fill=\"{color}\" {}/>",
        line(r * 0.18, color)
    )
}

/// O colarinho da capa, preso por uma estrela.
fn collar() -> String {
    format!(
        "<path d=\"M40 72C50 80 70 80 80 72L79 80C68 86 52 86 41 80Z\" fill=\"{CAPE}\" {}/>{}",
        outline(HEM),
        star((60.0, 82.0), 5.5, GOLD),
    )
}

/// Sentado, a capa sai por trás do ombro, ao lado do rabo.
fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let path = match at {
        TailAt::Rest | TailAt::Curious | TailAt::Cheer | TailAt::Low => swing(
            [
                "M82 98C92 97 97 89 96 78",
                "M82 98C94 96 100 88 100 77",
                "M82 98C96 97 104 90 105 79",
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
        TailAt::Asleep => "M112 98C108 109 98 109 86 107",
        TailAt::Walk if m.step < 2 => "M36 72C25 69 20 60 23 48",
        TailAt::Walk => "M36 72C23 71 15 63 16 51",
    };
    let cape = if matches!(at, TailAt::Asleep | TailAt::Walk) {
        String::new()
    } else {
        let wave = f32::from([0_i8, 2, 4, 2, 0, -2, -3, -2][usize::from(m.flair % 8)]) * 1.6;
        format!(
            "<g transform=\"rotate({wave} 46 68)\"><path d=\"M44 66C26 72 10 86 2 100C14 98 20 102 24 108C34 100 44 98 54 98Z\" fill=\"{CAPE}\" {}/>{}{}{}</g>",
            outline(HEM),
            star((20.0, 95.0), 2.6, "#ffe59a"),
            star((33.0, 85.0), 2.0, "#ffe59a"),
            star((36.0, 96.0), 1.5, "#ffffff"),
        )
    };
    cape + &limb(path, fur.base, 8.0, fur.contour)
}

/// Andando, a capa voa por cima do dorso; deitado, ela o cobre.
fn cape_in_the_wind(_: &Fur, at: TailAt, m: Moment) -> String {
    if matches!(at, TailAt::Asleep) {
        // Dormindo, ela vira cobertor.
        return format!(
            "<path d=\"M62 66C78 53 108 58 118 82C122 92 121 102 116 109C111 103 105 107 100 101C94 105 88 99 82 101C76 94 68 88 60 84Z\" fill=\"{CAPE}\" {}/>{}{}{}",
            outline(HEM),
            star((88.0, 72.0), 2.6, "#ffe59a"),
            star((105.0, 86.0), 2.2, "#ffe59a"),
            star((88.0, 89.0), 1.5, "#ffffff"),
        );
    }
    if !matches!(at, TailAt::Walk) {
        return String::new();
    }
    let lift = if m.step % 2 == 1 { -4.0 } else { 0.0 };
    format!(
        "<path d=\"M97 57C80 {} 58 {} 34 {}C40 {} 39 {} 35 {}C48 {} 58 {} 66 {}C78 82 90 78 100 72Z\" fill=\"{CAPE}\" {}/>{}{}{}",
        50.0 + lift,
        46.0 + lift,
        52.0 + lift * 1.6,
        58.0 + lift,
        64.0 + lift,
        71.0 + lift,
        70.0 + lift,
        74.0 + lift,
        81.0 + lift * 0.4,
        outline(HEM),
        star((50.0, 61.0 + lift), 2.6, "#ffe59a"),
        star((68.0, 66.0 + lift), 2.2, "#ffe59a"),
        star((82.0, 64.0), 1.5, "#ffffff"),
    )
}

/// A lua em que ele se senta, as estrelas em volta e a cadente, que cruza o céu.
fn moon(pose: PetPose, m: Moment) -> Aura {
    if !matches!(
        pose,
        PetPose::Sit | PetPose::Look | PetPose::Yawn | PetPose::Cheer | PetPose::Read
    ) {
        return Aura::default();
    }
    let step = usize::from(m.flair % 8);
    let twinkle = |lag: usize| [1.0, 0.8, 0.5, 0.35, 0.5, 0.8, 1.0, 1.0][(step + lag) % 8];
    let mut behind = String::from(
        "<path d=\"M14 88C16 116 44 130 72 122C92 116 106 102 108 86C92 100 66 104 46 100C32 97 21 94 14 88Z\" fill=\"#f7dc8a\" stroke=\"#b98f3a\" stroke-width=\"1.9\" stroke-linejoin=\"round\"/><g fill=\"#e6c263\"><ellipse cx=\"52\" cy=\"115\" rx=\"4\" ry=\"2.6\"/><ellipse cx=\"76\" cy=\"113\" rx=\"3\" ry=\"2\"/><ellipse cx=\"32\" cy=\"106\" rx=\"2.6\" ry=\"1.8\"/></g>",
    );
    for (at, r, lag) in [
        ((8.0, 34.0), 3.4, 0),
        ((106.0, 22.0), 2.8, 3),
        ((112.0, 58.0), 2.2, 5),
    ] {
        let _ = write!(
            behind,
            "<g opacity=\"{}\">{}</g>",
            twinkle(lag),
            star(at, r, GOLD)
        );
    }
    if m.flair > 0 {
        let far = f32::from(m.flair) * 15.0;
        let (x, y) = (far - 4.0, far.mul_add(0.24, 2.0));
        let _ = write!(
            behind,
            "<path d=\"M{} {}L{x} {y}\" fill=\"none\" {} opacity=\".85\"/>{}",
            x - 20.0,
            y - 7.0,
            line(2.4, "#ffe9ad"),
            star((x, y), 4.0, GOLD),
        );
    }
    // Sobe e desce devagar, com a lua junto.
    let float = [0.0, 0.6, 1.4, 2.0, 2.2, 1.8, 1.0, 0.4][step];
    Aura {
        behind,
        place: Some(format!("translate(9 {}) scale(.89)", 5.0 - float)),
        ..Aura::default()
    }
}
