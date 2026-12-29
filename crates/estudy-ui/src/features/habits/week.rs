//! Blocos de hoje e a grade da semana.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Habit, Streak};
use estudy_ui_kit::widgets::{card, hairline_divider, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, RADIUS_CONTROL, RADIUS_PANEL, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_5,
};
use iced::widget::{Space, button, column, container, row, space, text};
use iced::{Alignment, Border, Length};

use super::ideas::{Idea, icon_for, missing};
use super::state::{HabitsMessage, HabitsState};
use super::view::{View, extra_for_goals, goal_label};
use crate::shared::cards::filled;
use crate::shared::hover::{icon_tile, lift};
use crate::shared::month_name_pt;

pub(super) const WEEKDAYS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
/// Largura mínima de um bloco de hoje, a altura dele e o lado do círculo.
const TILE_FROM: f32 = 190.0;
const TILE: f32 = 62.0;
const CIRCLE: f32 = 34.0;
/// Altura de uma linha da semana, no mínimo e no máximo.
const ROW: [f32; 2] = [46.0, 84.0];
/// Lado do círculo de um dia.
const MARK: f32 = 26.0;
/// Título do cartão com o espaço abaixo.
pub(super) const HEAD: f32 = 42.0;
/// Nomes dos dias com o espaço abaixo.
const NAMES: f32 = 46.0;
/// Linha `Adicionar` no pé da semana.
const MORE: f32 = 58.0;
/// Largura de uma sugestão no pé da semana; aparecem até quatro.
const CHIP: f32 = 128.0;
/// Abaixo disto os dias ficam mais juntos.
const NARROW: f32 = 620.0;

/// Como a visão da semana usa a altura da janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fit {
    /// Altura de uma linha da semana.
    row: f32,
    /// Altura do cartão da semana, quando ele vai até o fim da janela.
    week: Option<f32>,
    /// Tudo cabe sem rolar.
    pub(super) fills: bool,
    /// Sobra altura para a meta do mês.
    pub(super) with_goals: bool,
}

impl Fit {
    pub(super) fn new(state: &HabitsState, width: f32, height: f32, theme: EstudyTheme) -> Self {
        let more = if missing(state).next().is_some() {
            theme.fs(MORE)
        } else {
            0.0
        };
        let today = today_height(state.habits.len(), width, theme);
        let fixed = SPACE_5 * 2.0 + theme.fs(HEAD + NAMES) + more;
        Self::split(
            state.habits.len(),
            height - today - SPACE_3,
            fixed,
            extra_for_goals(state, theme),
            theme.fs(ROW[0]),
        )
    }

    /// Reparte a altura: primeiro as linhas, depois a meta do mês, por fim linhas mais altas.
    fn split(habits: usize, height: f32, fixed: f32, goals: f32, smallest: f32) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let lines = habits.max(1) as f32;
        let needed = fixed + lines * smallest;
        if height < needed {
            return Self {
                row: smallest,
                week: None,
                fills: false,
                with_goals: false,
            };
        }
        let with_goals = height >= needed + goals;
        let week = if with_goals { height - goals } else { height };
        Self {
            row: ((week - fixed) / lines).clamp(smallest, ROW[1].max(smallest)),
            week: Some(week),
            fills: true,
            with_goals,
        }
    }
}

/// Blocos por linha, repartidos para a última não ficar com um só.
fn tile_columns(width: f32, habits: usize) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let most = ((width - SPACE_5 * 2.0) / TILE_FROM) as usize;
    let lines = habits.div_ceil(most.clamp(1, 6)).max(1);
    habits.div_ceil(lines).max(1)
}

fn today_height(habits: usize, width: f32, theme: EstudyTheme) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let lines = habits.div_ceil(tile_columns(width, habits)) as f32;
    SPACE_5 * 2.0 + theme.fs(HEAD) + lines * (theme.fs(TILE) + SPACE_2) - SPACE_2
}

/// Título de cartão com uma anotação discreta à direita.
pub(super) fn heading<'a>(
    icon: Icon,
    category: CategoryColor,
    title: impl text::IntoFragment<'a>,
    aside: View<'a>,
    theme: EstudyTheme,
) -> View<'a> {
    let title = shaped_text(
        title,
        theme.fs(FONT_SIZE_MD),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    );
    let line = row![
        icon_tile(icon, category, 30.0, theme),
        title.width(Length::Fill),
        aside
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    container(line)
        .height(Length::Fixed(theme.fs(HEAD) - SPACE_3))
        .center_y(Length::Shrink)
        .into()
}

pub(super) fn note<'a>(content: impl text::IntoFragment<'a>, theme: EstudyTheme) -> View<'a> {
    shaped_text(content, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted).into()
}

/// Seta de avançar ou voltar; sem mensagem, fica apagada.
pub(super) fn arrow<'a>(
    icon: Icon,
    on_press: Option<HabitsMessage>,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = if on_press.is_some() {
        theme.text_primary
    } else {
        theme.surface_soft
    };
    button(icon_svg(icon, 16.0, ink))
        .on_press_maybe(on_press)
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

/// Sequência em palavras quando já vale contar; antes disso, a semana.
fn progress_note(habit: &Habit, today: NaiveDate) -> String {
    match habit.streak(today) {
        Streak::Days(days @ 2..) => format!("{days} dias seguidos"),
        Streak::Weeks(weeks @ 2..) => format!("{weeks} semanas na meta"),
        _ => format!(
            "{} de {} na semana",
            habit.completions_in_week(today),
            habit.weekly_goal
        ),
    }
}

/// Os hábitos de hoje, um bloco de um clique cada.
pub(super) fn view_today(
    state: &HabitsState,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
) -> View<'_> {
    let columns = tile_columns(width, state.habits.len());
    let (done, total) = state.today_progress(today);
    let said = note(format!("{done} de {total} feitos"), theme);
    let head = heading(Icon::Flame, CategoryColor::Coral, "Hoje", said, theme);
    let mut grid = column![].spacing(SPACE_2);
    for chunk in state.habits.chunks(columns) {
        let mut line = row![].spacing(SPACE_2);
        for habit in chunk {
            line = line.push(today_tile(habit, today, theme));
        }
        grid = grid.push(line);
    }
    card(column![head, grid].spacing(SPACE_3), theme)
        .width(Length::Fill)
        .into()
}

fn today_tile(habit: &Habit, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let category = CategoryColor::from_index(habit.color_index);
    let done = habit.is_done_on(today);
    let paint = category.solid(theme);
    let (icon, ink) = if done {
        (Icon::Check, category.chip(theme))
    } else {
        (icon_for(&habit.title), paint)
    };
    let circle = container(icon_svg(icon, 18.0, ink))
        .center(Length::Fixed(CIRCLE))
        .style(move |_| container::Style {
            background: done.then(|| paint.into()),
            border: Border {
                color: paint,
                width: 1.8,
                radius: RADIUS_PILL.into(),
            },
            ..container::Style::default()
        });
    let name = shaped_text(
        habit.title.as_str(),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )
    .wrapping(text::Wrapping::None);
    let said = shaped_text(
        progress_note(habit, today),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS,
        paint,
    )
    .wrapping(text::Wrapping::None);
    let words = container(column![name, said])
        .width(Length::Fill)
        .clip(true);
    let face = row![circle, words]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    let tile = button(container(face).center_y(Length::Fill))
        .on_press(HabitsMessage::ToggleHabitDate {
            habit_id: habit.id,
            date: today,
        })
        .padding([0.0, INSET_CHIP[1]])
        .width(Length::Fill)
        .height(Length::Fixed(theme.fs(TILE)))
        .style(move |_, _| button::Style {
            background: Some(category.chip(theme).into()),
            border: Border {
                radius: RADIUS_PANEL.into(),
                ..Border::default()
            },
            ..button::Style::default()
        });
    container(lift(tile, RADIUS_PANEL, theme))
        .width(Length::FillPortion(1))
        .into()
}

/// Círculo de um dia: cheio quando feito, contorno quando não.
pub(super) fn day_mark<'a>(done: bool, category: CategoryColor, theme: EstudyTheme) -> View<'a> {
    let paint = category.solid(theme);
    let inner: View<'a> = if done {
        icon_svg(Icon::Check, 14.0, category.chip(theme))
    } else {
        Space::new().into()
    };
    container(inner)
        .center(Length::Fixed(MARK))
        .style(move |_| container::Style {
            background: done.then(|| paint.into()),
            border: Border {
                color: if done {
                    paint
                } else {
                    theme.text_muted.scale_alpha(0.5)
                },
                width: 1.5,
                radius: RADIUS_PILL.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn week_range(start: NaiveDate) -> String {
    let end = start + Duration::days(6);
    let (from, to) = (month_name_pt(start.month()), month_name_pt(end.month()));
    if from == to {
        format!("{} a {} de {to}", start.day(), end.day())
    } else {
        format!("{} de {from} a {} de {to}", start.day(), end.day())
    }
}

pub(super) fn view_week(
    state: &HabitsState,
    today: NaiveDate,
    (width, fit): (f32, Fit),
    theme: EstudyTheme,
) -> View<'_> {
    let ahead = state.week_start + Duration::days(7) <= today;
    let pager = row![
        arrow(Icon::ChevronLeft, Some(HabitsMessage::ShiftWeek(-1)), theme),
        note(week_range(state.week_start), theme),
        arrow(
            Icon::ChevronRight,
            ahead.then_some(HabitsMessage::ShiftWeek(1)),
            theme
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let head = heading(
        Icon::Calendar,
        CategoryColor::Sage,
        "A semana",
        pager.into(),
        theme,
    );
    let day_width = if width < NARROW { 34.0 } else { 46.0 };
    let mut names = row![space().width(Length::Fill)].align_y(Alignment::Center);
    for (offset, name) in (0_i64..).zip(WEEKDAYS) {
        let day = state.week_start + Duration::days(offset);
        let ink = if day == today {
            theme.text_primary
        } else {
            theme.text_muted
        };
        let number = day.day().to_string();
        names = names.push(
            column![
                shaped_text(name, theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
                shaped_text(number, theme.fs(FONT_SIZE_XS), FONT_SANS_SEMIBOLD, ink),
            ]
            .width(Length::Fixed(day_width))
            .align_x(Alignment::Center),
        );
    }
    let names = container(names.push(space().width(Length::Fixed(COUNT))))
        .padding([0.0, SPACE_2])
        .height(Length::Fixed(theme.fs(NAMES) - SPACE_2));
    let open = state.open_habit().map(|h| h.id);
    let mut lines = column![];
    for habit in &state.habits {
        let line = week_row(habit, (state.week_start, today), day_width, theme);
        let paint = if Some(habit.id) == open {
            theme.surface_soft
        } else {
            theme.card
        };
        lines = lines.push(
            container(line)
                .padding([0.0, SPACE_2])
                .center_y(Length::Fixed(fit.row))
                .style(move |_| filled(paint, RADIUS_PANEL)),
        );
    }
    let mut grid = column![head, column![names, lines].spacing(SPACE_2)].spacing(SPACE_3);
    if fit.fills {
        grid = grid.push(space().height(Length::Fill));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let chips = ((width - SPACE_5 * 2.0 - CHIP) / theme.fs(CHIP)).clamp(1.0, 4.0) as usize;
    let ideas: Vec<_> = missing(state).take(chips).collect();
    if !ideas.is_empty() {
        grid = grid.push(more(&ideas, theme));
    }
    card(grid, theme)
        .width(Length::Fill)
        .height(fit.week.map_or(Length::Shrink, Length::Fixed))
        .into()
}

/// Largura de `4/6` no fim da linha.
const COUNT: f32 = 44.0;

fn week_row(
    habit: &Habit,
    (week_start, today): (NaiveDate, NaiveDate),
    day_width: f32,
    theme: EstudyTheme,
) -> View<'_> {
    let category = CategoryColor::from_index(habit.color_index);
    let detail = if habit.subtitle.is_empty() {
        goal_label(habit.weekly_goal)
    } else {
        habit.subtitle.clone()
    };
    let words = column![
        shaped_text(
            habit.title.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .wrapping(text::Wrapping::None),
        shaped_text(detail, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted)
            .wrapping(text::Wrapping::None),
    ];
    let name = row![
        icon_tile(icon_for(&habit.title), category, 32.0, theme),
        container(words).width(Length::Fill).clip(true),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    let name = button(name)
        .on_press(HabitsMessage::Open(habit.id))
        .padding(0.0)
        .width(Length::Fill)
        .style(|_, _| button::Style::default());
    let mut line = row![name].align_y(Alignment::Center);
    for offset in 0..7 {
        let day = week_start + Duration::days(offset);
        line = line.push(day_cell(habit, (day, today), day_width, theme));
    }
    let done = habit.completions_in_week(week_start + Duration::days(6));
    let ink = if done >= habit.weekly_goal {
        theme.success
    } else {
        theme.text_primary
    };
    let count = shaped_text(
        format!("{done}/{}", habit.weekly_goal),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_SEMIBOLD,
        ink,
    );
    line.push(container(count).align_right(Length::Fixed(COUNT)))
        .into()
}

/// Um dia de um hábito; o que ainda não chegou não se marca.
fn day_cell<'a>(
    habit: &Habit,
    (day, today): (NaiveDate, NaiveDate),
    width: f32,
    theme: EstudyTheme,
) -> View<'a> {
    if day > today {
        let ink = theme.text_muted.scale_alpha(0.35);
        let dot = container(Space::new())
            .width(Length::Fixed(5.0))
            .height(Length::Fixed(5.0))
            .style(move |_| filled(ink, RADIUS_PILL));
        return container(dot).center_x(Length::Fixed(width)).into();
    }
    let category = CategoryColor::from_index(habit.color_index);
    let mark = day_mark(habit.is_done_on(day), category, theme);
    button(container(mark).center_x(Length::Fill))
        .on_press(HabitsMessage::ToggleHabitDate {
            habit_id: habit.id,
            date: day,
        })
        .padding([SPACE_2, 0.0])
        .width(Length::Fixed(width))
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_CONTROL.into();
            style
        })
        .into()
}

/// Sugestões que faltam, para criar sem escrever.
fn more<'a>(ideas: &[(usize, &'static Idea)], theme: EstudyTheme) -> View<'a> {
    let mut line = row![note("Adicionar", theme)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    for (index, idea) in ideas {
        let category = CategoryColor::from_index(idea.color_index);
        let ink = category.solid(theme);
        let face = row![
            icon_svg(icon_for(idea.title), 14.0, ink),
            shaped_text(idea.title, theme.fs(FONT_SIZE_SM), FONT_SANS, ink)
                .wrapping(text::Wrapping::None),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
        let chip = button(face)
            .on_press(HabitsMessage::AddIdea(*index))
            .padding([SPACE_1, SPACE_3])
            .style(move |_, _| button::Style {
                background: Some(category.chip(theme).into()),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            });
        line = line.push(lift(chip, RADIUS_PILL, theme));
    }
    column![
        hairline_divider(theme),
        container(line).width(Length::Fill).clip(true)
    ]
    .spacing(SPACE_3)
    .into()
}

#[cfg(test)]
mod tests {
    use super::{Fit, tile_columns};

    #[test]
    fn the_week_takes_the_spare_height_and_then_makes_room_for_the_goals() {
        let small = Fit::split(4, 300.0, 200.0, 240.0, 50.0);
        assert!(!small.fills && !small.with_goals && small.week.is_none());

        let fits = Fit::split(4, 480.0, 200.0, 240.0, 50.0);
        assert!(fits.fills && !fits.with_goals);
        assert!((fits.row - 70.0).abs() < 0.01);

        let tall = Fit::split(4, 700.0, 200.0, 240.0, 50.0);
        assert!(tall.with_goals && tall.week == Some(460.0));

        let huge = Fit::split(2, 1200.0, 200.0, 240.0, 50.0);
        assert!((huge.row - 84.0).abs() < 0.01);
    }

    #[test]
    fn todays_tiles_never_leave_one_alone_in_the_last_line() {
        assert_eq!(tile_columns(900.0, 4), 4);
        assert_eq!(tile_columns(900.0, 5), 3);
        assert_eq!(tile_columns(900.0, 9), 3);
        assert_eq!(tile_columns(200.0, 3), 1);
        assert_eq!(tile_columns(900.0, 0), 1);
    }
}
