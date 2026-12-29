//! As patas de cada tipo de bicho: sentado, pendurado na beirada e de sola à mostra.

use std::fmt::Write as _;

use super::parts::{EDGE, Pet, limb, line};

/// Como o bicho se senta.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Seat {
    /// Patas da frente retas, com a coxa e o pé de trás dos lados.
    Upright,
    /// Sentado de bumbum no chão, com as solas viradas para a frente.
    Plush,
    /// Pés compridos no chão e mãos pequenas junto ao peito.
    LongFeet,
    /// Dois pés com membrana; as asas fazem de mãos.
    Webbed,
}

/// Meia distância entre as patas da frente e entre as de trás.
const FORE: f32 = 8.6;
const HIND: f32 = 23.5;

/// O mesmo desenho dos dois lados do eixo do corpo.
fn pair(left: &str) -> String {
    format!("{left}<g transform=\"translate(120 0) scale(-1 1)\">{left}</g>")
}

/// Riscos dos dedos na ponta da pata.
fn toes(x: f32, y: f32, long: f32, color: &str) -> String {
    format!(
        "<path d=\"M{} {y}v{long}M{} {y}v{long}\" fill=\"none\" {} opacity=\".6\"/>",
        x - 2.7,
        x + 2.7,
        line(1.4, color),
    )
}

/// Pata da frente inteira: sai do peito e abre no pé.
fn foreleg(pet: &Pet) -> String {
    let (fur, x) = (&pet.fur, 60.0 - FORE);
    let half = pet.build.stance.thick / 2.0 - 0.4;
    let side = format!(
        "M{} 87Q{} 97 {} 105M{} 90Q{} 98 {} 104",
        x - half,
        x - half,
        x - half - 1.2,
        x + half,
        x + half,
        x + half + 0.6,
    );
    format!(
        "<path d=\"M{} 106Q{} 96 {} 86Q{x} 77 {} 86Q{} 96 {} 106Z\" fill=\"{}\"/><path d=\"{side}\" fill=\"none\" {}/><path d=\"M{} 107C{} 101 {} 100.500 {x} 100.500S{} 101 {} 107Q{} 112.500 {x} 112.500T{} 107Z\" fill=\"{}\" {}/>{}",
        x - half - 1.2,
        x - half,
        x - half,
        x + half,
        x + half,
        x + half + 1.0,
        pet.sleeve(),
        line(EDGE, fur.contour),
        x - 8.0,
        x - 8.0,
        x - 5.0,
        x + 7.6,
        x + 7.6,
        x + 7.6,
        x - 8.0,
        fur.paw,
        line(EDGE, fur.contour),
        toes(x, 107.2, 4.2, fur.contour),
    )
}

/// Coxa redonda e o pé de trás, que aparece de lado.
fn haunch(pet: &Pet) -> String {
    let (fur, x) = (&pet.fur, 60.0 - HIND);
    format!(
        "<path d=\"M{} 103C{} 88 {} 86 {} 99\" fill=\"none\" {} opacity=\".55\"/><path d=\"M{} 108C{} 102 {} 101 {x} 102.500S{} 107 {} 109Q{} 112.800 {x} 112.800T{} 108Z\" fill=\"{}\" {}/>",
        x - 1.0,
        x - 2.0,
        x + 10.0,
        x + 9.0,
        line(1.7, fur.contour),
        x - 10.0,
        x - 10.0,
        x - 5.0,
        x + 9.0,
        x + 9.0,
        x + 6.0,
        x - 10.0,
        fur.paw,
        line(EDGE, fur.contour),
    )
}

/// Sola virada para a frente, com a almofada e os dedos.
fn sole(pet: &Pet, (x, y): (f32, f32), (rx, ry): (f32, f32), turn: f32) -> String {
    let fur = &pet.fur;
    let mut art = format!(
        "<g transform=\"translate({x} {y}) rotate({turn})\"><ellipse rx=\"{rx}\" ry=\"{ry}\" fill=\"{}\" {}/><g fill=\"{}\"><ellipse cy=\"{}\" rx=\"{}\" ry=\"{}\"/>",
        fur.paw,
        line(EDGE, fur.contour),
        fur.pad(),
        ry * 0.28,
        rx * 0.52,
        ry * 0.36,
    );
    for (side, up) in [(-0.52, 0.32), (0.0, 0.52), (0.52, 0.32)] {
        let _ = write!(
            art,
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
            rx * side,
            -ry * up,
            rx * 0.19,
        );
    }
    art + "</g></g>"
}

/// Pé de ave, com três dedos ligados pela membrana.
fn web(pet: &Pet, x: f32, y: f32) -> String {
    format!(
        "<path d=\"M{x} {}C{} {} {} {} {} {y}Q{} {} {} {}Q{x} {} {} {}Q{} {} {} {y}C{} {} {} {} {x} {}Z\" fill=\"{}\" {}/>",
        y - 8.0,
        x - 5.0,
        y - 8.0,
        x - 9.0,
        y - 4.0,
        x - 11.0,
        x - 7.0,
        y + 3.4,
        x - 3.6,
        y + 0.6,
        y + 4.4,
        x + 3.6,
        y + 0.6,
        x + 7.0,
        y + 3.4,
        x + 11.0,
        x + 9.0,
        y - 4.0,
        x + 5.0,
        y - 8.0,
        y - 8.0,
        pet.fur.paw,
        line(EDGE, pet.fur.contour),
    )
}

/// Pé de quem anda em duas patas.
pub(super) fn step_foot(pet: &Pet, x: f32, y: f32) -> String {
    if pet.build.seat == Seat::Webbed {
        web(pet, x, y)
    } else {
        pet.paw(x, y, (9.0, 6.0))
    }
}

/// As patas de quem está sentado, com as mãos livres ou não.
pub(super) fn seated(pet: &Pet) -> String {
    match pet.build.seat {
        Seat::Upright => pair(&(haunch(pet) + &foreleg(pet))),
        Seat::Plush => {
            let arm = limb(
                "M39 82C35 90 39 97 47 98",
                pet.sleeve(),
                pet.build.stance.thick - 1.0,
                pet.fur.contour,
            );
            soles(pet) + &pair(&(arm + &pet.paw(49.0, 98.0, (7.0, 6.2))))
        }
        Seat::LongFeet => soles(pet) + &pair(&pet.paw(53.0, 90.0, (5.4, 6.4))),
        Seat::Webbed => soles(pet),
    }
}

/// Só os pés de trás, para quem está com as mãos ocupadas.
pub(super) fn soles(pet: &Pet) -> String {
    match pet.build.seat {
        Seat::Upright => pair(&sole(pet, (41.0, 106.0), (8.4, 9.2), -16.0)),
        Seat::Plush => pair(&sole(pet, (38.0, 105.0), (9.8, 10.6), -20.0)),
        Seat::LongFeet => pair(&sole(pet, (43.0, 103.0), (8.0, 13.0), -20.0)),
        Seat::Webbed => web(pet, 47.0, 109.0) + &web(pet, 73.0, 109.0),
    }
}

/// Pernas que pendem da beirada, balançando `sway` para fora e para dentro.
pub(super) fn dangling(pet: &Pet, sway: f32) -> String {
    [(42.0, -1.0), (78.0, 1.0)]
        .into_iter()
        .fold(String::new(), |art, (x, side)| {
            let foot = x + side * sway;
            if pet.build.seat == Seat::Webbed {
                return art + &web(pet, foot + side * -4.0, 115.0);
            }
            let long = if pet.build.seat == Seat::LongFeet {
                9.0
            } else {
                7.2
            };
            art + &limb(
                &format!("M{x} 102Q{x} 110 {foot} 117"),
                pet.sleeve(),
                pet.build.stance.thick + 1.0,
                pet.fur.contour,
            ) + &sole(pet, (foot, 121.0), (8.6, long), 0.0)
        })
}

/// Mãos apoiadas na beirada, entre as pernas.
pub(super) fn resting(pet: &Pet) -> String {
    if pet.build.seat == Seat::Webbed {
        return String::new();
    }
    let arm = limb(
        "M45 80C43 90 47 98 53 103",
        pet.sleeve(),
        pet.build.stance.thick - 2.0,
        pet.fur.contour,
    );
    pair(&(arm + &pet.paw(54.0, 104.0, (6.0, 5.4))))
}

/// Braços soltos de quem anda em pé e não é ave.
pub(super) fn idle_arms(pet: &Pet, lean: f32) -> String {
    if pet.build.seat == Seat::Webbed {
        return String::new();
    }
    let arm = |swing: f32| {
        let hand = 96.0 - swing;
        limb(
            &format!("M41 80C35 85 32 90 {} {hand}", 31.0 - swing * 0.4),
            pet.sleeve(),
            pet.build.stance.thick - 1.0,
            pet.fur.contour,
        ) + &pet.paw(31.0 - swing * 0.4, hand, (6.2, 5.8))
    };
    format!(
        "{}<g transform=\"translate(120 0) scale(-1 1)\">{}</g>",
        arm(lean * 0.8),
        arm(lean * -0.8)
    )
}
