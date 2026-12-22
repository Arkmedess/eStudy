//! Bloco `Leitura`: capa, onde a leitura parou e avanço rápido.

use estudy_domain::{Book, ProgressUnit};
use estudy_ui_kit::widgets::{book_cover, progress_track, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_4,
    action_button,
};
use iced::widget::{Space, column, row};
use iced::{Alignment, Element, Length};

use super::{BlockHead, HomeDeskEvent, block, text_link, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::home::layout::HomeBlock;
use crate::features::home::view::HomeViewProps;

/// Largura da capa; a altura segue a proporção 2:3.
const COVER: f32 = 104.0;

/// Avanço de um toque e o rótulo do botão, conforme a unidade do livro.
const fn quick_step(unit: ProgressUnit) -> (u32, &'static str) {
    match unit {
        ProgressUnit::Pages => (10, "+10 pág."),
        ProgressUnit::Percent => (5, "+5%"),
        ProgressUnit::Minutes => (15, "+15 min"),
        ProgressUnit::Chapters => (1, "+1 cap."),
    }
}

/// Onde a leitura parou, na unidade do livro.
fn position_label(unit: ProgressUnit, current: u32, total: u32) -> String {
    let of_total = if total == 0 {
        String::new()
    } else {
        format!(" de {total}")
    };
    match unit {
        ProgressUnit::Pages => format!("Página {current}{of_total}"),
        ProgressUnit::Chapters => format!("Capítulo {current}{of_total}"),
        ProgressUnit::Minutes => format!("{current}{of_total} min"),
        ProgressUnit::Percent => format!("{current}% concluído"),
    }
}

pub(in crate::features::home) fn view_book<'a>(
    props: &HomeViewProps<'a>,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let body = match props.bookshelf.last_read_book() {
        Some(book) => view_reading(props, book, theme),
        None => column![
            shaped_text(
                "Nenhum livro em leitura.",
                theme.fs(FONT_SIZE_SM),
                FONT_SANS,
                theme.text_muted,
            ),
            text_link(
                "Abrir Estante",
                HomeDeskEvent::Navigate(AppRoute::Bookshelf),
                theme
            ),
        ]
        .into(),
    };
    block(
        BlockHead {
            kind: HomeBlock::Book,
            icon: Icon::BookOpen,
            category: CategoryColor::Lavender,
            title: "Leitura".to_string(),
        },
        body,
        props.prefs.editing,
        height,
        theme,
    )
}

fn view_reading<'a>(
    props: &HomeViewProps<'a>,
    book: &'a Book,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let cover = book_cover(
        &book.title,
        &book.author,
        book.color_index,
        COVER,
        props.bookshelf.cover_handle(book.id),
        theme,
    );
    row![cover, view_details(book, theme)]
        .spacing(SPACE_4)
        .into()
}

fn view_details(book: &Book, theme: EstudyTheme) -> Element<'_, HomeDeskEvent> {
    let percent = book.progress_pct();
    let tint = CategoryColor::Lavender.solid(theme);
    let position = row![
        shaped_text(
            position_label(book.progress_unit, book.current_units, book.total_units),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        )
        .width(Length::Fill),
        shaped_text(
            format!("{percent}%"),
            theme.fs(FONT_SIZE_LG),
            FONT_SERIF_MEDIUM,
            tint,
        ),
    ]
    .align_y(Alignment::End);
    let (delta, step_label) = quick_step(book.progress_unit);
    let actions = row![
        action_button(
            "Ler agora",
            Some(Icon::Play),
            ActionKind::Primary,
            HomeDeskEvent::Bookshelf(BookshelfMessage::StartReadingFocus(book.id)),
            theme,
        ),
        action_button(
            step_label,
            None,
            ActionKind::Quiet,
            HomeDeskEvent::Bookshelf(BookshelfMessage::AdvanceProgress {
                book_id: book.id,
                delta,
            }),
            theme,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    column![
        shaped_text(
            truncate_card_label(&book.title, 44),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        shaped_text(
            truncate_card_label(&book.author, 28),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ),
        Space::new().height(SPACE_1),
        position,
        progress_track(f32::from(percent) / 100.0, tint, theme),
        actions,
    ]
    .spacing(SPACE_1)
    .width(Length::Fill)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_label_uses_the_book_unit() {
        assert_eq!(
            position_label(ProgressUnit::Pages, 247, 616),
            "Página 247 de 616"
        );
        assert_eq!(position_label(ProgressUnit::Pages, 247, 0), "Página 247");
        assert_eq!(
            position_label(ProgressUnit::Chapters, 3, 12),
            "Capítulo 3 de 12"
        );
        assert_eq!(
            position_label(ProgressUnit::Minutes, 40, 300),
            "40 de 300 min"
        );
        assert_eq!(
            position_label(ProgressUnit::Percent, 40, 100),
            "40% concluído"
        );
    }

    #[test]
    fn quick_step_matches_the_unit() {
        assert_eq!(quick_step(ProgressUnit::Pages), (10, "+10 pág."));
        assert_eq!(quick_step(ProgressUnit::Chapters), (1, "+1 cap."));
    }
}
