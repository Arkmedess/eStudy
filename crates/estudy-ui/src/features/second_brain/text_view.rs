//! A nota formatada para leitura.

use std::iter::once;

use estudy_domain::{KnowledgeNote, LineKind, NoteLine, NoteSpan, SpanStyle, note_lines};
use estudy_ui_kit::widgets::{color_dot, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_ITALIC,
    FONT_SERIF_MEDIUM, FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon,
    SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Column, button, column, container, rich_text, row, space, span};
use iced::{Alignment, Border, Color, Element, Font, Length, Padding, border};

use super::state::SecondBrainMessage;

/// Largura confortável de leitura.
const MEASURE: f32 = 720.0;
const CHECK: f32 = 18.0;
const QUOTE_BAR: f32 = 3.0;

/// Texto da nota com títulos, listas, tarefas marcáveis e ligações clicáveis.
pub(super) fn view_note_text<'a, Message: Clone + 'a>(
    note: &'a KnowledgeNote,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let source = note
        .source_url
        .as_deref()
        .filter(|url| !url.trim().is_empty());
    let mut lines: Column<'a, Message> = column![].spacing(SPACE_1);
    if let Some(url) = source {
        let color = CategoryColor::Sage.solid(theme);
        lines = lines.push(shaped_text(url, theme.fs(FONT_SIZE_SM), FONT_MONO, color));
    }
    if note.body_md.trim().is_empty() {
        lines = lines.push(shaped_text(
            "Página em branco. Clique para escrever.",
            theme.fs(FONT_SIZE_MD),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    for line in note_lines(&note.body_md) {
        lines = lines.push(view_line(&line, theme, map_msg.clone()));
    }
    lines.max_width(MEASURE).width(Length::Fill).into()
}

fn view_line<'a, Message: Clone + 'a>(
    line: &NoteLine,
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let body = theme.fs(FONT_SIZE_MD);
    let ink = theme.text_primary;
    let on_link = map_msg.clone();
    let words = |size, font, color| {
        view_spans(
            line.spans.clone(),
            (size, font, color),
            theme,
            on_link.clone(),
        )
    };
    match line.kind {
        LineKind::Blank => container(column![]).height(SPACE_2).into(),
        LineKind::Text => words(body, FONT_SANS, ink),
        LineKind::Heading(level) => {
            let size = if level == 1 {
                FONT_SIZE_XL
            } else {
                FONT_SIZE_LG
            };
            container(words(theme.fs(size), FONT_SERIF_MEDIUM, ink))
                .padding(Padding::ZERO.top(SPACE_1))
                .into()
        }
        LineKind::Bullet => item(color_dot(theme.accent), words(body, FONT_SANS, ink)),
        LineKind::Numbered(number) => item(
            container(shaped_text(
                format!("{number}."),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.accent,
            ))
            .width(CHECK),
            words(body, FONT_SANS, ink),
        ),
        LineKind::Quote => row![
            container(space())
                .width(QUOTE_BAR)
                .height(Length::Fill)
                .style(move |_| container::background(theme.accent)),
            words(theme.fs(FONT_SIZE_LG), FONT_SERIF_ITALIC, ink),
        ]
        .spacing(SPACE_3)
        .height(Length::Shrink)
        .into(),
        LineKind::Task(done) => {
            let color = if done { theme.text_muted } else { ink };
            let toggle = map_msg(SecondBrainMessage::ToggleTask(line.index));
            item(check(done, toggle, theme), words(body, FONT_SANS, color))
        }
    }
}

fn item<'a, Message: 'a>(
    mark: impl Into<Element<'a, Message>>,
    words: Element<'a, Message>,
) -> Element<'a, Message> {
    row![mark.into(), words]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .into()
}

fn check<'a, Message: Clone + 'a>(
    done: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mark = done.then(|| icon_svg(Icon::Check, 12.0, theme.on_accent));
    button(container(column(mark)).center(CHECK))
        .on_press(on_press)
        .padding(0)
        .style(move |_, status| {
            let hovered = status != button::Status::Active;
            let edge = if done || hovered {
                theme.accent
            } else {
                theme.text_muted
            };
            button::Style {
                background: done.then_some(theme.accent.into()),
                border: Border {
                    color: edge,
                    width: 1.5,
                    radius: 5.0.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn view_spans<'a, Message: Clone + 'a>(
    spans: Vec<NoteSpan>,
    (size, font, color): (f32, Font, Color),
    theme: EstudyTheme,
    map_msg: impl Fn(SecondBrainMessage) -> Message + 'a,
) -> Element<'a, Message> {
    let day = CategoryColor::Terracotta;
    let pieces = spans.into_iter().flat_map(|piece| {
        let name = piece.text.clone();
        let base = span(piece.text);
        let styled = match piece.style {
            SpanStyle::Plain => base,
            SpanStyle::Bold => base.font(FONT_SANS_SEMIBOLD),
            SpanStyle::Italic => base.font(FONT_SERIF_ITALIC),
            SpanStyle::Code => base
                .font(FONT_MONO)
                .size(theme.fs(FONT_SIZE_SM))
                .background(theme.surface_soft)
                .border(border::rounded(4.0))
                .padding([1.0, SPACE_1]),
            SpanStyle::Link => base
                .font(FONT_SANS_SEMIBOLD)
                .color(theme.accent)
                .underline(true)
                .link(name),
            SpanStyle::Day => base
                .font(FONT_SANS_SEMIBOLD)
                .size(theme.fs(FONT_SIZE_XS))
                .color(day.solid(theme))
                .background(day.chip(theme))
                .border(border::rounded(8.0))
                .padding([1.0, SPACE_2]),
        };
        // O fundo do dia avança sobre o texto anterior; o espaço extra abre lugar.
        let gap = (piece.style == SpanStyle::Day).then(|| span("\u{2002}"));
        gap.into_iter().chain(once(styled))
    });
    rich_text(pieces.collect::<Vec<_>>())
        .on_link_click(move |name| map_msg(SecondBrainMessage::OpenLink(name)))
        .size(size)
        .font(font)
        .color(color)
        .into()
}
