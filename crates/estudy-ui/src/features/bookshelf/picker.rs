//! Troca da capa: procura por nome, ISBN ou código e mostra as opções.

use estudy_domain::Book;
use estudy_ui_kit::widgets::{book_cover, card, shaped_text};
use estudy_ui_kit::{CategoryColor, EstudyTheme, FONT_SANS, FONT_SIZE_SM, Icon, SPACE_2, SPACE_3};
use iced::widget::{button, column, container, row, text_input};
use iced::{Alignment, Length};

use super::covers::{Picker, Search};
use super::pieces::{View, faint, main_button, quiet, short};
use super::state::BookshelfMessage;
use crate::shared::cards::tile_heading;
use crate::shared::hover::lift;

const THUMB: f32 = 92.0;

pub(super) fn view_picker<'a>(picker: &'a Picker, book: &'a Book, theme: EstudyTheme) -> View<'a> {
    let head = row![
        container(tile_heading(
            Icon::Image,
            CategoryColor::Lavender,
            "Trocar capa",
            None,
            theme,
        ))
        .width(Length::Fill),
        quiet("Fechar", BookshelfMessage::CloseCoverPicker, theme),
    ]
    .align_y(Alignment::Center);
    let ask = row![
        text_input(
            "Nome do livro, ISBN ou código da Open Library",
            &picker.query,
        )
        .on_input(BookshelfMessage::CoverQueryChanged)
        .on_submit(BookshelfMessage::SearchCover)
        .padding([8.0, 12.0])
        .size(theme.fs(FONT_SIZE_SM))
        .width(Length::Fill)
        .style(move |_, status| theme.soft_input_style(status)),
        main_button("Buscar", BookshelfMessage::SearchCover, theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let drawn = book_cover(
        &book.title,
        &book.author,
        book.color_index,
        THUMB,
        None,
        theme,
    );
    let mut options = row![option(drawn, "Desenhada".to_string(), None, theme)].spacing(SPACE_3);
    let note = match &picker.search {
        Search::Waiting => "Digite e aperte Enter.",
        Search::Running => "Procurando…",
        Search::Failed => "Sem resposta da Open Library. Confira a internet e busque de novo.",
        Search::Done(found) if found.is_empty() => {
            "Nada com esse nome. Tente só o título, o nome original ou o ISBN."
        }
        Search::Done(found) => {
            for (at, (candidate, image)) in found.iter().enumerate() {
                let face = book_cover("", "", book.color_index, THUMB, Some(image), theme);
                let label = short(&candidate.title, 26);
                options = options.push(option(face, label, Some(at), theme));
            }
            "Clique na capa que você tem em mãos."
        }
    };
    let note = shaped_text(note, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted);
    card(
        column![head, ask, note, options.wrap().vertical_spacing(SPACE_3)].spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn option(face: View<'_>, label: String, choice: Option<usize>, theme: EstudyTheme) -> View<'_> {
    let face = button(face)
        .on_press(BookshelfMessage::ChooseCover(choice))
        .padding(0)
        .style(|_, _| button::Style::default());
    column![lift(face, 5.0, theme), faint(label, theme)]
        .spacing(6.0)
        .width(Length::Fixed(THUMB))
        .into()
}
