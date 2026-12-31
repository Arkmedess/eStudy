//! Aba `Vitrine`: prateleiras à esquerda, o item escolhido e o check-in à direita.

use std::cmp::Reverse;

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{
    CATALOG, CHECKIN_COINS, CheckinStatus, CosmeticSlot, SETS, ShopItem, checkin_days,
    checkin_status, checkins_in_month, find_item, find_set,
};
use estudy_ui_kit::widgets::{card, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_MD, FONT_SIZE_SM,
    INSET_BLOCK, Icon, PetPlace, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};
use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Border, Length};

use super::parts::{
    View, block, grid, item_card, muted, name_of, rarity_label, rarity_of, slot_label, stage,
    standing_label, wide_button,
};
use super::state::{Aisle, ShopMessage, Standing};
use super::view::{ShopProps, can_take_off};
use crate::shared::cards::filled;
use crate::shared::month_name_pt;
use crate::shared::page::{fitted_scroll, thin_scroll};

const AISLES: [(Aisle, &str); 8] = [
    (Aisle::All, "Tudo"),
    (Aisle::Sets, "Conjuntos"),
    (Aisle::Slot(CosmeticSlot::Theme), "Temas"),
    (Aisle::Slot(CosmeticSlot::Banner), "Fundos"),
    (Aisle::Slot(CosmeticSlot::Clock), "Relógios"),
    (Aisle::Slot(CosmeticSlot::Pet), "Pets"),
    (Aisle::Slot(CosmeticSlot::Accessory), "Acessórios"),
    (Aisle::Slot(CosmeticSlot::Shelf), "Tábuas"),
];
/// O que `Tudo` mostra, na ordem: primeiro o que se troca por moedas.
const OVERVIEW: [Aisle; 7] = [
    Aisle::Sets,
    Aisle::Slot(CosmeticSlot::Theme),
    Aisle::Slot(CosmeticSlot::Pet),
    Aisle::Slot(CosmeticSlot::Shelf),
    Aisle::Slot(CosmeticSlot::Clock),
    Aisle::Slot(CosmeticSlot::Banner),
    Aisle::Slot(CosmeticSlot::Accessory),
];

pub(super) fn view<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let side = if props.roomy() { 590.0 } else { 392.0 };
    let detail = detail_card(props, f32::min(side, props.area.width - 64.0), theme);
    if !props.columns() {
        return thin_scroll(
            column![
                detail,
                checkin_card(props, theme),
                shelves(props, theme).width(Length::Fill)
            ]
            .spacing(SPACE_3),
            theme,
        );
    }
    row![
        // O cartão acompanha as prateleiras e só rola quando elas não cabem.
        container(shelves(props, theme)).height(Length::Fill),
        container(thin_scroll(
            column![detail, checkin_card(props, theme)].spacing(SPACE_3),
            theme
        ))
        .width(Length::Fixed(side + INSET_BLOCK * 2.0 + SPACE_3)),
    ]
    .spacing(SPACE_3)
    .into()
}

fn shelves<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> container::Container<'a, ShopMessage> {
    let mut chips = row![].spacing(SPACE_4);
    for (aisle, label) in AISLES {
        chips = chips.push(aisle_tab(label, aisle, props.state.aisle == aisle, theme));
    }
    let art = if props.roomy() { 116.0 } else { 76.0 };
    let mut rows = column![].spacing(SPACE_5);
    if props.state.aisle == Aisle::All {
        for aisle in OVERVIEW {
            rows = rows.push(shelf(props, aisle, art, theme));
        }
    } else {
        rows = rows.push(shelf(props, props.state.aisle, art, theme));
    }
    let chips = chips.wrap().vertical_spacing(SPACE_1);
    let body: View<'a> = if props.columns() {
        fitted_scroll(rows, theme)
    } else {
        rows.into()
    };
    card(column![chips, body].spacing(SPACE_3), theme)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
}

/// Uma prateleira, com o que está à venda na frente.
fn shelf<'a>(props: &ShopProps<'a>, aisle: Aisle, art: f32, theme: EstudyTheme) -> View<'a> {
    let (title, note) = match aisle {
        Aisle::Slot(slot) => slot_label(slot),
        _ => ("Conjuntos", "peças que combinam, com desconto no que falta"),
    };
    let columns = match (aisle, props.roomy()) {
        (Aisle::Slot(_), true) => 6,
        (Aisle::Sets, false) => 4,
        _ => 5,
    };
    let mut keys = keys_of(aisle);
    let standing = |key: &str| props.state.standing(key, &props.worn);
    // O que falta conquistar vem antes, e o mais raro abre a prateleira.
    keys.sort_by_key(|key| {
        let owned = !matches!(standing(key), Standing::ForSale(_));
        (owned, Reverse(rarity_of(key)))
    });
    let cards = keys
        .into_iter()
        .map(|key| {
            let chosen = props.state.selected == key;
            item_card(key, chosen, standing(key), art, &props.mine)
        })
        .collect();
    column![
        row![
            shaped_text(
                title,
                theme.heading_size(FONT_SIZE_MD),
                theme.heading_font(),
                theme.text_primary,
            ),
            muted(note, theme),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center),
        grid(cards, columns),
    ]
    .spacing(SPACE_2)
    .into()
}

/// Nome da prateleira; só a aberta leva cor e um traço embaixo.
fn aisle_tab<'a>(label: &'static str, aisle: Aisle, active: bool, theme: EstudyTheme) -> View<'a> {
    let (ink, font) = if active {
        (theme.text_primary, FONT_SANS_SEMIBOLD)
    } else {
        (theme.text_muted, FONT_SANS_MEDIUM)
    };
    let mark = container(Space::new().width(Length::Fill).height(Length::Fixed(2.0)))
        .style(move |_| filled(if active { theme.accent } else { theme.card }, 1.0));
    let name = shaped_text(label, theme.fs(FONT_SIZE_SM), font, ink);
    button(column![name, mark].spacing(SPACE_1).width(Length::Shrink))
        .padding([SPACE_1, 0.0])
        .on_press(ShopMessage::OpenAisle(aisle))
        .style(move |_, status| button::Style {
            text_color: if matches!(status, button::Status::Hovered) {
                theme.text_primary
            } else {
                ink
            },
            ..button::Style::default()
        })
        .into()
}

fn keys_of(aisle: Aisle) -> Vec<&'static str> {
    match aisle {
        Aisle::Slot(slot) => CATALOG
            .iter()
            .filter(|item| item.slot == slot)
            .map(|item| item.key)
            .collect(),
        _ => SETS.iter().map(|set| set.key).collect(),
    }
}

/// O item escolhido: prévia, o que traz e o que dá para fazer com ele.
fn detail_card<'a>(props: &ShopProps<'a>, width: f32, theme: EstudyTheme) -> View<'a> {
    let key = props.state.selected;
    let standing = props.state.standing(key, &props.worn);
    let note = match (find_set(key), find_item(key)) {
        (Some(set), _) => format!("{}.", set.note),
        _ if hides_pet(props, key) => {
            "Seu pet está escondido na Início. Mostre em Ajustes › Pet.".to_string()
        }
        (_, Some(item)) => match charm(key) {
            Some(charm) => format!("{charm} {}.", purpose(item.slot)),
            None => format!("{}.", purpose(item.slot)),
        },
        _ => String::new(),
    };
    let mut body = column![
        container(stage(key, &props.tried, width)).center_x(Length::Fill),
        muted(note, theme)
    ]
    .spacing(SPACE_3)
    .width(Length::Fill);
    body = body.push(actions(props, key, standing, theme));
    if let Standing::ForSale(price) = standing
        && let Some(line) = price_note(props, key, price)
    {
        body = body.push(muted(line, theme));
    }
    let emblem = (Icon::Star, CategoryColor::Coral, name_of(key));
    let mut aside = row![].spacing(SPACE_3).align_y(Alignment::Center);
    if let Some(label) = rarity_label(key, theme) {
        aside = aside.push(label);
    }
    let aside = aside.push(standing_label(standing, theme));
    block(emblem, Some(aside.into()), body, theme).into()
}

/// O que só aquela peça faz.
fn charm(key: &str) -> Option<&'static str> {
    Some(match key {
        "pinguim" => "Bate as asas e anda gingando.",
        "panda" => "Mastiga um broto de bambu.",
        "calopsita" => "Levanta o topete e canta.",
        "leao" => "Sacode a juba.",
        "axolote" => "As guelras acendem e soltam bolhas.",
        "cometa" => "Flutua na lua, e às vezes passa uma estrela cadente.",
        "nebula" => "Três olhos e um planeta que gira em volta.",
        "tema_aquario" => "Cartões de vidro, relógio de bolhas e um recife vivo na Início.",
        "tema_navegacao" => "Papel antigo, títulos a tinta e um navio que segue a rota.",
        "tema_fliperama" => "Caixas de néon, letra de máquina e um robô que pula.",
        "fundo_aurora" => "Três cortinas de luz ondulam e respiram sobre o lago.",
        "fundo_recife" => "Os peixes nadam e as bolhas sobem.",
        "fundo_carta" => "O navio vai e volta pela rota, e a rosa dos ventos balança.",
        "fundo_fliperama" => "O robô pula e as moedas quicam.",
        "relogio_velas" => "Uma chama acende a cada parte do bloco.",
        "relogio_vinil" => "O disco gira e a agulha caminha para o centro.",
        "relogio_luas" => "Uma lua acende por vez, da nova à cheia.",
        "relogio_bolhas" => "Cada bolha se enche na sua vez.",
        "relogio_ventos" => "A agulha aponta quanto já andou.",
        "relogio_ficha" => "Os pontos acendem e um brilho atravessa a moeda.",
        "relogio_trem" => "O trenzinho dá a volta soltando fumaça.",
        "relogio_carpas" => "As carpas nadam em roda no lago.",
        "relogio_ampulheta" => "A areia escorre até o bloco acabar.",
        "relogio_eclipse" => "A coroa do sol respira e o anel de diamante pisca.",
        "acessorio_coroa" => "Os vaga-lumes acendem um depois do outro.",
        _ => return None,
    })
}

/// Onde a peça aparece no app.
const fn purpose(slot: CosmeticSlot) -> &'static str {
    match slot {
        CosmeticSlot::Theme => "Muda as cores e as formas do app inteiro",
        CosmeticSlot::Banner => "A paisagem do topo da Início",
        CosmeticSlot::Clock => "O relógio da Início e do Foco",
        CosmeticSlot::Pet => "Fica na Início, no Foco, na Leitura e no Jardim",
        CosmeticSlot::Accessory => "Seu pet usa em todas as telas",
        CosmeticSlot::Shelf => "A madeira da estante da Leitura",
    }
}

/// Se o item é do pet e ele não aparece na Início.
fn hides_pet(props: &ShopProps<'_>, key: &str) -> bool {
    let on_pet = |item: &ShopItem| matches!(item.slot, CosmeticSlot::Pet | CosmeticSlot::Accessory);
    find_item(key).is_some_and(on_pet) && props.tried.theme.companion.at(PetPlace::Home).is_none()
}

fn actions<'a>(
    props: &ShopProps<'a>,
    key: &'static str,
    standing: Standing,
    theme: EstudyTheme,
) -> View<'a> {
    let try_on = || wide_button("Provar no app", false, Some(ShopMessage::Try(key)), theme);
    let main = match standing {
        Standing::Closed => return wide_button("Fora de venda", false, None, theme),
        Standing::Worn if can_take_off(key) => {
            return wide_button("Tirar", false, Some(ShopMessage::Equip(key)), theme);
        }
        Standing::Worn => return wide_button("Equipado", false, None, theme),
        Standing::Owned => wide_button("Equipar", true, Some(ShopMessage::Equip(key)), theme),
        Standing::ForSale(price) => {
            if props.state.confirming == Some(key) {
                return row![
                    wide_button(
                        format!("Confirmar · {price}"),
                        true,
                        Some(ShopMessage::ConfirmBuy),
                        theme
                    ),
                    wide_button("Cancelar", false, Some(ShopMessage::CancelBuy), theme),
                ]
                .spacing(SPACE_2)
                .into();
            }
            buy_button(props, key, price, theme)
        }
    };
    row![main, try_on()].spacing(SPACE_2).into()
}

/// Comprar, ou o motivo de ainda não dar.
pub(super) fn buy_button<'a>(
    props: &ShopProps<'a>,
    key: &'static str,
    price: i64,
    theme: EstudyTheme,
) -> View<'a> {
    let balance = props.state.balance().unwrap_or(0);
    if !props.state.usable() {
        return wide_button("Compras paradas", false, None, theme);
    }
    if balance < price {
        let missing = price - balance;
        return wide_button(format!("Faltam {missing}"), false, None, theme);
    }
    let ask = Some(ShopMessage::AskBuy(key));
    wide_button(format!("Comprar · {price}"), true, ask, theme)
}

/// `Separado sairia por 80. Sobram 20 moedas.`
fn price_note(props: &ShopProps<'_>, key: &str, price: i64) -> Option<String> {
    let balance = props.state.balance().filter(|_| props.state.usable())?;
    let separate = props.state.separate_price(key);
    let saving = if separate > price {
        format!("Separado sairia por {separate}. ")
    } else {
        String::new()
    };
    if balance >= price {
        return Some(format!("{saving}Sobram {} moedas.", balance - price));
    }
    let wait = match props.state.days_to_earn(price - balance, props.today) {
        Some(1) => " No seu ritmo, cerca de 1 dia.".to_string(),
        Some(days) => format!(" No seu ritmo, cerca de {days} dias."),
        None => String::new(),
    };
    Some(format!("{saving}Você tem {balance}.{wait}"))
}

fn checkin_card<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let today = props.today;
    let done = checkin_days(props.state.entries());
    let mut week = row![].spacing(SPACE_1);
    for back in (0..7).rev() {
        let day = today - Days::new(back);
        week = week.push(stamp(day, done.contains(&day), day == today, theme));
    }
    let count = checkins_in_month(&done, today);
    let unit = if count == 1 { "dia" } else { "dias" };
    let aside = muted(
        format!("{count} {unit} em {}", month_name_pt(today.month())),
        theme,
    );
    block(
        (Icon::Calendar, CategoryColor::Sage, "Check-in"),
        Some(aside),
        column![week, muted(checkin_note(props), theme)].spacing(SPACE_2),
        theme,
    )
    .into()
}

/// O que o check-in rende agora, sem cobrança por dia perdido.
pub(super) fn checkin_note(props: &ShopProps<'_>) -> String {
    let state = props.state;
    if !state.usable() {
        return "O check-in volta quando a carteira conferir.".to_string();
    }
    let first = match checkin_status(state.entries(), props.today) {
        CheckinStatus::Open => format!("Hoje vale +{CHECKIN_COINS}."),
        CheckinStatus::Done => "O de hoje já está feito.".to_string(),
        CheckinStatus::ClockBehind(last) => {
            return format!(
                "O relógio do computador está antes do último registro ({}). O check-in volta nesse dia.",
                last.format("%d/%m")
            );
        }
    };
    let next = state.bonuses(props.today).into_iter().find(|b| !b.paid);
    let bonus = next.map_or_else(String::new, |bonus| {
        format!(" No {}º dia do mês, +{}.", bonus.needed, bonus.coins)
    });
    format!("{first}{bonus} Faltar não apaga nada.")
}

const WEEKDAYS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];

fn stamp<'a>(day: NaiveDate, done: bool, today: bool, theme: EstudyTheme) -> View<'a> {
    let mark: View<'a> = if done {
        icon_svg(Icon::PawPrint, 18.0, theme.accent)
    } else {
        muted("·", theme)
    };
    let name = WEEKDAYS[day.weekday().num_days_from_monday() as usize];
    let paint = if today {
        theme.card
    } else {
        theme.surface_soft
    };
    container(
        column![
            container(mark).center_y(Length::Fixed(20.0)),
            muted(name, theme)
        ]
        .align_x(Alignment::Center),
    )
    .center_x(Length::Fill)
    .padding([SPACE_2, 0.0])
    .style(move |_| container::Style {
        border: Border {
            color: if today { theme.accent } else { paint },
            width: if today { 2.0 } else { 0.0 },
            radius: RADIUS_CONTROL.into(),
        },
        ..filled(paint, RADIUS_CONTROL)
    })
    .into()
}
