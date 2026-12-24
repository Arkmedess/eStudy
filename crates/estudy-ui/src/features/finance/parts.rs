//! Peças repetidas nas visões de Finanças.

use estudy_domain::MoneyCategory;
use estudy_ui_kit::widgets::{hairline_divider, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, Icon, RADIUS_CHIP,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{Column, Row, Space, button, column, container, row, text};
use iced::{Alignment, Color, Element, Length};

use super::state::FinanceMessage;
use crate::shared::cards::{filled, tile_heading};
use crate::shared::hover::icon_tile;

pub(super) type View<'a> = Element<'a, FinanceMessage>;

const TILE: f32 = 30.0;
const RIVER: f32 = 16.0;

pub(super) const fn color_of(category: MoneyCategory) -> CategoryColor {
    match category {
        MoneyCategory::Housing | MoneyCategory::CardBill => CategoryColor::Slate,
        MoneyCategory::Food => CategoryColor::Terracotta,
        MoneyCategory::Transport => CategoryColor::Ochre,
        MoneyCategory::School | MoneyCategory::Savings => CategoryColor::Lavender,
        MoneyCategory::Fun => CategoryColor::Coral,
        MoneyCategory::Other => CategoryColor::Moss,
        MoneyCategory::Health | MoneyCategory::Income => CategoryColor::Sage,
    }
}

pub(super) const fn icon_of(category: MoneyCategory) -> Icon {
    match category {
        MoneyCategory::Housing => Icon::Home,
        MoneyCategory::Food => Icon::Utensils,
        MoneyCategory::Transport => Icon::Bus,
        MoneyCategory::School => Icon::GraduationCap,
        MoneyCategory::Fun => Icon::Smile,
        MoneyCategory::Health => Icon::Heart,
        MoneyCategory::Other => Icon::Tag,
        MoneyCategory::Income => Icon::TrendingUp,
        MoneyCategory::CardBill => Icon::CreditCard,
        MoneyCategory::Savings => Icon::Target,
    }
}

pub(super) fn category_tile<'a>(category: MoneyCategory, theme: EstudyTheme) -> View<'a> {
    icon_tile(icon_of(category), color_of(category), TILE, theme)
}

pub(super) fn quiet<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_SM);
    shaped_text(content.into(), size, FONT_SANS, theme.text_muted).into()
}

pub(super) fn plain<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_BASE);
    shaped_text(content.into(), size, FONT_SANS_MEDIUM, theme.text_primary).into()
}

/// Valor em uma linha só, na cor pedida.
pub(super) fn amount<'a>(content: impl Into<String>, ink: Color, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_BASE);
    shaped_text(content.into(), size, FONT_SANS_SEMIBOLD, ink)
        .wrapping(text::Wrapping::None)
        .into()
}

/// Entradas aparecem em verde e com `+`.
pub(super) fn signed_amount<'a>(
    category: MoneyCategory,
    money: &str,
    theme: EstudyTheme,
) -> View<'a> {
    if category == MoneyCategory::Income {
        let ink = CategoryColor::Sage.solid(theme);
        amount(format!("+{money}"), ink, theme)
    } else {
        amount(money, theme.text_primary, theme)
    }
}

/// Cartão branco com título, informação curta e corpo, na altura do conteúdo.
pub(super) fn sheet<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    aside: Option<String>,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let aside = aside.map(|said| quiet(said, theme));
    framed((icon, category, title), aside, body.into(), theme)
}

/// O mesmo cartão, com um botão na ponta do título.
pub(super) fn linked_sheet<'a>(
    head: (Icon, CategoryColor, &'static str),
    link: View<'a>,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    framed(head, Some(link), body.into(), theme)
}

fn framed<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    end: Option<View<'a>>,
    body: View<'a>,
    theme: EstudyTheme,
) -> View<'a> {
    let head = row![tile_heading(icon, category, title, None, theme)]
        .push(end)
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    container(column![head, body].spacing(SPACE_3))
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| theme.card_style())
        .into()
}

/// Linhas separadas por um fio.
pub(super) fn ruled(items: Vec<View<'_>>, theme: EstudyTheme) -> Column<'_, FinanceMessage> {
    let mut list = column![].spacing(SPACE_2);
    for (index, item) in items.into_iter().enumerate() {
        if index > 0 {
            list = list.push(hairline_divider(theme));
        }
        list = list.push(item);
    }
    list
}

/// Emblema, nome com detalhe e o que vai à direita.
pub(super) fn line<'a>(
    leading: View<'a>,
    title: &'a str,
    detail: Option<String>,
    trailing: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut label = column![plain(title, theme)].width(Length::Fill);
    if let Some(detail) = detail {
        label = label.push(quiet(detail, theme));
    }
    row![leading, label, trailing.into()]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
}

/// Dia grande com o complemento embaixo.
pub(super) fn day_mark<'a>(number: u32, under: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    let small = theme.fs(FONT_SIZE_XS);
    column![
        shaped_text(
            number.to_string(),
            theme.fs(FONT_SIZE_LG),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        shaped_text(under.into(), small, FONT_SANS, theme.text_muted),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fixed(theme.fs(TILE)))
    .into()
}

/// Botão em pílula; o forte é a ação principal.
pub(super) fn pill<'a>(
    label: &'static str,
    strong: bool,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = if strong {
        theme.on_accent
    } else {
        theme.text_primary
    };
    let size = theme.fs(FONT_SIZE_SM);
    button(shaped_text(label, size, FONT_SANS_MEDIUM, ink).wrapping(text::Wrapping::None))
        .on_press(message)
        .padding([SPACE_2, SPACE_4])
        .style(move |_, status| theme.pill_button_style(strong, status))
        .into()
}

/// Ícone clicável e discreto.
pub(super) fn icon_button<'a>(icon: Icon, message: FinanceMessage, theme: EstudyTheme) -> View<'a> {
    button(icon_svg(icon, 15.0, theme.text_muted))
        .on_press(message)
        .padding(SPACE_2)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

/// Menos, valor e mais; o valor cresce com o texto.
pub(super) fn money_stepper<'a>(
    value: String,
    message: impl Fn(i8) -> FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let width = theme.fs(96.0);
    let value = container(amount(value, theme.text_primary, theme)).center_x(Length::Fixed(width));
    row![
        icon_button(Icon::Minus, message(-1), theme),
        value,
        icon_button(Icon::Plus, message(1), theme),
    ]
    .align_y(Alignment::Center)
    .into()
}

/// Faixa dividida em partes proporcionais; partes vazias somem.
pub(super) fn river<'a>(parts: &[(i64, CategoryColor)], theme: EstudyTheme) -> View<'a> {
    let total: i64 = parts.iter().map(|(cents, _)| (*cents).max(0)).sum();
    if total == 0 {
        return bar_piece(1, theme.surface_soft);
    }
    let mut line = Row::new().spacing(SPACE_1);
    for (cents, category) in parts.iter().filter(|(cents, _)| *cents > 0) {
        let share = u16::try_from(cents.saturating_mul(1_000) / total).unwrap_or(1);
        line = line.push(bar_piece(share.max(8), category.solid(theme)));
    }
    line.into()
}

fn bar_piece<'a>(share: u16, color: Color) -> View<'a> {
    container(Space::new())
        .width(Length::FillPortion(share))
        .height(Length::Fixed(RIVER))
        .style(move |_| filled(color, RADIUS_CHIP))
        .into()
}

/// Bolinha da cor e o nome.
pub(super) fn legend<'a>(
    category: CategoryColor,
    label: impl Into<String>,
    theme: EstudyTheme,
) -> View<'a> {
    row![
        estudy_ui_kit::widgets::color_dot(category.solid(theme)),
        quiet(label, theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}
