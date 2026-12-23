//! Moldura da Loja, os avisos da carteira e a faixa de quem está provando.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use estudy_domain::{CHECKIN_COINS, CheckinStatus, CosmeticSlot, checkin_status, find_item};
use estudy_ui_kit::widgets::{card, segmented_switch, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_LG, INSET_BLOCK, Icon,
    RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, action_button, view_coin,
};
use iced::widget::{Space, column, container, opaque, row};
use iced::{Alignment, Element, Length, Padding, Size};

use super::parts::{View, muted, name_of, strong};
use super::state::{ShopMessage, ShopState, ShopTab, Standing, WalletView};
use super::{inventory, ledger, showcase};
use crate::shared::hover::icon_tile;
use crate::shared::page::{main_action, page_frame, page_title};
use crate::shared::theme_thumb::WallArt;

const TABS: [(ShopTab, &str); 3] = [
    (ShopTab::Showcase, "Vitrine"),
    (ShopTab::Inventory, "Inventário"),
    (ShopTab::Ledger, "Extrato e check-in"),
];
const SHORT_TABS: [(ShopTab, &str); 3] = [TABS[0], TABS[1], (ShopTab::Ledger, "Extrato")];
/// A partir daqui as colunas ficam lado a lado.
const COLUMNS_FROM: f32 = 1100.0;
/// Barra da janela, cabeçalho e margens.
const CHROME: f32 = 122.0;
/// Aviso da carteira travada e o respiro dele.
const LOCKED_NOTICE: f32 = 104.0;
/// Abaixo disto o cabeçalho usa rótulos curtos.
const FULL_LABELS_FROM: f32 = 820.0;

/// Um visual completo para desenhar em miniatura.
#[derive(Debug, Clone, Copy)]
pub struct Preview {
    /// Tema já com mostrador, tábua e pet.
    pub theme: EstudyTheme,
    /// Fundo da Início.
    pub wall: WallArt,
}

/// O que a Loja mostra, montado pelo app.
pub struct ShopProps<'a> {
    /// Estado próprio.
    pub state: &'a ShopState,
    /// Hoje.
    pub today: NaiveDate,
    /// Itens em uso.
    pub worn: BTreeSet<&'static str>,
    /// O visual da pessoa.
    pub mine: Preview,
    /// O visual dela com o item escolhido.
    pub tried: Preview,
    /// Espaço da tela.
    pub area: Size,
}

impl ShopProps<'_> {
    pub(super) fn columns(&self) -> bool {
        self.area.width >= COLUMNS_FROM
    }

    /// Monitor amplo: miniaturas maiores.
    pub(super) fn roomy(&self) -> bool {
        self.area.width >= 1600.0 && self.area.height >= 900.0
    }

    pub(super) fn body_height(&self) -> f32 {
        let locked = matches!(self.state.wallet(), WalletView::Ready(book) if book.locked);
        self.area.height - CHROME - if locked { LOCKED_NOTICE } else { 0.0 }
    }
}

/// Só acessórios podem ser tirados; o resto se troca por outro.
pub(super) fn can_take_off(key: &str) -> bool {
    find_item(key).is_some_and(|item| item.slot == CosmeticSlot::Accessory)
}

/// Tela da Loja.
#[must_use]
pub fn view_shop<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> Element<'a, ShopMessage> {
    let state = props.state;
    let tabs = if props.area.width < FULL_LABELS_FROM {
        &SHORT_TABS
    } else {
        &TABS
    };
    let header = page_title(Icon::ShoppingBag, CategoryColor::Slate, "Loja", theme)
        .push(segmented_switch(
            tabs,
            state.tab,
            ShopMessage::SetTab,
            theme,
        ))
        .push(Space::new().width(Length::Fill));
    let header = match checkin_button(props, theme) {
        Some(button) => header.push(button),
        None => header,
    };
    let header = match state.balance() {
        Some(balance) => header.push(balance_pill(balance, theme)),
        None => header,
    };
    let body = match state.wallet() {
        WalletView::Loading => notice(
            (Icon::Clock, "Lendo a carteira…"),
            "Só um instante.",
            None,
            theme,
        ),
        WalletView::Failed(problem) => notice(
            (Icon::AlertTriangle, "Não consegui ler a carteira"),
            problem,
            Some(("Tentar de novo", ShopMessage::Retry)),
            theme,
        ),
        WalletView::Ready(book) => {
            let tab = match state.tab {
                ShopTab::Showcase => showcase::view(props, theme),
                ShopTab::Inventory => inventory::view(props, theme),
                ShopTab::Ledger => ledger::view(props, theme),
            };
            if book.locked {
                column![
                    with_gutter(locked_notice(theme)),
                    container(tab).height(Length::Fill)
                ]
                .spacing(SPACE_3)
                .into()
            } else {
                tab
            }
        }
    };
    page_frame(with_gutter(header.into()), body)
}

/// Alinha a borda direita com os cartões, que guardam lugar para a barra de rolagem.
fn with_gutter(content: View<'_>) -> View<'_> {
    container(content)
        .padding(Padding::ZERO.right(SPACE_3))
        .into()
}

fn checkin_button<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> Option<View<'a>> {
    if !props.state.usable() {
        return None;
    }
    Some(match checkin_status(props.state.entries(), props.today) {
        CheckinStatus::Open => main_action(
            Icon::PawPrint,
            if props.area.width >= FULL_LABELS_FROM {
                format!("Fazer check-in · +{CHECKIN_COINS}")
            } else {
                format!("+{CHECKIN_COINS}")
            },
            ShopMessage::CheckIn,
            theme,
        ),
        CheckinStatus::Done => action_button(
            "Check-in de hoje feito",
            Some(Icon::Check),
            ActionKind::Quiet,
            ShopMessage::SetTab(ShopTab::Ledger),
            theme,
        ),
        CheckinStatus::ClockBehind(_) => action_button(
            "Relógio atrasado",
            Some(Icon::Clock),
            ActionKind::Quiet,
            ShopMessage::SetTab(ShopTab::Ledger),
            theme,
        ),
    })
}

fn balance_pill<'a>(balance: i64, theme: EstudyTheme) -> View<'a> {
    container(
        row![
            view_coin(theme.fs(19.0)),
            shaped_text(
                balance.to_string(),
                theme.fs(FONT_SIZE_LG),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .padding([SPACE_1, SPACE_4])
    .style(move |_| {
        let mut style = theme.card_style();
        style.border.radius = RADIUS_PILL.into();
        style
    })
    .into()
}

/// A carteira não confere: explica o que parou, o que continua e o que fazer.
fn locked_notice<'a>(theme: EstudyTheme) -> View<'a> {
    let text = column![
        strong("A carteira não confere, então ganhos e compras estão parados", theme),
        muted(
            "Algum lançamento foi mudado ou removido fora do app. Nada foi apagado: seus estudos, blocos de foco e peças continuam aqui. Para voltar a usar as moedas, restaure uma cópia feita antes disso.",
            theme
        ),
    ]
    .spacing(SPACE_1)
    .width(Length::Fill);
    card(
        row![
            icon_tile(Icon::Lock, CategoryColor::Terracotta, 34.0, theme),
            text,
            action_button(
                "Ver cópias",
                None,
                ActionKind::Primary,
                ShopMessage::OpenCopies,
                theme
            ),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center),
        theme,
    )
    .padding(INSET_BLOCK)
    .width(Length::Fill)
    .into()
}

/// Estado sem conteúdo no meio da tela.
fn notice<'a>(
    (icon, title): (Icon, &'static str),
    detail: &str,
    action: Option<(&'static str, ShopMessage)>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut body = column![
        icon_tile(icon, CategoryColor::Slate, 44.0, theme),
        strong(title, theme),
        muted(detail, theme),
    ]
    .spacing(SPACE_3)
    .align_x(Alignment::Center);
    if let Some((label, message)) = action {
        body = body.push(action_button(
            label,
            None,
            ActionKind::Primary,
            message,
            theme,
        ));
    }
    container(card(body, theme).max_width(520.0))
        .center(Length::Fill)
        .into()
}

/// Faixa que acompanha a pessoa pelo app enquanto ela prova um item.
#[must_use]
pub(crate) fn view_trial_bar<'a>(
    offer: &'static str,
    standing: Standing,
    state: &ShopState,
    theme: EstudyTheme,
) -> Element<'a, ShopMessage> {
    let main =
        |label: String, message| action_button(label, None, ActionKind::Primary, message, theme);
    let affordable = |price| state.usable() && state.balance().is_some_and(|b| b >= price);
    let action = match standing {
        Standing::ForSale(price) if state.confirming == Some(offer) => {
            main(format!("Confirmar · {price}"), ShopMessage::ConfirmBuy)
        }
        Standing::ForSale(price) if affordable(price) => {
            main(format!("Comprar · {price}"), ShopMessage::AskBuy(offer))
        }
        Standing::ForSale(price) => muted(format!("Custa {price} moedas"), theme),
        _ => main("Equipar".to_string(), ShopMessage::Equip(offer)),
    };
    let bar = container(
        row![
            strong(format!("Provando {}", name_of(offer)), theme),
            muted("navegue pelo app à vontade", theme),
            action_button(
                "Voltar à loja",
                None,
                ActionKind::Secondary,
                ShopMessage::StopTrying,
                theme
            ),
            action,
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center),
    )
    .padding([SPACE_2, SPACE_4])
    .style(move |_| {
        let mut style = theme.floating_menu_style();
        style.border.radius = RADIUS_PILL.into();
        style
    });
    container(opaque(bar))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::End)
        .padding(SPACE_4)
        .into()
}
