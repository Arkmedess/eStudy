//! Aba `Inventário`: o que é da pessoa e o que está em uso.

use estudy_domain::{CATALOG, CosmeticSlot, find_item};
use estudy_ui_kit::widgets::{card, hairline_divider, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_MD, INSET_BLOCK, Icon, SPACE_1,
    SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row};
use iced::{Alignment, Length};

use super::parts::{
    View, block, grid, item_frame, muted, portrait, rarity_of, slot_label, standing_label, strong,
    wide_button, window_preview,
};
use super::state::{Aisle, ShopMessage, Standing};
use super::view::{ShopProps, can_take_off};
use crate::shared::page::thin_scroll;

const SLOTS: [CosmeticSlot; 6] = [
    CosmeticSlot::Theme,
    CosmeticSlot::Banner,
    CosmeticSlot::Clock,
    CosmeticSlot::Pet,
    CosmeticSlot::Accessory,
    CosmeticSlot::Shelf,
];

pub(super) fn view<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let side = if props.roomy() { 434.0 } else { 304.0 };
    let mut groups = column![].spacing(SPACE_3);
    for slot in SLOTS {
        groups = groups.push(group(props, slot, theme));
    }
    let old = props.state.unknown_items();
    if !old.is_empty() {
        let line = format!("Também são suas, de versões antigas: {}.", old.join(", "));
        groups = groups.push(muted(line, theme));
    }
    let aside = column![
        worn_card(props, theme),
        block(
            (Icon::Eye, CategoryColor::Coral, "Como está"),
            None,
            window_preview(&props.mine, f32::min(side, props.area.width - 64.0)),
            theme,
        ),
    ]
    .spacing(SPACE_3);
    if !props.columns() {
        let owned = card(groups, theme).padding(INSET_BLOCK).width(Length::Fill);
        return thin_scroll(column![aside, owned].spacing(SPACE_3), theme);
    }
    row![
        card(thin_scroll(groups, theme), theme)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .height(Length::Fill),
        container(thin_scroll(aside, theme))
            .width(Length::Fixed(side + INSET_BLOCK * 2.0 + SPACE_3)),
    ]
    .spacing(SPACE_3)
    .into()
}

fn group<'a>(props: &ShopProps<'a>, slot: CosmeticSlot, theme: EstudyTheme) -> View<'a> {
    let (columns, art) = match (props.columns(), props.roomy()) {
        (true, true) => (8, 78.0),
        (true, false) => (6, 60.0),
        _ => (4, 60.0),
    };
    let owned = CATALOG.iter().filter(|item| item.slot == slot);
    let cards = owned
        .filter_map(|item| {
            let standing = props.state.standing(item.key, &props.worn);
            matches!(standing, Standing::Worn | Standing::Owned)
                .then(|| owned_card(props, item.key, standing, art, theme))
        })
        .collect();
    column![
        shaped_text(
            slot_label(slot).0,
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        grid(cards, columns),
    ]
    .spacing(SPACE_2)
    .into()
}

/// O clique equipa; no acessório em uso, tira.
fn owned_card<'a>(
    props: &ShopProps<'a>,
    key: &'static str,
    standing: Standing,
    art: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let worn = standing == Standing::Worn;
    let name = find_item(key).map_or(key, |item| item.name);
    let action = match (worn, can_take_off(key)) {
        (true, true) => muted("Em uso · tirar", theme),
        (true, false) => standing_label(standing, theme),
        (false, _) => muted("Equipar", theme),
    };
    let body = column![
        portrait(key, art, &props.mine),
        column![strong(name, theme), action]
            .spacing(2.0)
            .padding([0.0, SPACE_1]),
    ]
    .spacing(SPACE_2);
    let press = (!worn || can_take_off(key)).then_some(ShopMessage::Equip(key));
    button(body)
        .on_press_maybe(press)
        .padding(SPACE_2)
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            item_frame(rarity_of(key), worn, hovered, theme)
        })
        .into()
}

fn worn_card<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let mut lines = column![].spacing(SPACE_1);
    for (index, slot) in SLOTS.into_iter().enumerate() {
        if index > 0 {
            lines = lines.push(hairline_divider(theme));
        }
        let names: Vec<&str> = CATALOG
            .iter()
            .filter(|item| item.slot == slot && props.worn.contains(item.key))
            .map(|item| item.name)
            .collect();
        let value = if names.is_empty() {
            "Nada".to_string()
        } else {
            names.join(" e ")
        };
        let change = button(muted("trocar ›", theme))
            .on_press(ShopMessage::OpenAisle(Aisle::Slot(slot)))
            .padding([SPACE_1, SPACE_2])
            .style(move |_, status| theme.subtle_button_style(status));
        lines = lines.push(
            row![
                container(muted(slot_label(slot).0, theme)).width(Length::Fixed(88.0)),
                container(strong(value, theme)).width(Length::Fill),
                change,
            ]
            .align_y(Alignment::Center),
        );
    }
    let save = wide_button(
        "Ver conjuntos",
        false,
        Some(ShopMessage::OpenAisle(Aisle::Sets)),
        theme,
    );
    block(
        (Icon::Check, CategoryColor::Sage, "Equipado agora"),
        None,
        column![lines, save].spacing(SPACE_3),
        theme,
    )
    .into()
}
