//! Peças repetidas nas abas da Loja.

use estudy_domain::{CosmeticSlot, Rarity, ShopItem, ShopSet, find_item, find_set};
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_SM,
    FONT_SIZE_XS, INSET_BLOCK, Icon, Neckwear, PetLook, PetPlace, PetPose, RADIUS_CONTROL,
    RADIUS_PANEL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, view_clock, view_coin, view_pet,
};
use iced::gradient::Linear;
use iced::widget::{Column, Space, button, column, container, row, stack};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Radians, Shadow};

use super::piece::{Piece, piece_of};
use super::state::{ShopMessage, Standing};
use super::view::Preview;
use crate::shared::cards::{filled, tile_heading};
use crate::shared::theme_thumb::{Drawing, WallArt, thumb};

pub(super) type View<'a> = Element<'a, ShopMessage>;

/// Cartão com título, informação à direita e corpo.
pub(super) fn block<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    aside: Option<View<'a>>,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> container::Container<'a, ShopMessage> {
    let mut head = row![tile_heading(icon, category, title, None, theme)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    if let Some(aside) = aside {
        head = head.push(aside);
    }
    card(column![head, body.into()].spacing(SPACE_3), theme)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
}

pub(super) fn muted<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    shaped_text(
        content.into(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    )
    .into()
}

pub(super) fn strong<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    shaped_text(
        content.into(),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )
    .into()
}

/// Moeda e valor.
pub(super) fn coins<'a>(amount: i64, theme: EstudyTheme) -> View<'a> {
    row![
        view_coin(theme.fs(14.0)),
        shaped_text(
            amount.to_string(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .into()
}

/// Situação do item em uma linha: preço, `Seu` ou `Equipado`.
pub(super) fn standing_label<'a>(standing: Standing, theme: EstudyTheme) -> View<'a> {
    let with_icon = |icon: Icon, label: &'static str, ink: Color| {
        row![
            icon_svg(icon, 12.0, ink),
            shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS_MEDIUM, ink),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center)
        .into()
    };
    match standing {
        Standing::ForSale(price) => coins(price, theme),
        Standing::Worn => with_icon(Icon::CheckCircle2, "Equipado", theme.accent),
        Standing::Owned => with_icon(Icon::Check, "Seu", theme.text_muted),
        Standing::Closed => with_icon(Icon::Lock, "Fora de venda", theme.text_muted),
    }
}

/// Botão em pílula que ocupa a largura; sem mensagem, vira só um rótulo.
pub(super) fn wide_button<'a>(
    label: impl Into<String>,
    main: bool,
    message: Option<ShopMessage>,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = match (&message, main) {
        (None, _) => theme.text_muted,
        (Some(_), true) => theme.on_accent,
        (Some(_), false) => theme.text_primary,
    };
    let label = container(shaped_text(
        label.into(),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        ink,
    ))
    .center_x(Length::Fill);
    let Some(message) = message else {
        return container(label)
            .padding([SPACE_2, SPACE_4])
            .width(Length::Fill)
            .style(move |_| filled(theme.surface_soft, RADIUS_PILL))
            .into();
    };
    button(label)
        .on_press(message)
        .padding([SPACE_2, SPACE_4])
        .width(Length::Fill)
        .style(move |_, status| theme.pill_button_style(main, status))
        .into()
}

/// Raridade do item; conjunto e item antigo contam como comuns.
pub(super) fn rarity_of(key: &str) -> Rarity {
    find_item(key).map_or(Rarity::Common, |item| item.rarity)
}

/// Cor da raridade; os comuns não têm.
pub(super) const fn rarity_ink(rarity: Rarity, theme: EstudyTheme) -> Option<Color> {
    match rarity {
        Rarity::Common => None,
        Rarity::Rare => Some(CategoryColor::Slate.solid(theme)),
        Rarity::Legendary => Some(CategoryColor::Ochre.solid(theme)),
    }
}

/// `Rara` ou `Lendária`, na cor dela.
pub(super) fn rarity_label<'a>(key: &str, theme: EstudyTheme) -> Option<View<'a>> {
    let rarity = rarity_of(key);
    let ink = rarity_ink(rarity, theme)?;
    let name = shaped_text(
        rarity.label(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        ink,
    );
    Some(name.into())
}

/// Moldura de item: contorno no acento quando está escolhido ou em uso, e na cor da raridade em
/// repouso.
pub(super) fn item_frame(
    rarity: Rarity,
    active: bool,
    hovered: bool,
    theme: EstudyTheme,
) -> button::Style {
    button::Style {
        background: Some(
            if active {
                theme.card
            } else {
                theme.surface_soft
            }
            .into(),
        ),
        text_color: theme.text_primary,
        border: Border {
            color: if active || hovered {
                theme.accent
            } else {
                rarity_ink(rarity, theme).map_or(Color::TRANSPARENT, |ink| Color { a: 0.45, ..ink })
            },
            width: if active { 2.0 } else { 1.0 },
            radius: RADIUS_PANEL.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Cartão da vitrine: desenho, nome e preço; o clique mostra o item ao lado.
pub(super) fn item_card<'a>(
    key: &'static str,
    selected: bool,
    standing: Standing,
    height: f32,
    look: &Preview,
) -> View<'a> {
    let theme = look.theme;
    let mut foot = row![container(standing_label(standing, theme)).width(Length::Fill)]
        .align_y(Alignment::Center);
    if let Some(label) = rarity_label(key, theme) {
        foot = foot.push(label);
    }
    let body = column![
        portrait(key, height, look),
        column![strong(name_of(key), theme), foot]
            .spacing(2.0)
            .padding([0.0, SPACE_1]),
    ]
    .spacing(SPACE_2);
    button(body)
        .on_press(ShopMessage::Select(key))
        .padding(SPACE_2)
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            item_frame(rarity_of(key), selected, hovered, theme)
        })
        .into()
}

/// Cartões em linhas de mesma largura.
pub(super) fn grid(cards: Vec<View<'_>>, columns: usize) -> Column<'_, ShopMessage> {
    let mut lines = column![].spacing(SPACE_2);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut line = row![].spacing(SPACE_2);
        for _ in 0..columns.max(1) {
            line = line.push(
                cards
                    .next()
                    .unwrap_or_else(|| Space::new().width(Length::Fill).into()),
            );
        }
        lines = lines.push(line);
    }
    lines
}

/// Nome do item ou do conjunto.
pub(crate) fn name_of(key: &str) -> &'static str {
    find_item(key)
        .map(|item: &ShopItem| item.name)
        .or_else(|| find_set(key).map(|set: &ShopSet| set.name))
        .unwrap_or("Item antigo")
}

/// Desenho do item na altura dada.
pub(super) fn portrait<'a>(key: &str, height: f32, look: &Preview) -> View<'a> {
    let theme = look.theme;
    if let Some(set) = find_set(key) {
        return set_portrait(set, height, theme);
    }
    let rarity = rarity_of(key);
    let Some(piece) = piece_of(key) else {
        let unknown = icon_svg(Icon::PawPrint, height * 0.5, theme.text_muted);
        return on_paper(unknown, rarity, height, theme);
    };
    match piece {
        Piece::Theme(preset) => thumb(
            Drawing::Window,
            height,
            EstudyTheme::resolve(preset, theme.mode),
        ),
        Piece::Wall(wall) => {
            let own = theme.preset.scene().map_or(WallArt::Hills, WallArt::Scene);
            thumb(Drawing::Wall(wall.unwrap_or(own)), height, theme)
        }
        Piece::Clock(face) => on_paper(
            thumb(Drawing::Clock(face), height * 0.76, theme),
            rarity,
            height,
            theme,
        ),
        Piece::Shelf(wood) => on_paper(
            thumb(Drawing::Shelf(wood), height, theme),
            rarity,
            height,
            theme,
        ),
        Piece::Pet(coat) => {
            let look = PetLook {
                coat,
                ..still(theme)
            };
            on_paper(
                view_pet(look, PetPose::Sit, height * 0.9),
                rarity,
                height,
                theme,
            )
        }
        Piece::Neck(neck) => {
            let look = PetLook {
                neck,
                glasses: false,
                ..still(theme)
            };
            on_paper(
                view_pet(look, PetPose::Sit, height * 0.9),
                rarity,
                height,
                theme,
            )
        }
        Piece::Glasses | Piece::Wreath => {
            let look = PetLook {
                neck: Neckwear::Bare,
                glasses: piece == Piece::Glasses,
                wreath: piece == Piece::Wreath,
                ..still(theme)
            };
            on_paper(
                view_pet(look, PetPose::Sit, height * 0.9),
                rarity,
                height,
                theme,
            )
        }
    }
}

/// Muitos pets se mexendo ao mesmo tempo distraem: na loja, eles ficam parados.
const fn still(theme: EstudyTheme) -> PetLook {
    PetLook {
        still: true,
        ..theme.companion.look
    }
}

/// Fundo do desenho: liso nos comuns, tingido nos raros e com luz de fim de tarde nos lendários.
fn paper(rarity: Rarity, theme: EstudyTheme) -> Background {
    match rarity {
        Rarity::Common => theme.card.into(),
        Rarity::Rare => CategoryColor::Slate.chip(theme).into(),
        Rarity::Legendary => Linear::new(Radians(2.6))
            .add_stop(0.0, CategoryColor::Ochre.chip(theme))
            .add_stop(1.0, CategoryColor::Lavender.chip(theme))
            .into(),
    }
}

fn on_paper(art: View<'_>, rarity: Rarity, height: f32, theme: EstudyTheme) -> View<'_> {
    container(art)
        .center_x(Length::Fill)
        .center_y(Length::Fixed(height))
        .clip(true)
        .style(move |_| container::Style {
            background: Some(paper(rarity, theme)),
            ..filled(theme.card, RADIUS_CONTROL)
        })
        .into()
}

/// Fundo, mostrador e pet do conjunto, nas cores do tema dele.
fn set_portrait(set: &ShopSet, height: f32, theme: EstudyTheme) -> View<'static> {
    let mut look = theme;
    // Sem fundo ou relógio no conjunto, valem os do tema dele.
    let mut wall = None;
    let mut face = None;
    let mut pet = still(theme);
    for piece in set.items.iter().filter_map(|key| piece_of(key)) {
        match piece {
            Piece::Theme(preset) => look = EstudyTheme::resolve(preset, theme.mode),
            Piece::Wall(Some(art)) => wall = Some(art),
            Piece::Clock(clock) => face = Some(clock),
            Piece::Pet(coat) => pet.coat = coat,
            Piece::Neck(neck) => pet.neck = neck,
            _ => {}
        }
    }
    let own = look.preset.scene().map_or(WallArt::Hills, WallArt::Scene);
    let (wall, face) = (wall.unwrap_or(own), face.unwrap_or(look.preset.clock()));
    let pet = container(view_pet(pet, PetPose::Sit, height * 0.62))
        .align_bottom(Length::Fixed(height))
        .padding(Padding::ZERO.left(height * 0.06));
    stack![
        thumb(Drawing::Wall(wall), height, look),
        thumb(Drawing::Dial(face), height, look),
        pet
    ]
    .height(Length::Fixed(height))
    .into()
}

/// A Início em miniatura com aquele visual, e o pet na borda da faixa.
pub(super) fn window_preview<'a>(look: &Preview, width: f32) -> View<'a> {
    let theme = look.theme;
    let height = (width * 0.56).round();
    let drawing = thumb(Drawing::Look(look.wall, theme.clock), height, theme);
    let Some(pet) = theme.companion.at(PetPlace::Home) else {
        return drawing;
    };
    let side = width * 0.11;
    let pose = PetPose::Ledge;
    let top = (height * 0.36 - pose.above_ledge(side)).max(0.0);
    let pet = container(view_pet(PetLook { still: true, ..pet }, pose, side))
        .padding(Padding::ZERO.left(width * 0.72).top(top));
    stack![drawing, pet]
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .into()
}

/// Prévia do item escolhido. A peça sozinha aparece grande; tema e conjunto, na janela inteira.
pub(super) fn stage<'a>(key: &str, look: &Preview, width: f32) -> View<'a> {
    let theme = look.theme;
    let height = (width * 0.56).round();
    let framed = |art: View<'a>| {
        container(art)
            .center(Length::Fill)
            .width(Length::Fixed(width))
            .height(Length::Fixed(height))
            .clip(true)
            .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
            .into()
    };
    match piece_of(key) {
        None | Some(Piece::Theme(_)) => window_preview(look, width),
        Some(Piece::Wall(_)) => thumb(Drawing::Wall(look.wall), height, theme),
        Some(Piece::Clock(face)) => {
            framed(view_clock(face, (0.4, theme.vivid()), height * 0.9, theme))
        }
        Some(Piece::Shelf(wood)) => framed(thumb(Drawing::Shelf(wood), height * 0.8, theme)),
        Some(Piece::Pet(_) | Piece::Neck(_) | Piece::Glasses | Piece::Wreath) => {
            let pet = view_pet(theme.companion.look, PetPose::Sit, height * 0.8);
            let floor = container(pet)
                .center_x(Length::Fixed(width))
                .align_bottom(Length::Fixed(height))
                .padding(Padding::ZERO.bottom(SPACE_2));
            stack![thumb(Drawing::Wall(look.wall), height, theme), floor]
                .width(Length::Fixed(width))
                .height(Length::Fixed(height))
                .into()
        }
    }
}

/// Nome da prateleira e a explicação dela.
pub(super) const fn slot_label(slot: CosmeticSlot) -> (&'static str, &'static str) {
    match slot {
        CosmeticSlot::Theme => ("Temas", "cores e formas do app inteiro"),
        CosmeticSlot::Banner => ("Fundos", "faixa da Início"),
        CosmeticSlot::Clock => ("Relógios", "Início e Foco"),
        CosmeticSlot::Pet => ("Pets", "quem te acompanha"),
        CosmeticSlot::Accessory => ("Acessórios", "o que o pet usa"),
        CosmeticSlot::Shelf => ("Tábuas", "prateleiras da Leitura"),
    }
}
