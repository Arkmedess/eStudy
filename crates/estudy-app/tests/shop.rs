//! Loja: comprar, usar e tirar, do jeito que o celular pede.
#![allow(clippy::unwrap_used)]

use chrono::{DateTime, TimeZone, Utc};
use estudy_app::{
    AppError, AppPaths, Connection, LOCAL_WALLET_SECRET, Look, Profile, ShopService, Standing,
    WalletService, open,
};
use estudy_art::{Neckwear, PetCoat, PetPrefs};
use estudy_domain::{EntityId, LedgerEntryType, WalletEntryDraft};
use estudy_storage::{SqlitePreferencesRepository as Prefs, SqliteWalletRepository};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 31, 12, 0, 0).unwrap()
}

fn phone(coins: i64) -> (tempfile::TempDir, Connection, Profile) {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::from_sandbox_root(root.path());
    paths.ensure_dirs().unwrap();
    let (mut conn, profile) = open(&paths, now()).unwrap();
    if coins > 0 {
        let draft = WalletEntryDraft {
            id: EntityId::new_v7(),
            entry_type: LedgerEntryType::AdminGrant,
            amount: coins,
            reference_id: "teste".to_string(),
            idempotency_key: "teste".to_string(),
            created_at: now(),
        };
        SqliteWalletRepository::record_entry(
            &mut conn,
            LOCAL_WALLET_SECRET,
            &profile.id,
            draft,
            None,
        )
        .unwrap();
    }
    (root, conn, profile)
}

fn standing(conn: &Connection, profile: &Profile, key: &str) -> Standing {
    ShopService::wardrobe(conn, &profile.id)
        .unwrap()
        .standing(key)
}

#[test]
fn a_new_phone_wears_the_default_look() {
    let (_root, conn, profile) = phone(0);
    for key in [
        "tema_oliva",
        "fundo_tema",
        "relogio_marcas",
        "gato_tricolor",
        "tabua_madeira",
    ] {
        assert_eq!(standing(&conn, &profile, key), Standing::Worn, "{key}");
    }
    assert_eq!(standing(&conn, &profile, "tema_menta"), Standing::Owned);
    assert_eq!(standing(&conn, &profile, "coelho"), Standing::ForSale(300));
}

#[test]
fn what_was_not_bought_cannot_be_worn() {
    let (_root, conn, profile) = phone(0);
    let refused = ShopService::equip(&conn, &profile.id, "coelho", now());
    assert!(matches!(refused, Err(AppError::Invalid(_))));
    let refused = ShopService::equip(&conn, &profile.id, "conjunto_cerejeira", now());
    assert!(matches!(refused, Err(AppError::Invalid(_))));
    assert_eq!(standing(&conn, &profile, "tema_oliva"), Standing::Worn);
}

#[test]
fn a_set_is_bought_and_worn_at_once_and_the_computer_understands_it() {
    let (_root, mut conn, profile) = phone(400);
    let spent = WalletService::buy(&mut conn, &profile.id, "conjunto_cerejeira", now()).unwrap();
    assert_eq!(spent, 285);
    ShopService::equip(&conn, &profile.id, "conjunto_cerejeira", now()).unwrap();
    assert_eq!(
        standing(&conn, &profile, "conjunto_cerejeira"),
        Standing::Worn
    );
    let saved = |key| Prefs::get(&conn, key).unwrap().unwrap();
    assert_eq!(saved("appearance.theme"), "sakura");
    assert_eq!(saved("appearance.clock"), "flower");
    assert_eq!(saved("appearance.shelf"), "rose");
    let pet = PetPrefs::from_text(&saved("pet"));
    assert_eq!(pet.choice.look.coat, PetCoat::Rabbit);
    assert_eq!(Look::load(&conn).unwrap().banner(), "fundo_cerejeiras");
}

#[test]
fn touching_an_accessory_again_takes_it_off() {
    let (_root, conn, profile) = phone(0);
    let neck = || {
        let look = Look::load(&conn).unwrap();
        PetPrefs::from_text(&look.pet).choice.look.neck
    };
    ShopService::equip(&conn, &profile.id, "acessorio_laco", now()).unwrap();
    assert_eq!(neck(), Neckwear::Bow);
    ShopService::equip(&conn, &profile.id, "acessorio_laco", now()).unwrap();
    assert_eq!(neck(), Neckwear::Bare);
}

#[test]
fn the_clock_follows_the_theme_until_one_is_chosen() {
    let (_root, conn, profile) = phone(0);
    ShopService::equip(&conn, &profile.id, "tema_amber", now()).unwrap();
    assert_eq!(Look::load(&conn).unwrap().clock(), "kitchen");
    ShopService::equip(&conn, &profile.id, "relogio_orbita", now()).unwrap();
    ShopService::equip(&conn, &profile.id, "tema_menta", now()).unwrap();
    assert_eq!(Look::load(&conn).unwrap().clock(), "orbit");
}

#[test]
fn trying_a_piece_on_the_pet_writes_nothing() {
    let (_root, conn, _profile) = phone(0);
    let before = Look::load(&conn).unwrap();
    let pet = ShopService::pet_wearing(&before.pet, &["cometa".to_string()]);
    assert_eq!(pet.choice.look.coat, PetCoat::Comet);
    assert_eq!(Look::load(&conn).unwrap(), before);
}
