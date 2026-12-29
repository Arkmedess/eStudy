//! As plantas raras e lendárias no canteiro: o mesmo traço das comuns, com mais trabalho.
//!
//! O retrato grande delas mora em `flora`.

use std::fmt::Write as _;

use estudy_domain::{Species, Stage};

use crate::plants::{Pen, mix};

/// Quanto a planta formada encolhe em relação à plena.
fn grown(stage: Stage) -> f32 {
    if stage == Stage::Full { 1.0 } else { 0.8 }
}

/// Desenha a espécie, se ela for rara ou lendária; `night` abre a flor-da-lua.
pub(crate) fn draw(pen: &mut Pen, species: Species, stage: Stage, night: bool) {
    let leaf = match species {
        Species::Maple => "#d4683f",
        Species::Christmas => "#4d8a63",
        Species::Guardian => "#5cad86",
        Species::Crown => "#7dbb8d",
        Species::Cosmic => "#6f6ac8",
        Species::Constellation => "#cfd9f2",
        Species::Moonflower => "#5f9f94",
        _ => "#8ab86f",
    };
    match stage {
        Stage::Sprout => pen.sprout(leaf),
        Stage::Young => young(pen, species, leaf),
        _ => pen.group((0.0, 0.0), grown(stage), |pen| match species {
            Species::Wisteria => wisteria(pen, stage),
            Species::Maple => maple(pen, stage),
            Species::Moonflower => moonflower(pen, stage, night),
            Species::Christmas => christmas(pen, stage),
            Species::Guardian => guardian(pen, stage),
            Species::Crown => crown(pen, stage),
            Species::Cosmic => cosmic(pen, stage),
            Species::Constellation => constellation(pen, stage),
            _ => {}
        }),
    }
}

/// A muda já mostra a cor de quem vai ser.
fn young(pen: &mut Pen, species: Species, leaf: &str) {
    match species {
        Species::Moonflower | Species::Crown => {
            pen.blade(-3.0, (-24.0, -16.0), 7.0, leaf);
            pen.blade(3.0, (24.0, -16.0), 7.0, leaf);
            pen.blade(0.0, (-9.0, -30.0), 6.0, leaf);
            let bud = if species == Species::Crown {
                "#f2cf6a"
            } else {
                "#b7c3f2"
            };
            pen.stem((0.0, 0.0), (3.0, -38.0), 2.0, 2.4, "#4f8a64");
            pen.oval((3.0, -43.0), (4.6, 7.0), bud);
        }
        Species::Christmas => {
            pen.trunk(12.0, 3.0);
            pen.fill("M0 -46L17 -10H-17Z", "#3a7a58");
            pen.fill("M0 -56L12 -26H-12Z", "#4d9169");
            star(pen, (0.0, -56.0), 5.0, "#ffd257");
        }
        _ => {
            pen.trunk(32.0, 3.4);
            pen.canopy(
                &[(0.0, -44.0, 13.0), (-11.0, -36.0, 8.0), (10.0, -38.0, 8.0)],
                leaf,
            );
        }
    }
}

/// Estrela de quatro pontas finas.
fn star(pen: &mut Pen, (x, y): (f32, f32), r: f32, color: &str) {
    let q = r * 0.22;
    pen.fill(
        &format!(
            "M{x:.1} {:.1}Q{:.1} {:.1} {:.1} {y:.1}Q{:.1} {:.1} {x:.1} {:.1}Q{:.1} {:.1} {:.1} {y:.1}Q{:.1} {:.1} {x:.1} {:.1}Z",
            y - r,
            x + q,
            y - q,
            x + r,
            x + q,
            y + q,
            y + r,
            x - q,
            y + q,
            x - r,
            x - q,
            y - q,
            y - r,
        ),
        color,
    );
}

/// Dois troncos trançados sob uma copa rasa, com cachos em degradê.
fn wisteria(pen: &mut Pen, stage: Stage) {
    for (path, color, width) in [
        (
            "M9 2C10 -16 -9 -24 -6 -40C-3 -52 -16 -58 -28 -66",
            "#6a5050",
            7.5,
        ),
        (
            "M-9 2C-10 -16 9 -24 6 -40C3 -52 16 -58 28 -66",
            "#8a6f66",
            7.5,
        ),
        ("M-9 -2C-8 -15 7 -24 4 -38", "#b59a86", 2.0),
    ] {
        pen.line(path, color, width);
    }
    pen.canopy(
        &[
            (-32.0, -72.0, 12.0),
            (-15.0, -82.0, 16.0),
            (6.0, -86.0, 17.0),
            (25.0, -78.0, 14.0),
            (37.0, -70.0, 9.0),
        ],
        "#85b56a",
    );
    let long = if stage == Stage::Full { 7 } else { 5 };
    for (x, drop) in [
        (-36.0, 2),
        (-25.0, 0),
        (-13.0, 1),
        (0.0, 2),
        (13.0, 0),
        (25.0, 1),
        (36.0, 2),
    ] {
        cluster(pen, x, long - drop);
    }
}

fn cluster(pen: &mut Pen, x: f32, count: i16) {
    for row in 0..count {
        let share = f32::from(row) / f32::from(count);
        let y = f32::from(row).mul_add(5.4, -68.0);
        let color = mix("#e2d6fa", "#7355b8", share);
        let wide = (1.0 - share) * 4.4;
        if wide > 1.6 {
            pen.dot(x - wide, y, 3.3 - share, &color);
            pen.dot(x + wide, y, 3.3 - share, &color);
        }
        pen.dot(x, y + 1.6, 3.4 - share * 1.4, &color);
    }
}

/// Folha de bordo com cinco pontas.
fn maple_leaf(pen: &mut Pen, (x, y): (f32, f32), r: f32, turn: f32, color: &str) {
    let mut path = String::new();
    for (index, (angle, reach)) in [
        (-150.0, 0.45),
        (-100.0, 0.85),
        (-72.0, 0.45),
        (-42.0, 0.95),
        (-20.0, 0.5),
        (0.0, 1.15),
        (20.0, 0.5),
        (42.0, 0.95),
        (72.0, 0.45),
        (100.0, 0.85),
        (150.0, 0.45),
    ]
    .into_iter()
    .enumerate()
    {
        let (sin, cos) = f32::to_radians(turn + angle).sin_cos();
        let verb = if index == 0 { 'M' } else { 'L' };
        let _ = write!(
            path,
            "{verb}{:.1} {:.1}",
            x + cos * r * reach,
            y + sin * r * reach
        );
    }
    pen.fill(&(path + "Z"), color);
}

fn maple(pen: &mut Pen, stage: Stage) {
    pen.line(
        "M-3 -24C-10 -38 -22 -46 -30 -52M4 -28C12 -42 22 -48 32 -54",
        "#5a3a30",
        4.6,
    );
    pen.fill(
        "M-11 2C-5 -4 -5 -14 -7 -24C-8 -36 -1 -46 -2 -62L5 -62C6 -48 2 -38 4 -26C5 -14 7 -4 13 2Z",
        "#7a5142",
    );
    pen.fill(
        "M2 0C4 -14 0 -24 0 -36C0 -46 4 -52 3 -62L5 -62C6 -48 2 -38 4 -26C5 -14 7 -4 13 2Z",
        "#5a3a30",
    );
    let puffs = [
        (-32.0, -58.0, 11.0),
        (-16.0, -70.0, 15.0),
        (2.0, -84.0, 16.0),
        (19.0, -72.0, 15.0),
        (34.0, -60.0, 11.0),
        (2.0, -66.0, 14.0),
    ];
    pen.canopy(&puffs, "#cf4f33");
    for (index, (x, y, r)) in (0_u16..).zip(puffs) {
        for step in 0..6_u16 {
            let turn = f32::from(step * 60 + index * 23);
            let (sin, cos) = turn.to_radians().sin_cos();
            let far = if step % 2 == 0 { 0.92 } else { 0.5 };
            let color =
                ["#a83427", "#f08a4b", "#e8683c", "#ffc574"][usize::from((step + index) % 4)];
            let spot = (x + cos * r * far, y + sin * r * far * 0.9);
            maple_leaf(pen, spot, 5.2, turn, color);
        }
    }
    let fallen = [
        (-26.0, 1.0, "#d4502f"),
        (-14.0, 6.0, "#f08a4b"),
        (18.0, 5.0, "#a83427"),
        (28.0, 0.0, "#ffc574"),
    ];
    for (x, y, color) in fallen {
        maple_leaf(pen, (x, y), 4.4, x * 7.0, color);
    }
    if stage == Stage::Full {
        maple_leaf(pen, (-38.0, -30.0), 4.6, 40.0, "#f08a4b");
        maple_leaf(pen, (40.0, -36.0), 4.6, 120.0, "#d4502f");
    }
}

fn moonflower(pen: &mut Pen, stage: Stage, night: bool) {
    for (x, y, wide) in [
        (-38.0, -10.0, 9.0),
        (38.0, -10.0, 9.0),
        (-26.0, -26.0, 8.0),
        (27.0, -25.0, 8.0),
    ] {
        pen.blade(0.0, (x, y), wide, "#4f9684");
    }
    let mut flowers = vec![((2.0, -84.0), 15.0), ((-22.0, -60.0), 11.0)];
    if stage == Stage::Full {
        flowers.push(((25.0, -52.0), 10.0));
    }
    for ((x, y), r) in flowers {
        pen.stem((0.0, 0.0), (x, y), x * -0.3, 2.4, "#3f7f72");
        if night {
            open_moon(pen, (x, y), r);
        } else {
            pen.fill(
                &format!(
                    "M{x} {y}C{:.1} {:.1} {:.1} {:.1} {x} {:.1}C{:.1} {:.1} {:.1} {:.1} {x} {y}Z",
                    x + r * 0.6,
                    y - r * 0.4,
                    x + r * 0.5,
                    y - r * 1.2,
                    y - r * 1.6,
                    x - r * 0.5,
                    y - r * 1.2,
                    x - r * 0.6,
                    y - r * 0.4
                ),
                "#aebcf0",
            );
            pen.line(
                &format!(
                    "M{x} {y}Q{:.1} {:.1} {x} {:.1}",
                    x + r * 0.3,
                    y - r * 0.8,
                    y - r * 1.5
                ),
                "#6f7ec4",
                1.1,
            );
            pen.oval((x, y), (r * 0.36, r * 0.24), "#4f9684");
        }
    }
}

/// Duas voltas de pétalas em bico, a de dentro quase branca.
fn open_moon(pen: &mut Pen, (x, y): (f32, f32), r: f32) {
    for (offset, reach, color) in [(22.5_f32, 1.12, "#8f9de0"), (0.0, 0.94, "#eef2ff")] {
        for step in 0..8_u8 {
            let turn = f32::from(step).mul_add(45.0, offset).to_radians();
            let point = |angle: f32, far: f32| {
                let (sin, cos) = angle.sin_cos();
                (x + cos * r * far, y + sin * r * far * 0.92)
            };
            let (tip, left, right) = (
                point(turn, reach),
                point(turn - 0.42, reach * 0.6),
                point(turn + 0.42, reach * 0.6),
            );
            pen.fill(
                &format!(
                    "M{x:.1} {y:.1}Q{:.1} {:.1} {:.1} {:.1}Q{:.1} {:.1} {x:.1} {y:.1}Z",
                    left.0, left.1, tip.0, tip.1, right.0, right.1
                ),
                color,
            );
        }
    }
    pen.dot(x, y, r * 0.2, "#f0c04c");
}

fn christmas(pen: &mut Pen, stage: Stage) {
    pen.trunk(16.0, 4.0);
    let tiers = [
        (-12.0, 38.0, 32.0),
        (-32.0, 32.0, 30.0),
        (-52.0, 25.0, 28.0),
        (-71.0, 17.0, 26.0),
    ];
    for (y, w, h) in tiers {
        let skirt = format!(
            "M0 {:.1}Q{:.1} {:.1} {w} {y}Q{:.1} {:.1} {:.1} {:.1}Q{:.1} {:.1} 0 {:.1}Q{:.1} {:.1} {:.1} {:.1}Q{:.1} {:.1} {:.1} {y}Q{:.1} {:.1} 0 {:.1}Z",
            y - h,
            w * 0.4,
            y - h * 0.4,
            w * 0.75,
            y + 5.0,
            w * 0.5,
            y + 1.0,
            w * 0.25,
            y + 7.0,
            y + 2.0,
            w * -0.25,
            y + 7.0,
            w * -0.5,
            y + 1.0,
            w * -0.75,
            y + 5.0,
            -w,
            w * -0.4,
            y - h * 0.4,
            y - h,
        );
        pen.fill(&skirt, "#2c6a4d");
        pen.line(
            &format!(
                "M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}",
                w * -0.62,
                y - 4.0,
                w * -0.3,
                y - h * 0.4,
                w * -0.1,
                y - h * 0.72
            ),
            "#6aa983",
            2.2,
        );
        for side in [-1.0, 1.0] {
            pen.oval((side * (w - 5.0), y - 1.0), (6.0, 2.0), "#f4f8fd");
        }
    }
    for (y, w) in [(-20.0, 29.0), (-41.0, 23.0), (-61.0, 16.0)] {
        pen.line(
            &format!(
                "M{:.1} {:.1}Q0 {:.1} {w} {:.1}",
                -w,
                y - 2.0,
                y + 11.0,
                y - 8.0
            ),
            "#ecc65f",
            1.6,
        );
    }
    let balls = [
        (-22.0, -15.0, "#e4574f"),
        (-5.0, -10.0, "#f0b83c"),
        (15.0, -14.0, "#4d8fd6"),
        (-15.0, -36.0, "#b458b8"),
        (4.0, -31.0, "#e4574f"),
        (17.0, -40.0, "#f0b83c"),
        (-9.0, -57.0, "#4d8fd6"),
        (7.0, -54.0, "#e9eef7"),
        (0.0, -74.0, "#e4574f"),
    ];
    for (x, y, color) in balls {
        pen.dot(x, y, 2.9, color);
        pen.dot(x - 0.9, y - 1.0, 0.8, "#ffffff");
    }
    pen.dot(0.0, -98.0, 9.0, "#ffe9a8");
    star(pen, (0.0, -98.0), 11.0, "#f5b52e");
    if stage == Stage::Full {
        for (x, w, h, color, bow) in [
            (-31.0, 13.0, 10.0, "#d8443f", "#f7d880"),
            (19.0, 11.0, 12.0, "#4f7fc9", "#f3f3fa"),
        ] {
            pen.fill(&format!("M{x} 4v-{h}h{w}v{h}Z"), color);
            pen.line(&format!("M{:.1} 4v-{h}", x + w / 2.0), bow, 2.0);
        }
    }
}

/// Tronco de raízes largas, a porta acesa e lanternas na copa.
fn guardian(pen: &mut Pen, stage: Stage) {
    pen.line(
        "M-5 -44C-12 -56 -24 -60 -34 -64M5 -44C12 -56 24 -60 34 -64",
        "#75606a",
        5.0,
    );
    pen.fill(
        "M-7 -50C-8 -26 -18 -6 -36 2L36 2C18 -6 8 -26 7 -50Z",
        "#9c8588",
    );
    pen.fill("M3 -50C4 -24 12 -6 36 2L16 2C6 -10 1 -30 1 -50Z", "#75606a");
    pen.line(
        "M-7 -34C-9 -18 -16 -6 -26 1M8 -30C10 -16 16 -6 25 1",
        "#57434f",
        1.3,
    );
    pen.fill("M-7 1C-8 -14 -5 -20 0 -20S8 -14 7 1Z", "#57434f");
    pen.fill("M-5 0C-6 -12 -3 -17 0 -17S6 -12 5 0Z", "#ffc35c");
    pen.oval((0.0, -5.0), (3.4, 4.8), "#5b6f9c");
    pen.dot(-1.4, -7.0, 1.3, "#fffbe8");
    pen.dot(1.4, -7.0, 1.3, "#fffbe8");
    pen.dot(-1.4, -7.0, 0.6, "#231a2c");
    pen.dot(1.4, -7.0, 0.6, "#231a2c");
    let puffs = [
        (-34.0, -70.0, 11.0),
        (-19.0, -80.0, 15.0),
        (0.0, -90.0, 17.0),
        (20.0, -80.0, 15.0),
        (35.0, -70.0, 11.0),
        (-1.0, -72.0, 14.0),
    ];
    pen.canopy(&puffs, "#48a07c");
    for (x, y) in [
        (-26.0, -72.0),
        (-10.0, -86.0),
        (9.0, -78.0),
        (24.0, -85.0),
        (33.0, -68.0),
    ] {
        pen.blossom((x, y), 3.0, "#f2765c");
    }
    for (x, drop) in [(-29.0, 14.0), (28.0, 16.0), (-19.0, 9.0), (18.0, 8.0)] {
        let y = drop - 60.0;
        pen.line(&format!("M{x} -62V{y}"), "#3a5a4a", 1.0);
        pen.oval((x, y + 3.0), (5.0, 5.0), "#f7dc9a");
        pen.oval((x, y + 3.0), (2.6, 3.6), "#e88a34");
    }
    if stage == Stage::Full {
        for (x, k) in [(-24.0, 1.0), (24.0, 0.9), (30.0, 0.7)] {
            pen.line(&format!("M{x} 3V-3"), "#eaf6e6", 1.8);
            pen.fill(
                &format!(
                    "M{:.1} -3Q{x} {:.1} {:.1} -3Z",
                    x - 5.0 * k,
                    -13.0 * k,
                    x + 5.0 * k
                ),
                "#6fd3c6",
            );
        }
    }
}

/// Folhas de borda dourada e a flor em forma de coroa.
fn crown(pen: &mut Pen, stage: Stage) {
    for (x, y, wide) in [
        (-42.0, -22.0, 12.0),
        (42.0, -22.0, 12.0),
        (-34.0, -44.0, 11.0),
        (34.0, -44.0, 11.0),
        (-27.0, -6.0, 8.0),
        (27.0, -6.0, 8.0),
    ] {
        pen.blade(0.0, (x, y), wide + 2.0, "#e4bf5a");
        pen.blade(0.0, (x * 0.96, y), wide, "#4f9a74");
        pen.line(
            &format!(
                "M0 0Q{:.1} {:.1} {:.1} {y}",
                x * 0.4,
                y * 0.95 - 6.0,
                x * 0.9
            ),
            "#f2dc95",
            1.1,
        );
        pen.dot(x, y, 2.2, "#ffd968");
    }
    pen.stem((0.0, 0.0), (0.0, -66.0), 0.0, 4.4, "#2f7a5c");
    pen.dot(0.0, -80.0, 24.0, "#fdf0c0");
    for (x, tip, h, color) in [
        (-9.0, -14.0, 32.0, "#d99a45"),
        (9.0, 14.0, 32.0, "#d99a45"),
        (-13.0, -24.0, 26.0, "#fbe7b4"),
        (13.0, 24.0, 26.0, "#fbe7b4"),
        (0.0, 0.0, 38.0, "#fff6d8"),
    ] {
        pen.fill(
            &format!(
                "M{:.1} -66C{:.1} {:.1} {:.1} {:.1} {tip} {:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} -66Z",
                x - 5.0,
                x - 12.0,
                -66.0 - h * 0.45,
                tip - 5.0,
                -66.0 - h * 0.7,
                -66.0 - h,
                tip + 5.0,
                -66.0 - h * 0.7,
                x + 12.0,
                -66.0 - h * 0.45,
                x + 5.0
            ),
            color,
        );
        pen.dot(tip, -67.0 - h, 2.6, "#e8952e");
    }
    pen.fill("M-17 -69Q0 -61 17 -69L15 -61Q0 -54 -15 -61Z", "#e0a23a");
    for (x, color) in [(-9.0, "#8fb6ee"), (0.0, "#5fb58c"), (9.0, "#8fb6ee")] {
        pen.dot(x, -61.5 - f32::abs(x) * 0.12, 2.0, color);
    }
    if stage == Stage::Full {
        for (x, y) in [(-15.0, -46.0), (15.0, -48.0), (-9.0, -3.0), (9.0, -2.0)] {
            pen.blossom((x, y), 4.0, "#fbfcff");
        }
    }
}

/// Copa escura com sete estrelas ligadas.
fn cosmic(pen: &mut Pen, stage: Stage) {
    pen.line(
        "M-2 -36C-8 -48 -22 -52 -32 -56M3 -36C10 -48 22 -52 32 -56",
        "#5d4fb0",
        5.0,
    );
    pen.fill(
        "M-15 2C-6 -4 -4 -12 -7 -22C-9 -32 -3 -38 -5 -52L7 -52C9 -38 4 -32 6 -22C8 -12 9 -4 17 2Z",
        "#5d4fb0",
    );
    pen.fill(
        "M6 1C2 -10 4 -18 1 -28C0 -38 3 -44 2 -52L7 -52C9 -38 4 -32 6 -22C8 -12 9 -4 17 2Z",
        "#3d3180",
    );
    pen.line("M3 -48C-5 -38 5 -30 -1 -20S4 -6 1 0", "#8ff0e2", 1.5);
    pen.canopy(
        &[
            (-33.0, -62.0, 11.0),
            (-20.0, -76.0, 15.0),
            (0.0, -88.0, 18.0),
            (21.0, -77.0, 15.0),
            (34.0, -62.0, 11.0),
            (-9.0, -66.0, 14.0),
            (11.0, -66.0, 14.0),
        ],
        "#3b2f8c",
    );
    let points = [
        (-32.0, -62.0),
        (-20.0, -80.0),
        (-7.0, -70.0),
        (1.0, -95.0),
        (13.0, -74.0),
        (24.0, -84.0),
        (33.0, -62.0),
    ];
    let mut path = String::new();
    for (index, (x, y)) in points.iter().enumerate() {
        let _ = write!(path, "{}{x} {y}", if index == 0 { 'M' } else { 'L' });
    }
    pen.line(&path, "#a9c8ee", 0.8);
    let lit = if stage == Stage::Full { 7 } else { 5 };
    for (x, y) in points.into_iter().take(lit) {
        star(pen, (x, y), 5.4, "#f4fffb");
        pen.dot(x, y, 1.1, "#ff9ab8");
    }
}

/// Casca de prata: chorão com 25 minutos, copa em flor com 50.
fn constellation(pen: &mut Pen, stage: Stage) {
    if stage != Stage::Full {
        weeping(pen);
        return;
    }
    silver_trunk(pen);
    pen.canopy(
        &[
            (-36.0, -62.0, 12.0),
            (-21.0, -76.0, 15.0),
            (0.0, -84.0, 17.0),
            (21.0, -76.0, 15.0),
            (36.0, -62.0, 12.0),
            (-9.0, -68.0, 13.0),
            (10.0, -68.0, 13.0),
        ],
        "#c3cff0",
    );
    for (x, y, r) in [
        (-40.0, -60.0, 4.2),
        (-31.0, -68.0, 4.6),
        (-26.0, -80.0, 4.4),
        (-18.0, -70.0, 4.8),
        (-10.0, -86.0, 4.6),
        (-4.0, -74.0, 4.4),
        (5.0, -92.0, 4.4),
        (10.0, -80.0, 4.8),
        (15.0, -68.0, 4.2),
        (22.0, -84.0, 4.6),
        (28.0, -72.0, 4.6),
        (38.0, -64.0, 4.4),
        (-33.0, -56.0, 3.8),
        (33.0, -56.0, 3.8),
    ] {
        pen.blossom((x, y), r, "#ffffff");
    }
    for (x, y, r) in [
        (-44.0, -84.0, 5.0),
        (-24.0, -102.0, 6.0),
        (18.0, -106.0, 5.0),
        (42.0, -90.0, 6.4),
    ] {
        glowing(pen, (x, y), r);
    }
}

/// Estrela dourada com halo.
fn glowing(pen: &mut Pen, (x, y): (f32, f32), r: f32) {
    pen.dot(x, y, r * 0.8, "#ffeeb8");
    star(pen, (x, y), r, "#f2bb45");
}

fn silver_trunk(pen: &mut Pen) {
    pen.line(
        "M-2 -36C-8 -50 -24 -52 -34 -58M3 -36C10 -50 24 -52 34 -58M0 -40V-70",
        "#c6d0ea",
        5.0,
    );
    pen.fill(
        "M-16 2C-7 -4 -5 -14 -7 -24C-8 -34 -5 -40 -5 -52H6C7 -40 9 -34 7 -24C6 -14 9 -4 18 2Z",
        "#eef2fd",
    );
    pen.fill(
        "M7 1C2 -10 4 -20 2 -30C1 -40 3 -46 3 -52H6C7 -40 9 -34 7 -24C6 -14 9 -4 18 2Z",
        "#aab6d8",
    );
    pen.oval((0.0, -16.0), (1.8, 4.0), "#9cc4ee");
}

/// Ramos que descem em cortina, com uma estrela na ponta de alguns.
fn weeping(pen: &mut Pen) {
    silver_trunk(pen);
    pen.canopy(
        &[
            (-32.0, -66.0, 10.0),
            (-17.0, -80.0, 13.0),
            (1.0, -88.0, 15.0),
            (19.0, -80.0, 13.0),
            (33.0, -66.0, 10.0),
        ],
        "#eaf0fd",
    );
    for (index, (x, long)) in (0_u8..).zip([
        (-40.0, 34.0),
        (-33.0, 44.0),
        (-25.0, 30.0),
        (-17.0, 40.0),
        (-9.0, 24.0),
        (10.0, 26.0),
        (18.0, 42.0),
        (26.0, 30.0),
        (34.0, 46.0),
        (41.0, 32.0),
    ]) {
        let top = -64.0 - 10.0 * (1.0 - f32::abs(x) / 42.0);
        let color = ["#ffffff", "#d3ddf5"][usize::from(index % 2)];
        pen.line(
            &format!(
                "M{x} {top:.1}Q{:.1} {:.1} {x} {:.1}",
                x * 1.08,
                top + long * 0.5,
                top + long
            ),
            color,
            4.4,
        );
        if index % 3 == 0 {
            glowing(pen, (x, top + long + 4.0), 5.4);
        }
    }
}
