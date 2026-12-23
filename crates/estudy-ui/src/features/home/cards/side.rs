//! Coluna lateral e rodapé: relógio, jardim, leitura e finanças.

use chrono::{Datelike, Timelike};
use estudy_domain::{DspTrack, FocusPhase, PomodoroPreset, PomodoroTimer};
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_TIMER, FONT_SIZE_XS, GardenLight, Icon,
    PetPlace, PetPose, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
    action_button, view_patio, view_pet, view_plant,
};
use iced::widget::{Row, Space, button, column, container, row, stack, tooltip};
use iced::{Alignment, Border, Element, Length};

use super::{BlockHead, HomeDeskEvent, block, icon_tile, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::focus::FocusMessage;
use crate::features::home::dial::view_dial;
use crate::features::home::layout::HomeBlock;
use crate::features::home::pet_perch::has_perch;
use crate::features::home::view::{HomeViewProps, home_width};
use crate::shared::plants::indoors;

/// Limites do mostrador: o menor ainda cabe na coluna em 1366px.
const DIAL_MIN: f32 = 248.0;
const DIAL_MAX: f32 = 296.0;
/// Altura da planta do miolo em relação ao mostrador.
const DIAL_PLANT: f32 = 0.31;
/// Altura do quintal e quantos canteiros ele tem.
const PATIO: f32 = 190.0;
const PATIO_BEDS: usize = 6;
const MASCOT: f32 = 64.0;
/// Espessura dos trechos da meta.
const SEGMENT: f32 = 8.0;
/// Trechos desenhados, mesmo com metas maiores.
const MAX_SEGMENTS: u32 = 12;
const STAT_TILE: f32 = 32.0;
/// Mostrador proporcional à coluna lateral.
fn dial_size(content_width: f32) -> f32 {
    // A coluna lateral é cerca de um quarto da grade; descontam-se os respiros do cartão.
    (home_width(content_width) / 4.0 - SPACE_4 * 2.0).clamp(DIAL_MIN, DIAL_MAX)
}

pub(in crate::features::home) fn view_clock<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let timer = &props.focus.timer;
    let remaining = timer.remaining_seconds();
    let running = timer.phase == FocusPhase::Focusing;
    let progress = if timer.phase == FocusPhase::Idle {
        0.0
    } else {
        timer.progress_ratio()
    };
    let target = props
        .focus
        .active_target_title
        .as_deref()
        .unwrap_or("Foco livre");

    let dial = dial_size(props.content_width);
    let center = column![
        view_plant(
            indoors(theme),
            (props.focus.seed, props.focus.plant_stage()),
            None,
            dial * DIAL_PLANT,
        ),
        shaped_text(
            format!("{:02}:{:02}", remaining / 60, remaining % 60),
            theme.fs(FONT_SIZE_TIMER),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        shaped_text(
            truncate_card_label(target, 22),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .align_x(Alignment::Center);
    let clock = stack![
        view_dial(progress, running, dial, theme),
        container(center)
            .center_x(Length::Fixed(dial))
            .center_y(Length::Fixed(dial)),
    ];
    let face = button(clock)
        .on_press(HomeDeskEvent::OpenFocusFullscreen)
        .padding(0)
        .style(|_, _| button::Style::default());

    let body = column![
        face,
        clock_controls(timer, theme),
        clock_chips(props, theme)
    ]
    .spacing(SPACE_2)
    .align_x(Alignment::Center)
    .width(Length::Fill);

    block(
        BlockHead {
            kind: HomeBlock::Clock,
            icon: Icon::Timer,
            category: CategoryColor::Terracotta,
            title: "Pomodoro".to_string(),
        },
        body,
        props.prefs.editing,
        Length::Shrink,
        theme,
    )
}

fn clock_controls<'a>(timer: &PomodoroTimer, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let focus = HomeDeskEvent::Focus;
    let (label, icon, message) = match timer.phase {
        FocusPhase::Idle => ("Iniciar", Icon::Play, focus(FocusMessage::Start)),
        FocusPhase::Focusing => ("Pausar", Icon::Pause, focus(FocusMessage::Pause)),
        FocusPhase::Paused => ("Retomar", Icon::Play, focus(FocusMessage::Resume)),
        FocusPhase::ShortBreak => ("Pular", Icon::SkipForward, focus(FocusMessage::SkipPhase)),
        FocusPhase::Completed => ("Registrar", Icon::Check, HomeDeskEvent::OpenFocusFullscreen),
    };
    let started = timer.phase != FocusPhase::Idle;
    row![
        round_button(
            Icon::RotateCcw,
            "Zerar",
            started.then(|| focus(FocusMessage::Reset)),
            theme
        ),
        action_button(label, Some(icon), ActionKind::Primary, message, theme),
        round_button(
            Icon::SkipForward,
            "Pular etapa",
            started.then(|| focus(FocusMessage::SkipPhase)),
            theme
        ),
    ]
    .spacing(SPACE_4)
    .align_y(Alignment::Center)
    .into()
}

/// Botão redondo só com ícone; o nome aparece na dica.
fn round_button<'a>(
    icon: Icon,
    name: &'static str,
    message: Option<HomeDeskEvent>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let ink = if message.is_some() {
        theme.text_primary
    } else {
        theme.text_muted
    };
    let face = button(icon_svg(icon, 16.0, ink))
        .on_press_maybe(message)
        .padding(SPACE_3)
        .style(move |_, status| pill_style(theme, false, status));
    tooltip(
        face,
        shaped_text(name, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        tooltip::Position::Bottom,
    )
    .into()
}

/// Durações (só antes de começar) e o som de foco escolhido.
fn clock_chips<'a>(props: &HomeViewProps<'a>, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let timer = &props.focus.timer;
    let idle = timer.phase == FocusPhase::Idle;
    let mut chips = row![].spacing(SPACE_2);
    for preset in [PomodoroPreset::Classic25_5, PomodoroPreset::Deep50_10] {
        chips = chips.push(chip(
            preset.label().to_string(),
            timer.preset == preset,
            idle.then_some(HomeDeskEvent::Focus(FocusMessage::SelectPreset(preset))),
            theme,
        ));
    }
    // Só a primeira palavra ("Chuva", "Vento"): o nome inteiro quebra a pílula em telas menores.
    let sound = match props.focus.dsp_track {
        DspTrack::Silence => "Sons",
        track => track.label().split(' ').next().unwrap_or("Sons"),
    };
    chips
        .push(chip(
            format!("♪ {sound}"),
            false,
            Some(HomeDeskEvent::OpenFocusFullscreen),
            theme,
        ))
        .into()
}

fn chip<'a>(
    label: String,
    selected: bool,
    message: Option<HomeDeskEvent>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let ink = if selected {
        theme.card
    } else {
        theme.text_primary
    };
    button(shaped_text(label, theme.fs(FONT_SIZE_SM), FONT_SANS, ink))
        .on_press_maybe(message)
        .padding([SPACE_2, SPACE_3])
        .style(move |_, status| pill_style(theme, selected, status))
        .into()
}

fn pill_style(theme: EstudyTheme, selected: bool, status: button::Status) -> button::Style {
    let rest = if selected {
        theme.accent
    } else {
        theme.surface_soft
    };
    let (fill, ring) = match status {
        button::Status::Hovered => (rest, 1.5),
        button::Status::Pressed if !selected => (theme.accent_subtle, 1.5),
        _ => (rest, 0.0),
    };
    button::Style {
        background: Some(fill.into()),
        border: Border {
            color: theme.accent,
            width: ring,
            radius: RADIUS_PILL.into(),
        },
        ..button::Style::default()
    }
}

pub(in crate::features::home) fn view_garden<'a>(
    props: &HomeViewProps<'a>,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let now = props.now_utc;
    let plants = props.garden.patio(now.date_naive(), PATIO_BEDS);
    let looks = plants.iter().map(|b| (b.species, b.stage())).collect();
    let light = GardenLight::at(now.hour(), now.month(), theme.mode);
    // Com altura do cartão definida, a cena cede espaço aos números do dia.
    let patio = if height == Length::Shrink {
        Length::Fixed(PATIO)
    } else {
        Length::Fill
    };
    let mut scene = stack![view_patio(light, looks, theme.card)].height(patio);
    // Um pet por tela: aqui só quando ele não está na faixa do topo.
    let pet = theme
        .companion
        .at(PetPlace::Home)
        .filter(|_| !has_perch(props, theme));
    if let Some(look) = pet {
        scene = scene.push(
            container(view_pet(look, PetPose::Sit, MASCOT))
                .padding(SPACE_2)
                .align_bottom(Length::Fill),
        );
    }
    let open = button(scene)
        .on_press(HomeDeskEvent::Navigate(AppRoute::GardenAndPets))
        .padding(0)
        .style(|_, _| button::Style::default());
    let cycles = props.focus.completed_cycles_today;
    let body = column![open, garden_stats(props, cycles, theme)]
        .spacing(SPACE_3)
        .width(Length::Fill);

    block(
        BlockHead {
            kind: HomeBlock::Garden,
            icon: Icon::Sprout,
            category: CategoryColor::Moss,
            title: "Jardim".to_string(),
        },
        body,
        props.prefs.editing,
        height,
        theme,
    )
}

/// Números reais do dia: ciclos da meta e minutos em foco.
fn garden_stats<'a>(
    props: &HomeViewProps<'a>,
    cycles: u32,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let goal = props.focus.daily_cycles_goal.max(1);
    let minutes = format!("{} min", props.focus.today_focused_minutes);
    column![
        row![
            stat(
                (Icon::Sprout, CategoryColor::Sage),
                format!("{cycles}/{goal}"),
                "ciclos hoje",
                theme
            ),
            stat(
                (Icon::Timer, CategoryColor::Slate),
                minutes,
                "em foco",
                theme
            ),
        ]
        .spacing(SPACE_2),
        goal_segments(cycles, goal.min(MAX_SEGMENTS), theme),
    ]
    .spacing(SPACE_2)
    .into()
}

/// Um trecho por ciclo da meta; os cumpridos ganham a cor das folhas.
fn goal_segments<'a>(done: u32, goal: u32, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let mut line = Row::new().spacing(SPACE_1);
    for index in 0..goal {
        let color = if index < done {
            theme.vivid()
        } else {
            theme.surface_soft
        };
        line = line.push(
            container(Space::new().width(Length::Fill).height(SEGMENT)).style(move |_| {
                container::Style {
                    background: Some(color.into()),
                    border: Border {
                        radius: RADIUS_PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
        );
    }
    line.into()
}

fn stat<'a>(
    (icon, category): (Icon, CategoryColor),
    value: String,
    label: &'static str,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let text = column![
        shaped_text(
            value,
            theme.fs(FONT_SIZE_LG),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
    ];
    container(
        row![icon_tile(icon, category, STAT_TILE, theme), text]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
    )
    .padding(SPACE_2)
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(theme.surface_soft.into()),
        border: Border {
            radius: RADIUS_CONTROL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// Etiqueta do que o módulo de finanças vai trazer.
fn soon<'a>(
    label: &'static str,
    category: CategoryColor,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    container(shaped_text(
        label,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        category.solid(theme),
    ))
    .padding([SPACE_1, SPACE_3])
    .style(move |_| container::Style {
        background: Some(category.chip(theme).into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// O módulo de finanças ainda não existe; o bloco não mostra valores inventados.
pub(in crate::features::home) fn view_finance<'a>(
    props: &HomeViewProps<'a>,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let body = column![
        shaped_text(
            "Nenhum lançamento ainda",
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        shaped_text(
            "Gastos, contas a pagar e metas chegam com o módulo de finanças.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ),
        Space::new().height(Length::Fixed(SPACE_1)),
        row![
            soon("Gastos", CategoryColor::Coral, theme),
            soon("Contas", CategoryColor::Slate, theme),
            soon("Metas", CategoryColor::Sage, theme),
        ]
        .spacing(SPACE_2),
    ]
    .spacing(SPACE_2);
    block(
        BlockHead {
            kind: HomeBlock::Finance,
            icon: Icon::TrendingUp,
            category: CategoryColor::Ochre,
            title: "Finanças".to_string(),
        },
        body,
        props.prefs.editing,
        height,
        theme,
    )
}
