//! Renderização do Pomodoro em `Canvas` com halo suave, Modo Foco em tela cheia, dock DSP e captura.

use std::f32::consts::FRAC_PI_2;

use estudy_domain::{DspTrack, FocusModality, FocusPhase, PomodoroPreset};
use estudy_ui_kit::widgets::{
    banner_toast, card, hairline_divider, icon_svg, illustrated_svg_themed, kbd_hint, pill_chip,
    section_header, segmented_switch, soft_surface, status_badge,
};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SIZE_BASE, FONT_SIZE_HERO_TIMER, FONT_SIZE_MD, FONT_SIZE_SM, Icon,
    IllustratedIcon, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_6,
};
use iced::widget::canvas::{self, Geometry, LineCap, Path, Stroke};
use iced::widget::{
    button, canvas as iced_canvas, column, container, row, slider, stack, text, text_input,
};
use iced::{Alignment, Color, Element, Length, Point, Rectangle, Renderer, Theme};

use super::state::{FocusMessage, FocusState};

/// Renderiza o card Pomodoro estilo Estuddy, alternando entre modo comprimido e expandido.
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
    let cycle_text = format!("CICLO {cycle_num} DE {cycle_goal}");

    let (play_icon, play_msg) = match state.timer.phase {
        FocusPhase::Focusing => (Icon::Pause, FocusMessage::Pause),
        FocusPhase::Paused => (Icon::Play, FocusMessage::Resume),
        _ => (Icon::Play, FocusMessage::Start),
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

    let header = view_pomodoro_expanded_header(state, toggle_msg, theme, map_msg.clone());
    let body = view_pomodoro_expanded_body(
        state,
        &clock_label,
        &cycle_text,
        play_icon,
        play_msg,
        theme,
        map_msg,
    );

    card(
        column![header, hairline_divider(theme), body]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .padding(SPACE_4)
    .width(Length::Fill)
    .into()
}

fn view_pomodoro_expanded_header<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    toggle_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let focus_input = text_input("25", &state.custom_focus_input)
        .on_input({
            let map = map_msg.clone();
            move |v| map(FocusMessage::SetCustomFocusMinutes(v))
        })
        .font(FONT_MONO)
        .size(FONT_SIZE_SM)
        .padding([3.0, 6.0])
        .width(Length::Fixed(40.0))
        .style(move |_, status| theme.soft_input_style(status));

    let break_input = text_input("5", &state.custom_break_input)
        .on_input({
            let map = map_msg.clone();
            move |v| map(FocusMessage::SetCustomBreakMinutes(v))
        })
        .font(FONT_MONO)
        .size(FONT_SIZE_SM)
        .padding([3.0, 6.0])
        .width(Length::Fixed(36.0))
        .style(move |_, status| theme.soft_input_style(status));

    let focus_box = soft_surface(
        row![
            text("Foco:").size(FONT_SIZE_SM).color(theme.text_muted),
            focus_input,
            text("m").size(FONT_SIZE_SM).color(theme.text_muted),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center),
        theme,
    )
    .padding([3.0, SPACE_2]);

    let break_box = soft_surface(
        row![
            text("Pausa:").size(FONT_SIZE_SM).color(theme.text_muted),
            break_input,
            text("m").size(FONT_SIZE_SM).color(theme.text_muted),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center),
        theme,
    )
    .padding([3.0, SPACE_2]);

    let fullscreen_btn = button(icon_svg(Icon::ArrowUpRight, 14.0, theme.text_muted))
        .on_press(map_msg(FocusMessage::EnterFullscreen))
        .padding([5.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let collapse_btn = button(
        row![
            icon_svg(Icon::ChevronUp, 14.0, theme.text_muted),
            text("Comprimir").size(FONT_SIZE_SM).color(theme.text_muted),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(toggle_msg))
    .padding([5.0, SPACE_2])
    .style(move |_, status| theme.subtle_button_style(status));

    row![
        row![
            icon_svg(Icon::Timer, 16.0, theme.accent),
            column![
                text("POMODORO")
                    .size(FONT_SIZE_BASE)
                    .color(theme.text_primary),
                text("Sessão de foco e intervalo")
                    .size(FONT_SIZE_SM)
                    .color(theme.text_muted),
            ]
            .spacing(1.0),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        focus_box,
        break_box,
        fullscreen_btn,
        collapse_btn,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_pomodoro_expanded_body<'a, Message: Clone + 'a>(
    state: &'a FocusState,
    clock_label: &str,
    cycle_text: &str,
    play_icon: Icon,
    play_msg: FocusMessage,
    theme: EstudyTheme,
    map_msg: impl Fn(FocusMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let cycle_goal = state.daily_cycles_goal.max(1);
    let ring_canvas = iced_canvas(FocusRingProgram {
        progress: state.timer.progress_ratio(),
        is_break: state.timer.phase == FocusPhase::ShortBreak,
        theme,
    })
    .width(Length::Fixed(164.0))
    .height(Length::Fixed(164.0));

    let ring_center = container(
        column![
            text(clock_label.to_string())
                .font(FONT_MONO)
                .size(30.0)
                .color(theme.text_primary),
            text(cycle_text.to_string())
                .font(FONT_MONO)
                .size(11.0)
                .color(theme.accent),
        ]
        .spacing(2.0)
        .align_x(Alignment::Center),
    )
    .width(Length::Fixed(164.0))
    .height(Length::Fixed(164.0))
    .center_x(Length::Fixed(164.0))
    .center_y(Length::Fixed(164.0));

    let ring_stack = stack![ring_canvas, ring_center];
    let daily_goal_row = row![
        text("Meta Diária:")
            .size(FONT_SIZE_SM)
            .color(theme.text_muted),
        text(format!(
            "{}/{} ciclos",
            state.completed_cycles_today, cycle_goal
        ))
        .size(FONT_SIZE_SM)
        .color(theme.accent),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let left_ring_col = column![ring_stack, daily_goal_row]
        .spacing(SPACE_2)
        .align_x(Alignment::Center);

    let reset_btn = button(icon_svg(Icon::RotateCcw, 16.0, theme.text_primary))
        .on_press(map_msg(FocusMessage::Reset))
        .padding([10.0, 12.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let skip_btn = button(icon_svg(Icon::SkipForward, 16.0, theme.text_primary))
        .on_press(map_msg(FocusMessage::SkipPhase))
        .padding([10.0, 12.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let play_btn = button(icon_svg(play_icon, 16.0, theme.on_accent))
        .on_press(map_msg(play_msg))
        .padding([10.0, 14.0])
        .style(move |_, status| theme.primary_button_style(status));

    let controls_col = column![
        text("CONTROLE DE REPRODUÇÃO")
            .size(FONT_SIZE_SM)
            .color(theme.text_muted),
        row![reset_btn, skip_btn, play_btn]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
    ]
    .spacing(SPACE_2)
    .align_x(Alignment::Start);

    row![
        left_ring_col,
        container(controls_col)
            .width(Length::Fill)
            .center_x(Length::Fill),
    ]
    .spacing(SPACE_6)
    .align_y(Alignment::Center)
    .width(Length::Fill)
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
        .padding([4.0, 8.0])
        .style(move |_, status| theme.primary_button_style(status));

    let expand_btn = button(
        row![
            icon_svg(Icon::ChevronDown, 13.0, theme.text_muted),
            text("Expandir").size(FONT_SIZE_SM).color(theme.text_muted),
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
                text(clock_label.to_string())
                    .font(FONT_MONO)
                    .size(FONT_SIZE_MD)
                    .color(theme.text_primary),
                status_badge(phase_label, phase_color, theme),
                text(cycle_text.to_string())
                    .font(FONT_MONO)
                    .size(FONT_SIZE_SM)
                    .color(theme.text_muted),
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
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for FocusRingProgram {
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
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let radius = (bounds.width.min(bounds.height) * 0.5) - 18.0;

        let track = Path::circle(center, radius);
        frame.stroke(
            &track,
            Stroke::default()
                .with_color(self.theme.surface_soft)
                .with_width(10.0),
        );

        let ticks = Path::new(|builder| {
            for step in 0..24 {
                #[allow(clippy::cast_precision_loss)]
                let angle = -FRAC_PI_2 + (step as f32 / 24.0) * std::f32::consts::TAU;
                let inner_r = radius - 13.0;
                let outer_r = radius - 9.0;
                builder.move_to(Point::new(
                    center.x + inner_r * angle.cos(),
                    center.y + inner_r * angle.sin(),
                ));
                builder.line_to(Point::new(
                    center.x + outer_r * angle.cos(),
                    center.y + outer_r * angle.sin(),
                ));
            }
        });
        frame.stroke(
            &ticks,
            Stroke::default()
                .with_color(Color {
                    a: 0.35,
                    ..self.theme.border_subtle
                })
                .with_width(1.2),
        );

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
            let active_color = if self.is_break {
                self.theme.success
            } else {
                self.theme.accent
            };

            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(Color {
                        a: 0.18,
                        ..active_color
                    })
                    .with_width(18.0)
                    .with_line_cap(LineCap::Round),
            );
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(active_color)
                    .with_width(10.0)
                    .with_line_cap(LineCap::Round),
            );

            let tip = Point::new(
                center.x + radius * end_angle.cos(),
                center.y + radius * end_angle.sin(),
            );
            frame.fill(&Path::circle(tip, 5.5), active_color);
        }

        vec![frame.into_geometry()]
    }
}
