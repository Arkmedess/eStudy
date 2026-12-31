//! "Seu dia": o que ficou para trás e os compromissos de hoje.

use chrono::{Datelike, Days};
use estudy_domain::expand_calendar_items;
use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, ThemeMode,
};
use iced::widget::{
    Column, Space, button, column, container, mouse_area, row, scrollable, stack, text, tooltip,
};
use iced::{Alignment, Border, Color, Element, Length, Padding, mouse};

use super::{BlockHead, HomeDeskEvent, block, truncate_card_label};
use crate::features::home::day_plan::{Segment, period_of, timeline, wall_minute};
use crate::features::home::layout::{HomeBlock, LayoutMessage};
use crate::features::home::popup::{HomePopup, clock, span_label};
use crate::features::home::state::{FixedScheduleSlot, HomeMessage, home_fixed_schedule_slots};
use crate::features::home::view::HomeViewProps;
use crate::features::projects::{ProjectsMessage, project_color_index};
use crate::shared::day_view::EarlierHours;
use crate::shared::hover::{Summary, hover_card, lift_in};
use crate::shared::weekday_full_pt;

/// Pendências listadas de cada tipo.
const PENDING: usize = 3;
/// Largura da barra de cor dos compromissos.
const BAR: f32 = 4.0;
/// Altura de uma hora na régua.
const HOUR: f32 = 46.0;
/// Altura do texto da hora, contada a partir da linha.
const HOUR_TEXT: f32 = 16.0;
/// Largura da coluna das horas.
const GUTTER: f32 = 40.0;
/// Lado do ponto do "agora".
const DOT: f32 = 8.0;
/// Faixa do dia mostrada mesmo sem compromissos.
const DAY_FROM: u16 = 8 * 60;
const DAY_TO: u16 = 22 * 60;

pub(in crate::features::home) fn view_day<'a>(
    props: &HomeViewProps<'a>,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let mut list = Column::new().spacing(SPACE_2).width(Length::Fill);
    if let Some(pending) = view_pending(props, theme) {
        list = list.push(pending);
    }
    list = list.push(view_timeline(props, theme));

    let body: Element<'a, HomeDeskEvent> = if height == Length::Shrink {
        list.into()
    } else {
        // Folga à direita para a barra de rolagem não encostar nos blocos.
        scrollable(container(list).padding(Padding::ZERO.right(SPACE_2)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(3).scroller_width(3),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill)
            .into()
    };

    block(
        BlockHead {
            kind: HomeBlock::Day,
            icon: Icon::Calendar,
            category: CategoryColor::Slate,
            title: "Seu dia".to_string(),
        },
        body,
        height,
        theme,
    )
}

/// Resumo do dia e a régua de horas com compromissos, vagas e o "agora".
fn view_timeline<'a>(props: &HomeViewProps<'a>, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let slots =
        home_fixed_schedule_slots(&props.calendar.events, &props.projects.tasks, props.now_utc);
    let now = wall_minute(props.now_utc);
    let busy: Vec<_> = slots
        .iter()
        .map(|slot| (slot.start_minute, slot.end_minute))
        .collect();
    let first = busy.iter().map(|(start, _)| start / 60 * 60).min();
    let last = busy.iter().map(|(_, end)| end.div_ceil(60) * 60).max();
    let from = first.map_or(DAY_FROM, |start| start.min(DAY_FROM));
    let to = last.map_or(DAY_TO, |end| end.max(DAY_TO));
    let free: u16 = timeline(&busy, from, to)
        .iter()
        .map(|segment| match segment {
            Segment::Free { start, end, .. } => end.saturating_sub(now.max(*start)),
            Segment::Busy { .. } => 0,
        })
        .sum();

    let summary = row![
        badge(
            match slots.len() {
                1 => "1 compromisso".to_string(),
                total => format!("{total} compromissos"),
            },
            CategoryColor::Slate,
            theme
        ),
        badge(
            format!("{} livres", span_label(0, free)),
            if free == 0 {
                CategoryColor::Slate
            } else {
                CategoryColor::Sage
            },
            theme
        ),
    ]
    .spacing(SPACE_2);
    let folded = props.day_view.opens_at(&busy, now, (from, to));
    let opens = match props.earlier_hours {
        EarlierHours::Shown => from,
        EarlierHours::Folded => folded,
    };
    let mut line = Column::new().width(Length::Fill);
    if folded > from {
        let before = busy.iter().filter(|(_, end)| *end <= folded).count();
        line = line.push(earlier_button(props.earlier_hours, from, before, theme));
    }
    let shown: Vec<_> = slots
        .iter()
        .filter(|slot| slot.end_minute > opens)
        .collect();
    let busy: Vec<_> = shown
        .iter()
        .map(|slot| (slot.start_minute, slot.end_minute))
        .collect();
    for segment in timeline(&busy, opens, to) {
        line = line.push(match segment {
            Segment::Free {
                start,
                end,
                window_end,
            } => view_free((start, end, window_end), now, theme),
            Segment::Busy { index } => view_slot(props, shown[index], now, theme),
        });
    }
    if opens > from {
        // O espaço das horas recolhidas vai para o começo de amanhã.
        line = line.push(view_tomorrow(props, opens - from, theme));
    }
    column![summary, line].spacing(SPACE_3).into()
}

/// Mostra ou recolhe as horas que já passaram.
fn earlier_button<'a>(
    hours: EarlierHours,
    from: u16,
    before: usize,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let label = match (hours, before) {
        (EarlierHours::Shown, _) => "Recolher o que já passou".to_string(),
        (EarlierHours::Folded, 0) => format!("Desde {}", clock(from)),
        (EarlierHours::Folded, 1) => format!("Desde {} · 1 compromisso", clock(from)),
        (EarlierHours::Folded, many) => format!("Desde {} · {many} compromissos", clock(from)),
    };
    let icon = match hours {
        EarlierHours::Shown => Icon::ChevronDown,
        EarlierHours::Folded => Icon::ChevronUp,
    };
    let content = row![
        icon_svg(icon, 12.0, theme.text_muted),
        shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    button(content)
        .on_press(HomeDeskEvent::Home(HomeMessage::ToggleEarlier))
        .padding([SPACE_1, SPACE_2])
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

/// As primeiras horas de amanhã, só para consulta.
fn view_tomorrow<'a>(
    props: &HomeViewProps<'a>,
    minutes: u16,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let day = props.now_utc + chrono::Duration::days(1);
    let slots = home_fixed_schedule_slots(&props.calendar.events, &props.projects.tasks, day);
    let first = slots.iter().map(|slot| slot.start_minute / 60 * 60).min();
    let from = first.map_or(DAY_FROM, |start| start.min(DAY_FROM));
    let to = from + minutes;
    let shown: Vec<_> = slots.iter().filter(|slot| slot.start_minute < to).collect();
    let busy: Vec<_> = shown
        .iter()
        .map(|slot| (slot.start_minute, slot.end_minute))
        .collect();
    let title = row![
        shaped_text(
            format!("Amanhã, {}", weekday_full_pt(day.weekday()).to_lowercase()),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        hairline(theme.border_subtle, 1.0),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let mut line =
        column![container(title).padding(Padding::ZERO.bottom(SPACE_2))].width(Length::Fill);
    for segment in timeline(&busy, from, to) {
        let (start, end, content) = match segment {
            Segment::Free { start, end, .. } => (start, end, hairline(theme.border_subtle, 1.0)),
            Segment::Busy { index } => {
                let slot = shown[index];
                let category = event_category(props, &slot.title);
                let height = height_of(slot.end_minute - slot.start_minute).max(HOUR);
                let face = event_face(slot, (0, height), category.solid(theme), theme);
                let block = event_block(face, category, theme);
                (slot.start_minute, slot.end_minute, block)
            }
        };
        let height = match segment {
            Segment::Free { .. } => height_of(end - start),
            Segment::Busy { .. } => height_of(end - start).max(HOUR),
        };
        line = line.push(
            row![hour_label(clock(start), theme.text_muted, theme), content]
                .spacing(SPACE_2)
                .height(Length::Fixed(height)),
        );
    }
    line.into()
}

fn badge<'a>(
    label: String,
    category: CategoryColor,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    container(shaped_text(
        label,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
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

/// Altura proporcional à duração.
fn height_of(minutes: u16) -> f32 {
    f32::from(minutes) / 60.0 * HOUR
}

/// Coluna das horas, à esquerda da régua.
fn hour_label<'a>(label: String, ink: Color, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    container(shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_MONO, ink))
        .width(Length::Fixed(GUTTER))
        .into()
}

fn hairline<'a>(color: Color, thickness: f32) -> Element<'a, HomeDeskEvent> {
    container(Space::new().width(Length::Fill).height(thickness))
        .style(move |_| container::Style {
            background: Some(color.into()),
            ..container::Style::default()
        })
        .into()
}

/// Trecho livre: ao passar o mouse convida a adicionar; o que já passou não clica.
fn view_free<'a>(
    (start, end, window_end): (u16, u16, u16),
    now: u16,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let on_hour = start.is_multiple_of(60);
    let mark = (start..end).contains(&now).then(|| height_of(now - start));
    let past = end <= now;
    let height = height_of(end - start);
    let hint = if past || height < HOUR / 2.0 {
        String::new()
    } else {
        format!("+  marcar às {}", clock(start.max(now)))
    };
    let slot = button(text(hint).size(theme.fs(FONT_SIZE_XS)))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([SPACE_1, SPACE_3])
        .style(move |_, status| free_style(theme, status));
    let slot = if past {
        slot
    } else {
        let from = start.max(now);
        slot.on_press(HomeDeskEvent::Home(HomeMessage::OpenPopup(
            HomePopup::Free {
                period: period_of(from),
                start: from,
                end: window_end,
                draft: String::new(),
            },
        )))
    };
    // O mesmo alfa fica bem mais forte sobre o cartão escuro.
    let strength = if theme.mode == ThemeMode::Dark {
        0.4
    } else {
        1.0
    };
    let rule = Color {
        a: strength * if past { 0.25 } else { 0.55 },
        ..theme.border_subtle
    };
    let mut track = Column::new().width(Length::Fill);
    if on_hour {
        track = track.push(hairline(rule, 1.0));
    }
    let track = track.push(slot);
    let Some(mark) = mark else {
        let label = if on_hour { clock(start) } else { String::new() };
        return row![hour_label(label, theme.text_muted, theme), track]
            .spacing(SPACE_2)
            .height(Length::Fixed(height))
            .into();
    };
    // O "agora" fica por cima da régua, sem empurrar as horas; perto de uma hora cheia, só ele
    // aparece, para um texto não cobrir o outro.
    let top = mark.min(height - HOUR_TEXT).max(0.0);
    let label = if on_hour && top >= HOUR_TEXT {
        clock(start)
    } else {
        String::new()
    };
    let ink = CategoryColor::Terracotta.solid(theme);
    let hours = stack![
        hour_label(label, theme.text_muted, theme),
        container(hour_label(clock(now), ink, theme)).padding(Padding::ZERO.top(top)),
    ]
    .width(Length::Fixed(GUTTER))
    .height(Length::Fill);
    let line = container(now_line(ink)).padding(Padding::ZERO.top((mark - DOT / 2.0).max(0.0)));
    row![hours, stack![track, line]]
        .spacing(SPACE_2)
        .height(Length::Fixed(height))
        .into()
}

/// Invisível em repouso; sob o ponteiro, um convite leve com contorno, para não parecer compromisso.
fn free_style(theme: EstudyTheme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (ink, chip) = (
        CategoryColor::Sage.solid(theme),
        CategoryColor::Sage.chip(theme),
    );
    let strength = if status == button::Status::Pressed {
        0.8
    } else {
        0.4
    };
    button::Style {
        background: hovered.then(|| {
            Color {
                a: strength,
                ..chip
            }
            .into()
        }),
        text_color: if hovered { ink } else { Color::TRANSPARENT },
        border: Border {
            color: if hovered { chip } else { Color::TRANSPARENT },
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        ..button::Style::default()
    }
}

fn now_line<'a>(ink: Color) -> Element<'a, HomeDeskEvent> {
    let dot = container(Space::new().width(DOT).height(DOT)).style(move |_| container::Style {
        background: Some(ink.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    row![dot, hairline(ink, 2.0)]
        .align_y(Alignment::Center)
        .into()
}

/// Compromisso: clique abre os detalhes, ponteiro parado mostra o resumo.
fn view_slot<'a>(
    props: &HomeViewProps<'a>,
    slot: &FixedScheduleSlot,
    now: u16,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let running = slot.start_minute <= now && now < slot.end_minute;
    let category = if running {
        CategoryColor::Terracotta
    } else {
        event_category(props, &slot.title)
    };
    let tint = category.solid(theme);
    let when = format!(
        "{} – {} · {}",
        clock(slot.start_minute),
        clock(slot.end_minute),
        span_label(slot.start_minute, slot.end_minute)
    );
    let height = height_of(slot.end_minute.saturating_sub(slot.start_minute)).max(HOUR);
    let event = props
        .calendar
        .events
        .iter()
        .find(|event| event.title == slot.title);
    let description = event.map(|ev| ev.description.clone()).unwrap_or_default();
    let elapsed = running.then(|| {
        f32::from(now - slot.start_minute) / f32::from(slot.end_minute - slot.start_minute)
    });
    let face = event_face(slot, (now, height), tint, theme);
    let open = HomePopup::Event {
        title: slot.title.clone(),
        start: slot.start_minute,
        end: slot.end_minute,
    };
    let block = lift_in(event_block(face, category, theme), RADIUS_CONTROL, tint);
    let target = row![
        hour_label(clock(slot.start_minute), theme.text_muted, theme),
        clickable(block, open),
    ]
    .spacing(SPACE_2)
    .height(Length::Fixed(height));
    let summary = Summary {
        icon: Icon::Calendar,
        category,
        title: slot.title.clone(),
        rows: vec![
            (Icon::Clock, when),
            (
                Icon::Timer,
                distance((slot.start_minute, slot.end_minute), now),
            ),
            (Icon::Info, description),
        ],
        progress: elapsed,
        hint: "Clique para ver os detalhes",
    };
    hover_card(target, summary, tooltip::Position::Left, theme)
}

/// Quanto falta para começar ou terminar; vazio no que já passou.
fn distance((start, end): (u16, u16), now: u16) -> String {
    if now < start {
        format!("Começa em {}", span_label(now, start))
    } else if now < end {
        format!("Termina em {}", span_label(now, end))
    } else {
        String::new()
    }
}

/// Título, horário e, no que está acontecendo, o quanto já passou.
fn event_face<'a>(
    slot: &FixedScheduleSlot,
    (now, height): (u16, f32),
    tint: Color,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let running = slot.start_minute <= now && now < slot.end_minute;
    let ink = if slot.end_minute <= now {
        theme.text_muted
    } else {
        theme.text_primary
    };
    let mut head = row![
        shaped_text(
            truncate_card_label(&slot.title, 30),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            ink,
        )
        .width(Length::Fill)
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    if running {
        head = head.push(now_pill(tint, theme));
    }
    let time = row![
        icon_svg(Icon::Clock, 12.0, tint),
        shaped_text(
            format!(
                "{} – {} · {}",
                clock(slot.start_minute),
                clock(slot.end_minute),
                span_label(slot.start_minute, slot.end_minute)
            ),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    let mut body = column![head, time].spacing(2.0);
    // Só cabe o andamento em blocos de pelo menos uma hora e meia.
    if running && height >= HOUR * 1.5 {
        let done =
            f32::from(now - slot.start_minute) / f32::from(slot.end_minute - slot.start_minute);
        body = body
            .push(Space::new().height(Length::Fill))
            .push(progress_track(done, tint, theme));
    }
    container(body)
        .padding([SPACE_1, SPACE_3])
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .into()
}

fn now_pill<'a>(tint: Color, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    container(shaped_text(
        "agora",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        theme.on_accent,
    ))
    .padding([0.0, SPACE_2])
    .style(move |_| container::Style {
        background: Some(tint.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// Bloco tingido com a barra da cor à esquerda.
fn event_block<'a>(
    content: impl Into<Element<'a, HomeDeskEvent>>,
    category: CategoryColor,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let (tint, wash) = (category.solid(theme), category.chip(theme));
    // A barra é o fundo aparecendo à esquerda do miolo: o Iced não tem borda por lado.
    let fill = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Color { a: 0.5, ..wash }.into()),
            border: Border {
                radius: RADIUS_CONTROL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let base = container(fill).style(move |_| container::Style {
        background: Some(theme.card.into()),
        border: Border {
            radius: RADIUS_CONTROL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    container(base)
        .padding(Padding::ZERO.left(BAR))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(tint.into()),
            border: Border {
                radius: RADIUS_CONTROL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn clickable<'a>(
    content: impl Into<Element<'a, HomeDeskEvent>>,
    popup: HomePopup,
) -> Element<'a, HomeDeskEvent> {
    mouse_area(content)
        .on_press(HomeDeskEvent::Home(HomeMessage::OpenPopup(popup)))
        .interaction(mouse::Interaction::Pointer)
        .into()
}

/// Cor do compromisso na Agenda; ardósia quando não há evento correspondente.
fn event_category(props: &HomeViewProps<'_>, title: &str) -> CategoryColor {
    props
        .calendar
        .events
        .iter()
        .find(|event| event.title == title)
        .map_or(CategoryColor::Slate, |event| {
            CategoryColor::from_index(project_color_index(&event.color_token, 2))
        })
}

/// Caixa com fundo e contorno nas cores informadas.
fn tinted_with<'a>(
    content: impl Into<Element<'a, HomeDeskEvent>>,
    fill: Color,
    border: Color,
) -> Element<'a, HomeDeskEvent> {
    container(content)
        .padding(SPACE_3)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(fill.into()),
            border: Border {
                color: border,
                width: 2.0,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn pending_row<'a>(
    title: &str,
    when: String,
    actions: Vec<(&'static str, HomeDeskEvent)>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let mut line = row![
        column![
            shaped_text(
                truncate_card_label(title, 48),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(when, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
        .width(Length::Fill)
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    for (label, message) in actions {
        line = line.push(
            button(shaped_text(
                label,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .on_press(message)
            .padding([SPACE_1, SPACE_2])
            .style(move |_, status| button::Style {
                background: Some(
                    match status {
                        button::Status::Hovered => theme.card_hover,
                        button::Status::Pressed => theme.accent_subtle,
                        _ => theme.card,
                    }
                    .into(),
                ),
                text_color: theme.text_primary,
                border: Border {
                    color: theme.accent,
                    width: if status == button::Status::Hovered {
                        1.0
                    } else {
                        0.0
                    },
                    radius: RADIUS_CONTROL.into(),
                },
                shadow: theme.card_style().shadow,
                ..button::Style::default()
            }),
        );
    }
    line.into()
}

/// Tarefas vencidas e compromissos de ontem ainda sem confirmação.
fn view_pending<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Option<Element<'a, HomeDeskEvent>> {
    let today = props.now_utc.date_naive();
    let yesterday = today.checked_sub_days(Days::new(1))?;
    let tasks = props.projects.overdue_tasks(today);
    let events: Vec<_> = expand_calendar_items(&props.calendar.events, &[], yesterday, yesterday)
        .into_iter()
        .map(|item| (format!("{}@{}", item.source_id, item.date), item.title))
        .filter(|(key, _)| !props.prefs.confirmed.contains(key))
        .collect();
    let total = tasks.len() + events.len();
    if total == 0 {
        return None;
    }

    let alert = CategoryColor::Terracotta.solid(theme);
    let mut list = column![shaped_text(
        format!("Ficou para trás · {total}"),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        alert,
    )]
    .spacing(SPACE_2);
    for task in tasks.into_iter().take(PENDING) {
        list = list.push(pending_row(
            &task.title,
            "tarefa vencida".to_string(),
            vec![
                (
                    "✓ Feito",
                    HomeDeskEvent::Projects(ProjectsMessage::ToggleTaskDone(task.id)),
                ),
                (
                    "→ Hoje",
                    HomeDeskEvent::Projects(ProjectsMessage::MoveTaskToToday(task.id)),
                ),
            ],
            theme,
        ));
    }
    for (key, title) in events.into_iter().take(PENDING) {
        list = list.push(pending_row(
            &title,
            "ontem: aconteceu?".to_string(),
            vec![(
                "✓ Sim",
                HomeDeskEvent::Layout(LayoutMessage::ConfirmOccurrence(key)),
            )],
            theme,
        ));
    }
    // Fundo pêssego: o terracota translúcido sobre branco sai acinzentado.
    Some(tinted_with(
        list,
        Color {
            a: if theme.mode == ThemeMode::Dark {
                0.1
            } else {
                0.2
            },
            ..theme.sun_color()
        },
        Color::TRANSPARENT,
    ))
}

#[cfg(test)]
mod tests {
    use super::distance;

    #[test]
    fn a_commitment_says_how_far_it_is_until_it_ends() {
        assert_eq!(distance((600, 660), 570), "Começa em 30 min");
        assert_eq!(distance((600, 660), 645), "Termina em 15 min");
        assert_eq!(distance((600, 660), 660), "");
    }
}
