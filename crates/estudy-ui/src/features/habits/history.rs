//! Visões `Mês` e `Ritmo`: o calendário grande e a constância das últimas semanas.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::Habit;
use estudy_ui_kit::widgets::{card, color_dot, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, RADIUS_CHIP, RADIUS_CONTROL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{Space, column, container, row, space};
use iced::{Alignment, Border, Color, Element, Length};

use super::side::{month_cells, month_head};
use super::state::{HabitsMessage, HabitsState};
use super::view::goal_label;
use super::week::streak_label;
use crate::shared::cards::{filled, tile_heading};

/// Semanas mostradas na constância.
const WEEKS: i64 = 16;

pub(super) fn view_month_tab<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let mut names = row![].spacing(SPACE_1);
    for name in ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"] {
        names = names.push(
            container(shaped_text(
                name,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ))
            .center_x(Length::FillPortion(1)),
        );
    }
    let mut grid = column![names].spacing(SPACE_1);
    for week in month_cells(state.view_year, state.view_month).chunks(7) {
        let mut line = row![].spacing(SPACE_1);
        for slot in week {
            line = line.push(month_day(state, *slot, today, theme));
        }
        grid = grid.push(line);
    }
    let calendar = card(
        column![month_head(state, theme, map_msg), grid].spacing(SPACE_2),
        theme,
    )
    .width(Length::FillPortion(7));

    let mut bars = column![tile_heading(
        Icon::Target,
        CategoryColor::Ochre,
        "Meta do mês",
        None,
        theme,
    )]
    .spacing(SPACE_3);
    for habit in &state.habits {
        bars = bars.push(month_bar(state, habit, today, theme));
    }
    let bars = card(bars, theme).width(Length::FillPortion(4));
    if width < 760.0 {
        column![calendar.width(Length::Fill), bars.width(Length::Fill)]
            .spacing(SPACE_3)
            .into()
    } else {
        row![calendar, bars].spacing(SPACE_3).into()
    }
}

fn month_bar<'a, Message: 'a>(
    state: &HabitsState,
    habit: &'a Habit,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let category = CategoryColor::from_index(habit.color_index);
    let pct = habit.monthly_adherence_pct(state.view_year, state.view_month, today);
    let days = habit.completions_in_month(state.view_year, state.view_month);
    column![
        row![
            color_dot(category.solid(theme)),
            shaped_text(
                habit.title.as_str(),
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            )
            .width(Length::Fill),
            shaped_text(
                format!("{days} dias · {pct}%"),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
        progress_track(f32::from(pct) / 100.0, category.solid(theme), theme),
    ]
    .spacing(SPACE_1)
    .into()
}

/// Um dia do mês com um ponto por hábito feito.
fn month_day<'a, Message: 'a>(
    state: &HabitsState,
    slot: Option<NaiveDate>,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let Some(date) = slot else {
        return space().width(Length::FillPortion(1)).into();
    };
    let mut dots = row![].spacing(3.0);
    for habit in state.habits.iter().filter(|h| h.is_done_on(date)) {
        dots = dots.push(color_dot(
            CategoryColor::from_index(habit.color_index).solid(theme),
        ));
    }
    let current = date == today;
    container(
        column![
            shaped_text(
                date.day().to_string(),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            dots.wrap(),
        ]
        .spacing(SPACE_1),
    )
    .padding([SPACE_1, SPACE_2])
    .width(Length::FillPortion(1))
    .height(Length::Fixed(72.0))
    .clip(true)
    .style(move |_| container::Style {
        border: Border {
            color: theme.accent,
            width: if current { 1.5 } else { 0.0 },
            radius: RADIUS_CONTROL.into(),
        },
        ..filled(theme.surface_soft, RADIUS_CONTROL)
    })
    .into()
}

/// Dias olhados pelo resumo que fica na aba da semana.
const RECENT_DAYS: u16 = 30;

/// Uma linha por hábito com a parte da meta cumprida no último mês.
pub(super) fn view_constancy<'a, Message: 'a>(
    habits: &'a [Habit],
    today: NaiveDate,
    each_day: bool,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut list = column![tile_heading(
        Icon::BarChart3,
        CategoryColor::Sage,
        "Constância em 30 dias",
        None,
        theme,
    )]
    .spacing(SPACE_3);
    for pair in habits.chunks(2) {
        let mut line = row![].spacing(SPACE_4);
        for habit in pair {
            line = line.push(constancy_line(habit, today, each_day, theme));
        }
        for _ in pair.len()..2 {
            line = line.push(space().width(Length::FillPortion(1)));
        }
        list = list.push(line);
    }
    card(list, theme).width(Length::Fill).into()
}

fn constancy_line<'a, Message: 'a>(
    habit: &'a Habit,
    today: NaiveDate,
    each_day: bool,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let color = CategoryColor::from_index(habit.color_index).solid(theme);
    let share = habit.goal_share(today, RECENT_DAYS);
    let head = row![
        shaped_text(
            habit.title.as_str(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .width(Length::Fill),
        shaped_text(
            format!("{:.0}% da meta", share * 100.0),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .align_y(Alignment::Center);
    let mut lines = column![head, progress_track(share, color, theme)]
        .spacing(SPACE_1)
        .width(Length::FillPortion(1));
    if each_day {
        lines = lines.push(day_strip(habit, today, color, theme));
    }
    lines.into()
}

/// Os últimos 30 dias em fila, pintados quando o hábito foi feito.
fn day_strip<'a, Message: 'a>(
    habit: &Habit,
    today: NaiveDate,
    color: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut strip = row![].spacing(3.0);
    for ago in (0..i64::from(RECENT_DAYS)).rev() {
        let done = habit.is_done_on(today - Duration::days(ago));
        let ink = if done { color } else { theme.surface_soft };
        strip = strip.push(
            container(space())
                .width(Length::FillPortion(1))
                .height(Length::Fixed(12.0))
                .style(move |_| filled(ink, 3.0)),
        );
    }
    strip.into()
}

pub(super) fn view_rhythm_tab<'a, Message: 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let columns = if width >= 1400.0 {
        3
    } else if width >= 760.0 {
        2
    } else {
        1
    };
    let mut grid = column![].spacing(SPACE_3);
    for chunk in state.habits.chunks(columns) {
        let mut line = row![].spacing(SPACE_3);
        for habit in chunk {
            line = line.push(rhythm_card(habit, today, theme));
        }
        for _ in chunk.len()..columns {
            line = line.push(space().width(Length::FillPortion(1)));
        }
        grid = grid.push(line);
    }
    grid.into()
}

fn rhythm_card<'a, Message: 'a>(
    habit: &'a Habit,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let category = CategoryColor::from_index(habit.color_index);
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let first = monday - Duration::weeks(WEEKS - 1);
    let mut map = row![].spacing(3.0);
    for week in 0..WEEKS {
        let mut line = column![].spacing(3.0);
        for weekday in 0..7 {
            let day = first + Duration::days(week * 7 + weekday);
            let paint = if habit.is_done_on(day) {
                category.solid(theme)
            } else if day > today {
                theme.card
            } else {
                theme.surface_soft
            };
            line = line.push(
                container(Space::new())
                    .width(Length::Fixed(13.0))
                    .height(Length::Fixed(13.0))
                    .style(move |_| filled(paint, RADIUS_CHIP / 2.0)),
            );
        }
        map = map.push(line);
    }
    let fact = |value: String, label: &'static str| {
        column![
            shaped_text(
                value,
                theme.fs(FONT_SIZE_LG),
                FONT_SERIF_MEDIUM,
                theme.text_primary
            ),
            shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
        .width(Length::FillPortion(1))
    };
    let name = container(
        column![
            shaped_text(
                habit.title.as_str(),
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(
                format!(
                    "{} · {}",
                    goal_label(habit.weekly_goal),
                    streak_label(habit.streak(today))
                ),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_primary,
            ),
        ]
        .spacing(2.0),
    )
    .padding(INSET_CHIP)
    .width(Length::Fill)
    .style(move |_| filled(category.chip(theme), RADIUS_CONTROL));
    card(
        column![
            name,
            container(map).center_x(Length::Fill),
            row![
                fact(habit.longest_run().to_string(), "maior sequência (dias)"),
                fact(habit.completed_dates.len().to_string(), "dias no total"),
            ]
            .spacing(SPACE_2),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::FillPortion(1))
    .into()
}
