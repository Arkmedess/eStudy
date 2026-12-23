//! Aba `Trechos`: o que vale reler, por livro, e o que já virou estudo.

use chrono::NaiveDate;
use estudy_domain::{Book, BookQuote};
use estudy_ui_kit::widgets::{book_art_band, card, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SERIF, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XL, Icon, RADIUS_CARD, RADIUS_CONTROL,
    SPACE_2, SPACE_3, SPACE_5, SPACE_6,
};
use iced::widget::{button, column, container, row, space, stack, text_input};
use iced::{Alignment, Border, Length, Padding};

use super::pieces::{View, cover, fact, faint, link, main_button, one_line, short};
use super::side::quote_of_the_day;
use super::state::{BookshelfMessage, BookshelfState};
use super::view::ReadingLinks;
use crate::shared::cards::{filled, tile_heading};

const ROOMY_FROM: f32 = 1500.0;
const THREE_COLUMNS_FROM: f32 = 1080.0;

pub(super) fn view_quotes<'a>(
    state: &'a BookshelfState,
    links: &ReadingLinks,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let roomy = width >= ROOMY_FROM;
    let mut middle = column![].spacing(SPACE_3);
    if let Some((book, quote)) = quote_of_the_day(state, today) {
        middle = middle.push(reread(state, book, quote, roomy, theme));
    }
    middle = middle.push(wall(state, if roomy { 3 } else { 2 }, theme));
    let mut right = column![].spacing(SPACE_3);
    if let Some(book) = state.active_book() {
        right = right.push(view_quote_form(state, book, theme));
    }
    right = right.push(turned_into_study(links, theme));
    // Letras do título que cabem na coluna.
    let room = match (roomy, width >= THREE_COLUMNS_FROM) {
        (true, _) => 20,
        (false, true) => 14,
        (false, false) => 28,
    };
    let books = by_book(state, room, theme);
    if width >= THREE_COLUMNS_FROM {
        let (left, side) = if roomy {
            (270.0, 330.0)
        } else {
            (220.0, 250.0)
        };
        row![
            container(books).width(Length::Fixed(left)),
            middle.width(Length::Fill),
            right.width(Length::Fixed(side)),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        let below = row![
            container(books).width(Length::FillPortion(1)),
            right.width(Length::FillPortion(1)),
        ];
        column![middle, below.spacing(SPACE_3)]
            .spacing(SPACE_3)
            .into()
    }
}

fn by_book<'a>(state: &'a BookshelfState, room: usize, theme: EstudyTheme) -> View<'a> {
    let with_quotes = || state.books.iter().filter(|b| !b.quotes.is_empty());
    let line = |face: View<'a>, name: String, count: usize, id| {
        let chosen = state.quotes_book == id;
        let content = row![
            face,
            one_line(name, FONT_SIZE_SM, theme),
            faint(count.to_string(), theme)
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
        button(content)
            .on_press(BookshelfMessage::FilterQuotes(id))
            .padding([6.0, 8.0])
            .width(Length::Fill)
            .style(move |_, status| {
                let paint = (chosen || matches!(status, button::Status::Hovered))
                    .then(|| theme.surface_soft.into());
                button::Style {
                    background: paint,
                    border: Border {
                        radius: RADIUS_CONTROL.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            })
    };
    let total = with_quotes().map(|b| b.quotes.len()).sum();
    let all = crate::shared::hover::icon_tile(Icon::Quote, CategoryColor::Coral, 28.0, theme);
    let mut list = column![
        tile_heading(
            Icon::BookOpen,
            CategoryColor::Lavender,
            "Por livro",
            None,
            theme
        ),
        space().height(SPACE_2),
        line(all, "Todos".to_string(), total, None),
    ];
    for book in with_quotes() {
        let face = cover(state, book, 28.0, theme);
        let name = short(&book.title, room);
        list = list.push(line(face, name, book.quotes.len(), Some(book.id)));
    }
    card(list, theme).width(Length::Fill).into()
}

fn quote_actions<'a>(book: &Book, quote: &BookQuote, theme: EstudyTheme) -> [View<'a>; 2] {
    let (book_id, quote_id) = (book.id, quote.id);
    [
        link(
            "Virar nota",
            BookshelfMessage::QuoteToNote { book_id, quote_id },
            theme,
        ),
        link(
            "Virar cartão",
            BookshelfMessage::QuoteToCard { book_id, quote_id },
            theme,
        ),
    ]
}

fn reread<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    quote: &'a BookQuote,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let face = if roomy { 106.0 } else { 80.0 };
    let phrase = shaped_text(
        format!("“{}”", quote.quote_text),
        theme.fs(if roomy { FONT_SIZE_2XL } else { FONT_SIZE_XL }),
        FONT_SERIF_MEDIUM,
        theme.text_primary,
    );
    let mut source = format!("{}, {}", book.author, book.title);
    if book.author.is_empty() {
        source.clone_from(&book.title);
    }
    let [note, flashcard] = quote_actions(book, quote, theme);
    let text = column![
        shaped_text(
            "Para reler hoje",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.accent,
        ),
        container(phrase).height(Length::Fill).clip(true),
        row![
            faint(source, theme),
            space().width(Length::Fill),
            note,
            flashcard,
            link("Outro", BookshelfMessage::NextQuote, theme),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill);
    let content = row![cover(state, book, face, theme), text].spacing(SPACE_6);
    let band = row![
        space().width(Length::FillPortion(1)),
        container(book_art_band(&book.title, book.color_index, theme))
            .width(Length::FillPortion(1)),
    ];
    container(stack![band, container(content).padding([SPACE_5, SPACE_6])])
        .width(Length::Fill)
        .height(Length::Fixed(face * 1.5 + SPACE_5 * 2.0))
        .style(move |_| theme.card_style())
        .into()
}

/// Trechos em colunas de altura equilibrada.
fn wall<'a>(state: &'a BookshelfState, count: usize, theme: EstudyTheme) -> View<'a> {
    let mut columns: Vec<(usize, Vec<View<'a>>)> = (0..count).map(|_| (0, Vec::new())).collect();
    let books = state.books.iter();
    let books = books.filter(|b| state.quotes_book.is_none_or(|id| id == b.id));
    let mut empty = true;
    for book in books {
        for quote in &book.quotes {
            empty = false;
            if let Some((tall, items)) = columns.iter_mut().min_by_key(|(tall, _)| *tall) {
                *tall += 120 + quote.quote_text.len();
                items.push(quote_card(state, book, quote, theme));
            }
        }
    }
    if empty {
        let hint = "Nenhum trecho ainda. Guarde uma frase que valha reler.";
        return card(faint(hint, theme), theme).width(Length::Fill).into();
    }
    let mut wall = row![].spacing(SPACE_3);
    for (_, items) in columns {
        wall = wall.push(column(items).spacing(SPACE_3).width(Length::FillPortion(1)));
    }
    wall.into()
}

fn quote_card<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    quote: &'a BookQuote,
    theme: EstudyTheme,
) -> View<'a> {
    let mut source = book.title.clone();
    if !quote.page_ref.is_empty() {
        source = format!("{source} · {}", quote.page_ref);
    }
    let [note, flashcard] = quote_actions(book, quote, theme);
    let color = theme.book_cloth(book.color_index);
    let body = column![
        shaped_text(
            format!("“{}”", quote.quote_text),
            theme.fs(FONT_SIZE_LG),
            FONT_SERIF,
            theme.text_primary,
        ),
        row![cover(state, book, 22.0, theme), faint(source, theme)]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        row![note, flashcard],
    ]
    .spacing(SPACE_3)
    .width(Length::Fill);
    // O fundo na cor do livro aparece só à esquerda, acompanhando a curva do cartão.
    container(card(body, theme).width(Length::Fill))
        .padding(Padding::ZERO.left(4.0))
        .style(move |_| container::Style {
            snap: true,
            ..filled(color, RADIUS_CARD)
        })
        .into()
}

/// Campo de novo trecho do livro aberto.
pub(super) fn view_quote_form<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    theme: EstudyTheme,
) -> View<'a> {
    let field = |hint, value| {
        text_input(hint, value)
            .on_submit(BookshelfMessage::AddQuote)
            .padding([9.0, 11.0])
            .size(theme.fs(FONT_SIZE_BASE))
            .style(move |_, status| theme.soft_input_style(status))
    };
    let target = row![
        cover(state, book, 30.0, theme),
        column![
            one_line(short(&book.title, 21), FONT_SIZE_SM, theme),
            faint("livro aberto na Estante", theme),
        ],
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    card(
        column![
            tile_heading(
                Icon::Pencil,
                CategoryColor::Ochre,
                "Guardar trecho",
                None,
                theme
            ),
            target,
            field("Digite ou cole a frase", &state.new_quote_text)
                .on_input(BookshelfMessage::NewQuoteTextChanged),
            row![
                field("página", &state.new_quote_page)
                    .on_input(BookshelfMessage::NewQuotePageChanged)
                    .width(Length::Fixed(90.0)),
                space().width(Length::Fill),
                main_button("Guardar", BookshelfMessage::AddQuote, theme),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn turned_into_study<'a>(links: &ReadingLinks, theme: EstudyTheme) -> View<'a> {
    let mut list = column![tile_heading(
        Icon::GraduationCap,
        CategoryColor::Slate,
        "Viraram estudo",
        None,
        theme,
    )]
    .spacing(SPACE_3);
    if links.quote_cards + links.quote_notes == 0 {
        list = list.push(faint(
            "“Virar cartão” leva o trecho para as revisões da matéria ligada ao livro.",
            theme,
        ));
    } else {
        list = list
            .push(fact(
                "Cartões de revisão",
                links.quote_cards.to_string(),
                theme,
            ))
            .push(fact("Anotações", links.quote_notes.to_string(), theme));
    }
    card(list, theme).width(Length::Fill).into()
}
