//! Renderização em Split-View do Segundo Cérebro (lista pesquisável à esquerda + estúdio de escrita/leitura à direita)
//! e popup rápido de nota para abertura contextual na Home.

use estudy_domain::{KnowledgeNote, NoteKind};
use estudy_ui_kit::widgets::{
    card, color_dot, empty_placeholder, hairline_divider, icon_svg, modal_surface, pill_chip,
    segmented_switch, shaped_text, soft_surface,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_MD,
    FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, SPACE_5, SPACE_6,
};
use iced::widget::{button, column, container, row, scrollable, text, text_editor, text_input};
use iced::{Alignment, Border, Element, Length};

use super::state::{BrainEditorTab, SecondBrainMessage, SecondBrainState};
use crate::features::projects::modals::editor_soft_style;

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

fn note_kind_color(kind: NoteKind) -> CategoryColor {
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
            .size(24.0)
            .font(FONT_SERIF_MEDIUM)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced)
            .width(Length::Fill),
        button(
            row![
                icon_svg(Icon::Plus, 14.0, theme.on_accent),
                shaped_text("Nova", FONT_SIZE_SM, FONT_SANS_SEMIBOLD, theme.on_accent),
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
        .size(FONT_SIZE_SM)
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
            FONT_SIZE_SM,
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
                FONT_SIZE_XS,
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
                    11.0,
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
                        theme.subtle_button_style(status)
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
            11.0,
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
            11.0,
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
                    FONT_SIZE_SM,
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                shaped_text(excerpt, FONT_SIZE_XS, FONT_SANS, theme.text_muted),
            ]
            .spacing(2.0)
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(SecondBrainMessage::SelectNote(note.id.clone())))
    .padding([8.0, 10.0])
    .width(Length::Fill)
    .style(move |_, status| {
        if selected {
            button::Style {
                background: Some(theme.card.into()),
                text_color: theme.text_primary,
                border: Border {
                    color: theme.accent,
                    width: 1.0,
                    radius: RADIUS_CONTROL.into(),
                },
                ..button::Style::default()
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
            FONT_SIZE_BASE,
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
    let editor_or_reader: Element<'a, Message> = match state.editor_tab {
        BrainEditorTab::Write => {
            let on_editor = map_msg;
            text_editor(&state.body_editor)
                .placeholder("Escreva à vontade — Enter cria novos parágrafos...")
                .on_action(move |action| on_editor(SecondBrainMessage::BodyEditorAction(action)))
                .height(Length::Fill)
                .padding(SPACE_3)
                .size(FONT_SIZE_MD)
                .font(FONT_SANS)
                .style(move |_, status| editor_soft_style(theme, status))
                .into()
        }
        BrainEditorTab::Preview => scrollable(view_note_markdown_blocks(note, theme))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(5).scroller_width(5),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill)
            .into(),
    };

    card(
        column![
            toolbar,
            header_fields,
            hairline_divider(theme),
            editor_or_reader,
        ]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .height(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn view_workspace_toolbar<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    const TABS: [(BrainEditorTab, &str); 2] = [
        (BrainEditorTab::Write, "Escrever"),
        (BrainEditorTab::Preview, "Ler"),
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
        .on_press(map_msg(SecondBrainMessage::TogglePin(note.id.clone())))
        .padding(6.0)
        .style(move |_, status| theme.subtle_button_style(status)),
        button(icon_svg(Icon::Trash2, 16.0, theme.danger))
            .on_press(map_msg(SecondBrainMessage::DeleteNote(note.id.clone())))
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
        .padding([SPACE_2, SPACE_3])
        .size(24.0)
        .font(FONT_SERIF_MEDIUM)
        .width(Length::Fill)
        .style(move |_, status| theme.soft_input_style(status));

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
            .size(FONT_SIZE_SM)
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
                    shaped_text(format!("#{tag}"), FONT_SIZE_XS, FONT_MONO, fg),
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
            .size(FONT_SIZE_XS)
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
            .size(FONT_SIZE_BASE)
            .width(Length::Fixed(210.0))
            .style(move |_, status| theme.soft_input_style(status)),
        button(shaped_text(
            "Adicionar tag",
            FONT_SIZE_BASE,
            FONT_SANS_MEDIUM,
            theme.text_primary
        ))
        .on_press(map_msg(SecondBrainMessage::AddTag))
        .padding([7.0, 14.0])
        .style(move |_, status| theme.ghost_button_style(status)),
        container(
            button(shaped_text(
                "Concluir",
                FONT_SIZE_BASE,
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
                    shaped_text(format!("#{tag}"), FONT_SIZE_XS, FONT_MONO, fg),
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
                .on_press(map_msg(SecondBrainMessage::TogglePin(note.id.clone())))
                .padding(6.0)
                .style(move |_, status| theme.subtle_button_style(status)),
                button(icon_svg(Icon::Trash2, 16.0, theme.danger))
                    .on_press(map_msg(SecondBrainMessage::DeleteNote(note.id.clone())))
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
                    .size(FONT_SIZE_XL)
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
                    .size(FONT_SIZE_SM)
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
                    .size(FONT_SIZE_MD)
                    .font(FONT_SANS)
                    .style(move |_, status| editor_soft_style(theme, status)),
            );
            col.into()
        }
        BrainEditorTab::Preview => soft_surface(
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
            .size(FONT_SIZE_2XL)
            .font(FONT_SERIF)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(SPACE_2);

    if let Some(url) = note.source_url.as_deref().filter(|u| !u.trim().is_empty()) {
        blocks = blocks.push(shaped_text(
            url,
            FONT_SIZE_SM,
            FONT_MONO,
            CategoryColor::Sage.solid(theme),
        ));
    }

    if note.body_md.trim().is_empty() {
        blocks = blocks.push(shaped_text(
            "Nota em branco. Alterne para Escrever para capturar ideias.",
            FONT_SIZE_MD,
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
                        .size(FONT_SIZE_XL)
                        .font(FONT_SERIF_MEDIUM)
                        .color(theme.text_primary)
                        .shaping(text::Shaping::Advanced),
                );
            } else if let Some(h2) = trimmed.strip_prefix("## ") {
                blocks = blocks.push(shaped_text(
                    h2,
                    FONT_SIZE_LG,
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
                        shaped_text(bullet, FONT_SIZE_MD, FONT_SANS, theme.text_primary),
                    ]
                    .spacing(SPACE_2)
                    .align_y(Alignment::Center),
                );
            } else {
                blocks = blocks.push(shaped_text(
                    trimmed,
                    FONT_SIZE_MD,
                    FONT_SANS,
                    theme.text_primary,
                ));
            }
        }
    }

    blocks.into()
}
