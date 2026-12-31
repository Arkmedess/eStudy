//! Mês com uma faixa por livro, contínua nos dias seguidos de leitura.

use chrono::{Datelike, Months, NaiveDate};
use estudy_domain::EntityId;
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_XS, Icon, RADIUS_PILL,
    SPACE_2, SPACE_3,
};
use iced::widget::text::Wrapping;
use iced::widget::{Column, button, column, container, row, space};
use iced::{Alignment, Border, Element, Length, Padding, border};

use super::pieces::{View, faint, short, swatch};
use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::{filled, tile_heading};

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
const WEEK: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
/// Livros mostrados por dia.
const LANES: usize = 2;

/// Tamanhos do calendário na coluna lateral e na aba do diário.
#[derive(Clone, Copy)]
pub(super) enum MonthSize {
    /// Altura de cada semana.
    Small(f32),
    /// Altura disponível para a grade.
    Large(f32),
}

/// Primeiro dia do mês à vista.
pub(super) fn month_in_view(state: &BookshelfState, today: NaiveDate) -> NaiveDate {
    let first = today.with_day(1).unwrap_or(today);
    let back = Months::new(state.month_shift.unsigned_abs());
    first.checked_sub_months(back).unwrap_or(first)
}

/// Livros lidos no dia, do que teve mais páginas ao que teve menos.
fn read_on(state: &BookshelfState, day: NaiveDate) -> Vec<(EntityId, u32)> {
    let mut books: Vec<(EntityId, u32)> = Vec::new();
    for log in &state.logs {
        let pages = u32::try_from(log.delta_units).unwrap_or(0);
        if log.logged_at.date_naive() != day || pages == 0 {
            continue;
        }
        match books.iter_mut().find(|(id, _)| *id == log.book_id) {
            Some((_, sum)) => *sum += pages,
            None => books.push((log.book_id, pages)),
        }
    }
    books.sort_by_key(|(_, pages)| std::cmp::Reverse(*pages));
    books.truncate(LANES);
    books
}

/// Páginas de cada livro no mês, do mais lido ao menos lido.
pub(super) fn month_by_book(state: &BookshelfState, first: NaiveDate) -> Vec<(EntityId, u32)> {
    let mut books: Vec<(EntityId, u32)> = Vec::new();
    for log in &state.logs {
        let day = log.logged_at.date_naive();
        let pages = u32::try_from(log.delta_units).unwrap_or(0);
        if (day.year(), day.month()) != (first.year(), first.month()) || pages == 0 {
            continue;
        }
        match books.iter_mut().find(|(id, _)| *id == log.book_id) {
            Some((_, sum)) => *sum += pages,
            None => books.push((log.book_id, pages)),
        }
    }
    books.sort_by_key(|(_, pages)| std::cmp::Reverse(*pages));
    books
}

pub(super) fn view_calendar(
    state: &BookshelfState,
    today: NaiveDate,
    size: MonthSize,
    theme: EstudyTheme,
) -> View<'_> {
    let first = month_in_view(state, today);
    let books = month_by_book(state, first);
    let total: u32 = books.iter().map(|(_, pages)| pages).sum();
    let arrow = |icon, delta| {
        button(icon_svg(icon, 14.0, theme.text_muted))
            .on_press(BookshelfMessage::ShiftMonth(delta))
            .padding(4.0)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    // Na coluna estreita, a contagem por extenso encosta no nome do mês.
    let pages = if matches!(size, MonthSize::Small(_)) {
        format!("{total} p.")
    } else {
        format!("{total} págs")
    };
    let head = row![
        container(tile_heading(
            Icon::Calendar,
            CategoryColor::Slate,
            MONTHS[first.month0() as usize],
            None,
            theme,
        ))
        .width(Length::Fill),
        faint(pages, theme),
        arrow(Icon::ChevronLeft, -1),
        arrow(Icon::ChevronRight, 1),
    ]
    .spacing(2.0)
    .align_y(Alignment::Center);

    let shown = if matches!(size, MonthSize::Small(_)) {
        2
    } else {
        4
    };
    let mut legend = row![].spacing(SPACE_3);
    for (id, _) in books.iter().take(shown) {
        if let Some(book) = state.books.iter().find(|b| b.id == *id) {
            let color = theme.book_cloth(book.color_index);
            let name = row![swatch(color), faint(short(&book.title, 13), theme)];
            legend = legend.push(name.spacing(6.0).align_y(Alignment::Center));
        }
    }
    let content = column![head, grid(state, first, today, size, theme), legend.wrap()];
    card(content.spacing(SPACE_2), theme)
        .width(Length::Fill)
        .into()
}

/// Semanas que o mês ocupa na grade.
pub(super) fn weeks_of(first: NaiveDate) -> i64 {
    let lead = i64::from(first.weekday().num_days_from_monday());
    let days = first
        .checked_add_months(Months::new(1))
        .map_or(31, |next| (next - first).num_days());
    (lead + days + 6) / 7
}

fn grid<'a>(
    state: &BookshelfState,
    first: NaiveDate,
    today: NaiveDate,
    size: MonthSize,
    theme: EstudyTheme,
) -> Column<'a, BookshelfMessage> {
    let mut names = row![];
    for name in WEEK {
        names = names.push(container(faint(name, theme)).center_x(Length::FillPortion(1)));
    }
    let lead = i64::from(first.weekday().num_days_from_monday());
    let days = first
        .checked_add_months(Months::new(1))
        .map_or(31, |next| (next - first).num_days());
    let weeks = weeks_of(first);
    #[allow(clippy::cast_precision_loss)]
    let tall = match size {
        MonthSize::Small(week) => week,
        MonthSize::Large(room) => ((room - 20.0) / weeks as f32).max(72.0),
    };
    let mut grid = column![names].spacing(SPACE_2 / 2.0);
    for week in 0..weeks {
        let mut line = row![];
        for weekday in 0..7 {
            let offset = week * 7 + weekday - lead;
            let day = (0..days)
                .contains(&offset)
                .then(|| first + chrono::Duration::days(offset));
            line = line.push(match day {
                Some(day) => day_cell(state, day, today, (size, tall), theme),
                None => space().width(Length::FillPortion(1)).into(),
            });
        }
        grid = grid.push(line);
    }
    grid
}

fn day_cell<'a>(
    state: &BookshelfState,
    day: NaiveDate,
    today: NaiveDate,
    (size, tall): (MonthSize, f32),
    theme: EstudyTheme,
) -> Element<'a, BookshelfMessage> {
    let large = matches!(size, MonthSize::Large(_));
    let current = day == today;
    let number = shaped_text(
        day.day().to_string(),
        theme.fs(FONT_SIZE_XS),
        if current {
            FONT_SANS_SEMIBOLD
        } else {
            FONT_SANS
        },
        if current {
            theme.on_accent
        } else {
            theme.text_muted
        },
    );
    let mut number = container(number).padding([1.0, 6.0]);
    if current {
        number = number.style(move |_| filled(theme.accent, RADIUS_PILL));
    }
    let (books, before, after) = (
        read_on(state, day),
        read_on(state, day - chrono::Duration::days(1)),
        read_on(state, day + chrono::Duration::days(1)),
    );
    let mut lanes = column![].spacing(2.0);
    for (lane, (id, pages)) in books.iter().enumerate() {
        let same = |other: &[(EntityId, u32)]| other.get(lane).is_some_and(|(b, _)| b == id);
        let opens = !same(&before) || day.weekday().num_days_from_monday() == 0;
        let closes = !same(&after) || day.weekday().num_days_from_monday() == 6;
        let index = state.books.iter().find(|b| b.id == *id);
        let color = theme.book_cloth(index.map_or(0, |b| b.color_index));
        let round = |end: bool| if end { 5.0 } else { 0.0 };
        let radius = border::left(round(opens)).right(round(closes));
        let label: View<'a> = if large {
            let ink = theme.on_book_cloth();
            let text = shaped_text(
                format!("{pages} pág"),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                ink,
            );
            text.wrapping(Wrapping::None).into()
        } else {
            space().into()
        };
        let band = container(label)
            .padding(if large { [2.0, 7.0] } else { [0.0, 0.0] })
            .width(Length::Fill)
            .height(Length::Fixed(match size {
                MonthSize::Large(_) => 23.0,
                MonthSize::Small(_) if books.len() > 1 => 5.0,
                MonthSize::Small(_) => 8.0,
            }))
            .clip(true)
            .style(move |_| container::Style {
                border: Border {
                    radius,
                    ..Border::default()
                },
                snap: true,
                ..filled(color, 0.0)
            });
        let edge = |end: bool| if end { 2.0 } else { 0.0 };
        lanes = lanes
            .push(container(band).padding(Padding::ZERO.left(edge(opens)).right(edge(closes))));
    }
    let content = if large {
        column![number, lanes].spacing(5.0)
    } else {
        column![number, lanes]
            .align_x(Alignment::Center)
            .spacing(2.0)
    };
    let mut cell = column![].width(Length::FillPortion(1));
    if large {
        cell = cell.push(
            container(space().width(Length::Fill).height(1.0))
                .style(move |_| filled(theme.border_subtle, 0.0)),
        );
    }
    cell.push(container(content.width(Length::Fill)).height(Length::Fixed(tall)))
        .into()
}
