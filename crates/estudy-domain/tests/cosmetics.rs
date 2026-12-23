//! Catálogo e regras de compra da loja.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use estudy_domain::{
    Availability, CATALOG, CosmeticSlot, DomainError, Price, SETS, can_use, find_item,
    purchase_lines,
};

fn owned(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(ToString::to_string).collect()
}

fn total(offer: &str, purchased: &BTreeSet<String>) -> i64 {
    let lines = purchase_lines(offer, purchased).unwrap();
    lines.iter().map(|line| line.coins).sum()
}

#[test]
fn every_key_is_unique_and_every_set_exists_in_the_catalog() {
    let keys: BTreeSet<&str> = CATALOG
        .iter()
        .map(|item| item.key)
        .chain(SETS.iter().map(|set| set.key))
        .collect();
    assert_eq!(keys.len(), CATALOG.len() + SETS.len());
    for set in SETS {
        for key in set.items {
            let item = find_item(key).unwrap();
            assert_eq!(item.availability, Availability::Ready, "{key}");
        }
    }
}

#[test]
fn prices_are_positive_and_the_discount_never_rounds() {
    for item in CATALOG {
        if let Price::Coins(coins) = item.price {
            assert!(coins > 0 && coins * 75 % 100 == 0, "{}", item.key);
        }
    }
}

#[test]
fn what_came_with_the_app_stays_free() {
    let nothing = BTreeSet::new();
    for key in [
        "tema_oliva",
        "tema_sakura",
        "fundo_cidade",
        "relogio_orbita",
        "gato_smoking",
        "acessorio_oculos",
        "tabua_madeira",
    ] {
        assert!(can_use(key, &nothing), "{key}");
        assert!(purchase_lines(key, &nothing).unwrap().is_empty(), "{key}");
    }
}

#[test]
fn an_item_is_charged_until_it_is_owned() {
    assert_eq!(total("tema_lavanda", &BTreeSet::new()), 200);
    assert_eq!(total("tema_lavanda", &owned(&["tema_lavanda"])), 0);
}

#[test]
fn a_set_discounts_only_what_is_missing() {
    assert_eq!(total("conjunto_cerejeira", &BTreeSet::new()), 285);
    assert_eq!(total("conjunto_cerejeira", &owned(&["tabua_rosada"])), 225);
    assert_eq!(
        total("conjunto_cerejeira", &owned(&["tabua_rosada", "coelho"])),
        0
    );
    assert_eq!(total("conjunto_oliva", &BTreeSet::new()), 0);
}

#[test]
fn what_is_not_in_the_catalog_cannot_be_bought() {
    assert!(!can_use("nao_existe", &BTreeSet::new()));
    assert_eq!(
        purchase_lines("nao_existe", &BTreeSet::new()),
        Err(DomainError::ItemNotForSale("nao_existe".to_string()))
    );
}

#[test]
fn the_new_pets_are_paid_and_each_set_brings_one() {
    for (key, price) in [
        ("gato_preto", 160),
        ("cachorro", 300),
        ("coelho", 300),
        ("capivara", 300),
    ] {
        assert!(!can_use(key, &BTreeSet::new()), "{key}");
        assert_eq!(total(key, &BTreeSet::new()), price, "{key}");
    }
    for set in SETS {
        let pets = set.items.iter().filter_map(|key| find_item(key));
        let pets = pets.filter(|item| item.slot == CosmeticSlot::Pet);
        assert_eq!(pets.count(), 1, "{}", set.key);
    }
}

#[test]
fn an_item_gone_from_the_catalog_still_belongs_to_who_bought_it() {
    assert!(can_use("item_antigo", &owned(&["item_antigo"])));
}
