//! Barra superior discreta com controles de janela e pílula de Pomodoro em rotas secundárias.

use estudy_domain::FocusPhase;
use estudy_ui_kit::widgets::{color_dot, icon_svg, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3, view_coin,
};
use iced::widget::{Row, Space, button, container, row, tooltip};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::app::AppMessage;
use crate::command_palette::AppRoute;
use crate::features::focus::{FocusMessage, FocusState, view_pomodoro_card};
use crate::features::settings::SettingsMessage;

/// Altura da faixa do topo, igual em todas as telas.
pub(crate) const BAR_HEIGHT: f32 = 44.0;
/// Largura reservada aos botões da janela, desenhados por cima de tudo.
const CONTROLS_SPACE: f32 = 104.0;
/// Maior nome de tarefa mostrado na cápsula do cronômetro.
const CAPSULE_TITLE: usize = 28;

/// Renderiza os controles de janela e a pílula/card Pomodoro do topo fora da Home.
pub(crate) fn view_top_shell_bar<'a>(
    route: AppRoute,
    focus_state: &'a FocusState,
    status: Option<String>,
    wallet: Option<(i64, bool)>,
    version: Option<String>,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let version: Element<'a, AppMessage> =
        version.map_or_else(|| Space::new().into(), |notice| view_version(notice, theme));
    let wallet: Element<'a, AppMessage> = wallet.map_or_else(
        || Space::new().into(),
        |(balance, check_in)| view_wallet(balance, check_in, theme),
    );
    if route == AppRoute::Home {
        let status: Element<'a, AppMessage> =
            status.map_or_else(|| Space::new().into(), |line| view_status(line, theme));
        // Laterais iguais deixam o compromisso no centro da tela.
        return bar(row![
            Space::new().width(Length::Fill),
            status,
            container(row![
                version,
                wallet,
                Space::new().width(Length::Fixed(CONTROLS_SPACE))
            ])
            .align_right(Length::Fill),
        ]);
    }

    // Só o fim do bloco (anotação) e o pedido de expandir abrem o cartão inteiro.
    if focus_state.timer.phase != FocusPhase::Completed && !focus_state.top_pomodoro_expanded {
        return bar(row![
            Space::new().width(Length::Fill),
            view_timer_capsule(focus_state, theme),
            version,
            wallet,
            Space::new().width(Length::Fixed(CONTROLS_SPACE)),
        ]);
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
            version,
            wallet,
            Space::new().width(Length::Fixed(CONTROLS_SPACE)),
        ]
        .spacing(SPACE_2),
    )
    .padding([SPACE_2, SPACE_3])
    .width(Length::Fill)
    .into()
}

/// Faixa de altura fixa com o conteúdo centrado na vertical.
fn bar(content: Row<'_, AppMessage>) -> Element<'_, AppMessage> {
    container(content.spacing(SPACE_2).align_y(Alignment::Center))
        .padding([0.0, SPACE_3])
        .width(Length::Fill)
        .center_y(Length::Fixed(BAR_HEIGHT))
        .into()
}

/// Saldo de moedas, com um ponto quando o check-in de hoje está por fazer.
fn view_wallet<'a>(balance: i64, check_in: bool, theme: EstudyTheme) -> Element<'a, AppMessage> {
    let mut line = row![
        view_coin(theme.fs(14.0)),
        shaped_text(
            balance.to_string(),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    if check_in {
        line = line.push(color_dot(theme.accent));
    }
    let chip = button(line)
        .on_press(AppMessage::Navigate(AppRoute::Shop))
        .padding([SPACE_1, SPACE_2])
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_PILL.into();
            style
        });
    let hint = if check_in {
        "Loja · check-in de hoje disponível"
    } else {
        "Loja"
    };
    tooltip(
        chip,
        container(shaped_text(
            hint,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ))
        .padding([SPACE_1, SPACE_2])
        .style(move |_| theme.floating_menu_style()),
        tooltip::Position::Bottom,
    )
    .into()
}

/// Versão nova à espera; o clique leva até ela em Ajustes.
fn view_version<'a>(notice: String, theme: EstudyTheme) -> Element<'a, AppMessage> {
    let line = row![
        icon_svg(Icon::Download, 13.0, theme.accent),
        shaped_text(
            notice,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    button(line)
        .on_press(AppMessage::Settings(SettingsMessage::SeeVersion))
        .padding([SPACE_1, SPACE_2])
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_PILL.into();
            style
        })
        .into()
}

/// Minimizar, maximizar e fechar, sempre no canto superior direito.
pub(crate) fn view_window_controls<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    container(view_window_group(theme))
        // Recuo inteiro no alto: centralizar cairia em meio pixel e apagaria o traço do minimizar.
        .padding(Padding::ZERO.top(SPACE_2 + SPACE_1 / 2.0).right(SPACE_3))
        .align_right(Length::Fill)
        .into()
}

/// Iniciar ou pausar, o que está em foco e o tempo; o clique no tempo expande.
fn view_timer_capsule<'a>(focus: &FocusState, theme: EstudyTheme) -> Element<'a, AppMessage> {
    let phase = focus.timer.phase;
    let rem = focus.timer.remaining_seconds();
    let mut clock = format!("{:02}:{:02}", rem / 60, rem % 60);
    match phase {
        FocusPhase::Paused => clock = format!("Pausado · {clock}"),
        FocusPhase::ShortBreak => clock = format!("Pausa · {clock}"),
        FocusPhase::Focusing => {
            if let Some(title) = &focus.active_target_title {
                clock = format!("{} · {clock}", shortened(title));
            }
        }
        FocusPhase::Idle | FocusPhase::Completed => {}
    }

    let mut line = row![].align_y(Alignment::Center);
    let action = match phase {
        FocusPhase::Idle => Some((Icon::Play, FocusMessage::Start)),
        FocusPhase::Focusing => Some((Icon::Pause, FocusMessage::Pause)),
        FocusPhase::Paused => Some((Icon::Play, FocusMessage::Resume)),
        FocusPhase::ShortBreak | FocusPhase::Completed => None,
    };
    if let Some((icon, message)) = action {
        line = line.push(
            button(icon_svg(icon, 11.0, theme.on_accent))
                .on_press(AppMessage::Focus(message))
                .padding(6.0)
                .style(move |_, status| {
                    let mut style = theme.primary_button_style(status);
                    style.border.radius = RADIUS_PILL.into();
                    style
                }),
        );
    }
    line = line.push(
        button(shaped_text(
            clock,
            theme.fs(FONT_SIZE_SM),
            FONT_MONO,
            theme.text_primary,
        ))
        .on_press(AppMessage::Focus(FocusMessage::ToggleTopPomodoroExpanded))
        .padding([SPACE_1, SPACE_3])
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_PILL.into();
            style
        }),
    );
    container(line)
        .padding(SPACE_1)
        .style(move |_| capsule(theme))
        .into()
}

fn shortened(title: &str) -> String {
    if title.chars().count() <= CAPSULE_TITLE {
        return title.to_string();
    }
    let head: String = title.chars().take(CAPSULE_TITLE).collect();
    format!("{}…", head.trim_end())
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
    line.into()
}
