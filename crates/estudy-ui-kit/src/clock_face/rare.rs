//! Mostradores raros e lendários: cada um tem o seu mundo e o seu movimento.

use std::f32::consts::{PI, TAU};

use iced::widget::canvas::{Frame, Path};
use iced::{Color, Point, Size};

use super::{Dial, faded, mix, scatter};
use crate::theme::{EstudyTheme, rgb};
use estudy_art::ThemeMode;

const WHITE: Color = rgb(0x00FF_FFFF);
const NIGHT: Color = rgb(0x0017_1238);
const NIGHT_GLOW: Color = rgb(0x003A_2358);
const MOON: Color = rgb(0x0014_1130);
const CRATER: Color = rgb(0x0021_1C48);
const CORONA: [Color; 2] = [rgb(0x00FF_D98A), rgb(0x00FF_9F45)];
const SUN: Color = rgb(0x00FF_E8B0);
const GOLD: Color = rgb(0x00FF_CF6B);
const BRASS: [Color; 3] = [rgb(0x008A_5A16), rgb(0x00D9_9E36), rgb(0x00FF_E39A)];
const GEMS: [Color; 3] = [rgb(0x005F_B0E5), rgb(0x00E2_607F), rgb(0x006F_CF97)];
const SAND: [Color; 3] = [rgb(0x007A_5CF0), rgb(0x00D9_5AA8), rgb(0x00FF_C45E)];
const COPPER: Color = rgb(0x009C_3B2A);
const KOI: [Color; 2] = [rgb(0x00EE_6C3A), rgb(0x00FF_F6EA)];
/// Fatias da areia: cada uma leva a sua cor do degradê.
const GRAINS: u16 = 30;
/// Altura do vidro da ampulheta, do gargalo à tampa.
const GLASS: f32 = 0.86;
/// Lado do mostrador da ficha, em pontos.
const PIXELS: u16 = 26;

/// Cor do degradê da areia, de `0` no alto a `1` embaixo.
fn grain(depth: f32) -> Color {
    if depth < 0.5 {
        mix(SAND[0], SAND[1], depth * 2.0)
    } else {
        mix(SAND[1], SAND[2], depth * 2.0 - 1.0)
    }
}

/// Meia largura do vidro à distância dada do gargalo.
fn glass_width(y: f32) -> f32 {
    let open = 1.0 - (y.abs() / GLASS).min(1.0);
    0.08 + 0.62 * (1.0 - open.powf(2.2))
}

impl Dial {
    /// Ponto em frações de `half` a partir do centro.
    fn xy(&self, x: f32, y: f32) -> Point {
        Point::new(self.center.x + x * self.half, self.center.y + y * self.half)
    }

    /// Estrela de quatro pontas.
    fn glint(&self, at: Point, size: f32) -> Path {
        let size = size * self.half;
        let tip = |x: f32, y: f32| Point::new(at.x + x * size, at.y + y * size);
        Path::new(|path| {
            path.move_to(tip(0.0, -1.0));
            path.quadratic_curve_to(tip(0.12, -0.12), tip(1.0, 0.0));
            path.quadratic_curve_to(tip(0.12, 0.12), tip(0.0, 1.0));
            path.quadratic_curve_to(tip(-0.12, 0.12), tip(-1.0, 0.0));
            path.quadratic_curve_to(tip(-0.12, -0.12), tip(0.0, -1.0));
            path.close();
        })
    }

    fn block(&self, (x, y): (f32, f32), (w, h): (f32, f32), radius: f32) -> Path {
        Path::rounded_rectangle(
            self.xy(x, y),
            Size::new(w * self.half, h * self.half),
            (radius * self.half).into(),
        )
    }

    /// Trenzinho: anda na linha conforme o bloco avança, com mato e casinhas em volta.
    pub(super) fn train(&self, frame: &mut Frame, theme: EstudyTheme) {
        let rail = 0.72;
        let land = theme.landscape();
        frame.fill(&self.disc(rail - 0.03), theme.card);
        for tree in 0..14_u16 {
            let turn = (f32::from(tree) + 0.6 * scatter(tree)) / 14.0;
            let foot = |along, out| self.spot((turn, rail), along, out);
            if tree % 5 == 2 {
                let wall = [(-0.06, 0.0), (0.06, 0.0), (0.06, 0.1), (-0.06, 0.1)];
                let wall = wall.map(|(x, y)| foot(x, y));
                frame.fill(&Self::polygon(wall), mix(theme.card, land.wood, 0.45));
                let roof = [(-0.085, 0.09), (0.085, 0.09), (0.0, 0.175)];
                frame.fill(&Self::polygon(roof.map(|(x, y)| foot(x, y))), land.wood);
                let window = Path::circle(foot(0.0, 0.05), self.half * 0.022);
                frame.fill(&window, theme.sun_color());
                continue;
            }
            let height = 0.1 + 0.08 * scatter(tree + 30);
            let leaf = mix(theme.card, land.leaf, 0.55 + 0.3 * scatter(tree + 60));
            for (low, wide) in [(0.02, 0.05), (height * 0.45, 0.038)] {
                let crown = [(-wide, low), (wide, low), (0.0, low + height * 0.62)];
                frame.fill(&Self::polygon(crown.map(|(x, y)| foot(x, y))), leaf);
            }
        }
        for tie in 0..60_u16 {
            let turn = f32::from(tie) / 60.0;
            let ink = if turn < self.progress {
                mix(theme.card, self.color, 0.5)
            } else {
                Self::track(theme)
            };
            let line = Path::line(self.at(turn, rail - 0.045), self.at(turn, rail + 0.005));
            frame.stroke(&line, self.pen(ink, 0.022));
        }
        self.band(frame, rail, 0.03, theme);
        self.cars(frame, rail, theme);
    }

    fn cars(&self, frame: &mut Frame, rail: f32, theme: EstudyTheme) {
        let step = 0.235 / (rail * TAU);
        let iron = mix(theme.text_primary, self.color, 0.2);
        let coats = [
            mix(self.color, theme.sun_color(), 0.65),
            mix(self.color, theme.card, 0.3),
        ];
        let wheels = |frame: &mut Frame, place: (f32, f32)| {
            for along in [-0.06, 0.06] {
                let at = self.spot(place, along, 0.035);
                frame.fill(&Path::circle(at, self.half * 0.034), iron);
                frame.fill(&Path::circle(at, self.half * 0.014), theme.card);
            }
        };
        for (index, coat) in (1_u8..).zip(coats) {
            let place = (self.progress - f32::from(index) * step, rail);
            let side = |(x, y): (f32, f32)| self.spot(place, x, y);
            let hitch = Path::line(side((0.08, 0.055)), side((0.15, 0.055)));
            frame.stroke(&hitch, self.pen(iron, 0.018));
            for (along, size) in [(-0.045, 0.04), (0.0, 0.05), (0.045, 0.038)] {
                let load = Path::circle(side((along, 0.14)), size * self.half);
                frame.fill(&load, theme.landscape().leaf);
            }
            let wagon = [(-0.085, 0.045), (0.085, 0.045), (0.1, 0.145), (-0.1, 0.145)];
            frame.fill(&Self::polygon(wagon.map(side)), coat);
            wheels(frame, place);
        }
        let place = (self.progress, rail);
        let side = |(x, y): (f32, f32)| self.spot(place, x, y);
        for puff in 0..3_u8 {
            let age = (f32::from(puff) / 3.0 + self.time * 0.35).fract();
            let at = side((0.07 - age * 0.2, 0.225 + age * 0.045));
            let smoke = faded(theme.text_muted, 0.34 * (1.0 - age));
            frame.fill(&Path::circle(at, self.half * (0.018 + age * 0.03)), smoke);
        }
        let boiler = [(-0.1, 0.045), (0.105, 0.045), (0.105, 0.125), (-0.1, 0.125)];
        frame.fill(&Self::polygon(boiler.map(side)), self.color);
        let cabin = [
            (-0.115, 0.045),
            (-0.015, 0.045),
            (-0.015, 0.2),
            (-0.115, 0.2),
        ];
        frame.fill(&Self::polygon(cabin.map(side)), self.color);
        let roof = [
            (-0.135, 0.195),
            (0.005, 0.195),
            (-0.005, 0.225),
            (-0.125, 0.225),
        ];
        frame.fill(&Self::polygon(roof.map(side)), iron);
        let pane = [
            (-0.09, 0.125),
            (-0.04, 0.125),
            (-0.04, 0.175),
            (-0.09, 0.175),
        ];
        frame.fill(&Self::polygon(pane.map(side)), theme.sun_color());
        let funnel = [(0.045, 0.12), (0.08, 0.12), (0.092, 0.2), (0.033, 0.2)];
        frame.fill(&Self::polygon(funnel.map(side)), iron);
        let lamp = Path::circle(side((0.112, 0.09)), self.half * 0.022);
        frame.fill(&lamp, theme.sun_color());
        wheels(frame, place);
    }

    /// Lago de borda fina: uma carpa marca a hora e a outra nada do lado oposto.
    pub(super) fn koi(&self, frame: &mut Frame, theme: EstudyTheme) {
        let dark = theme.mode == ThemeMode::Dark;
        let water = if dark {
            rgb(0x001F_4A58)
        } else {
            rgb(0x00A9_D8D4)
        };
        frame.fill(&self.disc(0.93), water);
        for ripple in 0..7_u16 {
            let turn = f32::from(ripple) / 7.0 + 0.05 * scatter(ripple);
            let radius = 0.7 + 0.18 * scatter(ripple + 8);
            let shift = 0.008 * (self.time * 1.1 + f32::from(ripple)).sin();
            let line = self.arc(radius, turn + shift, turn + shift + 0.05);
            frame.stroke(&line, self.pen(mix(water, WHITE, 0.32), 0.011));
        }
        let pad = mix(water, theme.landscape().leaf, 0.75);
        for (turn, radius, size) in [
            (0.13, 0.87, 0.085),
            (0.18, 0.74, 0.055),
            (0.46, 0.72, 0.06),
            (0.62, 0.87, 0.08),
            (0.87, 0.75, 0.065),
        ] {
            let at = self.at(turn, radius);
            let leaf = Path::new(|path| {
                path.move_to(at);
                for step in 0..=16_u8 {
                    let (sin, cos) = (turn * 40.0 + 0.4 + f32::from(step) / 16.0 * 5.5).sin_cos();
                    let reach = size * self.half;
                    path.line_to(Point::new(at.x + reach * cos, at.y + reach * sin));
                }
                path.close();
            });
            frame.fill(&leaf, pad);
        }
        for (dot, tint) in [(0.12, theme.vivid()), (0.63, theme.sun_color())] {
            for petal in 0..5_u8 {
                let (sin, cos) = (f32::from(petal) / 5.0 * TAU).sin_cos();
                let heart = self.at(dot, 0.87);
                let reach = self.half * 0.026;
                let at = Point::new(heart.x + reach * cos, heart.y + reach * sin);
                frame.fill(&Path::circle(at, reach * 0.8), mix(tint, WHITE, 0.55));
            }
        }
        let drift = 0.012 * (self.time * 0.8).sin();
        self.carp(frame, self.progress + 0.5 - drift, (KOI[1], KOI[0]));
        self.carp(frame, self.progress + drift, (KOI[0], KOI[1]));
        frame.fill(&self.disc(0.645), theme.card);
        self.band(frame, 0.945, 0.05, theme);
    }

    /// Carpa vista de cima, com o focinho em `nose`, curvada com o lago.
    fn carp(&self, frame: &mut Frame, nose: f32, (coat, patch): (Color, Color)) {
        let length = 0.105;
        let spine = |s: f32| {
            let sway = 0.03 * s * (self.time * 4.5 - s * 4.0).sin();
            (nose - s * length, 0.785 + sway)
        };
        let side = |s: f32, out: f32| {
            let (turn, radius) = spine(s);
            self.at(turn, radius + out)
        };
        let shadow = side(0.5, -0.03);
        frame.fill(&Path::circle(shadow, self.half * 0.05), faded(NIGHT, 0.08));
        for wing in [-1.0, 1.0] {
            let fin = Path::new(|path| {
                path.move_to(side(0.25, wing * 0.045));
                path.quadratic_curve_to(side(0.36, wing * 0.13), side(0.55, wing * 0.105));
                path.quadratic_curve_to(side(0.48, wing * 0.06), side(0.45, wing * 0.04));
                path.close();
            });
            frame.fill(&fin, faded(mix(coat, WHITE, 0.4), 0.85));
        }
        let tail = Path::new(|path| {
            path.move_to(side(0.88, 0.0));
            path.quadratic_curve_to(side(1.1, 0.07), side(1.38, 0.075));
            path.quadratic_curve_to(side(1.2, 0.01), side(1.32, -0.06));
            path.quadratic_curve_to(side(1.08, -0.05), side(0.88, 0.0));
            path.close();
        });
        frame.fill(&tail, mix(coat, WHITE, 0.35));
        let girth = |s: f32| 0.066 * (PI * (0.1 + 0.9 * s).powf(0.62)).sin().max(0.0) + 0.006;
        let back = (0..=12_u8).map(|i| f32::from(i) / 12.0);
        let left = back.clone().map(|s| side(s, girth(s)));
        let right = back.rev().map(|s| side(s, -girth(s)));
        frame.fill(&Self::polygon(left.chain(right)), coat);
        for (s, out, size) in [
            (0.16, 0.0, 0.034),
            (0.42, 0.018, 0.036),
            (0.66, -0.008, 0.026),
        ] {
            frame.fill(&Path::circle(side(s, out), self.half * size), patch);
        }
        for eye in [-0.034, 0.034] {
            frame.fill(&Path::circle(side(0.11, eye), self.half * 0.01), NIGHT);
        }
    }

    /// Ampulheta de latão: a areia estelar desce para o fundo e o medalhão guarda a hora.
    pub(super) fn hourglass(&self, frame: &mut Frame, theme: EstudyTheme) {
        for x in [-0.86, 0.79] {
            frame.fill(&self.block((x, -0.9), (0.07, 1.8), 0.02), BRASS[1]);
            frame.fill(&self.block((x + 0.015, -0.9), (0.018, 1.8), 0.0), BRASS[2]);
        }
        for x in [-0.825, 0.825] {
            for (y, size) in [(-0.6, 0.055), (0.0, 0.075), (0.6, 0.055)] {
                frame.fill(&Path::circle(self.xy(x, y), size * self.half), BRASS[0]);
                let shine = Path::circle(self.xy(x - 0.008, y - 0.008), size * 0.68 * self.half);
                frame.fill(&shine, BRASS[1]);
            }
        }
        let rows = || (0..=GRAINS).map(|i| -GLASS + 2.0 * GLASS * f32::from(i) / f32::from(GRAINS));
        let left = rows().map(|y| self.xy(-glass_width(y), y));
        let right = rows().rev().map(|y| self.xy(glass_width(y), y));
        let glass = Self::polygon(left.chain(right));
        frame.fill(&glass, mix(theme.card, GEMS[0], 0.13));
        self.sand(frame);
        frame.stroke(&glass, self.pen(mix(theme.card, GEMS[0], 0.42), 0.02));
        for (y, gems) in [(-0.98, -0.92), (0.86, 0.92)] {
            frame.fill(&self.block((-0.92, y), (1.84, 0.12), 0.035), BRASS[0]);
            frame.fill(&self.block((-0.9, y + 0.012), (1.8, 0.085), 0.03), BRASS[1]);
            frame.fill(
                &self.block((-0.86, y + 0.022), (1.72, 0.016), 0.0),
                BRASS[2],
            );
            for (index, gem) in (0_u8..5).zip(GEMS.into_iter().cycle()) {
                let x = -0.6 + 0.3 * f32::from(index);
                let facet = [
                    (x, gems - 0.04),
                    (x + 0.05, gems),
                    (x, gems + 0.04),
                    (x - 0.05, gems),
                ];
                frame.fill(&Self::polygon(facet.map(|(x, y)| self.xy(x, y))), gem);
            }
        }
        frame.fill(&self.disc(0.645), BRASS[0]);
        frame.fill(&self.disc(0.63), BRASS[1]);
        frame.fill(&self.disc(0.59), theme.card);
        self.band(frame, 0.608, 0.03, theme);
    }

    fn sand(&self, frame: &mut Frame) {
        // O medalhão cobre o meio: a areia anda só na faixa que aparece.
        let travel = 0.36 * self.progress;
        let heap = |from: f32, to: f32, frame: &mut Frame| {
            let depth = (to - from) / f32::from(GRAINS);
            for row in 0..GRAINS {
                let y = from + depth * f32::from(row);
                // Uma sobra embaixo cobre a emenda entre as fatias.
                let low = (y + depth * 1.3).min(to);
                let (top, base) = (glass_width(y) - 0.012, glass_width(low) - 0.012);
                let slice = [(-top, y), (top, y), (base, low), (-base, low)];
                let slice = Self::polygon(slice.map(|(x, y)| self.xy(x, y)));
                frame.fill(&slice, grain(f32::from(row) / f32::from(GRAINS)));
            }
        };
        if self.progress < 0.999 {
            heap(-0.8 + travel, -0.1, frame);
            let stream = Path::line(self.xy(0.0, 0.5), self.xy(0.0, 0.84));
            frame.stroke(&stream, self.pen(SAND[2], 0.02));
        }
        if self.progress > 0.001 {
            heap(0.84 - travel, 0.84, frame);
        }
        for star in 0..16_u16 {
            let x = (scatter(star) * 2.0 - 1.0) * 0.6;
            let below = star % 2 == 1;
            let y = if below {
                0.84 - scatter(star + 20) * travel
            } else {
                -0.8 + travel + scatter(star + 20) * 0.3
            };
            if x.hypot(y) < 0.66 || x.abs() > glass_width(y) - 0.05 {
                continue;
            }
            let pulse = 0.65 + 0.35 * (self.time * 2.2 + f32::from(star)).sin();
            let size = 0.02 + 0.018 * scatter(star + 40) * pulse;
            frame.fill(&self.glint(self.xy(x, y), size), faded(WHITE, 0.95));
        }
    }

    /// Eclipse: a lua no meio, a coroa do sol em volta e o anel de diamante.
    pub(super) fn eclipse(&self, frame: &mut Frame) {
        frame.fill(&self.disc(0.99), NIGHT);
        for step in 0..8_u8 {
            let glow = self.disc(0.93 - 0.035 * f32::from(step));
            frame.fill(&glow, faded(mix(NIGHT_GLOW, CORONA[1], 0.35), 0.1));
        }
        for star in 0..34_u16 {
            let at = self.at(scatter(star), 0.7 + 0.27 * scatter(star + 40));
            let light = 0.35 + 0.5 * scatter(star + 80);
            frame.fill(
                &Path::circle(at, (0.007 * self.half).max(0.6)),
                faded(WHITE, light),
            );
        }
        for ray in 0..56_u16 {
            let turn = (f32::from(ray) + 0.6 * scatter(ray)) / 56.0 + self.time * 0.004;
            let breath = 0.014 * (self.time * 1.3 + f32::from(ray) * 1.7).sin();
            let long = if ray % 4 == 0 { 0.1 } else { 0.045 };
            let tip = 0.67 + long + 0.05 * scatter(ray + 9) + breath;
            let beam = Self::polygon([
                self.at(turn - 0.007, 0.64),
                self.at(turn, tip),
                self.at(turn + 0.007, 0.64),
            ]);
            frame.fill(&beam, faded(CORONA[usize::from(ray % 2)], 0.75));
        }
        for (radius, alpha) in [(0.71, 0.22), (0.69, 0.35), (0.67, 1.0)] {
            frame.fill(&self.disc(radius), faded(CORONA[0], alpha));
        }
        frame.fill(&self.disc(0.655), SUN);
        frame.fill(&self.disc(0.63), MOON);
        for (turn, radius, size) in [
            (0.06, 0.52, 0.05),
            (0.36, 0.53, 0.06),
            (0.43, 0.42, 0.03),
            (0.62, 0.53, 0.045),
            (0.83, 0.54, 0.04),
        ] {
            frame.fill(
                &Path::circle(self.at(turn, radius), size * self.half),
                CRATER,
            );
        }
        self.eclipse_ring(frame);
        let diamond = self.at(0.125, 0.645);
        let pulse = 1.0 + 0.16 * (self.time * 1.9).sin();
        for (size, alpha) in [(0.12, 0.16), (0.08, 0.3), (0.045, 0.9)] {
            let halo = Path::circle(diamond, size * pulse * self.half);
            frame.fill(&halo, faded(WHITE, alpha));
        }
        frame.fill(&self.glint(diamond, 0.19 * pulse), WHITE);
    }

    fn eclipse_ring(&self, frame: &mut Frame) {
        for tick in 0..60_u16 {
            let turn = f32::from(tick) / 60.0;
            let ink = if turn < self.progress {
                SUN
            } else {
                rgb(0x006F_66A6)
            };
            let (from, width) = if tick % 5 == 0 {
                (0.918, 0.018)
            } else {
                (0.937, 0.008)
            };
            let line = Path::line(self.at(turn, from), self.at(turn, 0.958));
            frame.stroke(&line, self.pen(ink, width));
        }
        frame.stroke(&self.disc(0.87), self.pen(rgb(0x003D_3566), 0.045));
        if self.progress > 0.001 {
            let passed = self.arc(0.87, 0.0, self.progress);
            frame.stroke(&passed, self.pen(GOLD, 0.045));
            frame.stroke(&passed, self.pen(rgb(0x00FF_F3C4), 0.012));
        }
        let tip = self.at(self.progress, 0.87);
        frame.fill(&Path::circle(tip, self.half * 0.085), faded(GOLD, 0.3));
        frame.fill(&Path::circle(tip, self.half * 0.05), CORONA[1]);
        frame.fill(&Path::circle(tip, self.half * 0.036), SUN);
    }

    /// Bolhas de ar em volta de uma grande: cada uma se enche a seu tempo.
    pub(super) fn bubbles(&self, frame: &mut Frame, theme: EstudyTheme) {
        let count = 14;
        let shine = mix(theme.card, WHITE, 0.7);
        for bubble in 0..count {
            let wobble = (self.time * 1.5 + f32::from(bubble) * 1.9).sin();
            let turn = f32::from(bubble) / f32::from(count) + 0.003 * wobble;
            let size = [0.105, 0.07, 0.09, 0.058][usize::from(bubble % 4)];
            let at = self.at(turn, 0.835 + 0.012 * wobble);
            let round = Path::circle(at, size * self.half);
            let filled = self.share(bubble, count);
            frame.fill(
                &round,
                mix(mix(theme.card, self.color, 0.16), self.color, filled),
            );
            frame.stroke(&round, self.pen(mix(theme.card, self.color, 0.55), 0.014));
            let gleam = Point::new(
                at.x - size * 0.36 * self.half,
                at.y - size * 0.36 * self.half,
            );
            frame.fill(&Path::circle(gleam, size * 0.24 * self.half), shine);
        }
        frame.fill(&self.disc(0.69), theme.card);
        self.band(frame, 0.67, 0.03, theme);
        let rim = mix(theme.card, self.color, 0.22);
        for (from, to, width) in [(0.79, 0.9, 0.035), (0.925, 0.94, 0.035), (0.3, 0.38, 0.02)] {
            frame.stroke(&self.arc(0.6, from, to), self.pen(rim, width));
        }
    }

    /// Rosa dos ventos: a agulha vermelha aponta a hora.
    pub(super) fn compass(&self, frame: &mut Frame, theme: EstudyTheme) {
        let ink = mix(theme.text_primary, theme.landscape().wood, 0.45);
        let pale = mix(theme.card, theme.landscape().wood, 0.35);
        frame.fill(
            &self.disc(0.97),
            mix(theme.card, theme.landscape().wood, 0.16),
        );
        for ring in [0.97, 0.86] {
            frame.stroke(&self.disc(ring), self.pen(ink, 0.014));
        }
        for tick in 0..72_u16 {
            let turn = f32::from(tick) / 72.0;
            let from = if tick % 6 == 0 { 0.89 } else { 0.925 };
            let done = turn < self.progress;
            let line = Path::line(self.at(turn, from), self.at(turn, 0.955));
            frame.stroke(&line, self.pen(if done { self.color } else { pale }, 0.014));
        }
        for point in 0..16_u16 {
            let turn = f32::from(point) / 16.0;
            let (tip, wide) = match point % 4 {
                0 => (0.9, 0.05),
                2 => (0.81, 0.036),
                _ => (0.71, 0.02),
            };
            let done = turn < self.progress;
            let dark = if done { self.color } else { ink };
            for (side, tint) in [(-1.0, dark), (1.0, mix(theme.card, dark, 0.2))] {
                let blade = Self::polygon([
                    self.at(turn, 0.5),
                    self.at(turn + side * wide, 0.56),
                    self.at(turn, tip),
                ]);
                frame.fill(&blade, tint);
                frame.stroke(&blade, self.pen(dark, 0.008));
            }
        }
        frame.fill(&self.disc(0.645), theme.card);
        frame.stroke(&self.disc(0.645), self.pen(ink, 0.014));
        frame.stroke(&self.disc(0.61), self.pen(pale, 0.01));
        let tremble = 0.006 * (self.time * 3.1).sin() * (self.time * 0.7).cos();
        let hand = self.progress + tremble;
        let needle = Self::polygon([
            self.at(hand - 0.018, 0.645),
            self.at(hand, 0.955),
            self.at(hand + 0.018, 0.645),
        ]);
        frame.fill(&needle, COPPER);
        let hub = self.at(hand, 0.645);
        frame.fill(&Path::circle(hub, self.half * 0.05), COPPER);
        frame.fill(&Path::circle(hub, self.half * 0.022), BRASS[2]);
    }

    /// Ficha de fliperama: a borda de pontos acende e um brilho atravessa.
    pub(super) fn coin(&self, frame: &mut Frame, theme: EstudyTheme) {
        let cell = 2.0 / f32::from(PIXELS);
        let unlit = mix(theme.card, theme.text_muted, 0.24);
        let sweep = (self.time * 0.9).rem_euclid(5.0) * 1.6 - 1.9;
        frame.fill(&self.disc(0.68), theme.card);
        for index in 0..PIXELS * PIXELS {
            let x = (f32::from(index % PIXELS) + 0.5) * cell - 1.0;
            let y = (f32::from(index / PIXELS) + 0.5) * cell - 1.0;
            let reach = x.hypot(y);
            if !(0.66..1.0).contains(&reach) {
                continue;
            }
            let turn = (y.atan2(x) / TAU + 0.25).rem_euclid(1.0);
            let lit = turn < self.progress;
            let edge = !(0.735..0.92).contains(&reach);
            let tint = match (lit, edge) {
                (true, true) => BRASS[0],
                (true, false) if (x + y - sweep).abs() < 0.13 => SUN,
                (true, false) => GOLD,
                (false, true) => mix(unlit, theme.text_muted, 0.35),
                (false, false) => unlit,
            };
            let corner = (x - cell * 0.5, y - cell * 0.5);
            // Um fio a mais evita a fresta entre os pontos.
            let side = cell + 0.6 / self.half.max(1.0);
            frame.fill(&self.block(corner, (side, side), 0.0), tint);
        }
    }
}
