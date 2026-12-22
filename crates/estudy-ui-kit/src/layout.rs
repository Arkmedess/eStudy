//! Estrutura padrão das telas: densidade, moldura de página, cartão de seção, ações,
//! linhas de lista e estados vazios. As telas compõem estes blocos em vez de criar estilo próprio.

use iced::widget::{button, column, container, row, scrollable};
use iced::{Alignment, Element, Length, Padding};

use crate::widgets::{card, icon_svg, shaped_text};
use crate::{
    EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_MD, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};

/// Largura abaixo da qual os espaçamentos ficam compactos.
const COMPACT_BELOW: f32 = 1500.0;

/// Densidade dos espaçamentos de uma tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    /// Notebooks e meia tela.
    Compact,
    /// Monitores amplos.
    Comfortable,
}

impl Density {
    /// Escolhe a densidade pela largura útil.
    #[must_use]
    pub fn for_width(content_width: f32) -> Self {
        if content_width < COMPACT_BELOW {
            Self::Compact
        } else {
            Self::Comfortable
        }
    }

    /// Vão entre cartões e colunas.
    #[must_use]
    pub const fn gap(self) -> f32 {
        match self {
            Self::Compact => SPACE_3,
            Self::Comfortable => SPACE_4,
        }
    }

    /// Margem lateral da página.
    #[must_use]
    pub const fn page_margin(self) -> f32 {
        match self {
            Self::Compact => SPACE_4,
            Self::Comfortable => SPACE_5,
        }
    }

    /// Margem interna dos cartões.
    #[must_use]
    pub const fn card_padding(self) -> [f32; 2] {
        match self {
            Self::Compact => [SPACE_3, SPACE_3],
            Self::Comfortable => [SPACE_3, SPACE_4],
        }
    }
}

/// Moldura de tela: cabeçalho e corpo com as mesmas margens e rolagem em todos os módulos.
pub fn page_shell<'a, Message: 'a>(
    header: impl Into<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
    density: Density,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let margin = density.page_margin();
    scrollable(
        container(
            column![header.into(), body.into()]
                .spacing(density.gap())
                .width(Length::Fill),
        )
        .padding(Padding {
            top: SPACE_2,
            right: margin,
            bottom: margin,
            left: margin,
        })
        .width(Length::Fill),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(5).scroller_width(5),
    ))
    .style(move |_, status| theme.subtle_scrollbar_style(status))
    .height(Length::Fill)
    .into()
}

/// Cartão de seção com ícone, título, informação curta e ações no mesmo alinhamento.
/// A altura acompanha o conteúdo.
pub fn section_card<'a, Message: 'a>(
    heading: SectionHeading,
    actions: Vec<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
    density: Density,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut title = row![
        icon_svg(heading.icon, 14.0, theme.accent),
        shaped_text(
            heading.title,
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
            theme.text_primary
        ),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center)
    .width(Length::Fill);
    if let Some(info) = heading.info {
        title = title.push(shaped_text(
            info,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }

    let mut header = row![title].spacing(4.0).align_y(Alignment::Center);
    for action in actions {
        header = header.push(action);
    }

    card(
        column![header, body.into()]
            .spacing(SPACE_2)
            .width(Length::Fill),
        theme,
    )
    .padding(density.card_padding())
    .width(Length::Fill)
    .into()
}

/// Identificação de um [`section_card`].
#[derive(Debug, Clone)]
pub struct SectionHeading {
    /// Ícone à esquerda do título.
    pub icon: Icon,
    /// Título da seção.
    pub title: &'static str,
    /// Contagem ou resumo ao lado do título.
    pub info: Option<String>,
}

impl SectionHeading {
    /// Cabeçalho sem informação complementar.
    #[must_use]
    pub const fn new(icon: Icon, title: &'static str) -> Self {
        Self {
            icon,
            title,
            info: None,
        }
    }

    /// Acrescenta a informação complementar.
    #[must_use]
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }
}

/// Peso visual de uma ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    /// Ação principal da tela ou do cartão.
    Primary,
    /// Ação alternativa, com contorno.
    Secondary,
    /// Atalho discreto de navegação.
    Quiet,
}

/// Botão padrão: mesmo canto, respiro e tipografia nos três pesos.
pub fn action_button<'a, Message: Clone + 'a>(
    label: impl Into<String>,
    icon: Option<Icon>,
    kind: ActionKind,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let (color, font, padding) = match kind {
        ActionKind::Primary => (theme.on_accent, FONT_SANS_SEMIBOLD, [7.0, 14.0]),
        ActionKind::Secondary => (theme.text_primary, FONT_SANS_MEDIUM, [7.0, 12.0]),
        ActionKind::Quiet => (theme.text_muted, FONT_SANS_MEDIUM, [4.0, 8.0]),
    };
    let size = if kind == ActionKind::Quiet {
        FONT_SIZE_XS
    } else {
        FONT_SIZE_SM
    };
    let mut content = row![].spacing(6.0).align_y(Alignment::Center);
    if let Some(icon) = icon {
        content = content.push(icon_svg(icon, 13.0, color));
    }
    content = content.push(shaped_text(label.into(), theme.fs(size), font, color));

    button(content)
        .on_press(on_press)
        .padding(padding)
        .style(move |_, status| match kind {
            ActionKind::Primary => theme.primary_button_style(status),
            ActionKind::Secondary => theme.ghost_button_style(status),
            ActionKind::Quiet => theme.subtle_button_style(status),
        })
        .into()
}

/// Linha de lista: marcador opcional, título com detalhe e conteúdo à direita.
pub fn list_row<'a, Message: 'a>(
    leading: Option<Element<'a, Message>>,
    title: impl Into<String>,
    detail: Option<String>,
    trailing: Option<Element<'a, Message>>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut label = column![shaped_text(
        title.into(),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_MEDIUM,
        theme.text_primary
    )]
    .spacing(1.0)
    .width(Length::Fill);
    if let Some(detail) = detail {
        label = label.push(shaped_text(
            detail,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    let mut line = row![].spacing(SPACE_2).align_y(Alignment::Center);
    if let Some(leading) = leading {
        line = line.push(leading);
    }
    line = line.push(label);
    if let Some(trailing) = trailing {
        line = line.push(trailing);
    }
    container(line).width(Length::Fill).into()
}

/// Estado vazio de uma linha, para dentro de cartões.
pub fn empty_state<'a, Message: 'a>(
    icon: Icon,
    message: impl Into<String>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    container(
        row![
            icon_svg(icon, 14.0, theme.text_muted),
            shaped_text(
                message.into(),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted
            )
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .padding(SPACE_3)
    .width(Length::Fill)
    .style(move |_| theme.soft_surface_borderless_style())
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_follows_the_available_width() {
        assert_eq!(Density::for_width(1308.0), Density::Compact);
        assert_eq!(Density::for_width(1862.0), Density::Comfortable);
        assert!(Density::Compact.gap() < Density::Comfortable.gap());
    }
}
