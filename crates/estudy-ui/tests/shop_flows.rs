//! A Loja pela interface: estados, abas, prova e a opção de esconder.

#![allow(clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::DateTime;
use estudy_domain::{CATALOG, FixedClock, Headwear, SETS, WalletBook};
use estudy_ui::{
    AppMessage, AppRoute, EstudyApp, HomeBlock, HomeDashboardData, HomeLoadState, LayoutMessage,
    PaletteMessage, SettingsMessage, SettingsTab, ShopMessage, ShopTab, WalletRequest, WalletView,
};
use estudy_ui_kit::{PetCoat, ThemePreset};

fn app() -> EstudyApp {
    let now = DateTime::from_timestamp(1_760_000_000, 0).expect("instante válido");
    let home = HomeDashboardData::sample_workspace("Bia".to_string());
    EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(home)),
    )
}

fn empty_wallet(locked: bool) -> WalletView {
    WalletView::Ready(Box::new(WalletBook {
        entries: Vec::new(),
        balance: 0,
        locked,
        blocks: BTreeMap::new(),
    }))
}

fn shop(app: &mut EstudyApp, message: ShopMessage) {
    app.update(AppMessage::Shop(message));
}

fn finds_shop(app: &mut EstudyApp) -> bool {
    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "loja".to_string(),
    )));
    let found = app.palette.filtered_commands();
    app.update(AppMessage::Palette(PaletteMessage::Close));
    found.iter().any(|command| command.id == "nav-shop")
}

#[test]
fn every_tab_draws_in_every_wallet_state_and_size() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Shop));
    let wallets = [
        WalletView::Loading,
        WalletView::Failed("banco ocupado".to_string()),
        empty_wallet(false),
        empty_wallet(true),
    ];
    for wallet in wallets {
        app.set_wallet(wallet);
        for size in [(683.0, 768.0), (1366.0, 768.0), (1920.0, 1080.0)] {
            app.update(AppMessage::WindowResized(size.0, size.1));
            for tab in [ShopTab::Showcase, ShopTab::Inventory, ShopTab::Ledger] {
                shop(&mut app, ShopMessage::SetTab(tab));
                let _ = app.view();
            }
        }
    }
}

#[test]
fn every_item_and_set_can_be_shown_and_tried() {
    let mut app = app();
    app.set_wallet(empty_wallet(false));
    let items = CATALOG.iter().map(|item| item.key);
    for key in items.chain(SETS.iter().map(|set| set.key)) {
        app.update(AppMessage::Navigate(AppRoute::Shop));
        shop(&mut app, ShopMessage::Select(key));
        let _ = app.view();
        shop(&mut app, ShopMessage::Try(key));
        let _ = app.view();
        shop(&mut app, ShopMessage::StopTrying);
        assert_eq!(app.route, AppRoute::Shop);
        assert_eq!(app.active_theme().preset, ThemePreset::OlivaOrganico);
    }
}

#[test]
fn changing_the_real_look_ends_the_trial() {
    let changes = [
        AppMessage::CycleThemePreset,
        AppMessage::HomeLayout(LayoutMessage::ToggleBlock(HomeBlock::Garden)),
        AppMessage::Settings(SettingsMessage::SetTexture(false)),
    ];
    for change in changes {
        let mut app = app();
        shop(&mut app, ShopMessage::Try("tema_lavanda"));
        app.update(AppMessage::Settings(SettingsMessage::SetTab(
            SettingsTab::Data,
        )));
        assert_eq!(app.trying(), Some("tema_lavanda"));
        app.update(change);
        assert_eq!(app.trying(), None);
        assert_ne!(app.loadout.theme_preset, ThemePreset::Lavanda);
    }
}

#[test]
fn spending_always_goes_through_a_confirmation() {
    let mut app = app();
    shop(&mut app, ShopMessage::ConfirmBuy);
    assert_eq!(app.pending_wallet, None);
    shop(&mut app, ShopMessage::AskBuy("tema_barro"));
    shop(&mut app, ShopMessage::CancelBuy);
    shop(&mut app, ShopMessage::ConfirmBuy);
    assert_eq!(app.pending_wallet, None);
    shop(&mut app, ShopMessage::AskBuy("tema_barro"));
    shop(&mut app, ShopMessage::ConfirmBuy);
    assert_eq!(app.pending_wallet, Some(WalletRequest::Buy("tema_barro")));
}

#[test]
fn a_locked_wallet_does_not_hand_out_paid_items() {
    let mut app = app();
    app.set_wallet(empty_wallet(true));
    shop(&mut app, ShopMessage::Equip("tema_lavanda"));
    assert_eq!(app.loadout.theme_preset, ThemePreset::OlivaOrganico);
    shop(&mut app, ShopMessage::Equip("tema_menta"));
    assert_eq!(app.loadout.theme_preset, ThemePreset::EstudyMenta);
}

#[test]
fn an_accessory_in_use_is_taken_off_by_the_same_button() {
    let mut app = app();
    app.set_wallet(empty_wallet(false));
    let before = app.pet.choice.look.glasses;
    shop(&mut app, ShopMessage::Equip("acessorio_oculos"));
    assert_ne!(app.pet.choice.look.glasses, before);
    shop(&mut app, ShopMessage::Equip("acessorio_oculos"));
    assert_eq!(app.pet.choice.look.glasses, before);
}

#[test]
fn a_hidden_shop_leaves_the_search_and_comes_back() {
    let mut app = app();
    assert!(finds_shop(&mut app));
    shop(&mut app, ShopMessage::SetHidden(true));
    assert!(!finds_shop(&mut app));
    let _ = app.view();
    app.update(AppMessage::Settings(SettingsMessage::SetShopHidden(false)));
    assert!(finds_shop(&mut app));
}

#[test]
fn a_paid_pet_leads_to_the_shop_until_it_is_owned() {
    let mut app = app();
    app.set_wallet(empty_wallet(false));
    app.update(AppMessage::Settings(SettingsMessage::SetTab(
        SettingsTab::Pet,
    )));
    app.update(AppMessage::Navigate(AppRoute::Settings));
    let _ = app.view();
    app.update(AppMessage::Settings(SettingsMessage::SeeInShop(
        PetCoat::Rabbit,
    )));
    assert_eq!(app.route, AppRoute::Shop);
    assert_eq!(app.shop_state.selected, "coelho");
    shop(&mut app, ShopMessage::Equip("coelho"));
    assert_eq!(app.pet.choice.look.coat, PetCoat::Calico);

    shop(&mut app, ShopMessage::Try("conjunto_mar"));
    assert_eq!(app.active_theme().companion.look.coat, PetCoat::Capybara);
    assert_eq!(app.pet.choice.look.coat, PetCoat::Calico);
}

#[test]
fn a_pet_that_is_not_in_the_wallet_goes_back_to_the_free_one() {
    let mut app = app();
    app.pet.choice.look.coat = PetCoat::Dog;
    app.set_wallet(empty_wallet(true));
    assert_eq!(app.pet.choice.look.coat, PetCoat::Dog);
    app.set_wallet(empty_wallet(false));
    assert_eq!(app.pet.choice.look.coat, PetCoat::Calico);
}

#[test]
fn trying_an_item_keeps_the_hat_won_in_achievements() {
    let mut app = app();
    app.set_wallet(empty_wallet(false));
    app.achievements.log.worn = Some(Headwear::Flower);
    shop(&mut app, ShopMessage::Try("coelho"));
    let look = app.active_theme().companion.look;
    assert_eq!(look.coat, PetCoat::Rabbit);
    assert_eq!(look.head, Some(Headwear::Flower));
}
