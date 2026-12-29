//! O panda: óculos e mangas escuras, e um bambu que ele vai mordendo.

use super::PetPose;
use super::cat;
use super::legs::Seat;
use super::parts::{
    Aura, Build, EyeSpot, Fur, Gait, Head, Part, Pattern, Stance, TailAt, blush, line, mirrored,
    mouth, outline, shape,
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
    scale: None,
    body: cat::BODY,
    loaf: cat::LOAF,
    stance: Stance {
        torso: cat::TORSO,
        head: (106.0, 49.0),
        turn: 5.0,
        legs: (45.0, 92.0),
        thick: 13.0,
        gait: Gait::Step,
    },
    seat: Seat::Plush,
    eyes: EyeSpot {
        apart: 14.5,
        y: 46.0,
        size: 0.95,
    },
    neck: Some((1.0, 1.05)),
    crown: 0.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: Some(DARK),
    aura: Some(bamboo),
};

const FACE: &str = "M60 20C80 20 93 31 93 47C93 63 80 75 60 75S27 63 27 47C27 31 40 20 60 20Z";

/// A faixa escura dos ombros.
fn marks(_: &Fur, part: Part) -> String {
    match part {
        Part::Face => String::new(),
        Part::Body => format!("<ellipse cx=\"60\" cy=\"63\" rx=\"36\" ry=\"14\" fill=\"{DARK}\"/>"),
        Part::Loaf => format!("<ellipse cx=\"56\" cy=\"74\" rx=\"17\" ry=\"40\" fill=\"{DARK}\"/>"),
        Part::Flank => {
            format!("<ellipse cx=\"92\" cy=\"76\" rx=\"13\" ry=\"30\" fill=\"{DARK}\"/>")
        }
    }
}

fn skull(fur: &Fur, head: &Head) -> String {
    let ear = |turn: f32| {
        format!(
            "<g transform=\"rotate({turn} 38 28)\"><circle cx=\"34\" cy=\"23\" r=\"9.6\" fill=\"{DARK}\" {}/><circle cx=\"34.6\" cy=\"24\" r=\"4.6\" fill=\"{}\"/></g>",
            outline(fur.contour),
            fur.ear,
        )
    };
    let patch = format!(
        "<ellipse cx=\"45\" cy=\"47\" rx=\"8.6\" ry=\"11\" fill=\"{DARK}\" transform=\"rotate(26 45 47)\"/>"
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
        blush(23.0, 59.0),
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

/// O bambu, seguro na pata de quem está sentado; sobe até a boca a cada mordida.
fn bamboo(pose: PetPose, m: Moment) -> Aura {
    if !matches!(pose, PetPose::Sit | PetPose::Look) {
        return Aura::default();
    }
    let bite = f32::from([0_u8, 2, 4, 5, 4, 5, 4, 2][usize::from(m.flair % 8)]);
    let stalk = "M96 114L101 64";
    let front = format!(
        "<g transform=\"translate({} {}) rotate({} 98 90)\"><path d=\"{stalk}\" fill=\"none\" {}/><path d=\"{stalk}\" fill=\"none\" {}/><path d=\"M96.4 99l4.6.5M98 82l4.6.5\" fill=\"none\" {}/><path d=\"M101 66C105 57 113 56 117 59C113 65 107 68 101 66ZM100 71C92 64 86 65 83 68C87 73 94 74 100 71Z\" fill=\"#86b85f\" {}/></g><ellipse cx=\"92\" cy=\"88\" rx=\"8\" ry=\"7.4\" fill=\"{DARK}\" {}/>",
        bite * -1.2,
        bite * -0.8,
        bite * -3.0,
        line(7.4, "#4d7a3c"),
        line(4.6, "#86b85f"),
        line(1.6, "#4d7a3c"),
        line(1.5, "#4d7a3c"),
        line(1.8, FUR.contour),
    );
    Aura {
        front,
        ..Aura::default()
    }
}
