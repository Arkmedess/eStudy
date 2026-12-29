//! Histórico: o calendário do mês, o dia aberto e a meta do mês.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{Habit, days_in_month};
use estudy_ui_kit::widgets::{card, icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PANEL, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_5,
};
use iced::widget::{Space, button, column, container, row, space, stack, text, tooltip};
use iced::{Alignment, Border, Color, Length};

use super::ideas::icon_for;
use super::sheet::weekday_bars;
use super::state::{HabitsMessage, HabitsState};
use super::view::View;
use super::week::{HEAD, WEEKDAYS, arrow, day_mark, heading, note};
use crate::shared::cards::{choice_pill, filled};
use crate::shared::hover::{icon_tile, lift, name_tip};
use crate::shared::month_name_pt;

/// Altura de um dia quando o calendário rola com a página.
const DAY: f32 = 78.0;
/// Linha de um hábito na meta do mês.
const GOAL_ROW: f32 = 46.0;
/// A partir desta altura os dias têm desenhos maiores.
const TALL_FROM: f32 = 800.0;
/// Barras dos dias da semana, no mínimo e no máximo.
const BARS: [f32; 2] = [60.0, 180.0];
/// Desenhos que cabem em um dia; o resto se vê ao abrir o dia.
const DRAWN: usize = 8;

/// Dias do mês em semanas de segunda a domingo; as sobras ficam vazias.
fn month_cells(year: i32, month: u32) -> Vec<Option<NaiveDate>> {
    let lead = NaiveDate::from_ymd_opt(year, month, 1)
        .map_or(0, |d| d.weekday().num_days_from_monday() as usize);
    let mut cells = vec![None; lead];
    cells.extend((1..=days_in_month(year, month)).map(|d| NaiveDate::from_ymd_opt(year, month, d)));
    cells.resize(cells.len().div_ceil(7) * 7, None);
    cells
}

fn capitalized(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// O mês inteiro; com altura, as semanas repartem a janela.
pub(super) fn view_calendar(
    state: &HabitsState,
    today: NaiveDate,
    height: Option<f32>,
    theme: EstudyTheme,
) -> container::Container<'_, HabitsMessage> {
    let mut names = row![].spacing(SPACE_2);
    for name in WEEKDAYS {
        names = names.push(container(note(name, theme)).center_x(Length::FillPortion(1)));
    }
    let mark = if height.is_some_and(|height| height >= TALL_FROM) {
        28.0
    } else {
        20.0
    };
    let row_height = if height.is_some() {
        Length::Fill
    } else {
        Length::Fixed(theme.fs(DAY))
    };
    let mut grid = column![names].spacing(SPACE_2);
    for week in month_cells(state.view_year, state.view_month).chunks(7) {
        let mut line = row![].spacing(SPACE_2).height(row_height);
        for slot in week {
            let cell: View<'_> = match slot {
                Some(date) => month_day(state, (*date, today), mark, theme),
                None => space().into(),
            };
            line = line.push(container(cell).width(Length::FillPortion(1)));
        }
        grid = grid.push(line);
    }
    let page = column![calendar_head(state, today, theme), grid].spacing(SPACE_3);
    card(page, theme).height(height.map_or(Length::Shrink, Length::Fixed))
}

fn calendar_head(state: &HabitsState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let shown = (state.view_year, state.view_month);
    let ahead = shown < (today.year(), today.month());
    let mut title = capitalized(month_name_pt(state.view_month));
    if state.view_year != today.year() {
        title = format!("{title} de {}", state.view_year);
    }
    let mut line = row![
        icon_tile(Icon::Calendar, CategoryColor::Slate, 30.0, theme),
        arrow(
            Icon::ChevronLeft,
            Some(HabitsMessage::ShiftMonth(-1)),
            theme
        ),
        shaped_text(
            title,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        arrow(
            Icon::ChevronRight,
            ahead.then_some(HabitsMessage::ShiftMonth(1)),
            theme
        ),
        space().width(Length::Fill),
        choice_pill(
            "Todos",
            state.only.is_none(),
            HabitsMessage::ShowOnly(None),
            theme,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    for habit in &state.habits {
        line = line.push(filter_chip(habit, state.only == Some(habit.id), theme));
    }
    container(line)
        .height(Length::Fixed(theme.fs(HEAD) - SPACE_3))
        .width(Length::Fill)
        .clip(true)
        .into()
}

fn filter_chip(habit: &Habit, on: bool, theme: EstudyTheme) -> View<'_> {
    let category = CategoryColor::from_index(habit.color_index);
    let (ink, paint) = if on {
        (category.chip(theme), category.solid(theme))
    } else {
        (category.solid(theme), category.chip(theme))
    };
    let next = if on { None } else { Some(habit.id) };
    let chip = button(icon_svg(icon_for(&habit.title), 16.0, ink))
        .on_press(HabitsMessage::ShowOnly(next))
        .padding([SPACE_1 + 2.0, SPACE_3])
        .style(move |_, _| button::Style {
            background: Some(paint.into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..button::Style::default()
        });
    name_tip(
        lift(chip, RADIUS_PILL, theme),
        habit.title.as_str(),
        tooltip::Position::Bottom,
        theme,
    )
}

/// Um dia do mês com o desenho de cada hábito feito.
fn month_day<'a>(
    state: &HabitsState,
    (date, today): (NaiveDate, NaiveDate),
    mark: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let future = date > today;
    let open = date == state.day.min(today);
    let done = state.habits.iter().filter(|h| h.is_done_on(date));
    let mut marks = row![].spacing(GAP);
    for habit in done
        .filter(|h| state.only.is_none_or(|id| h.id == id))
        .take(DRAWN)
    {
        marks = marks.push(small_mark(habit, state.only.is_some(), mark, theme));
    }
    let (font, ink) = if future {
        (FONT_SANS, theme.text_muted)
    } else if date == today {
        (FONT_SANS_SEMIBOLD, theme.accent)
    } else {
        (FONT_SANS_MEDIUM, theme.text_primary)
    };
    let number = shaped_text(date.day().to_string(), theme.fs(FONT_SIZE_SM), font, ink);
    let marks = marks.wrap().vertical_spacing(GAP);
    let face = column![number, space().height(Length::Fill), marks];
    let paint = if future {
        theme.card
    } else {
        theme.surface_soft
    };
    let edge = if open {
        theme.accent
    } else if future {
        theme.surface_soft
    } else {
        Color::TRANSPARENT
    };
    button(face)
        .on_press_maybe((!future).then_some(HabitsMessage::OpenDay(date)))
        .padding([SPACE_1 + 2.0, SPACE_2])
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if hovered { theme.card_hover } else { paint }.into()),
                border: Border {
                    color: edge,
                    width: 1.5,
                    radius: RADIUS_CONTROL.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

const GAP: f32 = 3.0;

/// Desenho do hábito; sozinho no calendário, ocupa a largura do dia.
fn small_mark<'a>(habit: &Habit, alone: bool, side: f32, theme: EstudyTheme) -> View<'a> {
    let category = CategoryColor::from_index(habit.color_index);
    let paint = category.chip(theme);
    let icon = icon_svg(icon_for(&habit.title), side - 6.0, category.solid(theme));
    let width = if alone {
        Length::Fill
    } else {
        Length::Fixed(side)
    };
    container(icon)
        .center_x(width)
        .center_y(Length::Fixed(side))
        .style(move |_| filled(paint, RADIUS_CHIP))
        .into()
}

/// O dia aberto no calendário, para marcar o que ficou esquecido.
pub(super) fn view_day(state: &HabitsState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let day = state.day.min(today);
    let name = format!("{} de {}", day.day(), month_name_pt(day.month()));
    let title = if day == today {
        format!("Hoje, {name}")
    } else {
        name
    };
    let (done, total) = state.today_progress(day);
    let said = note(format!("{done} de {total}"), theme);
    let head = heading(Icon::Check, CategoryColor::Sage, title, said, theme);
    let mut list = column![];
    for habit in &state.habits {
        let category = CategoryColor::from_index(habit.color_index);
        let title = shaped_text(
            habit.title.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        )
        .wrapping(text::Wrapping::None);
        let line = row![
            icon_tile(icon_for(&habit.title), category, 30.0, theme),
            container(title).width(Length::Fill).clip(true),
            day_mark(habit.is_done_on(day), category, theme),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
        list = list.push(
            button(line)
                .on_press(HabitsMessage::ToggleHabitDate {
                    habit_id: habit.id,
                    date: day,
                })
                .padding([SPACE_1 + 2.0, SPACE_1])
                .width(Length::Fill)
                .style(move |_, status| {
                    let mut style = theme.subtle_button_style(status);
                    style.border.radius = RADIUS_PANEL.into();
                    style
                }),
        );
    }
    card(column![head, list].spacing(SPACE_2), theme)
        .width(Length::Fill)
        .into()
}

/// Os dias da semana em que mais se faz o que está no calendário, quando sobra altura.
pub(super) fn view_weekdays(
    state: &HabitsState,
    height: f32,
    theme: EstudyTheme,
) -> Option<View<'_>> {
    let habits = state.habits.len();
    let day = SPACE_5 * 2.0
        + theme.fs(HEAD)
        + theme.fs(GOAL_ROW) * f32::from(u8::try_from(habits).unwrap_or(u8::MAX));
    let around = SPACE_5 * 2.0 + theme.fs(HEAD) + SPACE_3 * 2.0 + theme.fs(20.0);
    let spare = height - day - goals_height(habits, theme) - around - SPACE_5;
    if spare < BARS[0] {
        return None;
    }
    let only = state.habits.iter().find(|h| Some(h.id) == state.only);
    let mut counts = [0_u16; 7];
    for habit in state
        .habits
        .iter()
        .filter(|h| only.is_none_or(|o| o.id == h.id))
    {
        for (sum, count) in counts.iter_mut().zip(habit.weekday_counts()) {
            *sum = sum.saturating_add(count);
        }
    }
    let category = only.map_or(CategoryColor::Sage, |h| {
        CategoryColor::from_index(h.color_index)
    });
    let title = "Em que dias você mais faz";
    let head = heading(Icon::BarChart3, category, title, space().into(), theme);
    let bars = weekday_bars(counts, category, spare.min(BARS[1]), theme);
    let block = card(column![head, bars].spacing(SPACE_3), theme);
    Some(block.width(Length::Fill).into())
}

/// Altura do cartão da meta do mês.
pub(super) fn goals_height(habits: usize, theme: EstudyTheme) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let lines = habits as f32;
    SPACE_5 * 2.0 + theme.fs(HEAD) + lines * theme.fs(GOAL_ROW)
}

/// Mês anterior ao informado.
fn month_before(year: i32, month: u32) -> (i32, u32) {
    if month == 1 {
        (year - 1, 12)
    } else {
        (year, month - 1)
    }
}

/// Quanto da meta do mês já foi feito; o traço marca onde o mês anterior terminou.
pub(super) fn view_goals(state: &HabitsState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let shown = match state.tab {
        super::HabitsTab::Week => (today.year(), today.month()),
        super::HabitsTab::History => (state.view_year, state.view_month),
    };
    let before = month_before(shown.0, shown.1);
    let compared = state
        .habits
        .iter()
        .any(|h| h.completions_in_month(before.0, before.1) > 0);
    let said: View<'_> = if compared {
        let short: String = month_name_pt(before.1).chars().take(3).collect();
        note(format!("{short}. no traço"), theme)
    } else {
        space().into()
    };
    let head = heading(
        Icon::Target,
        CategoryColor::Ochre,
        "Meta do mês",
        said,
        theme,
    );
    let mut list = column![];
    for habit in &state.habits {
        list = list.push(goal_row(habit, shown, before, theme));
    }
    card(column![head, list].spacing(SPACE_3), theme)
        .width(Length::Fill)
        .into()
}

fn goal_row(habit: &Habit, shown: (i32, u32), before: (i32, u32), theme: EstudyTheme) -> View<'_> {
    let category = CategoryColor::from_index(habit.color_index);
    let (done, share) = month_share(habit, shown);
    let goal = habit.month_goal(shown.0, shown.1);
    let (_, past) = month_share(habit, before);
    let name = shaped_text(
        habit.title.as_str(),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )
    .wrapping(text::Wrapping::None);
    let words = row![
        container(name).width(Length::Fill).clip(true),
        shaped_text(
            format!("{done} de {goal} dias"),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let track = container(progress_track(share, category.solid(theme), theme))
        .center_y(Length::Fixed(TICK));
    let bar = stack![track, tick(past, theme)];
    let line = row![
        icon_tile(icon_for(&habit.title), category, 30.0, theme),
        column![words, bar].spacing(2.0).width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    button(container(line).center_y(Length::Fill))
        .on_press(HabitsMessage::Open(habit.id))
        .padding([0.0, SPACE_1])
        .height(Length::Fixed(theme.fs(GOAL_ROW)))
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_PANEL.into();
            style
        })
        .into()
}

/// Dias feitos no mês e a parte da meta, de 0 a 1.
fn month_share(habit: &Habit, (year, month): (i32, u32)) -> (u32, f32) {
    let done = habit.completions_in_month(year, month);
    let goal = habit.month_goal(year, month).max(1);
    #[allow(clippy::cast_precision_loss)]
    let share = (done as f32 / goal as f32).min(1.0);
    (done, share)
}

/// Altura do traço, um pouco maior que a barra.
const TICK: f32 = 14.0;

fn tick<'a>(share: f32, theme: EstudyTheme) -> View<'a> {
    if share <= 0.0 {
        return space().into();
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let before = ((share * 1000.0) as u16).clamp(1, 999);
    let line = container(Space::new())
        .width(Length::Fixed(2.0))
        .height(Length::Fixed(TICK))
        .style(move |_| filled(theme.text_primary.scale_alpha(0.6), 1.0));
    row![
        space().width(Length::FillPortion(before)),
        line,
        space().width(Length::FillPortion(1000 - before)),
    ]
    .into()
}

#[cfg(test)]
mod tests {
    use super::{month_before, month_cells};

    #[test]
    fn the_month_starts_under_its_weekday() {
        // Dezembro de 2026 começa numa terça.
        let cells = month_cells(2026, 12);
        assert_eq!(
            (cells.len(), cells[0].is_none(), cells[1].is_some()),
            (35, true, true)
        );
        assert_eq!(month_before(2026, 1), (2025, 12));
    }
}
