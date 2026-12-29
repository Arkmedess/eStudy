//! O panda: óculos e mangas escuras, e um bambu que ele vai mordendo.

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Part, Pattern, Stance, TailAt, blush, limb, line,
    mirrored, mouth, outline, shape,
};
use crate::pet_motion::Moment;

const DARK: &str = "#45444f";

pub(super) const FUR: Fur = Fur {
    base: "#fbf8f1",
    left: "#45444f",
    right: "#45444f",
    belly: "#fffdf8",
    paw: "#45444f",
    ear: "#6a6874",
    contour: "#3a3a42",
    iris: None,
    pattern: Pattern::Plain,
};

pub(super) const BUILD: Build = Build {
    scale: Some(0.96),
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: "M36 76C34 58 48 48 68 48C88 47 104 53 109 66C113 80 106 95 90 95C76 95 66 96 54 95C42 94 37 88 36 76Z",
        head: (110.0, 56.0),
        skull: 0.82,
        turn: 5.0,
        legs: (51.0, 94.0),
        hip: 80.0,
        thick: 16.0,
        hock: 0.0,
        tail: (8.0, -7.0),
        sock: None,
        gait: Gait::Step,
    },
    seat: Seat::Tucked,
    eyes: EyeSpot {
        apart: 14.0,
        y: 45.0,
        size: 0.98,
    },
    neck: Some((1.0, 1.05)),
    crown: 0.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: Some(DARK),
    over: Some(hind_paw),
    outfit: None,
    aura: Some(bamboo),
};

const FACE: &str = "M60 17C80 17 91 28 91 44C91 52 87 56 84 63C80 73 72 77 60 77S40 73 36 63C33 56 29 52 29 44C29 28 40 17 60 17Z";

/// A faixa escura dos ombros.
fn marks(_: &Fur, part: Part) -> String {
    match part {
        Part::Face => String::new(),
        Part::Body => format!("<ellipse cx=\"60\" cy=\"62\" rx=\"34\" ry=\"13\" fill=\"{DARK}\"/>"),
        Part::Loaf => format!("<ellipse cx=\"56\" cy=\"74\" rx=\"17\" ry=\"40\" fill=\"{DARK}\"/>"),
        Part::Flank => {
            format!("<ellipse cx=\"92\" cy=\"76\" rx=\"13\" ry=\"30\" fill=\"{DARK}\"/>")
        }
    }
}

fn skull(fur: &Fur, head: &Head) -> String {
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 38 28)\"><circle cx=\"34\" cy=\"23\" r=\"10.2\" fill=\"{DARK}\" {}/><circle cx=\"34.6\" cy=\"24\" r=\"4.6\" fill=\"{}\"/></g>",
            outline(fur.contour),
            fur.ear,
        )
    };
    let patch = format!(
        "<ellipse cx=\"45\" cy=\"46\" rx=\"9\" ry=\"11.5\" fill=\"{DARK}\" transform=\"rotate(24 45 45)\"/>"
    );
    let rest = -head.ears;
    mirrored(&ear(rest + head.sway * 8.0), &ear(rest - head.sway * 8.0))
        + &shape("face", FACE, fur, &head.turned(mirrored(&patch, &patch)))
}

fn snout(fur: &Fur, head: &Head) -> String {
    // Mastigando, o queixo sobe e desce.
    let chew = if head.flair % 2 == 1 { 1.8 } else { 0.0 };
    format!(
        "{}<path d=\"M55.4 55.5q4.6-2.4 9.2 0q-.6 4.2-4.6 4.8q-4-.6-4.6-4.8Z\" fill=\"{}\"/>{}",
        blush(22.0, 59.0),
        fur.contour,
        mouth(head, 62.5 + chew, fur.ink()),
    )
}

fn tail(fur: &Fur, at: TailAt, _: Moment) -> String {
    let (x, y) = match at {
        TailAt::Asleep => (114.0, 96.0),
        TailAt::Walk => (30.0, 78.0),
        TailAt::Hanging => (90.0, 102.0),
        _ => (90.0, 103.0),
    };
    format!(
        "<circle cx=\"{x}\" cy=\"{y}\" r=\"6.5\" fill=\"{}\" {}/>",
        fur.belly,
        line(1.8, fur.contour),
    )
}

/// Dormindo, a pata de trás aparece embaixo do corpo.
fn hind_paw(fur: &Fur, at: TailAt, _: Moment) -> String {
    if !matches!(at, TailAt::Asleep) {
        return String::new();
    }
    format!(
        "<ellipse cx=\"98\" cy=\"107\" rx=\"13\" ry=\"6\" fill=\"{DARK}\" {}/>",
        line(1.8, fur.contour)
    )
}

/// O bambu, seguro na pata de quem está sentado; sobe até a boca a cada mordida.
fn bamboo(pose: PetPose, m: Moment) -> Aura {
    if !matches!(pose, PetPose::Sit | PetPose::Look) {
        return Aura::default();
    }
    let bite = f32::from([0_u8, 2, 4, 5, 4, 5, 4, 2][usize::from(m.flair % 8)]);
    let stalk = "M92.6 113L99 62";
    // Os braços: um descansa na barriga, o outro segura.
    let arms = limb("M42 81C37 86 38 94 45 96", DARK, 10.0, FUR.contour)
        + &limb("M78 81C82 82 85 84 86 87", DARK, 10.0, FUR.contour);
    let front = format!(
        "{arms}<g transform=\"translate({} {}) rotate({} 98 90)\"><path d=\"{stalk}\" fill=\"none\" {}/><path d=\"{stalk}\" fill=\"none\" {}/><path d=\"M94.6 98l5 .6M96.7 81l5 .6\" fill=\"none\" {}/><path d=\"M99 64C104 54 113 53 117 56C112 62 106 66 99 64ZM98 68C90 60 84 60 81 63C85 69 92 71 98 68Z\" fill=\"#86b85f\" {}/></g><ellipse cx=\"86\" cy=\"86\" rx=\"8\" ry=\"9.5\" fill=\"{DARK}\" {}/>",
        bite * -1.2,
        bite * -0.8,
        bite * -3.0,
        line(7.0, "#4d7a3c"),
        line(4.4, "#86b85f"),
        line(1.6, "#4d7a3c"),
        line(1.5, "#4d7a3c"),
        line(1.8, FUR.contour),
    );
    Aura {
        front,
        ..Aura::default()
    }
}
