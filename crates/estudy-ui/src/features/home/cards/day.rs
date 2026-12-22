//! "Seu dia": o que ficou para trás e os compromissos de hoje.

use chrono::Days;
use estudy_domain::expand_calendar_items;
use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, ThemeMode,
};
use iced::widget::{
    Column, Space, button, column, container, mouse_area, row, scrollable, text, tooltip,
};
use iced::{Alignment, Border, Color, Element, Length, Padding, mouse};

use super::{BlockHead, HomeDeskEvent, block, text_link, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::home::day_plan::{Segment, period_of, timeline, wall_minute};
use crate::features::home::hover::hover_card;
use crate::features::home::layout::{HomeBlock, LayoutMessage};
use crate::features::home::popup::{HomePopup, clock, span_label};
use crate::features::home::state::{FixedScheduleSlot, HomeMessage, home_fixed_schedule_slots};
use crate::features::home::view::HomeViewProps;
use crate::features::projects::{ProjectsMessage, project_color_index};

/// Pendências listadas de cada tipo.
const PENDING: usize = 3;
/// Largura da barra de cor dos compromissos.
const BAR: f32 = 4.0;
/// Altura de uma hora na régua.
const HOUR: f32 = 44.0;
/// Largura da coluna das horas.
const GUTTER: f32 = 40.0;
/// Lado do ponto do "agora".
const DOT: f32 = 8.0;
/// Faixa do dia mostrada mesmo sem compromissos.
const DAY_FROM: u16 = 8 * 60;
const DAY_TO: u16 = 21 * 60;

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
        scrollable(list)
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
        column![
            body,
            text_link(
                "Abrir Agenda",
                HomeDeskEvent::Navigate(AppRoute::Calendar),
                theme
            ),
        ]
        .spacing(SPACE_2),
        props.prefs.editing,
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
    let segments = timeline(&busy, from, to, now);
    let free: u16 = segments
        .iter()
        .map(|segment| match segment {
            Segment::Free { start, end, .. } if *start >= now => end - start,
            _ => 0,
        })
        .sum();

    let summary = row![
        badge(
            format!("{} compromissos", slots.len()),
            CategoryColor::Slate,
            theme
        ),
        badge(
            format!("{} livres", span_label(0, free)),
            CategoryColor::Sage,
            theme
        ),
    ]
    .spacing(SPACE_2);
    let mut line = Column::new().width(Length::Fill);
    for segment in segments {
        line = line.push(match segment {
            Segment::Free {
                start,
                end,
                window_end,
            } => view_free((start, end, window_end), now, theme),
            Segment::Busy { index } => view_slot(props, &slots[index], now, theme),
            Segment::Now { minute } => view_now(minute, theme),
        });
    }
    let tip = shaped_text(
        "Clique num horário vazio para adicionar.",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    );
    column![summary, tip, line].spacing(SPACE_2).into()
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
    let label = if on_hour { clock(start) } else { String::new() };
    let past = end <= now;
    let height = height_of(end - start);
    let hint = if past || height < HOUR / 2.0 {
        ""
    } else {
        "+ adicionar"
    };
    let slot = button(text(hint).size(theme.fs(FONT_SIZE_XS)))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([SPACE_1, SPACE_2])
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
    let rule = Color {
        a: if past { 0.2 } else { 0.4 },
        ..theme.border_subtle
    };
    let mut track = Column::new().width(Length::Fill);
    if on_hour {
        track = track.push(hairline(rule, 1.0));
    }
    row![hour_label(label, theme.text_muted, theme), track.push(slot),]
        .spacing(SPACE_2)
        .height(Length::Fixed(height))
        .into()
}

/// Invisível em repouso; sob o ponteiro, um convite tingido.
fn free_style(theme: EstudyTheme, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then(|| CategoryColor::Sage.chip(theme).into()),
        text_color: if hovered {
            CategoryColor::Sage.solid(theme)
        } else {
            Color::TRANSPARENT
        },
        border: Border {
            radius: RADIUS_CONTROL.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

fn view_now<'a>(minute: u16, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let ink = CategoryColor::Terracotta.solid(theme);
    let dot = container(Space::new().width(DOT).height(DOT)).style(move |_| container::Style {
        background: Some(ink.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    row![
        hour_label(clock(minute), ink, theme),
        row![dot, hairline(ink, 2.0)].align_y(Alignment::Center),
    ]
    .spacing(SPACE_2)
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
    let tint = if running {
        CategoryColor::Terracotta.solid(theme)
    } else {
        event_tint(props, &slot.title, theme)
    };
    let when = format!(
        "{} – {}{}",
        clock(slot.start_minute),
        clock(slot.end_minute),
        if running { " · agora" } else { "" }
    );
    let height = height_of(slot.end_minute.saturating_sub(slot.start_minute)).max(HOUR);
    let title = shaped_text(
        truncate_card_label(&slot.title, 34),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        if slot.end_minute <= now {
            theme.text_muted
        } else {
            theme.text_primary
        },
    );
    let time = shaped_text(
        when.clone(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    );
    let face = container(column![title, time])
        .padding([SPACE_1, SPACE_3])
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);
    let description = props
        .calendar
        .events
        .iter()
        .find(|event| event.title == slot.title)
        .map(|event| event.description.clone())
        .unwrap_or_default();
    let open = HomePopup::Event {
        title: slot.title.clone(),
        start: slot.start_minute,
        end: slot.end_minute,
    };
    let target = row![
        hour_label(clock(slot.start_minute), theme.text_muted, theme),
        clickable(event_block(face, tint, theme), open),
    ]
    .spacing(SPACE_2)
    .height(Length::Fixed(height));
    let lines = vec![when, description, "Clique para ver os detalhes".to_string()];
    hover_card(
        target,
        slot.title.clone(),
        lines,
        tooltip::Position::Left,
        theme,
    )
}

/// Bloco tingido com a barra da cor à esquerda.
fn event_block<'a>(
    content: impl Into<Element<'a, HomeDeskEvent>>,
    tint: Color,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    // A barra é o fundo aparecendo à esquerda do miolo: o Iced não tem borda por lado.
    let fill = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Color { a: 0.14, ..tint }.into()),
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
fn event_tint(props: &HomeViewProps<'_>, title: &str, theme: EstudyTheme) -> Color {
    props
        .calendar
        .events
        .iter()
        .find(|event| event.title == title)
        .map_or(CategoryColor::Slate, |event| {
            CategoryColor::from_index(project_color_index(&event.color_token, 2))
        })
        .solid(theme)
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
            .style(move |_, _| button::Style {
                background: Some(theme.card.into()),
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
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
