//! Tela de Leitura: cabeçalho padrão, livro aberto, estante, calendário e diário.

use chrono::{Duration, NaiveDate};
use estudy_domain::{Book, BookStatus, pages_on};
use estudy_ui_kit::widgets::{card, icon_svg, pill_chip, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, scrollable, space, text_input};
use iced::{Alignment, Element, Length, Padding, Size};

use super::bookcase::{Section, Volume, arrange, view_bookcase, zoom_for};
use super::details::view_details;
use super::hero::view_hero;
use super::pages::{view_diary_page, view_pace_page, view_quotes_page};
use super::side::{view_calendar, view_diary};
use super::state::{BookshelfMessage, BookshelfState, ReadingTab};
use crate::shared::cards::{filled, tile_heading};

const TABS: [(ReadingTab, &str); 4] = [
    (ReadingTab::Shelf, "Estante"),
    (ReadingTab::Diary, "Diário"),
    (ReadingTab::Quotes, "Trechos"),
    (ReadingTab::Pace, "Ritmo"),
];
/// Largura da coluna do calendário.
const SIDE: f32 = 310.0;
/// A partir daqui o calendário fica ao lado da estante.
const TWO_COLUMNS_FROM: f32 = 1150.0;
/// Largura do bloco da estante que comporta o cabeçalho em uma linha.
const ONE_LINE_HEAD_FROM: f32 = 900.0;

/// O que a Leitura mostra de outros módulos, montado pelo app.
#[derive(Debug, Clone, Default)]
pub struct ReadingLinks {
    /// Matéria do livro aberto: nome e índice da cor.
    pub subject: Option<(String, usize)>,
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
    let content_width = area.width;
    let inner = content_width - SPACE_4 * 2.0 - SPACE_3;
    let body = match state.tab {
        ReadingTab::Shelf => shelf_tab(
            state,
            links,
            today,
            Size::new(inner, area.height),
            theme,
            &map_msg,
        ),
        ReadingTab::Diary => view_diary_page(state, today, theme, &map_msg),
        ReadingTab::Quotes => view_quotes_page(state, inner, theme, &map_msg),
        ReadingTab::Pace => view_pace_page(state, today, theme, &map_msg),
    };
    container(
        column![
            page_header(state, content_width, theme, &map_msg),
            scrollable(container(body).padding(Padding::ZERO.right(SPACE_3)))
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(5).scroller_width(5),
                ))
                .style(move |_, status| theme.subtle_scrollbar_style(status))
                .height(Length::Fill)
        ]
        .spacing(SPACE_3),
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Mesmo cabeçalho de `Tarefas` e `Estudos`.
fn page_header<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let lavender = CategoryColor::Lavender;
    let tile = container(icon_svg(Icon::BookOpen, 21.0, lavender.solid(theme)))
        .center_x(Length::Fixed(34.0))
        .center_y(Length::Fixed(34.0))
        .style(move |_| filled(lavender.chip(theme), RADIUS_CONTROL));
    let on_tab = map_msg.clone();
    let typed = map_msg.clone();
    let width = if content_width < 920.0 { 220.0 } else { 340.0 };
    row![
        tile,
        shaped_text(
            "Leitura",
            theme.fs(FONT_SIZE_2XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        segmented_switch(
            &TABS,
            state.tab,
            move |tab| on_tab(BookshelfMessage::SetTab(tab)),
            theme,
        ),
        space().width(Length::Fill),
        text_input(
            "+ “p. 260” ou “Duna — Frank Herbert”",
            &state.quick_book_title
        )
        .on_input(move |v| typed(BookshelfMessage::QuickBookTitleChanged(v)))
        .on_submit(map_msg(BookshelfMessage::QuickCreateBook))
        .padding([8.0, 12.0])
        .size(theme.fs(FONT_SIZE_BASE))
        .width(Length::Fixed(width))
        .style(move |_, status| theme.soft_input_style(status)),
        button(
            row![
                icon_svg(Icon::Plus, 15.0, theme.on_accent),
                shaped_text(
                    "Anotar",
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent,
                ),
            ]
            .spacing(5.0)
            .align_y(Alignment::Center),
        )
        .on_press(map_msg(BookshelfMessage::QuickCreateBook))
        .padding([8.0, 14.0])
        .style(move |_, status| theme.pill_button_style(true, status)),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .into()
}

fn shelf_tab<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    links: &ReadingLinks,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
    map_msg: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let width = area.width;
    let wide = width >= TWO_COLUMNS_FROM - SPACE_4 * 2.0;
    let main = if wide { width - SIDE - SPACE_3 } else { width };
    let mut left = column![].spacing(SPACE_3);
    if let Some(book) = state.active_book() {
        left = left.push(view_hero(state, book, links, today, main, theme, map_msg));
        if state.details_open {
            left = left.push(view_details(state, book, theme, map_msg));
        }
    }
    left = left.push(case_card(
        state,
        today,
        Size::new(main, area.height),
        theme,
        map_msg,
    ));
    let calendar = view_calendar(state, today, theme, map_msg);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let more = ((area.height - 768.0).max(0.0) / 46.0) as usize;
    let diary = view_diary(state, 4 + more, theme, map_msg);
    if wide {
        row![
            left.width(Length::Fill),
            column![calendar, diary]
                .spacing(SPACE_3)
                .width(Length::Fixed(SIDE)),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        left.push(
            row![
                container(calendar).width(Length::FillPortion(1)),
                container(diary).width(Length::FillPortion(1)),
            ]
            .spacing(SPACE_3),
        )
        .into()
    }
}

/// O que a estante desenha de um livro.
pub(super) fn volume_of(book: &Book) -> Volume {
    let section = match book.status {
        BookStatus::Reading => Section::Reading,
        BookStatus::WantToRead => Section::Queue,
        BookStatus::Completed => Section::Done,
        BookStatus::Paused | BookStatus::Abandoned => Section::Paused,
    };
    Volume {
        title: book.title.clone(),
        author: book.author.clone(),
        cloth: book.color_index,
        total: book.total_units,
        current: book.current_units,
        section,
    }
}

/// Os livros do recorte atual, na ordem em que vão para a estante.
fn volumes(state: &BookshelfState) -> (Vec<Volume>, Vec<estudy_domain::EntityId>) {
    let books = state.filtered_books().into_iter();
    books.map(|book| (volume_of(book), book.id)).unzip()
}

fn case_card<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
    map_msg: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let width = area.width;
    let inner = width - SPACE_4 * 2.0;
    let (volumes, ids) = volumes(state);
    let open = state
        .active_book()
        .and_then(|book| ids.iter().position(|id| *id == book.id));
    let week: u32 = (0..7)
        .map(|ago| pages_on(&state.logs, today - Duration::days(ago)))
        .sum();
    let growth = u8::try_from((week / 30).min(3)).unwrap_or(3);
    let zoom = zoom_for(area.height);
    let shelving = arrange(&volumes, open, inner / zoom, growth);
    let on_open = map_msg.clone();
    let case = view_bookcase(volumes, shelving, (inner, zoom), theme, move |index| {
        on_open(BookshelfMessage::SelectBook(ids[index]))
    });
    let mut content = column![case_head(state, width, theme, map_msg)].spacing(SPACE_3);
    if state.books.is_empty() {
        content = content.push(shaped_text(
            "Qual livro está com você? Escreva o título no campo acima.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_muted,
        ));
    }
    card(content.push(case), theme).width(Length::Fill).into()
}

fn case_head<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let mut chips = row![pill_chip(
        "Tudo",
        None,
        None,
        state.active_shelf_id.is_none(),
        map_msg(BookshelfMessage::SelectShelf(None)),
        theme,
    )]
    .spacing(6.0)
    .align_y(Alignment::Center);
    for shelf in &state.shelves {
        chips = chips.push(pill_chip(
            &shelf.name,
            None,
            None,
            state.active_shelf_id == Some(shelf.id),
            map_msg(BookshelfMessage::SelectShelf(Some(shelf.id))),
            theme,
        ));
    }
    let typed = map_msg.clone();
    chips = chips.push(
        text_input("+ prateleira", &state.new_shelf_name)
            .on_input(move |v| typed(BookshelfMessage::NewShelfNameChanged(v)))
            .on_submit(map_msg(BookshelfMessage::CreateShelf))
            .padding([5.0, 10.0])
            .size(theme.fs(FONT_SIZE_XS))
            .width(Length::Fixed(110.0))
            .style(move |_, status| theme.soft_input_style(status)),
    );
    let search = map_msg.clone();
    let title = tile_heading(
        Icon::BookOpen,
        CategoryColor::Lavender,
        "Sua estante",
        None,
        theme,
    );
    let title = container(title).width(Length::Fixed(150.0));
    let tools = row![
        text_input("Buscar", &state.search_query)
            .on_input(move |q| search(BookshelfMessage::SearchChanged(q)))
            .padding([6.0, 10.0])
            .size(theme.fs(FONT_SIZE_SM))
            .width(Length::Fixed(130.0))
            .style(move |_, status| theme.soft_input_style(status)),
        button(shaped_text(
            "Sortear",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .on_press(map_msg(BookshelfMessage::PickRandomTbr))
        .padding([6.0, 10.0])
        .style(move |_, status| theme.ghost_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    // Em uma linha quando cabe, para os dois vãos aparecerem sem rolar.
    if width >= ONE_LINE_HEAD_FROM {
        row![title, container(chips.wrap()).width(Length::Fill), tools]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .into()
    } else {
        column![
            row![container(title).width(Length::Fill), tools].align_y(Alignment::Center),
            chips.wrap(),
        ]
        .spacing(SPACE_2)
        .into()
    }
}
