//! Renderização editorial e calma da tela `Início` ("Mesa do Dia"):
//! cabeçalho aberto, barra unificada de captura rápida e duas colunas equilibradas (`7fr / 5fr`).

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use estudy_domain::{FocusPhase, Task, TaskStatus, TimelineSlot, build_today_timeline};
use estudy_ui_kit::widgets::{
    card, color_dot, empty_placeholder, hairline_divider, icon_svg, illustrated_svg_themed,
    radio_check_circle, segmented_switch, shaped_text, strikethrough_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG,
    FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, IllustratedIcon, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, SPACE_6, SparklineCanvas, SparklineData,
};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Border, Color, Element, Length};
use std::sync::Arc;

use super::state::{HomeDashboardData, HomeLoadState, HomeMessage, QuickCaptureKind};
use crate::command_palette::AppRoute;
use crate::features::calendar::CalendarState;
use crate::features::focus::{FocusMessage, FocusState, view_pomodoro_card};
use crate::features::habits::{HabitsMessage, HabitsState};
use crate::features::projects::modals::month_name_pt;
use crate::features::projects::state::extract_task_date;
use crate::features::projects::{ProjectsMessage, ProjectsState, project_color_index};
use crate::features::second_brain::{
    SecondBrainMessage, SecondBrainState, view_notes_graph_canvas,
};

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
    /// Instante UTC atual vindo do relógio injetado.
    pub now_utc: DateTime<Utc>,
    /// Saudação contextual (`Bom dia`, `Boa tarde`, `Boa noite`).
    pub greeting: &'a str,
    /// Largura útil do palco principal.
    pub content_width: f32,
}

/// Mapeadores de ações da tela `Início` para mensagens do shell.
pub struct HomeViewActions<'a, Message> {
    /// Mapeia mensagens da própria Home.
    pub map_home: Arc<dyn Fn(HomeMessage) -> Message + 'a>,
    /// Mapeia ações diretas em tarefas.
    pub map_projects: Arc<dyn Fn(ProjectsMessage) -> Message + 'a>,
    /// Mapeia marcação direta de hábitos.
    pub map_habits: Arc<dyn Fn(HabitsMessage) -> Message + 'a>,
    /// Mapeia abertura rápida de notas.
    pub map_brain: Arc<dyn Fn(SecondBrainMessage) -> Message + 'a>,
    /// Mapeia controles diretos do Pomodoro.
    pub map_focus: Arc<dyn Fn(FocusMessage) -> Message + 'a>,
    /// Mapeia links explícitos de navegação.
    pub map_route: Arc<dyn Fn(AppRoute) -> Message + 'a>,
    /// Abre o controle rápido de Pomodoro sem sair da Home.
    pub on_open_focus_popup: Message,
    /// Expande o Modo Foco para tela cheia.
    pub on_open_focus_fullscreen: Message,
}

/// Renderiza a Home cobrindo Loading, Error, Empty e Populated de forma calma e responsiva.
pub fn view_home<'a, Message: Clone + 'a>(
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    match props.state {
        HomeLoadState::Loading => view_loading_state(theme),
        HomeLoadState::Error(err_msg) => {
            view_error_state(err_msg, theme, actions.map_home.as_ref())
        }
        HomeLoadState::Ready(data) if data.is_empty_workspace() => {
            view_empty_state(data, props.greeting, theme, actions.map_home.as_ref())
        }
        HomeLoadState::Ready(data) => view_desk_home(data, props, actions, theme),
    }
}

fn view_loading_state<'a, Message: 'a>(theme: EstudyTheme) -> Element<'a, Message> {
    let skeleton = card(
        column![
            shaped_text(
                "Carregando seu espaço pessoal...",
                FONT_SIZE_LG,
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(
                "Preparando tarefas, hábitos e anotações do dia.",
                FONT_SIZE_MD,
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

fn view_error_state<'a, Message: Clone + 'a>(
    err_msg: &'a str,
    theme: EstudyTheme,
    map_home: &dyn Fn(HomeMessage) -> Message,
) -> Element<'a, Message> {
    let retry_btn = button(
        row![
            icon_svg(Icon::RotateCcw, 16.0, theme.on_accent),
            shaped_text(
                "Tentar novamente",
                FONT_SIZE_BASE,
                FONT_SANS_MEDIUM,
                theme.on_accent,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(map_home(HomeMessage::RetryLoad))
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.primary_button_style(status));

    let err_card = card(
        column![
            shaped_text(
                "Não foi possível carregar o Início",
                FONT_SIZE_LG,
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(err_msg, FONT_SIZE_MD, FONT_SANS, theme.text_muted),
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

fn view_empty_state<'a, Message: Clone + 'a>(
    data: &'a HomeDashboardData,
    greeting: &'a str,
    theme: EstudyTheme,
    map_home: &dyn Fn(HomeMessage) -> Message,
) -> Element<'a, Message> {
    let start_btn = button(
        row![
            icon_svg(Icon::Plus, 16.0, theme.on_accent),
            shaped_text(
                "Preparar painel inicial",
                FONT_SIZE_BASE,
                FONT_SANS_MEDIUM,
                theme.on_accent,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(map_home(HomeMessage::SeedStarterWorkspace))
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.primary_button_style(status));

    let empty_card = card(
        column![
            text(format!("{greeting}, {}", data.profile.display_name))
                .size(FONT_SIZE_2XL)
                .font(FONT_SERIF_MEDIUM)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(
                "Seu espaço está pronto. Crie o primeiro projeto ou use Ctrl+K para capturar uma tarefa.",
                FONT_SIZE_MD,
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

fn view_desk_home<'a, Message: Clone + 'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let header = view_open_header(data, props, actions, theme);
    let capture_bar = view_unified_capture_bar(data, props.content_width, actions, theme);

    let map_focus = actions.map_focus.clone();
    let pomodoro_card = view_pomodoro_card(
        props.focus,
        props.focus.home_pomodoro_expanded,
        FocusMessage::ToggleHomePomodoroExpanded,
        theme,
        move |m| map_focus(m),
    );
    let brain_card = view_home_brain_card(props.brain, actions, theme);
    let unified_today_card = view_home_unified_today_card(props, actions, theme);
    let pulse_card = view_home_light_pulse_card(data, props, theme);
    let future_slot_card = view_home_future_garden_card(data, actions, theme);

    let left_col = column![pomodoro_card, brain_card]
        .spacing(SPACE_4)
        .width(Length::FillPortion(7));
    let right_col = column![unified_today_card, pulse_card, future_slot_card]
        .spacing(SPACE_4)
        .width(Length::FillPortion(5));

    let columns_body: Element<'a, Message> = if props.content_width >= 900.0 {
        row![left_col, right_col]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .into()
    } else {
        column![left_col.width(Length::Fill), right_col.width(Length::Fill)]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .into()
    };

    scrollable(
        container(
            container(
                column![header, capture_bar, columns_body]
                    .spacing(SPACE_4)
                    .width(Length::Fill),
            )
            .max_width(1420.0)
            .width(Length::Fill),
        )
        .padding([SPACE_5, SPACE_6])
        .center_x(Length::Fill)
        .width(Length::Fill),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(5).scroller_width(5),
    ))
    .style(move |_, status| theme.subtle_scrollbar_style(status))
    .height(Length::Fill)
    .into()
}

fn view_open_header<'a, Message: Clone + 'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let today = props.now_utc.date_naive();
    let open_tasks = props
        .projects
        .tasks
        .iter()
        .filter(|t| t.status != TaskStatus::Done)
        .count();
    let (done_habits, total_habits) = props.habits.today_progress(today);

    let date_label = format!(
        "{}, {} DE {}",
        weekday_upper_pt(today.weekday()),
        today.day(),
        month_name_pt(today.month()).to_uppercase()
    );

    let summary = format!(
        "{} {} · {done_habits}/{total_habits} hábitos hoje · {} dias de constância",
        open_tasks,
        if open_tasks == 1 {
            "tarefa pendente"
        } else {
            "tarefas pendentes"
        },
        data.profile.streak_days
    );

    let left = column![
        shaped_text(date_label, 11.5, FONT_SANS_SEMIBOLD, theme.text_muted),
        text(format!("{}, {}", props.greeting, data.profile.display_name))
            .size(30.0)
            .font(FONT_SERIF_MEDIUM)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced),
        shaped_text(summary, FONT_SIZE_MD, FONT_SANS, theme.text_muted),
    ]
    .spacing(3.0)
    .width(Length::Fill);

    let focus_control = view_header_focus_control(props.focus, actions, theme);

    if props.content_width >= 780.0 {
        row![left, focus_control]
            .spacing(SPACE_4)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
    } else {
        column![left, focus_control]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .into()
    }
}

fn view_header_focus_control<'a, Message: Clone + 'a>(
    focus: &'a FocusState,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let rem = focus.timer.remaining_seconds();
    let clock = format!("{:02}:{:02}", rem / 60, rem % 60);

    if focus.needs_ticker() {
        return container(
            row![
                color_dot(CategoryColor::Terracotta.solid(theme)),
                shaped_text(clock, FONT_SIZE_MD, FONT_MONO_MEDIUM, theme.text_primary),
                button(icon_svg(Icon::Pause, 14.0, theme.text_primary))
                    .on_press((actions.map_focus)(FocusMessage::Pause))
                    .padding(5.0)
                    .style(move |_, status| theme.subtle_button_style(status)),
                button(shaped_text(
                    "Tela cheia",
                    FONT_SIZE_XS,
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent,
                ))
                .on_press(actions.on_open_focus_fullscreen.clone())
                .padding([5.0, 12.0])
                .style(move |_, status| theme.pill_button_style(true, status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .padding([6.0, 12.0])
        .style(move |_| theme.card_style())
        .into();
    }

    if focus.timer.phase == FocusPhase::Paused {
        return container(
            row![
                color_dot(theme.warning),
                shaped_text(clock, FONT_SIZE_MD, FONT_MONO_MEDIUM, theme.text_primary),
                button(shaped_text(
                    "Retomar",
                    FONT_SIZE_XS,
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent,
                ))
                .on_press((actions.map_focus)(FocusMessage::Resume))
                .padding([5.0, 12.0])
                .style(move |_, status| theme.pill_button_style(true, status)),
                button(icon_svg(Icon::Timer, 14.0, theme.text_muted))
                    .on_press(actions.on_open_focus_popup.clone())
                    .padding(5.0)
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .padding([6.0, 12.0])
        .style(move |_| theme.card_style())
        .into();
    }

    let focus_mins = focus.timer.preset.focus_minutes();
    row![
        shaped_text(
            format!("{} min hoje", focus.today_focused_minutes),
            FONT_SIZE_XS,
            FONT_MONO,
            theme.text_muted,
        ),
        button(
            row![
                icon_svg(Icon::Play, 14.0, theme.on_accent),
                shaped_text(
                    format!("Focar {focus_mins}m"),
                    FONT_SIZE_SM,
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent,
                ),
            ]
            .spacing(6.0)
            .align_y(Alignment::Center),
        )
        .on_press(actions.on_open_focus_popup.clone())
        .padding([8.0, 16.0])
        .style(move |_, status| theme.pill_button_style(true, status)),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .into()
}

fn view_unified_capture_bar<'a, Message: Clone + 'a>(
    data: &'a HomeDashboardData,
    content_width: f32,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let map_kind = actions.map_home.clone();
    let kind_switch = segmented_switch(
        &QuickCaptureKind::ALL,
        data.capture_kind,
        move |kind| map_kind(HomeMessage::SetCaptureKind(kind)),
        theme,
    );

    let placeholder = match data.capture_kind {
        QuickCaptureKind::Task => "Adicionar tarefa para hoje... (Enter salva)",
        QuickCaptureKind::Note => "Anotar ideia rápida no Segundo cérebro... (Enter salva)",
        QuickCaptureKind::Event => "Agendar compromisso para hoje... (Enter salva)",
    };

    let has_text = !data.capture_input.trim().is_empty();
    let map_input = actions.map_home.clone();
    let input = text_input(placeholder, &data.capture_input)
        .on_input(move |val| map_input(HomeMessage::CaptureInputChanged(val)))
        .on_submit((actions.map_home)(HomeMessage::SubmitQuickCapture))
        .padding([8.0, 12.0])
        .size(FONT_SIZE_BASE)
        .width(Length::Fill)
        .style(move |_, status| theme.soft_input_style(status));

    let add_btn = button(shaped_text(
        "Adicionar",
        FONT_SIZE_SM,
        FONT_SANS_SEMIBOLD,
        if has_text {
            theme.on_accent
        } else {
            theme.text_muted
        },
    ))
    .on_press((actions.map_home)(HomeMessage::SubmitQuickCapture))
    .padding([8.0, 14.0])
    .style(move |_, status| {
        if has_text {
            theme.primary_button_style(status)
        } else {
            theme.ghost_button_style(status)
        }
    });

    let detail_msg = match data.capture_kind {
        QuickCaptureKind::Task => HomeMessage::QuickCreateTask,
        QuickCaptureKind::Note => HomeMessage::QuickCreateNote,
        QuickCaptureKind::Event => HomeMessage::QuickCreateEvent,
    };
    let detail_btn = button(shaped_text(
        "Detalhar",
        FONT_SIZE_SM,
        FONT_SANS_MEDIUM,
        theme.text_muted,
    ))
    .on_press((actions.map_home)(detail_msg))
    .padding([8.0, 12.0])
    .style(move |_, status| theme.subtle_button_style(status));

    let inner: Element<'a, Message> = if content_width >= 820.0 {
        row![kind_switch, input, add_btn, detail_btn]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
    } else {
        column![
            row![kind_switch, detail_btn]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
            row![input, add_btn]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
        ]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .into()
    };

    card(inner, theme)
        .padding([SPACE_2, SPACE_3])
        .width(Length::Fill)
        .into()
}

fn view_home_tasks_card<'a, Message: Clone + 'a>(
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let today = props.now_utc.date_naive();
    let doing_c = props
        .projects
        .tasks
        .iter()
        .filter(|t| t.status == TaskStatus::InProgress)
        .count();
    let todo_c = props
        .projects
        .tasks
        .iter()
        .filter(|t| matches!(t.status, TaskStatus::Todo | TaskStatus::Backlog))
        .count();

    let header = card_header_with_actions(
        IllustratedIcon::Tasks,
        "Para fazer",
        Some(format!("{todo_c} pendentes · {doing_c} fazendo")),
        None,
        "Ver quadro",
        (actions.map_route)(AppRoute::Projects),
        theme,
    );

    let mut ordered: Vec<&Task> = props.projects.tasks.iter().collect();
    ordered.sort_by_key(|task| {
        let done_rank = u8::from(task.status == TaskStatus::Done);
        let doing_rank = u8::from(task.status != TaskStatus::InProgress);
        let overdue_rank = u8::from(extract_task_date(task).is_none_or(|d| d > today));
        (done_rank, doing_rank, overdue_rank)
    });

    let mut list = column![].spacing(SPACE_1);
    if ordered.is_empty() {
        list = list.push(empty_placeholder(
            Icon::CheckSquare,
            "Nenhuma tarefa pendente",
            "Use a barra acima para anotar o próximo passo.",
            None,
            theme,
        ));
    } else {
        for task in ordered.into_iter().take(5) {
            list = list.push(view_home_task_row(
                props.projects,
                task,
                today,
                actions,
                theme,
            ));
        }
    }

    let proj_strip = view_home_projects_strip(props.projects, actions, theme);

    card(
        column![header, hairline_divider(theme), list, proj_strip]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_home_task_row<'a, Message: Clone + 'a>(
    projects: &'a ProjectsState,
    task: &'a Task,
    today: NaiveDate,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let done = task.status == TaskStatus::Done;
    let title_el: Element<'a, Message> = if done {
        strikethrough_text(
            task.title.as_str(),
            FONT_SIZE_BASE,
            FONT_SANS_MEDIUM,
            theme.text_muted,
        )
    } else {
        shaped_text(
            task.title.as_str(),
            FONT_SIZE_BASE,
            FONT_SANS_MEDIUM,
            theme.text_primary,
        )
        .into()
    };

    let mut title_row = row![title_el]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    if let Some((idx, proj)) = projects.task_project_info(task) {
        let dot =
            CategoryColor::from_index(project_color_index(&proj.color_token, idx)).solid(theme);
        title_row = title_row.push(
            row![
                color_dot(dot),
                shaped_text(
                    proj.title.as_str(),
                    FONT_SIZE_XS,
                    FONT_SANS,
                    theme.text_muted
                ),
            ]
            .spacing(4.0)
            .align_y(Alignment::Center),
        );
    }

    if !done && task.status == TaskStatus::InProgress {
        title_row = title_row.push(micro_pill("Fazendo", CategoryColor::Lavender.solid(theme)));
    } else if !done && extract_task_date(task).is_some_and(|d| d < today) {
        title_row = title_row.push(micro_pill(
            "Atrasada",
            CategoryColor::Terracotta.solid(theme),
        ));
    }

    let mut line = row![
        radio_check_circle(
            done,
            CategoryColor::Sage.solid(theme),
            18.0,
            (actions.map_projects)(ProjectsMessage::ToggleTaskDone(task.id.clone())),
            theme,
        ),
        button(title_row)
            .on_press((actions.map_projects)(ProjectsMessage::OpenEditTaskModal(
                task.id.clone(),
            )))
            .width(Length::Fill)
            .padding([5.0, 6.0])
            .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    if !done {
        line = line.push(
            button(icon_svg(Icon::Play, 13.0, theme.accent))
                .on_press((actions.map_projects)(ProjectsMessage::StartFocusForTask(
                    task.id.clone(),
                )))
                .padding(6.0)
                .style(move |_, status| theme.subtle_button_style(status)),
        );
    }

    line.into()
}

fn view_home_projects_strip<'a, Message: Clone + 'a>(
    projects: &'a ProjectsState,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    if projects.projects.is_empty() {
        return container(text("").size(1)).into();
    }

    let mut chips = row![].spacing(SPACE_2).align_y(Alignment::Center);
    for (idx, proj) in projects.projects.iter().take(4).enumerate() {
        let open = projects
            .tasks
            .iter()
            .filter(|t| {
                t.status != TaskStatus::Done
                    && t.project_links.iter().any(|l| l.project_id == proj.id)
            })
            .count();
        let dot =
            CategoryColor::from_index(project_color_index(&proj.color_token, idx)).solid(theme);
        chips = chips.push(
            button(
                row![
                    color_dot(dot),
                    shaped_text(
                        proj.title.as_str(),
                        FONT_SIZE_XS,
                        FONT_SANS_MEDIUM,
                        theme.text_primary,
                    ),
                    shaped_text(format!("{open}"), FONT_SIZE_XS, FONT_MONO, theme.text_muted),
                ]
                .spacing(5.0)
                .align_y(Alignment::Center),
            )
            .on_press((actions.map_home)(HomeMessage::PreviewProject(
                proj.title.clone(),
            )))
            .padding([4.0, 10.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }

    column![
        hairline_divider(theme),
        chips.wrap().vertical_spacing(SPACE_1),
    ]
    .spacing(SPACE_2)
    .into()
}

fn view_home_brain_card<'a, Message: Clone + 'a>(
    brain: &'a SecondBrainState,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let header = card_header_with_actions(
        IllustratedIcon::SecondBrain,
        "Segundo cérebro · Conexões",
        Some(format!("{} notas", brain.notes.len())),
        Some(("+ Nova", (actions.map_home)(HomeMessage::QuickCreateNote))),
        "Estúdio",
        (actions.map_route)(AppRoute::SecondBrain),
        theme,
    );

    let map_brain = actions.map_brain.clone();
    let graph_preview = view_notes_graph_canvas(
        &brain.notes,
        brain.selected_note_id.as_ref(),
        175.0,
        theme,
        move |id| map_brain(SecondBrainMessage::SelectNote(id)),
    );

    let mut ordered = brain.notes.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|note| !note.pinned);

    let mut list = column![].spacing(SPACE_1);
    if ordered.is_empty() {
        list = list.push(empty_placeholder(
            Icon::Brain,
            "Nenhuma nota ainda",
            "Capture uma ideia rápida na barra do topo.",
            None,
            theme,
        ));
    } else {
        for (idx, note) in ordered.into_iter().take(3).enumerate() {
            let dot = CategoryColor::from_index(idx + 2).solid(theme);
            let mut top_row = row![
                color_dot(dot),
                shaped_text(
                    note.title.as_str(),
                    FONT_SIZE_BASE,
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
            ]
            .spacing(6.0)
            .align_y(Alignment::Center);
            if note.pinned {
                top_row =
                    top_row.push(icon_svg(Icon::Pin, 12.0, CategoryColor::Ochre.solid(theme)));
            }

            let mut tags = row![].spacing(4.0);
            for tag in note.tags.iter().take(2) {
                tags = tags.push(shaped_text(
                    format!("#{tag}"),
                    FONT_SIZE_XS,
                    FONT_MONO,
                    theme.text_muted,
                ));
            }

            list = list.push(
                button(
                    column![
                        row![top_row.width(Length::Fill), tags,]
                            .spacing(SPACE_2)
                            .align_y(Alignment::Center),
                        shaped_text(
                            note.preview_excerpt(84),
                            FONT_SIZE_XS,
                            FONT_SANS,
                            theme.text_muted,
                        ),
                    ]
                    .spacing(2.0)
                    .width(Length::Fill),
                )
                .on_press((actions.map_brain)(SecondBrainMessage::SelectNote(
                    note.id.clone(),
                )))
                .width(Length::Fill)
                .padding([6.0, 8.0])
                .style(move |_, status| theme.subtle_button_style(status)),
            );
        }
    }

    card(
        column![header, hairline_divider(theme), graph_preview, list]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_home_agenda_card<'a, Message: Clone + 'a>(
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let timeline =
        build_today_timeline(&props.calendar.events, &props.projects.tasks, props.now_utc);

    let header = card_header_with_actions(
        IllustratedIcon::Calendar,
        "Agenda de hoje",
        None,
        Some(("+ Novo", (actions.map_home)(HomeMessage::QuickCreateEvent))),
        "Abrir mês",
        (actions.map_route)(AppRoute::Calendar),
        theme,
    );

    let mut body = column![].spacing(SPACE_2);

    for occ in timeline.unscheduled.iter().take(2) {
        body = body.push(
            row![
                color_dot(CategoryColor::Sage.solid(theme)),
                shaped_text(
                    occ.title.clone(),
                    FONT_SIZE_SM,
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                )
                .width(Length::Fill),
                shaped_text("Dia todo", FONT_SIZE_XS, FONT_MONO, theme.text_muted),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }

    let mut busy_count = 0usize;
    let mut next_free: Option<u16> = None;

    for (idx, slot) in timeline.slots.iter().enumerate() {
        match slot {
            TimelineSlot::Busy {
                title,
                time_range,
                start_minute,
                end_minute,
                is_task,
                is_completed,
            } if busy_count < 4 => {
                busy_count += 1;
                body = body.push(view_agenda_slot_row(
                    idx,
                    title.clone(),
                    time_range,
                    *start_minute,
                    *end_minute,
                    *is_task,
                    *is_completed,
                    theme,
                ));
            }
            TimelineSlot::Free {
                duration_minutes,
                end_minute,
                ..
            } if next_free.is_none() && *end_minute > timeline.now_minute => {
                next_free = Some(*duration_minutes);
            }
            _ => {}
        }
    }

    if timeline.unscheduled.is_empty() && busy_count == 0 {
        body = body.push(shaped_text(
            "Dia livre — bom momento para focar num bloco de estudo.",
            FONT_SIZE_SM,
            FONT_SANS,
            theme.text_muted,
        ));
    } else if let Some(free_mins) = next_free {
        body = body.push(view_next_free_window_row(free_mins, theme));
    }

    card(
        column![header, hairline_divider(theme), body]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

#[allow(clippy::too_many_arguments)]
fn view_agenda_slot_row<'a, Message: 'a>(
    idx: usize,
    title: String,
    time_range: &str,
    start_minute: u16,
    end_minute: u16,
    is_task: bool,
    is_completed: bool,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let bar_color = if is_completed {
        CategoryColor::Sage.solid(theme)
    } else if is_task {
        CategoryColor::Terracotta.solid(theme)
    } else {
        CategoryColor::from_index(idx + 1).solid(theme)
    };
    let dur = end_minute.saturating_sub(start_minute);
    row![
        container(text("").size(1))
            .width(Length::Fixed(3.0))
            .height(Length::Fixed(28.0))
            .style(move |_| container::Style {
                background: Some(bar_color.into()),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        column![
            shaped_text(
                title,
                FONT_SIZE_BASE,
                FONT_SANS_MEDIUM,
                if is_completed {
                    theme.text_muted
                } else {
                    theme.text_primary
                },
            ),
            shaped_text(
                format!("{time_range} · {dur} min"),
                FONT_SIZE_XS,
                FONT_MONO,
                theme.text_muted,
            ),
        ]
        .spacing(1.0)
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

fn view_next_free_window_row<'a, Message: 'a>(
    free_mins: u16,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let hrs = free_mins / 60;
    let mins = free_mins % 60;
    let label = if hrs > 0 && mins > 0 {
        format!("Próxima janela livre · {hrs}h{mins:02}")
    } else if hrs > 0 {
        format!("Próxima janela livre · {hrs}h")
    } else {
        format!("Próxima janela livre · {mins} min")
    };
    row![
        icon_svg(Icon::Clock, 13.0, theme.text_muted),
        shaped_text(label, FONT_SIZE_XS, FONT_MONO, theme.text_muted),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center)
    .into()
}

fn view_home_habits_card<'a, Message: Clone + 'a>(
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let today = props.now_utc.date_naive();
    let (done, total) = props.habits.today_progress(today);
    let header = card_header_with_actions(
        IllustratedIcon::Habits,
        "Hábitos",
        Some(format!("{done}/{total} hoje")),
        Some(("+ Novo", (actions.map_home)(HomeMessage::QuickCreateHabit))),
        "Semana",
        (actions.map_route)(AppRoute::Habits),
        theme,
    );

    let items: Vec<Element<'a, Message>> = props
        .habits
        .habits
        .iter()
        .take(6)
        .map(|habit| view_home_habit_cell(habit, today, actions, theme))
        .collect();

    let body: Element<'a, Message> = if items.is_empty() {
        shaped_text(
            "Nenhum hábito cadastrado ainda.",
            FONT_SIZE_SM,
            FONT_SANS,
            theme.text_muted,
        )
        .into()
    } else if items.len() >= 4 && props.content_width >= 540.0 {
        pair_elements_grid(items)
    } else {
        column(items).spacing(SPACE_1).into()
    };

    card(
        column![header, hairline_divider(theme), body]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_home_habit_cell<'a, Message: Clone + 'a>(
    habit: &'a estudy_domain::Habit,
    today: NaiveDate,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let cat = CategoryColor::from_index(habit.color_index);
    let checked = habit.is_done_on(today);
    let msg = (actions.map_habits)(HabitsMessage::ToggleHabitDate {
        habit_id: habit.id.clone(),
        date: today,
    });
    row![
        radio_check_circle(checked, cat.solid(theme), 18.0, msg.clone(), theme),
        button(
            row![
                shaped_text(
                    habit.title.as_str(),
                    FONT_SIZE_SM,
                    FONT_SANS_MEDIUM,
                    if checked {
                        theme.text_muted
                    } else {
                        theme.text_primary
                    },
                )
                .width(Length::Fill),
                shaped_text(
                    format!("{}d", habit.current_streak(today)),
                    FONT_SIZE_XS,
                    FONT_MONO,
                    cat.solid(theme),
                ),
            ]
            .spacing(SPACE_1)
            .align_y(Alignment::Center),
        )
        .on_press(msg)
        .width(Length::Fill)
        .padding([4.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::FillPortion(1))
    .into()
}

fn pair_elements_grid<'a, Message: 'a>(items: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut grid = column![].spacing(SPACE_1);
    let mut iter = items.into_iter();
    while let Some(left) = iter.next() {
        if let Some(right) = iter.next() {
            grid = grid.push(
                row![left, right]
                    .spacing(SPACE_2)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
            );
        } else {
            grid = grid.push(
                row![left, container(text("")).width(Length::FillPortion(1))]
                    .spacing(SPACE_2)
                    .width(Length::Fill),
            );
        }
    }
    grid.into()
}

fn view_home_light_pulse_card<'a, Message: 'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let recent_days: Vec<f32> = data
        .heatmap
        .days
        .iter()
        .rev()
        .take(14)
        .rev()
        .map(|&count| f32::from(count))
        .collect();
    let recent_sum: u32 = data
        .heatmap
        .days
        .iter()
        .rev()
        .take(14)
        .map(|&count| u32::from(count))
        .sum();
    let spark_data = SparklineData::new(recent_days);
    let adh = props.habits.monthly_overall_pct(props.now_utc.date_naive());

    let metrics = row![
        shaped_text(
            format!("{}d seguidos", data.profile.streak_days),
            FONT_SIZE_XS,
            FONT_MONO_MEDIUM,
            theme.accent,
        ),
        shaped_text("·", FONT_SIZE_XS, FONT_SANS, theme.text_muted),
        shaped_text(
            format!("{recent_sum} ações (14d)"),
            FONT_SIZE_XS,
            FONT_MONO,
            theme.text_muted,
        ),
        shaped_text("·", FONT_SIZE_XS, FONT_SANS, theme.text_muted),
        shaped_text(
            format!("{adh}% hábitos mês"),
            FONT_SIZE_XS,
            FONT_MONO,
            theme.text_muted,
        ),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center)
    .wrap()
    .vertical_spacing(2.0);

    card(
        column![
            row![
                text("Constância")
                    .size(FONT_SIZE_LG)
                    .font(FONT_SERIF_MEDIUM)
                    .color(theme.text_primary)
                    .shaping(text::Shaping::Advanced)
                    .width(Length::Fill),
                shaped_text("ÚLTIMOS 14 DIAS", 11.0, FONT_MONO, theme.text_muted),
            ]
            .align_y(Alignment::Center),
            metrics,
            SparklineCanvas {
                data: spark_data,
                stroke_color: theme.accent,
                fill_color: Color {
                    a: 0.14,
                    ..theme.accent
                },
                grid_color: theme.border_subtle,
            }
            .into_canvas()
            .width(Length::Fill)
            .height(Length::Fixed(52.0)),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn card_header_with_actions<'a, Message: Clone + 'a>(
    icon: IllustratedIcon,
    title: &'static str,
    subtitle: Option<String>,
    quick_action: Option<(&'static str, Message)>,
    route_label: &'static str,
    on_route: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut left = row![
        illustrated_svg_themed(icon, 20.0, theme),
        text(title)
            .size(FONT_SIZE_XL)
            .font(FONT_SERIF_MEDIUM)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    if let Some(sub) = subtitle {
        left = left.push(shaped_text(sub, FONT_SIZE_XS, FONT_SANS, theme.text_muted));
    }

    let mut right = row![].spacing(SPACE_1).align_y(Alignment::Center);
    if let Some((label, msg)) = quick_action {
        right = right.push(
            button(shaped_text(
                label,
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.accent,
            ))
            .on_press(msg)
            .padding([4.0, 9.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        );
    }
    right = right.push(
        button(shaped_text(
            route_label,
            FONT_SIZE_XS,
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ))
        .on_press(on_route)
        .padding([4.0, 10.0])
        .style(move |_, status| theme.ghost_button_style(status)),
    );

    row![left.width(Length::Fill), right,]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}

fn micro_pill<'a, Message: 'a>(label: &'static str, tint: Color) -> Element<'a, Message> {
    container(shaped_text(label, 11.0, FONT_SANS_SEMIBOLD, tint))
        .padding([2.0, 7.0])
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

/// Painel unificado de Hoje (reúne Tarefas prioritárias, Agenda de hoje e Hábitos sem redundância).
fn view_home_unified_today_card<'a, Message: Clone + 'a>(
    props: &HomeViewProps<'a>,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let tasks = view_home_tasks_card(props, actions, theme);
    let agenda = view_home_agenda_card(props, actions, theme);
    let habits = view_home_habits_card(props, actions, theme);

    column![tasks, agenda, habits]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .into()
}

/// Espaço reservado na Home para o sistema futuro de Jardim, Pets e Loja (v0.8.0).
fn view_home_future_garden_card<'a, Message: Clone + 'a>(
    data: &'a HomeDashboardData,
    actions: &HomeViewActions<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let header = card_header_with_actions(
        IllustratedIcon::MascotMochi,
        "Jardim & Companheiro",
        Some("v0.8.0 · Em preparação".to_string()),
        None,
        "Explorar",
        (actions.map_route)(AppRoute::GardenAndPets),
        theme,
    );

    let body = row![
        illustrated_svg_themed(IllustratedIcon::MascotMochi, 40.0, theme),
        column![
            shaped_text(
                format!("{} está acompanhando sua jornada", data.pet_badge_label),
                FONT_SIZE_MD,
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(
                "Área reservada para o Jardim interativo, Pets colecionáveis e Loja de recompensas.",
                FONT_SIZE_XS,
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(2.0)
        .width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    card(
        column![header, hairline_divider(theme), body]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}
