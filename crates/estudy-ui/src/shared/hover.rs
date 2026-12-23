//! Retorno ao ponteiro: realce dos itens clicáveis e o cartão-resumo de quem para sobre eles.

use std::time::Duration;

use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Space, column, container, row, tooltip};
use iced::{Alignment, Border, Element, Length, Shadow, Vector};

/// Espera antes de o resumo aparecer.
const DWELL: Duration = Duration::from_millis(550);
const WIDTH: f32 = 264.0;

/// Contorna o item sob o ponteiro; não intercepta cliques nem arrasto.
pub(crate) fn lift<'a, Message: 'a>(
    target: impl Into<Element<'a, Message>>,
    radius: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let ring = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            border: Border {
                color: theme.accent,
                width: 1.5,
                radius: radius.into(),
            },
            ..container::Style::default()
        });
    iced::widget::hover(target, ring)
}

/// Nome curto de um botão só com ícone, em balão próprio para não se misturar ao que está atrás.
pub(crate) fn name_tip<'a, Message: 'a>(
    target: impl Into<Element<'a, Message>>,
    name: &'a str,
    position: tooltip::Position,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let balloon = container(shaped_text(
        name,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_MEDIUM,
        theme.text_primary,
    ))
    .padding([SPACE_1, SPACE_3])
    .style(move |_| theme.floating_menu_style());
    tooltip(target, balloon, position).gap(SPACE_2).into()
}

/// Conteúdo do cartão-resumo.
pub(crate) struct Summary {
    pub(crate) icon: Icon,
    pub(crate) category: CategoryColor,
    pub(crate) title: String,
    /// Linhas com ícone; as de texto vazio são ignoradas.
    pub(crate) rows: Vec<(Icon, String)>,
    /// De 0 a 1, quando há andamento a mostrar.
    pub(crate) progress: Option<f32>,
    /// O que o clique ou o arrasto fazem.
    pub(crate) hint: &'static str,
}

/// Envolve `target` com o resumo que aparece quando o ponteiro fica parado.
pub(crate) fn hover_card<'a, Message: 'a>(
    target: impl Into<Element<'a, Message>>,
    summary: Summary,
    position: tooltip::Position,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    tooltip(target, summary_card(summary, theme), position)
        .delay(DWELL)
        .gap(SPACE_2)
        .into()
}

fn summary_card<'a, Message: 'a>(summary: Summary, theme: EstudyTheme) -> Element<'a, Message> {
    let Summary {
        icon,
        category,
        title,
        rows,
        progress,
        hint,
    } = summary;
    let head = row![
        icon_tile(icon, category, 30.0, theme),
        shaped_text(
            title,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    let mut body = column![head].spacing(SPACE_2);
    for (glyph, line) in rows.into_iter().filter(|(_, line)| !line.is_empty()) {
        body = body.push(
            row![
                icon_svg(glyph, 13.0, category.solid(theme)),
                shaped_text(line, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_primary,)
                    .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    if let Some(ratio) = progress {
        body = body.push(progress_track(ratio, category.solid(theme), theme));
    }
    body = body.push(shaped_text(
        hint,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    ));
    container(body)
        .padding(SPACE_3)
        .width(Length::Fixed(WIDTH))
        .style(move |_| container::Style {
            background: Some(theme.card.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: theme.card_radius().into(),
            },
            shadow: Shadow {
                color: theme.scrim(0.22),
                offset: Vector::new(0.0, 8.0),
                blur_radius: 24.0,
            },
            ..container::Style::default()
        })
        .into()
}

/// Ícone de linha sobre o fundo pastel da área.
pub(crate) fn icon_tile<'a, Message: 'a>(
    icon: Icon,
    category: CategoryColor,
    size: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    container(icon_svg(icon, size * 0.64, category.solid(theme)))
        .center_x(Length::Fixed(size))
        .center_y(Length::Fixed(size))
        .style(move |_| container::Style {
            background: Some(category.chip(theme).into()),
            border: Border {
                radius: theme.tile_radius(size),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}
