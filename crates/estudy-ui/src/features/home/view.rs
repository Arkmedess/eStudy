//! Renderização editorial e direcional da tela `Início` ("Mesa do Dia" v0.7.1)
//! compondo cartões modulares que consomem as APIs internas das fatias donas.

use chrono::{DateTime, Datelike, Utc};
use estudy_ui_kit::widgets::{card, icon_svg, segmented_switch, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG,
    FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CHIP, RADIUS_PANEL, SPACE_2, SPACE_3,
    SPACE_4, SPACE_5,
};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Border, Color, Element, Length};

pub use super::cards::HomeDeskEvent;
use super::cards::{brain_reading_garden, daily_plan, focus_audio, top_strip};
use super::state::{
    HomeDashboardData, HomeDeskCard, HomeLoadState, HomeMessage, QuickCaptureKind,
    home_desk_layout_plan,
};
use crate::features::bookshelf::BookshelfState;
use crate::features::calendar::CalendarState;
use crate::features::focus::FocusState;
use crate::features::habits::HabitsState;
use crate::features::projects::ProjectsState;
use crate::features::second_brain::SecondBrainState;
use crate::features::studies::StudiesState;
use crate::shared::month_name_pt;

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
    /// Altura útil disponível no palco principal para aproveitar 100% da altura da janela.
    pub content_height: f32,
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

fn view_desk_home<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let top_header = view_open_header(data, props, theme);
    let _plan = home_desk_layout_plan();
    let body_content = view_desk_home_grid(data, props, theme);
    let compact_vertical = props.content_width < 1500.0;
    let v_gap = if compact_vertical { SPACE_3 } else { SPACE_4 };

    scrollable(
        container(
            column![top_header, body_content]
                .spacing(v_gap)
                .width(Length::Fill),
        )
        .padding(iced::Padding {
            top: 0.0,
            right: SPACE_5,
            bottom: if compact_vertical { SPACE_3 } else { SPACE_4 },
            left: SPACE_5,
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

struct HomeGridMetrics {
    compact_vertical: bool,
    is_two_wings: bool,
    v_gap: f32,
    brain_target_h: f32,
    bottom_target_h: f32,
    plan_target_h: Option<f32>,
}

fn compute_home_grid_metrics(content_width: f32, content_height: f32) -> HomeGridMetrics {
    let compact_vertical = content_width < 1500.0;
    let is_two_wings = content_width >= 1140.0;
    let v_gap = if compact_vertical { SPACE_3 } else { SPACE_4 };
    let reserve = if compact_vertical { 262.0 } else { 252.0 };
    let wings_h = (content_height - reserve).max(520.0);
    let brain_target_h = if is_two_wings {
        ((wings_h - v_gap) * 0.56).round().max(288.0)
    } else {
        296.0
    };
    let bottom_target_h = if is_two_wings {
        (wings_h - v_gap - brain_target_h).max(216.0)
    } else {
        236.0
    };
    let plan_target_h = if is_two_wings {
        Some((wings_h - 214.0 - v_gap).max(310.0))
    } else {
        None
    };

    HomeGridMetrics {
        compact_vertical,
        is_two_wings,
        v_gap,
        brain_target_h,
        bottom_target_h,
        plan_target_h,
    }
}

fn view_desk_home_grid<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let m = compute_home_grid_metrics(props.content_width, props.content_height);
    let compact_vertical = m.compact_vertical;
    let is_two_wings = m.is_two_wings;
    let v_gap = m.v_gap;

    let top_strip = top_strip::view_home_top_strip_card(props, theme);

    let render_slot = |slot: HomeDeskCard| -> Element<'a, HomeDeskEvent> {
        match slot {
            HomeDeskCard::DayTimeline | HomeDeskCard::Habits => {
                top_strip::view_home_top_strip_card(props, theme)
            }
            HomeDeskCard::Pomodoro => focus_audio::view_home_focus_with_audio(data, props, theme),
            HomeDeskCard::DailyPlan => {
                daily_plan::view_home_daily_plan_card(props, m.plan_target_h, theme)
            }
            HomeDeskCard::SecondBrain => brain_reading_garden::view_home_brain_card(
                props.brain,
                props.content_width,
                m.brain_target_h,
                theme,
            ),
            HomeDeskCard::LastBook => brain_reading_garden::view_home_last_book_card(
                props,
                compact_vertical,
                is_two_wings.then_some(m.bottom_target_h),
                theme,
            ),
            HomeDeskCard::GardenPreview => brain_reading_garden::view_home_garden_card(
                data,
                props.focus,
                compact_vertical,
                is_two_wings.then_some(m.bottom_target_h),
                theme,
            ),
        }
    };

    let right_bottom: Element<'a, HomeDeskEvent> = if props.content_width >= 820.0 {
        row![
            container(render_slot(HomeDeskCard::LastBook)).width(Length::FillPortion(6)),
            container(render_slot(HomeDeskCard::GardenPreview)).width(Length::FillPortion(4)),
        ]
        .spacing(if compact_vertical { SPACE_3 } else { SPACE_4 })
        .align_y(Alignment::Start)
        .width(Length::Fill)
        .into()
    } else {
        column![
            render_slot(HomeDeskCard::LastBook),
            render_slot(HomeDeskCard::GardenPreview),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .into()
    };

    if is_two_wings {
        let left_wing = column![
            render_slot(HomeDeskCard::Pomodoro),
            render_slot(HomeDeskCard::DailyPlan),
        ]
        .spacing(v_gap)
        .width(Length::FillPortion(5));

        let right_wing = column![render_slot(HomeDeskCard::SecondBrain), right_bottom]
            .spacing(v_gap)
            .width(Length::FillPortion(7));

        let wings = row![left_wing, right_wing]
            .spacing(if compact_vertical { SPACE_3 } else { SPACE_4 })
            .align_y(Alignment::Start)
            .width(Length::Fill);

        return column![top_strip, wings]
            .spacing(v_gap)
            .width(Length::Fill)
            .into();
    }

    column![
        top_strip,
        render_slot(HomeDeskCard::Pomodoro),
        render_slot(HomeDeskCard::DailyPlan),
        render_slot(HomeDeskCard::SecondBrain),
        right_bottom,
    ]
    .spacing(SPACE_4)
    .width(Length::Fill)
    .into()
}

fn view_open_header<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let today = props.now_utc.date_naive();
    let date_label = format!(
        "{}, {} DE {}",
        weekday_upper_pt(today.weekday()),
        today.day(),
        month_name_pt(today.month()).to_uppercase()
    );

    let greeting = column![
        shaped_text(
            date_label,
            theme.fs(FONT_SIZE_XS),
            FONT_MONO_MEDIUM,
            theme.text_muted,
        ),
        row![
            text(format!("{}, ", props.greeting))
                .size(theme.fs(26.0))
                .font(FONT_SANS_SEMIBOLD)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            text(data.profile.display_name.as_str())
                .size(theme.fs(29.0))
                .font(FONT_SERIF_ITALIC)
                .color(theme.accent)
                .shaping(text::Shaping::Advanced),
        ]
        .align_y(Alignment::End),
    ]
    .spacing(1.0);

    let palette_btn = button(
        row![
            icon_svg(Icon::Search, 14.0, theme.text_muted),
            shaped_text(
                "Ctrl+K",
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(HomeDeskEvent::OpenPalette)
    .padding([8.0, 10.0])
    .style(move |_, status| theme.ghost_button_style(status));

    let modules_btn = button(icon_svg(Icon::LayoutGrid, 15.0, theme.text_muted))
        .on_press(HomeDeskEvent::OpenModules)
        .padding([8.0, 9.0])
        .style(move |_, status| theme.ghost_button_style(status));

    let capture_bar = view_unified_capture_bar(data, theme);
    let right_tools = row![
        palette_btn,
        modules_btn,
        container(capture_bar).max_width(560.0).width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if props.content_width >= 960.0 {
        row![
            container(greeting).width(Length::Shrink),
            container(right_tools)
                .align_x(Alignment::End)
                .width(Length::Fill),
        ]
        .spacing(SPACE_4)
        .align_y(Alignment::End)
        .width(Length::Fill)
        .into()
    } else {
        column![greeting, right_tools]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .into()
    }
}

fn view_unified_capture_bar(
    data: &HomeDashboardData,
    theme: EstudyTheme,
) -> Element<'_, HomeDeskEvent> {
    let kind_switch = segmented_switch(
        &QuickCaptureKind::ALL,
        data.capture_kind,
        |kind| HomeDeskEvent::Home(HomeMessage::SetCaptureKind(kind)),
        theme,
    );

    let placeholder = match data.capture_kind {
        QuickCaptureKind::Task => "Adicionar passo rápido para hoje (Enter)...",
        QuickCaptureKind::Note => "Nova nota rápida conectada (Enter)...",
        QuickCaptureKind::Event => "Novo compromisso de horário (Enter)...",
    };

    let input = text_input(placeholder, &data.capture_input)
        .on_input(|val| HomeDeskEvent::Home(HomeMessage::CaptureInputChanged(val)))
        .on_submit(HomeDeskEvent::Home(HomeMessage::SubmitQuickCapture))
        .padding([6.0, 8.0])
        .size(theme.fs(FONT_SIZE_SM))
        .width(Length::Fill)
        .style(move |_, status| text_input::Style {
            background: Color::TRANSPARENT.into(),
            border: Border {
                color: match status {
                    text_input::Status::Focused { .. } => theme.accent,
                    _ => Color::TRANSPARENT,
                },
                width: 1.0,
                radius: RADIUS_CHIP.into(),
            },
            icon: theme.text_muted,
            placeholder: theme.text_muted,
            value: theme.text_primary,
            selection: theme.accent_subtle,
        });

    let add_btn = button(
        container(shaped_text("+", 18.0, FONT_SANS_SEMIBOLD, theme.on_accent))
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .center_x(Length::Fixed(32.0))
            .center_y(Length::Fixed(32.0)),
    )
    .on_press(HomeDeskEvent::Home(HomeMessage::SubmitQuickCapture))
    .padding(0.0)
    .style(move |_, status| theme.primary_button_style(status));

    container(
        row![kind_switch, input, add_btn]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .padding(5.0)
    .width(Length::Fill)
    .style(move |_| container::Style {
        border: Border {
            radius: RADIUS_PANEL.into(),
            ..theme.card_style().border
        },
        ..theme.card_style()
    })
    .into()
}

const fn weekday_upper_pt(weekday: chrono::Weekday) -> &'static str {
    match weekday {
        chrono::Weekday::Mon => "SEGUNDA-FEIRA",
        chrono::Weekday::Tue => "TERÇA-FEIRA",
        chrono::Weekday::Wed => "QUARTA-FEIRA",
        chrono::Weekday::Thu => "QUINTA-FEIRA",
        chrono::Weekday::Fri => "SEXTA-FEIRA",
        chrono::Weekday::Sat => "SÁBADO",
        chrono::Weekday::Sun => "DOMINGO",
    }
}
