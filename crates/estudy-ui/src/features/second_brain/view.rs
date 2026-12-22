//! Renderização em Split-View do Segundo Cérebro (lista pesquisável à esquerda + estúdio de escrita/leitura à direita)
//! e popup rápido de nota para abertura contextual na Home.

use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use estudy_domain::{EntityId, KnowledgeNote, NoteKind};
use estudy_ui_kit::widgets::{
    card, color_dot, empty_placeholder, hairline_divider, icon_svg, modal_surface, pill_chip,
    segmented_switch, shaped_text, soft_surface,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_MD,
    FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, SPACE_5, SPACE_6, ThemeMode, ThemePreset,
};
use iced::widget::canvas::{self, Geometry, Path, Stroke, Text as CanvasText};
use iced::widget::{
    button, canvas as iced_canvas, column, container, row, scrollable, text, text_editor,
    text_input,
};
use iced::{
    Alignment, Border, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector,
    mouse,
};

use super::state::{
    BrainEditorTab, NoteLinkReason, SecondBrainMessage, SecondBrainState, compute_note_connections,
    connected_notes_for,
};
use crate::shared::editor_soft_style;

/// Renderiza o estúdio completo do Segundo Cérebro em Split-View ocupando toda a altura da tela.
pub fn view_second_brain<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let editor_stage = view_note_workspace_stage(state, theme, map_msg.clone());

    let layout_body: Element<'a, Message> = if state.list_collapsed {
        editor_stage
    } else if content_width >= 680.0 {
        let list_width = if content_width >= 880.0 { 312.0 } else { 256.0 };
        let list_pane = view_notes_list_pane(state, list_width, theme, map_msg);
        row![list_pane, editor_stage]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        let list_pane = view_notes_list_pane(state, content_width, theme, map_msg);
        column![
            container(list_pane).height(Length::Fixed(250.0)),
            container(editor_stage).height(Length::Fill),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };

    container(layout_body)
        .padding([SPACE_5, SPACE_6])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

pub(crate) fn note_kind_color(kind: NoteKind) -> CategoryColor {
    match kind {
        NoteKind::Note => CategoryColor::Slate,
        NoteKind::Idea => CategoryColor::Ochre,
        NoteKind::Reference => CategoryColor::Lavender,
        NoteKind::Link => CategoryColor::Sage,
    }
}

fn view_notes_list_pane<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    pane_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let pane_header = row![
        text("Segundo cérebro")
            .size(theme.fs(24.0))
            .font(FONT_SERIF_MEDIUM)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced)
            .width(Length::Fill),
        button(
            row![
                icon_svg(Icon::Plus, 14.0, theme.on_accent),
                shaped_text(
                    "Nova",
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent
                ),
            ]
            .spacing(4.0)
            .align_y(Alignment::Center),
        )
        .on_press(map_msg(SecondBrainMessage::CreateNote))
        .padding([6.0, 12.0])
        .style(move |_, status| theme.pill_button_style(true, status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let on_search = map_msg.clone();
    let search_input = text_input("Buscar notas ou #tags...", &state.search_query)
        .on_input(move |q| on_search(SecondBrainMessage::SearchChanged(q)))
        .padding([7.0, 10.0])
        .size(theme.fs(FONT_SIZE_SM))
        .width(Length::Fill)
        .style(move |_, status| theme.soft_input_style(status));

    let mut search_row = row![search_input].spacing(4.0).align_y(Alignment::Center);
    if !state.search_query.is_empty() {
        search_row = search_row.push(
            button(icon_svg(Icon::X, 14.0, theme.text_muted))
                .on_press(map_msg(SecondBrainMessage::SearchChanged(String::new())))
                .padding(5.0)
                .style(move |_, status| theme.subtle_button_style(status)),
        );
    }

    let filters = view_compact_filters(state, theme, &map_msg);
    let filtered = state.filtered_notes();

    let list_body: Element<'a, Message> = if filtered.is_empty() {
        container(shaped_text(
            "Nenhuma nota encontrada.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ))
        .padding(SPACE_3)
        .into()
    } else {
        let mut items = column![].spacing(6.0);
        for note in filtered {
            let selected = state.selected_note_id.as_ref() == Some(&note.id);
            items = items.push(view_note_list_item(note, selected, theme, &map_msg));
        }
        scrollable(items)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(5).scroller_width(5),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill)
            .into()
    };

    container(
        column![
            pane_header,
            search_row,
            filters,
            hairline_divider(theme),
            list_body,
        ]
        .spacing(SPACE_2)
        .height(Length::Fill),
    )
    .width(Length::Fixed(pane_width))
    .height(Length::Fill)
    .padding(SPACE_3)
    .style(move |_| theme.panel_style())
    .into()
}

fn view_compact_filters<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    theme: EstudyTheme,
    map_msg: &impl Fn(SecondBrainMessage) -> Message,
) -> Element<'a, Message> {
    const KINDS: [(Option<NoteKind>, &str); 5] = [
        (None, "Tudo"),
        (Some(NoteKind::Note), "Notas"),
        (Some(NoteKind::Idea), "Ideias"),
        (Some(NoteKind::Reference), "Refs"),
        (Some(NoteKind::Link), "Links"),
    ];

    let mut kind_row = row![].spacing(4.0);
    for &(kind, label) in &KINDS {
        let active = state.kind_filter == kind;
        kind_row = kind_row.push(
            button(shaped_text(
                label,
                theme.fs(FONT_SIZE_XS),
                if active {
                    FONT_SANS_SEMIBOLD
                } else {
                    FONT_SANS_MEDIUM
                },
                if active {
                    theme.on_accent
                } else {
                    theme.text_muted
                },
            ))
            .on_press_maybe((!active).then(|| map_msg(SecondBrainMessage::SetKindFilter(kind))))
            .padding([4.0, 9.0])
            .style(move |_, status| {
                if active {
                    theme.pill_button_style(true, status)
                } else {
                    theme.subtle_button_style(status)
                }
            }),
        );
    }

    let mut col = column![kind_row.wrap().vertical_spacing(4.0)].spacing(SPACE_1);

    let tags = state.available_tags();
    if !tags.is_empty() {
        let mut tags_row = row![].spacing(4.0);
        for (idx, tag) in tags.into_iter().take(6).enumerate() {
            let active = state.tag_filter.as_deref() == Some(tag.as_str());
            let cat = CategoryColor::from_index(idx);
            let next = if active { None } else { Some(tag.clone()) };
            tags_row = tags_row.push(
                button(shaped_text(
                    format!("#{tag}"),
                    theme.fs(11.0),
                    FONT_MONO,
                    if active {
                        theme.on_accent
                    } else {
                        cat.solid(theme)
                    },
                ))
                .on_press(map_msg(SecondBrainMessage::ToggleTagFilter(next)))
                .padding([2.0, 7.0])
                .style(move |_, status| {
                    if active {
                        theme.pill_button_style(true, status)
                    } else {
                        button::Style {
                            background: Some(match status {
                                button::Status::Hovered => theme.card_hover.into(),
                                _ => theme.surface_soft.into(),
                            }),
                            text_color: cat.solid(theme),
                            border: Border {
                                color: theme.border_subtle,
                                width: 1.0,
                                radius: RADIUS_PILL.into(),
                            },
                            ..button::Style::default()
                        }
                    }
                }),
            );
        }
        col = col.push(tags_row.wrap().vertical_spacing(4.0));
    }

    col.into()
}

fn view_note_list_item<'a, Message: Clone + 'a>(
    note: &'a KnowledgeNote,
    selected: bool,
    theme: EstudyTheme,
    map_msg: &impl Fn(SecondBrainMessage) -> Message,
) -> Element<'a, Message> {
    let cat = note_kind_color(note.kind);
    let mut top = row![
        color_dot(cat.solid(theme)),
        shaped_text(
            note.kind.label(),
            theme.fs(11.0),
            FONT_SANS_SEMIBOLD,
            cat.solid(theme),
        ),
    ]
    .spacing(5.0)
    .align_y(Alignment::Center);
    if note.pinned {
        top = top.push(icon_svg(Icon::Pin, 12.0, CategoryColor::Ochre.solid(theme)));
    }
    top = top.push(
        container(shaped_text(
            note.updated_at.format("%d/%m").to_string(),
            theme.fs(11.0),
            FONT_MONO,
            theme.text_muted,
        ))
        .align_x(Alignment::End)
        .width(Length::Fill),
    );

    let excerpt = if note.body_md.trim().is_empty() {
        "Nota em branco...".to_string()
    } else {
        note.preview_excerpt(56)
    };

    let indicator = container(text("").size(1))
        .width(Length::Fixed(3.0))
        .height(Length::Fixed(42.0))
        .style(move |_| container::Style {
            background: selected.then(|| theme.accent.into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

    button(
        row![
            indicator,
            column![
                top,
                shaped_text(
                    note.title.as_str(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                shaped_text(excerpt, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
            ]
            .spacing(2.0)
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(SecondBrainMessage::SelectNote(note.id)))
    .padding([8.0, 10.0])
    .width(Length::Fill)
    .style(move |_, status| {
        if selected {
            button::Style {
                background: Some(theme.card.into()),
                text_color: theme.text_primary,
                border: Border {
                    color: theme.border_subtle,
                    width: 1.0,
                    radius: RADIUS_CONTROL.into(),
                },
                shadow: theme.card_style().shadow,
                snap: true,
            }
        } else {
            theme.subtle_button_style(status)
        }
    })
    .into()
}

fn view_note_workspace_stage<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(note) = state.selected_note() else {
        let create_btn = button(shaped_text(
            "Criar primeira nota",
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.on_accent,
        ))
        .on_press(map_msg(SecondBrainMessage::CreateNote))
        .padding([8.0, 18.0])
        .style(move |_, status| theme.primary_button_style(status));

        return card(
            container(empty_placeholder(
                Icon::Brain,
                "Nenhuma nota selecionada",
                "Escolha uma anotação na lista ou crie uma nova página de estudo.",
                Some(create_btn.into()),
                theme,
            ))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
            theme,
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    };

    let toolbar = view_workspace_toolbar(state, note, theme, map_msg.clone());
    let header_fields = view_workspace_header_fields(state, note, theme, map_msg.clone());
    let connections = connected_notes_for(&state.notes, &note.id);
    let connections_strip = view_connected_notes_strip(note, &connections, theme, &map_msg);

    let body_stage: Element<'a, Message> = match state.editor_tab {
        BrainEditorTab::Write => {
            let on_editor = map_msg;
            let editor = text_editor(&state.body_editor)
                .placeholder("Escreva à vontade — use [[Título]] para conectar ideias e #tags para agrupar...")
                .on_action(move |action| on_editor(SecondBrainMessage::BodyEditorAction(action)))
                .height(Length::Fill)
                .padding([SPACE_2, SPACE_1])
                .size(theme.fs(FONT_SIZE_MD))
                .font(FONT_SANS)
                .style(move |_, status| editorial_body_style(theme, status));

            column![
                container(editor).height(Length::Fill).width(Length::Fill),
                hairline_divider(theme),
                connections_strip,
            ]
            .spacing(SPACE_2)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        }
        BrainEditorTab::Preview => column![
            scrollable(
                container(view_note_markdown_blocks(note, theme))
                    .padding([SPACE_2, SPACE_1])
                    .width(Length::Fill),
            )
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(5).scroller_width(5),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill),
            hairline_divider(theme),
            connections_strip,
        ]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill)
        .into(),
        BrainEditorTab::Graph => {
            let map_select = map_msg;
            view_notes_graph_workspace(&state.notes, Some(&note.id), theme, move |id| {
                map_select(SecondBrainMessage::SelectNote(id))
            })
        }
    };

    card(
        column![toolbar, header_fields, hairline_divider(theme), body_stage,]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .height(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn editorial_title_input_style(
    theme: EstudyTheme,
    status: text_input::Status,
) -> text_input::Style {
    let (border_color, border_width) = match status {
        text_input::Status::Focused { .. } => (theme.accent, 1.0),
        text_input::Status::Hovered => (theme.border_subtle, 1.0),
        text_input::Status::Active | text_input::Status::Disabled => (Color::TRANSPARENT, 0.0),
    };
    text_input::Style {
        background: theme.card.into(),
        border: Border {
            color: border_color,
            width: border_width,
            radius: RADIUS_CONTROL.into(),
        },
        icon: theme.text_muted,
        placeholder: theme.text_muted,
        value: theme.text_primary,
        selection: theme.accent_subtle,
    }
}

fn editorial_body_style(theme: EstudyTheme, status: text_editor::Status) -> text_editor::Style {
    let border_color = match status {
        text_editor::Status::Focused { .. } => Color {
            a: 0.35,
            ..theme.accent
        },
        text_editor::Status::Hovered => theme.border_subtle,
        text_editor::Status::Active | text_editor::Status::Disabled => Color::TRANSPARENT,
    };
    text_editor::Style {
        background: theme.card.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        placeholder: theme.text_muted,
        value: theme.text_primary,
        selection: theme.accent_subtle,
    }
}

fn view_connected_notes_strip<'a, Message: Clone + 'a>(
    note: &'a KnowledgeNote,
    connections: &[super::state::ConnectedNoteSummary],
    theme: EstudyTheme,
    map_msg: &impl Fn(SecondBrainMessage) -> Message,
) -> Element<'a, Message> {
    let word_count = note.body_md.split_whitespace().count();
    let stats = shaped_text(
        format!(
            "{word_count} {} · {} {}",
            if word_count == 1 {
                "palavra"
            } else {
                "palavras"
            },
            connections.len(),
            if connections.len() == 1 {
                "conexão"
            } else {
                "conexões"
            },
        ),
        theme.fs(FONT_SIZE_XS),
        FONT_MONO,
        theme.text_muted,
    );

    if connections.is_empty() {
        return row![
            stats,
            container(shaped_text(
                "Dica: use [[Título]] ou #tags para ligar esta nota ao grafo.",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ))
            .align_x(Alignment::End)
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into();
    }

    let mut chips = row![].spacing(6.0).align_y(Alignment::Center);
    for link in connections.iter().take(5) {
        let dot = note_kind_color(link.kind).solid(theme);
        let badge_tag = match link.reason {
            NoteLinkReason::Wikilink => "[[link]]",
            NoteLinkReason::SharedTag => "#tag",
        };
        chips = chips.push(
            button(
                row![
                    color_dot(dot),
                    shaped_text(
                        link.title.clone(),
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS_MEDIUM,
                        theme.text_primary,
                    ),
                    shaped_text(badge_tag, theme.fs(10.5), FONT_MONO, theme.text_muted),
                ]
                .spacing(5.0)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(SecondBrainMessage::SelectNote(link.id)))
            .padding([3.0, 9.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        );
    }

    row![
        stats,
        container(chips.wrap().vertical_spacing(4.0)).width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_workspace_toolbar<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    const TABS: [(BrainEditorTab, &str); 3] = [
        (BrainEditorTab::Write, "Escrever"),
        (BrainEditorTab::Preview, "Ler"),
        (BrainEditorTab::Graph, "Grafo"),
    ];
    let tab_mapper = map_msg.clone();
    let tab_switch = segmented_switch(
        &TABS,
        state.editor_tab,
        move |tab| tab_mapper(SecondBrainMessage::SetEditorTab(tab)),
        theme,
    );

    let toggle_list_btn = button(icon_svg(Icon::PanelLeft, 16.0, theme.text_muted))
        .on_press(map_msg(SecondBrainMessage::ToggleListPane))
        .padding(6.0)
        .style(move |_, status| theme.subtle_button_style(status));

    let mut kind_row = row![].spacing(4.0).align_y(Alignment::Center);
    for kind in NoteKind::ALL {
        let active = note.kind == kind;
        let cat = note_kind_color(kind);
        kind_row = kind_row.push(pill_chip(
            kind.label(),
            Some(cat.solid(theme)),
            None,
            active,
            map_msg(SecondBrainMessage::KindChanged(kind)),
            theme,
        ));
    }

    let actions = row![
        button(icon_svg(
            Icon::Pin,
            16.0,
            if note.pinned {
                CategoryColor::Ochre.solid(theme)
            } else {
                theme.text_muted
            },
        ))
        .on_press(map_msg(SecondBrainMessage::TogglePin(note.id)))
        .padding(6.0)
        .style(move |_, status| theme.subtle_button_style(status)),
        button(icon_svg(Icon::Trash2, 16.0, theme.danger))
            .on_press(map_msg(SecondBrainMessage::DeleteNote(note.id)))
            .padding(6.0)
            .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);

    row![
        toggle_list_btn,
        tab_switch,
        kind_row.wrap().vertical_spacing(4.0),
        container(actions)
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_workspace_header_fields<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let on_title = map_msg.clone();
    let title_input = text_input("Título da nota...", &note.title)
        .on_input(move |v| on_title(SecondBrainMessage::TitleChanged(v)))
        .padding([4.0, SPACE_1])
        .size(theme.fs(26.0))
        .font(FONT_SERIF_MEDIUM)
        .width(Length::Fill)
        .style(move |_, status| editorial_title_input_style(theme, status));

    let mut col = column![title_input].spacing(SPACE_2);

    if note.kind == NoteKind::Link {
        let on_url = map_msg.clone();
        col = col.push(
            text_input(
                "URL de referência (https://...)...",
                note.source_url.as_deref().unwrap_or(""),
            )
            .on_input(move |v| on_url(SecondBrainMessage::SourceUrlChanged(v)))
            .padding([6.0, 10.0])
            .size(theme.fs(FONT_SIZE_SM))
            .font(FONT_MONO)
            .style(move |_, status| theme.soft_input_style(status)),
        );
    }

    let mut tags_line = row![].spacing(6.0).align_y(Alignment::Center);
    let cat = note_kind_color(note.kind);
    let fg = cat.solid(theme);
    let bg = cat.tint(theme);
    let border_c = cat.border(theme);
    for tag in &note.tags {
        tags_line = tags_line.push(
            button(
                row![
                    shaped_text(format!("#{tag}"), theme.fs(FONT_SIZE_XS), FONT_MONO, fg),
                    icon_svg(Icon::X, 11.0, fg),
                ]
                .spacing(4.0)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(SecondBrainMessage::RemoveTag(tag.clone())))
            .padding([3.0, 8.0])
            .style(move |_, _| button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border {
                    color: border_c,
                    width: 1.0,
                    radius: RADIUS_PILL.into(),
                },
                ..button::Style::default()
            }),
        );
    }

    let tag_mapper = map_msg.clone();
    tags_line = tags_line.push(
        text_input("+ tag (Enter)", &state.new_tag_input)
            .on_input(move |v| tag_mapper(SecondBrainMessage::NewTagInputChanged(v)))
            .on_submit(map_msg(SecondBrainMessage::AddTag))
            .padding([4.0, 10.0])
            .size(theme.fs(FONT_SIZE_XS))
            .width(Length::Fixed(140.0))
            .style(move |_, status| theme.soft_input_style(status)),
    );

    col.push(tags_line.wrap().vertical_spacing(6.0)).into()
}

/// Modal rápido de leitura e escrita multi-linha (`text_editor`) usado a partir da Home (`QuickPopup::Note`).
pub fn view_note_editor_modal<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(note) = state.selected_note() else {
        return container(text("")).into();
    };

    let top_bar = view_note_modal_top_bar(state.editor_tab, note, theme, map_msg.clone());

    let mut kind_row = row![].spacing(SPACE_1);
    for kind in NoteKind::ALL {
        let active = note.kind == kind;
        let cat = note_kind_color(kind);
        kind_row = kind_row.push(pill_chip(
            kind.label(),
            Some(cat.solid(theme)),
            None,
            active,
            map_msg(SecondBrainMessage::KindChanged(kind)),
            theme,
        ));
    }

    let removable_tags = view_note_removable_tags(note, theme, &map_msg);
    let body = view_note_modal_body(state, note, theme, map_msg.clone());

    let tag_mapper = map_msg.clone();
    let tag_footer = row![
        text_input("+ tag (ex.: rust, revisão)", &state.new_tag_input)
            .on_input(move |v| tag_mapper(SecondBrainMessage::NewTagInputChanged(v)))
            .on_submit(map_msg(SecondBrainMessage::AddTag))
            .padding([7.0, 12.0])
            .size(theme.fs(FONT_SIZE_BASE))
            .width(Length::Fixed(210.0))
            .style(move |_, status| theme.soft_input_style(status)),
        button(shaped_text(
            "Adicionar tag",
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.text_primary
        ))
        .on_press(map_msg(SecondBrainMessage::AddTag))
        .padding([7.0, 14.0])
        .style(move |_, status| theme.ghost_button_style(status)),
        container(
            button(shaped_text(
                "Concluir",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ))
            .on_press(map_msg(SecondBrainMessage::CloseNoteModal))
            .padding([8.0, 20.0])
            .style(move |_, status| theme.primary_button_style(status)),
        )
        .align_x(Alignment::End)
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let mut modal_col = column![
        top_bar,
        kind_row.wrap().vertical_spacing(SPACE_1),
        hairline_divider(theme),
        body
    ]
    .spacing(SPACE_3);
    if let Some(tags_el) = removable_tags {
        modal_col = modal_col.push(tags_el);
    }
    modal_col = modal_col.push(tag_footer);

    modal_surface(
        modal_col,
        650.0,
        map_msg(SecondBrainMessage::CloseNoteModal),
        theme,
    )
}

fn view_note_removable_tags<'a, Message: Clone + 'a>(
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: &impl Fn(SecondBrainMessage) -> Message,
) -> Option<Element<'a, Message>> {
    if note.tags.is_empty() {
        return None;
    }
    let cat = note_kind_color(note.kind);
    let fg = cat.solid(theme);
    let bg = cat.tint(theme);
    let border_c = cat.border(theme);

    let mut tags_row = row![].spacing(6.0);
    for tag in &note.tags {
        tags_row = tags_row.push(
            button(
                row![
                    shaped_text(format!("#{tag}"), theme.fs(FONT_SIZE_XS), FONT_MONO, fg),
                    icon_svg(Icon::X, 12.0, fg),
                ]
                .spacing(4.0)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(SecondBrainMessage::RemoveTag(tag.clone())))
            .padding([3.0, 9.0])
            .style(move |_, _| button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border {
                    color: border_c,
                    width: 1.0,
                    radius: RADIUS_PILL.into(),
                },
                ..button::Style::default()
            }),
        );
    }
    Some(tags_row.wrap().vertical_spacing(6.0).into())
}

fn view_note_modal_top_bar<'a, Message: Clone + 'a>(
    active_tab: BrainEditorTab,
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    const TABS: [(BrainEditorTab, &str); 2] = [
        (BrainEditorTab::Write, "Escrever"),
        (BrainEditorTab::Preview, "Visualizar"),
    ];
    let tab_mapper = map_msg.clone();
    let tab_switch = segmented_switch(
        &TABS,
        active_tab,
        move |tab| tab_mapper(SecondBrainMessage::SetEditorTab(tab)),
        theme,
    );

    row![
        tab_switch,
        container(
            row![
                button(icon_svg(
                    Icon::Pin,
                    16.0,
                    if note.pinned {
                        CategoryColor::Ochre.solid(theme)
                    } else {
                        theme.text_muted
                    },
                ))
                .on_press(map_msg(SecondBrainMessage::TogglePin(note.id)))
                .padding(6.0)
                .style(move |_, status| theme.subtle_button_style(status)),
                button(icon_svg(Icon::Trash2, 16.0, theme.danger))
                    .on_press(map_msg(SecondBrainMessage::DeleteNote(note.id)))
                    .padding(6.0)
                    .style(move |_, status| theme.subtle_button_style(status)),
                button(icon_svg(Icon::X, 16.0, theme.text_muted))
                    .on_press(map_msg(SecondBrainMessage::CloseNoteModal))
                    .padding(6.0)
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_1)
            .align_y(Alignment::Center),
        )
        .align_x(Alignment::End)
        .width(Length::Fill),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn view_note_modal_body<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    match state.editor_tab {
        BrainEditorTab::Write => {
            let on_title = map_msg.clone();
            let on_editor = map_msg.clone();
            let on_url = map_msg;
            let mut col = column![
                text_input("Título da nota...", &note.title)
                    .on_input(move |v| on_title(SecondBrainMessage::TitleChanged(v)))
                    .padding([SPACE_2, SPACE_3])
                    .size(theme.fs(FONT_SIZE_XL))
                    .font(FONT_SERIF_MEDIUM)
                    .style(move |_, status| theme.soft_input_style(status)),
            ]
            .spacing(SPACE_2);

            if note.kind == NoteKind::Link {
                col = col.push(
                    text_input(
                        "URL de referência (https://...)...",
                        note.source_url.as_deref().unwrap_or(""),
                    )
                    .on_input(move |v| on_url(SecondBrainMessage::SourceUrlChanged(v)))
                    .padding([7.0, 12.0])
                    .size(theme.fs(FONT_SIZE_SM))
                    .font(FONT_MONO)
                    .style(move |_, status| theme.soft_input_style(status)),
                );
            }

            col = col.push(
                text_editor(&state.body_editor)
                    .placeholder("Escreva à vontade — Enter cria novos parágrafos...")
                    .on_action(move |action| {
                        on_editor(SecondBrainMessage::BodyEditorAction(action))
                    })
                    .height(Length::Fixed(230.0))
                    .padding(SPACE_3)
                    .size(theme.fs(FONT_SIZE_MD))
                    .font(FONT_SANS)
                    .style(move |_, status| editor_soft_style(theme, status)),
            );
            col.into()
        }
        BrainEditorTab::Preview | BrainEditorTab::Graph => soft_surface(
            scrollable(view_note_markdown_blocks(note, theme)).height(Length::Fixed(270.0)),
            theme,
        )
        .padding(SPACE_4)
        .width(Length::Fill)
        .into(),
    }
}

fn view_note_markdown_blocks<'a, Message: 'a>(
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut blocks = column![
        text(&note.title)
            .size(theme.fs(FONT_SIZE_2XL))
            .font(FONT_SERIF)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(SPACE_2);

    if let Some(url) = note.source_url.as_deref().filter(|u| !u.trim().is_empty()) {
        blocks = blocks.push(shaped_text(
            url,
            theme.fs(FONT_SIZE_SM),
            FONT_MONO,
            CategoryColor::Sage.solid(theme),
        ));
    }

    if note.body_md.trim().is_empty() {
        blocks = blocks.push(shaped_text(
            "Nota em branco. Alterne para Escrever para capturar ideias.",
            theme.fs(FONT_SIZE_MD),
            FONT_SANS,
            theme.text_muted,
        ));
    } else {
        for raw_line in note.body_md.lines() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                blocks = blocks.push(container(text("").size(1)).height(Length::Fixed(4.0)));
            } else if let Some(h1) = trimmed.strip_prefix("# ") {
                blocks = blocks.push(
                    text(h1)
                        .size(theme.fs(FONT_SIZE_XL))
                        .font(FONT_SERIF_MEDIUM)
                        .color(theme.text_primary)
                        .shaping(text::Shaping::Advanced),
                );
            } else if let Some(h2) = trimmed.strip_prefix("## ") {
                blocks = blocks.push(shaped_text(
                    h2,
                    theme.fs(FONT_SIZE_LG),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ));
            } else if let Some(bullet) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                blocks = blocks.push(
                    row![
                        color_dot(theme.accent),
                        shaped_text(
                            bullet,
                            theme.fs(FONT_SIZE_MD),
                            FONT_SANS,
                            theme.text_primary
                        ),
                    ]
                    .spacing(SPACE_2)
                    .align_y(Alignment::Center),
                );
            } else {
                blocks = blocks.push(shaped_text(
                    trimmed,
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS,
                    theme.text_primary,
                ));
            }
        }
    }

    blocks.into()
}

/// Renderiza o grafo de conexões em tela cheia dentro do palco do Segundo Cérebro com legenda e HUD.
pub fn view_notes_graph_workspace<'a, Message: Clone + 'a>(
    notes: &'a [KnowledgeNote],
    selected_note_id: Option<&EntityId>,
    theme: EstudyTheme,
    on_select_note: impl Fn(EntityId) -> Message + 'a,
) -> Element<'a, Message> {
    if notes.is_empty() {
        return empty_placeholder(
            Icon::Brain,
            "Sem notas conectadas",
            "Crie notas com tags ou [[links]] para visualizar o grafo de conexões.",
            None,
            theme,
        );
    }

    let connections = compute_note_connections(notes);
    let graph = view_notes_graph_inner(
        notes,
        &connections,
        selected_note_id,
        Length::Fill,
        theme,
        on_select_note,
    );

    let mut legend = row![].spacing(SPACE_3).align_y(Alignment::Center);
    for kind in NoteKind::ALL {
        legend = legend.push(
            row![
                color_dot(note_kind_color(kind).solid(theme)),
                shaped_text(
                    kind.label(),
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted
                ),
            ]
            .spacing(5.0)
            .align_y(Alignment::Center),
        );
    }

    let hud_top = row![
        shaped_text(
            format!(
                "{} notas · {} {}",
                notes.len(),
                connections.len(),
                if connections.len() == 1 {
                    "conexão"
                } else {
                    "conexões"
                },
            ),
            theme.fs(FONT_SIZE_XS),
            FONT_MONO,
            theme.text_muted,
        ),
        container(legend.wrap().vertical_spacing(4.0))
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let hud_bottom = shaped_text(
        "Arraste para mover o mapa · Scroll para zoom · Passe o mouse nos nós para ver conexões",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    );

    column![hud_top, graph, hud_bottom]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Renderiza o grafo interativo de conexões entre notas estilo Obsidian (reutilizável na Home e no Segundo Cérebro).
pub fn view_notes_graph_canvas<'a, Message: Clone + 'a>(
    notes: &'a [KnowledgeNote],
    selected_note_id: Option<&EntityId>,
    height: f32,
    theme: EstudyTheme,
    on_select_note: impl Fn(EntityId) -> Message + 'a,
) -> Element<'a, Message> {
    if notes.is_empty() {
        return empty_placeholder(
            Icon::Brain,
            "Sem notas conectadas",
            "Crie notas com tags ou [[links]] para visualizar o grafo de conexões.",
            None,
            theme,
        );
    }

    let connections = compute_note_connections(notes);
    view_notes_graph_inner(
        notes,
        &connections,
        selected_note_id,
        Length::Fixed(height),
        theme,
        on_select_note,
    )
}

fn view_notes_graph_inner<'a, Message: Clone + 'a>(
    notes: &'a [KnowledgeNote],
    connections: &[(usize, usize)],
    selected_note_id: Option<&EntityId>,
    height: Length,
    theme: EstudyTheme,
    on_select_note: impl Fn(EntityId) -> Message + 'a,
) -> Element<'a, Message> {
    let graph_nodes: Vec<GraphNodeMeta> = notes
        .iter()
        .enumerate()
        .map(|(idx, note)| {
            let degree = connections
                .iter()
                .filter(|&&(a, b)| a == idx || b == idx)
                .count();
            GraphNodeMeta {
                id: note.id,
                label: truncate_graph_label(&note.title, 28),
                color: note_kind_color(note.kind).solid(theme),
                selected: selected_note_id == Some(&note.id),
                degree,
            }
        })
        .collect();

    let note_count = notes.len();
    let edges = connections.to_vec();
    let graph_hash = hash_graph_signature(&graph_nodes, &edges);
    let edges_hash = hash_edges_signature(note_count, &edges);
    let graph_canvas = iced_canvas(NotesGraphProgram {
        nodes: graph_nodes,
        note_count,
        edges,
        graph_hash,
        edges_hash,
        theme,
        on_select: Box::new(on_select_note),
    })
    .width(Length::Fill)
    .height(height);

    container(graph_canvas)
        .padding(SPACE_2)
        .width(Length::Fill)
        .height(height)
        .style(move |_| theme.soft_surface_borderless_style())
        .into()
}

#[derive(Clone)]
struct GraphNodeMeta {
    id: EntityId,
    label: String,
    color: Color,
    selected: bool,
    degree: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GraphLayoutKey {
    edges_hash: u64,
    width: u32,
    height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GraphRenderKey {
    graph_hash: u64,
    hovered: Option<usize>,
    selected_idx: Option<usize>,
    pan_x_bits: u32,
    pan_y_bits: u32,
    zoom_bits: u32,
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

struct NotesGraphProgram<'a, Message> {
    nodes: Vec<GraphNodeMeta>,
    note_count: usize,
    edges: Vec<(usize, usize)>,
    graph_hash: u64,
    edges_hash: u64,
    theme: EstudyTheme,
    on_select: Box<dyn Fn(EntityId) -> Message + 'a>,
}

#[derive(Default)]
struct GraphCanvasState {
    hovered: Option<usize>,
    pan: Vector,
    zoom: f32,
    dragging: bool,
    drag_origin: Option<Point>,
    pan_at_drag_start: Vector,
    drag_moved: bool,
    layout_cache: RefCell<Option<(GraphLayoutKey, Vec<Point>)>>,
    geometry_cache: canvas::Cache,
    render_key: Cell<Option<GraphRenderKey>>,
}

impl GraphCanvasState {
    fn effective_zoom(&self) -> f32 {
        if self.zoom <= 0.0 { 1.0 } else { self.zoom }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn world_positions(
        &self,
        note_count: usize,
        edges: &[(usize, usize)],
        edges_hash: u64,
        size: Size,
    ) -> Vec<Point> {
        let key = GraphLayoutKey {
            edges_hash,
            width: size.width.round().max(0.0) as u32,
            height: size.height.round().max(0.0) as u32,
        };
        if let Some((cached_key, positions)) = self.layout_cache.borrow().as_ref()
            && *cached_key == key
        {
            return positions.clone();
        }
        let positions = layout_graph_positions(note_count, edges, size);
        *self.layout_cache.borrow_mut() = Some((key, positions.clone()));
        positions
    }
}

fn hash_edges_signature(note_count: usize, edges: &[(usize, usize)]) -> u64 {
    let mut hasher = DefaultHasher::new();
    note_count.hash(&mut hasher);
    edges.hash(&mut hasher);
    hasher.finish()
}

fn hash_graph_signature(nodes: &[GraphNodeMeta], edges: &[(usize, usize)]) -> u64 {
    let mut hasher = DefaultHasher::new();
    nodes.len().hash(&mut hasher);
    for node in nodes {
        node.id.hash(&mut hasher);
        node.label.hash(&mut hasher);
        node.selected.hash(&mut hasher);
        node.degree.hash(&mut hasher);
    }
    edges.hash(&mut hasher);
    hasher.finish()
}

/// Converte uma coordenada no espaço do grafo para coordenadas na tela considerando `pan` e `zoom`.
#[must_use]
pub fn graph_world_to_screen(world: Point, size: Size, pan: Vector, zoom: f32) -> Point {
    let center_x = size.width * 0.5;
    let center_y = size.height * 0.5;
    let z = if zoom <= 0.0 { 1.0 } else { zoom };
    Point::new(
        center_x + (world.x - center_x) * z + pan.x,
        center_y + (world.y - center_y) * z + pan.y,
    )
}

/// Converte uma coordenada da tela para o espaço lógico do grafo considerando `pan` e `zoom`.
#[must_use]
pub fn graph_screen_to_world(screen: Point, size: Size, pan: Vector, zoom: f32) -> Point {
    let center_x = size.width * 0.5;
    let center_y = size.height * 0.5;
    let z = if zoom <= 0.0 { 1.0 } else { zoom };
    Point::new(
        center_x + (screen.x - center_x - pan.x) / z,
        center_y + (screen.y - center_y - pan.y) / z,
    )
}

impl<Message: Clone> NotesGraphProgram<'_, Message> {
    fn handle_cursor_moved(
        &self,
        state: &mut GraphCanvasState,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        cursor_pos: Option<Point>,
    ) -> Option<canvas::Action<Message>> {
        if state.dragging
            && let Some(origin) = state.drag_origin
            && let Some(pos) = cursor.position_from(bounds.position())
        {
            let delta = Vector::new(pos.x - origin.x, pos.y - origin.y);
            if delta.x.hypot(delta.y) > 4.0 {
                state.drag_moved = true;
            }
            state.pan = state.pan_at_drag_start + delta;
            return Some(canvas::Action::request_redraw());
        }

        let zoom = state.effective_zoom();
        let next_hover = cursor_pos.and_then(|pos| {
            let positions =
                state.world_positions(self.note_count, &self.edges, self.edges_hash, bounds.size());
            let world_pos = graph_screen_to_world(pos, bounds.size(), state.pan, zoom);
            hit_test_node(&positions, world_pos, 18.0 / zoom)
        });
        if state.hovered != next_hover {
            state.hovered = next_hover;
            return Some(canvas::Action::request_redraw());
        }
        None
    }

    fn handle_left_released(
        &self,
        state: &mut GraphCanvasState,
        bounds: Rectangle,
        cursor_pos: Option<Point>,
    ) -> Option<canvas::Action<Message>> {
        if !state.dragging {
            return None;
        }
        let was_drag = state.drag_moved;
        state.dragging = false;
        state.drag_origin = None;
        state.drag_moved = false;

        let zoom = state.effective_zoom();
        if !was_drag && let Some(pos) = cursor_pos {
            let positions =
                state.world_positions(self.note_count, &self.edges, self.edges_hash, bounds.size());
            let world_pos = graph_screen_to_world(pos, bounds.size(), state.pan, zoom);
            if let Some(idx) = hit_test_node(&positions, world_pos, 18.0 / zoom)
                && let Some(node) = self.nodes.get(idx)
            {
                return Some(canvas::Action::publish((self.on_select)(node.id)));
            }
        }
        Some(canvas::Action::request_redraw())
    }

    fn handle_wheel_scroll(
        state: &mut GraphCanvasState,
        bounds: Rectangle,
        cursor_pos: Option<Point>,
        delta: mouse::ScrollDelta,
    ) -> Option<canvas::Action<Message>> {
        let pos = cursor_pos?;
        let scroll_y = match delta {
            mouse::ScrollDelta::Lines { y, .. } => y,
            mouse::ScrollDelta::Pixels { y, .. } => y / 36.0,
        };
        if scroll_y.abs() <= f32::EPSILON {
            return None;
        }
        let old_zoom = state.effective_zoom();
        let factor = if scroll_y > 0.0 { 1.1 } else { 1.0 / 1.1 };
        let new_zoom = (old_zoom * factor).clamp(0.55, 2.2);
        let world_under_cursor = graph_screen_to_world(pos, bounds.size(), state.pan, old_zoom);
        let center_x = bounds.size().width * 0.5;
        let center_y = bounds.size().height * 0.5;
        state.zoom = new_zoom;
        state.pan = Vector::new(
            pos.x - center_x - (world_under_cursor.x - center_x) * new_zoom,
            pos.y - center_y - (world_under_cursor.y - center_y) * new_zoom,
        );
        Some(canvas::Action::request_redraw())
    }
}

impl<Message: Clone> canvas::Program<Message> for NotesGraphProgram<'_, Message> {
    type State = GraphCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let cursor_pos = cursor.position_in(bounds);

        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor_pos {
                    state.dragging = true;
                    state.drag_origin = Some(pos);
                    state.pan_at_drag_start = state.pan;
                    state.drag_moved = false;
                    return Some(canvas::Action::request_redraw());
                }
                None
            }
            iced::Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Right | mouse::Button::Middle,
            )) => {
                if cursor_pos.is_some() {
                    state.pan = Vector::ZERO;
                    state.zoom = 1.0;
                    state.dragging = false;
                    state.drag_origin = None;
                    state.drag_moved = false;
                    return Some(canvas::Action::request_redraw());
                }
                None
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                self.handle_cursor_moved(state, bounds, cursor, cursor_pos)
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                self.handle_left_released(state, bounds, cursor_pos)
            }
            iced::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                Self::handle_wheel_scroll(state, bounds, cursor_pos, *delta)
            }
            _ => None,
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let zoom = state.effective_zoom();
        let selected_idx = self.nodes.iter().position(|n| n.selected);
        let render_key = GraphRenderKey {
            graph_hash: self.graph_hash,
            hovered: state.hovered,
            selected_idx,
            pan_x_bits: state.pan.x.to_bits(),
            pan_y_bits: state.pan.y.to_bits(),
            zoom_bits: zoom.to_bits(),
            preset: self.theme.preset,
            mode: self.theme.mode,
            width: bounds.width.round().max(0.0) as u32,
            height: bounds.height.round().max(0.0) as u32,
        };
        if state.render_key.get() != Some(render_key) {
            state.geometry_cache.clear();
            state.render_key.set(Some(render_key));
        }

        let geometry = state.geometry_cache.draw(renderer, bounds.size(), |frame| {
            let world_positions =
                state.world_positions(self.note_count, &self.edges, self.edges_hash, bounds.size());
            let screen_positions: Vec<Point> = world_positions
                .into_iter()
                .map(|p| graph_world_to_screen(p, bounds.size(), state.pan, zoom))
                .collect();
            let focus_idx = state.hovered.or(selected_idx);

            draw_graph_dot_grid(frame, bounds.size(), state.pan, zoom, self.theme);
            draw_graph_edges(
                frame,
                &screen_positions,
                &self.edges,
                focus_idx,
                state.hovered,
                self.theme,
            );
            draw_graph_nodes(
                frame,
                bounds.size(),
                &self.nodes,
                &screen_positions,
                &self.edges,
                focus_idx,
                state.hovered,
                zoom,
                self.theme,
            );
        });

        vec![geometry]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.dragging && state.drag_moved {
            mouse::Interaction::Grabbing
        } else if state.hovered.is_some() {
            mouse::Interaction::Pointer
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }
}

fn draw_graph_dot_grid(
    frame: &mut canvas::Frame,
    size: Size,
    pan: Vector,
    zoom: f32,
    theme: EstudyTheme,
) {
    let dot_color = Color {
        a: 0.42,
        ..theme.border_subtle
    };
    let step = (20.0_f32 * zoom).clamp(14.0, 40.0);
    let offset_x = pan.x.rem_euclid(step);
    let offset_y = pan.y.rem_euclid(step);
    let mut gx = offset_x;
    while gx < size.width {
        let mut gy = offset_y;
        while gy < size.height {
            frame.fill(&Path::circle(Point::new(gx, gy), 1.0), dot_color);
            gy += step;
        }
        gx += step;
    }
}

fn draw_graph_edges(
    frame: &mut canvas::Frame,
    positions: &[Point],
    edges: &[(usize, usize)],
    focus_idx: Option<usize>,
    hover_idx: Option<usize>,
    theme: EstudyTheme,
) {
    for &(a, b) in edges {
        let (Some(&pa), Some(&pb)) = (positions.get(a), positions.get(b)) else {
            continue;
        };
        let highlighted = if let Some(h) = hover_idx {
            h == a || h == b
        } else {
            focus_idx.is_some_and(|f| f == a || f == b)
        };
        let dimmed = hover_idx.is_some_and(|h| h != a && h != b);
        let edge_color = if highlighted {
            Color {
                a: 0.92,
                ..theme.accent
            }
        } else if dimmed {
            Color {
                a: 0.10,
                ..theme.border_subtle
            }
        } else {
            Color {
                a: 0.55,
                ..theme.border_subtle
            }
        };
        let mid = Point::new(f32::midpoint(pa.x, pb.x), f32::midpoint(pa.y, pb.y));
        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        let ctrl = Point::new(mid.x - dy * 0.10, mid.y + dx * 0.10);
        let curve = Path::new(|builder| {
            builder.move_to(pa);
            builder.quadratic_curve_to(ctrl, pb);
        });
        frame.stroke(
            &curve,
            Stroke::default()
                .with_color(edge_color)
                .with_width(if highlighted { 2.2 } else { 1.1 }),
        );
    }
}

fn draw_node_focus_halo(
    frame: &mut canvas::Frame,
    pos: Point,
    radius: f32,
    node_color: Color,
    theme: EstudyTheme,
) {
    let halo = Path::circle(pos, radius + 6.5);
    frame.fill(
        &halo,
        Color {
            a: 0.22,
            ..node_color
        },
    );
    frame.stroke(
        &halo,
        Stroke::default()
            .with_color(Color {
                a: 0.28,
                ..theme.accent
            })
            .with_width(1.0),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_graph_nodes(
    frame: &mut canvas::Frame,
    bounds_size: Size,
    nodes: &[GraphNodeMeta],
    positions: &[Point],
    edges: &[(usize, usize)],
    focus_idx: Option<usize>,
    hover_idx: Option<usize>,
    zoom: f32,
    theme: EstudyTheme,
) {
    let compact_canvas = bounds_size.width < 340.0;
    let max_label_chars = if compact_canvas { 18 } else { 28 };
    for (idx, (node, &pos)) in nodes.iter().zip(positions.iter()).enumerate() {
        let is_hovered = hover_idx == Some(idx);
        let is_focused = if hover_idx.is_some() {
            is_hovered
        } else {
            focus_idx == Some(idx)
        };
        let is_hover_neighbor = hover_idx.is_none_or(|h| {
            h == idx
                || edges
                    .iter()
                    .any(|&(a, b)| (a == h && b == idx) || (b == h && a == idx))
        });
        let deg_u16 = u16::try_from(node.degree.min(5)).unwrap_or(5);
        let base_radius = 6.5 + f32::from(deg_u16) * 1.3 + if is_focused { 2.5 } else { 0.0 };
        let radius = base_radius * zoom.clamp(0.75, 1.35);
        let alpha = if is_hover_neighbor { 1.0 } else { 0.18 };

        if is_focused {
            draw_node_focus_halo(frame, pos, radius, node.color, theme);
        }

        let fill_color = Color {
            a: alpha,
            ..node.color
        };
        frame.fill(&Path::circle(pos, radius), fill_color);
        frame.stroke(
            &Path::circle(pos, radius),
            Stroke::default()
                .with_color(Color {
                    a: alpha * 0.88,
                    ..if is_hover_neighbor && hover_idx.is_some() {
                        theme.accent
                    } else {
                        theme.card
                    }
                })
                .with_width(if is_focused { 2.0 } else { 1.4 }),
        );

        // Quando um nó específico está sob hover, omite rótulos dos nós não conectados para ficar limpo como Obsidian.
        if !is_hover_neighbor {
            continue;
        }

        let display_label = truncate_graph_label(&node.label, max_label_chars);
        #[allow(clippy::cast_precision_loss)]
        let label_w = (display_label.chars().count() as f32 * 5.8 + 12.0).clamp(40.0, 148.0);
        let label_x = pos.x.clamp(
            label_w * 0.5 + 4.0,
            (bounds_size.width - label_w * 0.5 - 4.0).max(label_w * 0.5 + 4.0),
        );
        let label_y = pos.y + radius + 4.0;
        let pill_bg = Path::rounded_rectangle(
            Point::new(label_x - label_w * 0.5, label_y),
            Size::new(label_w, 16.0),
            4.0.into(),
        );
        frame.fill(
            &pill_bg,
            Color {
                a: 0.88 * alpha,
                ..theme.card
            },
        );

        frame.fill_text(CanvasText {
            content: display_label,
            position: Point::new(label_x, label_y + 2.0),
            color: Color {
                a: alpha,
                ..if is_focused {
                    theme.text_primary
                } else {
                    theme.text_muted
                }
            },
            size: if compact_canvas { 10.0 } else { 11.0 }.into(),
            font: if is_focused {
                FONT_SANS_SEMIBOLD
            } else {
                FONT_SANS
            },
            align_x: iced::alignment::Horizontal::Center.into(),
            align_y: iced::alignment::Vertical::Top,
            ..CanvasText::default()
        });
    }
}

/// Posiciona os nós do grafo determinísticamente por atração de conexões e repulsão com margens seguras.
#[must_use]
pub fn layout_graph_nodes_for(
    notes: &[KnowledgeNote],
    edges: &[(usize, usize)],
    size: Size,
) -> Vec<Point> {
    layout_graph_positions(notes.len(), edges, size)
}

fn layout_graph_positions(count: usize, edges: &[(usize, usize)], size: Size) -> Vec<Point> {
    if count == 0 {
        return Vec::new();
    }
    let w = size.width.max(120.0);
    let h = size.height.max(100.0);
    let cx = w * 0.5;
    let cy = h * 0.47;
    if count == 1 {
        return vec![Point::new(cx, cy)];
    }

    let margin_x = (w * 0.18).clamp(48.0, 92.0).min(w * 0.42);
    let margin_top = (h * 0.15).clamp(24.0, 40.0).min(h * 0.35);
    let margin_bottom = (h * 0.19).clamp(36.0, 52.0).min(h * 0.36);
    let rx = (w * 0.32).max(28.0);
    let ry = (h * 0.28).max(24.0);

    let total_u16 = u16::try_from(count).unwrap_or(u16::MAX).max(1);
    let mut pos: Vec<(f32, f32)> = (0..count)
        .map(|i| {
            let idx_u16 = u16::try_from(i).unwrap_or(u16::MAX);
            let angle = -std::f32::consts::FRAC_PI_2
                + (f32::from(idx_u16) / f32::from(total_u16)) * std::f32::consts::TAU;
            (cx + rx * angle.cos(), cy + ry * angle.sin())
        })
        .collect();

    let mut degrees = vec![0_usize; count];
    for &(a, b) in edges {
        if a < count && b < count {
            degrees[a] += 1;
            degrees[b] += 1;
        }
    }

    #[allow(clippy::cast_precision_loss)]
    let ideal_dist = ((w * h) / (count as f32 + 1.0)).sqrt().clamp(64.0, 128.0);
    for iter in 0..32_u16 {
        let mut forces = vec![(0.0_f32, 0.0_f32); count];
        let step_cap = 14.0 * (1.0 - (f32::from(iter) / 36.0)) + 2.0;

        for i in 0..count {
            for j in (i + 1)..count {
                let horiz = pos[i].0 - pos[j].0;
                let vert = pos[i].1 - pos[j].1;
                let distance = (horiz * horiz + vert * vert).sqrt().max(1.0);
                let factor = ((ideal_dist * ideal_dist) / (distance * 1.4)) / distance;
                forces[i].0 += horiz * factor;
                forces[i].1 += vert * factor;
                forces[j].0 -= horiz * factor;
                forces[j].1 -= vert * factor;
            }
        }

        for &(a, b) in edges {
            if a < count && b < count {
                let horiz = pos[b].0 - pos[a].0;
                let vert = pos[b].1 - pos[a].1;
                let distance = (horiz * horiz + vert * vert).sqrt().max(1.0);
                let factor = ((distance * distance) / (ideal_dist * 1.15)) / distance;
                forces[a].0 += horiz * factor;
                forces[a].1 += vert * factor;
                forces[b].0 -= horiz * factor;
                forces[b].1 -= vert * factor;
            }
        }

        for i in 0..count {
            #[allow(clippy::cast_precision_loss)]
            let gravity = 0.06 + (degrees[i].min(4) as f32) * 0.035;
            forces[i].0 += (cx - pos[i].0) * gravity;
            forces[i].1 += (cy - pos[i].1) * gravity;

            let mag = (forces[i].0 * forces[i].0 + forces[i].1 * forces[i].1)
                .sqrt()
                .max(1.0);
            let scale = mag.min(step_cap) / mag;
            pos[i].0 = (pos[i].0 + forces[i].0 * scale).clamp(margin_x, w - margin_x);
            pos[i].1 = (pos[i].1 + forces[i].1 * scale).clamp(margin_top, h - margin_bottom);
        }
    }

    pos.into_iter().map(|(x, y)| Point::new(x, y)).collect()
}

fn hit_test_node(positions: &[Point], cursor: Point, hit_radius: f32) -> Option<usize> {
    positions.iter().position(|p| {
        let dx = p.x - cursor.x;
        let dy = p.y - cursor.y;
        (dx * dx + dy * dy) <= hit_radius * hit_radius
    })
}

fn truncate_graph_label(raw: &str, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        raw.to_string()
    } else {
        let head: String = raw.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}
