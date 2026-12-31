//! O cenário do Jardim em SVG: céu, gramado, canteiros e enfeites, com a luz da hora.
#![allow(clippy::many_single_char_names)]

use std::fmt::Write as _;

use estudy_domain::{Ornament, Species, Stage};

use crate::mode::ThemeMode;
use crate::motion::{Actor, Motion};
use crate::ornaments;
use crate::plants::{Pen, at, mix};
use crate::scene::covered_corners;

const SHADE: &str = "#7f9c70";
const SOIL: &str = "#96725a";
const WOOD_DARK: &str = "#8a6a48";
const CREAM: &str = "#fff3c4";

/// Momento do dia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum DayPart {
    Morning,
    Afternoon,
    Dusk,
    Night,
}

/// Estação, no hemisfério sul.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Season {
    Summer,
    Autumn,
    Winter,
    Spring,
}

/// Luz da cena: hora, estação e tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GardenLight {
    part: DayPart,
    season: Season,
    dark: bool,
}

impl GardenLight {
    /// Luz da hora (`0..=23`) e do mês (`1..=12`); no tema escuro é sempre noite.
    #[must_use]
    pub fn at(hour: u32, month: u32, mode: ThemeMode) -> Self {
        let dark = mode == ThemeMode::Dark;
        Self {
            part: match hour {
                _ if dark => DayPart::Night,
                5..=10 => DayPart::Morning,
                11..=16 => DayPart::Afternoon,
                17..=18 => DayPart::Dusk,
                _ => DayPart::Night,
            },
            season: match month {
                12 | 1 | 2 => Season::Summer,
                3..=5 => Season::Autumn,
                6..=8 => Season::Winter,
                _ => Season::Spring,
            },
            dark,
        }
    }

    /// Se a cena é de noite.
    #[must_use]
    pub const fn is_night(self) -> bool {
        matches!(self.part, DayPart::Night)
    }

    /// Alto e base do céu.
    fn sky(self) -> [String; 2] {
        let sky = match self.part {
            DayPart::Morning => ["#cfe4f4", "#fbebd5"],
            DayPart::Afternoon => ["#bfdff5", "#eef6f4"],
            DayPart::Dusk => ["#c9b8e0", "#f8cfae"],
            DayPart::Night => ["#18243a", "#3a4a66"],
        };
        sky.map(|color| mix(color, "#101a30", if self.dark { 0.3 } else { 0.0 }))
    }

    /// Grama de longe e de perto.
    fn grass(self) -> [String; 2] {
        let grass = match self.season {
            Season::Summer => ["#adc99a", "#92b284"],
            Season::Autumn => ["#cbc48e", "#aea672"],
            Season::Winter => ["#c0cdbd", "#a2b4a4"],
            Season::Spring => ["#b4d29c", "#95bb80"],
        };
        grass.map(|color| mix(color, "#0b1712", if self.dark { 0.5 } else { 0.0 }))
    }

    const fn wildflower(self) -> &'static str {
        match self.season {
            Season::Summer => "#f2c27d",
            Season::Autumn => "#d9895a",
            Season::Winter => "#e7eef2",
            Season::Spring => "#eaa9ad",
        }
    }

    /// Posição do sol ou da lua, em fração da largura e do céu.
    const fn orb(self) -> (f32, f32) {
        match self.part {
            DayPart::Morning => (0.22, 0.5),
            DayPart::Afternoon => (0.8, 0.25),
            DayPart::Dusk => (0.9, 0.68),
            DayPart::Night => (0.76, 0.5),
        }
    }

    fn ambient(self) -> Option<(&'static str, f32)> {
        match self.part {
            DayPart::Morning => Some(("#f0c890", 0.05)),
            DayPart::Afternoon => None,
            DayPart::Dusk => Some(("#d98c66", 0.14)),
            DayPart::Night => Some(("#1a2740", if self.dark { 0.46 } else { 0.4 })),
        }
    }

    /// Uma cor sob esta luz.
    fn tint(self, color: &str) -> String {
        // No tema escuro a grama escurece antes da luz; a sombra acompanha, senão clareia o chão.
        if self.dark && color == SHADE {
            return self.tint(&mix(SHADE, "#0b1712", 0.66));
        }
        self.ambient()
            .map_or_else(|| color.to_string(), |(tone, k)| mix(color, tone, k))
    }

    /// Passa todas as cores do desenho pela luz da hora.
    #[must_use]
    pub fn wash(self, art: &str) -> String {
        if self.ambient().is_none() {
            return art.to_string();
        }
        let mut out = String::with_capacity(art.len());
        let mut rest = art;
        while let Some(start) = rest.find("\"#") {
            let color = &rest[start + 1..start + 8];
            out.push_str(&rest[..=start]);
            out.push_str(&self.tint(color));
            rest = &rest[start + 8..];
        }
        out.push_str(rest);
        out
    }
}

/// Terra de um canteiro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Soil {
    /// Pronta para plantar.
    Tilled,
    /// De um dia que ainda não chegou.
    Resting,
    /// Fora do período: só grama.
    Grass,
}

/// Canteiro em coordenadas da grade: canto, largura e fundo.
pub struct Plot {
    /// Canto de trás.
    pub corner: (f32, f32),
    /// Largura e fundo.
    pub size: (f32, f32),
    /// Terra.
    pub soil: Soil,
    /// Com a marca de hoje.
    pub marked: bool,
}

/// Leva a grade à tela, em perspectiva isométrica.
#[derive(Debug, Clone, Copy)]
pub struct Iso {
    /// Onde fica o canto `(0, 0)` da grade.
    pub origin: (f32, f32),
    /// Metade da largura de um canteiro de um por um.
    pub half: f32,
    /// Altura da madeira.
    pub depth: f32,
}

impl Iso {
    /// Ponto da tela para um ponto da grade.
    #[must_use]
    pub fn place(self, (c, r): (f32, f32)) -> (f32, f32) {
        (
            self.origin.0 + (c - r) * self.half,
            self.origin.1 + (c + r) * self.half / 2.0,
        )
    }
}

fn quad(points: [(f32, f32); 4]) -> String {
    let [a, b, c, d] = points;
    format!(
        "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
        a.0, a.1, b.0, b.1, c.0, c.1, d.0, d.1
    )
}

/// Canteiro de madeira.
pub fn bed(pen: &mut Pen, iso: Iso, plot: &Plot) {
    let ((c, r), (w, h)) = (plot.corner, plot.size);
    let deep = iso.depth;
    let soil = match plot.soil {
        Soil::Tilled => SOIL,
        Soil::Resting => "#b09478",
        Soil::Grass => "#a9b88f",
    };
    let [a, b, d, e] = [(c, r), (c + w, r), (c + w, r + h), (c, r + h)].map(|p| iso.place(p));
    let down = |(x, y): (f32, f32), by: f32| (x, y + by);

    pen.fill(
        &quad([
            down(e, deep + 7.0),
            down(d, deep + 7.0),
            down(b, deep + 7.0),
            down(d, deep * 1.9),
        ]),
        SHADE,
    );
    pen.fill(&quad([e, d, down(d, deep), down(e, deep)]), "#c3a070");
    pen.fill(&quad([d, b, down(b, deep), down(d, deep)]), "#a3815a");
    let seam = deep * 0.52;
    pen.line(
        &format!(
            "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}",
            e.0,
            e.1 + seam,
            d.0,
            d.1 + seam,
            b.0,
            b.1 + seam
        ),
        WOOD_DARK,
        1.3,
    );
    for (x, y) in [e, d, b] {
        let post = format!("M{:.1} {:.1}h6v{:.1}h-6Z", x - 3.0, y - 2.0, deep + 4.0);
        pen.fill(&post, WOOD_DARK);
    }
    pen.fill(&quad([a, b, d, e]), "#d6b98a");

    let t = 0.08;
    let [a, b, d, e] = [
        (c + t, r + t),
        (c + w - t, r + t),
        (c + w - t, r + h - t),
        (c + t, r + h - t),
    ]
    .map(|p| iso.place(p));
    pen.fill(&quad([a, b, d, e]), soil);
    pen.fill(
        &format!(
            "M{:.1} {:.1}L{:.1} {:.1}l0 3L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
            a.0,
            a.1,
            b.0,
            b.1,
            a.0,
            a.1 + 4.0,
            e.0,
            e.1 + 3.0,
            e.0,
            e.1
        ),
        &mix(soil, "#2b1d12", 0.3),
    );
    let (light, dark) = (mix(soil, "#ffffff", 0.18), mix(soil, "#2b1d12", 0.2));
    let mut left = w * h * 7.0;
    let mut i = 0.0;
    while left >= 0.5 {
        let u = 0.16 + (i * 0.618 + c).fract() * (w - 0.32);
        let v = 0.16 + (i * 0.377 + r * 0.3).fract() * (h - 0.32);
        let tone = if i % 2.0 > 0.0 { &light } else { &dark };
        pen.oval(iso.place((c + u, r + v)), (2.6, 1.3), tone);
        (left, i) = (left - 1.0, i + 1.0);
    }
    if plot.marked {
        let corners = [(c, r), (c + w, r), (c + w, r + h), (c, r + h)].map(|p| iso.place(p));
        pen.line(&quad(corners), CREAM, 2.5);
    }
}

/// Plaquinha com a cor da matéria.
pub fn tag(pen: &mut Pen, color: &str) {
    pen.group((28.0, 10.0), 1.0, |pen| {
        pen.line("M0 2V-12", WOOD_DARK, 2.6);
        pen.dot(0.0, -16.0, 7.5, "#e8d5ad");
        pen.dot(0.0, -16.0, 4.6, color);
    });
}

/// Onde entra o próximo bloco.
pub fn next_spot(pen: &mut Pen, center: (f32, f32), scale: f32) {
    pen.group(center, scale, |pen| {
        pen.mound(18.0);
        pen.line("M0 -26v18M-9 -17h18", "#fbf7ea", 4.5);
    });
}

fn cloud(pen: &mut Pen, center: (f32, f32), scale: f32, color: &str) {
    pen.group(center, scale, |pen| {
        pen.fill(
            "M-40 8C-48 8 -48 -8 -34 -8C-32 -22 -10 -26 -2 -14C6 -30 34 -26 32 -8C48 -10 50 8 38 8Z",
            color,
        );
    });
}

fn bush(pen: &mut Pen, center: (f32, f32), scale: f32, color: &str) {
    pen.group(center, scale, |pen| {
        pen.canopy(
            &[(-12.0, -6.0, 11.0), (12.0, -6.0, 11.0), (0.0, -14.0, 14.0)],
            color,
        );
    });
}

fn fence(pen: &mut Pen, width: f32, y: f32) {
    pen.line(
        &format!("M0 {}H{width}M0 {}H{width}", y - 18.0, y - 7.0),
        "#c3a77d",
        3.4,
    );
    let mut x = 8.0;
    while x < width {
        let (left, right) = (x - 3.5, x + 3.5);
        pen.fill(
            &format!(
                "M{left} {y}V{}L{x} {}L{right} {}V{y}Z",
                y - 25.0,
                y - 30.0,
                y - 25.0
            ),
            "#c9ae85",
        );
        pen.fill(
            &format!("M{x} {y}V{}L{right} {}V{y}Z", y - 30.0, y - 25.0),
            "#b4966d",
        );
        x += 24.0;
    }
}

/// Viveiro com as mudas dos blocos interrompidos nos vasos.
fn greenhouse(pen: &mut Pen, center: (f32, f32), scale: f32, seedlings: &[Species]) {
    pen.group(center, scale, |pen| {
        pen.oval((0.0, 4.0), (80.0, 14.0), SHADE);
        pen.fill("M-62 0V-56L0 -92L62 -56V0Z", "#e4f0ee");
        pen.fill("M0 -92L62 -56V0H0Z", "#cfe2e0");
        pen.fill("M-70 -54L0 -96L70 -54L62 -49L0 -85L-62 -49Z", "#8a6446");
        pen.line(
            "M-62 0V-56L0 -92L62 -56V0H-62M-62 -52H62M-31 -74V0M0 -92V0M31 -74V0",
            "#a98c66",
            3.0,
        );
        pen.line("M-52 -16L-38 -44M-22 -30L-10 -56", "#ffffff", 3.0);
        pen.fill("M-58 -12H58V-5H-58Z", "#a98c66");
        for (i, x) in [-38.0, -13.0, 13.0, 38.0].into_iter().enumerate() {
            pen.group((x, -12.0), 0.45, |pen| {
                pen.fill("M-20 0L-15 22H15L20 0Z", "#c27a5b");
                if let Some(species) = seedlings.get(i) {
                    pen.plant(*species, Stage::Young);
                }
            });
        }
        if !seedlings.is_empty() {
            pen.fill("M-36 8H36V27H-36Z", "#d8c29a");
        }
    });
}

fn pond(pen: &mut Pen, center: (f32, f32), scale: f32) {
    pen.group(center, scale, |pen| {
        pen.oval((0.0, 0.0), (92.0, 30.0), "#d8cdb0");
        pen.oval((0.0, 1.0), (82.0, 24.0), "#8fbfd2");
        pen.oval((-6.0, -3.0), (58.0, 13.0), "#b4d8e4");
        pen.line("M-30 6h24M20 10h30", "#e5f3f7", 2.5);
        pen.oval((30.0, -4.0), (13.0, 6.0), "#6f9c62");
        pen.oval((-42.0, 4.0), (10.0, 5.0), "#7fae6c");
        pen.blossom((32.0, -8.0), 5.0, "#f6c3cb");
        for (x, y) in [(-88.0, -6.0), (-80.0, -12.0), (82.0, 4.0), (90.0, -4.0)] {
            let reed = format!("M{x} {}Q{} {y} {} {}", y + 14.0, x + 2.0, x + 5.0, y - 12.0);
            pen.line(&reed, "#5f8c52", 2.4);
            pen.turned((x + 5.0, y - 12.0), (2.6, 7.0), "#8a5a32", 12.0);
        }
    });
}

fn bench(pen: &mut Pen, center: (f32, f32), scale: f32) {
    pen.group(center, scale, |pen| {
        pen.oval((0.0, 3.0), (54.0, 8.0), SHADE);
        pen.line("M-40 0V-20M40 0V-20M-40 -20V-44M40 -20V-44", "#7a5a3e", 5.0);
        pen.fill("M-48 -22H48V-16H-48Z", "#b89b72");
        pen.fill("M-48 -16H48V-13H-48Z", "#8a6f4e");
        pen.fill("M-46 -44H46V-38H-46ZM-46 -35H46V-29H-46Z", "#c3a77d");
    });
}

fn watering_can(pen: &mut Pen, center: (f32, f32), scale: f32) {
    pen.group(center, scale, |pen| {
        pen.oval((0.0, 2.0), (24.0, 5.0), SHADE);
        pen.line("M-12 -22C-10 -40 12 -40 14 -22", "#5d8496", 4.0);
        pen.fill("M-16 -24H16L13 0H-13Z", "#86aec0");
        pen.fill("M4 -24H16L13 0H4Z", "#6d96a9");
        pen.line("M14 -10L32 -28", "#6d96a9", 5.0);
        pen.turned((33.0, -29.0), (4.0, 8.0), "#86aec0", 45.0);
    });
}

fn barrow(pen: &mut Pen, center: (f32, f32), scale: f32) {
    pen.group(center, scale, |pen| {
        pen.oval((2.0, 8.0), (40.0, 7.0), SHADE);
        pen.line("M18 -8L44 -24M-6 -2L-12 8M14 -4L18 8", "#7a5a3e", 4.0);
        pen.fill("M-34 -24H24L14 -2H-22Z", "#c27a5b");
        pen.fill("M0 -24H24L14 -2H4Z", "#a9654a");
        pen.oval((-6.0, -24.0), (27.0, 8.0), "#7d5c42");
        pen.group((-18.0, -25.0), 0.42, |pen| {
            pen.plant(Species::Daisy, Stage::Formed);
        });
        pen.group((8.0, -27.0), 0.4, |pen| {
            pen.plant(Species::Lavender, Stage::Formed);
        });
        pen.dot(-22.0, 6.0, 10.0, "#4a3d38");
        pen.dot(-22.0, 6.0, 4.0, "#c9ae85");
    });
}

fn butterfly(pen: &mut Pen, center: (f32, f32), scale: f32, color: &str) {
    let light = mix(color, "#ffffff", 0.3);
    pen.group(center, scale, |pen| {
        for side in [-1.0, 1.0] {
            pen.turned((side * 5.0, -3.0), (6.0, 4.5), color, side * -35.0);
            pen.turned((side * 4.0, 4.0), (4.0, 3.0), &light, side * 35.0);
        }
        pen.line("M0 -5V6M0 -5L-3 -10M0 -5L3 -10", "#4a3d38", 1.4);
    });
}

/// Sorteio que sai sempre igual, para o capim não pular entre quadros.
struct Dice(u32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = u32::try_from(u64::from(self.0) * 16_807 % 2_147_483_647).unwrap_or(1);
        f32::from(u16::try_from(self.0 % 10_007).unwrap_or(0)) / 10_007.0
    }
}

fn gradients(light: GardenLight) -> String {
    let [top, bottom] = light.sky().map(|color| light.tint(&color));
    let [far, near] = light.grass().map(|color| light.tint(&color));
    let mut out = String::from("<defs>");
    // Os morros clareiam na base, como se houvesse névoa entre eles.
    let low = &light.sky()[1];
    let [ridge, valley] = [0.58, 0.2].map(|k| light.tint(&mix(low, "#8fa9a0", k)));
    for (id, from, to, end) in [
        ("sky", top, bottom, 0.42),
        ("grass", far, near, 1.0),
        ("hills", ridge, valley, 0.85),
    ] {
        let _ = write!(
            out,
            "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{from}\"/><stop offset=\"{end}\" stop-color=\"{to}\"/></linearGradient>"
        );
    }
    out.push_str("</defs>");
    out
}

/// Sol, ou lua e estrelas, já nas cores finais.
fn sky(light: GardenLight, width: f32, horizon: f32) -> String {
    let mut pen = Pen::default();
    let (x, y) = light.orb();
    let x = width * x;
    let top = light.tint(&light.sky()[0]);
    if light.is_night() {
        for i in 0..60_u16 {
            let i = f32::from(i);
            let _ = write!(
                pen.0,
                "<circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"{}\" fill=\"#f4efd8\" opacity=\"{:.2}\"/>",
                (i * 197.0) % width,
                (i * 71.0) % (horizon * 0.95),
                1.0 + (i % 3.0) * 0.5,
                0.35 + (i % 4.0) * 0.18
            );
        }
        pen.dot(x, horizon * 0.45, horizon * 0.16, "#f4efd8");
        pen.dot(x + horizon * 0.07, horizon * 0.41, horizon * 0.14, &top);
        return pen.0;
    }
    let y = (horizon * y + 8.0).max(34.0);
    let r = (horizon * 0.2).min(30.0);
    for ring in (1..=8_u8).rev() {
        let _ = write!(
            pen.0,
            "<circle cx=\"{x:.0}\" cy=\"{y:.0}\" r=\"{:.1}\" fill=\"#f7cf8e\" opacity=\".08\"/>",
            r * f32::from(ring).mul_add(0.13, 1.0),
        );
    }
    pen.dot(x, y, r, &light.tint("#f2c27d"));
    pen.0
}

/// Céu, morros, cerca e gramado.
fn meadow(light: GardenLight, (w, h): (f32, f32), horizon: f32) -> String {
    let hz = horizon;
    let [far, near] = light.grass();
    let mut pen = Pen::default();
    let hills = format!(
        "M0 {}C{:.0} {} {:.0} {} {:.0} {}C{:.0} {} {:.0} {} {:.0} {}C{:.0} {} {:.0} {} {w} {}V{}H0Z",
        hz - 16.0,
        w * 0.12,
        hz - 74.0,
        w * 0.24,
        hz - 70.0,
        w * 0.38,
        hz - 24.0,
        w * 0.52,
        hz - 66.0,
        w * 0.68,
        hz - 80.0,
        w * 0.8,
        hz - 34.0,
        w * 0.88,
        hz - 56.0,
        w * 0.95,
        hz - 52.0,
        hz - 30.0,
        hz + 20.0
    );
    pen.fill(&hills, "url(#hills)");
    let slope = format!(
        "M0 {}C{:.0} {} {:.0} {hz} {:.0} {}C{:.0} {} {:.0} {} {w} {}V{}H0Z",
        hz - 8.0,
        w * 0.2,
        hz - 46.0,
        w * 0.34,
        w * 0.55,
        hz - 14.0,
        w * 0.74,
        hz - 40.0,
        w * 0.86,
        hz - 34.0,
        hz - 4.0,
        hz + 30.0
    );
    pen.fill(
        &slope,
        &mix(&far, "#dfe9d4", if light.dark { 0.08 } else { 0.42 }),
    );
    let pines = mix(&near, "#3f6b50", 0.45);
    let sunny = mix(&pines, &near, 0.3);
    for (x, scale) in [
        (0.03, 0.9),
        (0.055, 1.1),
        (0.08, 0.7),
        (0.29, 0.7),
        (0.31, 0.9),
        (0.69, 0.8),
        (0.72, 0.6),
        (0.94, 1.0),
        (0.965, 0.75),
    ] {
        pen.group((w * x, hz + 2.0), scale, |pen| {
            pen.fill("M0 -40L13 -14H6L17 4H-17L-6 -14H-13Z", &pines);
            pen.fill("M0 -40V4H-17L-6 -14H-13Z", &sunny);
        });
    }
    let _ = write!(
        pen.0,
        "<rect y=\"{hz}\" width=\"{w}\" height=\"{}\" fill=\"url(#grass)\"/>",
        h - hz
    );
    fence(&mut pen, w, hz + 20.0);
    for (x, wide) in [(0.146, 36.0), (0.84, 24.0)] {
        pen.oval((w * x, hz + 25.0), (wide, 5.0), "#8aa878");
    }
    bush(&mut pen, (w * 0.135, hz + 22.0), 1.0, "#6f9c5e");
    bush(&mut pen, (w * 0.16, hz + 24.0), 0.7, "#80ad6c");
    bush(&mut pen, (w * 0.84, hz + 22.0), 0.9, "#6f9c5e");
    grass_details(&mut pen, light, (w, h), hz);
    pen.0
}

fn grass_details(pen: &mut Pen, light: GardenLight, (w, h): (f32, f32), hz: f32) {
    let tuft = mix(&light.grass()[1], "#4f7a45", 0.4);
    let flowers = [light.wildflower(), "#fffaf0", "#b7a2d8", "#e59a80"];
    let mut dice = Dice(11);
    let mut left = w * (h - hz) / 5200.0;
    let mut i = 0_usize;
    while left >= 0.5 {
        let (x, y) = (dice.roll() * w, hz + 32.0 + dice.roll() * (h - hz - 38.0));
        if !i.is_multiple_of(3) {
            let blades = format!("M{:.0} {:.0}l3 5l2 -8l2 8l3 -5", x - 5.0, y - 5.0);
            pen.line(&blades, &tuft, 1.4);
        } else if light.season == Season::Winter {
            pen.dot(x, y, 2.0, "#eef3f5");
        } else {
            pen.floret((x, y), 3.4, flowers[i % 4]);
        }
        (left, i) = (left - 1.0, i + 1);
    }
}

/// Enfeites em volta dos canteiros. `k` acompanha a largura da janela.
fn props(pen: &mut Pen, (w, h): (f32, f32), hz: f32, k: f32, seedlings: &[Species]) {
    for (x, scale, species) in [
        (0.2, 0.95, Species::Ipe),
        (0.255, 0.62, Species::Pine),
        (0.76, 0.7, Species::Pine),
        (0.93, 1.05, Species::Cherry),
    ] {
        pen.group((w * x, hz + 34.0), scale * k * 1.05, |pen| {
            pen.oval((0.0, 3.0), (30.0, 8.0), "#8aa878");
            let stage = if species == Species::Pine {
                Stage::Formed
            } else {
                Stage::Full
            };
            pen.plant(species, stage);
        });
    }
    barrow(pen, (w * 0.13, h * 0.8), k);
    pen.group((w * 0.87, h * 0.77), k, |pen| {
        pen.oval((0.0, 3.0), (22.0, 5.0), SHADE);
        pen.line("M0 2V-28", WOOD_DARK, 6.0);
        pen.fill("M-40 -51H36L47 -39L36 -27H-40Z", "#d8c29a");
    });
    let nursery = nursery_center((w, h), k);
    greenhouse(pen, nursery, k * 0.95, seedlings);
    for i in [0.0, 1.0, 2.0, 3.0, 4.0] {
        let step = (
            nursery.0 + 20.0 + i * 26.0 * k,
            h * 0.55 + i * 17.0 * k + 14.0,
        );
        pen.oval((step.0, step.1 + 2.5 * k), (14.0 * k, 6.0 * k), SHADE);
        pen.oval(step, (14.0 * k, 6.0 * k), "#d9d2ba");
    }
    watering_can(pen, (nursery.0 + 60.0 * k, h * 0.66), k * 0.9);
    pond(pen, (w - (110.0 * k).max(w * 0.085), h - 46.0 * k), k);
    bench(pen, (w - (80.0 * k).max(w * 0.065), h * 0.47), k * 0.9);
    bush(pen, (w * 0.022, h * 0.9), 1.5 * k, "#6a9658");
    bush(pen, (w * 0.055, h * 0.95), 1.1 * k, "#7fae6c");
}

/// Onde fica o viveiro.
#[must_use]
pub fn nursery_center((w, h): (f32, f32), k: f32) -> (f32, f32) {
    ((92.0 * k).max(w * 0.075), h * 0.52)
}

/// Altura do horizonte.
#[must_use]
pub fn horizon(height: f32) -> f32 {
    (height * 0.27).round()
}

/// Vaga-lumes à noite e folhas no outono, por cima de tudo.
fn air(light: GardenLight, (w, h): (f32, f32), hz: f32) -> String {
    let mut pen = Pen::default();
    if light.is_night() {
        for i in 0..22_usize {
            let x = (at(i) * 313.0) % w;
            let y = hz + 30.0 + (at(i) * 97.0) % (h - hz - 50.0).max(1.0);
            let _ = write!(
                pen.0,
                "<circle cx=\"{x:.0}\" cy=\"{y:.0}\" r=\"5\" fill=\"#fff0a0\" opacity=\".22\"/>"
            );
            pen.dot(x, y, 2.0, "#fff6c0");
        }
    }
    if light.season == Season::Autumn {
        for i in 0..26_usize {
            let spot = ((at(i) * 211.0) % w, (at(i) * 89.0) % h);
            let tone = if i % 2 == 0 { "#e9b45a" } else { "#d9895a" };
            pen.turned(spot, (5.0, 2.6), tone, (at(i) * 47.0) % 180.0);
        }
    }
    pen.0
}

/// Nuvens, pássaros e borboletas: o que a brisa move por cima da cena.
#[must_use]
pub fn airborne(light: GardenLight, (w, h): (f32, f32), k: f32) -> Vec<Actor> {
    let hz = horizon(h);
    let puff = light.tint(if light.is_night() {
        "#8796ad"
    } else {
        "#ffffff"
    });
    let mut actors = Vec::new();
    for (at, scale) in [
        ((w * 0.41, hz * 0.6), 0.9),
        ((w * 0.66, hz * 0.24), 0.65),
        ((w * 0.9, hz * 0.55), 0.8),
    ] {
        let mut pen = Pen::default();
        cloud(&mut pen, (0.0, 0.0), scale, &puff);
        actors.push(Actor {
            art: pen.0,
            frame: [-48.0, -30.0, 96.0, 42.0].map(|side| side * scale),
            at,
            turn: 0.0,
            tint: Some(puff.clone()),
            motion: Motion::Wander(80.0 * scale),
        });
    }
    let ink = light.tint("#5d6b6a");
    for (at, wing) in [((w * 0.47, hz * 0.3), 6), ((w * 0.51, hz * 0.45), 5)] {
        let mut pen = Pen::default();
        let bird = format!("M0 0q{wing} -{wing} {0} 0q{wing} -{wing} {0} 0", wing * 2);
        pen.line(&bird, &ink, 1.6);
        actors.push(Actor {
            art: pen.0,
            frame: [-2.0, -8.0, 28.0, 11.0],
            at,
            turn: 0.0,
            tint: Some(ink.clone()),
            motion: Motion::Fly(60.0),
        });
    }
    for (at, scale, color) in [
        ((w * 0.16, h * 0.55), k, "#f2c27d"),
        ((w * 0.83, h * 0.66), k * 0.8, "#b7a2d8"),
    ] {
        let mut pen = Pen::default();
        butterfly(&mut pen, (0.0, 0.0), scale, &light.tint(color));
        actors.push(Actor {
            art: pen.0,
            frame: [-15.0, -15.0, 30.0, 30.0].map(|side| side * scale),
            at,
            turn: 0.0,
            tint: None,
            motion: Motion::Fly(34.0 * k),
        });
    }
    actors
}

/// Cena completa; `beds` recebe os canteiros já desenhados.
#[must_use]
pub fn scenery(
    light: GardenLight,
    (w, h): (f32, f32),
    k: f32,
    (seedlings, ornament): (&[Species], Option<Ornament>),
    beds: &str,
    corners: (f32, &str),
) -> String {
    let hz = horizon(h);
    let mut around = Pen(meadow(light, (w, h), hz));
    props(&mut around, (w, h), hz, k, seedlings);
    around.0.push_str(beds);
    if let Some(ornament) = ornament {
        around.group((w * 0.215, h - 22.0 * k), k * 1.05, |pen| {
            ornaments::draw(pen, ornament);
        });
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}<rect width=\"{w}\" height=\"{h}\" fill=\"url(#sky)\"/>{}{}{}{}</svg>",
        gradients(light),
        sky(light, w, hz),
        light.wash(&around.0),
        air(light, (w, h), hz),
        covered_corners((w, h), corners.0, corners.1),
    )
}

/// Céu e grama simples, para retratos; `ground` é onde a grama começa.
fn backdrop(light: GardenLight, (w, h): (f32, f32), ground: f32) -> Pen {
    let mut pen = Pen::default();
    let _ = write!(
        pen.0,
        "<rect width=\"{w}\" height=\"{h}\" fill=\"url(#sky)\"/>"
    );
    let far = if light.dark { "#40584c" } else { "#c5d8ba" };
    let (y, near) = (h * ground, &light.grass()[0]);
    pen.fill(
        &format!(
            "M0 {y:.1}C{:.1} {:.1} {:.1} {y:.1} {w} {:.1}V{h}H0Z",
            w * 0.25,
            h * (ground - 0.16),
            w * 0.55,
            h * (ground - 0.1)
        ),
        far,
    );
    pen.fill(
        &format!(
            "M0 {y:.1}Q{:.1} {:.1} {w} {y:.1}V{h}H0Z",
            w * 0.5,
            h * (ground - 0.06)
        ),
        near,
    );
    pen
}

/// Retrato de uma planta com céu ao fundo.
#[must_use]
pub fn portrait(
    light: GardenLight,
    (species, stage): (Species, Stage),
    (w, h): (f32, f32),
    corners: (f32, &str),
) -> String {
    let mut pen = backdrop(light, (w, h), 0.8);
    let closer = if stage == Stage::Sprout { 1.7 } else { 1.0 };
    let scale = (h * 0.0062).min(w * 0.0088) * closer;
    pen.group((w / 2.0, h * 0.88), scale, |pen| {
        pen.mound(24.0);
        pen.plant_at(species, stage, light.is_night());
    });
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}{}{}</svg>",
        gradients(light),
        light.wash(&pen.0),
        covered_corners((w, h), corners.0, corners.1)
    )
}

/// O enfeite sozinho no gramado, com lugar para o pet ao lado.
#[must_use]
pub fn ornament_scene(
    light: GardenLight,
    ornament: Option<Ornament>,
    (w, h): (f32, f32),
    corners: (f32, &str),
) -> String {
    let mut pen = backdrop(light, (w, h), 0.68);
    let orb = if light.is_night() {
        "#f4efd8"
    } else {
        "#f2c27d"
    };
    pen.dot(w * 0.8, h * 0.2, h * 0.08, orb);
    if let Some(ornament) = ornament {
        pen.group((w * 0.74, h * 0.88), h / 210.0, |pen| {
            ornaments::draw(pen, ornament);
        });
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}{}{}</svg>",
        gradients(light),
        light.wash(&pen.0),
        covered_corners((w, h), corners.0, corners.1)
    )
}

/// Só o enfeite, com fundo transparente.
#[must_use]
pub fn lone_ornament(ornament: Ornament) -> String {
    let mut pen = Pen::default();
    ornaments::draw(&mut pen, ornament);
    let [x, y, w, h] = ornaments::FRAME;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x} {y} {w} {h}\">{}</svg>",
        pen.0
    )
}

/// Pedaço do jardim atrás da cerca: um canteiro por planta, seis ou mais.
#[must_use]
pub fn patio(
    light: GardenLight,
    (plants, ornament): (&[(Species, Stage)], Option<Ornament>),
    (w, h): (f32, f32),
    corners: (f32, &str),
) -> String {
    let mut pen = backdrop(light, (w, h), 0.34);
    let puff = if light.is_night() {
        "#8796ad"
    } else {
        "#ffffff"
    };
    cloud(&mut pen, (w * 0.2, h * 0.13), 0.8, puff);
    cloud(&mut pen, (w * 0.62, h * 0.2), 0.5, puff);
    let orb = if light.is_night() {
        "#f4efd8"
    } else {
        "#f2c27d"
    };
    pen.dot(w * 0.84, h * 0.14, (h * 0.06).min(22.0), orb);
    fence(&mut pen, w, h * 0.38);
    // Três canteiros de frente, em tantas filas quantas as plantas pedirem, nunca menos de duas.
    let rows = plants.len().div_ceil(3).max(2);
    let reach = 1.12 * at(3 + rows) - 0.2;
    let half = (w * 0.9 / reach).min((h * 0.6 - 18.0) / (reach / 2.0 + 0.05));
    let iso = Iso {
        origin: (w / 2.0 - half * 0.56 * (3.0 - at(rows)), h * 0.4),
        half,
        depth: 9.0,
    };
    let mut order: Vec<(usize, (f32, f32))> = (0..rows * 3)
        .map(|i| (i, (at(i % 3) * 1.12, at(i / 3) * 1.12)))
        .collect();
    order.sort_by(|(_, a), (_, b)| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
    for (index, corner) in order {
        let plot = Plot {
            corner,
            size: (1.0, 1.0),
            soil: Soil::Tilled,
            marked: false,
        };
        bed(&mut pen, iso, &plot);
        let Some((species, stage)) = plants.get(index) else {
            continue;
        };
        let (x, y) = iso.place((corner.0 + 0.5, corner.1 + 0.5));
        pen.group((x, y + 3.0), half / 84.0, |pen| {
            pen.mound(21.0);
            pen.plant(*species, *stage);
        });
    }
    if let Some(ornament) = ornament {
        pen.group((w * 0.88, h * 0.95), h / 330.0, |pen| {
            ornaments::draw(pen, ornament);
        });
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">{}{}{}</svg>",
        gradients(light),
        light.wash(&pen.0),
        covered_corners((w, h), corners.0, corners.1)
    )
}

/// Quadro de uma planta sozinha: `x`, `y`, largura e altura.
pub const PLANT_FRAME: [f32; 4] = [-46.0, -112.0, 92.0, 122.0];

/// Uma planta sem fundo; com `ghost`, só a silhueta nessa cor.
#[must_use]
pub fn lone_plant(
    light: GardenLight,
    (species, stage): (Species, Stage),
    ghost: Option<&str>,
) -> String {
    let mut pen = Pen::default();
    pen.mound(21.0);
    pen.plant_at(species, stage, light.is_night());
    let art = ghost.map_or_else(|| light.wash(&pen.0), |color| silhouette(&pen.0, color));
    // Brotos de perto, para não sumirem no quadro das árvores.
    let [x, y, w, h] = match stage {
        Stage::Sprout => [-23.0, -51.0, 46.0, 61.0],
        _ => PLANT_FRAME,
    };
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x} {y} {w} {h}\">{art}</svg>")
}

fn silhouette(art: &str, color: &str) -> String {
    let mut parts = art.split("\"#");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let _ = write!(out, "\"{color}{}", &part[6..]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_follows_the_clock_and_the_dark_theme_is_night() {
        let noon = GardenLight::at(14, 12, ThemeMode::Light);
        assert_eq!(noon.wash("fill=\"#ffffff\""), "fill=\"#ffffff\"");
        let night = GardenLight::at(14, 12, ThemeMode::Dark);
        assert!(night.is_night());
        assert_ne!(night.wash("fill=\"#ffffff\""), "fill=\"#ffffff\"");
        assert_eq!(noon.season, Season::Summer);
        assert_eq!(
            GardenLight::at(6, 7, ThemeMode::Light).season,
            Season::Winter
        );
    }

    #[test]
    fn a_silhouette_keeps_the_shapes_in_a_single_color() {
        let art = "<path fill=\"#112233\"/><path fill=\"none\" stroke=\"#445566\"/>";
        assert_eq!(
            silhouette(art, "#abcdef"),
            "<path fill=\"#abcdef\"/><path fill=\"none\" stroke=\"#abcdef\"/>"
        );
    }
}
