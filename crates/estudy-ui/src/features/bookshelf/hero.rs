//! Topo da Leitura: livro aberto, último trecho e o dia.

use chrono::{Duration, NaiveDate};
use estudy_domain::{Book, BookStatus, days_left, pace_per_day, pages_on};
use estudy_ui_kit::widgets::{book_cover, card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon,
    RADIUS_CARD, RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, space, stack, text_input};
use iced::{Alignment, Element, Length, Size};

use super::bookcase::view_cover;
use super::drawings::{view_ring, view_road};
use super::state::{BookshelfMessage, BookshelfState};
use super::view::{ReadingLinks, volume_of};
use crate::shared::cards::{badge, filled};

/// Altura comum das três peças do topo.
const HEIGHT: f32 = 194.0;
/// Largura mínima para o trecho ficar ao lado do livro.
const QUOTE_FROM: f32 = 860.0;
/// Largura mínima para o cartão do dia ficar ao lado.
const TODAY_FROM: f32 = 640.0;

pub(super) fn view_hero<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    links: &ReadingLinks,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    // Capa real quando há imagem; senão, a mesma desenhada na estante.
    let cover = match state.cover_handle(book.id) {
        Some(handle) => book_cover(
            &book.title,
            &book.author,
            book.color_index,
            122.0,
            Some(handle),
            theme,
        ),
        None => view_cover(volume_of(book), Size::new(127.0, 188.0), theme),
    };
    let mut line = row![cover, info(state, book, links, today, theme, map)]
        .spacing(SPACE_4)
        .height(Length::Fixed(HEIGHT));
    if width >= QUOTE_FROM {
        line = line.push(quote_page(state, book, theme, map));
    }
    if width >= TODAY_FROM {
        line = line.push(today_card(state, today, theme));
    }
    card(line, theme).width(Length::Fill).into()
}

fn info<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    links: &ReadingLinks,
    today: NaiveDate,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let author = if book.author.is_empty() {
        "Autor não informado"
    } else {
        book.author.as_str()
    };
    let share = f32::from(book.progress_pct()) / 100.0;
    let lavender = CategoryColor::Lavender.solid(theme);
    column![
        shaped_text(
            book.title.clone(),
            theme.fs(FONT_SIZE_LG),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        row![
            shaped_text(author, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted),
            stars(book, theme, map),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
        tags(state, book, links, theme),
        space().height(Length::Fill),
        view_road(share, lavender, theme),
        shaped_text(
            position_line(state, book, today),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
        actions(state, book, theme, map),
    ]
    .spacing(6.0)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Posição, o que falta e a previsão, só com o que foi informado.
fn position_line(state: &BookshelfState, book: &Book, today: NaiveDate) -> String {
    let unit = book.progress_unit.short_label();
    if book.status == BookStatus::Completed {
        return "Lido".to_string();
    }
    if book.total_units == 0 {
        return format!(
            "{} {unit} · informe o total na ficha para ver a previsão",
            book.current_units
        );
    }
    let left = book.total_units.saturating_sub(book.current_units);
    let mut line = format!(
        "{}% · {} de {} {unit} · faltam {left}",
        book.progress_pct(),
        book.current_units,
        book.total_units
    );
    if let Some(days) = days_left(book, pace_per_day(&state.logs, book.id, today)) {
        let noun = if days == 1 { "dia" } else { "dias" };
        line = format!("{line} · cerca de {days} {noun} no seu ritmo");
    }
    line
}

fn stars<'a, Message: Clone + 'a>(
    book: &Book,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let current = book.rating_half_stars.unwrap_or(0);
    let mut line = row![];
    for star in 1_u8..=5 {
        let value = star * 2;
        let (icon, ink) = if current >= value {
            (Icon::StarFilled, theme.warning)
        } else {
            (Icon::Star, theme.text_muted)
        };
        line = line.push(
            button(icon_svg(icon, 14.0, ink))
                .on_press(map(BookshelfMessage::SetRating {
                    book_id: book.id,
                    half_stars: (current != value).then_some(value),
                }))
                .padding(2.0)
                .style(move |_, status| theme.subtle_button_style(status)),
        );
    }
    line.into()
}

/// Matéria ligada e prateleiras do livro.
fn tags<'a, Message: 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    links: &ReadingLinks,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut line = row![].spacing(6.0);
    if let Some((name, color)) = &links.subject {
        let category = CategoryColor::from_index(*color);
        line = line.push(badge(
            name.clone(),
            category.solid(theme),
            category.chip(theme),
            theme,
        ));
    }
    for shelf in state
        .shelves
        .iter()
        .filter(|s| book.shelf_ids.contains(&s.id))
    {
        line = line.push(badge(
            shelf.name.clone(),
            theme.text_muted,
            theme.surface_soft,
            theme,
        ));
    }
    line.into()
}

fn actions<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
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
    .on_press(map(BookshelfMessage::StartReadingFocus(book.id)))
    .padding([7.0, 12.0])
    .style(move |_, status| theme.pill_button_style(true, status));
    let typed = map.clone();
    let page = text_input(&book.current_units.to_string(), &state.page_draft)
        .on_input(move |v| typed(BookshelfMessage::PageDraftChanged(v)))
        .on_submit(map(BookshelfMessage::SavePage))
        .padding([6.0, 8.0])
        .size(theme.fs(FONT_SIZE_SM))
        .width(Length::Fixed(58.0))
        .style(move |_, status| theme.soft_input_style(status));
    let small = |label: &'static str, message| {
        button(shaped_text(
            label,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .on_press(map(message))
        .padding([7.0, 9.0])
        .style(move |_, status| theme.ghost_button_style(status))
    };
    row![
        read,
        shaped_text(
            "parei na",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted
        ),
        page,
        small("Salvar", BookshelfMessage::SavePage),
        small("Ficha", BookshelfMessage::ToggleDetails),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

/// Folha pautada com o último trecho do livro e o que fazer com ele.
fn quote_page<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let ochre = CategoryColor::Ochre;
    let link = |label: &'static str, message| {
        button(shaped_text(
            label,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            ochre.solid(theme),
        ))
        .on_press(map(message))
        .padding([3.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status))
    };
    let latest = book.quotes.first();
    let content: Element<'a, Message> = if state.quote_form_open {
        quote_form(state, theme, map)
    } else if let Some(quote) = latest {
        let mut text: String = quote.quote_text.chars().take(150).collect();
        if text.len() < quote.quote_text.len() {
            text.push('…');
        }
        column![
            shaped_text(
                if quote.page_ref.is_empty() {
                    "último trecho".to_string()
                } else {
                    format!("último trecho · {}", quote.page_ref)
                },
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                ochre.solid(theme),
            ),
            shaped_text(
                format!("“{text}”"),
                theme.fs(FONT_SIZE_MD),
                FONT_SERIF,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_2)
        .into()
    } else {
        shaped_text(
            "Guarde aqui uma frase que valha reler.",
            theme.fs(FONT_SIZE_MD),
            FONT_SERIF,
            theme.text_muted,
        )
        .into()
    };
    let mut foot = row![].spacing(2.0);
    if let (Some(quote), false) = (latest, state.quote_form_open) {
        let ids = (book.id, quote.id);
        foot = foot
            .push(link(
                "→ nota",
                BookshelfMessage::QuoteToNote {
                    book_id: ids.0,
                    quote_id: ids.1,
                },
            ))
            .push(link(
                "→ cartão",
                BookshelfMessage::QuoteToCard {
                    book_id: ids.0,
                    quote_id: ids.1,
                },
            ));
    }
    foot = foot.push(link(
        if state.quote_form_open {
            "Fechar"
        } else {
            "+ trecho"
        },
        BookshelfMessage::ToggleQuoteForm,
    ));
    let sheet = container(column![content, space().height(Length::Fill), foot].spacing(SPACE_2))
        .padding([SPACE_3, SPACE_3])
        .width(Length::Fixed(216.0))
        .height(Length::Fill)
        .clip(true)
        .style(move |_| filled(ochre.tint(theme), RADIUS_CONTROL));
    // Marcador preso no alto da folha.
    let marker = container(
        container(space().width(12.0).height(26.0))
            .style(move |_| filled(CategoryColor::Coral.solid(theme), 2.0)),
    )
    .align_right(Length::Fixed(216.0))
    .padding([0.0, SPACE_4]);
    stack![sheet, marker].into()
}

fn quote_form<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    theme: EstudyTheme,
    map: &(impl Fn(BookshelfMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let text = map.clone();
    let page = map.clone();
    let field = |hint: &'static str, value: &str| {
        text_input(hint, value)
            .padding([7.0, 9.0])
            .size(theme.fs(FONT_SIZE_SM))
            .style(move |_, status| theme.soft_input_style(status))
    };
    column![
        field("Trecho", &state.new_quote_text)
            .on_input(move |v| text(BookshelfMessage::NewQuoteTextChanged(v)))
            .on_submit(map(BookshelfMessage::AddQuote)),
        field("Página", &state.new_quote_page)
            .on_input(move |v| page(BookshelfMessage::NewQuotePageChanged(v)))
            .on_submit(map(BookshelfMessage::AddQuote)),
        button(shaped_text(
            "Guardar trecho",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.on_accent,
        ))
        .on_press(map(BookshelfMessage::AddQuote))
        .padding([7.0, 12.0])
        .style(move |_, status| theme.pill_button_style(true, status)),
    ]
    .spacing(SPACE_2)
    .into()
}

/// Páginas de hoje frente ao melhor dia da semana.
fn today_card<'a, Message: 'a>(
    state: &BookshelfState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let week: Vec<u32> = (0..7)
        .rev()
        .map(|ago| pages_on(&state.logs, today - Duration::days(ago)))
        .collect();
    let now = week.last().copied().unwrap_or(0);
    let best = week.iter().copied().max().unwrap_or(0).max(1);
    let sage = CategoryColor::Sage;
    let mut bars = row![].spacing(4.0).align_y(Alignment::End);
    for pages in &week {
        #[allow(clippy::cast_precision_loss)]
        let height = 3.0 + 18.0 * (*pages as f32 / best as f32);
        bars = bars.push(
            container(space().width(9.0).height(height))
                .style(move |_| filled(sage.solid(theme), 3.0)),
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let share = now as f32 / best as f32;
    let count = container(
        column![
            shaped_text(
                now.to_string(),
                theme.fs(FONT_SIZE_XL),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(
                "páginas",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted
            ),
        ]
        .align_x(Alignment::Center),
    )
    .center(Length::Fixed(76.0));
    let total: u32 = week.iter().sum();
    container(
        column![
            shaped_text(
                "Hoje",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                sage.solid(theme)
            ),
            stack![view_ring(share, 76.0, theme), count],
            container(bars).align_bottom(Length::Fixed(22.0)),
            shaped_text(
                format!("{total} na semana"),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(6.0)
        .align_x(Alignment::Center),
    )
    .padding(SPACE_2)
    .center_x(Length::Fixed(124.0))
    .height(Length::Fill)
    .style(move |_| filled(sage.chip(theme), RADIUS_CARD))
    .into()
}
