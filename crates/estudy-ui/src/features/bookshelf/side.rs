//! Coluna da direita da Estante: hoje, o próximo da fila, um trecho e a reação do dia.

use chrono::Datelike;
use chrono::{Duration, NaiveDate};
use estudy_domain::{
    Book, BookQuote, BookStatus, READING_MOODS, days_left, pages_by_day, pages_on, reading_pace,
    reading_streaks,
};
use estudy_ui_kit::widgets::{card, pill_chip, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SERIF, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_DISPLAY, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{column, container, row, text_input};
use iced::{Alignment, Color, Length};

use super::pieces::{View, bars, cover, days_text, faint, link, one_line, spotlight};
use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::tile_heading;
use crate::shared::weekday_full_pt;

pub(super) fn view_today<'a>(
    state: &BookshelfState,
    today: NaiveDate,
    tight: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = theme.on_accent;
    let week: Vec<NaiveDate> = (0..7)
        .rev()
        .map(|ago| today - Duration::days(ago))
        .collect();
    let pages: Vec<u32> = week.iter().map(|day| pages_on(&state.logs, *day)).collect();
    let now = pages.last().copied().unwrap_or(0);
    let (streak, _) = reading_streaks(&pages_by_day(&state.logs), today);
    let small = |content: String| shaped_text(content, theme.fs(FONT_SIZE_XS), FONT_SANS, ink);
    let mut names = row![].spacing(SPACE_1);
    for day in &week {
        let letter: String = weekday_full_pt(day.weekday()).chars().take(1).collect();
        names = names.push(container(small(letter)).center_x(Length::FillPortion(1)));
    }
    let run = match streak {
        0 => "comece hoje".to_string(),
        1 => "1 dia de sequência".to_string(),
        n => format!("{n} dias seguidos"),
    };
    spotlight(
        column![
            small("Hoje".to_string()),
            row![
                shaped_text(
                    now.to_string(),
                    theme.fs(FONT_SIZE_DISPLAY),
                    FONT_SERIF_MEDIUM,
                    ink,
                ),
                container(small(
                    if now == 1 { "página" } else { "páginas" }.to_string()
                ))
                .width(Length::Fill),
                small(run),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
            bars(&pages, if tight { 26.0 } else { 44.0 }, SPACE_1, |i, _| {
                Color {
                    a: if i == 6 { 1.0 } else { 0.4 },
                    ..ink
                }
            }),
            names,
        ]
        .spacing(SPACE_1),
        theme,
    )
}

/// Próximo livro: o último sorteado ou o primeiro da fila que não está aberto.
pub(super) fn view_next(
    state: &BookshelfState,
    today: NaiveDate,
    tight: bool,
    theme: EstudyTheme,
) -> Option<View<'_>> {
    let queue = |b: &&Book| b.status == BookStatus::WantToRead;
    let drawn = state
        .next_pick
        .and_then(|id| state.books.iter().find(|b| b.id == id));
    let book = drawn
        .filter(queue)
        .or_else(|| state.books.iter().find(queue))?;
    let mut size = format!("{} páginas", book.total_units);
    if let Some(days) = days_left(book, reading_pace(&state.logs, today)) {
        size = format!("{size} · ~{}", days_text(days));
    }
    if book.total_units == 0 {
        size = "sem total de páginas".to_string();
    }
    let start = BookshelfMessage::StartBook(book.id);
    let text = column![
        one_line(book.title.clone(), FONT_SIZE_BASE, theme),
        faint(book.author.clone(), theme),
        faint(size, theme),
        row![
            link("Começar", start, theme),
            link(
                if tight { "Outro" } else { "Sortear outro" },
                BookshelfMessage::PickRandomTbr,
                theme
            ),
        ],
    ]
    .spacing(3.0);
    let body = row![
        cover(state, book, if tight { 50.0 } else { 66.0 }, theme),
        text
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    let title = tile_heading(
        Icon::Bookmark,
        CategoryColor::Ochre,
        "Próximo da fila",
        None,
        theme,
    );
    let block = card(column![title, body].spacing(SPACE_3), theme);
    Some(block.width(Length::Fill).into())
}

/// Trecho da vez: muda a cada dia e a cada pedido.
pub(super) fn quote_of_the_day(
    state: &BookshelfState,
    today: NaiveDate,
) -> Option<(&Book, &BookQuote)> {
    let all: Vec<(&Book, &BookQuote)> = state
        .books
        .iter()
        .flat_map(|book| book.quotes.iter().map(move |quote| (book, quote)))
        .collect();
    let turn = today.ordinal() as usize + state.quote_turn;
    (!all.is_empty()).then(|| all[turn % all.len()])
}

pub(super) fn view_reread(
    state: &BookshelfState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Option<View<'_>> {
    let (book, quote) = quote_of_the_day(state, today)?;
    let mut source = book.title.clone();
    if !quote.page_ref.is_empty() {
        source = format!("{source} · {}", quote.page_ref);
    }
    let block = card(
        column![
            row![
                container(tile_heading(
                    Icon::Quote,
                    CategoryColor::Coral,
                    "Para reler",
                    None,
                    theme
                ))
                .width(Length::Fill),
                link("Outro", BookshelfMessage::NextQuote, theme),
            ]
            .align_y(Alignment::Center),
            shaped_text(
                format!("“{}”", quote.quote_text),
                theme.fs(FONT_SIZE_LG),
                FONT_SERIF,
                theme.text_primary,
            ),
            faint(source, theme),
        ]
        .spacing(SPACE_2),
        theme,
    );
    Some(block.width(Length::Fill).into())
}

pub(super) fn view_mood(state: &BookshelfState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let mut chips = row![].spacing(6.0);
    let chosen = state.mood_of(today);
    for mood in READING_MOODS {
        chips = chips.push(pill_chip(
            mood,
            None,
            None,
            chosen == Some(mood),
            BookshelfMessage::SetMood(mood),
            theme,
        ));
    }
    let line = text_input("Uma linha sobre a leitura de hoje", &state.day_note)
        .on_input(BookshelfMessage::DayNoteChanged)
        .on_submit(BookshelfMessage::SaveDayNote)
        .padding([7.0, 10.0])
        .size(theme.fs(FONT_SIZE_SM))
        .style(move |_, status| theme.soft_input_style(status));
    let title = tile_heading(
        Icon::Smile,
        CategoryColor::Lavender,
        "Como foi hoje?",
        None,
        theme,
    );
    card(column![title, chips.wrap(), line].spacing(SPACE_3), theme)
        .width(Length::Fill)
        .into()
}
