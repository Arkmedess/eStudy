//! Abas `Diário`, `Trechos` e `Ritmo`.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Book, BookStatus, pages_on};
use estudy_ui_kit::widgets::{card, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_2,
    SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, space};
use iced::{Alignment, Element, Length};

use super::side::{entries, view_calendar};
use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::{filled, tile_heading};

/// Registros mostrados na aba `Diário`.
const DIARY_LIMIT: usize = 120;

pub(super) fn view_diary_page<'a, Message: Clone + 'a>(
    state: &BookshelfState,
    today: NaiveDate,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let list = card(
        column![
            tile_heading(
                Icon::Pencil,
                CategoryColor::Ochre,
                "Tudo que você leu",
                Some(state.logs.len()),
                theme,
            ),
            entries(state, (DIARY_LIMIT, 60), theme),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill);
    row![
        container(list).width(Length::FillPortion(7)),
        container(view_calendar(state, today, theme, map)).width(Length::FillPortion(5)),
    ]
    .spacing(SPACE_3)
    .into()
}

pub(super) fn view_quotes_page<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    width: f32,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let ochre = CategoryColor::Ochre;
    let mut cards: Vec<Element<'a, Message>> = Vec::new();
    for book in &state.books {
        for quote in &book.quotes {
            let link = |label: &'static str, message| {
                button(shaped_text(
                    label,
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_SEMIBOLD,
                    ochre.solid(theme),
                ))
                .on_press(map(message))
                .padding([3.0, 6.0])
                .style(move |_, status| theme.subtle_button_style(status))
            };
            let source = if quote.page_ref.is_empty() {
                book.title.clone()
            } else {
                format!("{} · {}", book.title, quote.page_ref)
            };
            cards.push(
                container(
                    column![
                        shaped_text(
                            format!("“{}”", quote.quote_text),
                            theme.fs(FONT_SIZE_MD),
                            FONT_SERIF,
                            theme.text_primary,
                        ),
                        shaped_text(source, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted,),
                        row![
                            link(
                                "Virar nota",
                                BookshelfMessage::QuoteToNote {
                                    book_id: book.id,
                                    quote_id: quote.id,
                                }
                            ),
                            link(
                                "Virar cartão",
                                BookshelfMessage::QuoteToCard {
                                    book_id: book.id,
                                    quote_id: quote.id,
                                }
                            ),
                        ],
                    ]
                    .spacing(SPACE_2),
                )
                .padding(SPACE_3)
                .width(Length::Fill)
                .style(move |_| filled(ochre.tint(theme), RADIUS_CONTROL))
                .into(),
            );
        }
    }
    let count = cards.len();
    let per_row = if width >= 900.0 { 3 } else { 2 };
    let mut columns: Vec<Vec<Element<'a, Message>>> = (0..per_row).map(|_| Vec::new()).collect();
    for (i, quote) in cards.into_iter().enumerate() {
        columns[i % per_row].push(quote);
    }
    let mut grid = row![].spacing(SPACE_3);
    for items in columns {
        grid = grid.push(column(items).spacing(SPACE_3).width(Length::FillPortion(1)));
    }
    let body: Element<'a, Message> = if count == 0 {
        shaped_text(
            "Nenhum trecho ainda. Use `+ trecho` no livro aberto.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        )
        .into()
    } else {
        grid.into()
    };
    card(
        column![
            tile_heading(
                Icon::Quote,
                CategoryColor::Ochre,
                "Trechos",
                Some(count),
                theme
            ),
            body,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

pub(super) fn view_pace_page<'a, Message: Clone + 'a>(
    state: &BookshelfState,
    today: NaiveDate,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    row![
        container(weeks(state, today, theme)).width(Length::FillPortion(7)),
        container(goal(state, theme, map)).width(Length::FillPortion(5)),
    ]
    .spacing(SPACE_3)
    .into()
}

/// Páginas por semana nas últimas oito.
fn weeks<'a, Message: 'a>(
    state: &BookshelfState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let totals: Vec<u32> = (0..8_i64)
        .rev()
        .map(|week| {
            (0..7)
                .map(|day| pages_on(&state.logs, today - Duration::days(week * 7 + day)))
                .sum()
        })
        .collect();
    let best = totals.iter().copied().max().unwrap_or(0).max(1);
    let mut bars = row![].spacing(SPACE_3).align_y(Alignment::End);
    for (i, total) in totals.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let height = 4.0 + 130.0 * (*total as f32 / best as f32);
        let label = if i == 7 {
            "esta".to_string()
        } else {
            format!("-{}", 7 - i)
        };
        bars = bars.push(
            column![
                shaped_text(
                    total.to_string(),
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                container(space().width(Length::Fill).height(height))
                    .style(move |_| filled(CategoryColor::Lavender.solid(theme), RADIUS_CONTROL)),
                shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
            ]
            .spacing(4.0)
            .align_x(Alignment::Center)
            .width(Length::FillPortion(1)),
        );
    }
    card(
        column![
            tile_heading(
                Icon::BarChart3,
                CategoryColor::Lavender,
                "Páginas por semana",
                None,
                theme,
            ),
            bars,
        ]
        .spacing(SPACE_4),
        theme,
    )
    .width(Length::Fill)
    .into()
}

/// Meta anual, mostrada só aqui.
fn goal<'a, Message: Clone + 'a>(
    state: &BookshelfState,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let finished: Vec<&Book> = state
        .books
        .iter()
        .filter(|b| b.status == BookStatus::Completed)
        .filter(|b| {
            b.finished_at
                .is_some_and(|day| day.year() == state.goal_year)
        })
        .collect();
    let done = finished.len();
    let mut titles = column![].spacing(SPACE_2);
    for book in finished.into_iter().take(10) {
        let cloth = theme.book_cloth(book.color_index);
        titles = titles.push(
            row![
                container(space().width(10.0).height(16.0)).style(move |_| filled(cloth, 2.0)),
                shaped_text(
                    book.title.clone(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS,
                    theme.text_primary,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let share = done as f32 / f32::from(state.annual_goal_books.max(1));
    let step = |label: &'static str, delta| {
        button(shaped_text(
            label,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .on_press(map(BookshelfMessage::ShiftAnnualGoal(delta)))
        .padding([4.0, 12.0])
        .style(move |_, status| theme.ghost_button_style(status))
    };
    card(
        column![
            tile_heading(Icon::Flag, CategoryColor::Sage, "Meta do ano", None, theme),
            row![
                shaped_text(
                    done.to_string(),
                    theme.fs(FONT_SIZE_2XL),
                    FONT_SERIF_MEDIUM,
                    theme.text_primary,
                ),
                shaped_text(
                    format!("de {} livros", state.annual_goal_books),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS,
                    theme.text_muted,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::End),
            progress_track(share.min(1.0), theme.success, theme),
            row![step("−", -1), step("+", 1)].spacing(SPACE_2),
            titles,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}
