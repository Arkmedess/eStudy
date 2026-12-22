//! Vaso botânico minimalista em `Canvas` representando o estágio atual dos ciclos de foco.

use std::cell::Cell;

use estudy_ui_kit::{CategoryColor, EstudyTheme, ThemeMode};
use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Theme};

use super::state::BotanicalStage;

/// Programa `Canvas` que desenha um vaso de cerâmica minimalista com planta evolutiva.
pub struct PlantPotProgram {
    /// Nível evolutivo atual (`1..=5`, com `cycles == 0` desenhando a semente).
    pub cycles_today: u32,
    /// Estágio calculado para os ciclos do dia.
    pub stage: BotanicalStage,
    /// Indica se existe uma sessão de foco em andamento.
    pub is_growing: bool,
    /// Ciclo ainda não cumprido: vaso menor.
    pub faded: bool,
    /// Tema visual ativo.
    pub theme: EstudyTheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlantPotKey {
    cycles_today: u32,
    is_growing: bool,
    faded: bool,
    mode: ThemeMode,
    accent_bits: u32,
    width: u32,
    height: u32,
}

/// Estado interno de cache de geometria do [`PlantPotProgram`].
#[derive(Default)]
pub struct PlantPotCache {
    cache: canvas::Cache,
    key: Cell<Option<PlantPotKey>>,
}

impl<Message> canvas::Program<Message> for PlantPotProgram {
    type State = PlantPotCache;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = PlantPotKey {
            cycles_today: self.cycles_today,
            is_growing: self.is_growing,
            faded: self.faded,
            mode: self.theme.mode,
            accent_bits: self.theme.accent.r.to_bits()
                ^ self.theme.accent.g.to_bits().rotate_left(7),
            width: bounds.width.round().to_bits(),
            height: bounds.height.round().to_bits(),
        };
        if state.key.get() != Some(key) {
            state.cache.clear();
            state.key.set(Some(key));
        }

        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            draw_pot_scene(frame, bounds.width, bounds.height, self);
        });
        vec![geometry]
    }
}

/// Cria o elemento `Canvas` do vaso de planta do ciclo.
#[must_use]
pub fn view_plant_pot_canvas<'a, Message: 'a>(
    cycles_today: u32,
    stage: BotanicalStage,
    is_growing: bool,
    height: f32,
    faded: bool,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(PlantPotProgram {
        cycles_today,
        stage,
        is_growing,
        faded,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

fn draw_pot_scene(frame: &mut Frame, w: f32, h: f32, prog: &PlantPotProgram) {
    let cx = w * 0.5;
    let is_dark = prog.theme.mode == ThemeMode::Dark;
    let saucer_y = h * 0.87;
    let pot_h = if prog.faded {
        h * 0.30
    } else {
        (h * 0.30).clamp(28.0, 50.0)
    };
    let pot_top_y = saucer_y - pot_h;
    let pot_top_w = (pot_h * 1.48).clamp(28.0, 68.0);
    let pot_bot_w = pot_top_w * 0.72;

    draw_plant_foliage(frame, cx, pot_top_y + 2.0, pot_h, prog);
    draw_ceramic_pot(
        frame, cx, pot_top_y, saucer_y, pot_top_w, pot_bot_w, is_dark, prog.theme,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_ceramic_pot(
    frame: &mut Frame,
    cx: f32,
    top_y: f32,
    saucer_y: f32,
    top_w: f32,
    bot_w: f32,
    is_dark: bool,
    theme: EstudyTheme,
) {
    let terracotta = CategoryColor::Terracotta.solid(theme);
    let pot_main = if is_dark {
        Color {
            r: (terracotta.r * 0.82).min(1.0),
            g: (terracotta.g * 0.76).min(1.0),
            b: (terracotta.b * 0.72).min(1.0),
            a: 1.0,
        }
    } else {
        Color::from_rgb8(0xC2, 0x7A, 0x5B)
    };
    let pot_rim = if is_dark {
        Color::from_rgb8(0xB8, 0x73, 0x58)
    } else {
        Color::from_rgb8(0xCE, 0x89, 0x6A)
    };
    let pot_shade = Color::from_rgba(0.0, 0.0, 0.0, if is_dark { 0.24 } else { 0.14 });
    let soil = if is_dark {
        Color::from_rgb8(0x3B, 0x2F, 0x25)
    } else {
        Color::from_rgb8(0x52, 0x41, 0x34)
    };

    // Sombra suave na base.
    let shadow_ellipse = Path::rounded_rectangle(
        Point::new(cx - bot_w * 0.66, saucer_y + 2.0),
        iced::Size::new(bot_w * 1.32, 6.0),
        3.0.into(),
    );
    frame.fill(
        &shadow_ellipse,
        Color::from_rgba(0.0, 0.0, 0.0, if is_dark { 0.34 } else { 0.10 }),
    );

    // Pires delicado.
    let saucer = Path::rounded_rectangle(
        Point::new(cx - bot_w * 0.62, saucer_y - 4.0),
        iced::Size::new(bot_w * 1.24, 6.5),
        3.2.into(),
    );
    frame.fill(&saucer, pot_rim);

    // Corpo trapezoidal do vaso.
    let body = Path::new(|b| {
        b.move_to(Point::new(cx - top_w * 0.48, top_y + 5.0));
        b.line_to(Point::new(cx + top_w * 0.48, top_y + 5.0));
        b.line_to(Point::new(cx + bot_w * 0.5, saucer_y - 3.0));
        b.line_to(Point::new(cx - bot_w * 0.5, saucer_y - 3.0));
        b.close();
    });
    frame.fill(&body, pot_main);

    // Sombra lateral para volume sutil.
    let shade = Path::new(|b| {
        b.move_to(Point::new(cx + top_w * 0.14, top_y + 5.0));
        b.line_to(Point::new(cx + top_w * 0.48, top_y + 5.0));
        b.line_to(Point::new(cx + bot_w * 0.5, saucer_y - 3.0));
        b.line_to(Point::new(cx + bot_w * 0.14, saucer_y - 3.0));
        b.close();
    });
    frame.fill(&shade, pot_shade);

    // Borda superior do vaso (rim) + brilho cerâmico sutil.
    let rim = Path::rounded_rectangle(
        Point::new(cx - top_w * 0.54, top_y - 1.0),
        iced::Size::new(top_w * 1.08, 8.5),
        4.0.into(),
    );
    frame.fill(&rim, pot_rim);
    let glint = Path::rounded_rectangle(
        Point::new(cx - top_w * 0.44, top_y + 1.0),
        iced::Size::new(top_w * 0.24, 2.5),
        1.2.into(),
    );
    frame.fill(
        &glint,
        Color::from_rgba(1.0, 1.0, 1.0, if is_dark { 0.16 } else { 0.30 }),
    );

    // Terra visível no topo.
    let soil_top = Path::rounded_rectangle(
        Point::new(cx - top_w * 0.44, top_y - 2.0),
        iced::Size::new(top_w * 0.88, 5.0),
        2.5.into(),
    );
    frame.fill(&soil_top, soil);
}

fn draw_plant_foliage(frame: &mut Frame, cx: f32, soil_y: f32, pot_h: f32, prog: &PlantPotProgram) {
    let is_dark = prog.theme.mode == ThemeMode::Dark;
    let stem = if is_dark {
        Color::from_rgb8(0x7B, 0xA8, 0x76)
    } else {
        Color::from_rgb8(0x47, 0x6A, 0x4D)
    };
    let light = if is_dark {
        Color::from_rgb8(0x9E, 0xC9, 0x8F)
    } else {
        Color::from_rgb8(0x6D, 0x99, 0x68)
    };
    let dark = prog.theme.accent;
    let bloom = if is_dark {
        Color::from_rgb8(0xEC, 0xA8, 0xBE)
    } else {
        Color::from_rgb8(0xD6, 0x7A, 0x98)
    };

    match prog.cycles_today {
        0 => draw_seed(frame, cx, soil_y, light),
        1 => draw_sprout(frame, cx, soil_y, pot_h, stem, light, dark),
        2..=3 => draw_young_plant(frame, cx, soil_y, pot_h, stem, light, dark),
        4..=5 => draw_lush_plant(frame, cx, soil_y, pot_h, stem, light, dark, bloom),
        _ => draw_blooming_canopy(
            frame,
            cx,
            soil_y,
            pot_h,
            stem,
            light,
            dark,
            bloom,
            prog.stage.level >= 5,
        ),
    }
}

fn draw_seed(frame: &mut Frame, cx: f32, soil_y: f32, light: Color) {
    // Micro-broto nascendo para que o vaso já tenha charme visual no início do dia.
    let stem = Color::from_rgb8(0x5B, 0x82, 0x5A);
    draw_stem(frame, cx, soil_y, cx, soil_y - 14.0, stem, 2.4);
    draw_leaf(frame, cx, soil_y - 12.0, -11.0, -7.0, 5.2, light);
    draw_leaf(frame, cx, soil_y - 11.0, 11.0, -8.0, 5.0, light);
}

fn draw_sprout(
    frame: &mut Frame,
    cx: f32,
    soil_y: f32,
    pot_h: f32,
    stem: Color,
    light: Color,
    dark: Color,
) {
    let h = pot_h * 0.72;
    draw_stem(frame, cx, soil_y, cx, soil_y - h, stem, 2.8);
    draw_leaf(frame, cx, soil_y - h * 0.85, -18.0, -9.0, 7.5, light);
    draw_leaf(frame, cx, soil_y - h * 0.78, 18.0, -11.0, 7.5, dark);
}

fn draw_young_plant(
    frame: &mut Frame,
    cx: f32,
    soil_y: f32,
    pot_h: f32,
    stem: Color,
    light: Color,
    dark: Color,
) {
    let h = pot_h * 1.05;
    draw_stem(frame, cx, soil_y, cx - 1.5, soil_y - h, stem, 3.0);
    draw_leaf(frame, cx, soil_y - h * 0.45, -20.0, -10.0, 8.5, dark);
    draw_leaf(frame, cx, soil_y - h * 0.52, 21.0, -11.0, 8.5, light);
    draw_leaf(frame, cx - 1.0, soil_y - h * 0.85, -16.0, -14.0, 8.0, light);
    draw_leaf(frame, cx - 1.0, soil_y - h * 0.90, 15.0, -14.0, 7.5, dark);
}

#[allow(clippy::too_many_arguments)]
fn draw_lush_plant(
    frame: &mut Frame,
    cx: f32,
    soil_y: f32,
    pot_h: f32,
    stem: Color,
    light: Color,
    dark: Color,
    bloom: Color,
) {
    let h = pot_h * 1.25;
    draw_stem(frame, cx, soil_y, cx, soil_y - h, stem, 3.4);
    draw_leaf(frame, cx, soil_y - h * 0.36, -24.0, -8.0, 9.5, dark);
    draw_leaf(frame, cx, soil_y - h * 0.42, 25.0, -9.0, 9.5, light);
    draw_leaf(frame, cx, soil_y - h * 0.68, -22.0, -13.0, 9.0, light);
    draw_leaf(frame, cx, soil_y - h * 0.72, 22.0, -13.0, 9.0, dark);
    draw_leaf(frame, cx, soil_y - h * 0.95, 0.0, -18.0, 8.0, light);
    frame.fill(
        &Path::circle(Point::new(cx - 12.0, soil_y - h * 0.90), 4.0),
        bloom,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 12.0, soil_y - h * 0.82), 3.6),
        bloom,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_blooming_canopy(
    frame: &mut Frame,
    cx: f32,
    soil_y: f32,
    pot_h: f32,
    stem: Color,
    light: Color,
    dark: Color,
    bloom: Color,
    max_stage: bool,
) {
    let h = pot_h * 1.18;
    draw_stem(frame, cx, soil_y, cx - 2.0, soil_y - h, stem, 4.5);
    draw_stem(
        frame,
        cx - 1.0,
        soil_y - h * 0.55,
        cx - 18.0,
        soil_y - h * 0.92,
        stem,
        2.8,
    );
    draw_stem(
        frame,
        cx - 1.0,
        soil_y - h * 0.62,
        cx + 18.0,
        soil_y - h * 0.90,
        stem,
        2.8,
    );
    let crown = if max_stage { bloom } else { light };
    frame.fill(
        &Path::circle(Point::new(cx - 20.0, soil_y - h * 0.96), 13.0),
        dark,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 19.0, soil_y - h * 0.94), 12.5),
        dark,
    );
    frame.fill(
        &Path::circle(Point::new(cx, soil_y - h * 1.16), 16.5),
        crown,
    );
    frame.fill(
        &Path::circle(Point::new(cx - 10.0, soil_y - h * 1.06), 10.0),
        bloom,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 11.0, soil_y - h * 1.04), 9.0),
        bloom,
    );
}

fn draw_stem(frame: &mut Frame, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
    let path = Path::new(|b| {
        b.move_to(Point::new(x1, y1));
        b.quadratic_curve_to(
            Point::new(f32::midpoint(x1, x2) - 3.0, f32::midpoint(y1, y2)),
            Point::new(x2, y2),
        );
    });
    frame.stroke(
        &path,
        Stroke::default()
            .with_color(color)
            .with_width(width)
            .with_line_cap(LineCap::Round),
    );
}

fn draw_leaf(
    frame: &mut Frame,
    base_x: f32,
    base_y: f32,
    dx: f32,
    dy: f32,
    spread: f32,
    color: Color,
) {
    let tip = Point::new(base_x + dx, base_y + dy);
    let len = dx.hypot(dy).max(1.0);
    let nx = -dy / len * spread;
    let ny = dx / len * spread;
    let mid_x = base_x + dx * 0.52;
    let mid_y = base_y + dy * 0.52;

    let leaf = Path::new(|b| {
        b.move_to(Point::new(base_x, base_y));
        b.quadratic_curve_to(Point::new(mid_x + nx, mid_y + ny), tip);
        b.quadratic_curve_to(
            Point::new(mid_x - nx, mid_y - ny),
            Point::new(base_x, base_y),
        );
        b.close();
    });
    frame.fill(&leaf, color);
}
