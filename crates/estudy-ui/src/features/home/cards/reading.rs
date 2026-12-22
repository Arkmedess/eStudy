//! Bloco `Leitura`: capa, onde a leitura parou e avanço rápido.

use estudy_domain::{Book, ProgressUnit};
use estudy_ui_kit::widgets::{book_cover, progress_track, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4, action_button,
};
use iced::widget::{Space, column, container, mouse_area, row, tooltip};
use iced::{Alignment, Border, Element, Length, mouse};

use super::{BlockHead, HomeDeskEvent, block, text_link, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::home::hover::{Summary, hover_card, lift};
use crate::features::home::layout::HomeBlock;
use crate::features::home::view::{HomeViewProps, home_width};

/// Largura da capa; a altura segue a proporção 2:3.
const COVER: f32 = 86.0;
const COVER_COMPACT: f32 = 76.0;
/// Abaixo desta largura o rodapé não comporta rótulos por extenso.
const ROOMY_FROM: f32 = 1500.0;

/// Medidas e rótulos que mudam com a largura do bloco.
#[derive(Clone, Copy)]
struct Fit {
    cover: f32,
    title_chars: usize,
    roomy: bool,
}

fn fit(width: f32) -> Fit {
    if width >= ROOMY_FROM {
        Fit {
            cover: COVER,
            title_chars: 40,
            roomy: true,
        }
    } else {
        Fit {
            cover: COVER_COMPACT,
            title_chars: 22,
            roomy: false,
        }
    }
}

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
    let fit = fit(home_width(props.content_width));
    row![
        view_cover(props, book, fit, theme),
        view_details(book, fit, theme)
    ]
    .spacing(SPACE_4)
    .into()
}

/// Capa de pé sobre um fundo tingido, com uma prateleira de madeira.
fn view_cover<'a>(
    props: &HomeViewProps<'a>,
    book: &'a Book,
    fit: Fit,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let cover = book_cover(
        &book.title,
        &book.author,
        book.color_index,
        fit.cover,
        props.bookshelf.cover_handle(book.id),
        theme,
    );
    let wood = theme.landscape().wood;
    let shelf = container(Space::new().width(fit.cover + SPACE_3).height(5.0)).style(move |_| {
        container::Style {
            background: Some(wood.into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        }
    });
    let stage = container(column![cover, shelf].align_x(Alignment::Center))
        .padding([SPACE_2, SPACE_2])
        .style(move |_| container::Style {
            background: Some(CategoryColor::Lavender.chip(theme).into()),
            border: Border {
                radius: RADIUS_CONTROL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let open = mouse_area(lift(stage, RADIUS_CONTROL, theme))
        .on_press(HomeDeskEvent::Navigate(AppRoute::Bookshelf))
        .interaction(mouse::Interaction::Pointer);
    let summary = Summary {
        icon: Icon::BookOpen,
        category: CategoryColor::Lavender,
        title: book.title.clone(),
        rows: vec![
            (Icon::Info, book.author.clone()),
            (
                Icon::BookOpen,
                position_label(book.progress_unit, book.current_units, book.total_units),
            ),
            (Icon::Flag, remaining_label(book)),
        ],
        progress: Some(f32::from(book.progress_pct()) / 100.0),
        hint: "Clique para abrir a Estante",
    };
    hover_card(open, summary, tooltip::Position::Right, theme)
}

/// Quanto falta para terminar; vazio quando não há total conhecido.
fn remaining_label(book: &Book) -> String {
    let left = book.total_units.saturating_sub(book.current_units);
    if book.total_units == 0 || left == 0 {
        return String::new();
    }
    match book.progress_unit {
        ProgressUnit::Pages => format!("Faltam {left} páginas"),
        ProgressUnit::Chapters => format!("Faltam {left} capítulos"),
        ProgressUnit::Minutes => format!("Faltam {left} min"),
        ProgressUnit::Percent => format!("Faltam {left}%"),
    }
}

fn view_details(book: &Book, fit: Fit, theme: EstudyTheme) -> Element<'_, HomeDeskEvent> {
    let percent = book.progress_pct();
    let tint = CategoryColor::Lavender.solid(theme);
    let badge = container(shaped_text(
        format!("{percent}%"),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        tint,
    ))
    .padding([1.0, SPACE_2])
    .style(move |_| container::Style {
        background: Some(CategoryColor::Lavender.chip(theme).into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    let position = row![
        shaped_text(
            if fit.roomy {
                position_label(book.progress_unit, book.current_units, book.total_units)
            } else {
                position_label(book.progress_unit, book.current_units, book.total_units)
                    .replace("Página", "Pág.")
            },
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        )
        .width(Length::Fill),
        badge,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let (delta, step_label) = quick_step(book.progress_unit);
    let actions = row![
        action_button(
            if fit.roomy { "Ler agora" } else { "Ler" },
            Some(Icon::Play),
            ActionKind::Primary,
            HomeDeskEvent::Bookshelf(BookshelfMessage::StartReadingFocus(book.id)),
            theme,
        ),
        action_button(
            if fit.roomy {
                step_label.to_string()
            } else {
                step_label.replace(" pág.", "")
            },
            None,
            ActionKind::Secondary,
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
            truncate_card_label(&book.title, fit.title_chars),
            theme.fs(if fit.roomy {
                FONT_SIZE_LG
            } else {
                FONT_SIZE_BASE
            }),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        shaped_text(
            truncate_card_label(&book.author, 28),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
        Space::new().height(Length::Fill),
        position,
        progress_track(f32::from(percent) / 100.0, tint, theme),
        Space::new().height(SPACE_1),
        actions,
    ]
    .spacing(SPACE_1)
    .width(Length::Fill)
    .height(Length::Fixed(cover_stage_height(fit.cover)))
    .into()
}

/// Altura da capa com a prateleira, para o texto acompanhar.
fn cover_stage_height(cover: f32) -> f32 {
    cover * 1.5 + 5.0 + SPACE_2 * 2.0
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
    fn cover_stage_fits_the_foot_block() {
        // Sobram 150px dos 224px do rodapé depois do título e dos respiros.
        assert!(cover_stage_height(COVER) <= 150.0);
        assert!(!fit(1260.0).roomy && fit(1800.0).roomy);
    }

    #[test]
    fn quick_step_matches_the_unit() {
        assert_eq!(quick_step(ProgressUnit::Pages), (10, "+10 pág."));
        assert_eq!(quick_step(ProgressUnit::Chapters), (1, "+1 cap."));
    }
}
