//! Ficha do hábito escolhido: os números dele e tudo que dá para mudar.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Habit, Streak};
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, RADIUS_CHIP,
    RADIUS_PANEL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Space, button, column, container, row, space, text_input};
use iced::{Alignment, Border, Color, Length};

use super::ideas::icon_for;
use super::state::{HabitsMessage, HabitsState};
use super::view::{View, follows_note};
use super::week::{WEEKDAYS, note};
use crate::shared::cards::{filled, stepper};
use crate::shared::hover::icon_tile;
use crate::shared::month_name_pt;

/// Altura da ficha com todos os campos, no tamanho de texto padrão.
const HEIGHT: f32 = 628.0;
/// Barras dos dias da semana com o nome: saem quando a janela é baixa.
const WEEKDAY_FIELD: f32 = 92.0;
/// O que a cor em outra linha acrescenta.
const COLOR_LINE: f32 = 66.0;
/// Semanas no mapa de dias.
const WEEKS: i64 = 17;
const CELL: f32 = 13.0;
const GAP: f32 = 3.0;
/// Barras dos dias da semana.
const BARS: f32 = 40.0;
/// Semanas no bloco que aparece quando sobra altura, e a altura dele.
const PAST_WEEKS: i64 = 8;
const PAST: f32 = 130.0;
/// Abaixo desta largura a cor vai para outra linha.
const ONE_LINE_FROM: f32 = 330.0;

/// Altura que a ficha pede em uma largura.
pub(super) fn sheet_height(width: f32, theme: EstudyTheme) -> f32 {
    let second = if width < ONE_LINE_FROM {
        COLOR_LINE
    } else {
        0.0
    };
    theme.fs(HEIGHT + second)
}

/// O mínimo para a ficha aparecer sem rolar, já sem as barras dos dias da semana.
pub(super) fn least_height(width: f32, theme: EstudyTheme) -> f32 {
    sheet_height(width, theme) - theme.fs(WEEKDAY_FIELD)
}

/// `spare` é a altura que sobra além de [`sheet_height`]; negativa, a ficha encolhe.
pub(super) fn view_sheet(
    state: &HabitsState,
    today: NaiveDate,
    (width, spare): (f32, f32),
    theme: EstudyTheme,
) -> container::Container<'_, HabitsMessage> {
    let Some(habit) = state.open_habit() else {
        return container(space());
    };
    let category = CategoryColor::from_index(habit.color_index);
    let past = spare >= PAST;
    let left = if past { spare - PAST } else { spare };
    // O que ainda sobra vai para o mapa e para as barras, até um limite.
    let cell = CELL + (left * 0.3 / 7.0).clamp(0.0, 7.0);
    let bars = BARS + (left * 0.5).clamp(0.0, 80.0);
    let mut sheet = column![
        name_line(habit, state.nameless, theme),
        numbers(habit, today, theme),
        day_map(habit, today, cell, theme),
    ]
    .spacing(SPACE_3);
    if spare >= 0.0 {
        sheet = sheet.push(field(
            "Em que dias você mais faz",
            weekday_bars(habit.weekday_counts(), category, bars, theme),
            theme,
        ));
    }
    if past {
        let label = "Meta nas últimas 8 semanas";
        sheet = sheet.push(field(label, past_weeks(habit, today, theme), theme));
    }
    let detail = text_input("10 páginas, 30 minutos", &habit.subtitle)
        .on_input(HabitsMessage::Describe)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    sheet = sheet.push(field("Detalhe", detail.into(), theme));
    let goal = stepper(
        format!("{}×", habit.weekly_goal),
        HabitsMessage::StepGoal,
        theme,
    );
    let goal = field("Por semana", goal, theme);
    let color = field("Cor", colors(habit, theme), theme);
    sheet = if width < ONE_LINE_FROM {
        sheet.push(goal).push(color)
    } else {
        sheet.push(row![goal, space().width(Length::Fill), color])
    };
    if let Some(said) = follows_note(habit) {
        sheet = sheet.push(follows(said, theme));
    }
    // Na janela inteira a ficha vai até o pé; excluir fica longe do resto.
    if spare != 0.0 {
        sheet = sheet.push(space().height(Length::Fill));
    }
    card(sheet.push(delete(habit, theme)), theme).width(Length::Fill)
}

fn field<'a>(label: &'static str, content: View<'a>, theme: EstudyTheme) -> View<'a> {
    column![note(label, theme), content].spacing(SPACE_1).into()
}

/// O nome já é o campo: sem fundo até o ponteiro ou o cursor chegar.
fn name_line(habit: &Habit, nameless: bool, theme: EstudyTheme) -> View<'_> {
    let category = CategoryColor::from_index(habit.color_index);
    let shown = if nameless { "" } else { habit.title.as_str() };
    let name = text_input(&habit.title, shown)
        .on_input(HabitsMessage::Rename)
        .padding([SPACE_1, SPACE_2])
        .size(theme.fs(FONT_SIZE_MD))
        .font(FONT_SANS_SEMIBOLD)
        .style(move |_, status| {
            let mut style = theme.soft_input_style(status);
            if status == text_input::Status::Active {
                style.background = Color::TRANSPARENT.into();
                style.border.color = Color::TRANSPARENT;
            }
            style
        });
    row![
        icon_tile(icon_for(&habit.title), category, 32.0, theme),
        name
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

fn numbers<'a>(habit: &Habit, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let (streak, unit) = match habit.streak(today) {
        Streak::Days(days) => (days, "dias seguidos"),
        Streak::Weeks(weeks) => (weeks, "semanas na meta"),
    };
    let fact = |value: String, label: &'static str| {
        column![
            shaped_text(
                value,
                theme.fs(FONT_SIZE_2XL),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            )
            .line_height(1.1),
            shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
    };
    row![
        fact(streak.to_string(), unit).width(Length::FillPortion(8)),
        fact(habit.longest_run().to_string(), "recorde (dias)").width(Length::FillPortion(7)),
        fact(habit.completed_dates.len().to_string(), "no total").width(Length::FillPortion(4)),
    ]
    .into()
}

fn monday(day: NaiveDate) -> NaiveDate {
    day - Duration::days(i64::from(day.weekday().num_days_from_monday()))
}

/// Um quadrado por dia, uma coluna por semana.
fn day_map<'a>(habit: &Habit, today: NaiveDate, cell: f32, theme: EstudyTheme) -> View<'a> {
    let category = CategoryColor::from_index(habit.color_index);
    let first = monday(today) - Duration::weeks(WEEKS - 1);
    let mut map = row![].spacing(GAP);
    for week in 0..WEEKS {
        let mut line = column![].spacing(GAP).width(Length::FillPortion(1));
        for weekday in 0..7 {
            let day = first + Duration::days(week * 7 + weekday);
            let paint = if day > today {
                theme.card
            } else if habit.is_done_on(day) {
                category.solid(theme)
            } else {
                theme.surface_soft
            };
            line = line.push(
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fixed(cell))
                    .style(move |_| filled(paint, RADIUS_CHIP / 1.5)),
            );
        }
        map = map.push(line);
    }
    let ends = row![
        container(note(month_name_pt(first.month()), theme)).width(Length::Fill),
        note("hoje", theme),
    ];
    column![map, ends].spacing(SPACE_1).into()
}

/// Uma barra por dia da semana; a maior fica na cor cheia.
pub(super) fn weekday_bars<'a>(
    counts: [u16; 7],
    category: CategoryColor,
    height: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let most = counts.iter().copied().max().unwrap_or(0);
    let mut bars = row![].spacing(SPACE_1 + 2.0);
    for (name, count) in WEEKDAYS.into_iter().zip(counts) {
        let top = count == most && most > 0;
        let share = f32::from(count) / f32::from(most.max(1));
        let paint = if top {
            category.solid(theme)
        } else {
            category.chip(theme)
        };
        bars = bars.push(standing_bar(share, paint, (height, name, top), theme));
    }
    bars.into()
}

/// Barra de pé com o nome embaixo; sem nada feito, sobra um traço.
fn standing_bar<'a>(
    share: f32,
    paint: Color,
    (height, name, strong): (f32, &'static str, bool),
    theme: EstudyTheme,
) -> View<'a> {
    let paint = if share > 0.0 {
        paint
    } else {
        theme.surface_soft
    };
    let bar = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed((height * share).max(5.0)))
        .style(move |_| filled(paint, RADIUS_CHIP));
    let ink = if strong {
        theme.text_primary
    } else {
        theme.text_muted
    };
    column![
        container(bar)
            .height(Length::Fixed(height))
            .align_y(Alignment::End),
        shaped_text(name, theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
    ]
    .spacing(2.0)
    .align_x(Alignment::Center)
    .width(Length::FillPortion(1))
    .into()
}

/// Uma barra por semana, cheia quando a meta foi cumprida.
fn past_weeks<'a>(habit: &Habit, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let category = CategoryColor::from_index(habit.color_index);
    let mut bars = row![].spacing(SPACE_1 + 2.0);
    for ago in (0..PAST_WEEKS).rev() {
        let sunday = monday(today) + Duration::days(6 - 7 * ago);
        let done = habit.completions_in_week(sunday);
        let share = (f32::from(done) / f32::from(habit.weekly_goal.max(1))).min(1.0);
        let paint = if share < 1.0 {
            category.chip(theme)
        } else {
            category.solid(theme)
        };
        let bar = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed((56.0 * share).max(5.0)))
            .style(move |_| filled(paint, RADIUS_CHIP));
        let said = format!("{done}/{}", habit.weekly_goal);
        bars = bars.push(
            column![
                container(bar)
                    .height(Length::Fixed(56.0))
                    .align_y(Alignment::End),
                shaped_text(said, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
            ]
            .spacing(2.0)
            .align_x(Alignment::Center)
            .width(Length::FillPortion(1)),
        );
    }
    bars.into()
}

fn colors<'a>(habit: &Habit, theme: EstudyTheme) -> View<'a> {
    let mut line = row![].spacing(2.0);
    for (index, category) in CategoryColor::ALL.iter().enumerate() {
        let paint = category.solid(theme);
        let chosen = habit.color_index % CategoryColor::ALL.len() == index;
        // O contorno fica por fora, separado da cor pelo fundo do cartão.
        let swatch = button(Space::new())
            .width(Length::Fixed(17.0))
            .height(Length::Fixed(17.0))
            .on_press(HabitsMessage::NewColorSelected(index))
            .style(move |_, _| button::Style {
                background: Some(paint.into()),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            });
        line = line.push(
            container(swatch)
                .center(Length::Fixed(23.0))
                .style(move |_| container::Style {
                    border: Border {
                        color: theme.text_primary,
                        width: if chosen { 1.8 } else { 0.0 },
                        radius: RADIUS_PILL.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }
    container(line)
        .center_y(Length::Fixed(28.0))
        .width(Length::Shrink)
        .into()
}

fn follows<'a>(said: &'static str, theme: EstudyTheme) -> View<'a> {
    let ink = CategoryColor::Sage.solid(theme);
    let paint = CategoryColor::Sage.chip(theme);
    container(
        row![
            icon_svg(Icon::Link2, 16.0, ink),
            shaped_text(said, theme.fs(FONT_SIZE_XS), FONT_SANS, ink).width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .padding([SPACE_2, INSET_CHIP[1]])
    .style(move |_| filled(paint, RADIUS_PANEL))
    .into()
}

/// O aviso que aparece depois tem `Desfazer`.
fn delete<'a>(habit: &Habit, theme: EstudyTheme) -> View<'a> {
    button(
        row![
            icon_svg(Icon::Trash2, 14.0, theme.danger),
            shaped_text(
                "Excluir",
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.danger,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(HabitsMessage::RemoveHabit(habit.id))
    .padding([SPACE_1 + 2.0, SPACE_3])
    .style(move |_, status| theme.ghost_button_style(status))
    .into()
}
