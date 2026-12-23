//! Coluna lateral: a próxima ação em destaque e o mês em um olhar.

use chrono::{Datelike, NaiveDate};
use estudy_domain::days_in_month;
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, INSET_BLOCK, Icon, RADIUS_CARD, RADIUS_CHIP,
    RADIUS_PILL, SPACE_1, SPACE_2,
};
use iced::widget::{button, column, container, row, space};
use iced::{Alignment, Border, Color, Element, Length};

use super::state::{HabitsMessage, HabitsState};
use super::week::{link_hint, streak_label};
use crate::shared::cards::{filled, tile_heading};
use crate::shared::month_name_pt;

/// Único destaque escuro da tela: o que ainda falta hoje.
pub(super) fn view_next<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: &impl Fn(HabitsMessage) -> Message,
) -> Element<'a, Message> {
    let ink = theme.on_accent;
    let line = |content: String, size: f32| {
        shaped_text(content, theme.fs(size), FONT_SANS, ink).width(Length::Fill)
    };
    let title = |content: String| {
        shaped_text(content, theme.fs(FONT_SIZE_XL), FONT_SERIF_MEDIUM, ink).width(Length::Fill)
    };
    let pending: Vec<_> = state.habits.iter().filter(|h| h.is_due(today)).collect();
    let body = if let Some(habit) = pending.first() {
        let left = match pending.len() - 1 {
            0 => "É o último de hoje.".to_string(),
            1 => "Depois falta mais 1.".to_string(),
            n => format!("Depois faltam mais {n}."),
        };
        column![
            line("Agora".to_string(), FONT_SIZE_XS),
            title(habit.title.clone()),
            line(streak_label(habit.streak(today)), FONT_SIZE_SM),
            button(
                row![
                    icon_svg(Icon::Check, 14.0, theme.text_primary),
                    shaped_text(
                        "Feito",
                        theme.fs(FONT_SIZE_BASE),
                        FONT_SANS_SEMIBOLD,
                        theme.text_primary,
                    ),
                ]
                .spacing(SPACE_1)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(HabitsMessage::ToggleHabitDate {
                habit_id: habit.id,
                date: today,
            }))
            .padding([SPACE_2, INSET_BLOCK])
            .style(move |_, status| theme.pill_button_style(false, status)),
            line(left, FONT_SIZE_XS),
        ]
    } else {
        column![
            line("Hoje".to_string(), FONT_SIZE_XS),
            title("Tudo em dia".to_string()),
            line("Nada pendente por hoje.".to_string(), FONT_SIZE_SM),
        ]
    };
    container(body.spacing(SPACE_2))
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| filled(theme.accent, RADIUS_CARD))
        .into()
}

/// Quais hábitos se marcam sozinhos, e por onde; some quando nenhum se liga.
pub(super) fn view_links<'a, Message: 'a>(
    state: &'a HabitsState,
    theme: EstudyTheme,
) -> Option<Element<'a, Message>> {
    let linked: Vec<_> = state
        .habits
        .iter()
        .filter_map(|habit| link_hint(habit).map(|hint| (habit, hint)))
        .collect();
    if linked.is_empty() {
        return None;
    }
    let mut list = column![tile_heading(
        Icon::Check,
        CategoryColor::Sage,
        "Marca sozinho",
        None,
        theme,
    )]
    .spacing(SPACE_2);
    for (habit, (icon, hint)) in linked {
        let color = CategoryColor::from_index(habit.color_index).solid(theme);
        list = list.push(
            row![
                icon_svg(icon, 13.0, color),
                shaped_text(
                    format!("{} · {hint}", habit.title),
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS,
                    theme.text_muted,
                )
                .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    Some(card(list, theme).width(Length::Fill).into())
}

/// Quanto dos hábitos foi feito em cada dia do mês.
pub(super) fn view_mini_month<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let mut names = row![].spacing(3.0);
    for name in ["s", "t", "q", "q", "s", "s", "d"] {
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
    let mut grid = column![names].spacing(3.0);
    for week in month_cells(state.view_year, state.view_month).chunks(7) {
        let mut line = row![].spacing(3.0);
        for slot in week {
            line = line.push(mini_day(state, *slot, today, theme));
        }
        grid = grid.push(line);
    }
    card(
        column![
            month_head(state, theme, map_msg),
            grid,
            shaped_text(
                format!("{}% da meta do mês", state.monthly_overall_pct(today)),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.text_muted,
            ),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .width(Length::Fill)
    .into()
}

/// Título do mês com as setas.
pub(super) fn month_head<'a, Message: Clone + 'a>(
    state: &HabitsState,
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let name = month_name_pt(state.view_month);
    let mut letters = name.chars();
    let title = letters.next().map_or_else(String::new, |first| {
        format!(
            "{}{} {}",
            first.to_uppercase(),
            letters.as_str(),
            state.view_year
        )
    });
    let arrow = |icon, delta| {
        button(icon_svg(icon, 14.0, theme.text_muted))
            .on_press(map_msg(HabitsMessage::ShiftMonth(delta)))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    row![
        container(tile_heading(
            Icon::Calendar,
            CategoryColor::Slate,
            "O mês",
            None,
            theme
        ))
        .width(Length::Fill),
        arrow(Icon::ChevronLeft, -1),
        shaped_text(title, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        arrow(Icon::ChevronRight, 1),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .into()
}

/// Dias do mês em semanas de segunda a domingo; as sobras ficam vazias.
pub(super) fn month_cells(year: i32, month: u32) -> Vec<Option<NaiveDate>> {
    let lead = NaiveDate::from_ymd_opt(year, month, 1)
        .map_or(0, |d| d.weekday().num_days_from_monday() as usize);
    let mut cells = vec![None; lead];
    cells.extend((1..=days_in_month(year, month)).map(|d| NaiveDate::from_ymd_opt(year, month, d)));
    cells.resize(cells.len().div_ceil(7) * 7, None);
    cells
}

fn mini_day<'a, Message: 'a>(
    state: &HabitsState,
    slot: Option<NaiveDate>,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let Some(date) = slot else {
        return space().width(Length::FillPortion(1)).into();
    };
    let done = state.habits.iter().filter(|h| h.is_done_on(date)).count();
    #[allow(clippy::cast_precision_loss)]
    let share = done as f32 / state.habits.len().max(1) as f32;
    let sage = CategoryColor::Sage.solid(theme);
    // Cheio é escuro o bastante para pedir texto claro.
    let strong = share >= 0.75;
    let paint = if done == 0 {
        theme.surface_soft
    } else if strong {
        sage
    } else {
        Color {
            a: 0.18 + 0.4 * share,
            ..sage
        }
    };
    let ink = if strong {
        theme.on_accent
    } else {
        theme.text_primary
    };
    let current = date == today;
    container(shaped_text(
        date.day().to_string(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        ink,
    ))
    .center_x(Length::FillPortion(1))
    .center_y(Length::Fixed(26.0))
    .style(move |_| container::Style {
        border: Border {
            color: theme.accent,
            width: if current { 1.5 } else { 0.0 },
            radius: if current { RADIUS_PILL } else { RADIUS_CHIP }.into(),
        },
        ..filled(paint, RADIUS_CHIP)
    })
    .into()
}
