//! Faixa superior única da Home (`1 Seu dia no tempo` + check-in de `Hábitos`).

use estudy_domain::{TimelineSlot, build_today_timeline};
use estudy_ui_kit::widgets::{
    card, dashed_frame, hairline_divider, icon_svg, shaped_text, soft_pill_chip, step_badge,
};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SIZE_MD, FONT_SIZE_XS, Icon, RADIUS_CHIP, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Border, Color, Element, Length};

use super::{HomeDeskEvent, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::habits::HabitsMessage;
use crate::features::home::state::HomeMessage;
use crate::features::home::view::HomeViewProps;

pub(in crate::features::home) fn view_home_top_strip_card<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let timeline_pane = view_home_day_timeline_pane(props, theme);
    let habits_pane = view_home_habits_pane(props, theme);

    let body: Element<'a, HomeDeskEvent> = if props.content_width >= 960.0 {
        let v_sep = container(text("").size(1))
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(92.0))
            .style(move |_| container::Style {
                background: Some(theme.border_subtle.into()),
                ..container::Style::default()
            });

        row![
            container(timeline_pane).width(Length::FillPortion(16)),
            v_sep,
            container(habits_pane).width(Length::FillPortion(10)),
        ]
        .spacing(SPACE_4)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    } else {
        column![timeline_pane, hairline_divider(theme), habits_pane]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .into()
    };

    card(body, theme)
        .padding([SPACE_3, SPACE_4])
        .width(Length::Fill)
        .into()
}

fn view_home_day_timeline_pane<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let timeline =
        build_today_timeline(&props.calendar.events, &props.projects.tasks, props.now_utc);
    let next_free = timeline.slots.iter().find_map(|slot| match slot {
        TimelineSlot::Free {
            end_minute,
            duration_minutes,
            ..
        } if *end_minute > timeline.now_minute && *duration_minutes >= 25 => Some(*end_minute),
        _ => None,
    });

    let kicker_label = match next_free {
        Some(end) => format!("JANELA LIVRE ATÉ {:02}:{:02}", end / 60, end % 60),
        None => "AGENDA DO DIA".to_string(),
    };

    let header = row![
        row![
            step_badge("1", theme),
            text("Seu dia no tempo")
                .size(theme.fs(FONT_SIZE_MD))
                .font(FONT_SANS_SEMIBOLD)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(kicker_label, theme.fs(10.5), FONT_MONO, theme.text_muted),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        button(shaped_text(
            "Abrir Agenda ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::Calendar))
        .padding([3.0, 8.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let bar_items = build_day_ruler_segments(&timeline.slots, timeline.now_minute);
    let mut ruler_row = row![].spacing(4.0).align_y(Alignment::Center);
    if bar_items.is_empty() {
        ruler_row = ruler_row.push(container(dashed_frame(
            container(shaped_text(
                "Dia livre — adicione compromissos em Horário",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ))
            .padding([0.0, 10.0])
            .center_y(Length::Fill),
            theme.border_subtle,
            None,
            RADIUS_CHIP,
        )));
    } else {
        for seg in bar_items {
            ruler_row = ruler_row.push(render_day_ruler_block(seg, theme));
        }
    }

    let ruler_bar = container(ruler_row.width(Length::Fill).height(Length::Fill))
        .height(Length::Fixed(38.0))
        .width(Length::Fill)
        .padding(4.0)
        .style(move |_| theme.soft_surface_borderless_style());

    let mut scale_row = row![].align_y(Alignment::Center).width(Length::Fill);
    for tick in [
        "08:00", "10:00", "12:00", "14:00", "16:00", "18:00", "20:00",
    ] {
        scale_row = scale_row.push(
            container(shaped_text(
                tick,
                theme.fs(10.5),
                FONT_MONO,
                theme.text_muted,
            ))
            .width(Length::FillPortion(1)),
        );
    }

    column![header, ruler_bar, scale_row]
        .spacing(7.0)
        .width(Length::Fill)
        .into()
}

struct RulerSegment {
    label: String,
    badge: Option<&'static str>,
    portion: u16,
    kind: RulerSegmentKind,
}

enum RulerSegmentKind {
    Done,
    Now,
    Free,
    Upcoming,
}

fn build_day_ruler_segments(slots: &[TimelineSlot], now_minute: u16) -> Vec<RulerSegment> {
    const DAY_START: u16 = 8 * 60;
    const DAY_END: u16 = 21 * 60;

    let mut out = Vec::new();
    for slot in slots {
        match slot {
            TimelineSlot::Busy {
                title,
                start_minute,
                end_minute,
                is_task: false,
                is_completed,
                ..
            } => {
                let s = (*start_minute).max(DAY_START);
                let e = (*end_minute).min(DAY_END);
                if e <= s {
                    continue;
                }
                let span = (e - s).max(45);
                let is_now =
                    !is_completed && now_minute >= *start_minute && now_minute < *end_minute;
                let kind = if is_now {
                    RulerSegmentKind::Now
                } else if *is_completed || *end_minute <= now_minute {
                    RulerSegmentKind::Done
                } else {
                    RulerSegmentKind::Upcoming
                };
                let compact_block = span <= 75;
                let time_txt = if compact_block {
                    format!("{:02}h", start_minute / 60)
                } else {
                    format!("{:02}:{:02}", start_minute / 60, start_minute % 60)
                };
                let title_limit = if compact_block { 6 } else { 15 };
                out.push(RulerSegment {
                    label: format!("{time_txt} {}", truncate_card_label(title, title_limit)),
                    badge: is_now.then_some("Agora"),
                    portion: (span / 15).clamp(5, 16),
                    kind,
                });
            }
            TimelineSlot::Free {
                start_minute,
                end_minute,
                duration_minutes,
                ..
            } if *duration_minutes >= 45 => {
                let s = (*start_minute).max(DAY_START);
                let e = (*end_minute).min(DAY_END);
                let clamped = e.saturating_sub(s);
                if clamped < 45 {
                    continue;
                }
                let hrs = clamped / 60;
                let mins = clamped % 60;
                let gap_txt = if hrs > 0 && mins > 0 {
                    format!("Livre {hrs}h{mins:02}")
                } else if hrs > 0 {
                    format!("Livre {hrs}h")
                } else {
                    format!("Livre {mins}m")
                };
                out.push(RulerSegment {
                    label: gap_txt,
                    badge: None,
                    portion: (clamped / 15).clamp(2, 14),
                    kind: RulerSegmentKind::Free,
                });
            }
            _ => {}
        }
        if out.len() >= 5 {
            break;
        }
    }
    out
}

fn render_day_ruler_block<'a>(seg: RulerSegment, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    match seg.kind {
        RulerSegmentKind::Free => container(dashed_frame(
            container(
                text(seg.label)
                    .size(theme.fs(11.0))
                    .font(FONT_SANS_MEDIUM)
                    .color(theme.text_muted)
                    .wrapping(text::Wrapping::None)
                    .shaping(text::Shaping::Advanced),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding([0.0, 8.0])
            .center_y(Length::Fill)
            .clip(true),
            Color {
                a: 0.16,
                ..theme.text_muted
            },
            None,
            RADIUS_CHIP,
        ))
        .width(Length::FillPortion(seg.portion))
        .height(Length::Fill)
        .clip(true)
        .into(),
        RulerSegmentKind::Now | RulerSegmentKind::Done | RulerSegmentKind::Upcoming => {
            let (bg, fg, border_color) = match seg.kind {
                RulerSegmentKind::Now => (theme.accent, theme.on_accent, Color::TRANSPARENT),
                RulerSegmentKind::Done => (theme.card, theme.text_muted, theme.border_subtle),
                RulerSegmentKind::Upcoming => {
                    (theme.accent_subtle, theme.accent, Color::TRANSPARENT)
                }
                RulerSegmentKind::Free => unreachable!(),
            };
            let mut inner = row![
                text(seg.label)
                    .size(theme.fs(11.5))
                    .font(FONT_SANS_SEMIBOLD)
                    .color(fg)
                    .wrapping(text::Wrapping::None)
                    .shaping(text::Shaping::Advanced)
                    .width(Length::Fill),
            ]
            .spacing(6.0)
            .align_y(Alignment::Center);
            if let Some(tag) = seg.badge {
                inner = inner.push(shaped_text(tag, theme.fs(10.5), FONT_MONO_MEDIUM, fg));
            }
            container(inner)
                .width(Length::FillPortion(seg.portion))
                .height(Length::Fill)
                .padding([0.0, 9.0])
                .center_y(Length::Fill)
                .clip(true)
                .style(move |_| container::Style {
                    background: Some(bg.into()),
                    border: Border {
                        color: border_color,
                        width: if border_color == Color::TRANSPARENT {
                            0.0
                        } else {
                            1.0
                        },
                        radius: RADIUS_CHIP.into(),
                    },
                    ..container::Style::default()
                })
                .into()
        }
    }
}

fn view_home_habits_pane<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let today = props.now_utc.date_naive();
    let (done, total) = props.habits.today_progress(today);
    let habit_pills = props.habits.home_pills(today, 4);

    let header = row![
        shaped_text(
            format!("HÁBITOS DE HOJE ({done}/{total})"),
            theme.fs(10.5),
            FONT_MONO_MEDIUM,
            theme.text_muted,
        )
        .width(Length::Fill),
        button(icon_svg(Icon::Plus, 13.0, theme.text_muted))
            .on_press(HomeDeskEvent::Home(HomeMessage::QuickCreateHabit))
            .padding([3.0, 5.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        button(shaped_text(
            "Semana ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::Habits))
        .padding([3.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let chips_el: Element<'a, HomeDeskEvent> = if habit_pills.is_empty() {
        shaped_text(
            "Sem hábitos cadastrados ainda.",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        )
        .into()
    } else {
        let mut pills = row![].spacing(6.0).align_y(Alignment::Center);
        for habit in habit_pills {
            let label = format!(
                "{} {} · {}d",
                if habit.checked { "✓" } else { "○" },
                truncate_card_label(habit.title, 16),
                habit.streak_days
            );
            pills = pills.push(soft_pill_chip(
                label,
                habit.checked,
                11.5,
                [4.0, 10.0],
                HomeDeskEvent::Habits(HabitsMessage::ToggleHabitDate {
                    habit_id: habit.id,
                    date: today,
                }),
                theme,
            ));
        }
        pills.wrap().vertical_spacing(6.0).into()
    };

    column![header, chips_el]
        .spacing(8.0)
        .width(Length::Fill)
        .into()
}
