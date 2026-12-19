//! Cartões modulares da tela inicial (`Início`) consumindo APIs internas dos módulos donos.

pub(super) mod brain_reading_garden;
pub(super) mod daily_plan;
pub(super) mod focus_audio;
pub(super) mod top_strip;

use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_XS, RADIUS_PILL};
use iced::widget::{container, text};
use iced::{Border, Color, Element, Length};

use crate::command_palette::AppRoute;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::focus::FocusMessage;
use crate::features::habits::HabitsMessage;
use crate::features::home::state::HomeMessage;
use crate::features::projects::ProjectsMessage;
use crate::features::second_brain::SecondBrainMessage;
use crate::features::studies::StudiesMessage;

/// Eventos locais emitidos pelos cartões da Home, mapeados uma vez no shell via `.map(...)`.
#[derive(Debug, Clone)]
pub enum HomeDeskEvent {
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
}

pub(super) fn dot_circle<'a, Message: 'a>(color: Color, diameter: f32) -> Element<'a, Message> {
    container(text("").size(1))
        .width(Length::Fixed(diameter))
        .height(Length::Fixed(diameter))
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

pub(super) fn micro_pill<'a, Message: 'a>(
    label: &'static str,
    tint: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    container(shaped_text(
        label,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        tint,
    ))
    .padding([2.0, 8.0])
    .style(move |_| container::Style {
        background: Some(Color { a: 0.13, ..tint }.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

pub(super) fn truncate_card_label(raw: &str, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        raw.to_string()
    } else {
        let head: String = raw.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}
