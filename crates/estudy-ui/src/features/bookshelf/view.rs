//! Tela de Leitura: cabeçalho padrão e as quatro abas.

use chrono::NaiveDate;
use estudy_ui_kit::widgets::segmented_switch;
use estudy_ui_kit::{CategoryColor, EstudyTheme, Icon, SPACE_3, SPACE_4};
use iced::widget::{column, container, responsive, row, space};
use iced::{Element, Length, Size};

use super::calendar::{MonthSize, month_in_view, view_calendar, weeks_of};
use super::details::view_details;
use super::diary::{diary_fits, view_diary};
use super::hero::view_hero;
use super::library::view_library;
use super::pace::view_pace;
use super::picker::view_picker;
use super::pieces::View;
use super::quotes::{view_quote_form, view_quotes};
use super::side::{view_mood, view_next, view_reread, view_today};
use super::state::{BookshelfMessage, BookshelfState, ReadingTab};
use crate::shared::page::spare_scroll;
use crate::shared::page::{entry_field, main_action, page_frame, page_title, thin_scroll};

const TABS: [(ReadingTab, &str); 4] = [
    (ReadingTab::Shelf, "Estante"),
    (ReadingTab::Diary, "Diário"),
    (ReadingTab::Quotes, "Trechos"),
    (ReadingTab::Pace, "Ritmo"),
];
/// A partir daqui a coluna da direita fica ao lado da biblioteca.
const TWO_COLUMNS_FROM: f32 = 1118.0;
const ROOMY_FROM: f32 = 1500.0;
/// Altura da janela em que a tela cabe sem rolar.
pub(super) const FITS_FROM: f32 = 700.0;

/// O que a Leitura mostra de outros módulos, montado pelo app.
#[derive(Debug, Clone, Default)]
pub struct ReadingLinks {
    /// Matéria do livro aberto: nome e índice da cor.
    pub subject: Option<(String, usize)>,
    /// Trechos que já têm uma anotação.
    pub quote_notes: usize,
    /// Trechos que já têm um cartão de revisão.
    pub quote_cards: usize,
}

/// Renderiza a tela de Leitura.
pub fn view_bookshelf<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    links: &ReadingLinks,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let inner = Size::new(area.width - SPACE_4 * 2.0 - SPACE_3, area.height);
    let body = match state.tab {
        ReadingTab::Shelf => shelf_tab(state, links, today, inner, theme),
        ReadingTab::Diary => view_diary(state, today, inner, theme),
        ReadingTab::Quotes => view_quotes(state, links, today, inner.width, theme),
        ReadingTab::Pace => view_pace(state, today, inner, theme),
    };
    // Estante e Diário cabem na janela; as listas compridas passam de página.
    let fits = match state.tab {
        ReadingTab::Shelf => shelf_fits(inner),
        ReadingTab::Diary => diary_fits(inner),
        ReadingTab::Quotes | ReadingTab::Pace => false,
    };
    let body = if fits { body } else { thin_scroll(body, theme) };
    let screen: View<'a> = page_frame(page_header(state, area.width, theme), body);
    screen.map(map_msg)
}

fn page_header(state: &BookshelfState, content_width: f32, theme: EstudyTheme) -> View<'_> {
    page_title(Icon::BookOpen, CategoryColor::Lavender, "Leitura", theme)
        .push(segmented_switch(
            &TABS,
            state.tab,
            BookshelfMessage::SetTab,
            theme,
        ))
        .push(space().width(Length::Fill))
        .push(entry_field(
            "+ “p. 260” ou “Duna — Frank Herbert”",
            &state.quick_book_title,
            content_width,
            BookshelfMessage::QuickBookTitleChanged,
            BookshelfMessage::QuickCreateBook,
            theme,
        ))
        .push(main_action(
            Icon::Plus,
            "Anotar",
            BookshelfMessage::QuickCreateBook,
            theme,
        ))
        .into()
}

/// Janela larga e alta o bastante para a Estante inteira.
fn shelf_fits(area: Size) -> bool {
    area.width >= TWO_COLUMNS_FROM && area.height >= FITS_FROM
}

/// Livro aberto, biblioteca paginada e coluna da direita, sem rolagem.
fn fitted_shelf<'a>(
    state: &'a BookshelfState,
    links: &ReadingLinks,
    today: NaiveDate,
    (main, side): (f32, f32),
    theme: EstudyTheme,
) -> View<'a> {
    let mut left = column![].spacing(SPACE_3).width(Length::Fill);
    let mut panels = column![].spacing(SPACE_3);
    let mut open = false;
    if let Some(book) = state.active_book() {
        left = left.push(view_hero(state, book, links, today, main, theme));
        if let Some(picker) = &state.covers.picker {
            panels = panels.push(view_picker(picker, book, theme));
            open = true;
        }
        if state.details_open {
            panels = panels.push(view_details(state, book, theme));
            open = true;
        }
        if state.quote_form_open {
            panels = panels.push(view_quote_form(state, book, theme));
            open = true;
        }
    }
    // Ficha, trecho e troca de capa tomam o lugar da biblioteca enquanto abertos.
    let left = left.push(if open {
        spare_scroll(panels, theme)
    } else {
        responsive(move |size| view_library(state, today, main, Some(size.height), theme)).into()
    });
    let right = responsive(move |size| shelf_side(state, today, size.height, theme));
    row![left, container(right).width(Length::Fixed(side))]
        .spacing(SPACE_3)
        .into()
}

/// Alturas dos cartões da direita, com o texto no tamanho normal.
const TODAY: f32 = 173.0;
const MONTH_FRAME: f32 = 142.0;
const NEXT: f32 = 185.0;
const REREAD: f32 = 163.0;
const MOOD: f32 = 160.0;
const NEXT_TIGHT: f32 = 173.0;
/// Quanto `Hoje` encolhe na janela baixa.
const TIGHT: f32 = 18.0;

/// Cartões que cabem em `room`, nesta ordem, e a altura das semanas do mês.
fn side_plan(room: f32, weeks: f32) -> (bool, usize, f32) {
    let base = |tight: bool| {
        let (less, week) = if tight { (TIGHT, 31.0) } else { (0.0, 36.0) };
        TODAY - less + SPACE_3 + weeks.mul_add(week, MONTH_FRAME)
    };
    let tight = room < base(false) + SPACE_3 + NEXT;
    let mut used = base(tight);
    let mut cards = 0;
    for card in [if tight { NEXT_TIGHT } else { NEXT }, REREAD, MOOD] {
        if used + SPACE_3 + card > room {
            break;
        }
        used += SPACE_3 + card;
        cards += 1;
    }
    let week = if tight { 31.0 } else { 36.0 };
    // A sobra vai para as semanas, até o calendário ficar folgado.
    (
        tight,
        cards,
        (week + (room - used) / weeks).clamp(week, 60.0),
    )
}

fn shelf_side(state: &BookshelfState, today: NaiveDate, room: f32, theme: EstudyTheme) -> View<'_> {
    #[allow(clippy::cast_precision_loss)]
    let weeks = weeks_of(month_in_view(state, today)) as f32;
    let (tight, cards, week) = side_plan(room, weeks);
    let extras = [
        view_next(state, today, tight, theme),
        view_reread(state, today, theme),
        Some(view_mood(state, today, theme)),
    ];
    let mut side = column![
        view_today(state, today, tight, theme),
        view_calendar(state, today, MonthSize::Small(week), theme),
    ]
    .spacing(SPACE_3);
    for card in extras.into_iter().take(cards).flatten() {
        side = side.push(card);
    }
    spare_scroll(side, theme)
}

fn shelf_tab<'a>(
    state: &'a BookshelfState,
    links: &ReadingLinks,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
) -> View<'a> {
    let wide = area.width >= TWO_COLUMNS_FROM;
    let side = if area.width >= ROOMY_FROM {
        330.0
    } else {
        262.0
    };
    let main = if wide {
        area.width - side - SPACE_3
    } else {
        area.width
    };
    if shelf_fits(area) {
        return fitted_shelf(state, links, today, (main, side), theme);
    }
    let mut left = column![].spacing(SPACE_3);
    if let Some(book) = state.active_book() {
        left = left.push(view_hero(state, book, links, today, main, theme));
        if let Some(picker) = &state.covers.picker {
            left = left.push(view_picker(picker, book, theme));
        }
        if state.details_open {
            left = left.push(view_details(state, book, theme));
        }
        if state.quote_form_open {
            left = left.push(view_quote_form(state, book, theme));
        }
    }
    left = left.push(view_library(state, today, main, None, theme));

    let mut first = column![view_today(state, today, false, theme)].spacing(SPACE_3);
    first = first.push(view_calendar(state, today, MonthSize::Small(36.0), theme));
    let mut second = column![].spacing(SPACE_3);
    second = second
        .push(view_next(state, today, false, theme))
        .push(view_reread(state, today, theme))
        .push(view_mood(state, today, theme));
    if wide {
        let right = column![first, second].spacing(SPACE_3);
        row![left.width(Length::Fill), right.width(Length::Fixed(side))]
            .spacing(SPACE_3)
            .into()
    } else {
        let below = row![
            first.width(Length::FillPortion(1)),
            second.width(Length::FillPortion(1)),
        ];
        left.push(below.spacing(SPACE_3)).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_cards_never_pass_the_column_height() {
        for room in [600.0, 651.0, 780.0, 963.0, 1300.0] {
            for weeks in [4.0, 5.0, 6.0] {
                let (tight, cards, week) = side_plan(room, weeks);
                let less = if tight { TIGHT } else { 0.0 };
                let extras = [if tight { NEXT_TIGHT } else { NEXT }, REREAD, MOOD];
                let used = TODAY - less
                    + SPACE_3
                    + weeks.mul_add(week, MONTH_FRAME)
                    + extras[..cards].iter().map(|h| h + SPACE_3).sum::<f32>();
                assert!(used <= room + 0.5, "{room} {weeks}: {used}");
            }
        }
        assert_eq!(side_plan(963.0, 5.0).1, 2);
        assert!(side_plan(651.0, 5.0).1 >= 1);
    }
}
