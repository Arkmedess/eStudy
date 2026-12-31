//! Moldura das telas: mesmo cabeçalho, mesmas margens e mesma rolagem em todos os módulos.

use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_SM, Icon, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::text::Wrapping;
use iced::widget::{Row, button, column, container, row, scrollable, text_input};
use iced::{Alignment, Element, Length, Padding};

use super::hover::icon_tile;

const TILE: f32 = 34.0;
/// Abaixo desta largura o campo de captura encolhe.
const NARROW: f32 = 920.0;

/// Botão em pílula; o forte é a ação principal.
pub(crate) fn pill<'a, Message: Clone + 'a>(
    label: &'static str,
    strong: bool,
    message: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let ink = if strong {
        theme.on_accent
    } else {
        theme.text_primary
    };
    let size = theme.fs(FONT_SIZE_SM);
    button(shaped_text(label, size, FONT_SANS_MEDIUM, ink).wrapping(Wrapping::None))
        .on_press(message)
        .padding([SPACE_2, SPACE_4])
        .style(move |_, status| theme.pill_button_style(strong, status))
        .into()
}

/// Início do cabeçalho: emblema e nome do módulo. A tela acrescenta abas e ações.
pub(crate) fn page_title<'a, Message: 'a>(
    icon: Icon,
    category: CategoryColor,
    title: &'static str,
    theme: EstudyTheme,
) -> Row<'a, Message> {
    row![
        icon_tile(icon, category, TILE, theme),
        shaped_text(
            title,
            theme.title_size(FONT_SIZE_2XL),
            theme.title_font(),
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
}

/// Campo de captura do cabeçalho.
pub(crate) fn entry_field<'a, Message: Clone + 'a>(
    placeholder: &str,
    value: &str,
    content_width: f32,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let width = if content_width < NARROW { 208.0 } else { 320.0 };
    text_input(placeholder, value)
        .on_input(on_input)
        .on_submit(on_submit)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .width(Length::Fixed(width))
        .style(move |_, status| theme.soft_input_style(status))
        .into()
}

/// Ação principal da tela, no canto direito do cabeçalho.
pub(crate) fn main_action<'a, Message: Clone + 'a>(
    icon: Icon,
    label: impl Into<String>,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    button(
        row![
            icon_svg(icon, 15.0, theme.on_accent),
            shaped_text(
                label.into(),
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(on_press)
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.pill_button_style(true, status))
    .into()
}

/// Cabeçalho e corpo com as margens da casa; quem rola é o corpo.
pub(crate) fn page_frame<'a, Message: 'a>(
    header: impl Into<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(
        column![header.into(), container(body).height(Length::Fill)]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Rolagem vertical com barra fina, sem cobrir o conteúdo.
pub(crate) fn thin_scroll<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    sized_scroll(content, Length::Fill, theme)
}

/// A mesma rolagem com a altura do conteúdo, até onde couber.
pub(crate) fn fitted_scroll<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    sized_scroll(content, Length::Shrink, theme)
}

fn sized_scroll<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    scrollable(container(content).padding(Padding::ZERO.right(SPACE_3)))
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(5).scroller_width(5),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status))
        .height(height)
        .into()
}

/// Rolagem de reserva: só aparece se o texto ampliado não couber na coluna.
pub(crate) fn spare_scroll<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    scrollable(content)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(5).scroller_width(5),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status))
        .height(Length::Fill)
        .into()
}
