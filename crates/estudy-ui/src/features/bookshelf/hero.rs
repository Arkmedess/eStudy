//! Livro aberto no topo da Estante.

use chrono::{Duration, NaiveDate};
use estudy_domain::{
    Book, BookStatus, ProgressUnit, ReadingLog, days_left, pace_per_day, reading_pace,
};
use estudy_ui_kit::widgets::{book_art_band, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_DISPLAY, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XL,
    INSET_BLOCK, Icon, RADIUS_PANEL, SPACE_1, SPACE_2, SPACE_3, SPACE_5, SPACE_6,
};
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space, stack, text_input};
use iced::{Alignment, Color, Length};

use super::drawings::{gold, view_road};
use super::pieces::{
    View, bars, cover, day_label, days_text, faint, figure, link, main_button, quiet,
};
use super::state::{BookshelfMessage, BookshelfState};
use super::view::ReadingLinks;
use crate::shared::cards::{badge, filled};
use crate::shared::hover::lift;

/// Largura do bloco a partir da qual a capa e os textos crescem.
const ROOMY_FROM: f32 = 1200.0;
/// Largura mínima para o quadro das duas semanas ficar ao lado.
const RECENT_FROM: f32 = 820.0;

pub(super) fn view_hero<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    links: &ReadingLinks,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let roomy = width >= ROOMY_FROM;
    let face = if roomy { 158.0 } else { 136.0 };
    let front = button(cover(state, book, face, theme))
        .on_press(BookshelfMessage::OpenCoverPicker)
        .padding(0)
        .style(|_, _| button::Style::default());
    let mut line = row![
        lift(front, 5.0, theme),
        info(state, book, links, today, roomy, theme)
    ]
    .spacing(SPACE_6);
    if book.status == BookStatus::Reading && width >= RECENT_FROM {
        line = line.push(recent(state, book, today, roomy, theme));
    }
    let tall = face * 1.5 + SPACE_5 * 2.0;
    let band = row![
        space().width(Length::FillPortion(54)),
        container(book_art_band(&book.title, book.color_index, theme))
            .width(Length::FillPortion(46)),
    ];
    let content = container(line).padding([SPACE_5, SPACE_6]);
    // Nos temas com moldura, o desenho para antes dela.
    let rim = theme.card_style().border.width.ceil();
    container(stack![container(band).padding(rim), content])
        .width(Length::Fill)
        .height(Length::Fixed(tall))
        .style(move |_| theme.card_style())
        .into()
}

fn info<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    links: &ReadingLinks,
    today: NaiveDate,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let label = match book.status {
        BookStatus::Reading => "Lendo agora",
        BookStatus::WantToRead => "Na fila",
        BookStatus::Completed => "Lido",
        BookStatus::Paused => "Pausado",
        BookStatus::Abandoned => "Abandonado",
    };
    let mut place = row![shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.accent,
    )]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let shelves = state.shelves.iter();
    for shelf in shelves.filter(|s| book.shelf_ids.contains(&s.id)) {
        place = place.push(faint(format!("· {}", shelf.name), theme));
    }
    if let Some((name, color)) = &links.subject {
        let category = CategoryColor::from_index(*color);
        place = place.push(badge(
            name.clone(),
            category.solid(theme),
            category.chip(theme),
            theme,
        ));
    }
    let author = if book.author.is_empty() {
        "Autor não informado"
    } else {
        book.author.as_str()
    };
    let size = if roomy {
        FONT_SIZE_DISPLAY * 0.92
    } else if book.title.chars().count() > 34 {
        FONT_SIZE_XL
    } else {
        FONT_SIZE_2XL
    };
    let title = shaped_text(
        book.title.as_str(),
        theme.fs(size),
        FONT_SERIF_MEDIUM,
        theme.text_primary,
    );
    let mut body = column![
        place,
        container(title.wrapping(Wrapping::None)).clip(true),
        row![
            shaped_text(
                author,
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS,
                theme.text_muted
            ),
            rating(book, theme),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center),
        space().height(Length::Fill),
        numbers(state, book, today, roomy, theme),
    ]
    .spacing(SPACE_1)
    .width(Length::Fill);
    if book.status == BookStatus::Reading {
        let share = f32::from(book.progress_pct()) / 100.0;
        body = body.push(view_road(share, theme.book_cloth(book.color_index), theme));
    }
    body.push(space().height(SPACE_1))
        .push(actions(state, book, theme))
        .into()
}

/// Os números que importam em cada momento do livro.
fn numbers<'a>(
    state: &BookshelfState,
    book: &Book,
    today: NaiveDate,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let unit = match book.progress_unit {
        ProgressUnit::Pages => "páginas",
        other => other.short_label(),
    };
    let from_now = |days: u32| day_label(today + Duration::days(i64::from(days)), today);
    let mut facts: Vec<(String, String)> = Vec::new();
    match book.status {
        BookStatus::WantToRead => {
            if book.total_units > 0 {
                facts.push((book.total_units.to_string(), unit.to_string()));
            }
            if let Some(days) = days_left(book, reading_pace(&state.logs, today)) {
                facts.push((format!("~{}", days_text(days)), "no seu ritmo".to_string()));
                facts.push((from_now(days), "se começar hoje".to_string()));
            }
        }
        BookStatus::Completed => {
            if book.total_units > 0 {
                facts.push((book.total_units.to_string(), unit.to_string()));
            }
            if let (Some(start), Some(end)) = (book.started_at, book.finished_at) {
                let days = u32::try_from((end - start).num_days().max(0) + 1).unwrap_or(1);
                facts.push((days_text(days), "do começo ao fim".to_string()));
            }
            if let Some(end) = book.finished_at {
                facts.push((day_label(end, today), "terminado em".to_string()));
            }
        }
        _ => {
            let pace = pace_per_day(&state.logs, book.id, today);
            if book.total_units == 0 {
                facts.push((
                    book.current_units.to_string(),
                    format!("{unit} · informe o total na Ficha"),
                ));
            } else {
                let left = book.total_units.saturating_sub(book.current_units);
                facts.push((
                    book.current_units.to_string(),
                    format!("de {} {unit}", book.total_units),
                ));
                facts.push((left.to_string(), "faltam".to_string()));
            }
            if let Some(pace) = pace {
                facts.push((pace.to_string(), format!("{unit} por dia")));
            }
            if let Some(days) = days_left(book, pace) {
                facts.push((from_now(days), "previsão de fim".to_string()));
            }
        }
    }
    let size = if roomy {
        FONT_SIZE_2XL * 0.9
    } else {
        FONT_SIZE_XL * 0.95
    };
    let mut line = row![].spacing(if roomy { SPACE_6 } else { SPACE_5 });
    for (value, caption) in facts {
        line = line.push(figure(value, caption, size, theme));
    }
    line.into()
}

fn rating<'a>(book: &Book, theme: EstudyTheme) -> View<'a> {
    let current = book.rating_half_stars.unwrap_or(0);
    let mut line = row![];
    for star in 1_u8..=5 {
        let value = star * 2;
        let (icon, ink) = if current >= value {
            (Icon::StarFilled, gold(theme))
        } else {
            (Icon::Star, theme.text_muted)
        };
        line = line.push(
            button(icon_svg(icon, 15.0, ink))
                .on_press(BookshelfMessage::SetRating {
                    book_id: book.id,
                    half_stars: (current != value).then_some(value),
                })
                .padding(2.0)
                .style(move |_, status| theme.subtle_button_style(status)),
        );
    }
    line.into()
}

fn actions<'a>(state: &'a BookshelfState, book: &'a Book, theme: EstudyTheme) -> View<'a> {
    let line = match book.status {
        BookStatus::Reading => {
            let read = button(
                row![
                    icon_svg(Icon::Play, 13.0, theme.on_accent),
                    shaped_text(
                        "Ler em foco",
                        theme.fs(FONT_SIZE_SM),
                        FONT_SANS_SEMIBOLD,
                        theme.on_accent,
                    ),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
            )
            .on_press(BookshelfMessage::StartReadingFocus(book.id))
            .padding([7.0, 14.0])
            .style(move |_, status| theme.pill_button_style(true, status));
            let page = text_input(&book.current_units.to_string(), &state.page_draft)
                .on_input(BookshelfMessage::PageDraftChanged)
                .on_submit(BookshelfMessage::SavePage)
                .padding([7.0, 10.0])
                .size(theme.fs(FONT_SIZE_SM))
                .width(Length::Fixed(62.0))
                .style(move |_, status| theme.soft_input_style(status));
            row![
                read,
                faint("parei na", theme),
                page,
                quiet("Salvar", BookshelfMessage::SavePage, theme),
            ]
        }
        BookStatus::Completed => row![
            main_button("Ler de novo", BookshelfMessage::Reread(book.id), theme),
            quiet("+ trecho", BookshelfMessage::ToggleQuoteForm, theme),
        ],
        BookStatus::WantToRead => {
            let start = BookshelfMessage::StartBook(book.id);
            row![main_button("Começar a ler", start, theme)]
        }
        BookStatus::Paused | BookStatus::Abandoned => {
            let start = BookshelfMessage::StartBook(book.id);
            row![main_button("Retomar", start, theme)]
        }
    };
    line.push(quiet("Ficha", BookshelfMessage::ToggleDetails, theme))
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .into()
}

fn pages_of(logs: &[ReadingLog], book: &Book, day: NaiveDate) -> u32 {
    logs.iter()
        .filter(|log| log.book_id == book.id && log.logged_at.date_naive() == day)
        .map(|log| u32::try_from(log.delta_units).unwrap_or(0))
        .sum()
}

/// Duas semanas do livro e o último trecho guardado.
fn recent<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    today: NaiveDate,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let pages: Vec<u32> = (0..14)
        .rev()
        .map(|ago| pages_of(&state.logs, book, today - Duration::days(ago)))
        .collect();
    let cloth = theme.book_cloth(book.color_index);
    let chart = bars(
        &pages,
        if roomy { 50.0 } else { 32.0 },
        SPACE_1,
        |_, value| {
            if value == 0 {
                theme.surface_soft
            } else {
                cloth
            }
        },
    );
    let mut body = column![faint("Últimas duas semanas", theme), chart].spacing(SPACE_2);
    if let Some(quote) = book.quotes.first() {
        let ids = (book.id, quote.id);
        let phrase = shaped_text(
            format!("“{}”", quote.quote_text),
            theme.fs(if roomy { FONT_SIZE_LG } else { FONT_SIZE_BASE }),
            FONT_SERIF,
            theme.text_primary,
        );
        body = body
            .push(container(phrase).height(Length::Fill).clip(true))
            .push(
                row![
                    link(
                        "Virar nota",
                        BookshelfMessage::QuoteToNote {
                            book_id: ids.0,
                            quote_id: ids.1,
                        },
                        theme,
                    ),
                    link(
                        "Virar cartão",
                        BookshelfMessage::QuoteToCard {
                            book_id: ids.0,
                            quote_id: ids.1,
                        },
                        theme,
                    ),
                    space().width(Length::Fill),
                    faint(quote.page_ref.clone(), theme),
                ]
                .align_y(Alignment::Center),
            );
    } else {
        body = body.push(
            column![
                faint("Uma frase que valha reler?", theme),
                link("Guardar trecho", BookshelfMessage::ToggleQuoteForm, theme),
            ]
            .spacing(SPACE_1),
        );
    }
    let glass = Color {
        a: 0.82,
        ..theme.card
    };
    container(body)
        .padding(if roomy {
            [INSET_BLOCK, INSET_BLOCK]
        } else {
            [SPACE_3, SPACE_3]
        })
        .width(Length::Fixed(if roomy { 330.0 } else { 220.0 }))
        .height(Length::Fill)
        .style(move |_| filled(glass, RADIUS_PANEL))
        .into()
}
