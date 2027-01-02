//! Retrato das plantas comuns: cada uma com a paisagem de onde ela vem.

use std::fmt::Write as _;

use estudy_domain::{Species, Stage};

use crate::garden::GardenLight;
use crate::plants::{Pen, at, mix};
use crate::scene::covered_corners;

/// O que há no horizonte.
#[derive(Clone, Copy)]
enum Far {
    Hills,
    /// Lavoura em faixas, nesta cor.
    Rows(&'static str),
    Dunes,
    Peaks,
}

/// Paisagem de uma espécie.
struct Land {
    sky: [&'static str; 2],
    hill: &'static str,
    ground: &'static str,
    /// Florzinhas da frente.
    speck: &'static str,
    far: Far,
}

const fn land(species: Species) -> Land {
    let (sky, hill, ground, speck, far) = match species {
        Species::Daisy => (
            ["#a9dcf0", "#fdf3d3"],
            "#cfe2ac",
            "#a3c987",
            "#fffaf0",
            Far::Hills,
        ),
        Species::Echeveria => (
            ["#f8d3b8", "#fdf0df"],
            "#e6c9a4",
            "#d3ac82",
            "#f3b3a6",
            Far::Dunes,
        ),
        Species::Tulip => (
            ["#bfe3f2", "#fff0e2"],
            "#c9dfae",
            "#9fc98c",
            "#f0b48f",
            Far::Rows("#ee9f8c"),
        ),
        Species::Lavender => (
            ["#dccdf0", "#ffeadb"],
            "#cbc3dc",
            "#a9bd92",
            "#c4b3e4",
            Far::Rows("#a892d0"),
        ),
        Species::Sunflower => (
            ["#8fd0ee", "#fff4cf"],
            "#dcd993",
            "#a5c376",
            "#f7cd63",
            Far::Rows("#f3c552"),
        ),
        Species::Hydrangea => (
            ["#bcd6f2", "#f1f4fb"],
            "#bdd6c0",
            "#8fbb8b",
            "#b7c9ec",
            Far::Hills,
        ),
        Species::Rose => (
            ["#f7c9cf", "#fff1e6"],
            "#d9d6ac",
            "#a5c48a",
            "#eba39b",
            Far::Hills,
        ),
        Species::Cactus => (
            ["#f9b98b", "#fdebc2"],
            "#eab98a",
            "#dca06e",
            "#f7cd63",
            Far::Dunes,
        ),
        Species::Pine => (
            ["#b9d9ea", "#f3f7f4"],
            "#a9c5b8",
            "#8fb393",
            "#fdf8ea",
            Far::Peaks,
        ),
        Species::Ipe => (
            ["#7fc8ea", "#fdf3cc"],
            "#d3dc9c",
            "#b2c77e",
            "#f9dc7a",
            Far::Hills,
        ),
        Species::Cherry => (
            ["#c9dcf5", "#ffe6e6"],
            "#c3d3c0",
            "#a9cb9a",
            "#fbdcd9",
            Far::Peaks,
        ),
        Species::Lemon => (
            ["#a6e0dc", "#fdf9d2"],
            "#bcdca0",
            "#93c27c",
            "#f3e08a",
            Far::Hills,
        ),
        _ => (
            ["#bfe3cf", "#f8f4d8"],
            "#b4d3a0",
            "#8cba7c",
            "#fdf8ea",
            Far::Hills,
        ),
    };
    Land {
        sky,
        hill,
        ground,
        speck,
        far,
    }
}

/// Aproxima as plantas baixas, que sumiriam no quadro das árvores.
const fn closer(species: Species, stage: Stage) -> f32 {
    match (stage, species) {
        (Stage::Sprout, _) => 2.0,
        (_, Species::Echeveria) => 1.42,
        (_, Species::Hydrangea | Species::Rose) => 1.36,
        (_, Species::Daisy | Species::Tulip | Species::Lavender | Species::Cactus) => 1.2,
        _ => 1.0,
    }
}

/// Retrato de uma planta ocupando `w` por `h`.
#[must_use]
pub fn portrait(
    light: GardenLight,
    (species, stage): (Species, Stage),
    (w, h): (f32, f32),
    corners: (f32, &str),
) -> String {
    let land = land(species);
    let scale = (h * 0.0064).min(w * 0.0092) * closer(species, stage);
    // No quadro comprido a planta sobe, e o gramado da frente ganha flores.
    let foot = (h * 0.87).min(h * 0.5 + 62.0 * (h * 0.0064).min(w * 0.0092) + h * 0.05);
    let line = foot - h.min(w * 1.3) * 0.13;
    let mut pen = Pen::default();
    let _ = write!(
        pen.0,
        "<rect width=\"{w}\" height=\"{h}\" fill=\"url(#land)\"/>"
    );
    // De um lado o sol, do outro uma nuvem; os vizinhos de prateleira alternam.
    let side = if (species as u8).is_multiple_of(2) {
        0.8
    } else {
        0.2
    };
    let high = (line * 0.28).min(w * 0.3);
    sun(&mut pen, (w * side, high), w.min(h) * 0.07);
    cloud(&mut pen, (w * (1.0 - side), high * 1.2), w.min(h) * 0.055);
    horizon(&mut pen, &land, (w, h), line);
    ground(&mut pen, &land, (w, h), line);
    pen.group((w / 2.0, foot), scale, |pen| {
        pen.oval((3.0, 5.0), (33.0, 8.0), &mix(land.ground, "#2f4a34", 0.22));
        pen.mound(24.0);
        pen.plant_at(species, stage, light.is_night());
    });
    let [top, bottom] = land.sky;
    let sky = format!(
        "<defs><linearGradient id=\"land\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"{:.2}\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient></defs>",
        line / h
    );
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}{}{}</svg>",
        light.wash(&sky),
        light.wash(&pen.0),
        covered_corners((w, h), corners.0, corners.1)
    )
}

fn sun(pen: &mut Pen, (x, y): (f32, f32), r: f32) {
    for (wide, opacity) in [(2.2, 0.16), (1.5, 0.24), (1.0, 0.85)] {
        let _ = write!(
            pen.0,
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{:.1}\" fill=\"#fffbe6\" opacity=\"{opacity}\"/>",
            r * wide
        );
    }
}

fn cloud(pen: &mut Pen, (x, y): (f32, f32), r: f32) {
    let _ = write!(pen.0, "<g fill=\"#ffffff\" opacity=\"0.72\">");
    for (dx, dy, k) in [
        (-1.5, 0.3, 0.7),
        (-0.4, -0.2, 1.05),
        (0.9, 0.1, 0.85),
        (1.8, 0.4, 0.55),
    ] {
        let _ = write!(
            pen.0,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\"/>",
            x + dx * r,
            y + dy * r,
            r * k
        );
    }
    pen.0.push_str("</g>");
}

fn horizon(pen: &mut Pen, land: &Land, (w, h): (f32, f32), line: f32) {
    let rise = h.min(w * 1.3) * 0.16;
    let back = mix(land.hill, land.sky[1], 0.45);
    if matches!(land.far, Far::Peaks) {
        for (x, tall) in [(0.2, 1.5), (0.84, 1.8)] {
            let (x, top, half) = (w * x, line - rise * tall, w * 0.34);
            pen.fill(
                &format!(
                    "M{:.1} {line:.1}L{x:.1} {top:.1}L{:.1} {line:.1}Z",
                    x - half,
                    x + half
                ),
                &mix(land.hill, "#6d86a8", 0.4),
            );
            let (dx, dy) = (half * 0.3, rise * tall * 0.3);
            pen.fill(
                &format!(
                    "M{x:.1} {top:.1}L{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}Z",
                    x - dx,
                    top + dy,
                    dx * 0.7,
                    dy * -0.25,
                    dx * 0.4,
                    dy * 0.35,
                    dx * 0.9,
                    dy * -0.1,
                ),
                "#fbfdff",
            );
        }
    }
    pen.fill(
        &format!(
            "M0 {:.1}C{:.1} {:.1} {:.1} {:.1} {w} {:.1}V{h}H0Z",
            line - rise * 0.5,
            w * 0.28,
            line - rise * 1.5,
            w * 0.58,
            line - rise * 0.1,
            line - rise * 0.9
        ),
        &back,
    );
    pen.fill(
        &format!(
            "M0 {:.1}C{:.1} {:.1} {:.1} {:.1} {w} {:.1}V{h}H0Z",
            line - rise * 0.15,
            w * 0.3,
            line + rise * 0.1,
            w * 0.66,
            line - rise * 0.95,
            line - rise * 0.35
        ),
        land.hill,
    );
}

fn ground(pen: &mut Pen, land: &Land, (w, h): (f32, f32), line: f32) {
    pen.fill(
        &format!(
            "M0 {line:.1}Q{:.1} {:.1} {w} {line:.1}V{h}H0Z",
            w * 0.5,
            line - h * 0.035
        ),
        land.ground,
    );
    let deep = mix(land.ground, "#2f4a34", 0.16);
    match land.far {
        Far::Rows(color) => rows(pen, color, w, line),
        Far::Dunes => {
            for (x, y) in [(0.1, 0.05_f32), (0.66, 0.1), (0.3, 0.2), (0.78, 0.3)] {
                let (x, y) = (w * x, y.mul_add(h - line, line) + 4.0);
                pen.line(
                    &format!("M{x:.1} {y:.1}q{:.1} -4 {:.1} 0", w * 0.08, w * 0.16),
                    &deep,
                    1.4,
                );
            }
        }
        Far::Hills | Far::Peaks => {}
    }
    let room = h - line;
    let count = if room > w * 0.4 { 13 } else { 8 };
    for i in 0..count {
        // Passo áureo: espalha sem formar fileira.
        let x = w * ((at(i) * 0.618 + 0.06) % 1.0);
        let y = line + room * (0.2 + 0.72 * ((at(i) * 0.383 + 0.1) % 1.0));
        if (x - w / 2.0).abs() < w * 0.24 && room < w * 0.4 {
            continue;
        }
        if i % 2 == 0 {
            pen.line(
                &format!("M{x:.1} {y:.1}l-2 -5M{x:.1} {y:.1}v-6.4M{x:.1} {y:.1}l2.4 -4.6"),
                &deep,
                1.3,
            );
        } else {
            pen.line(&format!("M{x:.1} {y:.1}v-5"), &deep, 1.1);
            pen.blossom((x, y - 6.4), 2.5, land.speck);
        }
    }
}

/// Faixas de lavoura que se juntam no horizonte.
fn rows(pen: &mut Pen, color: &str, w: f32, line: f32) {
    for (i, thick) in [3.0_f32, 4.0, 5.2].into_iter().enumerate() {
        let y = line - 7.0 + at(i) * 6.0;
        let tone = mix(color, "#fff4dc", 0.34 - at(i) * 0.14);
        let _ = write!(
            pen.0,
            "<path d=\"M-4 {y:.1}Q{:.1} {:.1} {:.1} {y:.1}\" fill=\"none\" stroke=\"{tone}\" stroke-width=\"{thick}\" stroke-linecap=\"round\" stroke-dasharray=\"0.1 {:.1}\"/>",
            w * 0.5,
            y - 5.0,
            w + 4.0,
            thick * 0.92
        );
    }
}
