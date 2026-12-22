//! Cartões modulares da tela inicial (`Início`) consumindo APIs internas dos módulos donos.

pub(super) mod banner;
pub(super) mod day;
pub(super) mod kanban;
pub(super) mod reading;
pub(super) mod side;

use crate::features::calendar::CalendarMessage;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_LG, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row};
use iced::{Alignment, Border, Element, Length};

/// Lado do ícone no título de um bloco.
const TILE: f32 = 30.0;

use crate::command_palette::AppRoute;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::focus::FocusMessage;
use crate::features::habits::HabitsMessage;
use crate::features::home::layout::{HomeBlock, LayoutMessage};
use crate::features::home::state::HomeMessage;
use crate::features::projects::ProjectsMessage;
use crate::features::second_brain::SecondBrainMessage;
use crate::features::studies::StudiesMessage;

/// Eventos locais emitidos pelos cartões da Home, mapeados uma vez no shell via `.map(...)`.
#[derive(Debug, Clone)]
pub enum HomeDeskEvent {
    /// Ação do modo "Personalizar".
    Layout(LayoutMessage),
    /// Ação interna da própria Home.
    Home(HomeMessage),
    /// Ação direta em tarefa/projeto.
    Projects(ProjectsMessage),
    /// Marcação direta de hábito.
    Habits(HabitsMessage),
    /// Abertura rápida de nota.
    SecondBrain(SecondBrainMessage),
    /// Controles do bloco Pomodoro / DSP.
    Focus(FocusMessage),
    /// Ações rápidas do ciclo de estudos.
    Studies(StudiesMessage),
    /// Ações rápidas da estante de leituras.
    Bookshelf(BookshelfMessage),
    /// Navegação explícita de rota.
    Navigate(AppRoute),
    /// Abre o controle rápido de Pomodoro sem sair da Home.
    OpenFocusPopup,
    /// Expande o Modo Foco para tela cheia.
    OpenFocusFullscreen,
    /// Abre a paleta de comandos (`Ctrl+K`).
    OpenPalette,
    /// Abre o lançador radial de módulos (`Ctrl+M`).
    OpenModules,
    /// Cria ou edita compromissos sem sair da Início.
    Calendar(CalendarMessage),
}

pub(super) fn truncate_card_label(raw: &str, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        return raw.to_string();
    }
    let limit = max_chars.saturating_sub(1);
    let head: String = raw.chars().take(limit).collect();
    // Recua até o último espaço para evitar cortes no meio de palavras ou vírgula antes de reticências.
    let clean = head
        .rfind(char::is_whitespace)
        .filter(|&pos| pos >= head.len() / 2)
        .map_or(head.as_str(), |pos| &head[..pos]);
    let trimmed =
        clean.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '-'));
    format!("{trimmed}…")
}

/// Ícone de linha sobre o fundo pastel da área.
pub(in crate::features::home) fn icon_tile<'a, Message: 'a>(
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
                radius: RADIUS_CONTROL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// Título de bloco: ícone da área e nome.
pub(super) fn heading<'a>(
    icon: Icon,
    category: CategoryColor,
    title: String,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    row![
        icon_tile(icon, category, TILE, theme),
        shaped_text(
            title,
            theme.fs(FONT_SIZE_LG),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .into()
}

/// Identificação visual de um bloco.
pub(super) struct BlockHead {
    pub(super) kind: HomeBlock,
    pub(super) icon: Icon,
    pub(super) category: CategoryColor,
    pub(super) title: String,
}

/// Cartão de um bloco: título, conteúdo e, ao personalizar, o botão de ocultar.
pub(super) fn block<'a>(
    head: BlockHead,
    body: impl Into<Element<'a, HomeDeskEvent>>,
    editing: bool,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let BlockHead {
        kind,
        icon,
        category,
        title,
    } = head;
    let head_is_hidden = title.is_empty();
    let title = if head_is_hidden {
        kind.label().to_string()
    } else {
        title
    };
    let mut header = row![container(heading(icon, category, title, theme)).width(Length::Fill)]
        .align_y(Alignment::Center);
    if editing {
        header = header.push(
            button(shaped_text(
                "Ocultar",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.danger,
            ))
            .on_press(HomeDeskEvent::Layout(LayoutMessage::ToggleBlock(kind)))
            .padding([SPACE_2, SPACE_3])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }
    let mut content = column![].spacing(SPACE_3);
    if editing || !head_is_hidden {
        content = content.push(header);
    }
    container(content.push(body.into()))
        .padding(SPACE_4)
        .width(Length::Fill)
        .height(height)
        .clip(true)
        .style(move |_| theme.card_style())
        .into()
}

/// Link discreto no rodapé de um bloco.
pub(super) fn text_link<'a>(
    label: &'static str,
    message: HomeDeskEvent,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.accent,
    ))
    .on_press(message)
    .padding([SPACE_2, 0.0])
    .style(move |_, status| theme.subtle_button_style(status))
    .into()
}
