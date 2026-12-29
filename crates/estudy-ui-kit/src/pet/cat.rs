//! O gato e as suas seis pelagens.

use super::legs::Seat;
use super::parts::{
    Build, EyeSpot, Fur, Gait, Head, INK, Part, Pattern, Stance, TailAt, blush, limb, line, mouth,
    outline, shape, swing,
};
use crate::pet_motion::Moment;

pub(super) const CALICO: Fur = Fur {
    base: "#fdf8ef",
    left: "#e8945a",
    right: "#4a3d36",
    belly: "#fffdf8",
    paw: "#fffdf8",
    ear: "#f4b6ac",
    contour: "#6a4c3e",
    iris: None,
    pattern: Pattern::Patches,
};
pub(super) const GINGER: Fur = Fur {
    base: "#f0ab66",
    left: "#d9863f",
    right: "#d9863f",
    belly: "#fde7c8",
    paw: "#fde7c8",
    ear: "#f7b9a6",
    contour: "#8a4f2a",
    iris: None,
    pattern: Pattern::Stripes,
};
pub(super) const TUXEDO: Fur = Fur {
    base: "#4b4450",
    left: "#4b4450",
    right: "#4b4450",
    belly: "#fbf6ee",
    paw: "#fbf6ee",
    ear: "#e59aa6",
    contour: "#2b2630",
    iris: Some("#f2cf63"),
    pattern: Pattern::Muzzle,
};
pub(super) const GRAY: Fur = Fur {
    base: "#b9b6bd",
    left: "#9b97a1",
    right: "#9b97a1",
    belly: "#eeecef",
    paw: "#eeecef",
    ear: "#f2b4b4",
    contour: "#625d6b",
    iris: None,
    pattern: Pattern::Stripes,
};
/// Todo preto, até as patas: o Nanquim tem peito, focinho e patas claros.
pub(super) const BLACK: Fur = Fur {
    base: "#35303c",
    left: "#35303c",
    right: "#35303c",
    belly: "#413b49",
    paw: "#413b49",
    ear: "#7d6a80",
    contour: "#665b75",
    iris: Some("#b7dc78"),
    pattern: Pattern::Plain,
};

/// Creme de pontas escuras: máscara, orelhas, patas e rabo.
pub(super) const SIAMESE: Fur = Fur {
    base: "#f4e8d6",
    left: "#6f5247",
    right: "#6f5247",
    belly: "#fdf6ea",
    paw: "#8a6a5c",
    ear: "#c99a90",
    contour: "#5b4036",
    iris: Some("#8fc6ee"),
    pattern: Pattern::Mask,
};

pub(super) const BUILD: Build = Build {
    scale: None,
    body: BODY,
    loaf: LOAF,
    stance: Stance {
        torso: TORSO,
        head: (109.0, 45.0),
        skull: 0.82,
        turn: 6.0,
        legs: (55.0, 94.0),
        hip: 76.0,
        thick: 9.0,
        hock: 4.0,
        tail: (12.0, -5.0),
        sock: None,
        gait: Gait::Step,
    },
    seat: Seat::Upright,
    eyes: EyeSpot {
        apart: 13.5,
        y: 47.0,
        size: 1.0,
    },
    neck: None,
    crown: 0.0,
    marks,
    skull,
    snout,
    tail,
    sleeve: None,
    over: None,
    outfit: None,
    aura: None,
};

const FACE: &str = "M60 19C81 19 93 31 93 47C93 63 80 73 60 73S27 63 27 47C27 31 39 19 60 19Z";
pub(super) const BODY: &str =
    "M60 58C40 58 31 80 31 96C31 109 41 112 60 112S89 109 89 96C89 80 80 58 60 58Z";
pub(super) const LOAF: &str =
    "M32 88C32 66 52 56 76 58C104 60 118 76 118 92C118 108 102 112 74 112S32 108 32 88Z";
/// De quatro patas: esguio, com o dorso em arco leve e a barriga recolhida.
const TORSO: &str = "M46 77C43 64 51 57 63 57C74 57 82 60 92 57C104 54 111 62 109 73C107 84 98 88 89 86C80 84 71 80 62 84C53 88 48 85 46 77Z";

const TAIL: [&str; 3] = [
    "M82 104C98 108 104 92 94 82C89 76 89 69 94 66",
    "M82 104C101 108 111 93 101 82C96 76 98 70 104 68",
    "M82 104C102 108 116 96 108 84C104 77 107 71 113 70",
];
const CURIOUS_TAIL: [&str; 3] = [
    "M82 104C101 108 107 91 102 78",
    "M82 104C104 108 112 90 108 76",
    "M82 104C106 107 115 93 110 79",
];
const CHEER_TAIL: [&str; 3] = [
    "M82 102C98 100 103 83 95 68",
    "M82 102C102 100 108 82 100 66",
    "M82 102C104 101 113 84 106 68",
];
const LOW_TAIL: [&str; 3] = [
    "M82 106C96 112 107 104 104 95",
    "M82 106C98 112 110 106 108 98",
    "M82 106C100 111 113 108 113 101",
];
const HANGING_TAIL: [&str; 3] = [
    "M80 105C98 107 99 118 92 126C87 133 92 139 98 137",
    "M80 105C100 106 104 118 98 126C93 133 100 138 106 134",
    "M80 105C102 105 109 116 105 125C101 132 107 136 113 131",
];
const ASLEEP_TAIL: [&str; 3] = [
    "M112 100C104 112 80 112 58 109",
    "M112 100C104 112 80 112 58 107",
    "M112 100C104 111 80 110 58 103",
];

fn ears(fur: &Fur, tilt: f32) -> String {
    let ear = |fill: &str| {
        format!(
            "<path d=\"M31 38C28 22 29 9 35 8C41 7 50 17 56 22Z\" fill=\"{fill}\" {}/><path d=\"M35 31C34 22 34 15 37 15C40 15 45 20 48 23Z\" fill=\"{}\"/>",
            outline(fur.contour),
            fur.ear,
        )
    };
    format!(
        "<g transform=\"rotate({} 40 30)\">{}</g><g transform=\"rotate({tilt} 80 30)\"><g transform=\"translate(120 0) scale(-1 1)\">{}</g></g>",
        -tilt,
        ear(fur.left),
        ear(fur.right),
    )
}

fn marks(fur: &Fur, part: Part) -> String {
    match (fur.pattern, part) {
        (Pattern::Patches, Part::Face) => format!(
            "<path d=\"M20 12H58C57 24 50 37 40 41C34 43 28 42 20 44Z\" fill=\"{}\"/><path d=\"M100 12H66C68 25 76 36 86 37C92 38 96 36 100 36Z\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        (Pattern::Stripes, Part::Face) => format!(
            "<path d=\"M52 19q1 7 2 12M60 18v14M68 19q-1 7-2 12M26 46q7 0 11 2M26 55q7-1 10 0M94 46q-7 0-11 2M94 55q-7-1-10 0\" fill=\"none\" {}/>",
            line(3.2, fur.left),
        ),
        (Pattern::Patches, Part::Body) => format!(
            "<ellipse cx=\"34\" cy=\"96\" rx=\"14\" ry=\"17\" fill=\"{}\"/><ellipse cx=\"88\" cy=\"84\" rx=\"13\" ry=\"15\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        (Pattern::Stripes, Part::Body) => format!(
            "<path d=\"M30 84q9 0 13 4M29 96q9 0 12 3M90 84q-9 0-13 4M91 96q-9 0-12 3\" fill=\"none\" {}/>",
            line(4.4, fur.left),
        ),
        (Pattern::Patches, Part::Loaf) => format!(
            "<ellipse cx=\"96\" cy=\"66\" rx=\"20\" ry=\"17\" fill=\"{}\"/><ellipse cx=\"66\" cy=\"56\" rx=\"13\" ry=\"12\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        (Pattern::Stripes, Part::Loaf) => format!(
            "<path d=\"M70 58q2 10 0 16M84 59q2 10 0 17M98 65q0 9-3 15\" fill=\"none\" {}/>",
            line(4.6, fur.left),
        ),
        (Pattern::Patches, Part::Flank) => format!(
            "<ellipse cx=\"48\" cy=\"66\" rx=\"17\" ry=\"14\" fill=\"{}\"/><ellipse cx=\"84\" cy=\"60\" rx=\"12\" ry=\"9\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        (Pattern::Stripes, Part::Flank) => format!(
            "<path d=\"M48 58q3 9 0 15M62 57q3 9 0 16M76 57q3 9 0 14\" fill=\"none\" {}/>",
            line(4.4, fur.left),
        ),
        (Pattern::Muzzle, Part::Face) => format!(
            "<path d=\"M60 49C53 54 45 60 45 67C45 75 75 75 75 67C75 60 67 54 60 49Z\" fill=\"{}\"/>",
            fur.belly,
        ),
        (Pattern::Mask, Part::Face) => format!(
            "<ellipse cx=\"60\" cy=\"54\" rx=\"27\" ry=\"20\" fill=\"{0}\" opacity=\".45\"/><ellipse cx=\"60\" cy=\"55\" rx=\"23.5\" ry=\"17\" fill=\"{0}\"/>",
            fur.left,
        ),
        (Pattern::Plain | Pattern::Muzzle | Pattern::Mask, _) => String::new(),
    }
}

fn skull(fur: &Fur, head: &Head) -> String {
    ears(fur, head.ears) + &shape("face", FACE, fur, &head.turned(marks(fur, Part::Face)))
}

fn snout(fur: &Fur, head: &Head) -> String {
    let ink = if fur.pattern == Pattern::Muzzle {
        INK
    } else {
        fur.ink()
    };
    let whiskers = if fur.iris.is_some() {
        "#cfc6d2"
    } else {
        "#9a857a"
    };
    format!(
        "{}<path d=\"M56.4 53.5h7.2q-1.2 3.6-3.6 3.8-2.4-.2-3.6-3.8Z\" fill=\"#d5736f\" {}/>{}<path d=\"M37 56l-15-2M37 61l-14 3M83 56l15-2M83 61l14 3\" fill=\"none\" {}/>",
        blush(21.5, 56.0),
        line(1.4, INK),
        mouth(head, 59.5, ink),
        line(1.4, whiskers),
    )
}

fn tail(fur: &Fur, at: TailAt, m: Moment) -> String {
    let path = match at {
        TailAt::Rest => swing(TAIL, m),
        TailAt::Curious => swing(CURIOUS_TAIL, m),
        TailAt::Cheer => swing(CHEER_TAIL, m),
        TailAt::Low => swing(LOW_TAIL, m),
        TailAt::Hanging => swing(HANGING_TAIL, m),
        TailAt::Asleep => swing(ASLEEP_TAIL, m),
        TailAt::Walk if m.step < 2 => "M37 74C22 74 14 60 22 46C24 42 22 37 18 36",
        TailAt::Walk => "M37 74C20 76 9 64 16 49C18 45 16 40 12 40",
    };
    limb(path, fur.right, 9.5, fur.contour)
}
