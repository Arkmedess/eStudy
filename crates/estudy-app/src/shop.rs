//! Loja: o que é da pessoa, o que está em uso e como passar a usar.

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use estudy_art::{Neckwear, PetCoat, PetPrefs};
use estudy_domain::{
    CATALOG, CheckinStatus, CosmeticSlot, EntityId, WalletBook, can_use, checkin_status, find_item,
    find_set, purchase_lines, purchased_items,
};
use estudy_storage::{SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

use crate::error::{AppError, missing};
use crate::look::{BANNER, CLOCK, Look, PET, THEME};
use crate::wallet::WalletService;

const SHELF: &str = "appearance.shelf";
const HIDDEN: &str = "shop.hidden";

/// Item do catálogo e o nome gravado pelo computador.
const CLOCKS: [(&str, &str); 17] = [
    ("relogio_marcas", "marks"),
    ("relogio_anel", "ring"),
    ("relogio_orbita", "orbit"),
    ("relogio_cozinha", "kitchen"),
    ("relogio_flor", "flower"),
    ("relogio_folhas", "leaves"),
    ("relogio_neve", "snowflake"),
    ("relogio_velas", "candles"),
    ("relogio_vinil", "vinyl"),
    ("relogio_luas", "moons"),
    ("relogio_trem", "train"),
    ("relogio_carpas", "koi"),
    ("relogio_ampulheta", "hourglass"),
    ("relogio_eclipse", "eclipse"),
    ("relogio_bolhas", "bubbles"),
    ("relogio_ventos", "compass"),
    ("relogio_ficha", "coin"),
];
const SHELVES: [(&str, &str); 9] = [
    ("tabua_madeira", "theme"),
    ("tabua_areia", "sand"),
    ("tabua_rosada", "rose"),
    ("tabua_anil", "indigo"),
    ("tabua_nogueira", "walnut"),
    ("tabua_musgo", "moss"),
    ("tabua_ebano", "ebony"),
    ("tabua_coral", "coral"),
    ("tabua_neon", "neon"),
];
const NECKS: [(&str, Neckwear); 7] = [
    ("acessorio_coleira", Neckwear::Collar),
    ("acessorio_laco", Neckwear::Bow),
    ("acessorio_cachecol", Neckwear::Scarf),
    ("acessorio_bandana", Neckwear::Bandana),
    ("acessorio_flores", Neckwear::Flowers),
    ("acessorio_lua", Neckwear::Moon),
    ("acessorio_marinheiro", Neckwear::Sailor),
];
const GLASSES: &str = "acessorio_oculos";
const WREATH: &str = "acessorio_coroa";

/// Situação de um item ou conjunto para a pessoa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Em uso.
    Worn,
    /// Já é da pessoa.
    Owned,
    /// À venda por estas moedas.
    ForSale(i64),
    /// Não está à venda.
    Closed,
}

/// A carteira e o que a pessoa tem e usa.
#[derive(Debug, Clone)]
pub struct Wardrobe {
    /// Lançamentos e saldo.
    pub book: WalletBook,
    owned: BTreeSet<String>,
    worn: BTreeSet<String>,
}

impl Wardrobe {
    /// Situação do item ou conjunto.
    #[must_use]
    pub fn standing(&self, key: &str) -> Standing {
        let worn = |item: &str| self.worn.contains(item);
        if find_set(key).map_or_else(|| worn(key), |set| set.items.iter().all(|item| worn(item))) {
            return Standing::Worn;
        }
        match purchase_lines(key, &self.owned) {
            Ok(lines) if lines.is_empty() => Standing::Owned,
            Ok(lines) => Standing::ForSale(lines.iter().map(|line| line.coins).sum()),
            Err(_) => Standing::Closed,
        }
    }

    /// Se há um check-in a fazer hoje.
    #[must_use]
    pub fn can_check_in(&self, today: NaiveDate) -> bool {
        !self.book.locked && checkin_status(&self.book.entries, today) == CheckinStatus::Open
    }
}

/// Casos de uso da Loja.
pub struct ShopService;

impl ShopService {
    /// O que a pessoa tem, usa e pode comprar.
    pub fn wardrobe(conn: &Connection, profile: &EntityId) -> Result<Wardrobe, StorageError> {
        let book = WalletService::book(conn, profile)?;
        Ok(Wardrobe {
            owned: purchased_items(&book.entries),
            worn: worn(conn)?,
            book,
        })
    }

    /// Se a pessoa escondeu moedas e Loja.
    pub fn hidden(conn: &Connection) -> Result<bool, StorageError> {
        Ok(Prefs::get(conn, HIDDEN)?.as_deref() == Some("on"))
    }

    /// Passa a usar o item ou o conjunto; no acessório em uso, tira.
    pub fn equip(
        conn: &Connection,
        profile: &EntityId,
        offer: &str,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        let single = [offer];
        let keys = match (find_set(offer), find_item(offer)) {
            (Some(set), _) => set.items,
            (None, Some(_)) => &single[..],
            (None, None) => return Err(missing("item não encontrado")),
        };
        let wardrobe = Self::wardrobe(conn, profile)?;
        if !keys.iter().all(|key| can_use(key, &wardrobe.owned)) {
            return Err(AppError::Invalid("este item ainda não é seu".to_string()));
        }
        let tx = conn.unchecked_transaction().map_err(StorageError::from)?;
        for key in keys {
            // Num conjunto, a peça já em uso fica: só o toque nela mesma a tira.
            let take_off = keys.len() == 1 && wardrobe.worn.contains(*key);
            wear(&tx, key, take_off, now)?;
        }
        tx.commit().map_err(StorageError::from)?;
        Ok(())
    }
}

fn wear(
    conn: &Connection,
    key: &str,
    take_off: bool,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let set = |name: &str, value: &str| Prefs::set(conn, name, value, now);
    match find_item(key).map(|item| item.slot) {
        Some(CosmeticSlot::Theme) => set(THEME, key.trim_start_matches("tema_")),
        Some(CosmeticSlot::Banner) => set(BANNER, key),
        Some(CosmeticSlot::Clock) => saved_as(&CLOCKS, key).map_or(Ok(()), |id| set(CLOCK, id)),
        Some(CosmeticSlot::Shelf) => saved_as(&SHELVES, key).map_or(Ok(()), |id| set(SHELF, id)),
        Some(CosmeticSlot::Pet | CosmeticSlot::Accessory) => {
            let mut pet = PetPrefs::from_text(&Prefs::get(conn, PET)?.unwrap_or_default());
            dress(&mut pet, key, take_off);
            set(PET, &pet.to_text())
        }
        None => Ok(()),
    }
}

/// Põe a peça no pet, ou a tira.
fn dress(pet: &mut PetPrefs, key: &str, take_off: bool) {
    let look = &mut pet.choice.look;
    if let Some(coat) = PetCoat::ALL
        .into_iter()
        .find(|coat| coat_item(*coat) == key)
    {
        look.coat = coat;
    } else if key == GLASSES {
        look.glasses = !take_off;
    } else if key == WREATH {
        look.wreath = !take_off;
    } else if let Some((_, neck)) = NECKS.iter().find(|(item, _)| *item == key) {
        look.neck = if take_off { Neckwear::Bare } else { *neck };
    }
}

impl ShopService {
    /// O pet como ficaria com os itens, sem gravar nada.
    #[must_use]
    pub fn pet_wearing(pet: &str, items: &[String]) -> PetPrefs {
        let mut pet = PetPrefs::from_text(pet);
        pet.shown = true;
        for item in items {
            dress(&mut pet, item, false);
        }
        pet
    }

    /// Nome gravado do mostrador de um item da Loja.
    #[must_use]
    pub fn clock_name(item: &str) -> Option<&'static str> {
        saved_as(&CLOCKS, item)
    }
}

/// Itens do catálogo em uso.
fn worn(conn: &Connection) -> Result<BTreeSet<String>, StorageError> {
    let look = Look::load(conn)?;
    let shelf = Prefs::get(conn, SHELF)?.unwrap_or_default();
    let pet = PetPrefs::from_text(&look.pet).choice.look;
    let neck = NECKS.iter().find(|(_, neck)| *neck == pet.neck);
    let theme = format!("tema_{}", look.theme());
    let known = CATALOG.iter().any(|item| item.key == theme);
    Ok([
        Some(if known {
            theme
        } else {
            "tema_oliva".to_string()
        }),
        Some(look.banner().to_string()),
        item_of(&CLOCKS, look.clock()).map(str::to_string),
        Some(
            item_of(&SHELVES, &shelf)
                .unwrap_or("tabua_madeira")
                .to_string(),
        ),
        Some(coat_item(pet.coat).to_string()),
        neck.map(|(item, _)| (*item).to_string()),
        pet.glasses.then(|| GLASSES.to_string()),
        pet.wreath.then(|| WREATH.to_string()),
    ]
    .into_iter()
    .flatten()
    .collect())
}

/// O catálogo e as preferências nasceram em épocas diferentes e dão nomes diferentes aos gatos.
fn coat_item(coat: PetCoat) -> &'static str {
    match coat {
        PetCoat::Calico => "gato_tricolor",
        PetCoat::Ginger => "gato_laranja",
        PetCoat::Tuxedo => "gato_smoking",
        PetCoat::Gray => "gato_cinza",
        PetCoat::Siamese => "gato_siames",
        other => other.key(),
    }
}

fn saved_as(table: &[(&str, &'static str)], item: &str) -> Option<&'static str> {
    let found = table.iter().find(|(known, _)| *known == item);
    found.map(|(_, id)| *id)
}

fn item_of(table: &[(&'static str, &str)], id: &str) -> Option<&'static str> {
    let found = table.iter().find(|(_, known)| *known == id);
    found.map(|(item, _)| *item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_for_sale_can_be_worn() {
        for item in CATALOG {
            let known = match item.slot {
                CosmeticSlot::Theme | CosmeticSlot::Banner => true,
                CosmeticSlot::Clock => saved_as(&CLOCKS, item.key).is_some(),
                CosmeticSlot::Shelf => saved_as(&SHELVES, item.key).is_some(),
                CosmeticSlot::Pet => PetCoat::ALL
                    .into_iter()
                    .any(|coat| coat_item(coat) == item.key),
                CosmeticSlot::Accessory => {
                    NECKS.iter().any(|(key, _)| *key == item.key)
                        || [GLASSES, WREATH].contains(&item.key)
                }
            };
            assert!(known, "{}", item.key);
        }
    }
}
