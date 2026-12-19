//! Renderização do Pomodoro em `Canvas` com halo suave, Modo Foco em tela cheia, dock DSP e captura.

use std::cell::Cell;
use std::f32::consts::FRAC_PI_2;

use estudy_domain::{DspTrack, FocusModality, FocusPhase, PomodoroPreset};
use estudy_ui_kit::widgets::{
    banner_toast, card, color_dot, hairline_divider, icon_svg, illustrated_svg_themed, kbd_hint,
    pill_chip, section_header, segmented_switch, shaped_text, soft_surface, status_badge,
    step_badge,
};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_HERO_TIMER, FONT_SIZE_MD, FONT_SIZE_SM,
    FONT_SIZE_XL, FONT_SIZE_XS, Icon, IllustratedIcon, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_6,
    ThemeMode, ThemePreset,
};
use iced::widget::canvas::{self, Geometry, LineCap, Path, Stroke};
use iced::widget::{
    button, canvas as iced_canvas, column, container, pick_list, row, slider, stack, text,
    text_input,
};
use iced::{Alignment, Border, Color, Element, Length, Point, Rectangle, Renderer, Theme};

use super::state::{FocusMessage, FocusPresetChoice, FocusState};

/// Renderiza o card Pomodoro compacto da tela inicial (anel 104px à esquerda, controles à direita).
pub fn view_home_pomodoro_card<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    active_task_title: Option<&'a str>,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    view_home_pomodoro_card_with_audio(state, active_task_title, None, theme, map_msg)
}

/// Renderiza o card Pomodoro compacto e leve (`Proposta B`) acoplado ao controle de áudio.
pub fn view_home_pomodoro_card_with_audio<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    active_task_title: Option<&'a str>,
    audio_slot: Option<Element<'a, Message>>,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let header = view_home_pomo_header(state, theme, map_msg.clone());
    let dial = view_home_pomo_dial(state, theme);
    let context_slot =
        view_home_pomo_context_slot(state, active_task_title, theme, map_msg.clone());
    let controls_row = view_home_pomo_action_and_presets(state, theme, map_msg);

    let right_col = column![context_slot, controls_row]
        .spacing(10.0)
        .width(Length::Fill);

    let hero_row = row![dial, right_col]
        .spacing(SPACE_4)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    let mut body = column![header, hero_row].spacing(10.0).width(Length::Fill);

    if let Some(audio) = audio_slot {
        body = body.push(hairline_divider(theme)).push(audio);
    }

    card(body, theme)
        .padding([SPACE_3, SPACE_4])
        .width(Length::Fill)
        .into()
}

fn view_home_pomo_header<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let sound_icon = if state.muted || state.dsp_track == DspTrack::Silence {
        Icon::VolumeX
    } else {
        Icon::Volume2
    };
    let sound_on = !state.muted && state.dsp_track != DspTrack::Silence;
    let custom_open = state.custom_timing_open;

    let cycle_num = state.current_cycle_number();
    let goal = state.daily_cycles_goal.clamp(1, 4);

    let mute_btn = button(icon_svg(
        sound_icon,
        13.5,
        if sound_on {
            theme.accent
        } else {
            theme.text_muted
        },
    ))
    .on_press(map_msg(FocusMessage::ToggleMute))
    .padding(4.0)
    .style(move |_, status| theme.subtle_button_style(status));

    let settings_btn = button(icon_svg(
        Icon::Settings,
        13.5,
        if custom_open {
            theme.accent
        } else {
            theme.text_muted
        },
    ))
    .on_press(map_msg(FocusMessage::ToggleCustomTiming))
    .padding(4.0)
    .style(move |_, status| theme.subtle_button_style(status));

    let fs_btn = button(icon_svg(Icon::ArrowUpRight, 13.5, theme.text_muted))
        .on_press(map_msg(FocusMessage::EnterFullscreen))
        .padding(4.0)
        .style(move |_, status| theme.subtle_button_style(status));

    row![
        row![
            step_badge("2", theme),
            text("Bloco de Foco & Som")
                .size(theme.fs(FONT_SIZE_MD))
                .font(FONT_SANS_SEMIBOLD)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        row![
            shaped_text(
                format!("Ciclo {cycle_num}/{goal}"),
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted,
            ),
            mute_btn,
            settings_btn,
            fs_btn,
        ]
        .spacing(2.0)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_home_pomo_dial<'a, Message: 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let remaining = state.timer.remaining_seconds();
    let clock_label = format!("{:02}:{:02}", remaining / 60, remaining % 60);
    let (phase_label, phase_color) = match state.timer.phase {
        FocusPhase::Idle => ("Pronto", theme.accent),
        FocusPhase::Focusing => ("Em foco", theme.accent),
        FocusPhase::Paused => ("Pausado", theme.warning),
        FocusPhase::ShortBreak => ("Pausa", theme.success),
        FocusPhase::Completed => ("Concluído", theme.success),
    };

    let ring_size = 94.0;
    let ring_canvas = iced_canvas(FocusRingProgram {
        progress: if state.timer.phase == FocusPhase::Idle {
            1.0
        } else {
            state.timer.progress_ratio()
        },
        is_break: state.timer.phase == FocusPhase::ShortBreak,
        is_idle: state.timer.phase == FocusPhase::Idle,
        theme,
    })
    .width(Length::Fixed(ring_size))
    .height(Length::Fixed(ring_size));

    let ring_center = container(
        column![
            shaped_text(
                clock_label,
                theme.fs(22.0),
                FONT_MONO_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(phase_label, theme.fs(10.5), FONT_SANS_SEMIBOLD, phase_color,),
        ]
        .spacing(1.0)
        .align_x(Alignment::Center),
    )
    .width(Length::Fixed(ring_size))
    .height(Length::Fixed(ring_size))
    .center_x(Length::Fixed(ring_size))
    .center_y(Length::Fixed(ring_size));

    container(stack![ring_canvas, ring_center])
        .width(Length::Fixed(ring_size))
        .center_x(Length::Fixed(ring_size))
        .into()
}

fn view_home_pomo_context_slot<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    active_task_title: Option<&'a str>,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    if state.custom_timing_open {
        let focus_in = text_input("25", &state.custom_focus_input)
            .on_input({
                let map = map_msg.clone();
                move |v| map(FocusMessage::SetCustomFocusMinutes(v))
            })
            .font(FONT_MONO)
            .size(theme.fs(FONT_SIZE_XS))
            .padding([3.0, 6.0])
            .width(Length::Fixed(38.0))
            .style(move |_, status| theme.soft_input_style(status));

        let break_in = text_input("5", &state.custom_break_input)
            .on_input(move |v| map_msg(FocusMessage::SetCustomBreakMinutes(v)))
            .font(FONT_MONO)
            .size(theme.fs(FONT_SIZE_XS))
            .padding([3.0, 6.0])
            .width(Length::Fixed(36.0))
            .style(move |_, status| theme.soft_input_style(status));

        return container(
            row![
                shaped_text(
                    "Foco",
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted
                ),
                focus_in,
                shaped_text(
                    "m · Pausa",
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS,
                    theme.text_muted
                ),
                break_in,
                shaped_text("m", theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
            ]
            .spacing(4.0)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([4.0, 8.0])
        .style(move |_| theme.soft_surface_borderless_style())
        .into();
    }

    let raw_label = state
        .active_target_title
        .as_deref()
        .or(active_task_title)
        .unwrap_or("Sessão livre de foco");
    let display_label = truncate_home_label(raw_label, 38);

    row![
        shaped_text(
            "Em foco:",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ),
        shaped_text(
            display_label,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_home_pomo_action_and_presets<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let (play_icon, play_label, play_msg) = match state.timer.phase {
        FocusPhase::Focusing => (Icon::Pause, "Pausar", FocusMessage::Pause),
        FocusPhase::Paused => (Icon::Play, "Retomar", FocusMessage::Resume),
        _ => (Icon::Play, "Iniciar", FocusMessage::Start),
    };

    let play_btn = button(
        row![
            icon_svg(play_icon, 13.0, theme.on_accent),
            shaped_text(
                play_label,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(play_msg))
    .padding([7.0, 15.0])
    .style(move |_, status| theme.primary_button_style(status));

    let reset_btn = button(
        container(icon_svg(Icon::RotateCcw, 13.5, theme.text_muted))
            .center_x(Length::Fixed(20.0))
            .center_y(Length::Fixed(20.0)),
    )
    .on_press(map_msg(FocusMessage::Reset))
    .padding(5.0)
    .style(move |_, status| theme.subtle_button_style(status));

    let preset_tray = view_home_pomo_preset_tray(state, theme, map_msg);

    row![
        row![play_btn, reset_btn]
            .spacing(4.0)
            .align_y(Alignment::Center),
        container(text("")).width(Length::Fill),
        preset_tray,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_home_pomo_preset_tray<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let is_break = state.timer.phase == FocusPhase::ShortBreak;
    let is_deep = !is_break && state.timer.preset == PomodoroPreset::Deep50_10;
    let is_sprint = !is_break && state.timer.preset == PomodoroPreset::Sprint15_3;
    let is_focus = !is_break && !is_deep && !is_sprint;

    let make_preset = |label: &'static str, active: bool, msg: FocusMessage| {
        let fg = if active {
            theme.accent
        } else {
            theme.text_muted
        };
        let font = if active {
            FONT_SANS_SEMIBOLD
        } else {
            FONT_SANS_MEDIUM
        };
        button(shaped_text(label, theme.fs(11.0), font, fg))
            .on_press(map_msg(msg))
            .padding([4.0, 8.0])
            .style(move |_, status| {
                if active {
                    button::Style {
                        background: Some(theme.card.into()),
                        text_color: theme.accent,
                        border: Border {
                            color: theme.border_subtle,
                            width: 1.0,
                            radius: 7.0.into(),
                        },
                        shadow: theme.card_style().shadow,
                        snap: true,
                    }
                } else {
                    button::Style {
                        background: match status {
                            button::Status::Hovered => Some(theme.card_hover.into()),
                            _ => None,
                        },
                        text_color: theme.text_muted,
                        border: Border {
                            radius: 7.0.into(),
                            ..Border::default()
                        },
                        ..button::Style::default()
                    }
                }
            })
    };

    container(
        row![
            make_preset(
                "25/5",
                is_focus,
                if is_break {
                    FocusMessage::Reset
                } else {
                    FocusMessage::SelectPresetChoice(FocusPresetChoice::Classic25_5)
                },
            ),
            make_preset(
                "50/10",
                is_deep,
                FocusMessage::SelectPresetChoice(FocusPresetChoice::Deep50_10),
            ),
            make_preset(
                "15/3",
                is_sprint,
                FocusMessage::SelectPresetChoice(FocusPresetChoice::Sprint15_3),
            ),
            make_preset("Pausa", is_break, FocusMessage::StartBreak),
        ]
        .spacing(2.0)
        .align_y(Alignment::Center),
    )
    .padding(2.5)
    .style(move |_| theme.pill_tray_borderless_style())
    .into()
}

fn truncate_home_label(raw: &str, max_chars: usize) -> String {
    let chars: Vec<char> = raw.trim().chars().collect();
    if chars.len() <= max_chars {
        return raw.trim().to_string();
    }
    let prefix: String = chars
        .into_iter()
        .take(max_chars.saturating_sub(1))
        .collect();
    format!("{prefix}…")
}

/// Renderiza o card Pomodoro padronizado ao estilo editorial do eStudy, alternando entre modo comprimido e expandido.
pub fn view_pomodoro_card<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    expanded: bool,
    toggle_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let remaining = state.timer.remaining_seconds();
    let clock_label = format!("{:02}:{:02}", remaining / 60, remaining % 60);
    let cycle_num = state.current_cycle_number();
    let cycle_goal = state.daily_cycles_goal.max(1);
    let cycle_text = format!("Ciclo {cycle_num}/{cycle_goal}");

    let (play_icon, play_label, play_msg) = match state.timer.phase {
        FocusPhase::Focusing => (Icon::Pause, "Pausar", FocusMessage::Pause),
        FocusPhase::Paused => (Icon::Play, "Retomar", FocusMessage::Resume),
        _ => (Icon::Play, "Iniciar", FocusMessage::Start),
    };

    if !expanded {
        return view_pomodoro_compact(
            state,
            &clock_label,
            &cycle_text,
            play_icon,
            play_msg,
            toggle_msg,
            theme,
            map_msg,
        );
    }

    let header =
        view_pomodoro_expanded_header(state, &cycle_text, toggle_msg, theme, map_msg.clone());
    let custom_bar = state
        .custom_timing_open
        .then(|| view_pomodoro_custom_timing_bar(state, theme, map_msg.clone()));
    let body = view_pomodoro_expanded_body(
        state,
        &clock_label,
        play_icon,
        play_label,
        play_msg,
        theme,
        map_msg,
    );

    let mut content = column![header, hairline_divider(theme)]
        .spacing(SPACE_3)
        .width(Length::Fill);
    if let Some(bar) = custom_bar {
        content = content.push(bar);
    }
    content = content.push(body);

    card(content, theme)
        .padding(SPACE_4)
        .width(Length::Fill)
        .into()
}

fn view_pomodoro_expanded_header<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    cycle_text: &str,
    toggle_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let cycle_goal = state.daily_cycles_goal.max(1);
    let active_choice = state.active_preset_choice();

    let mut tray_items = row![].spacing(2.0).align_y(Alignment::Center);
    for (choice, label) in FocusPresetChoice::ALL {
        let active = choice == active_choice;
        let fg = if active {
            theme.on_accent
        } else {
            theme.text_muted
        };
        let font = if active {
            FONT_SANS_SEMIBOLD
        } else {
            FONT_SANS_MEDIUM
        };
        tray_items = tray_items.push(
            button(shaped_text(label, FONT_SIZE_XS, font, fg))
                .on_press(map_msg(FocusMessage::SelectPresetChoice(choice)))
                .padding([4.0, 9.0])
                .style(move |_, status| {
                    if active {
                        theme.pill_button_style(true, status)
                    } else {
                        button::Style {
                            background: match status {
                                button::Status::Hovered => Some(theme.card_hover.into()),
                                _ => None,
                            },
                            text_color: theme.text_muted,
                            border: Border {
                                radius: 999.0.into(),
                                ..Border::default()
                            },
                            ..button::Style::default()
                        }
                    }
                }),
        );
    }
    let preset_tray = container(tray_items)
        .padding(3.0)
        .style(move |_| theme.pill_tray_style());

    let fullscreen_btn = button(icon_svg(Icon::ArrowUpRight, 14.0, theme.text_muted))
        .on_press(map_msg(FocusMessage::EnterFullscreen))
        .padding([5.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let collapse_btn = button(icon_svg(Icon::ChevronUp, 14.0, theme.text_muted))
        .on_press(map_msg(toggle_msg))
        .padding([5.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let subtitle = format!(
        "{cycle_text} · Meta {}/{cycle_goal}",
        state.completed_cycles_today
    );

    row![
        row![
            illustrated_svg_themed(IllustratedIcon::Focus, 20.0, theme),
            text("Foco")
                .size(FONT_SIZE_XL)
                .font(FONT_SERIF_MEDIUM)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(subtitle, FONT_SIZE_XS, FONT_SANS, theme.text_muted),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        preset_tray,
        fullscreen_btn,
        collapse_btn,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_pomodoro_custom_timing_bar<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let focus_input = text_input("25", &state.custom_focus_input)
        .on_input({
            let map = map_msg.clone();
            move |v| map(FocusMessage::SetCustomFocusMinutes(v))
        })
        .font(FONT_MONO)
        .size(FONT_SIZE_XS)
        .padding([3.0, 6.0])
        .width(Length::Fixed(42.0))
        .style(move |_, status| theme.soft_input_style(status));

    let break_input = text_input("5", &state.custom_break_input)
        .on_input(move |v| map_msg(FocusMessage::SetCustomBreakMinutes(v)))
        .font(FONT_MONO)
        .size(FONT_SIZE_XS)
        .padding([3.0, 6.0])
        .width(Length::Fixed(38.0))
        .style(move |_, status| theme.soft_input_style(status));

    soft_surface(
        row![
            shaped_text(
                "Duração personalizada:",
                FONT_SIZE_XS,
                FONT_SANS_MEDIUM,
                theme.text_muted,
            ),
            shaped_text("Foco", FONT_SIZE_XS, FONT_SANS, theme.text_muted),
            focus_input,
            shaped_text("min · Pausa", FONT_SIZE_XS, FONT_SANS, theme.text_muted),
            break_input,
            shaped_text("min", FONT_SIZE_XS, FONT_SANS, theme.text_muted),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
        theme,
    )
    .padding([6.0, SPACE_3])
    .width(Length::Fill)
    .into()
}

fn view_pomodoro_expanded_body<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    clock_label: &str,
    play_icon: Icon,
    play_label: &'static str,
    play_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let ring_stack = view_pomodoro_mini_ring(state, clock_label, theme);
    let center_col = view_pomodoro_center_panel(state, theme, map_msg.clone());
    let controls_row =
        view_pomodoro_transport_row(play_icon, play_label, play_msg, theme, &map_msg);

    row![ring_stack, center_col, controls_row]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}

fn view_pomodoro_mini_ring<'a, Message: 'a>(
    state: &'a FocusState,
    clock_label: &str,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let phase_label = match state.timer.phase {
        FocusPhase::Idle => "Pronto",
        FocusPhase::Focusing => "Em foco",
        FocusPhase::Paused => "Pausado",
        FocusPhase::ShortBreak => "Pausa",
        FocusPhase::Completed => "Concluído",
    };
    let phase_color = match state.timer.phase {
        FocusPhase::Focusing => theme.accent,
        FocusPhase::ShortBreak => theme.success,
        FocusPhase::Paused => theme.warning,
        _ => theme.text_muted,
    };

    let ring_canvas = iced_canvas(FocusRingProgram {
        progress: state.timer.progress_ratio(),
        is_break: state.timer.phase == FocusPhase::ShortBreak,
        is_idle: state.timer.phase == FocusPhase::Idle,
        theme,
    })
    .width(Length::Fixed(78.0))
    .height(Length::Fixed(78.0));

    let ring_center = container(
        column![
            shaped_text(
                clock_label.to_string(),
                17.0,
                FONT_MONO_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(phase_label, 10.0, FONT_SANS_SEMIBOLD, phase_color),
        ]
        .spacing(1.0)
        .align_x(Alignment::Center),
    )
    .width(Length::Fixed(78.0))
    .height(Length::Fixed(78.0))
    .center_x(Length::Fixed(78.0))
    .center_y(Length::Fixed(78.0));

    stack![ring_canvas, ring_center].into()
}

fn view_pomodoro_center_panel<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let target_text = state
        .active_target_title
        .as_deref()
        .unwrap_or("Bloco de foco livre");

    let cycle_goal = state.daily_cycles_goal.max(1);
    let mut cycle_dots = row![].spacing(4.0).align_y(Alignment::Center);
    for idx in 0..cycle_goal.min(8) {
        let done = idx < state.completed_cycles_today;
        cycle_dots = cycle_dots.push(color_dot(if done {
            theme.accent
        } else {
            theme.border_subtle
        }));
    }

    let target_row = row![
        shaped_text(
            target_text,
            FONT_SIZE_SM,
            FONT_SANS_MEDIUM,
            theme.text_primary
        )
        .width(Length::Fill),
        cycle_dots,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let waveform = iced_canvas(DspWaveformProgram {
        track: state.dsp_track,
        active: state.audio_playing && !state.muted && state.dsp_track != DspTrack::Silence,
        volume_ratio: f32::from(state.volume_percent) / 100.0,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(22.0));

    let sound_controls = view_pomodoro_sound_dropdown_row(state, theme, map_msg);

    column![target_row, waveform, sound_controls]
        .spacing(6.0)
        .width(Length::Fill)
        .into()
}

fn view_pomodoro_sound_dropdown_row<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let map_track = map_msg.clone();
    let track_picker = pick_list(&DspTrack::ALL[..], Some(state.dsp_track), move |track| {
        map_track(FocusMessage::SelectDspTrack(track))
    })
    .text_size(FONT_SIZE_XS)
    .padding([4.0, 10.0])
    .width(Length::Fixed(134.0))
    .style(move |_, status| theme.pick_list_style(status))
    .menu_style(move |_| theme.pick_list_menu_style());

    let mute_icon = if state.muted || state.dsp_track == DspTrack::Silence {
        Icon::VolumeX
    } else {
        Icon::Volume2
    };
    let mute_btn = button(icon_svg(mute_icon, 14.0, theme.accent))
        .on_press(map_msg(FocusMessage::ToggleMute))
        .padding([4.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let map_vol = map_msg.clone();
    let vol_slider = slider(0..=100, state.volume_percent, move |val| {
        map_vol(FocusMessage::SetVolumePercent(val))
    })
    .width(Length::Fixed(74.0))
    .style(move |_, status| theme.slider_style(status));

    row![
        icon_svg(Icon::Headphones, 13.0, theme.text_muted),
        track_picker,
        mute_btn,
        vol_slider,
        shaped_text(
            format!("{}%", state.volume_percent),
            FONT_SIZE_XS,
            FONT_MONO,
            theme.text_muted,
        ),
    ]
    .spacing(6.0)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_pomodoro_transport_row<'a, Message: Clone + 'a>(
    play_icon: Icon,
    play_label: &'static str,
    play_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: &impl Fn(FocusMessage) -> Message,
) -> Element<'a, Message> {
    let reset_btn = button(icon_svg(Icon::RotateCcw, 14.0, theme.text_muted))
        .on_press(map_msg(FocusMessage::Reset))
        .padding([7.0, 9.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let skip_btn = button(icon_svg(Icon::SkipForward, 14.0, theme.text_muted))
        .on_press(map_msg(FocusMessage::SkipPhase))
        .padding([7.0, 9.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let play_btn = button(
        row![
            icon_svg(play_icon, 14.0, theme.on_accent),
            shaped_text(
                play_label,
                FONT_SIZE_SM,
                FONT_SANS_SEMIBOLD,
                theme.on_accent
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(play_msg))
    .padding([7.0, 13.0])
    .style(move |_, status| theme.primary_button_style(status));

    row![reset_btn, skip_btn, play_btn]
        .spacing(SPACE_1)
        .align_y(Alignment::Center)
        .into()
}

#[allow(clippy::too_many_arguments)]
fn view_pomodoro_compact<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    clock_label: &str,
    cycle_text: &str,
    play_icon: Icon,
    play_msg: FocusMessage,
    toggle_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let phase_label = match state.timer.phase {
        FocusPhase::Idle => "Pronto",
        FocusPhase::Focusing => "Em foco",
        FocusPhase::Paused => "Pausado",
        FocusPhase::ShortBreak => "Pausa",
        FocusPhase::Completed => "Concluído",
    };
    let phase_color = match state.timer.phase {
        FocusPhase::Focusing => theme.accent,
        FocusPhase::ShortBreak => theme.success,
        FocusPhase::Paused => theme.warning,
        _ => theme.text_muted,
    };

    let sound_icon = if state.muted || state.dsp_track == DspTrack::Silence {
        Icon::VolumeX
    } else {
        Icon::Headphones
    };
    let sound_pill = button(
        row![
            icon_svg(sound_icon, 12.0, theme.text_muted),
            shaped_text(
                state.dsp_track.label(),
                FONT_SIZE_XS,
                FONT_SANS_MEDIUM,
                theme.text_muted,
            ),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(FocusMessage::ToggleMute))
    .padding([3.0, 8.0])
    .style(move |_, status| theme.subtle_button_style(status));

    let reset_btn = button(icon_svg(Icon::RotateCcw, 13.0, theme.text_muted))
        .on_press(map_msg(FocusMessage::Reset))
        .padding([4.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let skip_btn = button(icon_svg(Icon::SkipForward, 13.0, theme.text_muted))
        .on_press(map_msg(FocusMessage::SkipPhase))
        .padding([4.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let play_btn = button(icon_svg(play_icon, 13.0, theme.on_accent))
        .on_press(map_msg(play_msg))
        .padding([4.0, 9.0])
        .style(move |_, status| theme.primary_button_style(status));

    let expand_btn = button(
        row![
            icon_svg(Icon::ChevronDown, 13.0, theme.text_muted),
            shaped_text("Expandir", FONT_SIZE_XS, FONT_SANS_MEDIUM, theme.text_muted),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(toggle_msg))
    .padding([4.0, SPACE_2])
    .style(move |_, status| theme.subtle_button_style(status));

    card(
        row![
            row![
                icon_svg(Icon::Timer, 15.0, phase_color),
                shaped_text(
                    clock_label.to_string(),
                    FONT_SIZE_MD,
                    FONT_MONO_MEDIUM,
                    theme.text_primary,
                ),
                status_badge(phase_label, phase_color, theme),
                shaped_text(
                    cycle_text.to_string(),
                    FONT_SIZE_XS,
                    FONT_SANS,
                    theme.text_muted
                ),
                sound_pill,
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill),
            row![reset_btn, skip_btn, play_btn, expand_btn]
                .spacing(SPACE_1)
                .align_y(Alignment::Center),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        theme,
    )
    .padding([SPACE_2, SPACE_3])
    .width(Length::Fill)
    .into()
}

/// Renderiza a tela de Modo Foco em tela cheia com anel `Canvas`, Pet, dock DSP e captura.
pub fn view_focus_mode<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    pet_label: &'a str,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let top_strip = view_focus_header(state, pet_label, theme, map_msg.clone());
    let ring = view_timer_ring(state, theme);
    let controls = view_timer_controls(state, theme, &map_msg);
    let dsp_dock = view_dsp_dock(state, theme, map_msg.clone());

    let mut stack_items = column![top_strip, ring, controls]
        .spacing(SPACE_4)
        .align_x(Alignment::Center);
    if let Some(notice) = &state.notice {
        stack_items = stack_items.push(
            container(banner_toast(Icon::CheckCircle2, notice, None, theme)).max_width(520.0),
        );
    }
    if state.capture.open {
        stack_items = stack_items.push(view_post_session_capture(state, theme, map_msg));
    } else {
        stack_items = stack_items.push(dsp_dock);
    }

    container(
        container(stack_items)
            .width(Length::Fill)
            .max_width(760.0)
            .center_x(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(SPACE_6)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_| iced::widget::container::Style {
        background: Some(theme.bg.into()),
        text_color: Some(theme.text_primary),
        ..iced::widget::container::Style::default()
    })
    .into()
}

fn view_focus_header<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    pet_label: &'a str,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    const PRESETS: [(PomodoroPreset, &str); 3] = [
        (PomodoroPreset::Classic25_5, "25 / 5"),
        (PomodoroPreset::Deep50_10, "50 / 10"),
        (PomodoroPreset::Sprint15_3, "15 / 3"),
    ];

    let target_title = state
        .active_target_title
        .as_deref()
        .unwrap_or("Bloco de foco livre");

    let exit_msg = map_msg(FocusMessage::ExitFullscreen);
    let preset_switch = segmented_switch(
        &PRESETS,
        state.timer.preset,
        move |preset| map_msg(FocusMessage::SelectPreset(preset)),
        theme,
    );

    let exit_btn = button(
        row![
            icon_svg(Icon::X, 15.0, theme.text_muted),
            text("Sair do foco")
                .size(FONT_SIZE_BASE)
                .color(theme.text_primary),
            kbd_hint("Esc", theme),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(exit_msg)
    .padding([SPACE_1, SPACE_3])
    .style(move |_, status| theme.subtle_button_style(status));

    row![
        row![
            illustrated_svg_themed(IllustratedIcon::MascotMochi, 34.0, theme),
            column![
                section_header(Icon::Timer, target_title, theme),
                text(format!(
                    "{pet_label} · {} min focados hoje",
                    state.today_focused_minutes
                ))
                .size(FONT_SIZE_BASE)
                .color(theme.text_muted),
            ]
            .spacing(2.0),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        preset_switch,
        exit_btn,
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_timer_ring<'a, Message: 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let remaining = state.timer.remaining_seconds();
    let minutes = remaining / 60;
    let seconds = remaining % 60;
    let phase_label = match state.timer.phase {
        FocusPhase::Idle => "Pronto para focar",
        FocusPhase::Focusing => "Foco ativo",
        FocusPhase::Paused => "Pausado",
        FocusPhase::ShortBreak => "Pausa curta",
        FocusPhase::Completed => "Bloco concluído",
    };

    let ring_canvas = iced_canvas(FocusRingProgram {
        progress: state.timer.progress_ratio(),
        is_break: state.timer.phase == FocusPhase::ShortBreak,
        is_idle: state.timer.phase == FocusPhase::Idle,
        theme,
    })
    .width(Length::Fixed(276.0))
    .height(Length::Fixed(276.0));

    let overlay_clock = container(
        column![
            text(format!("{minutes:02}:{seconds:02}"))
                .size(FONT_SIZE_HERO_TIMER)
                .font(FONT_MONO)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            status_badge(
                phase_label,
                if state.timer.phase == FocusPhase::ShortBreak {
                    theme.success
                } else {
                    theme.accent
                },
                theme,
            ),
        ]
        .spacing(SPACE_2)
        .align_x(Alignment::Center),
    )
    .width(Length::Fixed(276.0))
    .height(Length::Fixed(276.0))
    .center_x(Length::Fixed(276.0))
    .center_y(Length::Fixed(276.0));

    iced::widget::stack![ring_canvas, overlay_clock]
        .width(Length::Fixed(276.0))
        .height(Length::Fixed(276.0))
        .into()
}

fn view_timer_controls<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: &impl Fn(FocusMessage) -> Message,
) -> Element<'a, Message> {
    let mut actions = row![].spacing(SPACE_2).align_y(Alignment::Center);
    match state.timer.phase {
        FocusPhase::Idle => {
            actions = actions.push(pill_chip(
                "Iniciar bloco",
                None,
                Some(Icon::Play),
                true,
                map_msg(FocusMessage::Start),
                theme,
            ));
        }
        FocusPhase::Focusing => {
            actions = actions.push(pill_chip(
                "Pausar",
                None,
                Some(Icon::Pause),
                true,
                map_msg(FocusMessage::Pause),
                theme,
            ));
            actions = actions.push(pill_chip(
                "Concluir agora",
                None,
                Some(Icon::CheckCircle2),
                false,
                map_msg(FocusMessage::FinishEarly),
                theme,
            ));
        }
        FocusPhase::Paused => {
            actions = actions.push(pill_chip(
                "Retomar",
                None,
                Some(Icon::Play),
                true,
                map_msg(FocusMessage::Resume),
                theme,
            ));
            actions = actions.push(pill_chip(
                "Concluir",
                None,
                Some(Icon::CheckCircle2),
                false,
                map_msg(FocusMessage::FinishEarly),
                theme,
            ));
            actions = actions.push(pill_chip(
                "Reiniciar",
                None,
                Some(Icon::RotateCcw),
                false,
                map_msg(FocusMessage::Reset),
                theme,
            ));
        }
        FocusPhase::ShortBreak => {
            actions = actions.push(pill_chip(
                "Voltar ao foco",
                None,
                Some(Icon::RotateCcw),
                false,
                map_msg(FocusMessage::Reset),
                theme,
            ));
        }
        FocusPhase::Completed => {
            actions = actions.push(pill_chip(
                "Iniciar pausa",
                None,
                Some(Icon::Coffee),
                false,
                map_msg(FocusMessage::StartBreak),
                theme,
            ));
            actions = actions.push(pill_chip(
                "Novo bloco",
                None,
                Some(Icon::RotateCcw),
                false,
                map_msg(FocusMessage::Reset),
                theme,
            ));
        }
    }
    actions.into()
}

fn view_dsp_dock<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut track_row = row![].spacing(SPACE_1).align_y(Alignment::Center);
    for track in DspTrack::ALL {
        track_row = track_row.push(pill_chip(
            track.label(),
            None,
            None,
            track == state.dsp_track,
            map_msg(FocusMessage::SelectDspTrack(track)),
            theme,
        ));
    }

    let mute_icon = if state.muted || state.dsp_track == DspTrack::Silence {
        Icon::VolumeX
    } else {
        Icon::Volume2
    };
    let mute_msg = map_msg(FocusMessage::ToggleMute);

    let vol_slider = slider(0..=100, state.volume_percent, move |val| {
        map_msg(FocusMessage::SetVolumePercent(val))
    })
    .width(Length::Fixed(180.0))
    .style(move |_, status| theme.slider_style(status));

    let volume_bar = row![
        button(icon_svg(mute_icon, 16.0, theme.accent))
            .on_press(mute_msg)
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status)),
        vol_slider,
        text(format!("{}%", state.volume_percent))
            .size(FONT_SIZE_BASE)
            .font(FONT_MONO)
            .color(theme.text_muted),
        container(status_badge("-16 LUFS DSP", theme.accent, theme))
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    card(
        column![
            section_header(Icon::Headphones, "Áudio Procedural de Foco", theme),
            hairline_divider(theme),
            track_row.wrap().vertical_spacing(SPACE_1),
            volume_bar,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_post_session_capture<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut mod_row = row![].spacing(SPACE_1);
    for modality in FocusModality::ALL {
        mod_row = mod_row.push(pill_chip(
            modality.label(),
            None,
            None,
            state.capture.modality == modality,
            map_msg(FocusMessage::SelectModality(modality)),
            theme,
        ));
    }

    let note_input = text_input(
        "Resumo rápido do bloco (opcional, indexado na busca)...",
        &state.capture.note_capture,
    )
    .on_input({
        let map_msg = map_msg.clone();
        move |val| map_msg(FocusMessage::CaptureNoteChanged(val))
    })
    .padding(SPACE_2)
    .size(FONT_SIZE_MD)
    .style(move |_, status| theme.soft_input_style(status));

    let q_total = text_input("Questões", &state.capture.questions_total_input)
        .on_input({
            let map_msg = map_msg.clone();
            move |val| map_msg(FocusMessage::QuestionsTotalChanged(val))
        })
        .width(Length::Fixed(112.0))
        .padding(SPACE_2)
        .size(FONT_SIZE_BASE)
        .style(move |_, status| theme.soft_input_style(status));

    let q_right = text_input("Acertos", &state.capture.questions_right_input)
        .on_input({
            let map_msg = map_msg.clone();
            move |val| map_msg(FocusMessage::QuestionsRightChanged(val))
        })
        .width(Length::Fixed(112.0))
        .padding(SPACE_2)
        .size(FONT_SIZE_BASE)
        .style(move |_, status| theme.soft_input_style(status));

    let mut body = column![
        section_header(Icon::CheckCircle2, "Captura Rápida Pós-Sessão", theme),
        hairline_divider(theme),
        mod_row,
        note_input,
        soft_surface(
            row![
                text("Questões:")
                    .size(FONT_SIZE_BASE)
                    .color(theme.text_muted),
                q_total,
                text("Acertos:")
                    .size(FONT_SIZE_BASE)
                    .color(theme.text_muted),
                q_right,
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
            theme,
        ),
    ]
    .spacing(SPACE_3);

    if let Some(err) = &state.capture.error {
        body = body.push(status_badge(err, theme.danger, theme));
    }

    body = body.push(
        row![
            pill_chip(
                "Salvar sessão",
                None,
                Some(Icon::CheckCircle2),
                true,
                map_msg(FocusMessage::SavePostSession),
                theme,
            ),
            pill_chip(
                "Descartar",
                None,
                Some(Icon::X),
                false,
                map_msg(FocusMessage::DiscardPostSession),
                theme,
            ),
        ]
        .spacing(SPACE_2),
    );

    card(body, theme).width(Length::Fill).into()
}

struct FocusRingProgram {
    progress: f32,
    is_break: bool,
    is_idle: bool,
    theme: EstudyTheme,
}

fn draw_focus_dial_ticks(
    frame: &mut canvas::Frame,
    center: Point,
    dim: f32,
    radius: f32,
    stroke_w: f32,
    theme: EstudyTheme,
) {
    let tick_outer = radius + stroke_w * 0.5 + (dim * 0.07).clamp(5.0, 10.0);
    let build_ticks = |only_major: bool| {
        let tick_inner = if only_major {
            tick_outer - (dim * 0.04).clamp(4.0, 6.5)
        } else {
            tick_outer - (dim * 0.022).clamp(2.2, 4.0)
        };
        Path::new(|builder| {
            for step in 0..60 {
                let is_major = step % 5 == 0;
                if is_major != only_major {
                    continue;
                }
                #[allow(clippy::cast_precision_loss)]
                let angle = -FRAC_PI_2 + (step as f32 / 60.0) * std::f32::consts::TAU;
                builder.move_to(Point::new(
                    center.x + tick_inner * angle.cos(),
                    center.y + tick_inner * angle.sin(),
                ));
                builder.line_to(Point::new(
                    center.x + tick_outer * angle.cos(),
                    center.y + tick_outer * angle.sin(),
                ));
            }
        })
    };

    frame.stroke(
        &build_ticks(true),
        Stroke::default()
            .with_color(Color {
                a: 0.36,
                ..theme.text_muted
            })
            .with_width(1.4)
            .with_line_cap(LineCap::Round),
    );
    frame.stroke(
        &build_ticks(false),
        Stroke::default()
            .with_color(Color {
                a: 0.18,
                ..theme.text_muted
            })
            .with_width(0.85)
            .with_line_cap(LineCap::Round),
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FocusTicksKey {
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

#[derive(Default)]
struct FocusRingCanvasState {
    ticks_cache: canvas::Cache,
    ticks_key: Cell<Option<FocusTicksKey>>,
}

impl<Message> canvas::Program<Message> for FocusRingProgram {
    type State = FocusRingCanvasState;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let dim = bounds.width.min(bounds.height);
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let compact_dial = dim <= 116.0;
        let pad = if compact_dial {
            5.5
        } else {
            (dim * 0.12).clamp(10.0, 22.0)
        };
        let stroke_w = if compact_dial {
            5.5
        } else {
            (dim * 0.042).clamp(4.0, 9.0)
        };
        let radius = (dim * 0.5 - pad).max(12.0);

        let ticks_key = FocusTicksKey {
            preset: self.theme.preset,
            mode: self.theme.mode,
            width: bounds.width.round().max(0.0) as u32,
            height: bounds.height.round().max(0.0) as u32,
        };
        if state.ticks_key.get() != Some(ticks_key) {
            state.ticks_cache.clear();
            state.ticks_key.set(Some(ticks_key));
        }
        let base_geometry = state.ticks_cache.draw(renderer, bounds.size(), |frame| {
            if !compact_dial {
                draw_focus_dial_ticks(frame, center, dim, radius, stroke_w, self.theme);
            }
            let track = Path::circle(center, radius);
            frame.stroke(
                &track,
                Stroke::default()
                    .with_color(self.theme.surface_soft)
                    .with_width(stroke_w),
            );
        });

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let active_color = if self.is_break {
            self.theme.success
        } else {
            self.theme.accent
        };

        if self.is_idle {
            let track = Path::circle(center, radius);
            frame.stroke(
                &track,
                Stroke::default()
                    .with_color(Color {
                        a: 0.78,
                        ..active_color
                    })
                    .with_width(stroke_w),
            );
            return vec![base_geometry, frame.into_geometry()];
        }

        let clamped = self.progress.clamp(0.0, 1.0);
        if clamped > 0.001 {
            let start = iced::Radians(-FRAC_PI_2);
            let end_angle = -FRAC_PI_2 + clamped * std::f32::consts::TAU;
            let end = iced::Radians(end_angle);
            let arc = Path::new(|builder| {
                builder.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: start,
                    end_angle: end,
                });
            });

            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(Color {
                        a: 0.18,
                        ..active_color
                    })
                    .with_width(stroke_w * 1.75)
                    .with_line_cap(LineCap::Round),
            );
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(active_color)
                    .with_width(stroke_w)
                    .with_line_cap(LineCap::Round),
            );

            let tip = Point::new(
                center.x + radius * end_angle.cos(),
                center.y + radius * end_angle.sin(),
            );
            frame.fill(
                &Path::circle(tip, (stroke_w * 0.55).clamp(3.0, 5.5)),
                active_color,
            );
        }

        vec![base_geometry, frame.into_geometry()]
    }
}

/// Forma de onda acústica minimalista e calma representando a trilha DSP selecionada.
pub struct DspWaveformProgram {
    /// Trilha procedural ativa.
    pub track: DspTrack,
    /// Indica se o áudio está reproduzindo sem mudo.
    pub active: bool,
    /// Fator de volume (`0.0..=1.0`).
    pub volume_ratio: f32,
    /// Tema visual ativo.
    pub theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for DspWaveformProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let width = bounds.width.max(40.0);
        let height = bounds.height.max(12.0);
        let mid_y = height * 0.5;
        let amp = if self.track == DspTrack::Silence {
            1.2
        } else {
            (height * 0.36) * (0.45 + 0.55 * self.volume_ratio.clamp(0.0, 1.0))
        };

        let samples: u16 = 40;
        let step_x = width / f32::from(samples - 1);
        let wave_color = if self.active {
            self.theme.accent
        } else {
            Color {
                a: 0.55,
                ..self.theme.text_muted
            }
        };

        let base_line = Path::line(Point::new(0.0, mid_y), Point::new(width, mid_y));
        frame.stroke(
            &base_line,
            Stroke::default()
                .with_color(self.theme.border_subtle)
                .with_width(1.0),
        );

        let wave = Path::new(|builder| {
            for idx in 0..samples {
                let phase = f32::from(idx) / f32::from(samples - 1);
                let envelope = (phase * std::f32::consts::PI).sin();
                let shape = match self.track {
                    DspTrack::Silence => 0.0,
                    DspTrack::BrownRain => {
                        (phase * 14.0).sin() * 0.65 + (phase * 27.0).cos() * 0.35
                    }
                    DspTrack::PinkWind => {
                        (phase * 9.0).sin() * 0.7 + (phase * 21.0 + 0.7).sin() * 0.3
                    }
                    DspTrack::WarmDrone => (phase * 7.5).sin() * 0.85 + (phase * 15.0).sin() * 0.15,
                    DspTrack::BinauralAlpha => (phase * 26.0).sin(),
                };
                let pos_x = f32::from(idx) * step_x;
                let pos_y = mid_y + envelope * shape * amp;
                if idx == 0 {
                    builder.move_to(Point::new(pos_x, pos_y));
                } else {
                    builder.line_to(Point::new(pos_x, pos_y));
                }
            }
        });

        frame.stroke(
            &wave,
            Stroke::default()
                .with_color(wave_color)
                .with_width(if self.active { 1.75 } else { 1.25 })
                .with_line_cap(LineCap::Round),
        );

        vec![frame.into_geometry()]
    }
}
