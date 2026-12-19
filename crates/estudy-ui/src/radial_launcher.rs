//! Seletor radial minimalista em arco (`Canvas`) para navegação rápida entre os módulos do eStudy.

use std::f32::consts::{FRAC_PI_2, TAU};

use estudy_ui_kit::widgets::illustrated_svg_themed;
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, IllustratedIcon,
};
use iced::widget::canvas::{self, Geometry, Path, Stroke, Text as CanvasText};
use iced::widget::{canvas as iced_canvas, container, mouse_area, opaque, stack, text};
use iced::{Color, Element, Length, Padding, Point, Rectangle, Renderer, Theme, mouse};

use crate::command_palette::AppRoute;

/// Metadados visuais de cada setor exibido no seletor radial.
#[derive(Clone, Copy)]
pub struct RadialRouteSlot {
    /// Rota de destino.
    pub route: AppRoute,
    /// Ícone ilustrado correspondente.
    pub icon: IllustratedIcon,
    /// Descrição curta exibida no núcleo central ao passar o cursor.
    pub summary: &'static str,
    /// Atalho de teclado exibido no centro.
    pub shortcut: &'static str,
}

/// As 7 rotas principais distribuídas ao longo do anel radial.
pub const RADIAL_ROUTES: [RadialRouteSlot; 7] = [
    RadialRouteSlot {
        route: AppRoute::Home,
        icon: IllustratedIcon::Home,
        summary: "Mesa do dia",
        shortcut: "Ctrl+1",
    },
    RadialRouteSlot {
        route: AppRoute::Projects,
        icon: IllustratedIcon::Tasks,
        summary: "Semana e Kanban",
        shortcut: "Ctrl+2",
    },
    RadialRouteSlot {
        route: AppRoute::Habits,
        icon: IllustratedIcon::Habits,
        summary: "Rotina e constância",
        shortcut: "Ctrl+3",
    },
    RadialRouteSlot {
        route: AppRoute::SecondBrain,
        icon: IllustratedIcon::SecondBrain,
        summary: "Notas e grafo",
        shortcut: "Ctrl+4",
    },
    RadialRouteSlot {
        route: AppRoute::Calendar,
        icon: IllustratedIcon::Calendar,
        summary: "Mês e compromissos",
        shortcut: "Ctrl+5",
    },
    RadialRouteSlot {
        route: AppRoute::Studies,
        icon: IllustratedIcon::Studies,
        summary: "Ciclo e revisões",
        shortcut: "Ctrl+6",
    },
    RadialRouteSlot {
        route: AppRoute::Bookshelf,
        icon: IllustratedIcon::Bookshelf,
        summary: "Leituras e notas",
        shortcut: "Ctrl+7",
    },
];

const DIAL_SIZE: f32 = 408.0;
const INNER_RADIUS: f32 = 76.0;
const OUTER_RADIUS: f32 = 194.0;
const ICON_RING_RADIUS: f32 = 132.0;
const ICON_SIZE: f32 = 24.0;

/// Renderiza o seletor radial em arco sobre um fundo esmaecido que fecha ao clicar fora ou `Esc`.
pub fn view_radial_module_launcher<'a, Message: Clone + 'a>(
    active_route: AppRoute,
    theme: EstudyTheme,
    on_select: impl Fn(AppRoute) -> Message + 'a,
    on_close: Message,
) -> Element<'a, Message> {
    let scrim = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.28).into()),
                ..container::Style::default()
            }),
    )
    .on_press(on_close);

    let dial_canvas = iced_canvas(RadialArcProgram {
        active_route,
        theme,
        on_select: Box::new(on_select),
    })
    .width(Length::Fixed(DIAL_SIZE))
    .height(Length::Fixed(DIAL_SIZE));

    let mut dial_layers: Vec<Element<'a, Message>> = vec![dial_canvas.into()];

    let center = DIAL_SIZE * 0.5;
    let total = RADIAL_ROUTES.len();
    for (idx, slot) in RADIAL_ROUTES.iter().enumerate() {
        let angle = sector_mid_angle(idx, total);
        let cx = center + ICON_RING_RADIUS * angle.cos();
        let cy = center + ICON_RING_RADIUS * angle.sin();
        let icon_widget = container(illustrated_svg_themed(slot.icon, ICON_SIZE, theme))
            .width(Length::Fixed(DIAL_SIZE))
            .height(Length::Fixed(DIAL_SIZE))
            .padding(Padding {
                top: (cy - ICON_SIZE * 0.5 - 10.0).max(0.0),
                left: (cx - ICON_SIZE * 0.5).max(0.0),
                right: 0.0,
                bottom: 0.0,
            });
        dial_layers.push(icon_widget.into());
    }

    let dial = opaque(
        container(
            stack(dial_layers)
                .width(Length::Fixed(DIAL_SIZE))
                .height(Length::Fixed(DIAL_SIZE)),
        )
        .width(Length::Fixed(DIAL_SIZE))
        .height(Length::Fixed(DIAL_SIZE)),
    );

    stack![
        scrim,
        container(dial)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

struct RadialArcProgram<'a, Message> {
    active_route: AppRoute,
    theme: EstudyTheme,
    on_select: Box<dyn Fn(AppRoute) -> Message + 'a>,
}

impl<Message: Clone> canvas::Program<Message> for RadialArcProgram<'_, Message> {
    type State = Option<usize>;

    fn update(
        &self,
        hovered: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let cursor_pos = cursor.position_in(bounds);

        if let iced::Event::Mouse(mouse::Event::CursorMoved { .. }) = event {
            let next = cursor_pos.and_then(|pos| hit_test_sector(pos, bounds.size()));
            if *hovered != next {
                *hovered = next;
                return Some(canvas::Action::request_redraw());
            }
        }

        if let iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && let Some(pos) = cursor_pos
            && let Some(idx) = hit_test_sector(pos, bounds.size())
            && let Some(slot) = RADIAL_ROUTES.get(idx)
        {
            return Some(canvas::Action::publish((self.on_select)(slot.route)));
        }

        None
    }

    fn draw(
        &self,
        hovered: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let total = RADIAL_ROUTES.len();
        let active_idx = RADIAL_ROUTES
            .iter()
            .position(|slot| slot.route == self.active_route)
            .unwrap_or(0);

        draw_radial_sectors(&mut frame, center, total, *hovered, active_idx, self.theme);
        draw_radial_center_hub(
            &mut frame,
            center,
            hovered.unwrap_or(active_idx),
            self.theme,
        );

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        hovered: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if hovered.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

fn draw_radial_sectors(
    frame: &mut canvas::Frame,
    center: Point,
    total: usize,
    hovered_idx: Option<usize>,
    active_idx: usize,
    theme: EstudyTheme,
) {
    #[allow(clippy::cast_precision_loss)]
    let sector_span = TAU / (total as f32);
    let gap = 0.032_f32;

    for (idx, slot) in RADIAL_ROUTES.iter().enumerate() {
        let mid = sector_mid_angle(idx, total);
        let start = mid - sector_span * 0.5 + gap * 0.5;
        let end = mid + sector_span * 0.5 - gap * 0.5;
        let is_hovered = hovered_idx == Some(idx);
        let is_active = active_idx == idx;

        let wedge = build_annular_sector(center, INNER_RADIUS, OUTER_RADIUS, start, end);
        let fill = if is_hovered {
            theme.accent_subtle
        } else if is_active {
            theme.card_hover
        } else {
            theme.card
        };
        frame.fill(&wedge, fill);
        frame.stroke(
            &wedge,
            Stroke::default()
                .with_color(if is_hovered {
                    theme.accent
                } else {
                    theme.border_subtle
                })
                .with_width(if is_hovered { 1.6 } else { 1.0 }),
        );

        if is_hovered || is_active {
            let accent_arc = Path::new(|builder| {
                builder.arc(canvas::path::Arc {
                    center,
                    radius: OUTER_RADIUS - 3.0,
                    start_angle: iced::Radians(start + 0.03),
                    end_angle: iced::Radians(end - 0.03),
                });
            });
            frame.stroke(
                &accent_arc,
                Stroke::default()
                    .with_color(theme.accent)
                    .with_width(if is_hovered { 3.5 } else { 2.0 }),
            );
        }

        let label_pos = Point::new(
            center.x + ICON_RING_RADIUS * mid.cos(),
            center.y + ICON_RING_RADIUS * mid.sin() + 13.0,
        );
        let short_label = match slot.route {
            AppRoute::SecondBrain => "Cérebro",
            other => other.label(),
        };
        frame.fill_text(CanvasText {
            content: short_label.to_string(),
            position: label_pos,
            color: if is_hovered || is_active {
                theme.text_primary
            } else {
                theme.text_muted
            },
            size: 11.0.into(),
            font: if is_hovered || is_active {
                FONT_SANS_SEMIBOLD
            } else {
                FONT_SANS
            },
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Center,
            ..CanvasText::default()
        });
    }
}

fn draw_radial_center_hub(
    frame: &mut canvas::Frame,
    center: Point,
    focus_idx: usize,
    theme: EstudyTheme,
) {
    let hub = Path::circle(center, INNER_RADIUS - 6.0);
    frame.fill(&hub, theme.card);
    frame.stroke(
        &hub,
        Stroke::default()
            .with_color(theme.border_subtle)
            .with_width(1.2),
    );

    if let Some(slot) = RADIAL_ROUTES.get(focus_idx) {
        frame.fill_text(CanvasText {
            content: slot.route.label().to_string(),
            position: Point::new(center.x, center.y - 14.0),
            color: theme.text_primary,
            size: 15.5.into(),
            font: FONT_SERIF_MEDIUM,
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Center,
            ..CanvasText::default()
        });
        frame.fill_text(CanvasText {
            content: slot.summary.to_string(),
            position: Point::new(center.x, center.y + 4.0),
            color: theme.text_muted,
            size: 11.0.into(),
            font: FONT_SANS,
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Center,
            ..CanvasText::default()
        });
        frame.fill_text(CanvasText {
            content: slot.shortcut.to_string(),
            position: Point::new(center.x, center.y + 22.0),
            color: theme.accent,
            size: 10.5.into(),
            font: FONT_MONO,
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Center,
            ..CanvasText::default()
        });
    }
}

fn build_annular_sector(center: Point, r_inner: f32, r_outer: f32, start: f32, end: f32) -> Path {
    const STEPS: u16 = 18;
    Path::new(|builder| {
        for idx in 0..=STEPS {
            let ratio = f32::from(idx) / f32::from(STEPS);
            let angle = start + (end - start) * ratio;
            let pt = Point::new(
                center.x + r_outer * angle.cos(),
                center.y + r_outer * angle.sin(),
            );
            if idx == 0 {
                builder.move_to(pt);
            } else {
                builder.line_to(pt);
            }
        }
        for idx in (0..=STEPS).rev() {
            let ratio = f32::from(idx) / f32::from(STEPS);
            let angle = start + (end - start) * ratio;
            builder.line_to(Point::new(
                center.x + r_inner * angle.cos(),
                center.y + r_inner * angle.sin(),
            ));
        }
        builder.close();
    })
}

fn sector_mid_angle(idx: usize, total: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let step = TAU / (total.max(1) as f32);
    #[allow(clippy::cast_precision_loss)]
    {
        -FRAC_PI_2 + (idx as f32) * step
    }
}

fn hit_test_sector(cursor: Point, size: iced::Size) -> Option<usize> {
    let cx = size.width * 0.5;
    let cy = size.height * 0.5;
    let horiz = cursor.x - cx;
    let vert = cursor.y - cy;
    let dist = (horiz * horiz + vert * vert).sqrt();
    if !(INNER_RADIUS..=OUTER_RADIUS).contains(&dist) {
        return None;
    }

    let total = RADIAL_ROUTES.len();
    #[allow(clippy::cast_precision_loss)]
    let step = TAU / (total as f32);
    let mut angle = vert.atan2(horiz) + FRAC_PI_2 + step * 0.5;
    while angle < 0.0 {
        angle += TAU;
    }
    while angle >= TAU {
        angle -= TAU;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let idx = ((angle / step).floor() as usize) % total;
    Some(idx)
}
