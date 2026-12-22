//! Calendário de leitura e diário.

use chrono::{Datelike, Months, NaiveDate};
use estudy_domain::{READING_MOODS, ReadingLog};
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CHIP, SPACE_2,
};
use iced::widget::{Column, button, column, container, row, space};
use iced::{Alignment, Border, Element, Length};

use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::{filled, tile_heading};
use crate::shared::weekday_full_pt;

/// Mês com inicial maiúscula, como título de cartão.
const fn month_title(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Janeiro",
        "Fevereiro",
        "Março",
        "Abril",
        "Maio",
        "Junho",
        "Julho",
        "Agosto",
        "Setembro",
        "Outubro",
        "Novembro",
        "Dezembro",
    ];
    MONTHS[(month.saturating_sub(1) % 12) as usize]
}

/// Título cortado em `room` letras, para caber em uma linha do diário.
fn short(title: &str, room: usize) -> String {
    if title.chars().count() <= room {
        return title.to_string();
    }
    let cut: String = title.chars().take(room.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

const WEEK: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];

pub(super) fn view_calendar<'a, Message: Clone + 'a>(
    state: &BookshelfState,
    today: NaiveDate,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let back = Months::new(state.month_shift.unsigned_abs());
    let first = today.with_day(1).unwrap_or(today);
    let first = first.checked_sub_months(back).unwrap_or(first);
    let arrow = |icon, delta| {
        button(icon_svg(icon, 14.0, theme.text_muted))
            .on_press(map(BookshelfMessage::ShiftMonth(delta)))
            .padding(4.0)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    let head = row![
        container(tile_heading(
            Icon::Calendar,
            CategoryColor::Slate,
            month_title(first.month()),
            None,
            theme,
        ))
        .width(Length::Fill),
        arrow(Icon::ChevronLeft, -1),
        arrow(Icon::ChevronRight, 1),
    ]
    .align_y(Alignment::Center);

    let mut names = row![].spacing(3.0);
    for name in WEEK {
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
    let lead = first.weekday().num_days_from_monday();
    let days = first
        .checked_add_months(Months::new(1))
        .map_or(31, |next| (next - first).num_days());
    let mut grid = column![names].spacing(3.0);
    let mut cells = i64::from(lead) + days;
    cells += (7 - cells % 7) % 7;
    let mut line = row![].spacing(3.0);
    for cell in 0..cells {
        let number = cell - i64::from(lead) + 1;
        let day = (number >= 1 && number <= days)
            .then(|| first.with_day(u32::try_from(number).unwrap_or(1)))
            .flatten();
        line = line.push(day_cell(state, day, today, theme));
        if cell % 7 == 6 {
            grid = grid.push(line);
            line = row![].spacing(3.0);
        }
    }
    card(column![head, grid].spacing(SPACE_2), theme)
        .width(Length::Fill)
        .into()
}

/// Cor do pano de um livro, para o calendário e o diário falarem a mesma língua da estante.
fn cloth_of(state: &BookshelfState, log: &ReadingLog, theme: EstudyTheme) -> iced::Color {
    let book = state.books.iter().find(|b| b.id == log.book_id);
    theme.book_cloth(book.map_or(0, |b| b.color_index))
}

fn day_cell<'a, Message: 'a>(
    state: &BookshelfState,
    day: Option<NaiveDate>,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let Some(day) = day else {
        return space().width(Length::FillPortion(1)).into();
    };
    let mut books = Vec::new();
    let mut marks = row![].spacing(2.0);
    for log in &state.logs {
        if log.logged_at.date_naive() == day && !books.contains(&log.book_id) && books.len() < 2 {
            books.push(log.book_id);
            let cloth = cloth_of(state, log, theme);
            marks = marks.push(
                container(space().width(9.0).height(15.0)).style(move |_| filled(cloth, 2.0)),
            );
        }
    }
    let current = day == today;
    container(
        column![
            shaped_text(
                day.day().to_string(),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ),
            container(marks).height(Length::Fixed(15.0)),
        ]
        .align_x(Alignment::Center),
    )
    .padding([1.0, 0.0])
    .center_x(Length::FillPortion(1))
    .style(move |_| container::Style {
        border: Border {
            color: theme.accent,
            width: if current { 1.5 } else { 0.0 },
            radius: RADIUS_CHIP.into(),
        },
        ..filled(theme.surface_soft, RADIUS_CHIP)
    })
    .into()
}

pub(super) fn view_diary<'a, Message: Clone + 'a>(
    state: &BookshelfState,
    limit: usize,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let mut moods = row![shaped_text(
        "Hoje foi:",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    )]
    .spacing(6.0)
    .align_y(Alignment::Center);
    for mood in READING_MOODS {
        let chosen = state.mood == Some(mood);
        moods = moods.push(
            button(shaped_text(
                mood,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .on_press(map(BookshelfMessage::SetMood(mood)))
            .padding([3.0, 10.0])
            .style(move |_, status| theme.pill_button_style(chosen, status)),
        );
    }
    card(
        column![
            tile_heading(
                Icon::Pencil,
                CategoryColor::Ochre,
                "Diário de leitura",
                None,
                theme
            ),
            moods,
            entries(state, (limit, 26), theme),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .width(Length::Fill)
    .into()
}

/// Os registros mais recentes, do mais novo ao mais antigo.
pub(super) fn entries<'a, Message: 'a>(
    state: &BookshelfState,
    (limit, room): (usize, usize),
    theme: EstudyTheme,
) -> Column<'a, Message> {
    let mut list = column![].spacing(SPACE_2);
    if state.logs.is_empty() {
        return list.push(shaped_text(
            "Cada página salva vira uma linha aqui.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    for log in state.logs.iter().rev().take(limit) {
        let day = log.logged_at.date_naive();
        let title = state
            .books
            .iter()
            .find(|b| b.id == log.book_id)
            .map_or_else(|| "Livro removido".to_string(), |b| b.title.clone());
        let mut note = format!("p. {} · +{}", log.current_units, log.delta_units);
        if !log.comment.is_empty() {
            note = format!("{note} · {}", log.comment);
        }
        let weekday: String = weekday_full_pt(day.weekday()).chars().take(3).collect();
        let cloth = cloth_of(state, log, theme);
        list = list.push(
            row![
                column![
                    shaped_text(
                        day.day().to_string(),
                        theme.fs(FONT_SIZE_LG),
                        FONT_SERIF_MEDIUM,
                        theme.text_primary,
                    ),
                    shaped_text(
                        weekday.to_lowercase(),
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS,
                        theme.text_muted,
                    ),
                ]
                .align_x(Alignment::Center)
                .width(Length::Fixed(30.0)),
                container(space().width(24.0).height(34.0)).style(move |_| filled(cloth, 3.0)),
                container(column![
                    shaped_text(
                        short(&title, room),
                        theme.fs(FONT_SIZE_BASE),
                        FONT_SANS_SEMIBOLD,
                        theme.text_primary,
                    ),
                    shaped_text(note, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
                ])
                .height(Length::Fixed(36.0))
                .clip(true)
                .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    list
}
