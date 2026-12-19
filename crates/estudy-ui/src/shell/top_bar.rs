//! Barra superior discreta com controles de janela e pílula de Pomodoro em rotas secundárias.

use estudy_domain::FocusPhase;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_SM, FONT_SIZE_XS, Icon,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, container, row, text};
use iced::{Alignment, Element, Length};

use crate::app::AppMessage;
use crate::command_palette::AppRoute;
use crate::features::focus::{FocusMessage, FocusState, view_pomodoro_card};

/// Renderiza os controles de janela e a pílula/card Pomodoro do topo fora da Home.
pub(crate) fn view_top_shell_bar(
    route: AppRoute,
    focus_state: &FocusState,
    theme: EstudyTheme,
) -> Element<'_, AppMessage> {
    let win_controls = view_window_controls(theme);
    if route == AppRoute::Home {
        return container(
            row![container(text("")).width(Length::Fill), win_controls,]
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
                win_controls,
            ]
            .spacing(SPACE_3)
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
        row![container(pomodoro).width(Length::Fill), win_controls,]
            .spacing(SPACE_3)
            .align_y(Alignment::Start)
            .width(Length::Fill),
    )
    .padding([SPACE_2, SPACE_4])
    .width(Length::Fill)
    .into()
}

fn view_window_controls<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    let minimize_btn = button(icon_svg(Icon::Minus, 14.0, theme.text_muted))
        .on_press(AppMessage::WindowMinimize)
        .padding([5.0, 8.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let maximize_btn = button(icon_svg(Icon::Square, 13.0, theme.text_muted))
        .on_press(AppMessage::WindowToggleMaximize)
        .padding([5.0, 8.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let close_btn = button(icon_svg(Icon::X, 14.0, theme.danger))
        .on_press(AppMessage::WindowClose)
        .padding([5.0, 8.0])
        .style(move |_, status| theme.subtle_button_style(status));

    row![minimize_btn, maximize_btn, close_btn]
        .spacing(SPACE_1)
        .align_y(Alignment::Center)
        .into()
}
