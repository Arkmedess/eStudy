//! Gráfico de barras por matéria em `Canvas` leve com cache de geometria para Desempenho.

use iced::mouse::Cursor;
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke, Text as CanvasText};
use iced::{Alignment, Color, Point, Rectangle, Renderer, Size, Theme};
use std::cell::Cell;

use estudy_ui_kit::FONT_MONO;

/// Barra individual representando minutos estudados em uma matéria.
#[derive(Debug, Clone, PartialEq)]
pub struct SubjectStudyBar {
    /// Nome resumido da matéria.
    pub label: String,
    /// Total acumulado em minutos.
    pub minutes: u32,
    /// Cor sólida da categoria adaptada ao tema ativo.
    pub color: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BarsSignature {
    hash: u64,
    width: u32,
    height: u32,
}

/// Estado interno de cache do [`SubjectStudyBarsCanvas`].
#[derive(Default)]
pub struct SubjectStudyBarsState {
    cache: canvas::Cache,
    last_signature: Cell<Option<BarsSignature>>,
}

/// Gráfico horizontal enxuto de horas/minutos acumulados por matéria.
#[derive(Debug, Clone)]
pub struct SubjectStudyBarsCanvas {
    /// Coleção ordenada de barras por matéria.
    pub bars: Vec<SubjectStudyBar>,
    /// Cor de fundo da trilha.
    pub track_color: Color,
    /// Cor de texto dos rótulos.
    pub text_color: Color,
    /// Cor secundária dos minutos à direita.
    pub muted_color: Color,
}

impl SubjectStudyBarsCanvas {
    /// Constrói um widget `Canvas` pronto para inserção no painel de Desempenho.
    #[must_use]
    pub fn into_canvas<Message>(self) -> Canvas<Self, Message> {
        Canvas::new(self)
    }

    fn draw_bars(&self, frame: &mut canvas::Frame, width: f32, height: f32) {
        if self.bars.is_empty() {
            return;
        }
        let max_minutes = self
            .bars
            .iter()
            .map(|b| b.minutes)
            .max()
            .unwrap_or(1)
            .max(1);
        let count = self.bars.len().min(6);
        #[allow(clippy::cast_precision_loss)]
        let row_h = (height / (count as f32)).min(34.0);
        let label_w = (width * 0.45).clamp(124.0, 178.0);
        let value_w = 52.0;
        let bar_area_w = (width - label_w - value_w - 18.0).max(40.0);

        for (idx, bar) in self.bars.iter().take(count).enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let y_top = (idx as f32) * row_h + 4.0;
            let bar_h = (row_h - 14.0).clamp(8.0, 12.0);
            let bar_y = y_top + (row_h - bar_h - 6.0) * 0.5;

            let max_chars = if label_w >= 165.0 { 18 } else { 14 };
            let title = if bar.label.chars().count() > max_chars {
                let head: String = bar.label.chars().take(max_chars - 1).collect();
                format!("{head}…")
            } else {
                bar.label.clone()
            };
            frame.fill_text(CanvasText {
                content: title,
                position: Point::new(0.0, bar_y + bar_h * 0.5),
                color: self.text_color,
                size: 12.0.into(),
                font: FONT_MONO,
                align_x: Alignment::Start.into(),
                align_y: Alignment::Center.into(),
                ..CanvasText::default()
            });

            let bar_x = label_w + 8.0;
            let track = Path::rounded_rectangle(
                Point::new(bar_x, bar_y),
                Size::new(bar_area_w, bar_h),
                4.0.into(),
            );
            frame.fill(&track, self.track_color);

            #[allow(clippy::cast_precision_loss)]
            let ratio = ((bar.minutes as f32) / (max_minutes as f32)).clamp(0.0, 1.0);
            let fill_w = (bar_area_w * ratio).max(if bar.minutes > 0 { 6.0 } else { 0.0 });
            if fill_w > 0.0 {
                let fill = Path::rounded_rectangle(
                    Point::new(bar_x, bar_y),
                    Size::new(fill_w, bar_h),
                    4.0.into(),
                );
                frame.fill(&fill, bar.color);
            }

            let val_text = if bar.minutes >= 60 {
                format!("{}h{:02}m", bar.minutes / 60, bar.minutes % 60)
            } else {
                format!("{}m", bar.minutes)
            };
            frame.fill_text(CanvasText {
                content: val_text,
                position: Point::new(width - 2.0, bar_y + bar_h * 0.5),
                color: self.muted_color,
                size: 11.5.into(),
                font: FONT_MONO,
                align_x: Alignment::End.into(),
                align_y: Alignment::Center.into(),
                ..CanvasText::default()
            });
        }

        let baseline = Path::line(
            Point::new(label_w + 8.0, height - 1.0),
            Point::new(label_w + 8.0 + bar_area_w, height - 1.0),
        );
        frame.stroke(
            &baseline,
            Stroke::default().with_width(1.0).with_color(Color {
                a: 0.35,
                ..self.track_color
            }),
        );
    }
}

impl<Message> canvas::Program<Message> for SubjectStudyBarsCanvas {
    type State = SubjectStudyBarsState;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let sig = BarsSignature {
            hash: hash_bars(&self.bars, self.text_color),
            width: bounds.width.round().max(0.0) as u32,
            height: bounds.height.round().max(0.0) as u32,
        };
        if state.last_signature.get() != Some(sig) {
            state.cache.clear();
            state.last_signature.set(Some(sig));
        }
        let geom = state.cache.draw(renderer, bounds.size(), |frame| {
            self.draw_bars(frame, bounds.width.max(1.0), bounds.height.max(1.0));
        });
        vec![geom]
    }
}

fn hash_bars(bars: &[SubjectStudyBar], text_color: Color) -> u64 {
    let mut acc: u64 = 0x517c_c1b7_2722_0a95;
    acc ^= u64::from((text_color.r * 255.0).to_bits());
    for bar in bars {
        acc = acc.wrapping_mul(31).wrapping_add(u64::from(bar.minutes));
        acc = acc.wrapping_mul(31).wrapping_add(bar.label.len() as u64);
    }
    acc
}
