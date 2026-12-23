//! Peças pequenas repetidas nas abas do Jardim.

use estudy_domain::{GardenBlock, Species, Stage, StudySubject};
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CARD, Icon, RADIUS_CHIP, SPACE_1, SPACE_2,
    view_plant,
};
use iced::widget::{Row, Space, button, column, container, row, text};
use iced::{Alignment, Color, Element, Length};

use super::state::{GardenMessage, area_of};
use crate::shared::cards::{filled, tile_heading};
use crate::shared::plants::{indoors, silhouette};

pub(super) type View<'a> = Element<'a, GardenMessage>;

pub(super) fn quiet<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_SM);
    shaped_text(content.into(), size, FONT_SANS, theme.text_muted).into()
}

pub(super) fn strong<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_BASE);
    shaped_text(content.into(), size, FONT_SANS_SEMIBOLD, theme.text_primary).into()
}

pub(super) fn big<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_2XL);
    shaped_text(content.into(), size, FONT_SERIF_MEDIUM, theme.text_primary).into()
}

/// O que cabe em `room` pixels, com reticências; a largura da letra é a média da fonte.
pub(super) fn fitted(content: &str, room: f32, size: f32) -> String {
    let letters = (0_u16..200)
        .take_while(|n| f32::from(*n) * size * 0.47 <= room)
        .count()
        .saturating_sub(1);
    if content.chars().count() <= letters {
        return content.to_string();
    }
    let head: String = content.chars().take(letters.saturating_sub(1)).collect();
    format!("{}…", head.trim_end())
}

/// Uma linha só, encurtada para caber em `room` pixels.
pub(super) fn one_line<'a>(
    content: &str,
    room: f32,
    size: f32,
    color: Color,
    bold: bool,
) -> View<'a> {
    let font = if bold { FONT_SANS_SEMIBOLD } else { FONT_SANS };
    let content = fitted(content, room, size);
    container(shaped_text(content, size, font, color).wrapping(text::Wrapping::None))
        .width(Length::Fill)
        .clip(true)
        .into()
}

/// Título de cartão com uma informação curta à direita.
pub(super) fn headed<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    aside: Option<String>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut line = row![tile_heading(icon, category, title, None, theme)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    if let Some(aside) = aside {
        line = line.push(quiet(aside, theme));
    }
    line.into()
}

pub(super) fn tile<'a>(
    body: impl Into<View<'a>>,
    height: impl Into<Length>,
    theme: EstudyTheme,
) -> container::Container<'a, GardenMessage> {
    container(body)
        .padding(INSET_CARD)
        .width(Length::Fill)
        .height(height)
        .clip(true)
        .style(move |_| theme.card_style())
}

/// Botão que ocupa a largura da coluna.
pub(super) fn wide_action<'a>(
    icon: Option<Icon>,
    label: impl Into<String>,
    on_press: Option<GardenMessage>,
    theme: EstudyTheme,
) -> View<'a> {
    let ready = on_press.is_some();
    let ink = if ready {
        theme.on_accent
    } else {
        theme.text_muted
    };
    let mut line = Row::new().spacing(SPACE_1).align_y(Alignment::Center);
    if let Some(icon) = icon {
        line = line.push(icon_svg(icon, 14.0, ink));
    }
    let name = shaped_text(
        label.into(),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_SEMIBOLD,
        ink,
    );
    button(container(line.push(name)).center_x(Length::Fill))
        .on_press_maybe(on_press)
        .padding(SPACE_2)
        .width(Length::Fill)
        .style(move |_, status| theme.pill_button_style(ready, status))
        .into()
}

/// Planta solta; a que ainda não foi conquistada aparece só em silhueta.
pub(super) fn sprite<'a>(
    look: (Species, Stage),
    earned: bool,
    height: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let ghost = (!earned).then(|| silhouette(theme));
    view_plant(indoors(theme), look, ghost, height)
}

/// Colunas com o nome embaixo; `true` destaca a coluna.
pub(super) fn bars<'a>(values: &[(String, u32, bool)], room: f32, theme: EstudyTheme) -> View<'a> {
    let top = values.iter().map(|(_, value, _)| *value).max().unwrap_or(0);
    let mut line = Row::new()
        .spacing(SPACE_2)
        .align_y(Alignment::End)
        .width(Length::Fill);
    for (name, value, marked) in values {
        let color = if *marked {
            theme.accent
        } else {
            CategoryColor::Sage.chip(theme)
        };
        let height = (ratio(*value, top) * room).max(2.0);
        let stem = container(Space::new().width(Length::Fill).height(height))
            .style(move |_| filled(color, RADIUS_CHIP.min(height / 2.0)));
        let label = shaped_text(
            name.clone(),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        )
        .wrapping(text::Wrapping::None);
        line = line.push(
            column![stem, label]
                .spacing(3.0)
                .align_x(Alignment::Center)
                .width(Length::Fill),
        );
    }
    line.into()
}

/// Fração de `value` em `whole`, entre 0 e 1.
#[allow(clippy::cast_precision_loss)]
pub(super) fn ratio(value: u32, whole: u32) -> f32 {
    if whole == 0 {
        return 0.0;
    }
    (value as f32 / whole as f32).min(1.0)
}

/// Cor do assunto: a da matéria ou, no projeto, sempre a mesma para o mesmo nome.
pub(super) fn category_of(block: &GardenBlock, subjects: &[StudySubject]) -> CategoryColor {
    let owner = subjects.iter().find(|subject| {
        let by_task = block
            .task_id
            .is_some_and(|id| subject.task_ids.contains(&id));
        Some(subject.id) == block.subject_id || by_task
    });
    match (owner, &block.area) {
        (Some(subject), _) => CategoryColor::from_index(subject.color_index),
        (None, Some(area)) => {
            CategoryColor::from_index(area.bytes().map(usize::from).sum::<usize>())
        }
        (None, None) if area_of(block) == "Leitura" => CategoryColor::Lavender,
        (None, None) => CategoryColor::Ochre,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_end_in_ellipsis_and_short_ones_stay_whole() {
        assert_eq!(fitted("Tulipa", 200.0, 14.0), "Tulipa");
        let cut = fitted("Lista 6 · Arquitetura de Software", 150.0, 14.0);
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= 23);
    }
}
