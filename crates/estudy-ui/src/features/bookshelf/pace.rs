//! Aba `Ritmo`: o ano em números, a previsão de cada livro e a meta.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Book, BookStatus, pages_by_day, reading_pace, reading_plan, reading_streaks};
use estudy_ui_kit::widgets::{card, dashed_frame, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_SM,
    FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CHIP, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
    SPACE_5,
};
use iced::widget::{button, column, container, row, space};
use iced::{Alignment, Color, Length, Size};
use std::collections::BTreeMap;

use super::drawings::{mix, view_year};
use super::pieces::{View, bars, cover, day_label, days_text, faint, figure, one_line, short};
use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::{filled, tile_heading};

const ROOMY_FROM: f32 = 1500.0;
const TWO_COLUMNS_FROM: f32 = 1000.0;
/// Iniciais dos meses, para as escalas do ano.
const MONTHS: [&str; 12] = [
    "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
];

pub(super) fn view_pace(
    state: &BookshelfState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
) -> View<'_> {
    let roomy = area.width >= ROOMY_FROM;
    let mut days = pages_by_day(&state.logs);
    let (streak, record) = reading_streaks(&days, today);
    days.retain(|day, _| day.year() == today.year());
    let finished: Vec<&Book> = finished_in(state, today.year());
    let numbers = numbers(
        state,
        today,
        &days,
        (streak, record),
        finished.len(),
        roomy,
        theme,
    );
    let left = column![
        year(
            days.clone(),
            today,
            if roomy { 152.0 } else { 112.0 },
            theme
        ),
        forecast(state, today, if roomy { 8 } else { 5 }, theme),
    ]
    .spacing(SPACE_3);
    let right = column![
        goal(state, &finished, roomy, theme),
        months(&days, today, if roomy { 300.0 } else { 150.0 }, theme),
    ]
    .spacing(SPACE_3);
    if area.width >= TWO_COLUMNS_FROM {
        let side = if roomy { 620.0 } else { 430.0 };
        let below = row![left.width(Length::Fill), right.width(Length::Fixed(side))];
        column![numbers, below.spacing(SPACE_3)]
            .spacing(SPACE_3)
            .into()
    } else {
        column![numbers, left, right].spacing(SPACE_3).into()
    }
}

fn finished_in(state: &BookshelfState, year: i32) -> Vec<&Book> {
    let mut books: Vec<&Book> = state
        .books
        .iter()
        .filter(|b| b.status == BookStatus::Completed)
        .filter(|b| b.finished_at.is_some_and(|day| day.year() == year))
        .collect();
    books.sort_by_key(|b| b.finished_at);
    books
}

fn numbers<'a>(
    state: &BookshelfState,
    today: NaiveDate,
    days: &BTreeMap<NaiveDate, u32>,
    (streak, record): (u32, u32),
    finished: usize,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let pace = reading_pace(&state.logs, today).unwrap_or(0);
    let facts = [
        (
            days.values().sum::<u32>().to_string(),
            "páginas no ano".to_string(),
        ),
        (days.len().to_string(), "dias de leitura".to_string()),
        (
            days_text(streak),
            format!("de sequência · recorde {record}"),
        ),
        (pace.to_string(), "páginas por dia".to_string()),
        (
            format!("{finished} de {}", state.annual_goal_books),
            "livros da meta".to_string(),
        ),
    ];
    let size = if roomy { FONT_SIZE_2XL } else { FONT_SIZE_XL };
    let mut line = row![].spacing(SPACE_3);
    for (value, caption) in facts {
        let block = card(figure(value, caption, size, theme), theme);
        line = line.push(block.width(Length::FillPortion(1)));
    }
    line.into()
}

fn year<'a>(
    days: BTreeMap<NaiveDate, u32>,
    today: NaiveDate,
    height: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let first = NaiveDate::from_yo_opt(today.year(), 1).unwrap_or(today);
    let mut scale = row![];
    for month in MONTHS {
        scale = scale.push(faint(month, theme).width(Length::FillPortion(1)));
    }
    card(
        column![
            tile_heading(
                Icon::Calendar,
                CategoryColor::Sage,
                "O ano em leitura",
                None,
                theme
            ),
            view_year(days, first, height, theme),
            scale,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn share(days: u32, total: u32) -> u16 {
    (days as f32 / total.max(1) as f32 * 1000.0) as u16
}

/// Linha do tempo: quando cada livro termina no ritmo atual.
fn forecast(
    state: &BookshelfState,
    today: NaiveDate,
    limit: usize,
    theme: EstudyTheme,
) -> View<'_> {
    let mut plan = reading_plan(&state.books, &state.logs, today);
    plan.truncate(limit);
    let mut list = column![tile_heading(
        Icon::Clock,
        CategoryColor::Ochre,
        "No seu ritmo, você termina…",
        None,
        theme,
    )]
    .spacing(SPACE_3);
    if plan.is_empty() {
        list = list.push(faint(
            "Com o total de páginas e alguns dias de leitura, a previsão aparece aqui.",
            theme,
        ));
    }
    let horizon = plan.iter().map(|s| s.starts_in + s.days).max().unwrap_or(1);
    for span in plan {
        let Some(book) = state.books.iter().find(|b| b.id == span.book_id) else {
            continue;
        };
        let end = span.starts_in + span.days;
        let (skip, wide) = (
            share(span.starts_in, horizon),
            share(span.days, horizon).max(90),
        );
        // Uma barra curta no fim da escala não pode empurrar as outras.
        let skip = skip.min(1000 - wide);
        let reading = book.status == BookStatus::Reading;
        let note = if reading {
            format!(
                "faltam {}",
                book.total_units.saturating_sub(book.current_units)
            )
        } else {
            "depois, da fila".to_string()
        };
        let cloth = theme.book_cloth(book.color_index);
        let paint = if reading {
            cloth
        } else {
            mix(cloth, theme.surface_soft, 0.25)
        };
        let label = shaped_text(
            day_label(today + Duration::days(i64::from(end)), today),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.on_book_cloth(),
        );
        let bar = container(label.wrapping(iced::widget::text::Wrapping::None))
            .padding([5.0, 10.0])
            .width(Length::FillPortion(wide))
            .clip(true)
            .style(move |_| filled(paint, RADIUS_CONTROL));
        let blank = |portion: u16| {
            space().width(if portion == 0 {
                Length::Fixed(0.0)
            } else {
                Length::FillPortion(portion)
            })
        };
        let lane = container(row![blank(skip), bar, blank(1000 - skip - wide)])
            .width(Length::Fill)
            .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL));
        list = list.push(
            row![
                cover(state, book, 26.0, theme),
                column![
                    one_line(short(&book.title, 24), FONT_SIZE_SM, theme),
                    faint(note, theme)
                ]
                .width(Length::Fixed(190.0)),
                lane,
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
        );
    }
    card(list, theme).width(Length::Fill).into()
}

/// Meta do ano como uma prateleira a preencher.
fn goal<'a>(
    state: &'a BookshelfState,
    finished: &[&'a Book],
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let step = |label: &'static str, delta| {
        button(shaped_text(
            label,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .on_press(BookshelfMessage::ShiftAnnualGoal(delta))
        .padding([3.0, 11.0])
        .style(move |_, status| theme.ghost_button_style(status))
    };
    let target = usize::from(state.annual_goal_books);
    let head = row![
        container(tile_heading(
            Icon::Target,
            CategoryColor::Coral,
            "Meta do ano",
            None,
            theme
        ))
        .width(Length::Fill),
        step("−", -1),
        shaped_text(
            format!("{target} livros"),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        step("+", 1),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    // Metas grandes usam capas menores, para o quadro não crescer demais.
    let side = match (roomy, target.max(finished.len())) {
        (true, 0..=12) => 78.0,
        (false, 0..=12) => 50.0,
        (true, _) => 46.0,
        (false, _) => 32.0,
    };
    let mut slots = row![].spacing(if roomy { SPACE_5 - 4.0 } else { SPACE_3 });
    for book in finished {
        slots = slots.push(cover(state, book, side, theme));
    }
    for number in finished.len() + 1..=target {
        let label = container(faint(number.to_string(), theme))
            .center_x(Length::Fixed(side))
            .center_y(Length::Fixed(side * 1.5));
        slots = slots.push(dashed_frame(label, theme.text_muted, None, RADIUS_CHIP));
    }
    card(
        column![head, slots.wrap().vertical_spacing(SPACE_3)].spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn months<'a>(
    days: &BTreeMap<NaiveDate, u32>,
    today: NaiveDate,
    height: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let mut totals = [0_u32; 12];
    for (day, pages) in days {
        totals[day.month0() as usize] += pages;
    }
    let gap = SPACE_2;
    let mut values = row![].spacing(gap);
    let mut names = row![].spacing(gap);
    for (total, month) in totals.iter().zip(MONTHS) {
        let value = if *total == 0 {
            String::new()
        } else {
            total.to_string()
        };
        values = values.push(container(faint(value, theme)).center_x(Length::FillPortion(1)));
        names = names.push(container(faint(month, theme)).center_x(Length::FillPortion(1)));
    }
    let lavender = CategoryColor::Lavender.solid(theme);
    let chart = bars(&totals, height, gap, |month, _| {
        if month == today.month0() as usize {
            theme.accent
        } else {
            Color {
                a: 0.55,
                ..lavender
            }
        }
    });
    card(
        column![
            tile_heading(
                Icon::BarChart3,
                CategoryColor::Lavender,
                "Páginas por mês",
                None,
                theme
            ),
            values,
            chart,
            names,
        ]
        .spacing(SPACE_1 + 2.0),
        theme,
    )
    .width(Length::Fill)
    .into()
}
