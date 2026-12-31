//! O dia escolhido: a faixa dos sete dias e uma linha por hábito para marcar.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Habit, Streak};
use estudy_ui_kit::widgets::{card, hairline_divider, icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_PANEL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
    SPACE_5,
};
use iced::widget::{Space, button, column, container, row, space, text, tooltip};
use iced::{Alignment, Border, Color, Length};

use super::ideas::{Idea, icon_for, missing};
use super::state::{HabitsMessage, HabitsState};
use super::view::{View, extra_for_goals, goal_label};
use crate::shared::cards::filled;
use crate::shared::hover::{icon_tile, lift, name_tip};
use crate::shared::month_name_pt;

pub(super) const WEEKDAYS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
const FULL_WEEKDAYS: [&str; 7] = [
    "Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sábado", "Domingo",
];
const INITIALS: [&str; 7] = ["S", "T", "Q", "Q", "S", "S", "D"];
/// Altura de uma linha, no mínimo e no máximo, com o espaço abaixo.
const ROW: [f32; 2] = [54.0, 76.0];
/// Lado do círculo que marca o dia e o dos dias pequenos da semana.
const CIRCLE: f32 = 36.0;
const MARK: f32 = 26.0;
const DOT: f32 = 20.0;
/// Título do cartão com o espaço abaixo.
pub(super) const HEAD: f32 = 42.0;
/// Faixa dos dias com o espaço abaixo.
const DAYS: f32 = 74.0;
/// Linha `Adicionar` no pé do cartão.
const MORE: f32 = 58.0;
/// Largura de uma sugestão no pé do cartão; aparecem até quatro.
const CHIP: f32 = 128.0;
/// Abaixo disto a semana de cada linha some e fica só a contagem.
const NARROW: f32 = 560.0;

/// Como a visão do dia usa a altura da janela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fit {
    /// Altura de uma linha.
    row: f32,
    /// Tudo cabe sem rolar.
    pub(super) fills: bool,
    /// Sobra altura para a meta do mês.
    pub(super) with_goals: bool,
    /// Altura livre depois de tudo isso.
    pub(super) spare: f32,
}

impl Fit {
    pub(super) fn new(state: &HabitsState, height: f32, theme: EstudyTheme) -> Self {
        let more = if missing(state).next().is_some() {
            theme.fs(MORE)
        } else {
            0.0
        };
        Self::split(
            state.habits.len(),
            height,
            SPACE_5 * 2.0 + theme.fs(HEAD + DAYS) + more,
            extra_for_goals(state, theme),
            theme.fs(ROW[0]),
        )
    }

    /// Reparte a altura: primeiro as linhas, depois a meta do mês, por fim linhas mais altas.
    fn split(habits: usize, height: f32, fixed: f32, goals: f32, smallest: f32) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let lines = habits.max(1) as f32;
        let needed = fixed + lines * smallest;
        let with_goals = height >= needed + goals;
        let free = if with_goals { height - goals } else { height };
        let row = ((free - fixed) / lines).clamp(smallest, ROW[1].max(smallest));
        Self {
            row,
            spare: (free - fixed - lines * row).max(0.0),
            fills: height >= needed,
            with_goals,
        }
    }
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
        theme.heading_size(FONT_SIZE_MD),
        theme.heading_font(),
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

/// Sequência em palavras quando já vale contar; antes disso, a meta.
fn progress_note(habit: &Habit, today: NaiveDate) -> String {
    match habit.streak(today) {
        Streak::Days(days @ 2..) => format!("{days} dias seguidos"),
        Streak::Weeks(weeks @ 2..) => format!("{weeks} semanas na meta"),
        _ if habit.subtitle.is_empty() => goal_label(habit.weekly_goal),
        _ => habit.subtitle.clone(),
    }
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

/// `Hoje`, `Ontem` ou o dia da semana, com a data.
fn day_title(day: NaiveDate, today: NaiveDate) -> String {
    let date = format!("{} de {}", day.day(), month_name_pt(day.month()));
    let name = match (today - day).num_days() {
        0 => "Hoje",
        1 => "Ontem",
        _ => FULL_WEEKDAYS[day.weekday().num_days_from_monday() as usize],
    };
    format!("{name}, {date}")
}

/// O dia escolhido e tudo que se marca nele.
pub(super) fn view_day_list(
    state: &HabitsState,
    today: NaiveDate,
    (width, fit): (f32, Fit),
    theme: EstudyTheme,
) -> View<'_> {
    let day = state.day.min(today);
    let (done, total) = state.today_progress(day);
    let mut aside = row![note(format!("{done} de {total} feitos"), theme)]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    if day != today {
        aside = aside.push(back_to_today(today, theme));
    }
    let title = day_title(day, today);
    let head = heading(
        Icon::Flame,
        CategoryColor::Coral,
        title,
        aside.into(),
        theme,
    );
    let open = state.open_habit().map(|h| h.id);
    let mut lines = column![];
    for habit in &state.habits {
        let line = habit_row(habit, (day, today), width >= NARROW, theme);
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
    let mut grid = column![head, day_strip(state, (day, today), theme), lines].spacing(SPACE_3);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let chips = ((width - SPACE_5 * 2.0 - CHIP) / theme.fs(CHIP)).clamp(1.0, 4.0) as usize;
    // Com espaço, as sugestões viram um cartão próprio.
    let chips = if fit.spare >= super::view::ideas_height(1, theme) {
        0
    } else {
        chips
    };
    let ideas: Vec<_> = missing(state).take(chips).collect();
    if !ideas.is_empty() {
        grid = grid.push(more(&ideas, theme));
    }
    card(grid, theme).width(Length::Fill).into()
}

fn back_to_today<'a>(today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let label = shaped_text(
        "Voltar para hoje",
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.accent,
    );
    button(label)
        .on_press(HabitsMessage::OpenDay(today))
        .padding([SPACE_1, SPACE_2])
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

/// Os sete dias da semana; o escolhido é o que as linhas abaixo marcam.
fn day_strip<'a>(
    state: &HabitsState,
    (chosen, today): (NaiveDate, NaiveDate),
    theme: EstudyTheme,
) -> View<'a> {
    let ahead = state.week_start + Duration::days(7) <= today;
    let mut line = row![arrow(
        Icon::ChevronLeft,
        Some(HabitsMessage::ShiftWeek(-1)),
        theme
    )]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    for (offset, name) in (0_i64..).zip(WEEKDAYS) {
        let day = state.week_start + Duration::days(offset);
        line = line.push(day_button(state, (day, name), (chosen, today), theme));
    }
    let next = ahead.then_some(HabitsMessage::ShiftWeek(1));
    line.push(arrow(Icon::ChevronRight, next, theme))
        .height(Length::Fixed(theme.fs(DAYS) - SPACE_3))
        .into()
}

fn day_button<'a>(
    state: &HabitsState,
    (day, name): (NaiveDate, &'static str),
    (chosen, today): (NaiveDate, NaiveDate),
    theme: EstudyTheme,
) -> View<'a> {
    let (future, on) = (day > today, day == chosen);
    let ink = if future {
        theme.text_muted.scale_alpha(0.5)
    } else if on {
        theme.text_primary
    } else {
        theme.text_muted
    };
    let name = if day == today { "hoje" } else { name };
    let words = row![
        shaped_text(name, theme.fs(FONT_SIZE_SM), FONT_SANS, ink),
        shaped_text(
            day.day().to_string(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            ink
        ),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    let (done, total) = state.today_progress(day);
    #[allow(clippy::cast_precision_loss)]
    let share = done as f32 / total.max(1) as f32;
    let bar: View<'a> = if future {
        space().height(Length::Fixed(4.0)).into()
    } else {
        progress_track(share, CategoryColor::Sage.solid(theme), theme)
    };
    let face = column![words, bar]
        .spacing(SPACE_1)
        .align_x(Alignment::Center);
    button(container(face).center_y(Length::Fill))
        .on_press_maybe((!future).then_some(HabitsMessage::OpenDay(day)))
        .padding([0.0, SPACE_2])
        .width(Length::FillPortion(1))
        .height(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let paint = match (on, hovered, future) {
                (true, _, _) => theme.surface_soft,
                (false, true, _) => theme.card_hover,
                _ => theme.card,
            };
            button::Style {
                background: Some(paint.into()),
                border: Border {
                    color: if on { theme.accent } else { Color::TRANSPARENT },
                    width: 1.5,
                    radius: RADIUS_PANEL.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

/// Largura de `4 de 6` no fim da linha.
const COUNT: f32 = 48.0;

/// O círculo marca o dia escolhido; o resto da linha abre a ficha.
fn habit_row(
    habit: &Habit,
    (day, today): (NaiveDate, NaiveDate),
    with_week: bool,
    theme: EstudyTheme,
) -> View<'_> {
    let category = CategoryColor::from_index(habit.color_index);
    let words = column![
        shaped_text(
            habit.title.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .wrapping(text::Wrapping::None),
        shaped_text(
            progress_note(habit, today),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted
        )
        .wrapping(text::Wrapping::None),
    ];
    let monday = day - Duration::days(i64::from(day.weekday().num_days_from_monday()));
    let done = habit.completions_in_week(monday + Duration::days(6));
    let ink = if done >= habit.weekly_goal {
        theme.success
    } else {
        theme.text_primary
    };
    let count = shaped_text(
        format!("{done} de {}", habit.weekly_goal),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        ink,
    );
    let mut facts = row![container(words).width(Length::Fill).clip(true)]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    if with_week {
        facts = facts.push(week_dots(habit, (monday, today), theme));
    }
    let facts = facts
        .push(container(count).align_right(Length::Fixed(theme.fs(COUNT))))
        .push(icon_svg(Icon::ChevronRight, 16.0, theme.text_muted));
    let open = button(facts)
        .on_press(HabitsMessage::Open(habit.id))
        .padding([SPACE_1, 0.0])
        .width(Length::Fill)
        .style(|_, _| button::Style::default());
    row![check(habit, day, category, theme), open]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
}

/// O botão de marcar: o desenho do hábito vira um certo quando feito.
fn check<'a>(
    habit: &Habit,
    day: NaiveDate,
    category: CategoryColor,
    theme: EstudyTheme,
) -> View<'a> {
    let done = habit.is_done_on(day);
    let paint = category.solid(theme);
    let (icon, ink) = if done {
        (Icon::Check, category.chip(theme))
    } else {
        (icon_for(&habit.title), paint)
    };
    let circle = container(icon_svg(icon, 18.0, ink))
        .center(Length::Fixed(CIRCLE))
        .style(move |_| container::Style {
            background: Some(if done { paint } else { category.chip(theme) }.into()),
            border: Border {
                color: paint,
                width: 1.8,
                radius: RADIUS_PILL.into(),
            },
            ..container::Style::default()
        });
    let press = button(circle)
        .on_press(HabitsMessage::ToggleHabitDate {
            habit_id: habit.id,
            date: day,
        })
        .padding(0)
        .style(|_, _| button::Style::default());
    let said = if done {
        "Desmarcar"
    } else {
        "Marcar como feito"
    };
    name_tip(
        lift(press, RADIUS_PILL, theme),
        said,
        tooltip::Position::Right,
        theme,
    )
}

/// A semana em sete letras, só para ver: cheia no dia feito.
fn week_dots<'a>(
    habit: &Habit,
    (monday, today): (NaiveDate, NaiveDate),
    theme: EstudyTheme,
) -> View<'a> {
    let category = CategoryColor::from_index(habit.color_index);
    let mut line = row![].spacing(SPACE_1);
    for (offset, initial) in (0_i64..).zip(INITIALS) {
        let day = monday + Duration::days(offset);
        let (paint, ink) = if habit.is_done_on(day) {
            (category.solid(theme), category.chip(theme))
        } else if day > today {
            (Color::TRANSPARENT, theme.text_muted.scale_alpha(0.5))
        } else {
            (theme.panel, theme.text_muted)
        };
        let letter = shaped_text(initial, theme.fs(FONT_SIZE_XS), FONT_SANS_SEMIBOLD, ink);
        line = line.push(
            container(letter)
                .center(Length::Fixed(theme.fs(DOT)))
                .style(move |_| filled(paint, RADIUS_PILL)),
        );
    }
    line.into()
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
    use super::{Fit, day_title};
    use chrono::NaiveDate;

    #[test]
    fn the_lines_come_first_then_the_goals_then_taller_lines() {
        let small = Fit::split(4, 300.0, 200.0, 240.0, 50.0);
        assert!(!small.fills && !small.with_goals);

        let fits = Fit::split(4, 480.0, 200.0, 240.0, 50.0);
        assert!(fits.fills && !fits.with_goals);
        assert!((fits.row - 70.0).abs() < 0.01);

        let huge = Fit::split(2, 1200.0, 200.0, 240.0, 50.0);
        assert!(huge.with_goals && (huge.row - 76.0).abs() < 0.01);
        assert!((huge.spare - 608.0).abs() < 0.01);
    }

    #[test]
    fn the_title_says_which_day_is_being_marked() {
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap_or_default();
        assert_eq!(day_title(day(28), day(28)), "Hoje, 28 de dezembro");
        assert_eq!(day_title(day(27), day(28)), "Ontem, 27 de dezembro");
        assert_eq!(day_title(day(24), day(28)), "Quinta, 24 de dezembro");
    }
}
