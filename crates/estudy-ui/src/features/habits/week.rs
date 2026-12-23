//! Blocos de hoje e a grade da semana.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Habit, HabitActivity, Streak};
use estudy_ui_kit::widgets::{card, color_dot, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, RADIUS_CONTROL, RADIUS_PANEL, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Space, button, column, container, row, space};
use iced::{Alignment, Border, Element, Length};

use super::state::{HabitsMessage, HabitsState};
use super::view::goal_label;
use crate::shared::cards::{badge, filled, tile_heading};
use crate::shared::hover::lift;
use crate::shared::month_name_pt;

/// Largura mínima de um bloco de hoje.
const TILE_FROM: f32 = 210.0;
/// Semanas anteriores resumidas ao lado do nome, e a largura delas.
const PAST_WEEKS: i64 = 8;
const PAST_WIDTH: f32 = 124.0;
/// Largura a partir da qual o resumo das semanas cabe na linha.
const PAST_FROM: f32 = 820.0;

/// Medidas da aba, que crescem quando sobra altura na janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Scale {
    /// Altura de um bloco de hoje.
    tile: f32,
    /// Altura de uma linha da semana.
    row: f32,
    /// Lado da célula de um dia.
    day: f32,
    /// Lado do círculo de marcação.
    mark: f32,
}

impl Scale {
    /// Reparte entre os hábitos a altura que os outros blocos não usam.
    #[allow(clippy::cast_precision_loss)]
    pub(super) fn for_height(height: f32, habits: usize) -> Self {
        let habits = habits.max(1);
        let others = 440.0 + 60.0 * habits.div_ceil(2) as f32 + 80.0 * habits.div_ceil(4) as f32;
        let row = ((height - others) / habits as f32).clamp(38.0, 80.0);
        let growth = (row - 38.0) / 42.0;
        let mark = 26.0 + 10.0 * growth;
        Self {
            tile: 72.0 + 20.0 * growth,
            row,
            // O botão estica o círculo até a sua largura: a célula é o círculo mais o recuo.
            day: mark + 2.0 * SPACE_1,
            mark,
        }
    }

    /// Há folga para mostrar os 30 dias um a um.
    pub(super) fn is_roomy(self) -> bool {
        self.row > 56.0
    }
}
/// Abaixo disto os dias ficam mais juntos.
const NARROW: f32 = 620.0;
const WEEKDAYS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];

/// Sequência em palavras; vazia enquanto não há o que contar.
pub(super) fn streak_label(streak: Streak) -> String {
    match streak {
        Streak::Days(0) | Streak::Weeks(0) => "comece hoje".to_string(),
        Streak::Days(1) => "1 dia seguido".to_string(),
        Streak::Days(n) => format!("{n} dias seguidos"),
        Streak::Weeks(1) => "1 semana na meta".to_string(),
        Streak::Weeks(n) => format!("{n} semanas na meta"),
    }
}

/// De onde o hábito pode ser marcado sozinho.
pub(super) fn link_hint(habit: &Habit) -> Option<(Icon, &'static str)> {
    if habit.follows(HabitActivity::Reading) {
        Some((Icon::BookOpen, "marca pela Leitura"))
    } else if habit.follows(HabitActivity::Study("")) {
        Some((Icon::GraduationCap, "marca pelos Estudos"))
    } else {
        None
    }
}

/// Os hábitos de hoje, um bloco de um clique cada.
pub(super) fn view_today<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    (width, scale): (f32, Scale),
    theme: EstudyTheme,
    map_msg: &impl Fn(HabitsMessage) -> Message,
) -> Element<'a, Message> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let columns = ((width / TILE_FROM) as usize).clamp(1, 4);
    let (done, total) = state.today_progress(today);
    let head = row![
        container(tile_heading(
            Icon::Flame,
            CategoryColor::Coral,
            "Hoje",
            None,
            theme
        ))
        .width(Length::Fill),
        badge(
            format!("{done} de {total} feitos"),
            CategoryColor::Sage.solid(theme),
            CategoryColor::Sage.chip(theme),
            theme,
        ),
    ]
    .align_y(Alignment::Center);
    let mut grid = column![head].spacing(SPACE_2);
    for chunk in state.habits.chunks(columns) {
        let mut line = row![].spacing(SPACE_2);
        for habit in chunk {
            let toggle = map_msg(HabitsMessage::ToggleHabitDate {
                habit_id: habit.id,
                date: today,
            });
            line = line.push(today_tile(habit, today, toggle, scale, theme));
        }
        for _ in chunk.len()..columns {
            line = line.push(space().width(Length::FillPortion(1)));
        }
        grid = grid.push(line);
    }
    card(grid, theme).width(Length::Fill).into()
}

fn today_tile<'a, Message: Clone + 'a>(
    habit: &'a Habit,
    today: NaiveDate,
    on_press: Message,
    scale: Scale,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let category = CategoryColor::from_index(habit.color_index);
    let done = habit.is_done_on(today);
    let mut detail = streak_label(habit.streak(today));
    if habit.weekly_goal < 7 {
        let week = format!("{}/{}", habit.completions_in_week(today), habit.weekly_goal);
        // Sem semana fechada ainda, "comece hoje" contradiz um bloco já marcado.
        detail = match habit.streak(today) {
            Streak::Weeks(0) => format!("{week} na semana"),
            _ => format!("{week} · {detail}"),
        };
    }
    let mut text = column![
        shaped_text(
            habit.title.as_str(),
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        shaped_text(
            detail,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_primary
        ),
    ]
    .spacing(2.0)
    .width(Length::Fill);
    let note = link_hint(habit).map_or_else(
        || {
            // Só o começo do detalhe cabe no bloco; a semana mostra inteiro.
            let short = habit.subtitle.split(" · ").next().unwrap_or_default();
            (None, short.to_string())
        },
        |(icon, hint)| (Some(icon), hint.to_string()),
    );
    let mut foot = row![].spacing(SPACE_1).align_y(Alignment::Center);
    if let Some(icon) = note.0 {
        foot = foot.push(icon_svg(icon, 11.0, category.solid(theme)));
    }
    let foot_text = if note.1.is_empty() {
        goal_label(habit.weekly_goal)
    } else {
        note.1
    };
    text = text.push(foot.push(shaped_text(
        foot_text,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        category.solid(theme),
    )));
    let tile = button(
        row![check_mark(done, category, scale.mark, theme), text]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
    )
    .on_press(on_press)
    .padding(INSET_CHIP)
    .width(Length::FillPortion(1))
    .height(Length::Fixed(scale.tile))
    .clip(true)
    .style(move |_, _| button::Style {
        background: Some(category.chip(theme).into()),
        text_color: theme.text_primary,
        border: Border {
            radius: RADIUS_PANEL.into(),
            ..Border::default()
        },
        ..button::Style::default()
    });
    lift(tile, RADIUS_PANEL, theme)
}

/// Círculo de marcação desenhado; quem clica é o bloco ou a célula em volta.
fn check_mark<'a, Message: 'a>(
    done: bool,
    category: CategoryColor,
    side: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let paint = category.solid(theme);
    let inner: Element<'a, Message> = if done {
        icon_svg(Icon::Check, side * 0.56, theme.on_accent)
    } else {
        Space::new().into()
    };
    container(inner)
        .center_x(Length::Fixed(side))
        .center_y(Length::Fixed(side))
        .style(move |_| container::Style {
            border: Border {
                color: paint,
                width: 1.5,
                radius: RADIUS_PILL.into(),
            },
            ..filled(if done { paint } else { theme.card }, RADIUS_PILL)
        })
        .into()
}

pub(super) fn view_week<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    (width, scale): (f32, Scale),
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let end = state.week_start + Duration::days(6);
    let range = if state.week_start.month() == end.month() {
        format!(
            "{} a {} de {}",
            state.week_start.day(),
            end.day(),
            month_name_pt(end.month())
        )
    } else {
        format!(
            "{} de {} a {} de {}",
            state.week_start.day(),
            month_name_pt(state.week_start.month()),
            end.day(),
            month_name_pt(end.month())
        )
    };
    let arrow = |icon, delta| {
        button(icon_svg(icon, 14.0, theme.text_muted))
            .on_press(map_msg(HabitsMessage::ShiftWeek(delta)))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    let head = row![
        container(tile_heading(
            Icon::Calendar,
            CategoryColor::Sage,
            "A semana",
            None,
            theme
        ))
        .width(Length::Fill),
        arrow(Icon::ChevronLeft, -1),
        shaped_text(range, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted),
        arrow(Icon::ChevronRight, 1),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let narrow = width < NARROW;
    let mut names = row![space().width(Length::Fill)]
        .spacing(cell_gap(narrow))
        .align_y(Alignment::End);
    if width >= PAST_FROM {
        names = names.push(
            container(shaped_text(
                "últimas 8 semanas",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ))
            .width(Length::Fixed(PAST_WIDTH)),
        );
    }
    for (offset, name) in (0_i64..).zip(WEEKDAYS) {
        let day = state.week_start + Duration::days(offset);
        let ink = if day == today {
            theme.accent
        } else {
            theme.text_muted
        };
        names = names.push(
            column![
                shaped_text(name, theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
                shaped_text(
                    day.day().to_string(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_SEMIBOLD,
                    ink
                ),
            ]
            .width(Length::Fixed(scale.day))
            .align_x(Alignment::Center),
        );
    }
    let names = names
        .push(space().width(Length::Fixed(34.0)))
        .push(space().width(Length::Fixed(50.0)));
    let mut grid = column![head, names].spacing(SPACE_2);
    for habit in &state.habits {
        grid = grid.push(week_row(
            habit,
            (state.week_start, today),
            (width, scale),
            theme,
            map_msg,
        ));
    }
    card(grid, theme).width(Length::Fill).into()
}

const fn cell_gap(narrow: bool) -> f32 {
    if narrow { SPACE_1 } else { SPACE_3 }
}

fn week_row<'a, Message: Clone + 'a>(
    habit: &'a Habit,
    (week_start, today): (NaiveDate, NaiveDate),
    (width, scale): (f32, Scale),
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let category = CategoryColor::from_index(habit.color_index);
    let mut title = column![shaped_text(
        habit.title.as_str(),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )];
    if !habit.subtitle.is_empty() {
        title = title.push(shaped_text(
            habit.subtitle.as_str(),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    let name = row![color_dot(category.solid(theme)), title]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    let mut line = row![container(name).width(Length::Fill).clip(true)]
        .spacing(cell_gap(width < NARROW))
        .height(Length::Fixed(scale.row))
        .align_y(Alignment::Center);
    if width >= PAST_FROM {
        line = line.push(past_weeks(habit, week_start, scale, theme));
    }
    for offset in 0..7 {
        let day = week_start + Duration::days(offset);
        line = line.push(day_cell(habit, (day, today), scale, theme, map_msg));
    }
    let in_week = habit.completions_in_week(week_start + Duration::days(6));
    let met = in_week >= habit.weekly_goal;
    let ink = if met { theme.success } else { theme.text_muted };
    let tool = |icon, message| {
        button(icon_svg(icon, 13.0, theme.text_muted))
            .on_press(map_msg(message))
            .padding(6.0)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    line.push(
        container(shaped_text(
            format!("{in_week}/{}", habit.weekly_goal),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            ink,
        ))
        .center_x(Length::Fixed(34.0)),
    )
    .push(
        row![
            tool(Icon::Pencil, HabitsMessage::EditHabit(Some(habit.id))),
            tool(Icon::Trash2, HabitsMessage::RemoveHabit(habit.id)),
        ]
        .width(Length::Fixed(50.0)),
    )
    .into()
}

/// Uma barra por semana, da mais antiga à exibida: cheia quando a meta foi cumprida.
fn past_weeks<'a, Message: 'a>(
    habit: &Habit,
    week_start: NaiveDate,
    scale: Scale,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let category = CategoryColor::from_index(habit.color_index);
    let full = scale.mark;
    let mut bars = row![].spacing(6.0).align_y(Alignment::End);
    for ago in (0..PAST_WEEKS).rev() {
        let sunday = week_start + Duration::days(6 - 7 * ago);
        let done = f32::from(habit.completions_in_week(sunday));
        let share = (done / f32::from(habit.weekly_goal.max(1))).min(1.0);
        let ink = if share < 1.0 {
            category.chip(theme)
        } else {
            category.solid(theme)
        };
        let bar = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(full * share))
            .style(move |_| filled(ink, 3.0));
        bars = bars.push(
            container(bar)
                .width(Length::Fixed(10.0))
                .height(Length::Fixed(full))
                .align_y(Alignment::End)
                .style(move |_| filled(theme.surface_soft, 3.0)),
        );
    }
    container(bars).width(Length::Fixed(PAST_WIDTH)).into()
}

/// Um dia de um hábito; o que ainda não chegou não se marca.
fn day_cell<'a, Message: Clone + 'a>(
    habit: &Habit,
    (day, today): (NaiveDate, NaiveDate),
    scale: Scale,
    theme: EstudyTheme,
    map_msg: &impl Fn(HabitsMessage) -> Message,
) -> Element<'a, Message> {
    let category = CategoryColor::from_index(habit.color_index);
    if day > today {
        let dot = container(Space::new())
            .width(Length::Fixed(6.0))
            .height(Length::Fixed(6.0))
            .style(move |_| filled(theme.surface_soft, RADIUS_PILL));
        return container(dot)
            .center_x(Length::Fixed(scale.day))
            .center_y(Length::Fixed(scale.day))
            .into();
    }
    button(check_mark(
        habit.is_done_on(day),
        category,
        scale.mark,
        theme,
    ))
    .on_press(map_msg(HabitsMessage::ToggleHabitDate {
        habit_id: habit.id,
        date: day,
    }))
    .padding(SPACE_1)
    .width(Length::Fixed(scale.day))
    .style(move |_, status| {
        let mut style = theme.subtle_button_style(status);
        style.border.radius = RADIUS_CONTROL.into();
        style
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::Scale;

    #[test]
    fn rows_grow_only_when_the_window_has_height_to_spare() {
        let small = Scale::for_height(700.0, 4);
        let tall = Scale::for_height(1080.0, 4);
        let crowded = Scale::for_height(1080.0, 20);
        assert!((small.row - 38.0).abs() < 0.01 && !small.is_roomy());
        assert!(tall.row > small.row && tall.is_roomy());
        assert!((crowded.row - 38.0).abs() < 0.01);
    }
}
