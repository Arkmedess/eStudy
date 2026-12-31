//! Renderização do Pomodoro em `Canvas` com halo suave, Modo Foco em tela cheia, dock DSP e captura.

use estudy_domain::{DspTrack, FocusPhase};
use estudy_ui_kit::widgets::{
    card, color_dot, hairline_divider, icon_svg, illustrated_svg_themed, shaped_text, soft_surface,
    status_badge,
};
use estudy_ui_kit::{
    ClockFace, EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS,
    Icon, IllustratedIcon, SPACE_1, SPACE_2, SPACE_3, SPACE_4, view_clock,
};
use iced::widget::canvas::{self, Geometry, LineCap, Path, Stroke};
use iced::widget::{
    button, canvas as iced_canvas, column, container, pick_list, row, slider, stack, text,
    text_input,
};
use iced::{Alignment, Border, Color, Element, Length, Point, Rectangle, Renderer, Theme};

use super::dial::{PomodoroDial, dial_sweep, phase_color};
use super::state::{FocusMessage, FocusPresetChoice, FocusState};

pub(super) fn view_dial_canvas<'a, Message: 'a>(
    state: &'a FocusState,
    size: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    if theme.clock != ClockFace::Marks {
        let phase = state.timer.phase;
        let sweep = dial_sweep(phase, state.timer.progress_ratio());
        return view_clock(theme.clock, (sweep, phase_color(phase, theme)), size, theme);
    }
    iced_canvas(PomodoroDial {
        phase: state.timer.phase,
        progress: state.timer.progress_ratio(),
        theme,
    })
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .into()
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
            button(shaped_text(label, theme.fs(FONT_SIZE_XS), font, fg))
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
                .size(theme.fs(FONT_SIZE_XL))
                .font(FONT_SERIF_MEDIUM)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(
                subtitle,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted
            ),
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
        .size(theme.fs(FONT_SIZE_XS))
        .padding([3.0, 6.0])
        .width(Length::Fixed(42.0))
        .style(move |_, status| theme.soft_input_style(status));

    let break_input = text_input("5", &state.custom_break_input)
        .on_input(move |v| map_msg(FocusMessage::SetCustomBreakMinutes(v)))
        .font(FONT_MONO)
        .size(theme.fs(FONT_SIZE_XS))
        .padding([3.0, 6.0])
        .width(Length::Fixed(38.0))
        .style(move |_, status| theme.soft_input_style(status));

    soft_surface(
        row![
            shaped_text(
                "Duração personalizada:",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_muted,
            ),
            shaped_text("Foco", theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
            focus_input,
            shaped_text(
                "min · Pausa",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted
            ),
            break_input,
            shaped_text("min", theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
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
    let ring_canvas = view_dial_canvas(state, 78.0, theme);
    let theme = theme.within_clock();
    let label_color = phase_color(state.timer.phase, theme);

    let ring_center = container(
        column![
            shaped_text(
                clock_label.to_string(),
                theme.fs(17.0),
                FONT_MONO_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(phase_label, theme.fs(10.0), FONT_SANS_SEMIBOLD, label_color),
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
            theme.fs(FONT_SIZE_SM),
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
    .text_size(theme.fs(FONT_SIZE_XS))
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
            theme.fs(FONT_SIZE_XS),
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
                theme.fs(FONT_SIZE_SM),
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
                theme.fs(FONT_SIZE_XS),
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
            shaped_text(
                "Expandir",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_muted
            ),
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
                    theme.fs(FONT_SIZE_MD),
                    FONT_MONO_MEDIUM,
                    theme.text_primary,
                ),
                status_badge(phase_label, phase_color, theme),
                shaped_text(
                    cycle_text.to_string(),
                    theme.fs(FONT_SIZE_XS),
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
                    DspTrack::Rain => (phase * 14.0).sin() * 0.65 + (phase * 27.0).cos() * 0.35,
                    DspTrack::Wind => (phase * 9.0).sin() * 0.7 + (phase * 21.0 + 0.7).sin() * 0.3,
                    DspTrack::Sea => (phase * 7.5).sin() * 0.85 + (phase * 15.0).sin() * 0.15,
                    DspTrack::Fireplace => (phase * 12.0).sin() * 0.6 + (phase * 33.0).sin() * 0.4,
                    DspTrack::BrownNoise => (phase * 18.0).sin() * 0.6,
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
