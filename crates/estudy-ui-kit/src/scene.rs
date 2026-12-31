//! Cenas da faixa da Início que acompanham os temas, montadas em SVG na largura pedida.
//!
//! O fundo é um desenho só; nuvens, ondas, barco, luminárias e pétalas são peças à parte, que a
//! brisa move.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use iced::advanced::svg::Svg;
use iced::widget::canvas::{self, Event, Frame, Geometry};
use iced::widget::svg;
use iced::{Color, Element, Length, Rectangle, Renderer, Theme, mouse};

use crate::motion::{Actor, Breeze, Motion, Sprite};
use crate::theme::{EstudyTheme, ThemeMode};

mod legendary;

/// Onde fica o sol ou a lua, em fração da largura: à esquerda do cartão do clima.
const ORB_X: f32 = 0.56;

/// Altura das cenas nas medidas em que foram desenhadas.
const H: f32 = 200.0;
/// Cenas guardadas; redimensionar a janela gera uma por largura.
const KEPT: usize = 24;

/// Cenário desenhado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scene {
    /// Mar com veleiro.
    Sea,
    /// Cidade com janelas acesas.
    City,
    /// Canto do café.
    Cafe,
    /// Cerejeira em flor.
    Cherry,
    /// Pinheiros na neblina; à noite, vaga-lumes.
    Forest,
    /// Cabana na neve.
    Snow,
    /// Aurora boreal sobre um lago; é noite também no tema claro.
    Aurora,
    /// Fundo do mar com corais.
    Reef,
    /// Carta náutica com um navio na rota.
    Chart,
    /// Tela de fliperama; é noite também no tema claro.
    Arcade,
}

impl Scene {
    /// Se a cena é sempre escura, e o texto por cima dela precisa ser claro.
    #[must_use]
    pub const fn is_night(self) -> bool {
        matches!(self, Self::Aurora | Self::Arcade)
    }
}

/// Valor entre `0` e `1` que parece aleatório e não muda entre quadros.
fn noise(index: u16) -> f32 {
    let wave = (f32::from(index) * 12.9898 + 4.1).sin() * 4375.85;
    wave - wave.floor()
}

struct Brush {
    width: f32,
    dark: bool,
    art: String,
    /// Peças móveis, de trás para a frente, sempre por cima de `art`.
    actors: Vec<Actor>,
}

impl Brush {
    /// Escolhe entre a cor do claro e a do escuro.
    const fn tone(&self, light: &'static str, dark: &'static str) -> &'static str {
        if self.dark { dark } else { light }
    }

    /// Posição a partir da borda direita.
    const fn right(&self, distance: f32) -> f32 {
        self.width - distance
    }

    /// Largura do fundo com uma sobra: o arredondamento do tamanho na tela deixaria a última
    /// coluna meio transparente.
    const fn bleed(&self) -> f32 {
        self.width + 4.0
    }

    /// Relevo desenhado em 1800 de largura, esticado até a borda.
    fn land(&mut self, path: &str, fill: &str) {
        let _ = write!(
            self.art,
            "<path d=\"{path}\" fill=\"{fill}\" transform=\"scale({} 1)\"/>",
            self.bleed() / 1800.0
        );
    }

    fn sky(&mut self, light: (&'static str, &'static str), dark: (&'static str, &'static str)) {
        let (top, bottom) = if self.dark { dark } else { light };
        let _ = write!(
            self.art,
            "<linearGradient id=\"sky\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{top}\"/><stop offset=\"1\" stop-color=\"{bottom}\"/></linearGradient><rect width=\"{}\" height=\"{H}\" fill=\"url(#sky)\"/>",
            self.bleed()
        );
    }

    /// Peça de uma cor só.
    fn actor(
        &mut self,
        art: String,
        at: (f32, f32),
        frame: [f32; 4],
        (tint, motion): (&str, Motion),
    ) {
        self.actors.push(Actor {
            art,
            frame,
            at,
            turn: 0.0,
            tint: tint.parse().ok(),
            motion,
        });
    }

    /// Uma em cada seis estrelas pisca, longe da lua e dos relevos.
    fn stars(&mut self, count: u16) {
        for i in 0..count {
            let (x, y) = (noise(i) * self.width, noise(i + 50) * 105.0);
            let away = (x - self.width * ORB_X).abs() > 60.0 && y < 60.0;
            if i % 6 == 0 && away {
                let pace = 1.0 + noise(i + 7) * 1.5;
                self.actor(
                    "<circle r=\"2\" fill=\"#fdf3d0\" opacity=\".85\"/>".into(),
                    (x, y),
                    [-3.0, -3.0, 6.0, 6.0],
                    ("#fdf3d0", Motion::Twinkle(pace)),
                );
                continue;
            }
            let _ = write!(
                self.art,
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#fdf3d0\" opacity=\"{}\"/>",
                x,
                y,
                1.0 + noise(i + 9) * 1.4,
                0.35 + noise(i + 3) * 0.5,
            );
        }
    }

    fn cloud(&mut self, x: f32, y: f32, scale: f32) {
        let art = format!(
            "<path transform=\"scale({scale})\" d=\"M0 20a12 12 0 0 1 14-12a17 17 0 0 1 31 1a12 12 0 0 1 15 11Z\" fill=\"#fff\" opacity=\".9\"/>"
        );
        self.actor(
            art,
            (x, y),
            [-2.0, -4.0, 62.0 * scale + 4.0, 21.0 * scale + 6.0],
            ("#ffffff", Motion::Wander(70.0 * scale)),
        );
    }

    /// Sol ou lua com halo.
    fn orb(&mut self, light: &'static str, dark: &'static str) {
        let (x, y) = (self.width * ORB_X, 46.0);
        let color = self.tone(light, dark);
        for (r, opacity) in [(44.0, 0.16), (33.0, 0.28), (24.0, 1.0)] {
            let _ = write!(
                self.art,
                "<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"{color}\" opacity=\"{opacity}\"/>"
            );
        }
    }

    fn blossom(&mut self, x: f32, y: f32, r: f32, color: &str) {
        let _ = write!(self.art, "<g transform=\"translate({x} {y})\">");
        for turn in [0, 72, 144, 216, 288] {
            let _ = write!(
                self.art,
                "<ellipse cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{color}\" transform=\"rotate({turn})\"/>",
                r * -0.62,
                r * 0.46,
                r * 0.62,
            );
        }
        let _ = write!(
            self.art,
            "<circle r=\"{}\" fill=\"#f3cf72\"/></g>",
            r * 0.28
        );
    }
}

fn draw_cherry(b: &mut Brush) {
    b.sky(("#fbe0e8", "#fef4ee"), ("#2b1a2a", "#3d2536"));
    if b.dark {
        b.stars(40);
    } else {
        b.cloud(b.width * 0.42, 24.0, 1.1);
        b.cloud(b.width * 0.27, 40.0, 0.7);
    }
    b.orb("#f9c9a8", "#e8d5df");
    b.land(
        "M0 132L240 104L420 126L700 84L960 124L1200 98L1500 126L1800 96V200H0Z",
        b.tone("#ecd3df", "#3f2839"),
    );
    b.land(
        "M0 156C300 118 520 170 820 148S1400 126 1800 156V200H0Z",
        b.tone("#efc4cf", "#4a2c40"),
    );
    b.land(
        "M0 178C340 152 700 196 1100 172S1600 166 1800 176V200H0Z",
        b.tone("#dfa3b4", "#5a374c"),
    );
    for i in 0..9_u16 {
        let x = b.width * (0.05 + 0.11 * f32::from(i)) + noise(i + 20) * 40.0;
        let r = 9.0 + noise(i + 70) * 8.0;
        let base = 172.0 + noise(i + 5) * 8.0;
        let (trunk, crown, light) = (
            b.tone("#8a5f57", "#2a1820"),
            b.tone("#f0a3b8", "#8d4a68"),
            b.tone("#f8c3d0", "#a5607f"),
        );
        let _ = write!(
            b.art,
            "<path d=\"M{x} {base}v-{0}\" stroke=\"{trunk}\" stroke-width=\"3\"/><circle cx=\"{1}\" cy=\"{2}\" r=\"{3}\" fill=\"{crown}\"/><circle cx=\"{4}\" cy=\"{5}\" r=\"{3}\" fill=\"{crown}\"/><circle cx=\"{x}\" cy=\"{6}\" r=\"{r}\" fill=\"{crown}\"/><circle cx=\"{7}\" cy=\"{8}\" r=\"{9}\" fill=\"{light}\"/>",
            r * 1.4,
            x - r * 0.75,
            base - r * 1.45,
            r * 0.75,
            x + r * 0.75,
            base - r * 1.4,
            base - r * 2.0,
            x - r * 0.3,
            base - r * 2.3,
            r * 0.5,
        );
    }
    let bark = b.tone("#7a5047", "#1e1218");
    let origin = b.right(1800.0);
    let _ = write!(
        b.art,
        "<g transform=\"translate({origin} 0)\" fill=\"none\" stroke=\"{bark}\" stroke-linecap=\"round\"><path d=\"M1820 10C1720 26 1640 14 1560 34S1450 54 1405 46\" stroke-width=\"10\"/><path d=\"M1640 20q-26 26-70 34M1520 42q-20-26-58-30M1716 20q-6 26-36 42\" stroke-width=\"4.5\"/></g>"
    );
    for (i, (x, y, r)) in [
        (1405.0, 46.0, 15.0),
        (1440.0, 36.0, 10.0),
        (1464.0, 12.0, 13.0),
        (1510.0, 46.0, 17.0),
        (1560.0, 56.0, 14.0),
        (1582.0, 26.0, 11.0),
        (1630.0, 12.0, 16.0),
        (1676.0, 64.0, 14.0),
        (1706.0, 34.0, 12.0),
        (1756.0, 14.0, 17.0),
        (1786.0, 34.0, 11.0),
    ]
    .into_iter()
    .enumerate()
    {
        let color = if i % 3 == 0 { "#fbc1d0" } else { "#f59cb4" };
        b.blossom(origin + x, y, r, color);
    }
    for i in 0..26_u16 {
        let (x, y) = (noise(i + 2) * b.width, 40.0 + noise(i + 11) * 145.0);
        b.actors.push(Actor {
            art: "<ellipse rx=\"5.4\" ry=\"3\" fill=\"#f59cb4\" opacity=\".7\"/>".into(),
            frame: [-6.0, -6.0, 12.0, 12.0],
            at: (x, y),
            turn: noise(i + 90) * 160.0,
            tint: "#f59cb4".parse().ok(),
            motion: Motion::Fall(H),
        });
    }
}

/// Uma fileira de prédios.
struct Skyline<'a> {
    seed: u16,
    /// Altura mínima e a extra máxima.
    rise: (f32, f32),
    wall: [&'a str; 2],
    lit: &'a str,
    /// Algumas janelas apagam e acendem.
    blinks: bool,
}

fn skyline(b: &mut Brush, row: &Skyline<'_>) {
    let Skyline {
        seed,
        rise: (low, tall),
        wall,
        lit,
        blinks,
    } = *row;
    let mut x = -14.0 - noise(seed) * 30.0;
    let mut index = 0_u16;
    while x < b.width {
        let wide = 46.0 + noise(seed + index) * 62.0;
        let rise = low + noise(seed + index + 31) * tall;
        let top = H - rise;
        let fill = wall[usize::from(index % 2)];
        let _ = write!(
            b.art,
            "<rect x=\"{x}\" y=\"{top}\" width=\"{wide}\" height=\"{rise}\" fill=\"{fill}\"/>"
        );
        // Um em cada quatro prédios tem caixa d'água ou antena.
        if index % 4 == 1 {
            let _ = write!(
                b.art,
                "<path d=\"M{} {top}v-14M{} {top}v-8h14v8\" stroke=\"{fill}\" stroke-width=\"3\" fill=\"{fill}\"/>",
                x + 10.0,
                x + wide - 26.0
            );
        }
        let mut y = top + 10.0;
        let mut cell = 0_u16;
        while y < H - 8.0 {
            let mut left = x + 9.0;
            while left < x + wide - 12.0 {
                let chance = noise(seed + index * 31 + cell);
                if blinks && chance > 0.94 {
                    b.actor(
                        format!("<rect width=\"7\" height=\"9\" rx=\"1.5\" fill=\"{lit}\"/>"),
                        (left, y),
                        [0.0, 0.0, 7.0, 9.0],
                        (lit, Motion::Twinkle(0.5 + (chance - 0.94) * 12.0)),
                    );
                } else if chance > 0.58 {
                    let _ = write!(
                        b.art,
                        "<rect x=\"{left}\" y=\"{y}\" width=\"7\" height=\"9\" rx=\"1.5\" fill=\"{lit}\"/>"
                    );
                }
                left += 16.0;
                cell += 1;
            }
            y += 18.0;
        }
        x += wide + 4.0;
        index += 1;
    }
}

fn draw_city(b: &mut Brush) {
    b.sky(("#c3d3f3", "#f3e4ea"), ("#0b1024", "#25346a"));
    if b.dark {
        b.stars(90);
    } else {
        b.cloud(b.width * 0.40, 22.0, 1.2);
        b.cloud(b.width * 0.83, 26.0, 0.9);
    }
    b.orb("#fff3d2", "#f4ead0");
    let far = [b.tone("#b9c6e6", "#1a2447"), b.tone("#b1bfe2", "#1d294f")];
    let glow = b.tone("#dfe6f7", "#5c6796");
    skyline(
        b,
        &Skyline {
            seed: 400,
            rise: (62.0, 44.0),
            wall: far,
            lit: glow,
            blinks: false,
        },
    );
    let near = [b.tone("#8c9cc6", "#101833"), b.tone("#97a6cf", "#141d3c")];
    let lamp = b.tone("#fdf0c4", "#f4cf7e");
    skyline(
        b,
        &Skyline {
            seed: 90,
            rise: (26.0, 46.0),
            wall: near,
            lit: lamp,
            blinks: true,
        },
    );
}

fn draw_cafe(b: &mut Brush) {
    b.sky(("#f9ead2", "#f3dcbc"), ("#2c2018", "#382a1e"));
    let stripe = b.tone("#a86a2c", "#ffffff");
    let opacity = b.tone(".07", ".03");
    let mut x = 0.0;
    while x < b.width {
        let _ = write!(
            b.art,
            "<path d=\"M{x} 0v158\" stroke=\"{stripe}\" stroke-opacity=\"{opacity}\" stroke-width=\"22\"/>"
        );
        x += 62.0;
    }
    let frame = b.tone("#b58a5c", "#6d533a");
    let _ = write!(
        b.art,
        "<g transform=\"translate({} 14)\"><rect width=\"190\" height=\"112\" rx=\"56\" fill=\"{}\" stroke=\"{frame}\" stroke-width=\"9\"/><path d=\"M10 82q40-22 86-4t84-8q-10 32-48 38H60q-38-6-50-26Z\" fill=\"{}\"/><circle cx=\"142\" cy=\"34\" r=\"13\" fill=\"{}\"/><path d=\"M95 4v104M4 58h182\" stroke=\"{frame}\" stroke-width=\"5\"/></g>",
        b.width * 0.80 - 95.0,
        b.tone("#cfe7f2", "#17283a"),
        b.tone("#a9c59a", "#2b4033"),
        b.tone("#f2c27d", "#e9dfc0"),
    );
    // Luminárias penduradas sobre o meio da faixa.
    for (share, pace) in [(0.30, 1.3), (0.45, 1.5), (0.60, 1.4)] {
        let at = (b.width * share, 0.0);
        // O halo fica no próprio quadro, de uma cor só; o fio e a cúpula, em outro.
        let glow = format!(
            "<circle cy=\"36\" r=\"26\" fill=\"#f7d58c\" opacity=\"{}\"/>",
            b.tone(".28", ".16")
        );
        let around = [-64.0, -64.0, 128.0, 128.0];
        b.actor(glow, at, around, ("#f7d58c", Motion::Sway(pace)));
        let art = format!(
            "<path d=\"M0-6V16\" stroke=\"{frame}\" stroke-width=\"3\"/><path d=\"M-17 34a17 17 0 0 1 34 0Z\" fill=\"{}\"/><circle cy=\"36\" r=\"5\" fill=\"#fff3cf\"/>",
            b.tone("#a8563f", "#8d4a38"),
        );
        b.actors.push(Actor {
            art,
            frame: around,
            at,
            turn: 0.0,
            tint: None,
            motion: Motion::Sway(pace),
        });
    }
    let (top, front) = (b.tone("#d9b384", "#63462c"), b.tone("#c09668", "#4b3421"));
    let _ = write!(
        b.art,
        "<rect y=\"156\" width=\"{w}\" height=\"44\" fill=\"{front}\"/><rect y=\"156\" width=\"{w}\" height=\"8\" fill=\"{top}\"/>",
        w = b.bleed()
    );
    for (dx, color, tall) in [
        (330.0, "#a8564a", 66.0),
        (308.0, "#5f7d62", 78.0),
        (282.0, "#d39a45", 58.0),
        (260.0, "#4f6788", 72.0),
        (234.0, "#8a6590", 62.0),
    ] {
        let (x, y) = (b.right(dx), 156.0 - tall);
        let _ = write!(
            b.art,
            "<rect x=\"{x}\" y=\"{y}\" width=\"20\" height=\"{tall}\" rx=\"3\" fill=\"{color}\"/><path d=\"M{} {}h12\" stroke=\"#fff\" stroke-opacity=\".5\" stroke-width=\"3\"/>",
            x + 4.0,
            y + 10.0
        );
    }
    let steam = b.tone("#ffffff", "#8a7a68");
    for (x, color) in [(b.right(150.0), "#c96a52"), (b.width * 0.31, "#5f8f8b")] {
        let _ = write!(
            b.art,
            "<g transform=\"translate({x} 118) scale(.82)\"><path d=\"M0 0h48v28a18 18 0 0 1-18 18H18A18 18 0 0 1 0 28Z\" fill=\"{color}\"/><path d=\"M48 8a13 13 0 0 1 0 24\" fill=\"none\" stroke=\"{color}\" stroke-width=\"7\"/></g>"
        );
        b.actor(
            format!(
                "<path transform=\"scale(.82)\" d=\"M14-10q-9-12 0-24M32-10q-9-12 0-24\" fill=\"none\" stroke=\"{steam}\" stroke-width=\"4\" stroke-linecap=\"round\"/>"
            ),
            (x, 118.0),
            [0.0, -34.0, 40.0, 34.0],
            (steam, Motion::Rise),
        );
    }
}

fn draw_sea(b: &mut Brush) {
    b.sky(("#cdebf0", "#fdeedb"), ("#0d2030", "#1d3b4a"));
    if b.dark {
        b.stars(45);
    } else {
        b.cloud(b.width * 0.37, 26.0, 1.2);
        b.cloud(b.width * 0.52, 14.0, 0.7);
        b.cloud(b.width * 0.90, 30.0, 0.9);
    }
    b.orb("#f4b97f", "#e9dfc0");
    // Ilha com farol, longe do texto e do campo.
    b.land(
        "M1240 118C1290 96 1350 92 1400 104S1480 114 1500 118Z",
        b.tone("#9fc3b4", "#1f3f44"),
    );
    let x = b.width * 0.755;
    let _ = write!(
        b.art,
        "<path d=\"M{} 100l3-34h12l3 34Z\" fill=\"{}\"/><rect x=\"{}\" y=\"58\" width=\"14\" height=\"9\" rx=\"2\" fill=\"{}\"/><path d=\"M{} 78h15\" stroke=\"#c9654f\" stroke-width=\"6\"/>",
        x,
        b.tone("#fdf6e8", "#8d8a7c"),
        x + 2.0,
        b.tone("#f2c27d", "#f4cf7e"),
        x + 1.5,
    );
    let sail = b.width * 0.86;
    let boat = format!(
        "<g transform=\"translate(-35 -27) scale(.9)\"><path d=\"M0 30h78l-12 18H14Z\" fill=\"#a8564a\"/><path d=\"M40 28V-34l34 54Z\" fill=\"{}\"/><path d=\"M36 28V-18L12 24Z\" fill=\"{}\"/></g>",
        b.tone("#fdf6e8", "#c9c3b2"),
        b.tone("#f3d9b0", "#a08f70"),
    );
    b.actors.push(Actor {
        art: boat,
        frame: [-40.0, -60.0, 80.0, 120.0],
        at: (sail + 35.0, 111.0),
        turn: 0.0,
        tint: None,
        motion: Motion::Bob,
    });
    for (row, (y, light, dark)) in (0_u16..).zip([
        (114.0, "#a9d3d2", "#285868"),
        (134.0, "#86bdbf", "#1f4a5a"),
        (156.0, "#66a4a9", "#173c4b"),
        (178.0, "#4d8a92", "#10303d"),
    ]) {
        // Sobra dos dois lados para a fileira deslizar sem mostrar a ponta.
        let start = f32::from(row) * -23.0 - 40.0;
        let mut path = format!("M{start} {y}");
        let mut x = start;
        while x < b.width + 40.0 {
            path += "q25 -10 50 0t50 0";
            x += 100.0;
        }
        let fill = b.tone(light, dark);
        let water = format!("<path d=\"{path}V{H}H{start}Z\" fill=\"{fill}\"/>");
        let crest = format!(
            "<path d=\"{path}\" fill=\"none\" stroke=\"#fff\" stroke-opacity=\"{}\" stroke-width=\"1.6\"/>",
            b.tone(".45", ".12"),
        );
        let reach = if row % 2 == 0 { 22.0 } else { -22.0 };
        let wide = b.width + 60.0;
        b.actor(
            water,
            (0.0, 0.0),
            [-30.0, y - 8.0, wide, H - y + 8.0],
            (fill, Motion::Slide(reach)),
        );
        b.actor(
            crest,
            (0.0, 0.0),
            [-30.0, y - 8.0, wide, 16.0],
            ("#ffffff", Motion::Slide(reach)),
        );
    }
    let gull = b.tone("#6f8f94", "#5f7f88");
    for (share, y) in [(0.33, 58.0), (0.35, 46.0), (0.72, 32.0)] {
        b.actor(
            format!(
                "<path d=\"M0 0q5-7 9 0q4-7 9 0\" fill=\"none\" stroke=\"{gull}\" stroke-width=\"1.8\"/>"
            ),
            (b.width * share, y),
            [-2.0, -7.0, 22.0, 10.0],
            (gull, Motion::Fly(46.0)),
        );
    }
}

/// Uma fileira de pinheiros.
struct Pines<'a> {
    seed: u16,
    /// Distância média entre os troncos.
    gap: f32,
    /// Altura mínima e a extra máxima.
    rise: (f32, f32),
    base: f32,
    fill: &'a str,
    /// Neve nos galhos de cima.
    cap: Option<&'a str>,
}

/// Contorno de um pinheiro de três andares, com o pé em `(x, base)`.
fn pine((x, base): (f32, f32), h: f32) -> String {
    format!(
        "M{x:.1} {:.1}l{a:.1} {t:.1}h-{s:.1}l{c:.1} {t:.1}h-{s:.1}l{c:.1} {d:.1}H{:.1}l{c:.1} -{d:.1}h-{s:.1}l{c:.1} -{t:.1}h-{s:.1}Z",
        base - h,
        x - h * 0.31,
        a = h * 0.17,
        t = h * 0.36,
        s = h * 0.07,
        c = h * 0.14,
        d = h * 0.28,
    )
}

/// Neve na ponta do mesmo pinheiro.
fn pine_cap((x, base): (f32, f32), h: f32) -> String {
    format!(
        "M{x:.1} {:.1}l{a:.1} {t:.1}q-{u:.1} -{v:.1} -{u:.1} 0q-{u:.1} -{v:.1} -{u:.1} 0q-{u:.1} -{v:.1} -{u:.1} 0Z",
        base - h,
        a = h * 0.12,
        t = h * 0.255,
        u = h * 0.08,
        v = h * 0.06,
    )
}

fn plant(b: &mut Brush, trees: &[((f32, f32), f32)], fill: &str, cap: Option<&str>) {
    let art: String = trees.iter().map(|(at, h)| pine(*at, *h)).collect();
    let _ = write!(b.art, "<path d=\"{art}\" fill=\"{fill}\"/>");
    if let Some(cap) = cap {
        let art: String = trees.iter().map(|(at, h)| pine_cap(*at, *h)).collect();
        let _ = write!(b.art, "<path d=\"{art}\" fill=\"{cap}\"/>");
    }
}

fn pines(b: &mut Brush, row: &Pines<'_>) {
    let mut trees = Vec::new();
    let mut x = noise(row.seed) * -row.gap;
    let mut index = 0_u16;
    while x < b.width + row.gap {
        let rise = row.rise.0 + noise(row.seed + index) * row.rise.1;
        trees.push(((x, row.base + noise(row.seed + index + 40) * 7.0), rise));
        x += row.gap * (0.55 + noise(row.seed + index + 9) * 0.9);
        index += 1;
    }
    plant(b, &trees, row.fill, row.cap);
}

fn draw_forest(b: &mut Brush) {
    b.sky(("#cfe5dc", "#f6efd8"), ("#0c191d", "#1f3a36"));
    if b.dark {
        b.stars(45);
    }
    b.orb("#f8dc9c", "#e6e6cf");
    b.land(
        "M0 122C220 92 420 116 640 100S1020 84 1240 104S1600 92 1800 108V200H0Z",
        b.tone("#b6d3c2", "#1b3634"),
    );
    let layers = [
        (300, 30.0, (34.0, 26.0), 142.0, ("#93bba4", "#1c3d38")),
        (520, 38.0, (42.0, 34.0), 168.0, ("#6b9c82", "#17332f")),
        (760, 58.0, (50.0, 44.0), 184.0, ("#47765e", "#0f2523")),
    ];
    for (seed, gap, rise, base, (light, dark)) in layers {
        let fill = b.tone(light, dark);
        pines(
            b,
            &Pines {
                seed,
                gap,
                rise,
                base,
                fill,
                cap: None,
            },
        );
        let _ = write!(
            b.art,
            "<rect y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\"/>",
            base - 1.0,
            b.bleed(),
            H - base + 1.0
        );
        // Neblina deitada no pé de cada fileira, menos da última.
        if base < 180.0 {
            let fog = b.tone("#f4f3e4", "#48706a");
            for (i, share) in (0_u16..).zip([0.1, 0.38, 0.66, 0.92]) {
                let reach = 120.0 + noise(seed + i) * 90.0;
                b.actor(
                    format!(
                        "<ellipse rx=\"{reach}\" ry=\"8\" fill=\"{fog}\" opacity=\"{}\"/>",
                        b.tone(".26", ".18")
                    ),
                    (b.width * share + noise(seed + i + 3) * 60.0, base - 4.0),
                    [-reach, -8.0, reach * 2.0, 16.0],
                    (fog, Motion::Wander(50.0)),
                );
            }
        }
    }
    if b.dark {
        for i in 0..22_u16 {
            let at = (noise(i + 13) * b.width, 112.0 + noise(i + 41) * 74.0);
            b.actor(
                "<circle r=\"6\" fill=\"#e9ef9a\" opacity=\".22\"/><circle r=\"2\" fill=\"#e9ef9a\"/>"
                    .into(),
                at,
                [-6.0, -6.0, 12.0, 12.0],
                ("#e9ef9a", Motion::Twinkle(0.7 + noise(i) * 1.2)),
            );
        }
        return;
    }
    for (share, y) in [(0.36, 40.0), (0.38, 30.0), (0.68, 34.0)] {
        b.actor(
            "<path d=\"M0 0q5-7 9 0q4-7 9 0\" fill=\"none\" stroke=\"#5f8472\" stroke-width=\"1.8\"/>"
                .into(),
            (b.width * share, y),
            [-2.0, -7.0, 22.0, 10.0],
            ("#5f8472", Motion::Fly(46.0)),
        );
    }
}

fn draw_snow(b: &mut Brush) {
    b.sky(("#bcd0e8", "#f3e6ea"), ("#121a35", "#33426a"));
    if b.dark {
        b.stars(55);
    }
    b.orb("#fbe3c0", "#eceaf2");
    b.land(
        "M0 126L180 92L330 116L560 78L760 112L980 84L1200 114L1420 82L1620 112L1800 90V200H0Z",
        b.tone("#cfdcee", "#27345a"),
    );
    let (green, cap) = (b.tone("#7c9bb0", "#1d2a48"), b.tone("#f6f9fd", "#8f9fc6"));
    pines(
        b,
        &Pines {
            seed: 610,
            gap: 46.0,
            rise: (32.0, 28.0),
            base: 146.0,
            fill: green,
            cap: Some(cap),
        },
    );
    b.land(
        "M0 146C260 128 520 150 820 140S1360 128 1800 146V200H0Z",
        b.tone("#e4ecf6", "#56658f"),
    );
    let cabin = b.width * 0.80;
    let _ = write!(
        b.art,
        "<g transform=\"translate({cabin} 104)\"><path d=\"M42-12h9v16h-9Z\" fill=\"{brick}\"/><path d=\"M4 14h56v36H4Z\" fill=\"{wall}\"/><path d=\"M4 24h56M4 34h56M4 43h56\" stroke=\"#000\" stroke-opacity=\".12\" stroke-width=\"1.5\"/><rect x=\"12\" y=\"24\" width=\"13\" height=\"12\" rx=\"1.5\" fill=\"{lamp}\"/><path d=\"M18.5 24v12M12 30h13\" stroke=\"{wall}\" stroke-width=\"1.5\"/><path d=\"M38 50V27h13v23Z\" fill=\"{brick}\"/><path d=\"M-5 17L32-8L69 17q-4 4-8 1q-4 4-9 0q-5 4-10 0q-5 4-10 0q-5 4-10 0q-5 4-9 0q-4 4-9 0q-5 3-9-1Z\" fill=\"{cap}\"/></g>",
        brick = b.tone("#8f5a4a", "#4a3440"),
        wall = b.tone("#b37d58", "#5d4650"),
        lamp = b.tone("#fbe3a2", "#f8cf78"),
    );
    let smoke = b.tone("#ffffff", "#9aa6c8");
    b.actor(
        format!(
            "<path d=\"M0 0q-9-10 0-20t0-18\" fill=\"none\" stroke=\"{smoke}\" stroke-width=\"5\" stroke-linecap=\"round\"/>"
        ),
        (cabin + 46.5, 88.0),
        [-12.0, -42.0, 24.0, 44.0],
        (smoke, Motion::Rise),
    );
    let near = b.tone("#5d8198", "#131d36");
    b.land(
        "M0 166C320 146 620 172 940 160S1500 152 1800 168V200H0Z",
        b.tone("#f3f7fc", "#7382ac"),
    );
    let grove = [
        (0.02, 62.0),
        (0.055, 50.0),
        (0.1, 66.0),
        (0.875, 54.0),
        (0.92, 70.0),
        (0.98, 58.0),
    ]
    .map(|(share, h)| ((b.width * share, 190.0), h));
    plant(b, &grove, near, Some(cap));
    b.land(
        "M0 186C340 174 700 192 1100 182S1600 180 1800 188V200H0Z",
        b.tone("#ffffff", "#8e9cc4"),
    );
    for i in 0..34_u16 {
        let r = 1.4 + noise(i + 17) * 1.8;
        b.actor(
            format!("<circle r=\"{r:.1}\" fill=\"#ffffff\" opacity=\".9\"/>"),
            (noise(i + 2) * b.width, noise(i + 23) * 190.0),
            [-4.0, -4.0, 8.0, 8.0],
            ("#ffffff", Motion::Fall(H)),
        );
    }
}

/// Desenha a cena para a proporção dada; devolve também a escala entre a tela e o desenho.
fn paint((scene, mode): (Scene, ThemeMode), (width, height): (f32, f32)) -> (Brush, f32) {
    let scale = H / height.max(1.0);
    let mut brush = Brush {
        width: (width * scale).max(H),
        dark: mode == ThemeMode::Dark,
        art: String::with_capacity(16 * 1024),
        actors: Vec::new(),
    };
    match scene {
        Scene::Sea => draw_sea(&mut brush),
        Scene::City => draw_city(&mut brush),
        Scene::Cafe => draw_cafe(&mut brush),
        Scene::Cherry => draw_cherry(&mut brush),
        Scene::Forest => draw_forest(&mut brush),
        Scene::Snow => draw_snow(&mut brush),
        Scene::Aurora => legendary::draw_aurora(&mut brush),
        Scene::Reef => legendary::draw_reef(&mut brush),
        Scene::Chart => legendary::draw_chart(&mut brush),
        Scene::Arcade => legendary::draw_arcade(&mut brush),
    }
    (brush, scale)
}

fn document(width: f32, art: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {H}\">{art}</svg>")
}

/// Documento SVG da cena inteira, parada, com a proporção dada e cantos arredondados.
#[must_use]
pub fn scene_svg(look: (Scene, ThemeMode), size: (f32, f32), radius: f32, behind: Color) -> String {
    let (mut brush, scale) = paint(look, size);
    for actor in &brush.actors {
        brush.art += &actor.still();
    }
    brush.art += &covered_corners((brush.width, H), radius * scale, behind);
    document(brush.width, &brush.art)
}

/// Cor no formato do SVG, sem a transparência.
pub(crate) fn hex(color: Color) -> String {
    let [r, g, b, _] = color.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Os quatro cantos pintados com a cor de trás.
///
/// Recortar o desenho deixaria pontos translúcidos na curva, que o renderizador escurece.
pub(crate) fn covered_corners((w, h): (f32, f32), radius: f32, behind: Color) -> String {
    format!(
        "<path d=\"M0 0H{r}A{r} {r} 0 0 0 0 {r}ZM{far} 0V{r}H{w}A{r} {r} 0 0 0 {right} 0ZM{far} {h}H{right}A{r} {r} 0 0 0 {w} {low}H{far}ZM0 {h}V{low}A{r} {r} 0 0 0 {r} {h}Z\" fill=\"{}\"/>",
        hex(behind),
        r = radius,
        // Sobra para a última coluna, que o arredondamento da largura pode deixar pela metade.
        far = w + 4.0,
        right = w - radius,
        low = h - radius,
    )
}

type SceneKey = (Scene, ThemeMode, [u32; 3], [u8; 4]);

static DRAWN: LazyLock<Mutex<HashMap<SceneKey, svg::Handle>>> = LazyLock::new(Mutex::default);

/// Cena pronta para o tamanho dado, reaproveitada entre quadros; `behind` é a cor da superfície
/// em volta, usada nos cantos.
#[must_use]
pub fn scene_handle(
    (scene, mode): (Scene, ThemeMode),
    (width, height): (f32, f32),
    radius: f32,
    behind: Color,
) -> svg::Handle {
    let (width, height) = (width.round(), height.round());
    let key = (
        scene,
        mode,
        [width.to_bits(), height.to_bits(), radius.to_bits()],
        behind.into_rgba8(),
    );
    let mut drawn = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    if drawn.len() >= KEPT && !drawn.contains_key(&key) {
        drawn.clear();
    }
    drawn
        .entry(key)
        .or_insert_with(|| {
            let art = scene_svg((scene, mode), (width, height), radius, behind);
            svg::Handle::from_memory(art.into_bytes())
        })
        .clone()
}

/// Cena separada em fundo, peças móveis e cantos.
struct Staged {
    backdrop: svg::Handle,
    sprites: Vec<Sprite>,
    corners: svg::Handle,
}

type StageKey = (Scene, ThemeMode, [u32; 3]);

static STAGED: LazyLock<Mutex<HashMap<StageKey, Arc<Staged>>>> = LazyLock::new(Mutex::default);

/// A cena pronta para mexer no tamanho dado, reaproveitada entre quadros.
fn staged(look: (Scene, ThemeMode), (width, height): (f32, f32), radius: f32) -> Arc<Staged> {
    let (width, height) = (width.round(), height.round());
    let key = (
        look.0,
        look.1,
        [width.to_bits(), height.to_bits(), radius.to_bits()],
    );
    let mut kept = STAGED.lock().unwrap_or_else(PoisonError::into_inner);
    if kept.len() >= KEPT && !kept.contains_key(&key) {
        kept.clear();
    }
    let stage = kept.entry(key).or_insert_with(|| {
        let (brush, scale) = paint(look, (width, height));
        let corners = covered_corners((brush.width, H), radius * scale, Color::BLACK);
        Arc::new(Staged {
            backdrop: svg::Handle::from_memory(document(brush.width, &brush.art).into_bytes()),
            sprites: brush.actors.into_iter().map(Sprite::new).collect(),
            corners: svg::Handle::from_memory(document(brush.width, &corners).into_bytes()),
        })
    });
    Arc::clone(stage)
}

struct Banner {
    stage: Arc<Staged>,
    behind: Color,
    breeze: bool,
}

impl<Message> canvas::Program<Message> for Banner {
    type State = Breeze;

    fn update(
        &self,
        breeze: &mut Breeze,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        self.breeze
            .then(|| breeze.update(event, bounds, cursor))
            .flatten()
    }

    fn draw(
        &self,
        breeze: &Breeze,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let area = Rectangle::with_size(bounds.size());
        frame.draw_svg(area, &self.stage.backdrop);
        for sprite in &self.stage.sprites {
            sprite.draw(&mut frame, breeze.time(), bounds.height / H);
        }
        let corners = Svg::new(self.stage.corners.clone()).color(self.behind);
        frame.draw_svg(area, corners);
        vec![frame.into_geometry()]
    }
}

/// A cena como faixa de cantos arredondados; com `breeze`, ela se mexe ao abrir e com o ponteiro
/// em cima.
#[must_use]
pub fn view_scene<'a, Message: 'a>(
    scene: Scene,
    breeze: bool,
    theme: EstudyTheme,
    (width, height): (f32, f32),
) -> Element<'a, Message> {
    canvas::Canvas::new(Banner {
        stage: staged((scene, theme.mode), (width, height), theme.card_radius()),
        behind: theme.bg,
        breeze,
    })
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENES: [Scene; 10] = [
        Scene::Sea,
        Scene::City,
        Scene::Cafe,
        Scene::Cherry,
        Scene::Forest,
        Scene::Snow,
        Scene::Aurora,
        Scene::Reef,
        Scene::Chart,
        Scene::Arcade,
    ];

    #[test]
    fn scenes_fill_the_width_and_close_every_group() {
        for scene in SCENES {
            for mode in ThemeMode::ALL {
                for width in [480.0, 1260.0, 1800.0] {
                    let art = scene_svg((scene, mode), (width, 192.0), 16.0, Color::WHITE);
                    let opened = art.matches("<g").count();
                    assert_eq!(opened, art.matches("</g>").count(), "{scene:?} {width}");
                    assert!(art.len() < 120 * 1024, "{scene:?} pesa {}", art.len());
                }
            }
        }
    }

    #[test]
    fn every_scene_has_moving_pieces_inside_their_frames() {
        for scene in SCENES {
            for mode in ThemeMode::ALL {
                let (brush, _) = paint((scene, mode), (1260.0, 192.0));
                let count = brush.actors.len();
                assert!((5..=60).contains(&count), "{scene:?} {mode:?}: {count}");
                assert!(
                    brush
                        .actors
                        .iter()
                        .all(|a| a.frame[2] > 0.0 && a.frame[3] > 0.0)
                );
            }
        }
    }

    #[test]
    fn noise_is_stable_and_bounded() {
        assert!((0..500).all(|i| (0.0..=1.0).contains(&noise(i))));
        assert!((noise(7) - noise(7)).abs() < f32::EPSILON);
    }
}
