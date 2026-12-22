//! Barra superior discreta com controles de janela e pílula de Pomodoro em rotas secundárias.

use estudy_domain::FocusPhase;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_SM, FONT_SIZE_XS, Icon,
    RADIUS_PILL, SPACE_1, SPACE_2, SPACE_4, ThemeMode,
};
use iced::widget::{Space, button, container, row, text, tooltip};
use iced::{Alignment, Color, Element, Length};

use crate::app::AppMessage;
use crate::command_palette::AppRoute;
use crate::features::focus::{FocusMessage, FocusState, view_pomodoro_card};

/// Renderiza os controles de janela e a pílula/card Pomodoro do topo fora da Home.
pub(crate) fn view_top_shell_bar<'a>(
    route: AppRoute,
    focus_state: &'a FocusState,
    status: Option<String>,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let win_controls = view_window_group(theme);
    let drawer_btn = view_focus_drawer_toggle(theme);
    if route == AppRoute::Home {
        let status: Element<'a, AppMessage> =
            status.map_or_else(|| Space::new().into(), |line| view_status(line, theme));
        return container(
            row![
                container(status).width(Length::Fill),
                drawer_btn,
                win_controls
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([SPACE_1, SPACE_4])
        .width(Length::Fill)
        .into();
    }

    if focus_state.timer.phase == FocusPhase::Idle && !focus_state.top_pomodoro_expanded {
        let rem = focus_state.timer.remaining_seconds();
        let clock = format!("{:02}:{:02}", rem / 60, rem % 60);
        let discrete_pill = container(
            row![
                icon_svg(Icon::Timer, 14.0, theme.accent),
                shaped_text(clock, theme.fs(FONT_SIZE_SM), FONT_MONO, theme.text_primary),
                button(
                    row![
                        icon_svg(Icon::Play, 11.0, theme.on_accent),
                        shaped_text(
                            "Focar",
                            theme.fs(FONT_SIZE_XS),
                            FONT_SANS_SEMIBOLD,
                            theme.on_accent,
                        ),
                    ]
                    .spacing(4.0)
                    .align_y(Alignment::Center),
                )
                .on_press(AppMessage::Focus(FocusMessage::Start))
                .padding([3.0, 9.0])
                .style(move |_, status| theme.primary_button_style(status)),
                button(shaped_text(
                    "Expandir",
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted,
                ))
                .on_press(AppMessage::Focus(FocusMessage::ToggleTopPomodoroExpanded))
                .padding([3.0, 8.0])
                .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .padding([4.0, 10.0])
        .style(move |_| theme.card_style());

        return container(
            row![
                container(text("")).width(Length::Fill),
                discrete_pill,
                drawer_btn,
                win_controls,
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([SPACE_1, SPACE_4])
        .width(Length::Fill)
        .into();
    }

    let pomodoro = view_pomodoro_card(
        focus_state,
        focus_state.top_pomodoro_expanded,
        FocusMessage::ToggleTopPomodoroExpanded,
        theme,
        AppMessage::Focus,
    );

    container(
        row![
            container(pomodoro).width(Length::Fill),
            drawer_btn,
            win_controls,
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Start)
        .width(Length::Fill),
    )
    .padding([SPACE_2, SPACE_4])
    .width(Length::Fill)
    .into()
}

/// Cápsula flutuante que agrupa ações da barra.
fn capsule(theme: EstudyTheme) -> container::Style {
    let mut style = theme.card_style();
    style.border.radius = RADIUS_PILL.into();
    style
}

/// O que está acontecendo ou vem a seguir; o clique abre a Agenda.
fn view_status<'a>(line: String, theme: EstudyTheme) -> Element<'a, AppMessage> {
    let chip = button(
        row![
            icon_svg(Icon::Clock, 13.0, theme.accent),
            shaped_text(
                line,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_muted
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(AppMessage::Navigate(AppRoute::Calendar))
    .padding([4.0, 12.0])
    .style(move |_, status| theme.subtle_button_style(status));
    row![container(chip).style(move |_| capsule(theme))].into()
}

fn view_focus_drawer_toggle<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    let panel = button(
        row![
            icon_svg(Icon::Columns3, 13.5, theme.text_muted),
            shaped_text(
                "Painel",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_muted
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(AppMessage::ToggleFocusDrawer)
    .padding([4.0, 10.0])
    .style(move |_, status| theme.subtle_button_style(status));
    // O ícone mostra o modo para o qual o clique leva.
    let mode_icon = match theme.mode {
        ThemeMode::Light => Icon::Moon,
        ThemeMode::Dark => Icon::Sun,
    };
    let mode = tooltip(
        window_button(
            mode_icon,
            theme.text_muted,
            AppMessage::ToggleThemeMode,
            theme,
        ),
        container(shaped_text(
            "Claro / escuro  ·  Ctrl+D",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ))
        .padding(SPACE_2)
        .style(move |_| theme.card_style()),
        tooltip::Position::Bottom,
    );
    container(
        row![panel, mode]
            .spacing(SPACE_1)
            .align_y(Alignment::Center),
    )
    .padding([2.0, 4.0])
    .style(move |_| capsule(theme))
    .into()
}

fn window_button<'a>(
    icon: Icon,
    ink: Color,
    message: AppMessage,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    button(icon_svg(icon, 13.0, ink))
        .on_press(message)
        .padding([6.0, 9.0])
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_PILL.into();
            style
        })
        .into()
}

fn view_window_group<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    let line = row![
        window_button(
            Icon::Minus,
            theme.text_muted,
            AppMessage::WindowMinimize,
            theme
        ),
        window_button(
            Icon::Square,
            theme.text_muted,
            AppMessage::WindowToggleMaximize,
            theme
        ),
        window_button(Icon::X, theme.danger, AppMessage::WindowClose, theme),
    ]
    .spacing(2.0)
    .align_y(Alignment::Center);
    container(line)
        .padding([2.0, 4.0])
        .style(move |_| capsule(theme))
        .into()
}
