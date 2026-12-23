//! Ficha do livro aberto: estado, total, autoria, formato, capa e prateleiras.

use estudy_domain::{Book, BookFormat, BookStatus};
use estudy_ui_kit::widgets::{card, pill_chip, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_SM, FONT_SIZE_XS, Icon, SPACE_2,
    SPACE_3,
};
use iced::widget::{TextInput, button, column, container, row, text_input};
use iced::{Alignment, Length};

use super::pieces::{View, faint, quiet};
use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::tile_heading;

fn field<'a>(
    hint: &str,
    value: &str,
    on_input: impl Fn(String) -> BookshelfMessage + 'a,
    theme: EstudyTheme,
) -> TextInput<'a, BookshelfMessage> {
    text_input(hint, value)
        .on_input(on_input)
        .padding([7.0, 10.0])
        .size(theme.fs(FONT_SIZE_SM))
        .style(move |_, status| theme.soft_input_style(status))
}

fn labelled<'a>(label: &'static str, content: impl Into<View<'a>>, theme: EstudyTheme) -> View<'a> {
    row![
        faint(label, theme).width(Length::Fixed(80.0)),
        container(content).width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

pub(super) fn view_details<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    theme: EstudyTheme,
) -> View<'a> {
    let chip =
        |label: &'a str, active, message| pill_chip(label, None, None, active, message, theme);
    let mut statuses = row![].spacing(6.0);
    for status in BookStatus::ALL {
        let message = BookshelfMessage::SetBookStatus {
            book_id: book.id,
            status,
        };
        statuses = statuses.push(chip(status.label(), book.status == status, message));
    }
    let mut formats = row![].spacing(6.0);
    for format in BookFormat::ALL {
        let message = BookshelfMessage::FormatChanged(format);
        formats = formats.push(chip(format.label(), book.format == format, message));
    }
    let mut shelves = row![].spacing(6.0).align_y(Alignment::Center);
    for shelf in &state.shelves {
        let message = BookshelfMessage::ToggleBookShelf {
            book_id: book.id,
            shelf_id: shelf.id,
        };
        shelves = shelves.push(chip(
            &shelf.name,
            book.shelf_ids.contains(&shelf.id),
            message,
        ));
    }
    shelves = shelves.push(
        field(
            "+ prateleira",
            &state.new_shelf_name,
            BookshelfMessage::NewShelfNameChanged,
            theme,
        )
        .on_submit(BookshelfMessage::CreateShelf)
        .width(Length::Fixed(120.0)),
    );
    let total = if book.total_units == 0 {
        String::new()
    } else {
        book.total_units.to_string()
    };
    let author = field(
        "Autor",
        &book.author,
        BookshelfMessage::AuthorChanged,
        theme,
    );
    let pages = field(
        "páginas",
        &total,
        BookshelfMessage::TotalUnitsChanged,
        theme,
    );
    let about = row![
        author.width(Length::Fill),
        faint("Total", theme),
        pages.width(Length::Fixed(90.0)),
        quiet("Trocar capa", BookshelfMessage::OpenCoverPicker, theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let remove = button(shaped_text(
        "Tirar da estante",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        theme.danger,
    ))
    .on_press(BookshelfMessage::RemoveBook(book.id))
    .padding([6.0, 10.0])
    .style(move |_, status| theme.subtle_button_style(status));

    card(
        column![
            row![
                container(tile_heading(
                    Icon::Pencil,
                    CategoryColor::Lavender,
                    "Ficha",
                    None,
                    theme
                ))
                .width(Length::Fill),
                remove,
                quiet("Fechar", BookshelfMessage::ToggleDetails, theme),
            ]
            .align_y(Alignment::Center),
            labelled("Autor", about, theme),
            labelled("Situação", statuses.wrap(), theme),
            labelled("Formato", formats.wrap(), theme),
            labelled("Prateleiras", shelves.wrap(), theme),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}
