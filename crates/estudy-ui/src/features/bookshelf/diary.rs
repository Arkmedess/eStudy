//! Aba `Diário`: cada leitura, o mês por livro e as marcas.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{ReadingLog, pages_by_day, reading_streaks, split_reading_comment};
use estudy_ui_kit::widgets::{card, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_DISPLAY, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, SPACE_1,
    SPACE_2, SPACE_3,
};
use iced::widget::{column, container, row};
use iced::{Alignment, Length, Size};

use super::calendar::{MonthSize, month_by_book, month_in_view, view_calendar};
use super::pieces::{
    View, cover, day_label, days_text, fact, faint, one_line, short, span_bar, spotlight,
};
use super::side::view_mood;
use super::state::BookshelfState;
use crate::shared::cards::tile_heading;
use crate::shared::weekday_full_pt;

/// Registros mostrados.
const LIMIT: usize = 60;
const ROOMY_FROM: f32 = 1500.0;
/// Abaixo disto o calendário desce para a coluna do diário.
const THREE_COLUMNS_FROM: f32 = 1080.0;

pub(super) fn view_diary(
    state: &BookshelfState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
) -> View<'_> {
    let roomy = area.width >= ROOMY_FROM;
    let month = view_calendar(state, today, MonthSize::Large(area.height - 190.0), theme);
    let side = side(state, today, theme);
    if area.width >= THREE_COLUMNS_FROM {
        let (left, right) = if roomy {
            (460.0, 320.0)
        } else {
            (330.0, 236.0)
        };
        row![
            container(entries(state, roomy, theme)).width(Length::Fixed(left)),
            container(month).width(Length::Fill),
            container(side).width(Length::Fixed(right)),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        let below = row![
            container(entries(state, false, theme)).width(Length::FillPortion(3)),
            container(side).width(Length::FillPortion(2)),
        ];
        column![month, below.spacing(SPACE_3)]
            .spacing(SPACE_3)
            .into()
    }
}

fn entries(state: &BookshelfState, roomy: bool, theme: EstudyTheme) -> View<'_> {
    let mut list = column![tile_heading(
        Icon::Pencil,
        CategoryColor::Ochre,
        "Diário",
        None,
        theme
    )]
    .spacing(ENTRY_GAP);
    if state.logs.is_empty() {
        list = list.push(faint("Cada página salva vira uma linha aqui.", theme));
    }
    let recent = state.logs.iter().rev().filter(|log| log.delta_units > 0);
    for log in recent.take(LIMIT) {
        list = list.push(entry(state, log, roomy, theme));
    }
    card(list, theme).width(Length::Fill).into()
}

/// Espaço entre registros.
const ENTRY_GAP: f32 = 16.0;

fn entry<'a>(
    state: &'a BookshelfState,
    log: &'a ReadingLog,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let day = log.logged_at.date_naive();
    let weekday: String = weekday_full_pt(day.weekday()).chars().take(3).collect();
    let date = column![
        shaped_text(
            day.day().to_string(),
            theme.fs(FONT_SIZE_XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        faint(weekday.to_lowercase(), theme),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fixed(34.0));
    let pages = u32::try_from(log.delta_units).unwrap_or(0);
    let from = log.current_units.saturating_sub(pages);
    let (mood, line) = split_reading_comment(&log.comment);
    let mut place = format!("{from} → {}", log.current_units);
    if let Some(mood) = mood {
        place = format!("{place} · {mood}");
    }
    let Some(book) = state.books.iter().find(|b| b.id == log.book_id) else {
        return row![date, faint(format!("Livro removido · {place}"), theme)]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .into();
    };
    let head = row![
        one_line(short(&book.title, 32), FONT_SIZE_BASE, theme),
        faint(format!("+{pages} págs"), theme),
    ]
    .spacing(SPACE_2);
    let color = theme.book_cloth(book.color_index);
    let range = (from, log.current_units);
    let mut text = column![
        head,
        span_bar(range, book.total_units, color, 6.0, theme),
        faint(place, theme),
    ]
    .spacing(SPACE_1)
    .width(Length::Fill);
    if !line.is_empty() {
        text = text.push(shaped_text(
            line,
            theme.fs(FONT_SIZE_MD),
            FONT_SERIF_ITALIC,
            theme.text_primary,
        ));
    }
    let face = cover(state, book, if roomy { 34.0 } else { 28.0 }, theme);
    row![date, face, text]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
}

fn side(state: &BookshelfState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let first = month_in_view(state, today);
    let books = month_by_book(state, first);
    let days = pages_by_day(&state.logs);
    let in_month = |day: &NaiveDate| (day.year(), day.month()) == (first.year(), first.month());
    let read_days = days.keys().filter(|day| in_month(day)).count();
    let total: u32 = books.iter().map(|(_, pages)| pages).sum();
    let ink = theme.on_accent;
    let small = |content: String| shaped_text(content, theme.fs(FONT_SIZE_SM), FONT_SANS, ink);
    let summary = spotlight(
        column![
            small("Neste mês".to_string()),
            shaped_text(
                format!("{total} páginas"),
                theme.fs(FONT_SIZE_DISPLAY * 0.86),
                FONT_SERIF_MEDIUM,
                ink,
            ),
            small(match read_days {
                1 => "1 dia de leitura".to_string(),
                n => format!("{n} dias de leitura"),
            }),
        ]
        .spacing(2.0),
        theme,
    );

    let mut ranking = column![tile_heading(
        Icon::BarChart3,
        CategoryColor::Sage,
        "O mês em livros",
        None,
        theme,
    )]
    .spacing(SPACE_3);
    let best = books.first().map_or(1, |(_, pages)| *pages);
    for (id, pages) in books.iter().take(5) {
        let Some(book) = state.books.iter().find(|b| b.id == *id) else {
            continue;
        };
        let color = theme.book_cloth(book.color_index);
        let text = column![
            row![
                one_line(short(&book.title, 28), FONT_SIZE_XS, theme),
                faint(pages.to_string(), theme),
            ]
            .spacing(SPACE_2),
            span_bar((0, *pages), best, color, 7.0, theme),
        ];
        ranking = ranking.push(
            row![
                cover(state, book, 28.0, theme),
                text.spacing(SPACE_1).width(Length::Fill)
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
        );
    }
    if books.is_empty() {
        ranking = ranking.push(faint("Nenhuma leitura neste mês.", theme));
    }

    let mut content = column![summary, card(ranking, theme).width(Length::Fill)];
    if let Some((day, most)) = days.iter().max_by_key(|(_, pages)| **pages) {
        let (streak, record) = reading_streaks(&days, today);
        let count = u32::try_from(days.len()).unwrap_or(1).max(1);
        let average = days.values().sum::<u32>() / count;
        let marks = column![
            tile_heading(Icon::Trophy, CategoryColor::Coral, "Marcas", None, theme),
            fact(
                "Melhor dia",
                format!("{} · {most} págs", day_label(*day, today)),
                theme
            ),
            fact("Sequência", days_text(streak), theme),
            fact("Recorde", days_text(record), theme),
            fact("Média por dia lido", format!("{average} págs"), theme),
        ];
        content = content.push(card(marks.spacing(SPACE_3), theme).width(Length::Fill));
    }
    content
        .push(view_mood(state, today, theme))
        .spacing(SPACE_3)
        .into()
}
