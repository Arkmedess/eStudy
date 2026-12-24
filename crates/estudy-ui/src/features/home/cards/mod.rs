//! Cartões modulares da tela inicial (`Início`) consumindo APIs internas dos módulos donos.

pub(super) mod banner;
pub(super) mod day;
pub(super) mod kanban;
pub(super) mod reading;
pub(super) mod side;
pub(super) mod strip;

use crate::features::calendar::CalendarMessage;
use crate::shared::hover::name_tip;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_LG, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_4, view_garnish,
};
use iced::widget::{button, column, container, row, tooltip};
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
    /// Clique no pet: ele fala ou se cala.
    PokePet,
    /// Aceita (`true`) ou dispensa o convite da faixa.
    AnswerInvite(bool),
    /// Mostra ou esconde os valores de Finanças.
    ToggleMoney,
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

pub(in crate::features::home) use crate::shared::hover::icon_tile;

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
    let mut header = row![
        container(heading(icon, category, title, theme)).width(Length::Fill),
        view_garnish(theme),
    ]
    .spacing(SPACE_2)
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
    if !editing {
        header = header.push(open_button(kind, category, full_view(kind), theme));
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

/// Tela que mostra por inteiro o conteúdo do bloco.
const fn full_view(kind: HomeBlock) -> HomeDeskEvent {
    match kind {
        HomeBlock::Clock => HomeDeskEvent::OpenFocusFullscreen,
        HomeBlock::Tasks => HomeDeskEvent::Navigate(AppRoute::Projects),
        HomeBlock::Day => HomeDeskEvent::Navigate(AppRoute::Calendar),
        HomeBlock::Book => HomeDeskEvent::Navigate(AppRoute::Bookshelf),
        HomeBlock::Garden => HomeDeskEvent::Navigate(AppRoute::GardenAndPets),
        HomeBlock::Finance => HomeDeskEvent::Navigate(AppRoute::Finance),
    }
}

/// Leva do bloco à tela inteira dele; do tamanho do ícone do título, na outra ponta.
fn open_button<'a>(
    kind: HomeBlock,
    category: CategoryColor,
    message: HomeDeskEvent,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let hint = match kind {
        HomeBlock::Clock => "Tela cheia",
        HomeBlock::Tasks => "Abrir Tarefas",
        HomeBlock::Day => "Abrir o mês",
        HomeBlock::Book => "Abrir Leitura",
        HomeBlock::Garden => "Abrir Jardim",
        HomeBlock::Finance => "Abrir Finanças",
    };
    name_tip(
        button(
            container(icon_svg(Icon::ArrowUpRight, 17.0, theme.text_primary)).center(Length::Fill),
        )
        .on_press(message)
        .padding(0)
        .width(Length::Fixed(TILE))
        .height(Length::Fixed(TILE))
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let ground = if hovered {
                category.chip(theme)
            } else {
                theme.surface_soft
            };
            button::Style {
                background: Some(ground.into()),
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        }),
        hint,
        tooltip::Position::Top,
        theme,
    )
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
