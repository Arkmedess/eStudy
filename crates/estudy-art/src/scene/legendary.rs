//! Cenas raras e lendárias da faixa da Início: cada uma com um movimento que só ela tem.

use std::f32::consts::TAU;
use std::fmt::Write as _;

use super::{Actor, Brush, H, Motion, noise, plant};

/// Onde a terra encontra a água na aurora.
const SHORE: f32 = 150.0;

impl Brush {
    /// Retângulo da largura inteira com um degradê vertical.
    fn wash(&mut self, id: &str, (top, height): (f32, f32), stops: &[(f32, &str)]) {
        let stops = stops.iter().fold(String::new(), |mut all, (at, color)| {
            let _ = write!(all, "<stop offset=\"{at}\" stop-color=\"{color}\"/>");
            all
        });
        let _ = write!(
            self.art,
            "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">{stops}</linearGradient><rect y=\"{top}\" width=\"{}\" height=\"{height}\" fill=\"url(#{id})\"/>",
            self.bleed()
        );
    }

    /// Peça de várias cores.
    fn figure(&mut self, art: String, at: (f32, f32), frame: [f32; 4], motion: Motion) {
        self.actors.push(Actor {
            art,
            frame,
            at,
            turn: 0.0,
            tint: None,
            motion,
        });
    }
}

/// Uma faixa de luz da aurora.
struct Curtain {
    base: f32,
    height: f32,
    phase: f32,
    /// Cor junto ao chão e cor da ponta.
    tints: [&'static str; 2],
    strength: f32,
    reach: f32,
}

impl Curtain {
    /// Colunas finas que sobem de uma linha ondulada; `low` é a parte de baixo, mais acesa.
    fn draw(&self, b: &mut Brush, id: &str, low: bool) {
        let tint = self.tints[usize::from(!low)];
        let strength = self.strength;
        let stops = if low {
            [
                (0.0, 0.0),
                (0.45, strength * 0.35),
                (0.88, strength),
                (1.0, 0.0),
            ]
        } else {
            [
                (0.0, 0.0),
                (0.3, strength * 0.7),
                (0.62, strength * 0.5),
                (1.0, 0.0),
            ]
        };
        let stops = stops.iter().fold(String::new(), |mut all, (at, alpha)| {
            let _ = write!(
                all,
                "<stop offset=\"{at}\" stop-color=\"{tint}\" stop-opacity=\"{alpha:.2}\"/>"
            );
            all
        });
        let mut art = format!(
            "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">{stops}</linearGradient>"
        );
        let step = 15.0;
        let mut x = -45.0;
        while x < b.width + 45.0 {
            let t = x / 1300.0 * TAU;
            let foot = self.base
                + 15.0 * (t * 1.25 + self.phase).sin()
                + 7.0 * (t * 2.7 + self.phase * 2.0).sin();
            let tall = self.height * (0.72 + 0.28 * (t * 3.1 + self.phase).sin());
            let glow = 0.62 + 0.38 * (t * 6.0 + self.phase).sin();
            let _ = write!(
                art,
                "<rect x=\"{x:.0}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{tall:.1}\" fill=\"url(#{id})\" opacity=\"{glow:.2}\"/>",
                foot - tall,
                step + 0.3
            );
            x += step;
        }
        let top = self.base - self.height - 24.0;
        let frame = [-46.0, top, b.width + 92.0, self.height + 48.0];
        b.actor(art, (0.0, 0.0), frame, (tint, Motion::Curtain(self.reach)));
    }
}

/// Noite boreal: três cortinas de luz sobre um lago gelado e uma cabana acesa.
pub(super) fn draw_aurora(b: &mut Brush) {
    b.dark = true;
    b.wash(
        "night",
        (0.0, H),
        &[
            (0.0, "#060d26"),
            (0.45, "#10264a"),
            (0.8, "#1f4a63"),
            (1.0, "#2c6a70"),
        ],
    );
    b.stars(70);
    let curtains = [
        Curtain {
            base: 92.0,
            height: 78.0,
            phase: 4.0,
            tints: ["#b58cff", "#ff7fc0"],
            strength: 0.5,
            reach: 22.0,
        },
        Curtain {
            base: 124.0,
            height: 104.0,
            phase: 0.4,
            tints: ["#5cf0b0", "#8a6cff"],
            strength: 0.72,
            reach: -30.0,
        },
        Curtain {
            base: 138.0,
            height: 84.0,
            phase: 2.2,
            tints: ["#7dffcf", "#58b8ff"],
            strength: 0.6,
            reach: 38.0,
        },
    ];
    for (index, curtain) in (0_u8..).zip(curtains) {
        curtain.draw(b, &format!("high{index}"), false);
        curtain.draw(b, &format!("low{index}"), true);
    }
    // As cortinas se mexem por trás da terra: o relevo também precisa ser peça.
    b.shore();
    b.lake();
}

impl Brush {
    /// Montanhas nevadas, pinheiros e a cabana.
    fn shore(&mut self) {
        let sky = std::mem::take(&mut self.art);
        self.land(
            "M0 128L90 96L150 118L262 74L352 112L430 92L560 130L720 100L820 122L980 78L1090 116L1190 98L1330 128L1480 70L1590 112L1690 90L1800 118V152H0Z",
            "#17324a",
        );
        self.land(
            "M262 74L226 88L250 87L262 95L284 86L310 95ZM980 78L948 90L968 89L984 98L1004 88L1030 96ZM1480 70L1440 87L1464 85L1482 95L1504 84L1530 87ZM90 96L66 105L86 104L98 109L114 106Z",
            "#d5f5ea",
        );
        self.land(
            "M0 140C240 118 520 146 860 132S1500 122 1800 138V152H0Z",
            "#10263a",
        );
        let mut trees = Vec::new();
        let mut x = -6.0;
        let mut index = 0_u16;
        while x < self.width + 20.0 {
            let share = x / self.width;
            // Clareira em volta da cabana.
            if !(0.6..0.72).contains(&share) {
                let edge = (share - 0.5).abs() * 34.0;
                let rise = 20.0 + edge + noise(index + 5) * 20.0;
                trees.push(((x, SHORE + 1.0 + noise(index + 60) * 2.0), rise));
            }
            x += 13.0 + noise(index + 9) * 24.0;
            index += 1;
        }
        plant(self, &trees, "#081826", None);
        let cabin = self.width * 0.655;
        let _ = write!(
            self.art,
            "<g transform=\"translate({cabin} {SHORE})\"><path d=\"M0 1v-17l18-13l18 13v17Z\" fill=\"#1a1420\"/><path d=\"M26-23v-10h5v14Z\" fill=\"#1a1420\"/><path d=\"M-5-13l23-17l23 17l-3 4l-20-14.500l-20 14.500Z\" fill=\"#cfe9ea\"/><path d=\"M12 1v-12h12v12Z\" fill=\"#ffc968\"/><path d=\"M18 1v-12M12-5h12\" stroke=\"#1a1420\" stroke-width=\"1.200\"/></g>"
        );
        let land = std::mem::replace(&mut self.art, sky);
        let frame = [0.0, 60.0, self.bleed(), 96.0];
        self.figure(land, (0.0, 0.0), frame, Motion::Still);
        let window = "<circle r=\"24\" fill=\"#ffc968\" opacity=\".14\"/><circle r=\"14\" fill=\"#ffc968\" opacity=\".22\"/>";
        self.actor(
            window.into(),
            (cabin + 18.0, SHORE - 5.0),
            [-25.0, -25.0, 50.0, 50.0],
            ("#ffc968", Motion::Twinkle(1.3)),
        );
        self.actor(
            "<path d=\"M0 0q-7-8 0-16t0-14\" fill=\"none\" stroke=\"#9fc6d6\" stroke-width=\"4\" stroke-linecap=\"round\" opacity=\".6\"/>".into(),
            (cabin + 28.5, SHORE - 36.0),
            [-9.0, -34.0, 18.0, 36.0],
            ("#9fc6d6", Motion::Rise),
        );
    }

    /// Lago com o reflexo das luzes.
    fn lake(&mut self) {
        let sky = std::mem::take(&mut self.art);
        let depth = H - SHORE;
        self.wash(
            "lake",
            (SHORE, depth),
            &[(0.0, "#2f8a83"), (0.35, "#1f5a72"), (1.0, "#0a1a38")],
        );
        let cabin = self.width * 0.655;
        let _ = write!(
            self.art,
            "<path d=\"M{} {SHORE}h14l3 26h-20Z\" fill=\"#ffc968\" opacity=\".28\"/><path d=\"M0 {SHORE}H{}\" stroke=\"#c9fff0\" stroke-width=\"1.200\" opacity=\".45\"/>",
            cabin + 11.0,
            self.bleed()
        );
        self.land(
            "M0 200V186Q90 176 190 188T420 200ZM1800 200V182Q1690 176 1590 190T1380 200Z",
            "#061019",
        );
        let water = std::mem::replace(&mut self.art, sky);
        let frame = [0.0, SHORE - 1.0, self.bleed(), depth + 1.0];
        self.figure(water, (0.0, 0.0), frame, Motion::Still);
        for i in 0..14_u16 {
            let wide = 40.0 + noise(i + 3) * 80.0;
            let at = (
                noise(i + 14) * self.width,
                SHORE + 7.0 + f32::from(i % 7) * 5.6,
            );
            let tint = ["#7dffcf", "#b58cff", "#c9fff0"][usize::from(i % 3)];
            let line = format!(
                "<path d=\"M0 0h{wide}\" stroke=\"{tint}\" stroke-width=\"1.600\" stroke-linecap=\"round\" opacity=\".45\"/>"
            );
            let motion = if i % 2 == 0 {
                Motion::Slide(12.0)
            } else {
                Motion::Twinkle(0.9 + noise(i) * 0.8)
            };
            self.actor(line, at, [-2.0, -2.0, wide + 4.0, 4.0], (tint, motion));
        }
    }
}

/// Coral que se ramifica a partir do pé.
fn coral(b: &mut Brush, seed: u16, (x, y): (f32, f32), size: f32, tints: (&str, &str)) {
    let mut open = vec![(x, y, -TAU / 4.0, 15.0 * size, 5.0 * size, 3_u8)];
    let mut twigs = Vec::new();
    let mut index = seed;
    while let Some((x, y, turn, long, wide, left)) = open.pop() {
        let tip = (x + long * turn.cos(), y + long * turn.sin());
        twigs.push((x, y, tip, wide));
        if left > 0 {
            for lean in [-0.5, 0.45] {
                index += 1;
                let turn = turn + lean + (noise(index) - 0.5) * 0.3;
                open.push((tip.0, tip.1, turn, long * 0.74, wide * 0.78, left - 1));
            }
        }
    }
    for (tint, extra) in [(tints.1, 1.6), (tints.0, 0.0)] {
        for (x, y, tip, wide) in &twigs {
            let _ = write!(
                b.art,
                "<path d=\"M{x:.1} {y:.1}L{:.1} {:.1}\" stroke=\"{tint}\" stroke-width=\"{:.1}\" stroke-linecap=\"round\"/>",
                tip.0,
                tip.1,
                wide + extra
            );
        }
    }
}

/// Peixe de perfil, virado para a direita com `face` positivo.
fn fish(b: &mut Brush, (x, y): (f32, f32), (size, face): (f32, f32), tints: (&str, &str)) {
    let (coat, fin) = tints;
    let art = format!(
        "<g transform=\"scale({} {size})\" stroke=\"#0f3350\" stroke-linejoin=\"round\"><path d=\"M-9 0L-19-8Q-15 0-19 8Z\" fill=\"{fin}\"/><path d=\"M-4-7Q1-14 7-6Z\" fill=\"{fin}\"/><path d=\"M-11 0C-6-10 8-10 14 0C8 10-6 10-11 0Z\" fill=\"{coat}\" stroke-width=\"1.100\"/><path d=\"M0-7Q4 0 0 7M-5-5.500Q-2 0-5 5.500\" fill=\"none\" stroke=\"#fff\" stroke-width=\"1.800\"/><circle cx=\"8.500\" cy=\"-1.800\" r=\"1.600\" fill=\"#0f3350\" stroke=\"none\"/></g>",
        size * face
    );
    let reach = 21.0 * size;
    b.figure(
        art,
        (x, y),
        [-reach, -reach, reach * 2.0, reach * 2.0],
        Motion::Fly(26.0 * size * face),
    );
}

/// Fundo do mar: raios de luz, corais, um cardume e bolhas que sobem.
pub(super) fn draw_reef(b: &mut Brush) {
    let water: [(f32, &str); 3] = if b.dark {
        [(0.0, "#0f4260"), (0.5, "#0b2c47"), (1.0, "#071b30")]
    } else {
        [(0.0, "#c4f1f2"), (0.5, "#83d3e0"), (1.0, "#3d9dbd")]
    };
    b.wash("water", (0.0, H), &water);
    let shine = b.tone("#ffffff", "#7fd8ea");
    for (i, (share, wide, alpha)) in (0_u8..).zip([
        (0.3, 46.0, 0.24),
        (0.46, 74.0, 0.18),
        (0.64, 50.0, 0.24),
        (0.86, 82.0, 0.18),
    ]) {
        let alpha = if b.dark { alpha * 0.45 } else { alpha };
        let ray = format!(
            "<linearGradient id=\"ray{i}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{shine}\" stop-opacity=\"{alpha}\"/><stop offset=\"1\" stop-color=\"{shine}\" stop-opacity=\"0\"/></linearGradient><path d=\"M0-4H{wide}L{} 190H-150Z\" fill=\"url(#ray{i})\"/>",
            wide - 60.0
        );
        b.actor(
            ray,
            (b.width * share, 0.0),
            [-150.0, -4.0, wide + 152.0, 194.0],
            (shine, Motion::Twinkle(0.7 + f32::from(i) * 0.17)),
        );
    }
    b.land(
        "M0 150C140 128 260 160 420 146S700 120 860 148S1180 164 1340 140S1640 130 1800 150V200H0Z",
        b.tone("#5fb3c8", "#0f3a55"),
    );
    b.land(
        "M0 178Q220 162 460 176T920 172T1380 178T1800 170V200H0Z",
        b.tone("#ecd9a4", "#5d5a55"),
    );
    b.land(
        "M0 190Q300 180 640 190T1240 188T1800 186V200H0Z",
        b.tone("#d9bd82", "#45444a"),
    );
    let (rock, moss) = (b.tone("#7f9fae", "#28465a"), b.tone("#a3c0c9", "#35596e"));
    for (share, size) in [
        (0.38, 1.0),
        (0.585, 0.8),
        (0.79, 1.3),
        (0.945, 1.1),
        (0.055, 0.9),
    ] {
        let _ = write!(
            b.art,
            "<g transform=\"translate({} 190) scale({size})\"><path d=\"M-34 2C-34-14-20-18-12-15C-8-28 12-28 16-13C28-15 34-6 34 2Z\" fill=\"{rock}\"/><path d=\"M-10-13C-6-24 8-24 13-13Q2-17-10-13ZM-30-5Q-24-14-14-12Q-24-9-30-5Z\" fill=\"{moss}\"/></g>",
            b.width * share
        );
    }
    for (share, tint) in [(0.49, "#ff8a5c"), (0.77, "#ffb0c4"), (0.13, "#ffcf6b")] {
        let _ = write!(
            b.art,
            "<path transform=\"translate({} 193) scale(.8)\" d=\"M0-9L2.600-3L9-2.600L4 1.600L6 8L0 4.500L-6 8L-4 1.600L-9-2.600L-2.600-3Z\" fill=\"{tint}\" stroke=\"{tint}\" stroke-width=\"3\" stroke-linejoin=\"round\"/>",
            b.width * share
        );
    }
    let tints = [
        ("#ff8a7a", "#b0453f"),
        ("#ffb25e", "#b0661f"),
        ("#d886e0", "#7d3f8c"),
        ("#ff8fb0", "#a8446a"),
    ];
    for (i, (share, size)) in (0_u16..).zip([
        (0.03, 1.5),
        (0.335, 0.9),
        (0.4, 1.2),
        (0.6, 1.3),
        (0.665, 0.8),
        (0.93, 1.6),
        (0.985, 1.0),
    ]) {
        let foot = (b.width * share, 188.0);
        coral(b, i * 40, foot, size, tints[usize::from(i % 4)]);
    }
    b.weeds();
    b.shoal();
}

impl Brush {
    /// Algas que balançam presas à areia.
    fn weeds(&mut self) {
        let (leaf, vein) = (
            self.tone("#3fae7a", "#2c7a62"),
            self.tone("#2a8a62", "#1d5a4c"),
        );
        for (i, share) in (0_u16..).zip([
            0.075, 0.084, 0.093, 0.362, 0.37, 0.435, 0.555, 0.564, 0.7, 0.708, 0.716, 0.805, 0.88,
            0.888, 0.962,
        ]) {
            let tall = 44.0 + noise(i + 6) * 34.0;
            let tint = if i % 2 == 0 { leaf } else { vein };
            let drift = |up: f32| 5.0 * (up * 5.5 + f32::from(i)).sin() * up;
            let mut edge = String::from("M-3 0");
            let mut right = String::new();
            for step in 1..=8_u8 {
                let up = f32::from(step) / 8.0;
                let (x, y) = (drift(up), -tall * up);
                let half = 3.4 * (1.0 - up * up) + 0.3;
                let _ = write!(edge, "L{:.1} {y:.1}", x - half);
                right.insert_str(0, &format!("L{:.1} {y:.1}", x + half));
            }
            let blade = format!("<path d=\"{edge}{right}L3 0Z\" fill=\"{tint}\"/>");
            self.actor(
                blade,
                (self.width * share, 192.0),
                [-14.0, -tall - 2.0, 28.0, tall * 2.0 + 4.0],
                (tint, Motion::Sway(1.0 + noise(i) * 0.5)),
            );
        }
    }

    fn shoal(&mut self) {
        let wide = self.width;
        for (share, y, size, face, tints) in [
            (0.315, 128.0, 1.25, 1.0, ("#ff9a4d", "#ffd08a")),
            (0.47, 152.0, 0.8, -1.0, ("#ffe07a", "#fff3c0")),
            (0.52, 44.0, 0.95, 1.0, ("#ff9a4d", "#ffd08a")),
            (0.66, 118.0, 1.1, -1.0, ("#b79bff", "#e3d6ff")),
            (0.7, 38.0, 0.7, -1.0, ("#ff8fb0", "#ffd0dd")),
            (0.735, 52.0, 0.7, -1.0, ("#ff8fb0", "#ffd0dd")),
            (0.725, 28.0, 0.6, -1.0, ("#ff8fb0", "#ffd0dd")),
        ] {
            fish(self, (wide * share, y), (size, face), tints);
        }
        let glow = self.tone("#ffffff", "#a9ecf5");
        for i in 0..20_u16 {
            let r = 2.0 + noise(i + 31) * 3.6;
            let bubble = format!(
                "<circle r=\"{r:.1}\" fill=\"{glow}\" fill-opacity=\".22\" stroke=\"{glow}\" stroke-width=\"1\"/><circle cx=\"{0:.1}\" cy=\"{0:.1}\" r=\"{1:.1}\" fill=\"{glow}\"/>",
                r * -0.35,
                r * 0.26
            );
            let reach = r + 1.0;
            self.actor(
                bubble,
                (noise(i + 4) * wide, noise(i + 77) * 185.0),
                [-reach, -reach, reach * 2.0, reach * 2.0],
                (glow, Motion::Float(H)),
            );
        }
    }
}

/// Terra irregular desenhada a mão, com `points` lados.
fn island((x, y): (f32, f32), (wide, tall): (f32, f32), seed: u16) -> String {
    let points = 30_u16;
    let shore = |i: u16| {
        let i = i % points;
        let (sin, cos) = (f32::from(i) / f32::from(points) * TAU).sin_cos();
        let reach = 0.8 + 0.3 * noise(seed + i);
        (x + wide * reach * cos, y + tall * reach * sin)
    };
    let between = |i: u16| {
        let (from, to) = (shore(i), shore(i + 1));
        (from.0.midpoint(to.0), from.1.midpoint(to.1))
    };
    let start = between(0);
    let mut path = format!("M{:.1} {:.1}", start.0, start.1);
    for i in 1..=points {
        let (bay, next) = (shore(i), between(i));
        let _ = write!(
            path,
            "Q{:.1} {:.1} {:.1} {:.1}",
            bay.0, bay.1, next.0, next.1
        );
    }
    path + "Z"
}

/// Carta náutica: ilhas, rota tracejada, um navio, uma serpente e a rosa dos ventos.
pub(super) fn draw_chart(b: &mut Brush) {
    let paper: [(f32, &str); 3] = if b.dark {
        [(0.0, "#3a2b1c"), (0.6, "#2f2318"), (1.0, "#241a11")]
    } else {
        [(0.0, "#fbeecb"), (0.6, "#f1dcab"), (1.0, "#dfbf83")]
    };
    b.wash("paper", (0.0, H), &paper);
    let ink = b.tone("#5e4022", "#d3ad72");
    let faint = b.tone("#a5814c", "#7d6040");
    let red = b.tone("#9c3b2a", "#e07a56");
    let rose = (b.width * 0.835, 100.0);
    // Rumos que saem da rosa e a malha de latitudes.
    let mut lines = String::new();
    for ray in 0..32_u8 {
        let (sin, cos) = (f32::from(ray) / 32.0 * TAU).sin_cos();
        let _ = write!(
            lines,
            "M{:.0} {:.0}l{:.0} {:.0}",
            rose.0,
            rose.1,
            cos * 1600.0,
            sin * 1600.0
        );
    }
    let _ = write!(
        b.art,
        "<path d=\"{lines}\" stroke=\"{red}\" stroke-width=\".7\" opacity=\".22\"/>"
    );
    for row in 1..5_u8 {
        let y = f32::from(row) * 40.0;
        let _ = write!(
            b.art,
            "<path d=\"M0 {y}H{}\" stroke=\"{faint}\" stroke-width=\".7\" stroke-dasharray=\"2 5\" opacity=\".7\"/>",
            b.bleed()
        );
    }
    b.lands(ink, faint);
    b.voyage(rose, (ink, red));
    let _ = write!(
        b.art,
        "<rect x=\"5\" y=\"5\" width=\"{0}\" height=\"190\" rx=\"3\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.600\"/><rect x=\"9\" y=\"9\" width=\"{1}\" height=\"182\" rx=\"2\" fill=\"none\" stroke=\"{faint}\" stroke-width=\"5\" stroke-dasharray=\"26 26\"/>",
        b.width - 10.0,
        b.width - 18.0
    );
}

impl Brush {
    fn lands(&mut self, ink: &str, faint: &str) {
        let ground = self.tone("#e9d09a", "#4a3823");
        let sea = self.tone("#8fae9f", "#41574f");
        let w = self.width;
        for (seed, share, y, wide, tall) in [
            (11, 0.0, 176.0, 150.0, 46.0),
            (47, 0.4, 40.0, 62.0, 22.0),
            (83, 0.72, 172.0, 96.0, 30.0),
            (131, 0.985, 60.0, 120.0, 62.0),
        ] {
            let shape = island((w * share, y), (wide, tall), seed);
            // A água encosta na costa em três linhas cada vez mais claras.
            for (width, alpha) in [(17.0, 0.14), (11.0, 0.2), (6.0, 0.3)] {
                let _ = write!(
                    self.art,
                    "<path d=\"{shape}\" fill=\"none\" stroke=\"{sea}\" stroke-width=\"{width}\" stroke-linejoin=\"round\" opacity=\"{alpha}\"/>"
                );
            }
            let _ = write!(
                self.art,
                "<path d=\"{shape}\" fill=\"{ground}\" stroke=\"{ink}\" stroke-width=\"1.300\" stroke-linejoin=\"round\"/>"
            );
        }
        let mut marks = String::new();
        for (share, y) in [
            (0.03, 164.0),
            (0.05, 172.0),
            (0.016, 176.0),
            (0.385, 42.0),
            (0.7, 170.0),
            (0.74, 176.0),
            (0.955, 40.0),
            (0.975, 58.0),
            (0.95, 74.0),
        ] {
            let _ = write!(marks, "M{:.0} {y}l8-13l8 13m-5-8l3 8", w * share);
        }
        let _ = write!(
            self.art,
            "<path d=\"{marks}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.300\" stroke-linejoin=\"round\"/>"
        );
        for (share, y) in [(0.075, 178.0), (0.415, 34.0), (0.72, 164.0), (0.935, 56.0)] {
            let _ = write!(
                self.art,
                "<path d=\"M{0:.0} {y}v-5M{1:.0} {2}v-5\" stroke=\"{ink}\" stroke-width=\"1.200\"/><circle cx=\"{0:.0}\" cy=\"{3}\" r=\"4\" fill=\"{faint}\"/><circle cx=\"{1:.0}\" cy=\"{4}\" r=\"4\" fill=\"{faint}\"/>",
                w * share,
                w * share + 9.0,
                y + 3.0,
                y - 8.0,
                y - 5.0
            );
        }
    }

    fn voyage(&mut self, rose: (f32, f32), (ink, red): (&'static str, &'static str)) {
        let w = self.width;
        let paper = self.tone("#fdf4dc", "#4b3924");
        let (goal, start) = (w * 0.735, w * 0.41);
        let _ = write!(
            self.art,
            "<path d=\"M{start:.0} 58C{:.0} 150 {:.0} 176 {:.0} 150S{:.0} 30 {:.0} 66S{:.0} 132 {goal:.0} 160\" fill=\"none\" stroke=\"{red}\" stroke-width=\"2.400\" stroke-dasharray=\"8 7\" stroke-linecap=\"round\"/><path d=\"M{} 154l12 12m0-12l-12 12\" stroke=\"{red}\" stroke-width=\"3.600\" stroke-linecap=\"round\"/>",
            w * 0.4,
            w * 0.46,
            w * 0.5,
            w * 0.6,
            w * 0.665,
            w * 0.7,
            goal - 6.0
        );
        let mut art = format!(
            "<circle r=\"42\" fill=\"{paper}\" stroke=\"{ink}\" stroke-width=\"1.500\"/><circle r=\"36\" fill=\"none\" stroke=\"{ink}\" stroke-width=\".8\" stroke-dasharray=\"1.500 4\"/>"
        );
        for step in 0..8_u8 {
            let long = if step % 2 == 0 { 38.0 } else { 24.0 };
            let turn = f32::from(step) * 45.0;
            let tint = if step % 2 == 0 { red } else { ink };
            let _ = write!(
                art,
                "<g transform=\"rotate({turn})\" stroke=\"{ink}\" stroke-width=\".8\"><path d=\"M0-{long}L6-6L0 0Z\" fill=\"{tint}\"/><path d=\"M0-{long}L-6-6L0 0Z\" fill=\"{paper}\"/></g>"
            );
        }
        self.figure(art, rose, [-43.0, -43.0, 86.0, 86.0], Motion::Sway(0.6));
        for (i, share) in (0_u16..).zip([0.32, 0.36, 0.44, 0.47, 0.62, 0.5, 0.79, 0.885]) {
            let y = [72.0, 150.0, 172.0, 34.0, 178.0, 26.0, 40.0, 172.0][usize::from(i)];
            self.actor(
                format!(
                    "<path d=\"M0 0q5-6 10 0t10 0t10 0\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.500\" stroke-linecap=\"round\"/>"
                ),
                (w * share, y),
                [-2.0, -6.0, 34.0, 12.0],
                (ink, Motion::Slide(6.0)),
            );
        }
        let serpent = self.tone("#5f8f82", "#7fae9c");
        for (i, (dx, art)) in (0_u8..).zip([
            (
                0.0,
                "M-14 6C-14-10-2-20 8-16C16-13 16-4 9-5C4-6 5-10 2-9C-3-7-3 0-3 6Z",
            ),
            (30.0, "M-12 6A12 13 0 0 1 12 6H5A5 6 0 0 0-5 6Z"),
            (56.0, "M-9 6A9 10 0 0 1 9 6H4A4 5 0 0 0-4 6Z"),
            (76.0, "M-5 6Q0-10 12-10Q6-5 8 0Q3-1 2 6Z"),
        ]) {
            let eye = if i == 0 {
                format!("<circle cx=\"8\" cy=\"-11\" r=\"1.400\" fill=\"{paper}\"/>")
            } else {
                String::new()
            };
            self.figure(
                format!("<path d=\"{art}\" fill=\"{serpent}\" stroke=\"{ink}\" stroke-width=\"1.300\" stroke-linejoin=\"round\"/>{eye}"),
                (w * 0.53 + dx, 168.0),
                [-22.0, -24.0, 44.0, 48.0],
                Motion::Bob,
            );
        }
        self.figure(
            format!(
                "<g stroke=\"{ink}\" stroke-width=\"1.400\" stroke-linejoin=\"round\"><path d=\"M-22 8H22L15 21H-15Z\" fill=\"#8a5a30\"/><path d=\"M-8 8V-22M8 8V-28\" fill=\"none\"/><path d=\"M-8-20Q6-14-6 3Q-20 3-20-2Q-10-8-8-20Z\" fill=\"{paper}\"/><path d=\"M8-26Q24-16 10 4Q0 4-2 0Q8-10 8-26Z\" fill=\"{paper}\"/><path d=\"M8-28l10-4l-10-4Z\" fill=\"{red}\"/></g><path d=\"M-14 13H14\" stroke=\"#f6d08a\" stroke-width=\"1.500\"/>"
            ),
            (w * 0.655, 52.0),
            [-26.0, -40.0, 52.0, 66.0],
            Motion::Sail(34.0),
        );
    }
}

/// Desenho por pontos: cada letra é uma cor da paleta e o ponto vazio é transparente.
fn pixels(rows: &[&str], side: f32, palette: &[(char, &str)]) -> String {
    let mut art = String::new();
    for (row, line) in (0_u8..).zip(rows) {
        for (column, dot) in (0_u8..).zip(line.chars()) {
            let Some((_, color)) = palette.iter().find(|(known, _)| *known == dot) else {
                continue;
            };
            let _ = write!(
                art,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{2:.2}\" height=\"{2:.2}\" fill=\"{color}\"/>",
                f32::from(column) * side,
                f32::from(row) * side,
                side + 0.15
            );
        }
    }
    art
}

const ROBOT: [&str; 14] = [
    ".....Y......",
    ".....H......",
    "..HHHHHHHH..",
    "..HOOOOOOH..",
    "..HOYOOYOH..",
    "..HOOOOOOH..",
    "..HHHHHHHH..",
    "....HHHH....",
    ".CHHCCCCHHC.",
    ".C.HCYYCH.C.",
    "...HHHHHH...",
    "...HH..HH...",
    "...HH..HH...",
    "...CC..CC...",
];
const CRITTER: [&str; 8] = [
    ".X....X.", "..X..X..", ".XXXXXX.", "XXWWWWXX", "XXWOOWXX", "XXXXXXXX", ".XXXXXX.", ".XX..XX.",
];
const COIN: [&str; 7] = [
    "..XXX..", ".XYYYX.", "XYYXYYX", "XYYXYYX", "XYYXYYX", ".XYYYX.", "..XXX..",
];
const CLOUD: [&str; 5] = [
    "....XXXX......",
    "..XXXXXXXXX...",
    ".XXXXXXXXXXXX.",
    "XXXXXXXXXXXXXX",
    ".SSSSSSSSSSSS.",
];

/// Onde o sol do fliperama se põe, em fração da largura.
const SUNSET: f32 = 0.86;

/// Fliperama: sol listrado, chão em perspectiva e um robô que pula moedas.
pub(super) fn draw_arcade(b: &mut Brush) {
    b.dark = true;
    let floor = 152.0;
    b.wash(
        "dusk",
        (0.0, floor + 1.0),
        &[(0.0, "#150f33"), (0.55, "#3a1a66"), (1.0, "#a02f80")],
    );
    for i in 0..90_u16 {
        let at = (
            (noise(i) * b.width / 3.0).floor() * 3.0,
            (noise(i + 51) * 34.0).floor() * 3.0,
        );
        let tint = ["#ffffff", "#7de8ff", "#ffd23f"][usize::from(i % 3)];
        if i % 9 == 0 {
            b.actor(
                format!("<path d=\"M3 0h3v3h3v3h-3v3h-3v-3h-3v-3h3Z\" fill=\"{tint}\"/>"),
                at,
                [0.0, 0.0, 9.0, 9.0],
                (tint, Motion::Twinkle(1.2 + noise(i + 7) * 1.4)),
            );
            continue;
        }
        let _ = write!(
            b.art,
            "<rect x=\"{}\" y=\"{}\" width=\"3\" height=\"3\" fill=\"{tint}\" opacity=\".55\"/>",
            at.0, at.1
        );
    }
    b.sunset(floor);
    b.grid(floor);
    b.players(floor);
}

impl Brush {
    /// Sol em degraus, cortado por faixas, e a cidade de blocos na frente.
    fn sunset(&mut self, floor: f32) {
        let (x, r) = (self.width * SUNSET, 92.0_f32);
        let mut y: f32 = -r;
        while y < 0.0 {
            // As faixas vazias engrossam perto do horizonte.
            let gap = if y > -34.0 {
                2.0 + (y + 34.0) * 0.06
            } else {
                0.0
            };
            let half = ((r * r - y * y).max(0.0).sqrt() / 4.0).round() * 4.0;
            let tint = if y < -60.0 {
                "#ffe27a"
            } else if y < -30.0 {
                "#ff9f5a"
            } else {
                "#ff5f9a"
            };
            let _ = write!(
                self.art,
                "<rect x=\"{:.0}\" y=\"{:.1}\" width=\"{:.0}\" height=\"{:.1}\" fill=\"{tint}\"/>",
                x - half,
                floor + y,
                half * 2.0,
                6.2 - gap
            );
            y += 6.0;
        }
        let mut left = 0.0;
        let mut index = 0_u16;
        while left < self.width {
            let wide = (6.0 + (noise(index + 3) * 8.0).floor()) * 4.0;
            let rise = (4.0 + (noise(index + 33) * 11.0).floor()) * 4.0;
            let center = (left + wide / 2.0 - x).abs();
            // A cidade abre no meio para o sol aparecer.
            let rise = if center < 118.0 { rise.min(16.0) } else { rise };
            let _ = write!(
                self.art,
                "<rect x=\"{left}\" y=\"{}\" width=\"{wide}\" height=\"{rise}\" fill=\"#241052\"/>",
                floor - rise
            );
            let mut light = 0_u16;
            let mut top = floor - rise + 5.0;
            while top < floor - 6.0 {
                let mut at = left + 5.0;
                while at < left + wide - 5.0 {
                    light += 1;
                    if noise(index * 17 + light) > 0.62 {
                        let tint = ["#ff5fa8", "#7de8ff", "#ffd23f"][usize::from(light % 3)];
                        let _ = write!(
                            self.art,
                            "<rect x=\"{at}\" y=\"{top}\" width=\"3\" height=\"3\" fill=\"{tint}\" opacity=\".8\"/>"
                        );
                    }
                    at += 8.0;
                }
                top += 8.0;
            }
            left += wide;
            index += 1;
        }
    }

    fn grid(&mut self, floor: f32) {
        self.wash(
            "floor",
            (floor, H - floor),
            &[(0.0, "#4a1a72"), (1.0, "#1a0f3d")],
        );
        let x = self.width * SUNSET;
        let mut lines = String::new();
        for ray in -40..=40_i16 {
            let _ = write!(
                lines,
                "M{:.0} {floor}L{:.0} {H}",
                x + f32::from(ray) * 24.0,
                x + f32::from(ray) * 78.0
            );
        }
        for y in [floor, floor + 6.0, floor + 14.0, floor + 25.0, floor + 40.0] {
            let _ = write!(lines, "M0 {y}H{}", self.bleed());
        }
        let _ = write!(
            self.art,
            "<path d=\"{lines}\" stroke=\"#ff5fa8\" stroke-width=\"1.300\" opacity=\".75\"/>"
        );
    }

    fn players(&mut self, floor: f32) {
        let w = self.width;
        for (share, y, side) in [(0.36, 30.0, 4.0), (0.68, 22.0, 3.0), (0.87, 40.0, 4.0)] {
            self.figure(
                pixels(&CLOUD, side, &[('X', "#6b3a9c"), ('S', "#50287f")]),
                (w * share, y),
                [0.0, 0.0, side * 14.2, side * 5.2],
                Motion::Wander(46.0),
            );
        }
        let robot = [
            ('H', "#7de8ff"),
            ('O', "#1c1444"),
            ('C', "#ff4f8b"),
            ('Y', "#ffd23f"),
        ];
        self.figure(
            pixels(&ROBOT, 4.0, &robot),
            (w * 0.655, floor - 28.0),
            [0.0, 0.0, 48.2, 56.2],
            Motion::Hop(26.0),
        );
        for step in 0..3_u8 {
            self.figure(
                pixels(&COIN, 3.0, &[('X', "#d98a1c"), ('Y', "#ffd23f")]),
                (
                    w * 0.655 + 66.0 + f32::from(step) * 30.0,
                    floor - 40.0 - 8.0 * f32::from(step % 2),
                ),
                [0.0, 0.0, 21.2, 21.2],
                Motion::Hop(7.0 + f32::from(step) * 2.0),
            );
        }
        for (share, tint) in [(0.355, "#8dff9a"), (0.42, "#ffb14f"), (0.6, "#ff6f8f")] {
            self.figure(
                pixels(
                    &CRITTER,
                    4.0,
                    &[('X', tint), ('W', "#ffffff"), ('O', "#1c1444")],
                ),
                (w * share, floor - 6.0),
                [0.0, 0.0, 32.2, 32.2],
                Motion::Slide(20.0),
            );
        }
    }
}
