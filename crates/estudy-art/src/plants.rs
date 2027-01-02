//! As plantas do Jardim em SVG, da semente à árvore cheia.
//!
//! Cada planta nasce na origem, com o pé em `y = 0`, e tem até 110 de altura.
#![allow(clippy::many_single_char_names)]

use std::fmt::Write as _;

use estudy_domain::{Species, Stage};

use crate::rare_plants;

const LEAF: &str = "#6d9c5e";
const STEM: &str = "#4f7a45";
const BARK: &str = "#8a6446";
const PETAL: &str = "#f7cd63";

/// Marcas do miolo no desenho em andamento; nunca chegam ao SVG pronto.
const INNER: (char, char) = ('\u{2}', '\u{3}');

fn channels(hex: &str) -> [f32; 3] {
    let value = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    let [_, r, g, b] = value.to_be_bytes();
    [r, g, b].map(f32::from)
}

/// Mistura duas cores `#rrggbb`: `0` é a primeira, `1` a segunda.
#[must_use]
pub fn mix(from: &str, to: &str, amount: f32) -> String {
    let (a, b) = (channels(from), channels(to));
    let mut out = String::with_capacity(7);
    out.push('#');
    for (x, y) in a.into_iter().zip(b) {
        let _ = write!(out, "{:02x}", quantize((y - x).mul_add(amount, x)));
    }
    out
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn quantize(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

/// Índice pequeno como coordenada.
#[must_use]
pub fn at(index: usize) -> f32 {
    f32::from(u16::try_from(index).unwrap_or(u16::MAX))
}

/// Traço de desenho: junta as formas num texto SVG.
#[derive(Default)]
pub struct Pen(
    pub String,
    /// Rascunho de planta: guarda as marcas do miolo para o contorno.
    pub(crate) bool,
);

impl Pen {
    /// Forma cheia.
    pub fn fill(&mut self, path: &str, color: &str) {
        let _ = write!(self.0, "<path d=\"{path}\" fill=\"{color}\"/>");
    }

    /// Forma cheia com um fio na borda.
    fn edged(&mut self, path: &str, color: &str, edge: &str) {
        let _ = write!(
            self.0,
            "<path d=\"{path}\" fill=\"{color}\" stroke=\"{edge}\" stroke-width=\"0.7\"/>"
        );
    }

    /// Traço de pontas redondas.
    pub fn line(&mut self, path: &str, color: &str, width: f32) {
        let _ = write!(
            self.0,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"
        );
    }

    /// Círculo cheio.
    pub fn dot(&mut self, x: f32, y: f32, r: f32, color: &str) {
        let _ = write!(
            self.0,
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.1}\" fill=\"{color}\"/>"
        );
    }

    /// Detalhes que ficam dentro da silhueta: não entram no contorno, que assim pesa menos.
    fn inner(&mut self, draw: impl FnOnce(&mut Self)) {
        if !self.1 {
            return draw(self);
        }
        self.0.push(INNER.0);
        draw(self);
        self.0.push(INNER.1);
    }

    /// Elipse cheia.
    pub fn oval(&mut self, (x, y): (f32, f32), (rx, ry): (f32, f32), color: &str) {
        self.turned((x, y), (rx, ry), color, 0.0);
    }

    /// Elipse cheia, girada em graus.
    pub fn turned(&mut self, (x, y): (f32, f32), (rx, ry): (f32, f32), color: &str, turn: f32) {
        let _ = write!(
            self.0,
            "<ellipse cx=\"{x:.1}\" cy=\"{y:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" fill=\"{color}\""
        );
        if turn != 0.0 {
            let _ = write!(self.0, " transform=\"rotate({turn:.0} {x:.1} {y:.1})\"");
        }
        self.0.push_str("/>");
    }

    /// Desenha com a origem em `(x, y)` e na escala dada.
    /// Desenho levado para outro lugar e escala.
    pub fn group(&mut self, (x, y): (f32, f32), scale: f32, draw: impl FnOnce(&mut Self)) {
        let _ = write!(
            self.0,
            "<g transform=\"translate({x:.1} {y:.1}) scale({scale:.3})\">"
        );
        draw(self);
        self.0.push_str("</g>");
    }

    /// Folha com metade clara e metade escura.
    fn leaf(&mut self, (x, y): (f32, f32), len: f32, turn: f32, color: &str, plump: f32) {
        let w = len * plump;
        let _ = write!(
            self.0,
            "<g transform=\"translate({x:.1} {y:.1}) rotate({turn})\">"
        );
        for (side, ink) in [(-w, color.to_string()), (w, mix(color, "#1f3a28", 0.22))] {
            self.fill(
                &format!(
                    "M0 0C{:.1} {:.1} {:.1} {side:.1} {len:.1} 0Z",
                    len * 0.25,
                    side * 1.3,
                    len * 0.72
                ),
                &ink,
            );
        }
        let vein = mix(color, "#ffffff", 0.35);
        self.inner(|pen| pen.line(&format!("M1 0L{:.1} 0", len * 0.7), &vein, 0.7));
        self.0.push_str("</g>");
    }

    /// Lâmina que sai do chão em `x` e termina em `tip`.
    pub(crate) fn blade(&mut self, x: f32, tip: (f32, f32), width: f32, color: &str) {
        let (tx, ty) = tip;
        let middle = f32::midpoint(x, tx) + (tx - x) * 0.1;
        let bend = ty * 0.75;
        self.fill(
            &format!(
                "M{:.1} 0Q{:.1} {bend:.1} {tx:.1} {ty:.1}Q{:.1} {:.1} {:.1} 0Z",
                x - width / 2.0,
                middle - width,
                middle + width * 0.6,
                bend + 4.0,
                x + width / 2.0,
            ),
            color,
        );
    }

    pub(crate) fn stem(
        &mut self,
        from: (f32, f32),
        to: (f32, f32),
        bend: f32,
        width: f32,
        color: &str,
    ) {
        let path = format!(
            "M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}",
            from.0,
            from.1,
            f32::midpoint(from.0, to.0) + bend,
            f32::midpoint(from.1, to.1),
            to.0,
            to.1
        );
        self.line(&path, color, width);
    }

    fn petals(&mut self, (x, y): (f32, f32), count: u8, (len, wide): (f32, f32), ink: (&str, f32)) {
        let (color, offset) = ink;
        let shade = mix(color, "#7a5a3a", 0.08);
        for i in 0..count {
            let turn = f32::from(i).mul_add(360.0 / f32::from(count), offset);
            let (sin, cos) = turn.to_radians().sin_cos();
            let center = (x + cos * len * 0.55, y + sin * len * 0.55);
            let tone = if i % 2 == 0 { color } else { &shade };
            self.turned(center, (len * 0.55, wide), tone, turn);
        }
    }

    fn daisy(&mut self, (x, y): (f32, f32), r: f32) {
        self.petals((x, y), 9, (r * 1.04, r * 0.2), ("#d8cfb9", 20.0));
        self.petals((x, y), 9, (r * 1.08, r * 0.21), ("#fffdf6", 0.0));
        self.inner(|pen| {
            pen.dot(x, y + r * 0.05, r * 0.38, "#c98a2e");
            pen.dot(x, y, r * 0.35, "#f2b948");
            pen.dot(x - r * 0.1, y - r * 0.12, r * 0.14, "#fbe3a4");
        });
    }

    /// Rosa aberta: cinco pétalas em volta e o miolo enrolado.
    fn rose(&mut self, (x, y): (f32, f32), r: f32, color: &str) {
        let (deep, light) = (mix(color, "#6a1f24", 0.34), mix(color, "#fff1e6", 0.34));
        for i in 0..5_u8 {
            let (sin, cos) = f32::from(i).mul_add(72.0, -90.0).to_radians().sin_cos();
            let (dx, dy) = (cos * r * 0.52, sin * r * 0.52);
            self.dot(x + dx, y + dy, r * 0.6, &deep);
            self.dot(x + dx * 0.9, y + dy * 0.9 - r * 0.07, r * 0.54, color);
        }
        self.dot(x, y, r * 0.56, &deep);
        self.dot(x, y - r * 0.06, r * 0.48, color);
        self.line(
            &format!(
                "M{:.1} {y:.1}q{:.1} {:.1} {:.1} 0q{:.1} {:.1} {:.1} {:.1}",
                x - r * 0.34,
                r * 0.3,
                r * 0.5,
                r * 0.64,
                r * -0.1,
                r * -0.5,
                r * -0.52,
                r * -0.16
            ),
            &deep,
            r * 0.13,
        );
        self.dot(x - r * 0.34, y - r * 0.5, r * 0.15, &light);
    }

    pub(crate) fn floret(&mut self, (x, y): (f32, f32), r: f32, color: &str) {
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            self.dot(x + dx * r * 0.62, y + dy * r * 0.62, r * 0.66, color);
        }
        self.dot(x, y, r * 0.34, "#fff3d2");
    }

    pub(crate) fn blossom(&mut self, (x, y): (f32, f32), r: f32, color: &str) {
        for i in 0..5_u8 {
            let (sin, cos) = f32::from(i).mul_add(72.0, -90.0).to_radians().sin_cos();
            self.dot(x + cos * r * 0.62, y + sin * r * 0.62, r * 0.56, color);
        }
        self.dot(x, y, r * 0.38, "#e9a94b");
    }

    /// Copa em camadas: sombra, massa, tufos de folhas e luz.
    pub(crate) fn canopy(&mut self, puffs: &[(f32, f32, f32)], color: &str) {
        let (dark, soft) = (mix(color, "#21382c", 0.3), mix(color, "#21382c", 0.13));
        let (light, glow) = (mix(color, "#fff8dc", 0.24), mix(color, "#fff8dc", 0.46));
        for (x, y, r) in puffs {
            self.dot(x + 1.0, y + 4.0, *r, &dark);
        }
        for (x, y, r) in puffs {
            self.dot(x + 0.6, y + 1.0, *r, &soft);
            self.dot(x - 0.6, y - 0.8, r * 0.93, color);
        }
        self.inner(|pen| {
            for (x, y, r) in puffs {
                pen.dot(x - r * 0.2, y - r * 0.28, r * 0.62, &light);
                pen.dot(x - r * 0.3, y - r * 0.42, r * 0.32, &glow);
                pen.tufts((*x, *y), *r, &soft);
            }
        });
    }

    /// Arquinhos de folhas do lado da sombra.
    fn tufts(&mut self, (x, y): (f32, f32), r: f32, color: &str) {
        let mut path = String::new();
        for (dx, dy) in [(0.08, 0.46), (0.52, 0.1), (-0.44, 0.3)] {
            let w = r * 0.17;
            let _ = write!(
                path,
                "M{:.1} {:.1}q{w:.1} {w:.1} {:.1} 0q{w:.1} {w:.1} {:.1} 0",
                x + dx * r - 2.0 * w,
                y + dy * r,
                2.0 * w,
                2.0 * w,
            );
        }
        self.line(&path, color, (r * 0.09).clamp(0.7, 1.5));
    }

    pub(crate) fn trunk(&mut self, height: f32, wide: f32) {
        let (low, high) = (height * 0.4, height);
        let flare = wide * 1.5;
        self.fill(
            &format!(
                "M{:.1} 3.4Q{:.1} 0 {:.1} -{low:.1}L{:.1} -{high:.1}L{:.1} -{high:.1}L{:.1} -{low:.1}Q{:.1} 0 {flare:.1} 3.4Q{:.1} 1.4 0 3Q{:.1} 1.4 {:.1} 3.4Z",
                -flare,
                wide * -0.7,
                wide * -0.56,
                wide * -0.42,
                wide * 0.42,
                wide * 0.56,
                wide * 0.7,
                wide * 0.6,
                wide * -0.6,
                -flare,
            ),
            BARK,
        );
        self.fill(
            &format!(
                "M{:.1} 2.4Q{:.1} -{:.1} {:.1} -{high:.1}L{:.1} -{high:.1}L{:.1} -{low:.1}Q{:.1} 0 {flare:.1} 3.4Q{:.1} 1.4 {:.1} 2.4Z",
                wide * 0.1,
                wide * 0.02,
                height * 0.5,
                wide * 0.12,
                wide * 0.42,
                wide * 0.56,
                wide * 0.7,
                wide * 0.6,
                wide * 0.1,
            ),
            &mix(BARK, "#2b1d12", 0.26),
        );
        self.line(
            &format!(
                "M{:.1} -{:.1}v-{:.1}M{:.1} -{:.1}v-{:.1}",
                wide * -0.28,
                height * 0.12,
                height * 0.24,
                wide * -0.16,
                height * 0.48,
                height * 0.18
            ),
            &mix(BARK, "#f6dfb8", 0.4),
            (wide * 0.16).max(0.6),
        );
    }

    pub(crate) fn sprout(&mut self, color: &str) {
        self.stem((0.0, 0.0), (0.0, -15.0), 2.0, 2.4, STEM);
        self.leaf((0.0, -13.0), 14.0, -152.0, color, 0.42);
        self.leaf((0.0, -14.0), 14.0, -28.0, color, 0.42);
    }

    /// Terra remexida sob a planta.
    /// Montinho de terra no pé da planta.
    pub fn mound(&mut self, wide: f32) {
        self.oval((0.0, 3.0), (wide, wide * 0.34), "#7d5c42");
        self.oval((-2.0, 1.6), (wide * 0.72, wide * 0.22), "#977253");
        self.oval((wide * 0.4, 3.0), (2.4, 1.4), "#b79a78");
        self.oval((wide * -0.55, 4.0), (2.0, 1.2), "#b79a78");
    }

    /// A planta, com o pé na origem.
    /// A planta de dia.
    pub fn plant(&mut self, species: Species, stage: Stage) {
        self.plant_at(species, stage, false);
    }

    /// A planta como ela fica de dia ou de noite; só a flor-da-lua muda.
    /// A planta; à noite as raras acendem.
    pub fn plant_at(&mut self, species: Species, stage: Stage, night: bool) {
        let mut art = Self(String::new(), true);
        art.parts(species, stage, night);
        self.0
            .push_str(&outline(&silhouette(&art.0), ink_of(species)));
        self.0.push_str(&art.0.replace([INNER.0, INNER.1], ""));
    }

    fn parts(&mut self, species: Species, stage: Stage, night: bool) {
        match species {
            Species::Daisy => daisy(self, stage),
            Species::Tulip => tulip(self, stage),
            Species::Lavender => lavender(self, stage),
            Species::Sunflower => sunflower(self, stage),
            Species::Hydrangea => hydrangea(self, stage),
            Species::Rose => rose_bush(self, stage),
            Species::Ipe => tree(self, stage, &flowering(stage, "#edbb45", "#f9dc7a")),
            Species::Cherry => tree(self, stage, &flowering(stage, "#eaa9ad", "#fbdcd9")),
            Species::Pine => pine(self, stage),
            Species::Lemon => tree(self, stage, &lemon(stage)),
            Species::Cactus => cactus(self, stage),
            Species::Echeveria => echeveria(self, stage),
            Species::Jabuticaba => jabuticaba(self, stage),
            _ => rare_plants::draw(self, species, stage, night),
        }
    }
}

/// O desenho sem o miolo, que o contorno não precisa repetir.
fn silhouette(art: &str) -> String {
    let mut out = String::with_capacity(art.len());
    let mut depth = 0_u8;
    for piece in art.split_inclusive([INNER.0, INNER.1]) {
        let body = piece.trim_end_matches([INNER.0, INNER.1]);
        if depth == 0 {
            out.push_str(body);
        }
        if piece.ends_with(INNER.0) {
            depth += 1;
        } else if piece.ends_with(INNER.1) {
            depth = depth.saturating_sub(1);
        }
    }
    out
}

/// Cor do contorno: escura, mas da família da planta.
const fn ink_of(species: Species) -> &'static str {
    match species {
        Species::Ipe | Species::Sunflower => "#6b4a1c",
        Species::Cherry => "#7a4350",
        Species::Maple => "#5e2418",
        Species::Lavender | Species::Wisteria => "#4a3f66",
        Species::Cosmic => "#241f52",
        Species::Constellation => "#5a6aa0",
        Species::Crown => "#4f5a2c",
        Species::Christmas => "#17402f",
        _ => "#2c4a35",
    }
}

/// O mesmo desenho numa cor só e um pouco maior, para ficar atrás e virar contorno.
fn outline(art: &str, ink: &str) -> String {
    const EXTRA: f32 = 2.0;
    let mut out =
        format!("<g stroke=\"{ink}\" stroke-width=\"{EXTRA}\" stroke-linejoin=\"round\">");
    let mut rest = art;
    loop {
        let color = rest.find("\"#");
        let width = rest.find("stroke-width=\"");
        match (color, width) {
            (Some(c), w) if w.is_none_or(|w| c < w) => {
                out.push_str(&rest[..=c]);
                out.push_str(ink);
                rest = &rest[c + 8..];
            }
            (_, Some(w)) => {
                let start = w + "stroke-width=\"".len();
                let end = start + rest[start..].find('"').unwrap_or(0);
                let thick = rest[start..end].parse::<f32>().unwrap_or(0.0) + EXTRA;
                let _ = write!(out, "{}{thick:.1}", &rest[..start]);
                rest = &rest[end..];
            }
            _ => break,
        }
    }
    out.push_str(rest);
    out.push_str("</g>");
    out
}

struct Crown {
    leaves: &'static str,
    bloom: Option<&'static str>,
    fruit: Option<&'static str>,
}

fn flowering(stage: Stage, crown: &'static str, bloom: &'static str) -> Crown {
    let open = stage >= Stage::Formed;
    Crown {
        leaves: if open { crown } else { "#8db062" },
        bloom: open.then_some(bloom),
        fruit: None,
    }
}

const fn lemon(stage: Stage) -> Crown {
    let (bloom, fruit) = match stage {
        Stage::Formed => (Some("#fdf8ea"), Some("#b9d169")),
        Stage::Full => (None, Some("#f3cd4e")),
        Stage::Sprout | Stage::Young => (None, None),
    };
    Crown {
        leaves: "#6c9c58",
        bloom,
        fruit,
    }
}

fn tree(pen: &mut Pen, stage: Stage, crown: &Crown) {
    if stage == Stage::Sprout {
        pen.sprout("#8ab86f");
        return;
    }
    if stage == Stage::Young {
        pen.trunk(34.0, 3.4);
        pen.stem((0.0, -22.0), (-9.0, -34.0), -2.0, 2.0, BARK);
        pen.canopy(
            &[(0.0, -44.0, 13.0), (-11.0, -36.0, 8.0), (10.0, -38.0, 8.0)],
            crown.leaves,
        );
        return;
    }
    let big = stage == Stage::Full;
    let k = if big { 1.0 } else { 0.82 };
    let mut puffs = vec![
        (-23.0, -55.0, 15.0),
        (23.0, -57.0, 15.0),
        (-14.0, -74.0, 17.0),
        (14.0, -76.0, 17.0),
        (0.0, -60.0, 19.0),
        (0.0, -90.0, 15.0),
    ];
    if big {
        puffs.extend([
            (-31.0, -68.0, 12.0),
            (31.0, -72.0, 12.0),
            (-8.0, -95.0, 11.0),
            (14.0, -92.0, 10.0),
        ]);
    }
    let puffs: Vec<_> = puffs
        .into_iter()
        .map(|(x, y, r): (f32, f32, f32)| (x * k, y * k, r * k))
        .collect();
    pen.trunk(46.0 * k, 6.0 * k);
    pen.group((0.0, 0.0), k, |pen| {
        pen.line("M0 -30Q-10 -42 -18 -52M0 -36Q10 -46 17 -56", BARK, 3.0);
    });
    pen.canopy(&puffs, crown.leaves);
    for (i, (x, y, r)) in puffs.iter().enumerate() {
        if let Some(bloom) = crown.bloom {
            pen.inner(|pen| {
                pen.blossom((x - r * 0.35, y + r * 0.1), 3.4 * k, bloom);
                pen.blossom((x + r * 0.4, y - r * 0.35), 3.0 * k, bloom);
                if i % 2 == 1 {
                    pen.blossom((x + r * 0.1, y + r * 0.5), 2.8 * k, bloom);
                }
            });
        }
        if let Some(fruit) = crown.fruit.filter(|_| i % 2 == 0) {
            let spot = (x + r * 0.2, y + r * 0.25);
            pen.turned(spot, (3.6 * k, 4.4 * k), fruit, 20.0);
            pen.dot(x + r * 0.05, y + r * 0.1, 1.3 * k, "#fff2b0");
        }
    }
    if let Some(bloom) = crown.bloom.filter(|_| big) {
        for (x, y) in [
            (-24.0, 0.0),
            (-14.0, 4.0),
            (19.0, 2.0),
            (29.0, -2.0),
            (7.0, 6.0),
        ] {
            pen.turned((x, y), (2.8, 1.6), bloom, x * 3.0);
        }
    }
}

fn daisy(pen: &mut Pen, stage: Stage) {
    let (leaves, len, heads): (usize, f32, &[(f32, f32, f32)]) = match stage {
        Stage::Sprout => return pen.sprout("#8ab86f"),
        Stage::Young => (4, 22.0, &[]),
        Stage::Formed => (
            5,
            24.0,
            &[(-15.0, -42.0, 8.0), (13.0, -52.0, 9.0), (2.0, -30.0, 7.0)],
        ),
        Stage::Full => (
            6,
            26.0,
            &[
                (-21.0, -44.0, 9.0),
                (15.0, -58.0, 11.0),
                (0.0, -72.0, 10.0),
                (24.0, -34.0, 8.0),
                (-6.0, -32.0, 8.0),
            ],
        ),
    };
    for turn in [-160.0, -20.0, -145.0, -38.0, -118.0, -62.0]
        .into_iter()
        .take(leaves)
    {
        pen.leaf((0.0, 0.0), len, turn, "#73a362", 0.25);
    }
    for (x, y, r) in heads {
        pen.stem((0.0, 0.0), (*x, *y), x * 0.3, 2.0, STEM);
        pen.daisy((*x, *y), *r);
    }
    if stage == Stage::Young {
        pen.stem((0.0, 0.0), (0.0, -34.0), 0.0, 2.0, STEM);
        pen.oval((0.0, -34.0), (5.0, 6.5), "#f4ecd4");
        pen.leaf((0.0, -28.0), 9.0, -120.0, LEAF, 0.32);
    }
}

fn tulip_cup(pen: &mut Pen, (x, y): (f32, f32), scale: f32, color: &str) {
    pen.group((x, y), scale, |pen| {
        pen.fill(
            "M-11 -12C-13 2 -7 8 0 8C7 8 13 2 11 -12C7 -8 5 -8 4 -6C3 -12 1 -16 0 -17C-1 -16 -3 -12 -4 -6C-5 -8 -7 -8 -11 -12Z",
            color,
        );
        pen.fill(
            "M0 -17C-1 -16 -6 -9 -5 -2C-4 5 -2 8 0 8C7 8 13 2 11 -12C7 -8 5 -8 4 -6C3 -12 1 -16 0 -17Z",
            &mix(color, "#6a2414", 0.14),
        );
        pen.fill(
            "M-8 -6C-8 0 -6 4 -3 6C-6 2 -6 -3 -8 -6Z",
            &mix(color, "#ffffff", 0.5),
        );
    });
}

fn tulip(pen: &mut Pen, stage: Stage) {
    let cups: &[(f32, f32, f32)] = match stage {
        Stage::Sprout => return pen.sprout("#7fb08a"),
        Stage::Young => &[(0.0, -36.0, 0.55)],
        Stage::Formed => &[(0.0, -54.0, 1.0), (-16.0, -38.0, 0.8)],
        Stage::Full => &[(0.0, -66.0, 1.12), (-20.0, -46.0, 0.95), (19.0, -50.0, 0.9)],
    };
    pen.blade(-2.0, (-24.0, -30.0), 9.0, "#6fa07a");
    pen.blade(2.0, (22.0, -34.0), 9.0, "#5d8d68");
    if stage >= Stage::Formed {
        pen.blade(0.0, (-14.0, -42.0), 7.0, "#83b08a");
        pen.blade(1.0, (13.0, -20.0), 8.0, "#6fa07a");
    }
    for (x, y, scale) in cups {
        let color = match stage {
            Stage::Young => "#b9c98a",
            _ if *x < 0.0 => "#f0b48f",
            _ => "#e58a76",
        };
        pen.stem((0.0, 0.0), (*x, *y), x * 0.2, 2.6, STEM);
        tulip_cup(pen, (*x, y - 4.0), *scale, color);
    }
    pen.blade(0.0, (-19.0, -13.0), 8.0, "#7aab83");
    pen.blade(0.0, (20.0, -11.0), 8.0, "#6a9a74");
}

fn lavender(pen: &mut Pen, stage: Stage) {
    let (tier, spikes, height) = match stage {
        Stage::Sprout => return pen.sprout("#9bb59a"),
        Stage::Young => (2_u8, 3_u8, 38.0),
        Stage::Formed => (3, 5, 54.0),
        Stage::Full => (4, 7, 68.0),
    };
    let grown = f32::from(tier);
    let blades = tier * 5 + 3;
    for i in 0..blades {
        let turn = f32::from(i).mul_add(156.0 / f32::from(blades - 1), -168.0);
        let (sin, cos) = turn.to_radians().sin_cos();
        let len = 15.0 + grown * 2.0 + f32::from(i % 3) * 4.0;
        let color = if i % 2 == 1 { "#7f9f80" } else { "#98b695" };
        pen.blade(0.0, (cos * len, sin * len), 4.6, color);
    }
    let young = stage == Stage::Young;
    let (dark, light, tip) = if young {
        ("#a9bd9a", "#bccbab", "#bccbab")
    } else {
        ("#8e78b8", "#ab98d2", "#c4b3e4")
    };
    for i in 0..spikes {
        let t = f32::from(i) / f32::from(spikes - 1) * 2.0 - 1.0;
        let x = t * (8.0 + grown * 6.0);
        let y = -height + t.abs() * 17.0 + f32::from(i % 2) * 9.0;
        pen.stem((t * 4.0, -6.0), (x, y), t * 6.0, 1.3, "#6f8f62");
        for j in 0..if young { 3_u8 } else { 6 } {
            let (xx, yy) = (x - t * f32::from(j) * 0.7, y + f32::from(j) * 3.4);
            // A espiga afina na ponta.
            let plump = 0.72 + f32::from(j.min(3)) * 0.1;
            pen.turned((xx - 1.6, yy), (2.6 * plump, 1.9), dark, -30.0);
            pen.turned((xx + 1.6, yy + 1.4), (2.6 * plump, 1.9), light, 30.0);
        }
        pen.dot(x, y - 2.0, 1.8, tip);
    }
}

fn sunflower_head(pen: &mut Pen, (x, y): (f32, f32), r: f32) {
    pen.petals((x, y), 14, (r * 1.65, r * 0.34), ("#eaa93f", 13.0));
    pen.petals((x, y), 14, (r * 1.45, r * 0.32), (PETAL, 0.0));
    pen.inner(|pen| {
        pen.dot(x, y, r * 0.74, "#8a5a32");
        pen.dot(x, y, r * 0.5, "#6e4326");
        for i in 0..7_u8 {
            let (sin, cos) = (f32::from(i) * 0.9).sin_cos();
            pen.dot(x + cos * r * 0.34, y + sin * r * 0.34, 1.1, "#b98a52");
        }
    });
}

fn sunflower(pen: &mut Pen, stage: Stage) {
    let h = match stage {
        Stage::Sprout => return pen.sprout("#8ab86f"),
        Stage::Young => 38.0,
        Stage::Formed => 64.0,
        Stage::Full => 82.0,
    };
    pen.stem((0.0, 0.0), (0.0, -h), 5.0, 3.6, STEM);
    pen.leaf((1.0, h * -0.28), 22.0, -160.0, LEAF, 0.42);
    pen.leaf((2.0, h * -0.45), 22.0, -18.0, LEAF, 0.42);
    if stage >= Stage::Formed {
        pen.leaf((2.0, h * -0.66), 17.0, -156.0, "#7fae6c", 0.42);
        pen.leaf((1.0, h * -0.12), 19.0, -12.0, "#5f8c52", 0.42);
    }
    if stage == Stage::Full {
        pen.stem((2.0, h * -0.45), (22.0, h * -0.72), 8.0, 2.4, STEM);
        sunflower_head(pen, (23.0, h * -0.74), 7.0);
    }
    match stage {
        Stage::Formed => sunflower_head(pen, (0.0, -h - 4.0), 11.0),
        Stage::Full => sunflower_head(pen, (0.0, -h - 4.0), 14.0),
        Stage::Sprout | Stage::Young => {
            pen.dot(0.0, -h - 4.0, 8.0, "#7ba45c");
            pen.petals((0.0, -h - 6.0), 7, (9.0, 2.4), ("#efc45a", 190.0));
        }
    }
}

const FULL_SHRUB: [(f32, f32, f32); 6] = [
    (-20.0, -14.0, 15.0),
    (20.0, -14.0, 15.0),
    (0.0, -26.0, 20.0),
    (-12.0, -32.0, 12.0),
    (14.0, -30.0, 12.0),
    (0.0, -10.0, 16.0),
];

fn hydrangea(pen: &mut Pen, stage: Stage) {
    type Head = (f32, f32, f32, &'static str);
    let (leaves, heads): (usize, &[Head]) = match stage {
        Stage::Sprout => return pen.sprout("#7fae6c"),
        Stage::Young => (2, &[]),
        Stage::Formed => (
            3,
            &[
                (-14.0, -28.0, 9.0, "#8fb4d3"),
                (13.0, -24.0, 10.0, "#a79bd4"),
                (1.0, -42.0, 9.0, "#9cc0df"),
            ],
        ),
        Stage::Full => (
            4,
            &[
                (-21.0, -24.0, 11.0, "#8fb4d3"),
                (20.0, -21.0, 11.0, "#a79bd4"),
                (-7.0, -42.0, 12.0, "#9cc0df"),
                (15.0, -41.0, 9.0, "#b7a8dc"),
                (1.0, -16.0, 10.0, "#8fb4d3"),
            ],
        ),
    };
    if stage == Stage::Young {
        let small = [
            (-10.0, -10.0, 11.0),
            (10.0, -10.0, 11.0),
            (0.0, -18.0, 13.0),
        ];
        pen.canopy(&small, LEAF);
    } else {
        pen.canopy(&FULL_SHRUB, LEAF);
    }
    let near = if stage == Stage::Young { 0.62 } else { 1.0 };
    for (turn, x, y) in [
        (-160.0, -26.0, -8.0),
        (-20.0, 26.0, -8.0),
        (-110.0, -9.0, -42.0),
        (-55.0, 15.0, -38.0),
    ]
    .into_iter()
    .take(leaves)
    {
        pen.leaf((x * near, y), 13.0, turn, "#86b473", 0.4);
    }
    for (x, y, r, color) in heads {
        pen.dot(x + 1.0, y + 2.0, *r, &mix(color, "#22304a", 0.28));
        let light = mix(color, "#ffffff", 0.22);
        for (dx, dy) in [
            (0.0, 0.0),
            (-0.6, -0.25),
            (0.6, -0.2),
            (-0.3, 0.55),
            (0.4, 0.52),
            (0.0, -0.65),
        ] {
            let tone = if dy < 0.0 { &light } else { *color };
            pen.floret((x + dx * r, y + dy * r), r * 0.34, tone);
        }
    }
}

fn rose_bush(pen: &mut Pen, stage: Stage) {
    let roses: &[(f32, f32, f32)] = match stage {
        Stage::Sprout => return pen.sprout("#6f9c62"),
        Stage::Young => &[(-7.0, -22.0, 3.6), (9.0, -16.0, 3.4)],
        Stage::Formed => &[(-17.0, -26.0, 7.0), (12.0, -38.0, 7.5), (5.0, -15.0, 6.5)],
        Stage::Full => &[
            (-22.0, -22.0, 7.5),
            (-9.0, -43.0, 8.0),
            (15.0, -40.0, 8.5),
            (22.0, -18.0, 7.0),
            (0.0, -26.0, 9.0),
            (-10.0, -9.0, 6.0),
        ],
    };
    pen.stem((0.0, 0.0), (-18.0, -34.0), -6.0, 2.0, "#6b7a3f");
    pen.stem((0.0, 0.0), (16.0, -40.0), 6.0, 2.0, "#6b7a3f");
    let bush: &[(f32, f32, f32)] = if stage == Stage::Young {
        &[(-9.0, -12.0, 10.0), (9.0, -13.0, 10.0), (0.0, -22.0, 11.0)]
    } else {
        &[
            (-18.0, -17.0, 14.0),
            (18.0, -18.0, 14.0),
            (0.0, -30.0, 18.0),
            (-10.0, -40.0, 10.0),
            (12.0, -38.0, 10.0),
            (0.0, -12.0, 15.0),
        ]
    };
    pen.canopy(bush, "#527f4c");
    for (x, y, r) in roses {
        pen.leaf((*x, y + r * 0.4), r * 1.7, -160.0, "#7aa866", 0.32);
        pen.rose((*x, *y), *r, "#e07d70");
    }
}

fn pine(pen: &mut Pen, stage: Stage) {
    let (tiers, k) = match stage {
        Stage::Sprout => {
            pen.stem((0.0, 0.0), (0.0, -16.0), 0.0, 2.0, "#7a5a3e");
            for i in 0..3_u8 {
                let i = f32::from(i);
                for turn in [-160.0, -20.0] {
                    pen.leaf((0.0, -5.0 - i * 4.0), 9.0 - i, turn, "#5f8c5e", 0.2);
                }
            }
            return pen.leaf((0.0, -14.0), 7.0, -90.0, "#77a472", 0.25);
        }
        Stage::Young => (2_u8, 0.74),
        Stage::Formed => (3, 0.86),
        Stage::Full => (4, 1.0),
    };
    pen.trunk(16.0 * k, 4.0 * k);
    for i in 0..tiers {
        let i = f32::from(i);
        let (y, w, h) = ((-12.0 - i * 19.0) * k, (29.0 - i * 5.0) * k, 29.0 * k);
        let (top, high, low) = (y - h, y - h * 0.45, y - h * 0.15);
        let (a, b, c, d) = (w * 0.3, w * 0.7, w * 0.55, w * 0.33);
        let right = format!(
            "M0 {top:.1}C{a:.1} {high:.1} {b:.1} {low:.1} {w:.1} {y:.1}Q{c:.1} {:.1} {d:.1} {:.1}",
            y - 3.0,
            y + 4.0
        );
        if i > 0.0 {
            pen.oval((0.0, y + 4.0), (w * 0.62, 4.6 * k), "#35593f");
        }
        pen.fill(
            &format!(
                "{right}Q0 {:.1} {:.1} {:.1}Q{:.1} {:.1} {:.1} {y:.1}C{:.1} {low:.1} {:.1} {high:.1} 0 {top:.1}Z",
                y - 2.0, -d, y + 4.0, -c, y - 3.0, -w, -b, -a
            ),
            "#5b8a62",
        );
        pen.fill(
            &format!("{right}Q{:.1} {:.1} 0 {y:.1}Z", w * 0.14, y + 1.0),
            "#447052",
        );
        pen.line(
            &format!(
                "M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}",
                -c,
                y - 6.0 * k,
                -a,
                y - 9.0 * k,
                w * -0.18,
                y - 15.0 * k
            ),
            "#86b182",
            1.6,
        );
    }
    if stage == Stage::Full {
        pen.blossom((0.0, -98.0), 5.0, PETAL);
    }
}

/// Coluna do cacto, com o lado escuro, o friso claro e os espinhos.
fn cactus_column(pen: &mut Pen, w: f32, h: f32) {
    let top = -h;
    let shoulder = top + w;
    pen.fill(
        &format!(
            "M{:.1} 1V{shoulder:.1}Q{:.1} {top:.1} 0 {top:.1}Q{w:.1} {top:.1} {w:.1} {shoulder:.1}V1Z",
            -w, -w
        ),
        "#6fa673",
    );
    pen.fill(
        &format!(
            "M{:.1} 1V{top:.1}Q{w:.1} {top:.1} {w:.1} {shoulder:.1}V1Z",
            w * 0.2
        ),
        "#558a5e",
    );
    pen.line(
        &format!("M{:.1} -1V{shoulder:.1}", w * -0.45),
        "#93c292",
        1.2,
    );
    let mut y = -6.0;
    while y > top + 4.0 {
        let spines = format!(
            "M{:.1} {y:.1}l3 1M{:.1} {:.1}l-3 1",
            -w - 2.0,
            w + 2.0,
            y - 3.0
        );
        pen.line(&spines, "#f3eeda", 0.9);
        y -= 11.0;
    }
}

fn cactus(pen: &mut Pen, stage: Stage) {
    let h = match stage {
        Stage::Sprout => {
            pen.dot(0.0, -6.0, 8.0, "#6fa673");
            pen.dot(-2.0, -8.0, 3.5, "#93c292");
            return pen.line("M-6 -10l-3 -2M6 -10l3 -2M0 -14v-3", "#f3eeda", 1.0);
        }
        Stage::Young => {
            cactus_column(pen, 9.0, 30.0);
            return pen.blossom((0.0, -30.0), 3.6, "#f3b3a6");
        }
        Stage::Formed => 50.0,
        Stage::Full => 66.0,
    };
    let left = format!(
        "M-6 {:.1}H-15Q-20 {:.1} -20 {:.1}V{:.1}",
        h * -0.42,
        h * -0.42,
        h * -0.55,
        h * -0.72
    );
    pen.line(&left, "#6fa673", 10.0);
    if stage == Stage::Full {
        let right = format!(
            "M6 {:.1}H16Q21 {:.1} 21 {:.1}V{:.1}",
            h * -0.3,
            h * -0.3,
            h * -0.45,
            h * -0.62
        );
        pen.line(&right, "#558a5e", 10.0);
    }
    cactus_column(pen, 10.0, h);
    pen.blossom((0.0, -h - 1.0), 5.0, "#ef9d94");
    pen.blossom((-20.0, h * -0.74 - 4.0), 3.4, PETAL);
    if stage == Stage::Full {
        pen.blossom((21.0, h * -0.64 - 4.0), 4.0, "#ef9d94");
        pen.oval((-19.0, -3.0), (9.0, 8.0), "#7bb07c");
        pen.oval((-22.0, -5.0), (4.0, 4.0), "#9bc897");
        pen.blossom((-19.0, -11.0), 3.0, "#f3b3a6");
    }
}

/// Roseta de folhas gordas, das de fora para as do miolo.
fn rosette(pen: &mut Pen, (cx, cy): (f32, f32), size: f32) {
    for (count, len, wide, color, offset, lift) in [
        (9_u8, 1.0, 0.42, "#7fac9e", 8.0, 0.12),
        (8, 0.72, 0.36, "#97c1b0", 30.0, 0.3),
        (6, 0.46, 0.28, "#b2d5c3", 5.0, 0.46),
        (4, 0.23, 0.17, "#cfe6d6", 40.0, 0.56),
    ] {
        let (len, wide, lift) = (len * size, wide * size, lift * size);
        let near = mix(color, "#2f4f4a", 0.14);
        let edge = mix(color, "#24483f", 0.42);
        for i in 0..count {
            let turn = f32::from(i).mul_add(360.0 / f32::from(count), offset);
            let (sin, cos) = turn.to_radians().sin_cos();
            let (x, y) = (cos * len, sin * len * 0.62 - lift);
            let (px, py) = (-sin * wide, cos * wide * 0.62);
            let base = cy - lift * 0.5;
            let leaf = format!(
                "M{cx:.1} {base:.1}Q{:.1} {:.1} {:.1} {:.1}Q{:.1} {:.1} {cx:.1} {base:.1}Z",
                cx + x * 0.6 + px,
                cy + y * 0.6 + py,
                cx + x,
                cy + y,
                cx + x * 0.6 - px,
                cy + y * 0.6 - py,
            );
            pen.edged(&leaf, if sin > 0.0 { &near } else { color }, &edge);
            pen.inner(|pen| {
                pen.dot(
                    cx + x * 0.93,
                    cy + y * 0.93 - lift * 0.03,
                    wide * 0.13,
                    "#d98c8a",
                );
            });
        }
    }
}

fn echeveria(pen: &mut Pen, stage: Stage) {
    match stage {
        Stage::Sprout => rosette(pen, (0.0, -4.0), 11.0),
        Stage::Young => rosette(pen, (0.0, -9.0), 21.0),
        Stage::Formed => {
            rosette(pen, (0.0, -13.0), 31.0);
            pen.stem((8.0, -18.0), (22.0, -40.0), 10.0, 1.6, "#c0806f");
            for i in [0.0, 1.0, 2.0] {
                let bud = (22.0 - i * 3.0, -41.0 + i * 4.0);
                pen.turned(bud, (3.0, 4.0), "#ef9d80", 30.0);
            }
        }
        Stage::Full => {
            rosette(pen, (-22.0, -4.0), 17.0);
            rosette(pen, (4.0, -15.0), 32.0);
            rosette(pen, (26.0, -1.0), 15.0);
            pen.stem((10.0, -22.0), (30.0, -52.0), 14.0, 1.6, "#c0806f");
            for (i, color) in [
                (0.0, PETAL),
                (1.0, "#ef9d80"),
                (2.0, "#ef9d80"),
                (3.0, "#ef9d80"),
            ] {
                let bud = (30.0 - i * 3.0, -53.0 + i * 4.5);
                pen.turned(bud, (3.2, 4.4), color, 30.0);
            }
        }
    }
}

fn jabuticaba(pen: &mut Pen, stage: Stage) {
    let crown = Crown {
        leaves: "#5f8f55",
        bloom: None,
        fruit: None,
    };
    tree(pen, stage, &crown);
    if stage < Stage::Formed {
        return;
    }
    let k = if stage == Stage::Full { 1.0 } else { 0.82 };
    for (x, y) in [
        (-3.0, -12.0),
        (2.0, -19.0),
        (-1.0, -27.0),
        (4.0, -33.0),
        (-4.0, -37.0),
        (-10.0, -44.0),
        (-15.0, -49.0),
        (10.0, -45.0),
        (14.0, -52.0),
        (2.0, -8.0),
    ] {
        pen.dot(x * k, y * k, 3.0 * k, "#3d2a47");
        pen.dot(x * k - 1.0, y * k - 1.0, 0.9 * k, "#b9a6c8");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_mix_between_the_two_ends() {
        assert_eq!(mix("#000000", "#ffffff", 0.0), "#000000");
        assert_eq!(mix("#000000", "#ffffff", 1.0), "#ffffff");
        assert_eq!(mix("#204060", "#406080", 0.5), "#305070");
    }

    #[test]
    fn the_contour_leaves_out_what_is_inside_the_shape() {
        let mut pen = Pen(String::new(), true);
        pen.dot(0.0, 0.0, 9.0, "#111111");
        pen.inner(|pen| {
            pen.dot(0.0, 0.0, 3.0, "#222222");
            pen.inner(|pen| pen.dot(0.0, 0.0, 1.0, "#333333"));
        });
        pen.dot(4.0, 0.0, 9.0, "#444444");
        let outer = silhouette(&pen.0);
        assert!(outer.contains("#111111") && outer.contains("#444444"));
        assert!(!outer.contains("#222222") && !outer.contains("#333333"));

        let mut plant = Pen::default();
        plant.plant(Species::Rose, Stage::Full);
        assert!(!plant.0.contains([INNER.0, INNER.1]));
    }

    #[test]
    fn every_plant_is_balanced_and_changes_as_it_grows() {
        for species in Species::ALL {
            let drawn = Stage::ALL.map(|stage| {
                let mut pen = Pen::default();
                pen.plant(species, stage);
                assert_eq!(pen.0.matches("<g").count(), pen.0.matches("</g>").count());
                assert!(!pen.0.contains("NaN"));
                pen.0
            });
            assert!(drawn.windows(2).all(|pair| pair[0] != pair[1]));
            assert!(drawn.iter().all(|art| art.len() < 24 * 1024));
        }
    }
}
