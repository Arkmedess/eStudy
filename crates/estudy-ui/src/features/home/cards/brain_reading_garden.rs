//! Cartões da ala direita da Home (`3 Segundo Cérebro`, `Leitura em Curso` e `Jardim & Enfeites`).

use estudy_domain::{Book, FocusPhase, KnowledgeNote};
use estudy_ui_kit::widgets::{
    book_cover, card, hairline_divider, icon_svg, progress_track, shaped_text, soft_pill_chip,
    step_badge,
};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, image, row, text};
use iced::{Alignment, Border, Element, Length};

use super::{HomeDeskEvent, micro_pill, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::focus::FocusState;
use crate::features::home::garden_canvas::view_garden_bed_canvas;
use crate::features::home::state::{
    BotanicalStage, GardenOrnament, HomeDashboardData, HomeMessage, botanical_stage_for_cycles,
};
use crate::features::home::view::HomeViewProps;
use crate::features::second_brain::{
    SecondBrainMessage, SecondBrainState, view_notes_graph_canvas,
};

pub(in crate::features::home) fn view_home_brain_card(
    brain: &SecondBrainState,
    content_width: f32,
    target_height: f32,
    theme: EstudyTheme,
) -> Element<'_, HomeDeskEvent> {
    let compact_vertical = content_width < 1500.0;
    let header = row![
        row![
            step_badge("3", theme),
            text("Segundo Cérebro")
                .size(theme.fs(FONT_SIZE_MD))
                .font(FONT_SANS_SEMIBOLD)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(
                format!("{} notas · Arraste e scroll", brain.notes.len()),
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        button(icon_svg(Icon::Plus, 14.0, theme.text_muted))
            .on_press(HomeDeskEvent::Home(HomeMessage::QuickCreateNote))
            .padding([3.0, 6.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        button(shaped_text(
            "Abrir Estúdio ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::SecondBrain))
        .padding([3.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let graph_h = (target_height - 68.0).max(222.0);
    let graph_preview = view_notes_graph_canvas(
        &brain.notes,
        brain.selected_note_id.as_ref(),
        graph_h,
        theme,
        |id| HomeDeskEvent::SecondBrain(SecondBrainMessage::SelectNote(id)),
    );

    let graph_stage = container(graph_preview)
        .width(Length::FillPortion(13))
        .height(Length::Fixed(graph_h))
        .clip(true)
        .style(move |_| theme.soft_surface_borderless_style());

    let preview_panel =
        view_brain_preview_panel(brain.selected_note(), graph_h, compact_vertical, theme);

    let split_stage = row![graph_stage, preview_panel]
        .spacing(SPACE_3)
        .align_y(Alignment::Start)
        .width(Length::Fill);

    card(
        column![header, split_stage]
            .spacing(SPACE_3)
            .width(Length::Fill),
        theme,
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill)
    .height(Length::Fixed(target_height))
    .into()
}

fn view_brain_preview_panel(
    selected: Option<&KnowledgeNote>,
    height: f32,
    compact_vertical: bool,
    theme: EstudyTheme,
) -> Element<'_, HomeDeskEvent> {
    let Some(note) = selected else {
        return container(shaped_text(
            "Selecione um nó do grafo para ler o resumo completo.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ))
        .width(Length::FillPortion(10))
        .height(Length::Fixed(height))
        .padding(SPACE_3)
        .style(move |_| theme.soft_surface_borderless_style())
        .into();
    };

    let excerpt_len = if height >= 330.0 {
        360
    } else if compact_vertical {
        160
    } else {
        220
    };
    let excerpt = note.preview_excerpt(excerpt_len);
    let tags_row = view_brain_tag_chips(&note.tags, theme);

    let mut preview_col = column![
        tags_row.wrap().vertical_spacing(4.0),
        text(&note.title)
            .font(FONT_SERIF_MEDIUM)
            .size(theme.fs(if compact_vertical {
                FONT_SIZE_MD
            } else {
                FONT_SIZE_LG
            }))
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(SPACE_2);

    if !excerpt.is_empty() {
        preview_col = preview_col.push(shaped_text(
            excerpt,
            theme.fs(if compact_vertical {
                FONT_SIZE_XS
            } else {
                FONT_SIZE_SM
            }),
            FONT_SANS,
            theme.text_muted,
        ));
    }

    let edit_btn = button(shaped_text(
        "Editar nota",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        theme.accent,
    ))
    .on_press(HomeDeskEvent::Navigate(AppRoute::SecondBrain))
    .padding([4.0, 10.0])
    .style(move |_, status| theme.subtle_button_style(status));

    container(
        column![
            container(preview_col)
                .height(Length::Fill)
                .width(Length::Fill),
            hairline_divider(theme),
            row![
                shaped_text(
                    note.kind.label(),
                    theme.fs(FONT_SIZE_XS),
                    FONT_MONO,
                    theme.text_muted,
                )
                .width(Length::Fill),
                edit_btn,
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::FillPortion(10))
    .height(Length::Fixed(height))
    .padding(SPACE_3)
    .style(move |_| theme.soft_surface_borderless_style())
    .into()
}

fn view_brain_tag_chips(
    tags: &[String],
    theme: EstudyTheme,
) -> iced::widget::Row<'_, HomeDeskEvent> {
    let mut tags_row = row![].spacing(5.0).align_y(Alignment::Center);
    for tag in tags.iter().take(3) {
        tags_row = tags_row.push(
            container(shaped_text(
                format!("#{tag}"),
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.accent,
            ))
            .padding([2.0, 8.0])
            .style(move |_| container::Style {
                background: Some(theme.card.into()),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        );
    }
    tags_row
}

pub(in crate::features::home) fn view_home_last_book_card<'a>(
    props: &HomeViewProps<'a>,
    compact_vertical: bool,
    target_height: Option<f32>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let header = row![
        text("Leitura em Curso")
            .size(theme.fs(FONT_SIZE_MD))
            .font(FONT_SANS_SEMIBOLD)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced)
            .width(Length::Fill),
        button(shaped_text(
            "Estante ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::Bookshelf))
        .padding([3.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let tall_mode = target_height.is_some_and(|h| h >= 290.0);
    let body: Element<'a, HomeDeskEvent> = if let Some(book) = props.bookshelf.last_read_book() {
        view_last_book_populated(
            book,
            props.bookshelf.cover_handle(book.id),
            compact_vertical,
            tall_mode,
            theme,
        )
    } else {
        view_last_book_empty(theme)
    };

    let c = card(
        column![
            header,
            container(body).width(Length::Fill).height(Length::Fill)
        ]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill),
        theme,
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill);

    if let Some(h) = target_height {
        c.height(Length::Fixed(h)).into()
    } else {
        c.into()
    }
}

fn view_last_book_empty<'a>(theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    row![
        book_cover("Sua Próxima Leitura", "", 0, 76.0, None, theme),
        column![
            shaped_text(
                "Nenhum livro em leitura",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(
                "Escolha uma obra na Estante para acompanhar aqui.",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ),
            button(shaped_text(
                "Abrir Estante",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.accent,
            ))
            .on_press(HomeDeskEvent::Navigate(AppRoute::Bookshelf))
            .padding([5.0, 12.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        ]
        .spacing(SPACE_2)
        .width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_last_book_populated<'a>(
    book: &'a Book,
    cover_handle: Option<&'a image::Handle>,
    compact_vertical: bool,
    tall_mode: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let cover_w = if tall_mode {
        112.0
    } else if compact_vertical {
        84.0
    } else {
        94.0
    };
    let cover_widget = book_cover(
        &book.title,
        &book.author,
        book.color_index,
        cover_w,
        cover_handle,
        theme,
    );

    let author_label = if book.author.trim().is_empty() {
        "Autor não informado".to_string()
    } else {
        truncate_card_label(book.author.as_str(), 28)
    };

    let status_pill = container(shaped_text(
        book.status.label().to_uppercase(),
        theme.fs(10.0),
        FONT_MONO,
        theme.accent,
    ))
    .padding([2.0, 7.0])
    .style(move |_| container::Style {
        background: Some(theme.accent_subtle.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });

    let mut info_col = column![
        status_pill,
        text(truncate_card_label(book.title.as_str(), 44))
            .font(FONT_SERIF_MEDIUM)
            .size(theme.fs(if tall_mode {
                FONT_SIZE_LG
            } else {
                FONT_SIZE_MD
            }))
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced),
        shaped_text(
            author_label,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(4.0)
    .width(Length::Fill);

    if let Some(quote) = book.quotes.first() {
        let max_q = if tall_mode {
            92
        } else if compact_vertical {
            44
        } else {
            66
        };
        info_col = info_col.push(view_last_book_quote_row(&quote.quote_text, max_q, theme));
    }

    let footer = view_last_book_footer_bar(book, theme);

    column![
        container(
            button(
                row![cover_widget, info_col]
                    .spacing(SPACE_3)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
            )
            .on_press(HomeDeskEvent::Home(HomeMessage::OpenLastBook))
            .padding(0)
            .width(Length::Fill)
            .style(move |_, status| theme.subtle_button_style(status)),
        )
        .height(Length::Fill)
        .center_y(Length::Fill),
        hairline_divider(theme),
        footer,
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn view_last_book_quote_row<'a>(
    quote_text: &str,
    max_chars: usize,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let quote_bar = container(text("").size(1))
        .width(Length::Fixed(2.5))
        .height(Length::Fixed(18.0))
        .style(move |_| container::Style {
            background: Some(theme.accent.into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    row![
        quote_bar,
        shaped_text(
            format!("“{}”", truncate_card_label(quote_text, max_chars)),
            theme.fs(FONT_SIZE_XS),
            FONT_SERIF_ITALIC,
            theme.text_muted,
        )
        .width(Length::Fill),
    ]
    .spacing(7.0)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_last_book_footer_bar(book: &Book, theme: EstudyTheme) -> Element<'_, HomeDeskEvent> {
    let pct = book.progress_pct();
    let ratio = f32::from(pct) / 100.0;
    let meta_text = if book.total_units > 0 {
        format!("{pct}% · p. {}/{}", book.current_units, book.total_units)
    } else {
        format!("{pct}%")
    };

    let mut footer_btns = row![].spacing(SPACE_1).align_y(Alignment::Center);
    if book.total_units > 0 && book.current_units < book.total_units {
        footer_btns = footer_btns.push(
            button(shaped_text(
                "+10 p.",
                theme.fs(FONT_SIZE_XS),
                FONT_MONO_MEDIUM,
                theme.text_primary,
            ))
            .on_press(HomeDeskEvent::Bookshelf(
                BookshelfMessage::AdvanceProgress {
                    book_id: book.id,
                    delta: 10,
                },
            ))
            .padding([4.0, 9.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }
    footer_btns = footer_btns.push(
        button(
            row![
                icon_svg(Icon::Play, 11.0, theme.accent),
                shaped_text(
                    "Ler",
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_SEMIBOLD,
                    theme.accent,
                ),
            ]
            .spacing(4.0)
            .align_y(Alignment::Center),
        )
        .on_press(HomeDeskEvent::Bookshelf(
            BookshelfMessage::StartReadingFocus(book.id),
        ))
        .padding([4.0, 10.0])
        .style(move |_, status| theme.soft_pill_button_style(true, status)),
    );

    column![
        progress_track(ratio, theme.accent, theme),
        row![
            shaped_text(
                meta_text,
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted
            )
            .width(Length::Fill),
            footer_btns,
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

pub(in crate::features::home) fn view_home_garden_card<'a>(
    data: &'a HomeDashboardData,
    focus: &'a FocusState,
    compact_vertical: bool,
    target_height: Option<f32>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let stage = botanical_stage_for_cycles(focus.completed_cycles_today);
    let is_growing = focus.timer.phase == FocusPhase::Focusing;

    let header = row![
        text("Jardim & Enfeites")
            .size(theme.fs(FONT_SIZE_MD))
            .font(FONT_SANS_SEMIBOLD)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced)
            .width(Length::Fill),
        button(shaped_text(
            "Coleção ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::GardenAndPets))
        .padding([3.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let canvas_h = if let Some(h) = target_height {
        (h - 134.0).clamp(88.0, 210.0)
    } else if compact_vertical {
        88.0
    } else {
        112.0
    };

    let bed_canvas = container(view_garden_bed_canvas(
        stage,
        &data.garden.active_ornaments,
        is_growing,
        canvas_h,
        theme,
    ))
    .width(Length::Fill)
    .clip(true)
    .style(move |_| theme.soft_surface_borderless_style());

    let stage_row = view_garden_stage_summary(stage, is_growing, theme);

    let mut ornaments_row = row![].spacing(3.5).align_y(Alignment::Center);
    for orn in GardenOrnament::ALL {
        let active = data.garden.active_ornaments.contains(&orn);
        ornaments_row = ornaments_row.push(soft_pill_chip(
            orn.label(),
            active,
            9.5,
            [2.5, 5.5],
            HomeDeskEvent::Home(HomeMessage::ToggleGardenOrnament(orn)),
            theme,
        ));
    }

    let c = card(
        column![
            header,
            container(bed_canvas).height(Length::Fill),
            stage_row,
            ornaments_row.wrap().vertical_spacing(4.0),
        ]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill),
        theme,
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill);

    if let Some(h) = target_height {
        c.height(Length::Fixed(h)).into()
    } else {
        c.into()
    }
}

fn view_garden_stage_summary<'a>(
    stage: BotanicalStage,
    is_growing: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    row![
        column![
            shaped_text(
                format!("Nível {} · {}", stage.level, stage.title),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(
                if is_growing {
                    "Cultivando agora durante o foco…"
                } else {
                    stage.hint
                },
                theme.fs(11.0),
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(1.0)
        .width(Length::Fill),
        micro_pill(
            match stage.next_target_cycles {
                Some(_) => "Forest",
                None => "Mestre",
            },
            theme.accent,
            theme,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}
