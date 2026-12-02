//! Interface da Estante de Leituras em Split-View (`7fr / 5fr`) e *Reader Companion*.

use estudy_domain::{Book, BookFormat, BookStatus};
use estudy_ui_kit::widgets::{
    card, color_dot, editorial_page_header, empty_placeholder, hairline_divider, icon_svg,
    pill_chip, progress_track, section_header, segmented_switch, shaped_text, soft_surface,
    status_badge,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF,
    FONT_SERIF_MEDIUM, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CHIP,
    RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_4, SPACE_5, SPACE_6,
};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Border, Color, Element, Length};

use super::state::{BookshelfFilter, BookshelfMessage, BookshelfState};

const FILTER_SWITCH_ITEMS: [(BookshelfFilter, &str); 5] = [
    (BookshelfFilter::All, "Tudo"),
    (BookshelfFilter::Reading, "Lendo"),
    (BookshelfFilter::WantToRead, "Quero ler"),
    (BookshelfFilter::Completed, "Concluídos"),
    (BookshelfFilter::Paused, "Pausados"),
];

/// Renderiza a Estante de Leituras em Split-View responsivo sem modais intrusivos.
pub fn view_bookshelf<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let header_actions = view_header_actions(state, theme, map_msg.clone());
    let header = editorial_page_header(
        "ESTUDY  /  ESTANTE",
        "Estante",
        "Leituras em curso e citações",
        Some(header_actions),
        theme,
    );

    let left_catalog = view_catalog_column(state, theme, map_msg.clone());
    let right_companion = view_reader_companion(state, theme, map_msg);

    let split_body: Element<'a, Message> = if content_width >= 960.0 {
        row![
            container(left_catalog).width(Length::FillPortion(7)),
            container(right_companion).width(Length::FillPortion(5)),
        ]
        .spacing(SPACE_4)
        .align_y(Alignment::Start)
        .width(Length::Fill)
        .into()
    } else {
        column![left_catalog, right_companion]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .into()
    };

    scrollable(
        container(
            container(
                column![header, split_body]
                    .spacing(SPACE_4)
                    .width(Length::Fill),
            )
            .max_width(1360.0)
            .width(Length::Fill),
        )
        .padding([SPACE_5, SPACE_6])
        .center_x(Length::Fill)
        .width(Length::Fill),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(5).scroller_width(5),
    ))
    .style(move |_, status| theme.subtle_scrollbar_style(status))
    .height(Length::Fill)
    .into()
}

fn view_header_actions<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let done = state.completed_books_count();
    #[allow(clippy::cast_precision_loss)]
    let ratio = (done as f32) / f32::from(state.annual_goal_books.max(1));

    let goal_pill = container(
        row![
            shaped_text(
                format!(
                    "Meta {}: {done}/{}",
                    state.goal_year, state.annual_goal_books
                ),
                FONT_SIZE_XS,
                FONT_MONO,
                theme.text_primary,
            ),
            button(shaped_text("-", FONT_SIZE_XS, FONT_MONO, theme.text_muted))
                .on_press(map_msg(BookshelfMessage::ShiftAnnualGoal(-1)))
                .padding([2.0, 6.0])
                .style(move |_, status| theme.subtle_button_style(status)),
            button(shaped_text("+", FONT_SIZE_XS, FONT_MONO, theme.text_muted))
                .on_press(map_msg(BookshelfMessage::ShiftAnnualGoal(1)))
                .padding([2.0, 6.0])
                .style(move |_, status| theme.subtle_button_style(status)),
            container(progress_track(ratio, theme.accent, theme)).width(Length::Fixed(56.0)),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .padding([6.0, 12.0])
    .style(move |_| theme.card_style());

    let tbr_btn = button(
        row![
            icon_svg(Icon::Dices, 15.0, theme.on_accent),
            shaped_text(
                "Sortear TBR",
                FONT_SIZE_SM,
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(BookshelfMessage::PickRandomTbr))
    .padding([8.0, 14.0])
    .style(move |_, status| theme.primary_button_style(status));

    row![goal_pill, tbr_btn]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .wrap()
        .into()
}

fn view_catalog_column<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let on_search = map_msg.clone();
    let search_input = text_input("Buscar título, autor ou gênero...", &state.search_query)
        .on_input(move |q| on_search(BookshelfMessage::SearchChanged(q)))
        .padding([8.0, 12.0])
        .size(FONT_SIZE_SM)
        .style(move |_, status| theme.soft_input_style(status))
        .width(Length::Fill);

    let filter_switch = segmented_switch(
        &FILTER_SWITCH_ITEMS,
        state.filter,
        {
            let map = map_msg.clone();
            move |f| map(BookshelfMessage::SetFilter(f))
        },
        theme,
    );

    let shelves_row = view_shelf_strip(state, theme, map_msg.clone());

    let on_quick = map_msg.clone();
    let quick_add = row![
        text_input(
            "+ Adicionar livro (Título — Autor)...",
            &state.quick_book_title,
        )
        .on_input(move |v| on_quick(BookshelfMessage::QuickBookTitleChanged(v)))
        .on_submit(map_msg(BookshelfMessage::QuickCreateBook))
        .padding([8.0, 12.0])
        .size(FONT_SIZE_SM)
        .style(move |_, status| theme.soft_input_style(status))
        .width(Length::Fill),
        button(icon_svg(Icon::Plus, 15.0, theme.on_accent))
            .on_press(map_msg(BookshelfMessage::QuickCreateBook))
            .padding([8.0, 12.0])
            .style(move |_, status| theme.primary_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let filtered = state.filtered_books();
    let list_body: Element<'a, Message> = if filtered.is_empty() {
        empty_placeholder(
            Icon::BookOpen,
            "Nenhum livro neste recorte",
            "Limpe o filtro ativo ou adicione um novo título na barra acima.",
            None,
            theme,
        )
    } else {
        let mut cards = column![].spacing(SPACE_2).width(Length::Fill);
        for book in filtered {
            let selected = state.selected_book_id.as_ref() == Some(&book.id);
            cards = cards.push(view_book_card(book, selected, theme, map_msg.clone()));
        }
        cards.into()
    };

    card(
        column![
            search_input,
            filter_switch,
            shelves_row,
            quick_add,
            hairline_divider(theme),
            list_body,
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_shelf_strip<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut strip = row![pill_chip(
        "Todas prateleiras",
        None,
        None,
        state.active_shelf_id.is_none(),
        map_msg(BookshelfMessage::SelectShelf(None)),
        theme,
    )]
    .spacing(6.0)
    .align_y(Alignment::Center);

    for shelf in &state.shelves {
        let active = state.active_shelf_id.as_ref() == Some(&shelf.id);
        strip = strip.push(pill_chip(
            &shelf.name,
            None,
            None,
            active,
            map_msg(BookshelfMessage::SelectShelf(Some(shelf.id.clone()))),
            theme,
        ));
    }

    let on_shelf = map_msg.clone();
    strip = strip.push(
        text_input("+ Prateleira...", &state.new_shelf_name)
            .on_input(move |v| on_shelf(BookshelfMessage::NewShelfNameChanged(v)))
            .on_submit(map_msg(BookshelfMessage::CreateShelf))
            .padding([5.0, 10.0])
            .size(FONT_SIZE_XS)
            .width(Length::Fixed(130.0))
            .style(move |_, status| theme.soft_input_style(status)),
    );

    strip.wrap().into()
}

fn view_book_card<'a, Message: Clone + 'a>(
    book: &'a Book,
    selected: bool,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let color = CategoryColor::from_index(book.color_index).solid(theme);
    let pct = book.progress_pct();
    let book_id = book.id.clone();

    let cover_thumb = view_book_cover(book, false, theme);

    let select_info = view_book_card_info(book, pct, color, theme, map_msg.clone());
    let mut row_items = row![cover_thumb, select_info]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    if book.status == BookStatus::Reading {
        row_items = row_items
            .push(
                button(shaped_text("+5p", FONT_SIZE_XS, FONT_MONO, theme.accent))
                    .on_press(map_msg(BookshelfMessage::AdvanceProgress {
                        book_id: book_id.clone(),
                        delta: 5,
                    }))
                    .padding([5.0, 8.0])
                    .style(move |_, status| theme.ghost_button_style(status)),
            )
            .push(
                button(shaped_text("+10p", FONT_SIZE_XS, FONT_MONO, theme.accent))
                    .on_press(map_msg(BookshelfMessage::AdvanceProgress {
                        book_id,
                        delta: 10,
                    }))
                    .padding([5.0, 8.0])
                    .style(move |_, status| theme.ghost_button_style(status)),
            );
    } else {
        row_items = row_items.push(status_badge(book.status.label(), color, theme));
    }

    container(row_items)
        .padding([SPACE_2, SPACE_3])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(
                if selected {
                    theme.accent_subtle
                } else {
                    theme.surface_soft
                }
                .into(),
            ),
            border: Border {
                color: if selected {
                    theme.accent
                } else {
                    theme.border_subtle
                },
                width: 1.0,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn view_book_card_info<'a, Message: Clone + 'a>(
    book: &'a Book,
    pct: u8,
    color: Color,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let ratio = f32::from(pct) / 100.0;
    let mut meta_row = row![
        shaped_text(
            if book.author.is_empty() {
                "Autor a definir"
            } else {
                book.author.as_str()
            },
            FONT_SIZE_XS,
            FONT_SANS,
            theme.text_muted,
        ),
        shaped_text("·", FONT_SIZE_XS, FONT_SANS, theme.text_muted),
        shaped_text(
            book.format.label(),
            FONT_SIZE_XS,
            FONT_SANS,
            theme.text_muted
        ),
    ]
    .spacing(5.0)
    .align_y(Alignment::Center);

    if book.open_library_key.is_some() {
        meta_row = meta_row.push(status_badge("OL", theme.accent, theme));
    }

    button(
        column![
            text(&book.title)
                .size(FONT_SIZE_MD)
                .font(FONT_SERIF_MEDIUM)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            meta_row,
            row![
                container(progress_track(ratio, color, theme)).width(Length::Fill),
                shaped_text(
                    format!(
                        "{}/{} {} ({pct}%)",
                        book.current_units,
                        book.total_units,
                        book.progress_unit.short_label()
                    ),
                    FONT_SIZE_XS,
                    FONT_MONO,
                    theme.text_muted,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        ]
        .spacing(4.0)
        .width(Length::Fill),
    )
    .on_press(map_msg(BookshelfMessage::SelectBook(book.id.clone())))
    .padding([4.0, 6.0])
    .width(Length::Fill)
    .style(move |_, status| theme.subtle_button_style(status))
    .into()
}

fn view_reader_companion<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(book) = state.active_book() else {
        return card(
            empty_placeholder(
                Icon::BookOpen,
                "Reader Companion vazio",
                "Selecione um livro à esquerda ou cadastre o primeiro título acima.",
                None,
                theme,
            ),
            theme,
        )
        .width(Length::Fill)
        .into();
    };

    let color = CategoryColor::from_index(book.color_index).solid(theme);
    let pct = book.progress_pct();
    let book_id = book.id.clone();

    let status_row = view_status_pills(book, theme, map_msg.clone());
    let progress_row = view_progress_controls(book, pct, color, theme, map_msg.clone());
    let metadata_section = view_metadata_and_rating(book, theme, map_msg.clone());
    let quotes_section = view_quotes_section(state, book, theme, map_msg.clone());

    let focus_btn = button(
        row![
            icon_svg(Icon::Play, 14.0, theme.on_accent),
            shaped_text(
                "Ler em Foco",
                FONT_SIZE_SM,
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(BookshelfMessage::StartReadingFocus(
        book_id.clone(),
    )))
    .padding([7.0, 14.0])
    .style(move |_, status| theme.primary_button_style(status));

    let delete_btn = button(icon_svg(Icon::Trash2, 14.0, theme.danger))
        .on_press(map_msg(BookshelfMessage::RemoveBook(book_id)))
        .padding([6.0, 8.0])
        .style(move |_, status| theme.subtle_button_style(status));

    card(
        column![
            row![
                color_dot(color),
                shaped_text(
                    "READER COMPANION",
                    FONT_SIZE_XS,
                    FONT_SANS_SEMIBOLD,
                    theme.text_muted
                ),
                container(delete_btn)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
            row![
                view_book_cover(book, true, theme),
                column![
                    text(&book.title)
                        .size(FONT_SIZE_XL)
                        .font(FONT_SERIF)
                        .color(theme.text_primary)
                        .shaping(text::Shaping::Advanced),
                    text(if book.author.is_empty() {
                        "Autor não informado"
                    } else {
                        book.author.as_str()
                    })
                    .size(FONT_SIZE_SM)
                    .color(theme.text_muted),
                    row![focus_btn, status_badge(book.status.label(), color, theme)]
                        .spacing(SPACE_2)
                        .align_y(Alignment::Center),
                ]
                .spacing(SPACE_2)
                .width(Length::Fill),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
            status_row,
            hairline_divider(theme),
            progress_row,
            hairline_divider(theme),
            metadata_section,
            hairline_divider(theme),
            quotes_section,
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_status_pills<'a, Message: Clone + 'a>(
    book: &'a Book,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut row_items = row![].spacing(6.0).align_y(Alignment::Center);
    for status in BookStatus::ALL {
        let active = book.status == status;
        row_items = row_items.push(pill_chip(
            status.label(),
            None,
            None,
            active,
            map_msg(BookshelfMessage::SetBookStatus {
                book_id: book.id.clone(),
                status,
            }),
            theme,
        ));
    }
    row_items.wrap().into()
}

fn view_progress_controls<'a, Message: Clone + 'a>(
    book: &'a Book,
    pct: u8,
    color: Color,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut quick_row = row![].spacing(6.0).align_y(Alignment::Center);
    for delta in [5_u32, 10, 25] {
        quick_row = quick_row.push(
            button(shaped_text(
                format!("+{delta} {}", book.progress_unit.short_label()),
                FONT_SIZE_XS,
                FONT_MONO,
                theme.text_primary,
            ))
            .on_press(map_msg(BookshelfMessage::AdvanceProgress {
                book_id: book.id.clone(),
                delta,
            }))
            .padding([6.0, 10.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }

    column![
        row![
            shaped_text(
                "Progresso de leitura",
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.text_muted
            ),
            container(shaped_text(
                format!(
                    "{}/{} {} · {pct}%",
                    book.current_units,
                    book.total_units,
                    book.progress_unit.short_label()
                ),
                FONT_SIZE_XS,
                FONT_MONO,
                theme.text_primary,
            ))
            .align_x(Alignment::End)
            .width(Length::Fill),
        ]
        .align_y(Alignment::Center),
        progress_track(f32::from(pct) / 100.0, color, theme),
        quick_row.wrap(),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

fn view_metadata_and_rating<'a, Message: Clone + 'a>(
    book: &'a Book,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let on_author = map_msg.clone();
    let on_total = map_msg.clone();
    let on_ol = map_msg.clone();
    let total_str = book.total_units.to_string();
    let ol_str = book.open_library_key.as_deref().unwrap_or("");

    let mut rating_row = row![shaped_text(
        "Nota:",
        FONT_SIZE_XS,
        FONT_SANS_SEMIBOLD,
        theme.text_muted
    ),]
    .spacing(5.0)
    .align_y(Alignment::Center);
    for star_idx in 1_u8..=5 {
        let half_value = star_idx * 2;
        let current = book.rating_half_stars.unwrap_or(0);
        let filled = current >= half_value;
        let star_icon = if filled { Icon::StarFilled } else { Icon::Star };
        rating_row = rating_row.push(
            button(icon_svg(
                star_icon,
                16.0,
                if filled {
                    theme.warning
                } else {
                    theme.text_muted
                },
            ))
            .on_press(map_msg(BookshelfMessage::SetRating {
                book_id: book.id.clone(),
                half_stars: if current == half_value {
                    None
                } else {
                    Some(half_value)
                },
            }))
            .padding(3.0)
            .style(move |_, status| theme.subtle_button_style(status)),
        );
    }
    if let Some(hs) = book.rating_half_stars {
        rating_row = rating_row.push(shaped_text(
            format!("{}.{}★", hs / 2, (hs % 2) * 5),
            FONT_SIZE_XS,
            FONT_MONO,
            theme.text_primary,
        ));
    }

    let mut format_row = row![].spacing(5.0).align_y(Alignment::Center);
    for format in BookFormat::ALL {
        format_row = format_row.push(pill_chip(
            format.label(),
            None,
            None,
            book.format == format,
            map_msg(BookshelfMessage::FormatChanged(format)),
            theme,
        ));
    }

    let cover_hint = book.open_library_cover_url().map_or_else(
        || "Opcional: informe ISBN ou ID OL para vincular capa".to_string(),
        |url| format!("Capa Open Library vinculada: {url}"),
    );

    column![
        row![
            text_input("Autor...", &book.author)
                .on_input(move |v| on_author(BookshelfMessage::AuthorChanged(v)))
                .padding([7.0, 10.0])
                .size(FONT_SIZE_SM)
                .style(move |_, status| theme.soft_input_style(status))
                .width(Length::Fill),
            text_input("Total", &total_str)
                .on_input(move |v| on_total(BookshelfMessage::TotalUnitsChanged(v)))
                .padding([7.0, 10.0])
                .size(FONT_SIZE_SM)
                .width(Length::Fixed(78.0))
                .style(move |_, status| theme.soft_input_style(status)),
        ]
        .spacing(SPACE_2),
        rating_row,
        format_row.wrap(),
        text_input("Open Library / ISBN (ex.: 9781449373320)", ol_str)
            .on_input(move |v| on_ol(BookshelfMessage::OpenLibraryKeyChanged(v)))
            .padding([7.0, 10.0])
            .size(FONT_SIZE_XS)
            .style(move |_, status| theme.soft_input_style(status))
            .width(Length::Fill),
        shaped_text(cover_hint, FONT_SIZE_XS, FONT_MONO, theme.text_muted),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

fn view_quotes_section<'a, Message: Clone + 'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    theme: EstudyTheme,
    map_msg: impl Fn(BookshelfMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut shelves_chips = row![].spacing(5.0).align_y(Alignment::Center);
    for shelf in &state.shelves {
        let linked = book.shelf_ids.contains(&shelf.id);
        shelves_chips = shelves_chips.push(pill_chip(
            &shelf.name,
            None,
            None,
            linked,
            map_msg(BookshelfMessage::ToggleBookShelf {
                book_id: book.id.clone(),
                shelf_id: shelf.id.clone(),
            }),
            theme,
        ));
    }

    let on_qt = map_msg.clone();
    let on_pg = map_msg.clone();
    let add_quote_row = row![
        text_input("Trecho ou citação marcante...", &state.new_quote_text)
            .on_input(move |v| on_qt(BookshelfMessage::NewQuoteTextChanged(v)))
            .on_submit(map_msg(BookshelfMessage::AddQuote))
            .padding([7.0, 10.0])
            .size(FONT_SIZE_SM)
            .style(move |_, status| theme.soft_input_style(status))
            .width(Length::Fill),
        text_input("pág.", &state.new_quote_page)
            .on_input(move |v| on_pg(BookshelfMessage::NewQuotePageChanged(v)))
            .padding([7.0, 10.0])
            .size(FONT_SIZE_XS)
            .width(Length::Fixed(64.0))
            .style(move |_, status| theme.soft_input_style(status)),
        button(icon_svg(Icon::Plus, 14.0, theme.on_accent))
            .on_press(map_msg(BookshelfMessage::AddQuote))
            .padding([7.0, 10.0])
            .style(move |_, status| theme.primary_button_style(status)),
    ]
    .spacing(SPACE_2);

    let mut quotes_col = column![].spacing(SPACE_2).width(Length::Fill);
    for quote in book.quotes.iter().take(4) {
        quotes_col = quotes_col.push(soft_surface(
            column![
                shaped_text(
                    format!("“{}”", quote.quote_text),
                    FONT_SIZE_SM,
                    FONT_SANS,
                    theme.text_primary,
                ),
                shaped_text(
                    if quote.page_ref.is_empty() {
                        "Sem página"
                    } else {
                        quote.page_ref.as_str()
                    },
                    FONT_SIZE_XS,
                    FONT_MONO,
                    theme.text_muted,
                ),
            ]
            .spacing(3.0)
            .width(Length::Fill),
            theme,
        ));
    }

    column![
        shelves_chips.wrap(),
        section_header(
            Icon::Quote,
            format!("Citações ({})", book.quotes.len()),
            theme
        ),
        add_quote_row,
        quotes_col,
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

/// Capa visual do livro (miniatura na lista ou destaque no Reader Companion).
fn view_book_cover<'a, Message: 'a>(
    book: &'a Book,
    large: bool,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let color = CategoryColor::from_index(book.color_index).solid(theme);
    let (width, height) = if large { (72.0, 102.0) } else { (38.0, 54.0) };
    let initials: String = book
        .title
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let initials_label = if initials.is_empty() {
        "LV".to_string()
    } else {
        initials
    };

    let spine = container(text("").size(1))
        .width(Length::Fixed(if large { 5.0 } else { 3.5 }))
        .height(Length::Fixed(height))
        .style(move |_| container::Style {
            background: Some(color.into()),
            ..container::Style::default()
        });

    let mut art_col = column![
        container(
            text(initials_label)
                .font(FONT_SERIF)
                .size(if large { 20.0 } else { 12.0 })
                .color(color),
        )
        .width(Length::Fill)
        .center_x(Length::Fill),
    ]
    .spacing(if large { 4.0 } else { 1.0 })
    .align_x(Alignment::Center)
    .width(Length::Fill);

    if large {
        let ol_badge = if book.open_library_key.is_some() {
            "OL"
        } else {
            book.format.label()
        };
        art_col = art_col.push(
            text(ol_badge)
                .font(FONT_MONO)
                .size(9.0)
                .color(theme.text_muted),
        );
    }

    let cover_bg = iced::Color { a: 0.14, ..color };
    container(
        row![
            spine,
            container(art_col)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(if large { 6.0 } else { 3.0 }),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .clip(true)
    .style(move |_| container::Style {
        background: Some(cover_bg.into()),
        border: Border {
            color: iced::Color { a: 0.45, ..color },
            width: 1.0,
            radius: RADIUS_CHIP.into(),
        },
        ..container::Style::default()
    })
    .into()
}
