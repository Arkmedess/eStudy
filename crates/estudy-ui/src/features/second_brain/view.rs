//! Página de anotação do caderno e popup rápido de nota para o Início.

use estudy_domain::{KnowledgeNote, NoteKind};
use estudy_ui_kit::widgets::{
    hairline_divider, icon_svg, modal_surface, pill_chip, segmented_switch, shaped_text,
    soft_surface,
};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM,
    FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
    SPACE_4, action_button,
};
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, text, text_editor, text_input,
};
use iced::{Alignment, Border, Color, Element, Length, mouse};

use super::editing::{MarkColors, MarkHighlighter, NoteMark};
use super::state::{BrainEditorTab, SecondBrainMessage, SecondBrainState};
use super::text_view::view_note_text;
use crate::shared::editor_soft_style;

pub(crate) fn note_kind_color(kind: NoteKind) -> CategoryColor {
    match kind {
        NoteKind::Note => CategoryColor::Slate,
        NoteKind::Idea => CategoryColor::Ochre,
        NoteKind::Reference => CategoryColor::Lavender,
        NoteKind::Link => CategoryColor::Sage,
    }
}

/// Página de anotação do caderno: tipo, título, tags e o texto ocupando a folha.
pub fn view_note_page<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    suggestions: Vec<String>,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(note) = state.selected_note() else {
        return container(text("")).into();
    };
    let mut kinds = row![].spacing(SPACE_1);
    for kind in NoteKind::ALL {
        kinds = kinds.push(pill_chip(
            kind.label(),
            Some(note_kind_color(kind).solid(theme)),
            None,
            note.kind == kind,
            map_msg(SecondBrainMessage::KindChanged(kind)),
            theme,
        ));
    }
    let body = view_note_body(state, suggestions, theme, map_msg.clone());
    column![
        kinds.wrap().vertical_spacing(SPACE_1),
        view_workspace_header_fields(state, note, theme, map_msg.clone()),
        hairline_divider(theme),
        body,
        view_page_footer(state.editor_tab, note, theme, map_msg),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// O texto da nota aberta: formatado, ou o editor enquanto a pessoa escreve.
pub fn view_note_body<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    suggestions: Vec<String>,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    if state.editor_tab == BrainEditorTab::Write {
        return view_writing(state, suggestions, theme, map_msg);
    }
    let Some(note) = state.selected_note() else {
        return container(text("")).into();
    };
    let write = map_msg(SecondBrainMessage::SetEditorTab(BrainEditorTab::Write));
    let page = container(view_note_text(note, theme, map_msg))
        .width(Length::Fill)
        .height(Length::Shrink);
    mouse_area(
        scrollable(page)
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill),
    )
    .on_press(write)
    .interaction(mouse::Interaction::Text)
    .into()
}

/// Barra de marcas, ligações sugeridas e o editor.
fn view_writing<'a, Message: Clone + 'a>(
    state: &'a SecondBrainState,
    suggestions: Vec<String>,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let chip = |label: String, active, message| {
        pill_chip(label, None, None, active, map_msg(message), theme)
    };
    let linking = !suggestions.is_empty();
    let mut bar = row![].spacing(SPACE_1).align_y(Alignment::Center);
    if linking {
        bar = bar.push(shaped_text(
            "Ligar a:",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    for (index, name) in suggestions.into_iter().enumerate() {
        let message = SecondBrainMessage::CompleteLink(name.clone());
        bar = bar.push(chip(name, index == 0, message));
    }
    if !linking {
        for (mark, label) in NoteMark::BAR {
            bar = bar.push(chip(
                label.to_string(),
                false,
                SecondBrainMessage::Mark(mark),
            ));
        }
    }
    let on_editor = map_msg.clone();
    let editor = text_editor(&state.body_editor)
        .placeholder("Escreva o que entendeu. [[ liga a outra página.")
        .on_action(move |action| on_editor(SecondBrainMessage::BodyEditorAction(action)))
        .height(Length::Fill)
        .padding([SPACE_2, SPACE_1])
        .size(theme.fs(FONT_SIZE_MD))
        .font(FONT_SANS)
        .highlight_with::<MarkHighlighter>(MarkColors::of(theme), |format, _| *format)
        .style(move |_, status| editorial_body_style(theme, status));
    column![bar.wrap().vertical_spacing(SPACE_1), editor]
        .spacing(SPACE_2)
        .height(Length::Fill)
        .into()
}

/// Como sair da escrita, contagem de palavras, fixar e apagar.
fn view_page_footer<'a, Message: Clone + 'a>(
    active_tab: BrainEditorTab,
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let state: Element<'a, Message> = if active_tab == BrainEditorTab::Write {
        action_button(
            "Pronto",
            Some(Icon::Check),
            ActionKind::Primary,
            map_msg(SecondBrainMessage::SetEditorTab(BrainEditorTab::Preview)),
            theme,
        )
    } else {
        shaped_text(
            "Clique no texto para escrever",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        )
        .into()
    };
    let words = note.body_md.split_whitespace().count();
    let unit = if words == 1 { "palavra" } else { "palavras" };
    let icon = |icon, color, message| {
        button(icon_svg(icon, 15.0, color))
            .on_press(map_msg(message))
            .padding(6.0)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    let pin_color = if note.pinned {
        CategoryColor::Ochre.solid(theme)
    } else {
        theme.text_muted
    };
    row![
        state,
        container(shaped_text(
            format!("{words} {unit}"),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ))
        .align_right(Length::Fill),
        icon(Icon::Pin, pin_color, SecondBrainMessage::TogglePin(note.id)),
        icon(
            Icon::Trash2,
            theme.text_muted,
            SecondBrainMessage::DeleteNote(note.id)
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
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
        .size(theme.fs(FONT_SIZE_XL))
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
            .style(move |_, status| button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border {
                    color: if status == button::Status::Active {
                        border_c
                    } else {
                        fg
                    },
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
            .style(move |_, status| button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: Border {
                    color: if status == button::Status::Active {
                        border_c
                    } else {
                        fg
                    },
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
        BrainEditorTab::Preview => soft_surface(
            scrollable(view_note_text(note, theme, map_msg)).height(Length::Fixed(270.0)),
            theme,
        )
        .padding(SPACE_4)
        .width(Length::Fill)
        .into(),
    }
}
