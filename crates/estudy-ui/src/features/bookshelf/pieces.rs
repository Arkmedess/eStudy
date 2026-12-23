//! Peças pequenas repetidas nas abas da Leitura.

use chrono::{Datelike, NaiveDate};
use estudy_domain::Book;
use estudy_ui_kit::widgets::{book_cover, icon_svg, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_SM, FONT_SIZE_XS,
    Icon, RADIUS_PILL, SPACE_1, SPACE_2,
};
use iced::widget::text::Wrapping;
use iced::widget::{Text, button, column, container, row, scrollable, space};
use iced::{Alignment, Color, Element, Length, border};

use super::drawings::gold;
use super::state::{BookshelfMessage, BookshelfState};
use crate::shared::cards::filled;
use crate::shared::month_name_pt;

pub(super) type View<'a> = Element<'a, BookshelfMessage>;

/// Capa do livro: a baixada ou, sem ela, a desenhada.
pub(super) fn cover<'a>(
    state: &'a BookshelfState,
    book: &'a Book,
    width: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let real = state.cover_handle(book.id);
    book_cover(
        &book.title,
        &book.author,
        book.color_index,
        width,
        real,
        theme,
    )
}

/// Texto secundário miúdo.
pub(super) fn faint<'a>(content: impl Into<String>, theme: EstudyTheme) -> Text<'a> {
    shaped_text(
        content.into(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    )
}

/// `‹ 1 de 3 ›`; some quando tudo cabe em uma página.
pub(super) fn pager<'a>(page: usize, pages: usize, theme: EstudyTheme) -> Option<View<'a>> {
    let step = |icon, to: Option<usize>| {
        let ink = if to.is_some() {
            theme.text_primary
        } else {
            theme.border_subtle
        };
        button(icon_svg(icon, 15.0, ink))
            .on_press_maybe(to.map(BookshelfMessage::TurnPage))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status))
    };
    (pages > 1).then(|| {
        row![
            step(Icon::ChevronLeft, page.checked_sub(1)),
            faint(format!("{} de {pages}", page + 1), theme),
            step(
                Icon::ChevronRight,
                Some(page + 1).filter(|next| *next < pages)
            ),
        ]
        .spacing(2.0)
        .align_y(Alignment::Center)
        .into()
    })
}

/// Rolagem de reserva: só aparece se o texto ampliado não couber na coluna.
pub(super) fn spare_scroll<'a>(content: impl Into<View<'a>>, theme: EstudyTheme) -> View<'a> {
    scrollable(content)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(5).scroller_width(5),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status))
        .height(Length::Fill)
        .into()
}

/// Nome que fica em uma linha; o que passar da largura é cortado.
pub(super) fn one_line<'a>(content: impl Into<String>, size: f32, theme: EstudyTheme) -> View<'a> {
    let name = shaped_text(
        content.into(),
        theme.fs(size),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    );
    container(name.wrapping(Wrapping::None))
        .width(Length::Fill)
        .clip(true)
        .into()
}

/// Título cortado em `room` letras.
pub(super) fn short(title: &str, room: usize) -> String {
    if title.chars().count() <= room {
        return title.to_string();
    }
    let cut: String = title.chars().take(room.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// Ação em forma de texto.
pub(super) fn link(label: &str, message: BookshelfMessage, theme: EstudyTheme) -> View<'_> {
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        theme.accent,
    ))
    .on_press(message)
    .padding([3.0, 6.0])
    .style(move |_, status| theme.subtle_button_style(status))
    .into()
}

/// Botão discreto ao lado da ação principal.
pub(super) fn quiet(label: &str, message: BookshelfMessage, theme: EstudyTheme) -> View<'_> {
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    ))
    .on_press(message)
    .padding([7.0, 11.0])
    .style(move |_, status| theme.ghost_button_style(status))
    .into()
}

/// Botão da ação principal de um bloco.
pub(super) fn main_button(label: &str, message: BookshelfMessage, theme: EstudyTheme) -> View<'_> {
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.on_accent,
    ))
    .on_press(message)
    .padding([7.0, 14.0])
    .style(move |_, status| theme.pill_button_style(true, status))
    .into()
}

/// Nota em estrelas cheias, só para leitura.
pub(super) fn stars<'a>(half_stars: Option<u8>, theme: EstudyTheme) -> View<'a> {
    let full = usize::from(half_stars.unwrap_or(0).div_ceil(2).min(5));
    if full == 0 {
        return space().into();
    }
    shaped_text(
        "★".repeat(full),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        gold(theme),
    )
    .into()
}

/// Número grande com a legenda embaixo.
pub(super) fn figure<'a>(
    value: String,
    caption: impl Into<String>,
    size: f32,
    theme: EstudyTheme,
) -> View<'a> {
    column![
        shaped_text(value, theme.fs(size), FONT_SERIF_MEDIUM, theme.text_primary),
        faint(caption, theme),
    ]
    .into()
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn portion(part: u32, total: u32) -> u16 {
    (part as f32 / total.max(1) as f32 * 1000.0).round() as u16
}

/// Barra com o trecho de `from` a `to` pintado, e o que veio antes mais claro.
pub(super) fn span_bar<'a>(
    (from, to): (u32, u32),
    total: u32,
    color: Color,
    height: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let total = total.max(to).max(1);
    let before = portion(from, total);
    let now = portion(to, total).saturating_sub(before).max(12);
    let rest = 1000_u16.saturating_sub(before + now);
    let piece = |share: u16, paint: Option<Color>| {
        container(space())
            .width(if share == 0 {
                Length::Fixed(0.0)
            } else {
                Length::FillPortion(share)
            })
            .height(Length::Fixed(height))
            .style(move |_| {
                paint.map_or_else(container::Style::default, |c| filled(c, height / 2.0))
            })
    };
    let past = Color { a: 0.35, ..color };
    let bar = row![
        piece(before, Some(past)),
        piece(now, Some(color)),
        piece(rest, None)
    ];
    container(bar)
        .width(Length::Fill)
        .style(move |_| filled(theme.surface_soft, RADIUS_PILL))
        .into()
}

/// Colunas de altura proporcional ao valor.
pub(super) fn bars<'a>(
    values: &[u32],
    height: f32,
    gap: f32,
    paint: impl Fn(usize, u32) -> Color,
) -> View<'a> {
    let best = values.iter().copied().max().unwrap_or(0).max(1);
    let mut line = row![]
        .spacing(gap)
        .height(Length::Fixed(height))
        .align_y(Alignment::End);
    for (i, value) in values.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let tall = 4.0 + (height - 4.0) * (*value as f32 / best as f32);
        let color = paint(i, *value);
        let radius = border::top(4.0).bottom(2.0);
        line = line.push(
            container(space())
                .width(Length::FillPortion(1))
                .height(Length::Fixed(tall))
                .style(move |_| container::Style {
                    border: iced::Border {
                        radius,
                        ..iced::Border::default()
                    },
                    ..filled(color, 0.0)
                }),
        );
    }
    line.into()
}

/// Retângulo na cor do livro, para legendas.
pub(super) fn swatch<'a>(color: Color) -> View<'a> {
    container(space().width(14.0).height(8.0))
        .style(move |_| filled(color, 3.0))
        .into()
}

/// Bloco escuro de destaque; só um por tela.
pub(super) fn spotlight<'a>(content: impl Into<View<'a>>, theme: EstudyTheme) -> View<'a> {
    container(content)
        .padding(estudy_ui_kit::INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| filled(theme.accent, estudy_ui_kit::RADIUS_CARD))
        .into()
}

/// Rótulo e valor em uma linha.
pub(super) fn fact(label: &str, value: impl Into<String>, theme: EstudyTheme) -> View<'_> {
    row![
        faint(label, theme).width(Length::Fill),
        shaped_text(
            value.into(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

/// `21 jan`, com o ano quando não é o corrente.
pub(super) fn day_label(day: NaiveDate, today: NaiveDate) -> String {
    let month: String = month_name_pt(day.month()).chars().take(3).collect();
    let label = format!("{} {}", day.day(), month.to_lowercase());
    if day.year() == today.year() || (-200..360).contains(&(day - today).num_days()) {
        label
    } else {
        format!("{label} {}", day.year())
    }
}

/// `1 dia`, `3 dias`.
pub(super) fn days_text(days: u32) -> String {
    format!("{days} {}", if days == 1 { "dia" } else { "dias" })
}
