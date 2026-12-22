//! Ficha do livro aberto: estado, total, autoria, formato, capa e prateleiras.

use estudy_domain::{Book, BookFormat, BookStatus};
use estudy_ui_kit::widgets::{card, pill_chip, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_SM, FONT_SIZE_XS, Icon,
    SPACE_2, SPACE_3,
};
use iced::widget::{button, column, row, text_input};
use iced::{Element, Length};

use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::tile_heading;

pub(super) fn view_details<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let mut statuses = row![].spacing(6.0);
    for status in BookStatus::ALL {
        statuses = statuses.push(pill_chip(
            status.label(),
            None,
            None,
            book.status == status,
            map(BookshelfMessage::SetBookStatus {
                book_id: book.id,
                status,
            }),
            theme,
        ));
    }
    let mut formats = row![].spacing(6.0);
    for format in BookFormat::ALL {
        formats = formats.push(pill_chip(
            format.label(),
            None,
            None,
            book.format == format,
            map(BookshelfMessage::FormatChanged(format)),
            theme,
        ));
    }
    let mut shelves = row![].spacing(6.0);
    for shelf in &state.shelves {
        shelves = shelves.push(pill_chip(
            &shelf.name,
            None,
            None,
            book.shelf_ids.contains(&shelf.id),
            map(BookshelfMessage::ToggleBookShelf {
                book_id: book.id,
                shelf_id: shelf.id,
            }),
            theme,
        ));
    }
    let remove = button(shaped_text(
        "Tirar da estante",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        theme.danger,
    ))
    .on_press(map(BookshelfMessage::RemoveBook(book.id)))
    .padding([6.0, 10.0])
    .style(move |_, status| theme.subtle_button_style(status));

    card(
        column![
            tile_heading(Icon::Pencil, CategoryColor::Lavender, "Ficha", None, theme),
            statuses.wrap(),
            fields(book, theme, map),
            formats.wrap(),
            shelves.wrap(),
            remove,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn fields<'a, Message: Clone + 'a>(
    book: &'a Book,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let total = if book.total_units == 0 {
        String::new()
    } else {
        book.total_units.to_string()
    };
    let field = |hint: &'static str, value: &str| {
        text_input(hint, value)
            .padding([7.0, 10.0])
            .size(theme.fs(FONT_SIZE_SM))
            .style(move |_, status| theme.soft_input_style(status))
    };
    let author = map.clone();
    let pages = map.clone();
    let isbn = map.clone();
    let cover = if book.open_library_cover_url().is_some() {
        "Capa pela Open Library"
    } else {
        "Com ISBN, a capa real é baixada"
    };
    row![
        field("Autor", &book.author)
            .on_input(move |v| author(BookshelfMessage::AuthorChanged(v)))
            .width(Length::Fill),
        field("Total de páginas", &total)
            .on_input(move |v| pages(BookshelfMessage::TotalUnitsChanged(v)))
            .width(Length::Fixed(130.0)),
        column![
            field(
                "ISBN ou ID da Open Library",
                book.open_library_key.as_deref().unwrap_or("")
            )
            .on_input(move |v| isbn(BookshelfMessage::OpenLibraryKeyChanged(v))),
            shaped_text(cover, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
        .spacing(3.0)
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .into()
}
