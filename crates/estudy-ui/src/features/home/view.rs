//! Tela `Início`: faixa superior e uma grade de três colunas personalizável, compondo blocos
//! que consomem as APIs internas das fatias donas.

use chrono::{DateTime, Utc};
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    ActionKind, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_MD, Icon, SPACE_2, SPACE_3, SPACE_4, action_button,
};
use iced::widget::{Column, Row, button, column, container, mouse_area, row, scrollable, text};
use iced::{Alignment, Element, Length};

pub use super::cards::HomeDeskEvent;
use super::cards::strip::{HomeStrip, STRIP, view_strip};
use super::cards::{banner, day, kanban, reading, side};
use super::layout::{HomeBlock, HomeColumn, HomePrefs, LayoutMessage};
use super::pet_perch::with_pet;
use super::state::{HomeDashboardData, HomeLoadState, HomeMessage};
use super::weather::WeatherSnapshot;
use crate::features::bookshelf::BookshelfState;
use crate::features::calendar::CalendarState;
use crate::features::focus::FocusState;
use crate::features::garden::GardenState;
use crate::features::habits::HabitsState;
use crate::features::projects::{ProjectsMessage, ProjectsState};
use crate::features::second_brain::SecondBrainState;
use crate::features::studies::StudiesState;

/// Dados somente leitura necessários para renderizar a tela `Início`.
pub struct HomeViewProps<'a> {
    /// Estado de carregamento e rascunhos da Home.
    pub state: &'a HomeLoadState,
    /// Estado de projetos e tarefas.
    pub projects: &'a ProjectsState,
    /// Estado de hábitos.
    pub habits: &'a HabitsState,
    /// Estado do Segundo Cérebro.
    pub brain: &'a SecondBrainState,
    /// Estado da Agenda.
    pub calendar: &'a CalendarState,
    /// Estado do Pomodoro e Foco.
    pub focus: &'a FocusState,
    /// Enfeite do Jardim, ganho em Conquistas.
    pub ornament: Option<estudy_domain::Ornament>,
    /// Estado do Jardim.
    pub garden: &'a GardenState,
    /// Estado do módulo de Estudos.
    pub studies: &'a StudiesState,
    /// Estado da Estante de Leituras.
    pub bookshelf: &'a BookshelfState,
    /// Instante UTC atual vindo do relógio injetado.
    pub now_utc: DateTime<Utc>,
    /// Saudação contextual (`Bom dia`, `Boa tarde`, `Boa noite`).
    pub greeting: &'a str,
    /// Largura útil do palco principal.
    pub content_width: f32,
    /// Altura útil do palco principal.
    pub content_height: f32,
    /// Preferências de personalização.
    pub prefs: &'a HomePrefs,
    /// Vento na paisagem do topo ao passar o mouse.
    pub breeze: bool,
    /// Último clima buscado; `None` enquanto não há resposta.
    pub weather: Option<&'a Result<WeatherSnapshot, String>>,
    /// Convite da hora e prioridades da semana.
    pub strip: Option<HomeStrip>,
    /// Resumo de Finanças; `None` antes do primeiro registro.
    pub money: Option<HomeMoney>,
    /// Fala do pet enquanto o balão está aberto.
    pub pet_speech: Option<String>,
}

/// O que a Início mostra de Finanças, com os valores já escondidos se for o caso.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeMoney {
    /// Livre até o fim do mês.
    pub free: String,
    /// Livre por dia.
    pub note: String,
    /// Parte do dinheiro do mês que já tem destino, de zero a um.
    pub used: f32,
    /// Próximas contas: dia, nome e valor.
    pub next: Vec<(String, String, String)>,
    /// Valores escondidos.
    pub hidden: bool,
}

/// Renderiza a Home cobrindo Loading, Error, Empty e Populated ocupando 100% da largura útil.
#[must_use]
pub fn view_home<'a>(props: &HomeViewProps<'a>, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    match props.state {
        HomeLoadState::Loading => view_loading_state(theme),
        HomeLoadState::Error(err_msg) => view_error_state(err_msg, theme),
        HomeLoadState::Ready(data) if data.is_empty_workspace() => {
            view_empty_state(data, props.greeting, theme)
        }
        HomeLoadState::Ready(data) => view_desk_home(data, props, theme),
    }
}

fn view_loading_state<'a>(theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let skeleton = card(
        column![
            shaped_text(
                "Carregando seu espaço pessoal...",
                theme.fs(FONT_SIZE_LG),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(
                "Preparando estudos, tarefas, hábitos e anotações do dia.",
                theme.fs(FONT_SIZE_MD),
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .width(Length::Fixed(460.0));

    container(skeleton)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

fn view_error_state(err_msg: &str, theme: EstudyTheme) -> Element<'_, HomeDeskEvent> {
    let retry_btn = button(
        row![
            icon_svg(Icon::RotateCcw, 16.0, theme.on_accent),
            shaped_text(
                "Tentar novamente",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.on_accent,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(HomeDeskEvent::Home(HomeMessage::RetryLoad))
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.primary_button_style(status));

    let err_card = card(
        column![
            shaped_text(
                "Não foi possível carregar o Início",
                theme.fs(FONT_SIZE_LG),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(err_msg, theme.fs(FONT_SIZE_MD), FONT_SANS, theme.text_muted),
            retry_btn,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fixed(500.0));

    container(err_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

fn view_empty_state<'a>(
    data: &'a HomeDashboardData,
    greeting: &'a str,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let start_btn = button(
        row![
            icon_svg(Icon::Plus, 16.0, theme.on_accent),
            shaped_text(
                "Preparar painel inicial",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.on_accent,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(HomeDeskEvent::Home(HomeMessage::SeedStarterWorkspace))
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.primary_button_style(status));

    let empty_card = card(
        column![
            text(format!("{greeting}, {}", data.profile.display_name))
                .size(theme.fs(FONT_SIZE_2XL))
                .font(FONT_SERIF_MEDIUM)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(
                "Seu espaço está pronto. Crie o primeiro projeto ou use Ctrl+K para capturar uma tarefa.",
                theme.fs(FONT_SIZE_MD),
                FONT_SANS,
                theme.text_muted,
            ),
            start_btn,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fixed(520.0));

    container(empty_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

/// Abaixo disto os blocos ficam em uma única coluna.
const COLUMNS_FROM: f32 = 1040.0;
/// Altura mínima da grade; telas mais baixas rolam.
const MIN_GRID: f32 = 724.0;
/// Altura da fileira de leitura e finanças sob o kanban.
const FOOT: f32 = 224.0;

/// Divisão do rodapé: a leitura tem mais o que mostrar que as finanças.
const BOOK_SHARE: u16 = 6;
const FINANCE_SHARE: u16 = 5;

/// Reparte a largura do rodapé quando os blocos ficam lado a lado.
fn share(
    block: Element<'_, HomeDeskEvent>,
    side_by_side: bool,
    portion: u16,
) -> Element<'_, HomeDeskEvent> {
    if !side_by_side {
        return block;
    }
    container(block).width(Length::FillPortion(portion)).into()
}

/// Largura do conteúdo: quase toda a tela, sem esticar em monitores muito largos.
pub(crate) fn home_width(content_width: f32) -> f32 {
    (content_width - 48.0).clamp(0.0, 1800.0)
}

/// Altura da grade depois de descontar faixa superior e respiros.
fn grid_height(content_height: f32) -> f32 {
    (content_height - banner::BANNER - SPACE_4 * 3.0).max(MIN_GRID)
}

fn column_portion(column: HomeColumn) -> u16 {
    match column {
        HomeColumn::Tasks => 200,
        HomeColumn::Day => 112,
        HomeColumn::Side => 104,
    }
}

/// Blocos de uma coluna, já sem os ocultos. `fill` indica grade de altura fixa.
fn column_blocks<'a>(
    props: &HomeViewProps<'a>,
    column: HomeColumn,
    fill: bool,
    theme: EstudyTheme,
) -> Vec<Element<'a, HomeDeskEvent>> {
    let grow = if fill { Length::Fill } else { Length::Shrink };
    let shows = |block| props.prefs.shows(block);
    let mut blocks = Vec::new();
    match column {
        HomeColumn::Tasks => {
            if shows(HomeBlock::Tasks) {
                blocks.push(kanban::view_kanban(props, grow, theme));
            }
            let foot_height = if !fill {
                Length::Shrink
            } else if shows(HomeBlock::Tasks) {
                Length::Fixed(FOOT)
            } else {
                Length::Fill
            };
            let mut foot = Vec::new();
            if shows(HomeBlock::Book) {
                let book = reading::view_book(props, foot_height, theme);
                foot.push(share(book, fill, BOOK_SHARE));
            }
            if shows(HomeBlock::Finance) {
                let finance = side::view_finance(props, foot_height, theme);
                foot.push(share(finance, fill, FINANCE_SHARE));
            }
            if !foot.is_empty() {
                blocks.push(if fill {
                    Row::with_children(foot).spacing(SPACE_4).into()
                } else {
                    Column::with_children(foot).spacing(SPACE_4).into()
                });
            }
        }
        HomeColumn::Day => {
            if shows(HomeBlock::Day) {
                blocks.push(day::view_day(props, grow, theme));
            }
        }
        HomeColumn::Side => {
            if shows(HomeBlock::Clock) {
                blocks.push(side::view_clock(props, theme));
            }
            if shows(HomeBlock::Garden) {
                blocks.push(side::view_garden(props, grow, theme));
            }
        }
    }
    blocks
}

/// Setas para mudar a coluna de lugar.
fn view_arrows<'a>(column: HomeColumn, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let arrow = |label: &'static str, step: i8| {
        action_button(
            label,
            None,
            ActionKind::Quiet,
            HomeDeskEvent::Layout(LayoutMessage::MoveColumn(column, step)),
            theme,
        )
    };
    container(row![arrow("← Mover", -1), arrow("Mover →", 1)].spacing(SPACE_2))
        .center_x(Length::Fill)
        .into()
}

fn view_grid<'a>(
    props: &HomeViewProps<'a>,
    width: f32,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let wide = width >= COLUMNS_FROM;
    let mut columns: Vec<(HomeColumn, Vec<Element<'a, HomeDeskEvent>>)> = props
        .prefs
        .columns
        .iter()
        .map(|c| (*c, column_blocks(props, *c, wide, theme)))
        .collect();
    columns.retain(|(_, blocks)| !blocks.is_empty());

    if !wide {
        let all = columns.into_iter().flat_map(|(_, blocks)| blocks);
        return Column::with_children(all).spacing(SPACE_4).into();
    }
    let taken = props.strip.as_ref().map_or(0.0, |_| STRIP + SPACE_4);
    let mut grid = Row::new()
        .spacing(SPACE_4)
        .height(Length::Fixed(grid_height(props.content_height - taken)));
    for (kind, blocks) in columns {
        let mut stack = Column::new().spacing(SPACE_4);
        if props.prefs.editing {
            stack = stack.push(view_arrows(kind, theme));
        }
        grid = grid.push(
            stack
                .extend(blocks)
                .width(Length::FillPortion(column_portion(kind))),
        );
    }
    grid.into()
}

fn view_desk_home<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let width = home_width(props.content_width);
    let mut page = column![banner::view_banner(
        data,
        props,
        width < COLUMNS_FROM,
        theme
    )]
    .spacing(SPACE_4)
    .width(Length::Fixed(width));
    if props.prefs.editing {
        page = page.push(banner::view_customize(props, theme));
    }
    if let Some(strip) = &props.strip {
        page = page.push(view_strip(strip, theme));
    }
    page = page.push(view_grid(props, width, theme));

    let content = scrollable(
        container(with_pet(page.into(), props, theme))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding([SPACE_4, 0.0]),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(5).scroller_width(5),
    ))
    .style(move |_, status| theme.subtle_scrollbar_style(status))
    .height(Length::Fill);

    if props.projects.dragging_task_id.is_none() {
        return content.into();
    }
    // Soltar fora das colunas cancela o arraste.
    mouse_area(content)
        .on_release(HomeDeskEvent::Projects(ProjectsMessage::DropTask))
        .into()
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn content_width_grows_with_the_screen_and_never_overflows() {
        for width in [700.0, 902.0, 1308.0, 1862.0, 2502.0] {
            assert!(home_width(width) < width, "estoura em {width}px");
        }
        assert!((home_width(2502.0) - 1800.0).abs() < f32::EPSILON);
    }

    #[test]
    fn grid_never_gets_shorter_than_the_minimum() {
        assert!((grid_height(500.0) - MIN_GRID).abs() < f32::EPSILON);
        assert!(grid_height(1040.0) > MIN_GRID);
    }
}
