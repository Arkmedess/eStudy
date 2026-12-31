//! Tela de Foco: o relógio no centro, o que fazer de um lado e o dia do outro.
//!
//! Com o bloco correndo ficam só o relógio e o nome da tarefa.

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{DspTrack, EntityId, FocusModality, FocusPhase, PomodoroPreset};
use estudy_ui_kit::widgets::{
    banner_toast, card, hairline_divider, icon_svg, kbd_hint, pill_chip, section_header,
    segmented_switch, shaped_text, soft_pill_chip, status_badge,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, INSET_BLOCK, INSET_CHIP, Icon,
    PetPlace, PetPose, RADIUS_CHIP, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, view_garnish,
    view_pet, view_plant,
};
use iced::widget::{
    button, checkbox, column, container, row, slider, space, stack, text, text_input,
};
use iced::{Alignment, Border, Element, Length, Size};

use super::dial::{focus_dial_size, phase_color};
use super::state::{FREE_BLOCK, FocusMessage, FocusState};
use super::view::view_dial_canvas;
use crate::shared::cards::{filled, tile_heading};
use crate::shared::page::{page_frame, page_title, thin_scroll};
use crate::shared::plants::indoors;

const PRESETS: [(PomodoroPreset, &str); 3] = [
    (PomodoroPreset::Classic25_5, "25 / 5"),
    (PomodoroPreset::Deep50_10, "50 / 10"),
    (PomodoroPreset::Sprint15_3, "15 / 3"),
];
const WEEK: [&str; 7] = ["S", "T", "Q", "Q", "S", "S", "D"];
const BARS: f32 = 62.0;
/// A partir daqui cabem as duas colunas ao lado do relógio.
const COLUMNS_FROM: f32 = 1020.0;

/// O que pode virar o próximo bloco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextUp {
    /// Tarefa aberta.
    Task(EntityId),
    /// Matéria com revisão para hoje.
    Subject(EntityId),
    /// Livro em leitura.
    Book(EntityId),
}

/// Sugestão da lista `A seguir`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextItem {
    /// O que começa ao tocar em `Focar`.
    pub target: NextUp,
    /// Nome.
    pub title: String,
    /// Projeto, revisão ou página.
    pub detail: String,
}

/// A tarefa do bloco atual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NowItem {
    /// Nome.
    pub title: String,
    /// Projeto e blocos feitos.
    pub detail: String,
    /// Passos: identificador, texto e se está feito.
    pub steps: Vec<(EntityId, String, bool)>,
}

/// O que a tela mostra além do relógio, montado pelo app.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusDesk {
    /// Alvo atual; `None` em bloco livre.
    pub now: Option<NowItem>,
    /// Sugestões.
    pub next: Vec<NextItem>,
    /// Data de hoje.
    pub today: NaiveDate,
    /// Espaço da tela.
    pub area: Size,
}

/// Ações da tela de Foco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusDeskEvent {
    /// Ação do cronômetro ou do som.
    Focus(FocusMessage),
    /// Começa um bloco com a sugestão.
    Begin(NextUp),
    /// Marca ou desmarca um passo da tarefa atual.
    ToggleStep(EntityId),
    /// Solta a tarefa: o bloco fica livre.
    Release,
}

type View<'a> = Element<'a, FocusDeskEvent>;

/// Renderiza a tela de Foco.
#[must_use]
pub fn view_focus_mode<'a>(
    state: &'a FocusState,
    desk: &FocusDesk,
    theme: EstudyTheme,
) -> View<'a> {
    let running = state.needs_ticker();
    let page = if running {
        container(center(state, desk, theme)).center(Length::Fill)
    } else if desk.area.width >= COLUMNS_FROM {
        let side = if desk.area.width >= 1600.0 {
            380.0
        } else {
            300.0
        };
        let column_of = |content: View<'a>| {
            container(thin_scroll(content, theme)).width(Length::Fixed(side + SPACE_3))
        };
        container(
            row![
                column_of(left(state, desk, theme)),
                container(center(state, desk, theme)).center(Length::Fill),
                column_of(right(state, desk, theme)),
            ]
            .spacing(SPACE_3),
        )
    } else {
        container(thin_scroll(
            column![
                container(center(state, desk, theme)).center_x(Length::Fill),
                left(state, desk, theme),
                right(state, desk, theme),
            ]
            .spacing(SPACE_3),
            theme,
        ))
    };
    // A tela cobre a barra do topo: esse respiro deixa livres os botões da janela.
    let framed = container(page_frame(header(state, running, theme), page))
        .padding(iced::Padding::ZERO.top(44.0));
    container(framed)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(theme.bg.into()),
            text_color: Some(theme.text_primary),
            ..container::Style::default()
        })
        .into()
}

fn header<'a>(state: &FocusState, running: bool, theme: EstudyTheme) -> View<'a> {
    let exit = button(
        row![
            shaped_text(
                "Sair do foco",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ),
            kbd_hint("Esc", theme),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(FocusDeskEvent::Focus(FocusMessage::ExitFullscreen))
    .padding([SPACE_1, SPACE_3])
    .style(move |_, status| theme.pill_button_style(false, status));

    let mut line = page_title(Icon::Timer, CategoryColor::Coral, "Foco", theme);
    if !running {
        line = line.push(segmented_switch(
            &PRESETS,
            state.timer.preset,
            |preset| FocusDeskEvent::Focus(FocusMessage::SelectPreset(preset)),
            theme,
        ));
    }
    line.push(space().width(Length::Fill)).push(exit).into()
}

fn center<'a>(state: &'a FocusState, desk: &FocusDesk, theme: EstudyTheme) -> View<'a> {
    let running = state.needs_ticker();
    let height = desk.area.height;
    let dial = if state.capture.open {
        focus_dial_size(height, false) * if height < 860.0 { 0.64 } else { 0.7 }
    } else if desk.area.width < COLUMNS_FROM {
        focus_dial_size(height, running).min(360.0)
    } else {
        focus_dial_size(height, running)
    };
    let mut items = column![].spacing(SPACE_4).align_x(Alignment::Center);
    if running && let Some(now) = &desk.now {
        items = items.push(shaped_text(
            now.title.clone(),
            theme.title_size(FONT_SIZE_XL),
            theme.title_font(),
            theme.text_primary,
        ));
    }
    items = items
        .push(clock_with_pet(state, dial, desk.area.width, theme))
        .push(view_timer_controls(state, theme).map(FocusDeskEvent::Focus));
    if let Some(notice) = &state.notice {
        items = items.push(
            container(banner_toast(Icon::CheckCircle2, notice, None, theme)).max_width(460.0),
        );
    }
    if state.capture.open {
        items = items.push(
            container(view_post_session_capture(state, theme).map(FocusDeskEvent::Focus))
                .max_width(600.0),
        );
    }
    items.into()
}

/// O relógio no centro e o pet ao lado; do outro lado, o mesmo espaço vazio.
fn clock_with_pet(state: &FocusState, dial: f32, width: f32, theme: EstudyTheme) -> View<'_> {
    let clock = clock_face(state, dial, theme);
    let Some(look) = theme
        .companion
        .at(PetPlace::Focus)
        .filter(|_| width >= COLUMNS_FROM && !state.capture.open)
    else {
        return clock;
    };
    let pose = match state.timer.phase {
        FocusPhase::Focusing => PetPose::Nap,
        FocusPhase::Completed => PetPose::Cheer,
        FocusPhase::ShortBreak => PetPose::Yawn,
        FocusPhase::Idle | FocusPhase::Paused => PetPose::Look,
    };
    let size = (dial * 0.3).clamp(96.0, 150.0);
    row![
        space().width(Length::Fixed(size)),
        clock,
        view_pet(look, pose, size),
    ]
    .spacing(SPACE_4)
    .align_y(Alignment::End)
    .into()
}

/// Altura da planta em relação ao mostrador.
const PLANT: f32 = 0.32;

fn clock_face(state: &FocusState, dial: f32, theme: EstudyTheme) -> View<'_> {
    let canvas = view_dial_canvas(state, dial, theme);
    let theme = theme.within_clock();
    let remaining = state.timer.remaining_seconds();
    let label = match state.timer.phase {
        FocusPhase::Idle => "Pronto para focar",
        FocusPhase::Focusing => "Focando",
        FocusPhase::Paused => "Pausado",
        FocusPhase::ShortBreak => "Pausa curta",
        FocusPhase::Completed if remaining > 0 => "Bloco interrompido",
        FocusPhase::Completed => "Bloco concluído",
    };
    let core = dial * theme.clock_core();
    let size = core * 0.17;
    // A serifa não tem algarismos da mesma largura: cada um ganha a sua casa.
    let mut digits = row![].align_y(Alignment::Center);
    for glyph in format!("{:02}:{:02}", remaining / 60, remaining % 60).chars() {
        let width = if glyph == ':' { 0.28 } else { 0.54 };
        digits = digits.push(
            container(
                text(glyph.to_string())
                    .size(size * theme.title_ratio())
                    .font(theme.title_font())
                    .color(theme.text_primary),
            )
            .center_x(Length::Fixed(size * width)),
        );
    }
    let ink = if state.timer.phase == FocusPhase::Idle {
        theme.text_muted
    } else {
        phase_color(state.timer.phase, theme)
    };
    let growing = format!(
        "{} · {}",
        state.seed.label(),
        state.plant_stage().label().to_lowercase()
    );
    let label = if state.timer.phase == FocusPhase::Focusing {
        growing
    } else {
        label.to_string()
    };
    let plant = view_plant(
        indoors(theme),
        (state.seed, state.plant_stage()),
        None,
        core * PLANT,
    );
    let face = container(
        column![
            plant,
            digits,
            shaped_text(label, theme.fs(FONT_SIZE_BASE), FONT_SANS_MEDIUM, ink)
        ]
        .spacing(SPACE_1)
        .align_x(Alignment::Center),
    )
    .center_x(Length::Fixed(dial))
    .center_y(Length::Fixed(dial));
    stack![canvas, face]
        .width(Length::Fixed(dial))
        .height(Length::Fixed(dial))
        .into()
}

/// Cartão lateral com título e ação opcional.
fn panel<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    action: Option<View<'a>>,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut head = row![tile_heading(icon, category, title, None, theme)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    head = head.push(action.unwrap_or_else(|| view_garnish(theme)));
    card(column![head, body.into()].spacing(SPACE_3), theme)
        .padding([INSET_BLOCK, SPACE_5])
        .width(Length::Fill)
        .into()
}

fn small_pill<'a>(label: &'static str, event: FocusDeskEvent, theme: EstudyTheme) -> View<'a> {
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_MEDIUM,
        theme.text_primary,
    ))
    .on_press(event)
    .padding([SPACE_1, SPACE_3])
    .style(move |_, status| theme.pill_button_style(false, status))
    .into()
}

fn muted<'a>(content: String, theme: EstudyTheme) -> View<'a> {
    shaped_text(content, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted).into()
}

fn left<'a>(state: &FocusState, desk: &FocusDesk, theme: EstudyTheme) -> View<'a> {
    let mut cards = column![now_card(state, desk.now.as_ref(), theme)].spacing(SPACE_3);
    if !desk.next.is_empty() {
        cards = cards.push(next_card(&desk.next, theme));
    }
    cards.into()
}

fn now_card<'a>(state: &FocusState, now: Option<&NowItem>, theme: EstudyTheme) -> View<'a> {
    let heading = (Icon::CheckSquare, CategoryColor::Terracotta, "Agora");
    let Some(now) = now else {
        let hint = "Comece sem tarefa ou escolha algo em A seguir.";
        return panel(
            heading,
            None,
            column![
                shaped_text(
                    FREE_BLOCK,
                    theme.title_size(FONT_SIZE_XL),
                    theme.title_font(),
                    theme.text_primary,
                ),
                muted(hint.to_string(), theme),
            ]
            .spacing(SPACE_1),
            theme,
        );
    };
    let mut body = column![shaped_text(
        now.title.clone(),
        theme.title_size(FONT_SIZE_XL),
        theme.title_font(),
        theme.text_primary,
    )]
    .spacing(SPACE_1);
    if !now.detail.is_empty() {
        body = body.push(muted(now.detail.clone(), theme));
    }
    for (id, title, done) in &now.steps {
        body = body.push(step(*id, title, *done, theme));
    }
    let release = (state.timer.phase == FocusPhase::Idle)
        .then(|| small_pill("Soltar", FocusDeskEvent::Release, theme));
    panel(heading, release, body, theme)
}

fn step<'a>(id: EntityId, title: &str, done: bool, theme: EstudyTheme) -> View<'a> {
    let dot = container(if done {
        icon_svg(Icon::Check, 11.0, theme.on_accent)
    } else {
        space().into()
    })
    .center_x(Length::Fixed(18.0))
    .center_y(Length::Fixed(18.0))
    .style(move |_| container::Style {
        background: done.then(|| theme.accent.into()),
        border: Border {
            color: if done { theme.accent } else { theme.text_muted },
            width: 1.2,
            radius: 9.0.into(),
        },
        ..container::Style::default()
    });
    let ink = if done {
        theme.text_muted
    } else {
        theme.text_primary
    };
    button(
        row![
            dot,
            shaped_text(title.to_string(), theme.fs(FONT_SIZE_BASE), FONT_SANS, ink)
                .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(FocusDeskEvent::ToggleStep(id))
    .padding([SPACE_1, 0.0])
    .width(Length::Fill)
    .style(move |_, status| theme.subtle_button_style(status))
    .into()
}

fn next_card<'a>(items: &[NextItem], theme: EstudyTheme) -> View<'a> {
    let mut list = column![].spacing(SPACE_2);
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            list = list.push(hairline_divider(theme));
        }
        list = list.push(
            row![
                column![
                    shaped_text(
                        item.title.clone(),
                        theme.fs(FONT_SIZE_BASE),
                        FONT_SANS_MEDIUM,
                        theme.text_primary,
                    ),
                    muted(item.detail.clone(), theme),
                ]
                .width(Length::Fill),
                small_pill("Focar", FocusDeskEvent::Begin(item.target), theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    panel(
        (Icon::ArrowUpRight, CategoryColor::Slate, "A seguir"),
        None,
        list,
        theme,
    )
}

fn right<'a>(state: &FocusState, desk: &FocusDesk, theme: EstudyTheme) -> View<'a> {
    column![
        today_card(state, desk, theme),
        sound_card(state, theme),
        week_card(state, desk.today, theme),
    ]
    .spacing(SPACE_3)
    .into()
}

fn today_card<'a>(state: &FocusState, desk: &FocusDesk, theme: EstudyTheme) -> View<'a> {
    let done = state.completed_cycles_today;
    let goal = state.daily_cycles_goal.max(1);
    let mut blocks = row![].spacing(SPACE_1);
    for index in 0..goal {
        let paint = if index < done {
            theme.accent
        } else {
            theme.surface_soft
        };
        blocks = blocks.push(
            container(space())
                .width(Length::Fill)
                .height(Length::Fixed(8.0))
                .style(move |_| filled(paint, 4.0)),
        );
    }
    let minutes = state.today_focused_minutes;
    let mut body = column![
        blocks,
        muted(
            format!("{done} de {goal} blocos · {}", duration(minutes)),
            theme
        ),
    ]
    .spacing(SPACE_2);
    let shown = if desk.area.height >= 1000.0 { 6 } else { 3 };
    let today = state
        .log
        .iter()
        .filter(|entry| entry.started_at.date_naive() == desk.today);
    let count = today.clone().count();
    for entry in today.skip(count.saturating_sub(shown)) {
        body = body.push(hairline_divider(theme)).push(
            row![
                shaped_text(
                    entry.started_at.format("%H:%M").to_string(),
                    theme.fs(FONT_SIZE_XS),
                    FONT_MONO,
                    theme.text_muted,
                ),
                shaped_text(
                    entry.title.clone(),
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS,
                    theme.text_primary,
                )
                .width(Length::Fill),
                muted(duration(entry.minutes), theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    panel(
        (Icon::Target, CategoryColor::Sage, "Hoje"),
        None,
        body,
        theme,
    )
}

fn sound_card<'a>(state: &FocusState, theme: EstudyTheme) -> View<'a> {
    let mut tracks = row![].spacing(SPACE_1);
    for track in DspTrack::ALL {
        tracks = tracks.push(soft_pill_chip(
            track.label(),
            track == state.dsp_track,
            theme.fs(FONT_SIZE_SM),
            [SPACE_1, INSET_CHIP[1]],
            FocusDeskEvent::Focus(FocusMessage::SelectDspTrack(track)),
            theme,
        ));
    }
    let silent = state.muted || state.dsp_track == DspTrack::Silence;
    let speaker = if silent { Icon::VolumeX } else { Icon::Volume2 };
    let volume = row![
        button(icon_svg(speaker, 16.0, theme.accent))
            .on_press(FocusDeskEvent::Focus(FocusMessage::ToggleMute))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status)),
        slider(0..=100, state.volume_percent, |value| {
            FocusDeskEvent::Focus(FocusMessage::SetVolumePercent(value))
        })
        .style(move |_, status| theme.slider_style(status)),
        shaped_text(
            format!("{}%", state.volume_percent),
            theme.fs(FONT_SIZE_SM),
            FONT_MONO,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    panel(
        (Icon::Headphones, CategoryColor::Lavender, "Som"),
        None,
        column![tracks.wrap().vertical_spacing(SPACE_1), volume].spacing(SPACE_3),
        theme,
    )
}

fn week_card<'a>(state: &FocusState, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let weekday = today.weekday().num_days_from_monday();
    let monday = today - Days::new(u64::from(weekday));
    let minutes = state.week_minutes(monday);
    let top = minutes.iter().copied().max().unwrap_or(0).max(1);
    let mut bars = row![].spacing(SPACE_2);
    for (index, (label, value)) in (0_u32..).zip(WEEK.into_iter().zip(minutes)) {
        let paint = match (value, index == weekday) {
            (0, _) => theme.surface_soft,
            (_, true) => theme.accent,
            (_, false) => CategoryColor::Sage.chip(theme),
        };
        #[allow(clippy::cast_precision_loss)]
        let height = (value as f32 / top as f32 * BARS).max(4.0);
        bars = bars.push(
            column![
                container(
                    container(space())
                        .width(Length::Fill)
                        .height(Length::Fixed(height))
                        .style(move |_| filled(paint, RADIUS_CHIP.min(height * 0.5))),
                )
                .align_bottom(Length::Fixed(BARS)),
                muted(label.to_string(), theme),
            ]
            .spacing(SPACE_1)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        );
    }
    panel(
        (Icon::Calendar, CategoryColor::Ochre, "Semana"),
        Some(muted(duration(minutes.iter().sum()), theme)),
        bars,
        theme,
    )
}

/// `3h45`, `50 min`.
fn duration(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours}h"),
        (hours, rest) => format!("{hours}h{rest:02}"),
    }
}

fn view_timer_controls<'a>(state: &FocusState, theme: EstudyTheme) -> Element<'a, FocusMessage> {
    let mut actions = row![].spacing(SPACE_2).align_y(Alignment::Center);
    match state.timer.phase {
        FocusPhase::Idle => {
            actions = actions.push(pill_chip(
                "Iniciar bloco",
                None,
                Some(Icon::Play),
                true,
                FocusMessage::Start,
                theme,
            ));
        }
        FocusPhase::Focusing => {
            actions = actions.push(pill_chip(
                "Pausar",
                None,
                Some(Icon::Pause),
                true,
                FocusMessage::Pause,
                theme,
            ));
            actions = actions.push(pill_chip(
                "Encerrar agora",
                None,
                Some(Icon::CheckCircle2),
                false,
                FocusMessage::FinishEarly,
                theme,
            ));
        }
        FocusPhase::Paused => {
            actions = actions.push(pill_chip(
                "Retomar",
                None,
                Some(Icon::Play),
                true,
                FocusMessage::Resume,
                theme,
            ));
            actions = actions.push(pill_chip(
                "Encerrar",
                None,
                Some(Icon::CheckCircle2),
                false,
                FocusMessage::FinishEarly,
                theme,
            ));
        }
        // Com o painel do bloco aberto, os próximos passos estão nele.
        FocusPhase::ShortBreak | FocusPhase::Completed if state.capture.open => {}
        FocusPhase::ShortBreak => {
            actions = actions.push(pill_chip(
                "Pular a pausa",
                None,
                Some(Icon::SkipForward),
                true,
                FocusMessage::SkipBreak,
                theme,
            ));
            actions = actions.push(pill_chip(
                "Parar por aqui",
                None,
                Some(Icon::X),
                false,
                FocusMessage::Reset,
                theme,
            ));
        }
        FocusPhase::Completed => {
            actions = actions.push(pill_chip(
                "Novo bloco",
                None,
                Some(Icon::RotateCcw),
                false,
                FocusMessage::Reset,
                theme,
            ));
        }
    }
    actions.into()
}

fn view_post_session_capture<'a>(
    state: &FocusState,
    theme: EstudyTheme,
) -> Element<'a, FocusMessage> {
    let mut mod_row = row![].spacing(SPACE_1);
    for modality in FocusModality::ALL {
        mod_row = mod_row.push(pill_chip(
            modality.label(),
            None,
            None,
            state.capture.modality == modality,
            FocusMessage::SelectModality(modality),
            theme,
        ));
    }

    let note_input = text_input(
        "Uma linha para lembrar depois (opcional)",
        &state.capture.note_capture,
    )
    .on_input(FocusMessage::CaptureNoteChanged)
    .padding(SPACE_2)
    .size(theme.fs(FONT_SIZE_MD))
    .style(move |_, status| theme.soft_input_style(status));

    let q_total = text_input("Questões", &state.capture.questions_total_input)
        .on_input(FocusMessage::QuestionsTotalChanged)
        .width(Length::Fixed(112.0))
        .padding(SPACE_2)
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));

    let q_right = text_input("Acertos", &state.capture.questions_right_input)
        .on_input(FocusMessage::QuestionsRightChanged)
        .width(Length::Fixed(112.0))
        .padding(SPACE_2)
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));

    let mut body = column![
        section_header(Icon::CheckCircle2, "Como foi o bloco?", theme),
        hairline_divider(theme),
        mod_row,
        note_input,
        row![
            text("Questões:")
                .size(theme.fs(FONT_SIZE_BASE))
                .color(theme.text_muted),
            q_total,
            text("Acertos:")
                .size(theme.fs(FONT_SIZE_BASE))
                .color(theme.text_muted),
            q_right,
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_3);

    if let Some(err) = &state.capture.error {
        body = body.push(status_badge(err, theme.danger, theme));
    }

    body = body.push(view_next_step(state, theme));

    card(body, theme).width(Length::Fill).into()
}

/// Continuar, pular a pausa ou parar; e a opção de não perguntar de novo.
fn view_next_step<'a>(state: &FocusState, theme: EstudyTheme) -> Element<'a, FocusMessage> {
    let resting = state.timer.phase == FocusPhase::ShortBreak;
    let mut actions = row![].spacing(SPACE_2);
    if !resting {
        let rest = state.timer.preset.break_minutes();
        actions = actions.push(pill_chip(
            format!("Continuar · pausa de {rest} min"),
            None,
            Some(Icon::Coffee),
            true,
            FocusMessage::Continue,
            theme,
        ));
    }
    actions = actions
        .push(pill_chip(
            "Pular a pausa",
            None,
            Some(Icon::SkipForward),
            resting,
            FocusMessage::SkipBreak,
            theme,
        ))
        .push(pill_chip(
            "Parar por aqui",
            None,
            Some(Icon::X),
            false,
            FocusMessage::SavePostSession,
            theme,
        ));
    let direct = checkbox(state.auto_continue)
        .label("Continuar direto nas próximas vezes")
        .on_toggle(FocusMessage::SetAutoContinue)
        .text_size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| tick_box(theme, status));
    column![actions.wrap(), direct].spacing(SPACE_3).into()
}

fn tick_box(theme: EstudyTheme, status: checkbox::Status) -> checkbox::Style {
    let (checked, hovered) = match status {
        checkbox::Status::Active { is_checked } | checkbox::Status::Disabled { is_checked } => {
            (is_checked, false)
        }
        checkbox::Status::Hovered { is_checked } => (is_checked, true),
    };
    checkbox::Style {
        background: if checked { theme.accent } else { theme.panel }.into(),
        icon_color: theme.on_accent,
        border: Border {
            color: if checked || hovered {
                theme.accent
            } else {
                theme.border_subtle
            },
            width: 1.0,
            radius: SPACE_1.into(),
        },
        text_color: Some(theme.text_primary),
    }
}
