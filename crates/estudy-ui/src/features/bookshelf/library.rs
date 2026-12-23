//! Biblioteca: capas de pé sobre tábuas finas ou a mesma seleção em lista.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Book, BookStatus, Bookshelf, days_left, pace_per_day, reading_pace};
use estudy_ui_kit::widgets::{card, dashed_frame, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS,
    Icon, PetLook, PetPlace, PetPose, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, SPACE_5, view_pet,
};
use iced::gradient::Linear;
use iced::widget::{button, column, container, pick_list, row, space, stack, text_input};
use iced::{Alignment, Border, Length, Padding, Radians, Shadow, Vector};

use super::drawings::{mix, view_plant, view_ribbon};
use super::pieces::{
    View, cover, day_label, days_text, faint, one_line, pager, short, span_bar, stars,
};
use super::state::{BookOrder, BookshelfFilter, BookshelfMessage, BookshelfState, LibraryView};
use crate::shared::cards::{filled, tile_heading};
use crate::shared::hover::lift;

/// Largura do bloco a partir da qual as capas crescem e os seletores cabem no cabeçalho.
const ROOMY_FROM: f32 = 1200.0;
/// Largura em que o cabeçalho cabe em uma linha.
const ONE_LINE_FROM: f32 = 820.0;
/// Quanto o selo e a fita passam da capa.
const OVERHANG: f32 = 7.0;
/// Recuo das capas em relação às pontas da tábua.
const LEDGE_INSET: f32 = 14.0;
/// Altura da linha de ferramentas e de cada livro na lista.
const TOOLS: f32 = 36.0;
const LIST_LINE: f32 = 59.0;

/// Uma prateleira no seletor; `None` mostra todas.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ShelfChoice {
    id: Option<estudy_domain::EntityId>,
    name: String,
}

impl std::fmt::Display for ShelfChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// Medidas das capas para a largura do bloco.
#[derive(Clone, Copy)]
struct Rack {
    cover: f32,
    gap: f32,
    per_row: usize,
}

impl Rack {
    fn for_width(inner: f32, roomy: bool) -> Self {
        let (cover, gap) = if roomy { (121.0, 12.0) } else { (96.0, 11.0) };
        Self::with_cover(inner, cover, gap)
    }

    fn with_cover(inner: f32, cover: f32, gap: f32) -> Self {
        let slot = cover + OVERHANG + gap;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let per_row = ((inner - LEDGE_INSET * 2.0 + gap) / slot).floor() as usize;
        Self {
            cover,
            gap,
            per_row: per_row.max(2),
        }
    }

    /// Altura de uma prateleira inteira: nome, capas, tábua e legenda.
    fn shelf(self, theme: EstudyTheme) -> f32 {
        let texts = theme.fs(FONT_SIZE_XS) * 1.4 * 3.0;
        self.cover
            .mul_add(1.5, OVERHANG + 11.0 + SPACE_2 + texts + SPACE_3 * 2.0)
    }

    /// Encolhe as capas até um sexto quando isso faz caber mais uma prateleira.
    fn for_height(self, room: f32, inner: f32, theme: EstudyTheme) -> (Self, usize) {
        let smaller = Self {
            cover: self.cover * 0.84,
            ..self
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let rows = |rack: Self| ((room + SPACE_3) / rack.shelf(theme)).floor() as usize;
        let count = rows(smaller).max(1);
        #[allow(clippy::cast_precision_loss)]
        let spare = (room + SPACE_3) / count as f32 - self.shelf(theme);
        // Sozinha na página, a prateleira aproveita a sobra com capas maiores.
        let most = if count == 1 { 1.17 } else { 1.0 };
        let cover = (self.cover + spare / 1.5).clamp(smaller.cover * 0.6, self.cover * most);
        (Self::with_cover(inner, cover, self.gap), count)
    }

    const fn cell(self) -> f32 {
        self.cover + OVERHANG
    }
}

pub(super) fn view_library(
    state: &BookshelfState,
    today: NaiveDate,
    width: f32,
    height: Option<f32>,
    theme: EstudyTheme,
) -> View<'_> {
    let roomy = width >= ROOMY_FROM;
    let books = state.filtered_books();
    // Altura que sobra para os livros, sem a moldura e a linha de ferramentas.
    let room = height.map(|height| height - SPACE_5 * 2.0 - TOOLS - SPACE_4);
    let body: View<'_>;
    let mut turn = None;
    if books.is_empty() {
        body = empty(state, theme);
    } else if state.library_view == LibraryView::List {
        let (lines, pager) = list(state, &books, today, room, theme);
        body = lines;
        turn = pager;
    } else {
        let inner = width - SPACE_5 * 2.0;
        let mut rack = Rack::for_width(inner, roomy);
        let mut rows = usize::MAX;
        if let Some(room) = room {
            (rack, rows) = rack.for_height(room, inner, theme);
        }
        let (stand, pager) = shelves(state, &books, today, (rack, rows), theme);
        body = stand;
        turn = pager;
    }
    let content = column![tools(state, width, turn, theme), body].spacing(SPACE_4);
    let frame = card(content, theme).width(Length::Fill);
    if height.is_some() {
        frame.height(Length::Fill).clip(true).into()
    } else {
        frame.into()
    }
}

fn empty(state: &BookshelfState, theme: EstudyTheme) -> View<'_> {
    let (title, hint) = if state.books.is_empty() {
        (
            "Qual livro está com você?",
            "Escreva “Duna, Frank Herbert” aqui e a capa chega sozinha.",
        )
    } else {
        ("Nenhum livro neste recorte", "Mude o filtro ou a busca.")
    };
    let text = column![
        shaped_text(
            title,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary
        ),
        faint(hint, theme),
    ]
    .spacing(SPACE_1);
    let mut line = row![].spacing(SPACE_4).align_y(Alignment::Center);
    if state.books.is_empty() {
        line = line.push(new_book_slot(state, 121.0, theme));
    }
    if let Some(look) = theme.companion.at(PetPlace::Empty) {
        line = line.push(view_pet(look, PetPose::Peek, 72.0));
    }
    line.push(text).into()
}

fn tools<'a>(
    state: &'a BookshelfState,
    width: f32,
    turn: Option<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let title = tile_heading(
        Icon::BookOpen,
        CategoryColor::Lavender,
        "Biblioteca",
        None,
        theme,
    );
    let title = container(title).width(Length::Fixed(140.0));
    let mut statuses = row![].spacing(3.0);
    for filter in BookshelfFilter::ALL {
        let count = state
            .books
            .iter()
            .filter(|b| filter.matches(b.status))
            .count();
        if filter == BookshelfFilter::Paused && count == 0 {
            continue;
        }
        let label = shaped_text(
            format!("{} {count}", filter.label()),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        );
        let message = BookshelfMessage::SetFilter(filter);
        statuses = statuses.push(segment(
            label.into(),
            state.filter == filter,
            message,
            theme,
        ));
    }
    let views = row![
        segment(
            icon_svg(Icon::LayoutGrid, 15.0, theme.text_primary),
            state.library_view == LibraryView::Covers,
            BookshelfMessage::SetLibraryView(LibraryView::Covers),
            theme,
        ),
        segment(
            icon_svg(Icon::List, 15.0, theme.text_primary),
            state.library_view == LibraryView::List,
            BookshelfMessage::SetLibraryView(LibraryView::List),
            theme,
        ),
    ]
    .spacing(3.0);
    let search = text_input("Buscar", &state.search_query)
        .on_input(BookshelfMessage::SearchChanged)
        .padding([6.0, 12.0])
        .size(theme.fs(FONT_SIZE_SM))
        .width(Length::Fixed(if width >= ROOMY_FROM {
            170.0
        } else {
            120.0
        }))
        .style(move |_, status| theme.soft_input_style(status));
    let mut right = row![turn].spacing(SPACE_2).align_y(Alignment::Center);
    if width >= ROOMY_FROM {
        right = right
            .push(shelf_menu(&state.shelves, state.active_shelf_id, theme))
            .push(order_menu(state.order, theme));
    }
    let right = right.push(search).push(tray(views.into(), theme));
    let statuses = tray(statuses.into(), theme);
    if width >= ONE_LINE_FROM {
        row![title, statuses, space().width(Length::Fill), right]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .into()
    } else {
        column![
            row![title, space().width(Length::Fill), right].align_y(Alignment::Center),
            statuses,
        ]
        .spacing(SPACE_2)
        .into()
    }
}

fn tray(content: View<'_>, theme: EstudyTheme) -> View<'_> {
    container(content)
        .padding(3.0)
        .style(move |_| theme.pill_tray_borderless_style())
        .into()
}

fn segment(
    content: View<'_>,
    active: bool,
    message: BookshelfMessage,
    theme: EstudyTheme,
) -> View<'_> {
    button(content)
        .on_press(message)
        .padding([4.0, 11.0])
        .style(move |_, status| {
            let paint = match status {
                _ if active => Some(theme.card),
                button::Status::Hovered => Some(theme.card_hover),
                _ => None,
            };
            button::Style {
                background: paint.map(Into::into),
                text_color: theme.text_primary,
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn shelf_menu<'a>(
    shelves: &[Bookshelf],
    active: Option<estudy_domain::EntityId>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut choices = vec![ShelfChoice {
        id: None,
        name: "Todas as prateleiras".to_string(),
    }];
    choices.extend(shelves.iter().map(|shelf| ShelfChoice {
        id: Some(shelf.id),
        name: shelf.name.clone(),
    }));
    let chosen = choices.iter().find(|choice| choice.id == active).cloned();
    pick_list(choices, chosen, |choice| {
        BookshelfMessage::SelectShelf(choice.id)
    })
    .padding([6.0, 12.0])
    .text_size(theme.fs(FONT_SIZE_XS))
    .style(move |_, status| theme.pick_list_style(status))
    .menu_style(move |_| theme.pick_list_menu_style())
    .into()
}

fn order_menu<'a>(order: BookOrder, theme: EstudyTheme) -> View<'a> {
    pick_list(BookOrder::ALL, Some(order), BookshelfMessage::SetOrder)
        .padding([6.0, 12.0])
        .text_size(theme.fs(FONT_SIZE_XS))
        .style(move |_, status| theme.pick_list_style(status))
        .menu_style(move |_| theme.pick_list_menu_style())
        .into()
}

fn group_of(book: &Book, today: NaiveDate) -> usize {
    match book.status {
        BookStatus::Reading | BookStatus::WantToRead => 0,
        BookStatus::Completed => {
            let this_year = book
                .finished_at
                .is_some_and(|day| day.year() == today.year());
            if this_year { 1 } else { 2 }
        }
        BookStatus::Paused | BookStatus::Abandoned => 3,
    }
}

const GROUPS: [&str; 4] = [
    "Lendo e na fila",
    "Lidos este ano",
    "Lidos antes",
    "Pausados",
];

fn shelves<'a>(
    state: &'a BookshelfState,
    books: &[&'a Book],
    today: NaiveDate,
    (rack, on_page): (Rack, usize),
    theme: EstudyTheme,
) -> (View<'a>, Option<View<'a>>) {
    let mut shelves: Vec<(&'static str, View<'a>)> = Vec::new();
    let mut first = true;
    for (at, name) in GROUPS.into_iter().enumerate() {
        let mut group: Vec<&'a Book> = books
            .iter()
            .copied()
            .filter(|book| group_of(book, today) == at)
            .collect();
        if group.is_empty() {
            continue;
        }
        group.sort_by_key(|book| book.status != BookStatus::Reading);
        let rows = group.len().div_ceil(rack.per_row);
        for (i, chunk) in group.chunks(rack.per_row).enumerate() {
            let free = rack.per_row - chunk.len();
            let last = i + 1 == rows;
            let end = End {
                slot: last && first && free > 0,
                decor: (last && free > usize::from(first)).then_some(
                    theme
                        .companion
                        .at(PetPlace::Shelf)
                        .filter(|_| first)
                        .map_or(Decor::Plant, Decor::Pet),
                ),
            };
            shelves.push((name, shelf_row(state, chunk, end, rack, theme)));
        }
        first = false;
    }
    let (page, pages) = page_of(state.page, shelves.len(), on_page);
    let mut content = column![].spacing(SPACE_3);
    let mut above = "";
    let visible = shelves.into_iter().skip(page.saturating_mul(on_page));
    for (name, shelf) in visible.take(on_page) {
        // Com as prateleiras contadas, o nome se repete para todas terem a mesma altura.
        if name != above || on_page != usize::MAX {
            let label = shaped_text(
                name,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.text_muted,
            );
            content = content.push(container(label).padding(Padding::ZERO.left(LEDGE_INSET)));
        }
        above = name;
        content = content.push(shelf);
    }
    (content.into(), pager(page, pages, theme))
}

/// Página pedida, limitada ao que existe, e o total de páginas.
fn page_of(asked: usize, items: usize, on_page: usize) -> (usize, usize) {
    let pages = items.div_ceil(on_page.max(1)).max(1);
    (asked.min(pages - 1), pages)
}

#[derive(Clone, Copy)]
enum Decor {
    Pet(PetLook),
    Plant,
}

/// O que ocupa a sobra da última tábua de um grupo.
#[derive(Clone, Copy)]
struct End {
    slot: bool,
    decor: Option<Decor>,
}

fn shelf_row<'a>(
    state: &'a BookshelfState,
    books: &[&'a Book],
    end: End,
    rack: Rack,
    theme: EstudyTheme,
) -> View<'a> {
    let mut stand = row![].spacing(rack.gap).align_y(Alignment::End);
    let mut captions = row![].spacing(rack.gap);
    for book in books {
        stand = stand.push(standing_book(state, book, rack, theme));
        captions = captions.push(caption(book, rack, theme));
    }
    if end.slot {
        stand = stand.push(new_book_slot(state, rack.cover, theme));
    }
    if let Some(decor) = end.decor {
        stand = stand.push(space().width(Length::Fill)).push(match decor {
            Decor::Pet(look) => view_pet(look, PetPose::Read, rack.cover * 0.86),
            Decor::Plant => view_plant(rack.cover * 0.88, theme),
        });
    }
    let inset = [0.0, LEDGE_INSET];
    column![
        container(stand).padding(inset),
        ledge(theme),
        container(captions).padding(Padding::from(inset).top(SPACE_2)),
    ]
    .into()
}

/// Tábua fina com luz em cima e sombra embaixo.
fn ledge<'a>(theme: EstudyTheme) -> View<'a> {
    let wood = theme.landscape().wood;
    let grain = Linear::new(Radians(std::f32::consts::PI))
        .add_stop(0.0, mix(wood, theme.card, 0.4))
        .add_stop(1.0, wood);
    container(space())
        .width(Length::Fill)
        .height(Length::Fixed(11.0))
        .style(move |_| container::Style {
            background: Some(iced::Gradient::Linear(grain).into()),
            border: Border {
                radius: 4.0.into(),
                ..Border::default()
            },
            shadow: Shadow {
                color: theme.scrim(0.2),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 7.0,
            },
            ..container::Style::default()
        })
        .into()
}

fn standing_book<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    rack: Rack,
    theme: EstudyTheme,
) -> View<'a> {
    let chosen = state.active_book().is_some_and(|open| open.id == book.id);
    let mut face = stack![cover(state, book, rack.cover, theme)];
    if chosen {
        face = face.push(
            container(space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    border: Border {
                        color: theme.accent,
                        width: 3.0,
                        radius: 5.0.into(),
                    },
                    ..container::Style::default()
                }),
        );
    }
    let face = button(face)
        .on_press(BookshelfMessage::SelectBook(book.id))
        .padding(0)
        .style(|_, _| button::Style::default());
    let base =
        container(lift(face, 5.0, theme)).padding(Padding::ZERO.top(OVERHANG).right(OVERHANG));
    let mark: Option<View<'a>> = match book.status {
        BookStatus::Reading => Some(ribbon(theme)),
        BookStatus::Completed => Some(read_seal(theme)),
        _ => None,
    };
    let mut whole = stack![base];
    if let Some(mark) = mark {
        whole = whole.push(mark);
    }
    container(whole).width(Length::Fixed(rack.cell())).into()
}

/// Selo de lido, na quina de fora da capa.
fn read_seal<'a>(theme: EstudyTheme) -> View<'a> {
    let seal = container(icon_svg(Icon::Check, 13.0, theme.success))
        .center(Length::Fixed(22.0))
        .style(move |_| container::Style {
            shadow: Shadow {
                color: theme.scrim(0.25),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 3.0,
            },
            ..filled(theme.card, RADIUS_PILL)
        });
    container(seal).align_right(Length::Fill).into()
}

/// Fita do livro que está sendo lido.
fn ribbon<'a>(theme: EstudyTheme) -> View<'a> {
    container(view_ribbon(theme))
        .align_right(Length::Fill)
        .padding(Padding::ZERO.right(OVERHANG + 9.0).top(1.0))
        .into()
}

fn caption(book: &Book, rack: Rack, theme: EstudyTheme) -> View<'_> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let room = (rack.cover / 7.0) as usize;
    let mut text = column![one_line(short(&book.title, room), FONT_SIZE_XS, theme)].spacing(2.0);
    text = match book.status {
        BookStatus::Reading | BookStatus::Paused | BookStatus::Abandoned
            if book.total_units > 0 =>
        {
            let color = theme.book_cloth(book.color_index);
            let bar = span_bar((0, book.current_units), book.total_units, color, 4.0, theme);
            text.push(
                row![
                    container(bar)
                        .width(Length::Fill)
                        .center_y(Length::Fixed(18.0)),
                    faint(format!("{}%", book.progress_pct()), theme),
                ]
                .spacing(6.0),
            )
        }
        BookStatus::Completed if book.rating_half_stars.is_some() => {
            text.push(stars(book.rating_half_stars, theme))
        }
        _ if book.total_units > 0 => {
            text.push(faint(format!("{} páginas", book.total_units), theme))
        }
        _ => text.push(faint(short(&book.author, room), theme)),
    };
    container(text)
        .width(Length::Fixed(rack.cell()))
        .padding(Padding::ZERO.right(OVERHANG))
        .into()
}

/// Vaga tracejada: o título digitado aqui vira livro.
fn new_book_slot(state: &BookshelfState, width: f32, theme: EstudyTheme) -> View<'_> {
    let field = text_input("Título, autor", &state.quick_book_title)
        .on_input(BookshelfMessage::QuickBookTitleChanged)
        .on_submit(BookshelfMessage::QuickCreateBook)
        .padding([6.0, 8.0])
        .size(theme.fs(FONT_SIZE_XS))
        .style(move |_, status| theme.soft_input_style(status));
    let content = column![icon_svg(Icon::Plus, 20.0, theme.text_muted), field]
        .spacing(SPACE_2)
        .align_x(Alignment::Center);
    let slot = container(content)
        .padding(SPACE_2)
        .center_x(Length::Fixed(width))
        .center_y(Length::Fixed(width * 1.5));
    dashed_frame(slot, theme.text_muted, None, RADIUS_CHIP)
}

fn list<'a>(
    state: &'a BookshelfState,
    books: &[&'a Book],
    today: NaiveDate,
    room: Option<f32>,
    theme: EstudyTheme,
) -> (View<'a>, Option<View<'a>>) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let on_page = room.map_or(usize::MAX, |room| ((room / LIST_LINE) as usize).max(1));
    let (page, pages) = page_of(state.page, books.len(), on_page);
    let mut lines = column![].spacing(2.0);
    let mut ordered = books.to_vec();
    ordered.sort_by_key(|book| group_of(book, today));
    let visible = ordered.into_iter().skip(page.saturating_mul(on_page));
    for book in visible.take(on_page) {
        lines = lines.push(list_line(state, book, today, theme));
    }
    (lines.into(), pager(page, pages, theme))
}

fn list_line<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let shelf = state
        .shelves
        .iter()
        .find(|s| book.shelf_ids.contains(&s.id));
    let shelf = shelf.map_or_else(String::new, |s| s.name.clone());
    let left = book.total_units.saturating_sub(book.current_units);
    let own_pace = pace_per_day(&state.logs, book.id, today);
    let pace = own_pace.or_else(|| reading_pace(&state.logs, today));
    let (status, when) = match book.status {
        BookStatus::Completed => (
            "terminado".to_string(),
            book.finished_at
                .map_or_else(String::new, |day| day_label(day, today)),
        ),
        BookStatus::WantToRead => (
            if book.total_units == 0 {
                "sem total de páginas".to_string()
            } else {
                format!("{} páginas", book.total_units)
            },
            days_left(book, pace).map_or_else(String::new, |d| format!("~{}", days_text(d))),
        ),
        _ => (
            format!("{}% · faltam {left}", book.progress_pct()),
            days_left(book, pace).map_or_else(String::new, |days| {
                let end = today + Duration::days(i64::from(days));
                format!("até {}", day_label(end, today))
            }),
        ),
    };
    let color = theme.book_cloth(book.color_index);
    let done = (0, book.current_units);
    let progress = if book.current_units == 0 {
        column![faint(status, theme)]
    } else {
        column![
            span_bar(done, book.total_units, color, 6.0, theme),
            faint(status, theme),
        ]
        .spacing(3.0)
    };
    let part = |share: u16| Length::FillPortion(share);
    let line = row![
        cover(state, book, 30.0, theme),
        column![
            one_line(book.title.clone(), FONT_SIZE_BASE, theme),
            faint(book.author.clone(), theme),
        ]
        .width(part(22)),
        faint(shelf, theme).width(part(10)),
        progress.width(part(16)),
        faint(when, theme).width(part(9)),
        container(stars(book.rating_half_stars, theme)).width(part(8)),
    ]
    .spacing(SPACE_4)
    .align_y(Alignment::Center);
    let chosen = state.active_book().is_some_and(|open| open.id == book.id);
    button(line)
        .on_press(BookshelfMessage::SelectBook(book.id))
        .padding([6.0, 10.0])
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
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_fill_the_ledge_without_overflowing() {
        for (inner, roomy) in [
            (1434.0, true),
            (946.0, false),
            (640.0, false),
            (200.0, false),
        ] {
            let rack = Rack::for_width(inner, roomy);
            #[allow(clippy::cast_precision_loss)]
            let used = rack.per_row as f32 * (rack.cell() + rack.gap) - rack.gap;
            assert!(rack.per_row == 2 || used <= inner - LEDGE_INSET * 2.0);
        }
        assert_eq!(Rack::for_width(1434.0, true).per_row, 10);
    }

    #[test]
    fn shelves_on_a_page_fit_the_height() {
        let theme = EstudyTheme::resolve(
            estudy_ui_kit::ThemePreset::OlivaOrganico,
            estudy_ui_kit::ThemeMode::Light,
        );
        for (room, inner, roomy) in [
            (582.0, 1434.0, true),
            (303.0, 946.0, false),
            (900.0, 1900.0, true),
        ] {
            let (rack, rows) = Rack::for_width(inner, roomy).for_height(room, inner, theme);
            #[allow(clippy::cast_precision_loss)]
            let used = rack.shelf(theme) * rows as f32 - SPACE_3;
            assert!(rows >= 1 && used <= room + 0.5, "{room}: {rows} de {used}");
        }
    }

    #[test]
    fn a_page_past_the_end_shows_the_last_one() {
        assert_eq!(page_of(9, 5, 2), (2, 3));
        assert_eq!(page_of(0, 0, 2), (0, 1));
        assert_eq!(page_of(3, 5, usize::MAX), (0, 1));
    }
}
