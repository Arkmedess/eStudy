//! Popup rápido contextual de Pomodoro e Áudio DSP.

use estudy_domain::{DspTrack, FocusPhase, PomodoroPreset};
use estudy_ui_kit::widgets::{
    hairline_divider, icon_svg, modal_surface, pill_chip, section_header, segmented_switch,
    shaped_text,
};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_SM,
    FONT_SIZE_TIMER, FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row};
use iced::{Alignment, Element, Length};

use super::state::{FocusMessage, FocusState};

/// Eventos emitidos pelo popup rápido do Pomodoro.
#[derive(Debug, Clone)]
pub enum FocusPopupEvent {
    /// Ação de negócio tratada por [`FocusState`].
    Focus(FocusMessage),
    /// Abre o Modo Foco em tela cheia.
    EnterFullscreen,
    /// Fecha o popup rápido.
    Close,
}

/// Renderiza o controle rápido do Pomodoro sobre a tela ativa.
#[must_use]
pub fn view_focus_popup(
    state: &FocusState,
    running: bool,
    theme: EstudyTheme,
) -> Element<'_, FocusPopupEvent> {
    const PRESETS: [(PomodoroPreset, &str); 3] = [
        (PomodoroPreset::Sprint15_3, "15 / 3"),
        (PomodoroPreset::Classic25_5, "25 / 5"),
        (PomodoroPreset::Deep50_10, "50 / 10"),
    ];

    let close_btn = button(icon_svg(Icon::X, 16.0, theme.text_muted))
        .on_press(FocusPopupEvent::Close)
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));
    let rem = state.timer.remaining_seconds();
    let clock_label = format!("{:02}:{:02}", rem / 60, rem % 60);
    let phase = state.timer.phase;

    let preset_switch = segmented_switch(
        &PRESETS,
        state.timer.preset,
        |preset| FocusPopupEvent::Focus(FocusMessage::SelectPreset(preset)),
        theme,
    );

    let tracks_row = view_focus_popup_tracks(state.dsp_track, theme);
    let actions_row = view_focus_popup_actions(phase, running, theme);

    let target_label = state
        .active_target_title
        .as_deref()
        .unwrap_or("Bloco de foco livre");

    modal_surface(
        column![
            row![
                section_header(Icon::Timer, "Pomodoro", theme),
                container(close_btn)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            hairline_divider(theme),
            container(
                column![
                    shaped_text(
                        target_label,
                        theme.fs(FONT_SIZE_SM),
                        FONT_SANS_MEDIUM,
                        theme.text_muted
                    ),
                    shaped_text(
                        clock_label,
                        theme.fs(FONT_SIZE_TIMER),
                        FONT_MONO,
                        theme.accent
                    ),
                    preset_switch,
                ]
                .spacing(SPACE_2)
                .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .width(Length::Fill),
            column![
                shaped_text(
                    "Áudio ambiente",
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted,
                ),
                tracks_row,
            ]
            .spacing(SPACE_1),
            actions_row,
        ]
        .spacing(SPACE_3),
        460.0,
        FocusPopupEvent::Close,
        theme,
    )
}

fn view_focus_popup_tracks<'a>(
    active_track: DspTrack,
    theme: EstudyTheme,
) -> Element<'a, FocusPopupEvent> {
    let mut tracks_row = row![].spacing(SPACE_1).align_y(Alignment::Center);
    for track in DspTrack::ALL {
        tracks_row = tracks_row.push(pill_chip(
            track.label(),
            None,
            None,
            active_track == track,
            FocusPopupEvent::Focus(FocusMessage::SelectDspTrack(track)),
            theme,
        ));
    }
    tracks_row.wrap().vertical_spacing(SPACE_1).into()
}

fn view_focus_popup_actions(
    phase: FocusPhase,
    running: bool,
    theme: EstudyTheme,
) -> Element<'static, FocusPopupEvent> {
    let (primary_label, primary_msg) = if running {
        ("Pausar", FocusMessage::Pause)
    } else if phase == FocusPhase::Paused {
        ("Retomar", FocusMessage::Resume)
    } else {
        ("Iniciar", FocusMessage::Start)
    };

    row![
        button(shaped_text(
            primary_label,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.on_accent,
        ))
        .on_press(FocusPopupEvent::Focus(primary_msg))
        .padding([8.0, 18.0])
        .style(move |_, status| theme.pill_button_style(true, status)),
        button(shaped_text(
            "Reiniciar",
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(FocusPopupEvent::Focus(FocusMessage::Reset))
        .padding([8.0, 12.0])
        .style(move |_, status| theme.subtle_button_style(status)),
        container(
            button(shaped_text(
                "Tela cheia",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ))
            .on_press(FocusPopupEvent::EnterFullscreen)
            .padding([8.0, 14.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        )
        .align_x(Alignment::End)
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}
