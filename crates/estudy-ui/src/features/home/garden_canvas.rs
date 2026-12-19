//! Canvas vetorial do canteiro botânico estilo Forest / `Snoopy_Vault` para a tela inicial.

use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use estudy_ui_kit::{CategoryColor, EstudyTheme, ThemeMode, ThemePreset};
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use super::state::{BotanicalStage, GardenOrnament};

/// Programa `Canvas` que desenha a ilha botânica, o estágio da planta e os enfeites ativos.
pub struct GardenBedProgram<'a> {
    /// Estágio atual da planta calculado pelos ciclos focados hoje.
    pub stage: BotanicalStage,
    /// Enfeites ativos selecionados pelo usuário.
    pub ornaments: &'a [GardenOrnament],
    /// Indica se há um bloco Pomodoro rodando no momento (ativa brilho sutil).
    pub is_growing: bool,
    /// Tema ativo do eStudy.
    pub theme: EstudyTheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GardenRenderKey {
    stage_level: u8,
    stage_title: &'static str,
    ornaments_hash: u64,
    is_growing: bool,
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

/// Estado interno de cache de geometria do [`GardenBedProgram`].
#[derive(Default)]
pub struct GardenCanvasState {
    cache: canvas::Cache,
    render_key: Cell<Option<GardenRenderKey>>,
}

impl<Message> canvas::Program<Message> for GardenBedProgram<'_> {
    type State = GardenCanvasState;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut hasher = DefaultHasher::new();
        self.ornaments.hash(&mut hasher);
        let key = GardenRenderKey {
            stage_level: self.stage.level,
            stage_title: self.stage.title,
            ornaments_hash: hasher.finish(),
            is_growing: self.is_growing,
            preset: self.theme.preset,
            mode: self.theme.mode,
            width: bounds.width.round().max(0.0) as u32,
            height: bounds.height.round().max(0.0) as u32,
        };
        if state.render_key.get() != Some(key) {
            state.cache.clear();
            state.render_key.set(Some(key));
        }

        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            let w = bounds.width;
            let h = bounds.height;
            let cx = w * 0.5;
            let ground_y = h * 0.75;

            draw_sky_and_halo(frame, cx, ground_y, w, h, self.is_growing, self.theme);
            draw_island_bed(frame, cx, ground_y, w, h, self.theme);
            draw_plant_stage(frame, cx, ground_y, self.stage, self.theme);
            draw_ornaments(frame, cx, ground_y, self.ornaments, self.theme);
        });

        vec![geometry]
    }
}

/// Renderiza o widget `Canvas` do canteiro botânico com altura fixa calibrada.
pub fn view_garden_bed_canvas<'a, Message: 'a>(
    stage: BotanicalStage,
    ornaments: &'a [GardenOrnament],
    is_growing: bool,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(GardenBedProgram {
        stage,
        ornaments,
        is_growing,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

fn draw_sky_and_halo(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    w: f32,
    h: f32,
    is_growing: bool,
    theme: EstudyTheme,
) {
    let halo_r = (w.min(h * 2.2) * 0.30).clamp(40.0, 74.0);
    let halo_alpha = if is_growing { 0.22 } else { 0.13 };
    let halo_color = Color {
        a: halo_alpha,
        ..theme.accent
    };
    frame.fill(
        &Path::circle(Point::new(cx, ground_y - 30.0), halo_r),
        halo_color,
    );

    if is_growing {
        let ring = Path::circle(Point::new(cx, ground_y - 30.0), halo_r * 0.78);
        frame.stroke(
            &ring,
            Stroke::default()
                .with_color(Color {
                    a: 0.28,
                    ..theme.accent
                })
                .with_width(1.2),
        );
    }

    // Estrelas / partículas sutis no céu para dar profundidade de estufa Forest
    let glint = Color {
        a: if is_growing { 0.65 } else { 0.28 },
        ..CategoryColor::Ochre.solid(theme)
    };
    for (dx, dy, r) in [(-46.0, -48.0, 1.8), (44.0, -52.0, 2.0), (14.0, -64.0, 1.5)] {
        if ground_y + dy > 6.0 {
            frame.fill(&Path::circle(Point::new(cx + dx, ground_y + dy), r), glint);
        }
    }
}

fn draw_island_bed(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    w: f32,
    h: f32,
    theme: EstudyTheme,
) {
    let bed_w = (w * 0.80).clamp(150.0, 260.0);
    let bed_x = cx - bed_w * 0.5;
    let soil_h = (h - ground_y - 6.0).clamp(12.0, 20.0);

    let soil_color = if theme.mode == ThemeMode::Dark {
        Color::from_rgb8(0x52, 0x3e, 0x2d)
    } else {
        Color::from_rgb8(0x94, 0x6f, 0x4f)
    };
    let grass_color = CategoryColor::Sage.solid(theme);
    let grass_highlight = Color {
        a: 0.36,
        ..theme.accent
    };

    // Base de madeira/terracota arredondada do canteiro
    let soil_rect = Path::rounded_rectangle(
        Point::new(bed_x + 8.0, ground_y + 3.0),
        Size::new(bed_w - 16.0, soil_h),
        7.0.into(),
    );
    frame.fill(&soil_rect, soil_color);

    // Gramado fofo com relevo duplo
    let turf_rect = Path::rounded_rectangle(
        Point::new(bed_x, ground_y - 6.0),
        Size::new(bed_w, 14.0),
        7.0.into(),
    );
    frame.fill(&turf_rect, grass_color);

    let turf_top = Path::rounded_rectangle(
        Point::new(bed_x + 14.0, ground_y - 5.0),
        Size::new(bed_w - 28.0, 5.0),
        3.5.into(),
    );
    frame.fill(&turf_top, grass_highlight);
}

fn draw_plant_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    stage: BotanicalStage,
    theme: EstudyTheme,
) {
    let trunk_color = if theme.mode == ThemeMode::Dark {
        Color::from_rgb8(0x9a, 0x77, 0x56)
    } else {
        Color::from_rgb8(0x6b, 0x4c, 0x34)
    };
    let leaf_main = theme.accent;
    let leaf_sage = CategoryColor::Sage.solid(theme);
    let blossom = CategoryColor::Coral.solid(theme);
    let gold_spark = CategoryColor::Ochre.solid(theme);

    let is_planted_seed = stage.level <= 1 && stage.next_target_cycles == Some(1);
    if is_planted_seed {
        draw_seed_stage(frame, cx, ground_y, trunk_color, leaf_main, gold_spark);
        return;
    }

    match stage.level {
        0 | 1 => draw_seedling_stage(frame, cx, ground_y, leaf_main, leaf_sage),
        2 => draw_sprout_stage(frame, cx, ground_y, trunk_color, leaf_main, leaf_sage),
        3 => draw_cherry_stage(frame, cx, ground_y, trunk_color, blossom),
        4 => draw_pine_stage(frame, cx, ground_y, trunk_color, leaf_main, leaf_sage),
        _ => draw_magic_forest_stage(
            frame,
            cx,
            ground_y,
            trunk_color,
            leaf_main,
            leaf_sage,
            blossom,
            gold_spark,
        ),
    }
}

fn draw_seed_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    trunk_color: Color,
    leaf_main: Color,
    gold_spark: Color,
) {
    // Monte de terra fofa + semente pronta para germinar no primeiro ciclo
    frame.fill(
        &Path::circle(Point::new(cx, ground_y - 2.0), 10.5),
        trunk_color,
    );
    frame.fill(
        &Path::circle(Point::new(cx, ground_y - 9.0), 5.2),
        gold_spark,
    );
    let tip = Path::line(
        Point::new(cx, ground_y - 12.0),
        Point::new(cx + 3.0, ground_y - 20.0),
    );
    frame.stroke(
        &tip,
        Stroke::default().with_color(leaf_main).with_width(2.4),
    );
    frame.fill(
        &Path::circle(Point::new(cx + 4.5, ground_y - 20.5), 3.5),
        leaf_main,
    );
}

fn draw_seedling_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    leaf_main: Color,
    leaf_sage: Color,
) {
    let stem = Path::line(
        Point::new(cx, ground_y - 4.0),
        Point::new(cx, ground_y - 28.0),
    );
    frame.stroke(
        &stem,
        Stroke::default().with_color(leaf_sage).with_width(3.0),
    );
    frame.fill(
        &Path::circle(Point::new(cx - 8.0, ground_y - 25.0), 6.5),
        leaf_main,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 8.0, ground_y - 29.0), 6.5),
        leaf_sage,
    );
}

fn draw_sprout_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    trunk_color: Color,
    leaf_main: Color,
    leaf_sage: Color,
) {
    let stem = Path::line(
        Point::new(cx, ground_y - 4.0),
        Point::new(cx, ground_y - 42.0),
    );
    frame.stroke(
        &stem,
        Stroke::default().with_color(trunk_color).with_width(3.6),
    );
    frame.fill(
        &Path::circle(Point::new(cx - 10.0, ground_y - 30.0), 8.0),
        leaf_sage,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 10.0, ground_y - 34.0), 8.5),
        leaf_main,
    );
    frame.fill(
        &Path::circle(Point::new(cx, ground_y - 44.0), 10.0),
        leaf_main,
    );
}

fn draw_cherry_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    trunk_color: Color,
    blossom: Color,
) {
    let trunk = Path::line(
        Point::new(cx, ground_y - 4.0),
        Point::new(cx, ground_y - 44.0),
    );
    frame.stroke(
        &trunk,
        Stroke::default().with_color(trunk_color).with_width(5.0),
    );
    frame.fill(
        &Path::circle(Point::new(cx - 14.0, ground_y - 42.0), 13.0),
        blossom,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 14.0, ground_y - 42.0), 13.0),
        blossom,
    );
    frame.fill(
        &Path::circle(Point::new(cx, ground_y - 52.0), 15.0),
        Color { a: 0.92, ..blossom },
    );
    frame.fill(
        &Path::circle(Point::new(cx - 5.0, ground_y - 48.0), 4.0),
        Color::from_rgba(1.0, 0.96, 0.98, 0.55),
    );
}

fn draw_pine_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    trunk_color: Color,
    leaf_main: Color,
    leaf_sage: Color,
) {
    let trunk = Path::line(
        Point::new(cx, ground_y - 4.0),
        Point::new(cx, ground_y - 26.0),
    );
    frame.stroke(
        &trunk,
        Stroke::default().with_color(trunk_color).with_width(5.5),
    );
    for (y_off, half_w, tier_h, col) in [
        (16.0, 26.0, 22.0, leaf_sage),
        (30.0, 21.0, 21.0, leaf_main),
        (44.0, 15.0, 20.0, leaf_sage),
    ] {
        let tri = Path::new(|b| {
            b.move_to(Point::new(cx, ground_y - y_off - tier_h));
            b.line_to(Point::new(cx + half_w, ground_y - y_off));
            b.line_to(Point::new(cx - half_w, ground_y - y_off));
            b.close();
        });
        frame.fill(&tri, col);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_magic_forest_stage(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    trunk_color: Color,
    leaf_main: Color,
    leaf_sage: Color,
    blossom: Color,
    gold_spark: Color,
) {
    let trunk = Path::line(
        Point::new(cx, ground_y - 4.0),
        Point::new(cx, ground_y - 46.0),
    );
    frame.stroke(
        &trunk,
        Stroke::default().with_color(trunk_color).with_width(5.5),
    );
    frame.fill(
        &Path::circle(Point::new(cx, ground_y - 50.0), 18.0),
        leaf_main,
    );
    frame.fill(
        &Path::circle(Point::new(cx - 16.0, ground_y - 42.0), 13.0),
        leaf_sage,
    );
    frame.fill(
        &Path::circle(Point::new(cx + 16.0, ground_y - 42.0), 13.0),
        blossom,
    );
    for (dx, dy) in [(-24.0, -58.0), (26.0, -56.0), (0.0, -72.0)] {
        frame.fill(
            &Path::circle(Point::new(cx + dx, ground_y + dy), 2.3),
            gold_spark,
        );
    }
}

fn draw_ornaments(
    frame: &mut canvas::Frame,
    cx: f32,
    ground_y: f32,
    ornaments: &[GardenOrnament],
    theme: EstudyTheme,
) {
    let stone_color = theme.text_muted;
    let lantern_glow = CategoryColor::Ochre.solid(theme);
    let cap_red = CategoryColor::Terracotta.solid(theme);

    for &orn in ornaments {
        match orn {
            GardenOrnament::ZenStone => {
                frame.fill(
                    &Path::rounded_rectangle(
                        Point::new(cx - 64.0, ground_y - 12.0),
                        Size::new(20.0, 9.0),
                        4.5.into(),
                    ),
                    stone_color,
                );
                frame.fill(
                    &Path::rounded_rectangle(
                        Point::new(cx - 59.0, ground_y - 18.0),
                        Size::new(11.0, 6.5),
                        3.5.into(),
                    ),
                    Color {
                        a: 0.78,
                        ..stone_color
                    },
                );
            }
            GardenOrnament::PaperLantern => {
                let pole = Path::line(
                    Point::new(cx + 54.0, ground_y - 4.0),
                    Point::new(cx + 54.0, ground_y - 26.0),
                );
                frame.stroke(
                    &pole,
                    Stroke::default()
                        .with_color(theme.text_muted)
                        .with_width(2.0),
                );
                frame.fill(
                    &Path::circle(Point::new(cx + 54.0, ground_y - 28.0), 11.0),
                    Color {
                        a: 0.22,
                        ..lantern_glow
                    },
                );
                frame.fill(
                    &Path::rounded_rectangle(
                        Point::new(cx + 48.0, ground_y - 34.0),
                        Size::new(12.0, 12.0),
                        4.0.into(),
                    ),
                    lantern_glow,
                );
            }
            GardenOrnament::Mushrooms => {
                for (dx, r) in [(-34.0, 6.2), (-23.0, 4.4)] {
                    frame.fill(
                        &Path::rectangle(
                            Point::new(cx + dx - 1.7, ground_y - 11.5),
                            Size::new(3.4, 7.5),
                        ),
                        Color::from_rgb8(0xf4, 0xef, 0xe6),
                    );
                    frame.fill(
                        &Path::circle(Point::new(cx + dx, ground_y - 12.5), r),
                        cap_red,
                    );
                    frame.fill(
                        &Path::circle(Point::new(cx + dx - 1.5, ground_y - 13.8), 1.3),
                        Color::from_rgb8(0xfb, 0xf8, 0xf2),
                    );
                }
            }
            GardenOrnament::Mochi => {
                draw_mochi_companion(frame, cx + 31.0, ground_y - 10.0, theme);
            }
        }
    }
}

fn draw_mochi_companion(frame: &mut canvas::Frame, body_x: f32, body_y: f32, theme: EstudyTheme) {
    let fur = Color::from_rgb8(0xf7, 0xf2, 0xe8);
    let ear_patch = CategoryColor::Ochre.solid(theme);
    let cheek = CategoryColor::Coral.solid(theme);

    frame.fill(
        &Path::circle(Point::new(body_x + 8.0, body_y + 1.5), 3.6),
        fur,
    );
    frame.fill(&Path::circle(Point::new(body_x, body_y), 9.2), fur);
    let left_ear = Path::new(|b| {
        b.move_to(Point::new(body_x - 6.8, body_y - 8.5));
        b.line_to(Point::new(body_x - 5.2, body_y - 16.5));
        b.line_to(Point::new(body_x - 0.8, body_y - 10.5));
        b.close();
    });
    let right_ear = Path::new(|b| {
        b.move_to(Point::new(body_x + 0.8, body_y - 10.5));
        b.line_to(Point::new(body_x + 5.2, body_y - 16.5));
        b.line_to(Point::new(body_x + 6.8, body_y - 8.5));
        b.close();
    });
    frame.fill(&left_ear, ear_patch);
    frame.fill(&right_ear, theme.text_primary);
    frame.fill(&Path::circle(Point::new(body_x, body_y - 7.5), 7.2), fur);

    frame.fill(
        &Path::circle(Point::new(body_x - 2.6, body_y - 8.0), 1.05),
        theme.text_primary,
    );
    frame.fill(
        &Path::circle(Point::new(body_x + 2.6, body_y - 8.0), 1.05),
        theme.text_primary,
    );
    frame.fill(
        &Path::circle(Point::new(body_x - 4.3, body_y - 6.2), 1.4),
        Color { a: 0.45, ..cheek },
    );
    frame.fill(
        &Path::circle(Point::new(body_x + 4.3, body_y - 6.2), 1.4),
        Color { a: 0.45, ..cheek },
    );
    frame.fill(&Path::circle(Point::new(body_x, body_y - 6.6), 0.9), cheek);
}
