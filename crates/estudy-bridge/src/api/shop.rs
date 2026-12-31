//! Loja: moedas, check-in, o que há à venda e o que está em uso.

use estudy_app::{Look, ShopService, Standing, WalletService, Wardrobe};
use estudy_domain::{
    Availability, CATALOG, CosmeticSlot, MONTH_BONUSES, Rarity, SETS, charm, checkin_days,
    checkins_in_month,
};

use super::{Core, Failure, wall};

/// Prateleira da Loja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aisle {
    /// Peças que combinam.
    Sets,
    /// Cores e formas do app.
    Themes,
    /// Paisagem de Hoje.
    Backdrops,
    /// Relógio do Foco.
    Clocks,
    /// O pet.
    Pets,
    /// O que o pet usa.
    Accessories,
}

/// Situação de uma oferta para a pessoa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offering {
    /// Em uso.
    Worn,
    /// Já é da pessoa.
    Owned,
    /// À venda.
    ForSale,
}

/// Item ou conjunto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopOffer {
    /// Identificador.
    pub key: String,
    /// Nome.
    pub name: String,
    /// O que ela traz de especial.
    pub note: String,
    /// Prateleira.
    pub aisle: Aisle,
    /// 0 comum, 1 raro, 2 lendário.
    pub rarity: u32,
    /// Situação.
    pub offering: Offering,
    /// Moedas que faltam pagar; zero se já é da pessoa.
    pub price: i64,
    /// O que mostrar antes de comprar.
    pub preview: Preview,
    /// Peças do conjunto que só aparecem no computador.
    pub elsewhere: Vec<String>,
}

/// O que a oferta muda, para mostrar como fica.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    /// Nome curto do tema.
    pub theme: Option<String>,
    /// Nome curto do relógio.
    pub clock: Option<String>,
    /// Item para [`Core::backdrop`].
    pub backdrop: Option<String>,
    /// Itens para [`Core::pet_wearing`].
    pub pet: Vec<String>,
}

/// O que a tela Loja mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopPage {
    /// Saldo.
    pub balance: i64,
    /// Há lançamentos que não conferem: nada entra nem sai.
    pub locked: bool,
    /// Dá para fazer o check-in de hoje.
    pub can_check_in: bool,
    /// Check-ins deste mês.
    pub check_ins: u32,
    /// Check-ins que faltam para o próximo bônus e quantas moedas ele dá.
    pub next_bonus: Option<Bonus>,
    /// Ofertas, com o que falta conquistar na frente e o mais raro antes.
    pub offers: Vec<ShopOffer>,
}

/// Bônus do mês.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bonus {
    /// Check-ins que faltam.
    pub missing: u32,
    /// Moedas.
    pub coins: i64,
}

/// A aparência que muda o app inteiro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookView {
    /// Nome curto do tema.
    pub theme: String,
    /// Nome curto do relógio.
    pub clock: String,
    /// A pessoa escondeu moedas e Loja no computador.
    pub shop_hidden: bool,
}

impl Core {
    /// Tema, relógio e se a Loja aparece.
    pub fn look(&self) -> Result<LookView, Failure> {
        let conn = &self.lock().0;
        let look = Look::load(conn)?;
        Ok(LookView {
            theme: look.theme().to_string(),
            clock: look.clock().to_string(),
            shop_hidden: ShopService::hidden(conn)?,
        })
    }

    /// Saldo, check-in e ofertas.
    pub fn shop(&self, now: i64) -> Result<ShopPage, Failure> {
        let today = wall(now)?.date_naive();
        let (conn, profile) = &*self.lock();
        let wardrobe = ShopService::wardrobe(conn, &profile.id)?;
        let done = checkins_in_month(&checkin_days(&wardrobe.book.entries), today);
        let next = MONTH_BONUSES.into_iter().find(|(needed, _)| *needed > done);
        let mut offers = offers(&wardrobe);
        offers.sort_by_key(|offer| {
            let owned = offer.offering != Offering::ForSale;
            (owned, std::cmp::Reverse(offer.rarity))
        });
        Ok(ShopPage {
            balance: wardrobe.book.balance,
            locked: wardrobe.book.locked,
            can_check_in: wardrobe.can_check_in(today),
            check_ins: count(done),
            next_bonus: next.map(|(needed, coins)| Bonus {
                missing: count(needed - done),
                coins,
            }),
            offers,
        })
    }

    /// Faz o check-in do dia e devolve as moedas que entraram.
    pub fn check_in(&self, now: i64) -> Result<i64, Failure> {
        let (conn, profile) = &mut *self.lock();
        Ok(WalletService::check_in(conn, &profile.id, wall(now)?).map_err(refused)?)
    }

    /// Compra e já passa a usar; devolve as moedas gastas.
    pub fn buy(&self, key: String, now: i64) -> Result<i64, Failure> {
        let now = wall(now)?;
        let (conn, profile) = &mut *self.lock();
        let spent = WalletService::buy(conn, &profile.id, &key, now).map_err(refused)?;
        ShopService::equip(conn, &profile.id, &key, now)?;
        Ok(spent)
    }

    /// Passa a usar o que já é da pessoa; no acessório em uso, tira.
    pub fn equip(&self, key: String, now: i64) -> Result<(), Failure> {
        let (conn, profile) = &*self.lock();
        Ok(ShopService::equip(conn, &profile.id, &key, wall(now)?)?)
    }
}

/// Fundos que só o computador desenha.
const COMPUTER_ONLY: [&str; 2] = ["fundo_colinas", "fundo_papel"];

fn offers(wardrobe: &Wardrobe) -> Vec<ShopOffer> {
    let sets = SETS.iter().filter_map(|set| {
        let (offering, price) = offering(wardrobe.standing(set.key))?;
        let name = |key: &&str| estudy_domain::find_item(key).map(|item| item.name.to_string());
        let elsewhere = |key: &&&str| key.starts_with("tabua_") || COMPUTER_ONLY.contains(key);
        let rarest = set
            .items
            .iter()
            .filter_map(|key| estudy_domain::find_item(key));
        Some(ShopOffer {
            key: set.key.to_string(),
            name: set.name.to_string(),
            note: format!("{}.", set.note),
            aisle: Aisle::Sets,
            rarity: rarest.map(|item| rank(item.rarity)).max().unwrap_or(0),
            offering,
            price,
            preview: preview(set.items),
            elsewhere: set
                .items
                .iter()
                .filter(elsewhere)
                .filter_map(name)
                .collect(),
        })
    });
    let items = CATALOG.iter().filter_map(|item| {
        let aisle = match item.slot {
            CosmeticSlot::Theme => Aisle::Themes,
            CosmeticSlot::Banner => Aisle::Backdrops,
            CosmeticSlot::Clock => Aisle::Clocks,
            CosmeticSlot::Pet => Aisle::Pets,
            CosmeticSlot::Accessory => Aisle::Accessories,
            // A Leitura do celular é uma lista: não há estante para mostrar a madeira.
            CosmeticSlot::Shelf => return None,
        };
        if COMPUTER_ONLY.contains(&item.key) || item.availability == Availability::Retired {
            return None;
        }
        let (offering, price) = offering(wardrobe.standing(item.key))?;
        Some(ShopOffer {
            key: item.key.to_string(),
            name: item.name.to_string(),
            note: charm(item.key).unwrap_or_default().to_string(),
            aisle,
            rarity: rank(item.rarity),
            offering,
            price,
            preview: preview(&[item.key]),
            elsewhere: Vec::new(),
        })
    });
    sets.chain(items).collect()
}

fn preview(items: &[&str]) -> Preview {
    let mut shown = Preview::default();
    for item in items.iter().filter_map(|key| estudy_domain::find_item(key)) {
        let key = item.key.to_string();
        match item.slot {
            CosmeticSlot::Theme => {
                shown.theme = Some(key.trim_start_matches("tema_").to_string());
                shown.backdrop.get_or_insert(key);
            }
            CosmeticSlot::Banner => shown.backdrop = Some(key),
            CosmeticSlot::Clock => {
                shown.clock = ShopService::clock_name(item.key).map(str::to_string);
            }
            CosmeticSlot::Pet | CosmeticSlot::Accessory => shown.pet.push(key),
            CosmeticSlot::Shelf => {}
        }
    }
    shown
}

const fn offering(standing: Standing) -> Option<(Offering, i64)> {
    match standing {
        Standing::Worn => Some((Offering::Worn, 0)),
        Standing::Owned => Some((Offering::Owned, 0)),
        Standing::ForSale(price) => Some((Offering::ForSale, price)),
        Standing::Closed => None,
    }
}

const fn rank(rarity: Rarity) -> u32 {
    match rarity {
        Rarity::Common => 0,
        Rarity::Rare => 1,
        Rarity::Legendary => 2,
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A recusa da carteira em palavras de quem usa o app.
fn refused(err: estudy_app::StorageError) -> estudy_app::AppError {
    WalletService::refusal(&err).map_or_else(|| err.into(), estudy_app::AppError::Invalid)
}
