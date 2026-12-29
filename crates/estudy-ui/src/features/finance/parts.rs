//! Peças repetidas nas visões de Finanças.

use estudy_domain::{MoneyCategory, normalize, share_cents};
use estudy_ui_kit::widgets::{hairline_divider, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, Icon,
    RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use iced::widget::{
    Column, Row, Space, button, column, container, row, stack, text, text_input, tooltip,
};
use iced::{
    Alignment, Border, Color, Element, Length, Padding, Point, Rectangle, Renderer, Theme, mouse,
};

use super::state::{FinanceMessage, FinanceState, SliceChange, Slices};
use crate::shared::cards::{filled, tile_heading};
use crate::shared::hover::{icon_tile, name_tip};

pub(super) type View<'a> = Element<'a, FinanceMessage>;

const TILE: f32 = 30.0;
const KNOB: f32 = 26.0;
const CAPSULE_EDGE: f32 = 3.0;
const BAR: f32 = 28.0;

pub(super) const fn color_of(category: MoneyCategory) -> CategoryColor {
    match category {
        MoneyCategory::Housing | MoneyCategory::CardBill | MoneyCategory::Gig => {
            CategoryColor::Slate
        }
        MoneyCategory::Food => CategoryColor::Terracotta,
        MoneyCategory::Transport | MoneyCategory::Sale => CategoryColor::Ochre,
        MoneyCategory::School | MoneyCategory::Savings | MoneyCategory::Scholarship => {
            CategoryColor::Lavender
        }
        MoneyCategory::Fun | MoneyCategory::Gift => CategoryColor::Coral,
        MoneyCategory::Other | MoneyCategory::Income => CategoryColor::Moss,
        MoneyCategory::Health | MoneyCategory::Salary => CategoryColor::Sage,
    }
}

pub(super) const fn icon_of(category: MoneyCategory) -> Icon {
    match category {
        MoneyCategory::Housing => Icon::Home,
        MoneyCategory::Food => Icon::Utensils,
        MoneyCategory::Transport => Icon::Bus,
        MoneyCategory::School | MoneyCategory::Scholarship => Icon::GraduationCap,
        MoneyCategory::Fun => Icon::Smile,
        MoneyCategory::Health => Icon::Heart,
        MoneyCategory::Other | MoneyCategory::Income => Icon::Ellipsis,
        MoneyCategory::Salary => Icon::Briefcase,
        MoneyCategory::Gig => Icon::Code2,
        MoneyCategory::Sale => Icon::Tag,
        MoneyCategory::Gift => Icon::Gift,
        MoneyCategory::CardBill => Icon::CreditCard,
        MoneyCategory::Savings => Icon::PiggyBank,
    }
}

/// Começos de palavra que dizem o ícone melhor do que o assunto.
const WORDS: [(Icon, &[&str]); 16] = [
    (Icon::ShoppingCart, &["mercado", "feira", "supermercado"]),
    (
        Icon::Bus,
        &["passage", "onibus", "uber", "metro", "recarga"],
    ),
    (Icon::Film, &["cinema", "filme", "show", "streaming"]),
    (Icon::Pizza, &["pizza", "lanche", "hamburguer"]),
    (Icon::Coffee, &["cafe", "padaria"]),
    (Icon::BookOpen, &["livro", "apostila", "xerox"]),
    (Icon::Pill, &["farmacia", "remedio"]),
    (Icon::Home, &["aluguel", "condominio"]),
    (Icon::Wifi, &["internet", "wifi"]),
    (Icon::Smartphone, &["celular", "telefone"]),
    (Icon::Laptop, &["notebook", "computador", "laptop"]),
    (Icon::Headphones, &["fone", "musica"]),
    (Icon::Gift, &["presente"]),
    (Icon::Briefcase, &["salario"]),
    (Icon::CreditCard, &["fatura"]),
    (Icon::Zap, &["luz", "energia"]),
];

/// Ícone pelo nome; sem palavra conhecida, vale o do assunto.
pub(super) fn icon_for(title: &str, category: MoneyCategory) -> Icon {
    let title = normalize(title);
    let said = |stems: &[&str]| {
        let mut words = title.split_whitespace();
        words.any(|word| stems.iter().any(|stem| word.starts_with(stem)))
    };
    let known = WORDS.iter().find(|(_, stems)| said(stems));
    known.map_or_else(|| icon_of(category), |(icon, _)| *icon)
}

pub(super) fn category_tile<'a>(category: MoneyCategory, theme: EstudyTheme) -> View<'a> {
    icon_tile(icon_of(category), color_of(category), TILE, theme)
}

/// Emblema com o desenho do nome na cor do assunto.
pub(super) fn named_tile<'a>(title: &str, category: MoneyCategory, theme: EstudyTheme) -> View<'a> {
    icon_tile(icon_for(title, category), color_of(category), TILE, theme)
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
    if category.is_income() {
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

/// O mesmo cartão ocupando a altura que sobra.
pub(super) fn tall_sheet<'a>(
    head: (Icon, CategoryColor, &'static str),
    end: Option<View<'a>>,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let card = container(headed(head, end, body.into(), theme).height(Length::Fill));
    card.padding(INSET_BLOCK)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| theme.card_style())
        .into()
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
    head: (Icon, CategoryColor, &'static str),
    end: Option<View<'a>>,
    body: View<'a>,
    theme: EstudyTheme,
) -> View<'a> {
    card(headed(head, end, body, theme), theme)
}

/// Cartão sem título.
pub(super) fn card<'a>(body: impl Into<View<'a>>, theme: EstudyTheme) -> View<'a> {
    container(body)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| theme.card_style())
        .into()
}

fn headed<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    end: Option<View<'a>>,
    body: View<'a>,
    theme: EstudyTheme,
) -> Column<'a, FinanceMessage> {
    let head = row![tile_heading(icon, category, title, None, theme)]
        .push(end)
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    column![head, body].spacing(SPACE_3)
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
pub(super) fn day_mark<'a>(
    number: u32,
    under: impl Into<String>,
    late: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let (ink, quiet) = if late {
        (theme.danger, theme.danger)
    } else {
        (theme.text_primary, theme.text_muted)
    };
    let small = theme.fs(FONT_SIZE_XS);
    column![
        shaped_text(
            number.to_string(),
            theme.fs(FONT_SIZE_LG),
            FONT_SERIF_MEDIUM,
            ink,
        ),
        shaped_text(under.into(), small, FONT_SANS, quiet),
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

/// Menos, valor e mais em uma cápsula; `room` é a largura do valor.
pub(super) fn capsule<'a>(
    value: impl Into<String>,
    room: f32,
    message: impl Fn(i8) -> FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let round = |sign: &'static str, step: i8| {
        let size = theme.fs(FONT_SIZE_BASE);
        let face = shaped_text(sign, size, FONT_SANS_SEMIBOLD, theme.text_primary);
        button(container(face).center(Length::Fill))
            .on_press(message(step))
            .padding(0)
            .width(Length::Fixed(KNOB))
            .height(Length::Fixed(KNOB))
            .style(move |_, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(if hovered { theme.panel } else { theme.card }.into()),
                    border: Border {
                        radius: RADIUS_PILL.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            })
    };
    let size = theme.fs(FONT_SIZE_SM);
    let value = shaped_text(value.into(), size, FONT_SANS_SEMIBOLD, theme.text_primary)
        .wrapping(text::Wrapping::None);
    let line = row![
        round("−", -1),
        container(value).center_x(Length::Fixed(theme.fs(room))),
        round("+", 1),
    ]
    .align_y(Alignment::Center);
    container(line)
        .padding(CAPSULE_EDGE)
        .style(move |_| filled(theme.surface_soft, RADIUS_PILL))
        .into()
}

/// Escolha entre poucas opções na largura toda.
pub(super) fn wide_switch<'a, T: Copy + PartialEq>(
    options: &[(T, &str)],
    active: T,
    message: impl Fn(T) -> FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let mut line = Row::new();
    for (value, label) in options {
        let on = *value == active;
        let (font, ink) = if on {
            (FONT_SANS_SEMIBOLD, theme.accent)
        } else {
            (FONT_SANS_MEDIUM, theme.text_muted)
        };
        let size = theme.fs(FONT_SIZE_SM);
        let name =
            shaped_text((*label).to_string(), size, font, ink).wrapping(text::Wrapping::None);
        // Nome comprido pega mais espaço, para caber em uma linha.
        let share = u16::try_from(label.chars().count()).unwrap_or(1) + 8;
        line = line.push(
            button(container(name).center_x(Length::Fill))
                .on_press_maybe((!on).then(|| message(*value)))
                .padding([SPACE_1 + 1.0, SPACE_1])
                .width(Length::FillPortion(share))
                .style(move |_, status| switch_style(on, status, theme)),
        );
    }
    container(line)
        .padding(CAPSULE_EDGE)
        .width(Length::Fill)
        .style(move |_| filled(theme.surface_soft, RADIUS_PILL))
        .into()
}

fn switch_style(on: bool, status: button::Status, theme: EstudyTheme) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let paint = match (on, hovered) {
        (true, _) => Some(theme.card),
        (false, true) => Some(theme.card_hover),
        (false, false) => None,
    };
    button::Style {
        background: paint.map(Into::into),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// Nome pequeno em cima e o campo embaixo.
pub(super) fn labeled<'a>(
    name: impl Into<String>,
    content: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    column![quiet(name, theme), content.into()]
        .spacing(SPACE_1)
        .width(Length::Fill)
        .into()
}

/// Campo do valor, em letra grande.
pub(super) fn value_field<'a>(
    value: &str,
    on_input: fn(String) -> FinanceMessage,
    on_submit: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    text_input("0,00", value)
        .on_input(on_input)
        .on_submit(on_submit)
        // A serifa assenta alto na linha.
        .padding(Padding::from([2.0, SPACE_3]).top(SPACE_1 + 2.0))
        .font(FONT_SERIF_MEDIUM)
        .size(theme.fs(FONT_SIZE_2XL))
        .style(move |_, status| theme.soft_input_style(status))
        .into()
}

/// Dias em que a conta cai e, em duas partes, quanto vem em cada um.
pub(super) fn slices_editor<'a>(
    state: &FinanceState,
    slices: Slices,
    cents: i64,
    theme: EstudyTheme,
) -> View<'a> {
    let parts = slices.parts();
    let shares = share_cents(cents, &parts);
    let mut lines = column![].spacing(SPACE_2);
    if slices.two {
        let colors = [CategoryColor::Sage, CategoryColor::Moss];
        let mut bar = Row::new().spacing(SPACE_1);
        for (part, color) in parts.iter().zip(colors) {
            let color = color.solid(theme);
            bar = bar.push(
                container(Space::new())
                    .width(Length::FillPortion(part.percent.into()))
                    .height(Length::Fixed(SPACE_2))
                    .style(move |_| filled(color, RADIUS_CHIP)),
            );
        }
        lines = lines.push(bar);
    }
    for (at, (part, cents)) in parts.iter().zip(shares).enumerate() {
        let mut line = row![].spacing(SPACE_1).align_y(Alignment::Center);
        if slices.two {
            let sign = if at == 0 { 1 } else { -1 };
            let step = move |by| FinanceMessage::Slice(SliceChange::Percent(by * sign));
            line = line.push(capsule(format!("{}%", part.percent), 36.0, step, theme));
        }
        let step = move |by| FinanceMessage::Slice(SliceChange::Day(at, by));
        let money = amount(state.money(cents), theme.text_primary, theme);
        line = line
            .push(capsule(format!("dia {}", part.day), 46.0, step, theme))
            .push(container(money).align_right(Length::Fill));
        lines = lines.push(line);
    }
    lines.into()
}

/// Um pedaço de faixa: quanto vale, cor, ícone e o que diz ao passar o mouse.
pub(super) struct Piece {
    pub(super) cents: i64,
    pub(super) color: CategoryColor,
    pub(super) icon: Icon,
    pub(super) said: String,
    pub(super) kind: PieceKind,
}

/// Como o pedaço é pintado.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PieceKind {
    /// Já aconteceu.
    Done,
    /// Veio do mês anterior.
    Before,
    /// Ainda falta: listrado.
    Waiting,
}

/// Faixa de ícones na escala de `top`, com `width` pontos de largura.
pub(super) fn icon_bar<'a>(
    pieces: Vec<Piece>,
    top: i64,
    width: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let share = |cents: i64| -> u16 {
        let share = cents.saturating_mul(1_000).checked_div(top).unwrap_or(0);
        u16::try_from(share).unwrap_or(1).max(1)
    };
    let mut line = Row::new().spacing(3.0);
    let mut used = 0;
    for piece in pieces.into_iter().filter(|piece| piece.cents > 0) {
        let share = share(piece.cents).max(12);
        used += share;
        let ink = match piece.kind {
            PieceKind::Before => theme.text_muted,
            PieceKind::Done | PieceKind::Waiting => piece.color.solid(theme),
        };
        let roomy = f32::from(share) * width / 1_000.0 >= 19.0;
        let icon = roomy.then(|| icon_svg(piece.icon, 15.0, ink));
        let icon = container(row![].push(icon)).center(Length::Fill);
        let body: View<'a> = if piece.kind == PieceKind::Waiting {
            stack![stripes(piece.color, theme), icon].into()
        } else {
            let paint = if piece.kind == PieceKind::Before {
                theme.panel
            } else {
                piece.color.chip(theme)
            };
            icon.style(move |_| filled(paint, RADIUS_CONTROL)).into()
        };
        let body = name_tip(body, piece.said, tooltip::Position::Bottom, theme);
        line = line.push(
            container(body)
                .width(Length::FillPortion(share))
                .height(Length::Fixed(BAR)),
        );
    }
    if used < 1_000 {
        line = line.push(Space::new().width(Length::FillPortion(1_000 - used)));
    }
    line.into()
}

/// Listras na cor do cartão por cima da cor clara: o que ainda não aconteceu.
struct Stripes {
    paint: Color,
    gap: Color,
}

fn stripes<'a>(color: CategoryColor, theme: EstudyTheme) -> View<'a> {
    Canvas::new(Stripes {
        paint: color.chip(theme),
        gap: theme.card,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

impl<Message> canvas::Program<Message> for Stripes {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        const STEP: f32 = 13.0;
        let mut frame = Frame::new(renderer, bounds.size());
        let base = Path::rounded_rectangle(Point::ORIGIN, bounds.size(), RADIUS_CONTROL.into());
        frame.fill(&base, self.paint);
        let (width, height) = (bounds.width, bounds.height);
        let mut x = -height;
        while x < width {
            // Cada listra para na borda; a ponta que passa cai sobre o cartão, da mesma cor.
            let (from, to) = (x.max(0.0), (x + height).min(width));
            let line = Path::line(
                Point::new(from, height - (from - x)),
                Point::new(to, height - (to - x)),
            );
            let stroke = Stroke::default().with_color(self.gap);
            frame.stroke(&line, stroke.with_width(STEP * 0.36));
            x += STEP;
        }
        vec![frame.into_geometry()]
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_picks_the_drawing_before_the_subject() {
        let icon = |title| icon_for(title, MoneyCategory::Food);
        assert_eq!(icon("Mercado"), Icon::ShoppingCart);
        assert_eq!(icon("Recarga do ônibus"), Icon::Bus);
        assert_eq!(icon("Bandejão, semana"), Icon::Utensils);
        // “luz” no meio de outra palavra não conta.
        assert_eq!(icon("Blusa"), Icon::Utensils);
    }
}
