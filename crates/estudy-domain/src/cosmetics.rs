//! Catálogo da loja: o que existe, quanto custa e o que já é da pessoa.
//!
//! A posse vem só dos lançamentos assinados da carteira; não há inventário à parte.

use std::collections::BTreeSet;

use crate::error::DomainError;
use crate::ids::EntityId;
use crate::rarity::Rarity;
use crate::wallet::{LedgerEntryType, SignedWalletEntry};

/// Parte do app que o item muda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CosmeticSlot {
    /// Cores e formas do app inteiro.
    Theme,
    /// Fundo da faixa da Início.
    Banner,
    /// Mostrador do foco.
    Clock,
    /// Quem acompanha a pessoa.
    Pet,
    /// O que o pet usa.
    Accessory,
    /// Tábua da estante e das prateleiras.
    Shelf,
}

/// Feito que libera um item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Achievement {
    /// Concluir esta quantidade de blocos de foco.
    FocusBlocks(u32),
}

/// Como se consegue o item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Price {
    /// Já vem com o app.
    Free,
    /// Custa moedas.
    Coins(i64),
    /// Não se compra: vem de um feito.
    Earned(Achievement),
}

/// Se o item está à venda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// À venda, ou já disponível se for grátis.
    Ready,
    /// Saiu da vitrine; continua de quem comprou.
    Retired,
}

/// Item da loja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopItem {
    /// Identificador gravado na carteira. Nunca muda nem é reaproveitado.
    pub key: &'static str,
    /// Nome exibido.
    pub name: &'static str,
    /// O que ele muda.
    pub slot: CosmeticSlot,
    /// Como se consegue.
    pub price: Price,
    /// Se está à venda.
    pub availability: Availability,
    /// O quanto o desenho é elaborado.
    pub rarity: Rarity,
}

/// Peças que combinam, compradas de uma vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopSet {
    /// Identificador.
    pub key: &'static str,
    /// Nome exibido.
    pub name: &'static str,
    /// O que ele traz, em uma linha.
    pub note: &'static str,
    /// Itens.
    pub items: &'static [&'static str],
}

/// Desconto do conjunto sobre cada peça que falta, em centésimos.
pub const SET_DISCOUNT_PCT: i64 = 25;

const fn item(key: &'static str, name: &'static str, slot: CosmeticSlot, price: Price) -> ShopItem {
    ShopItem {
        key,
        name,
        slot,
        price,
        availability: Availability::Ready,
        rarity: Rarity::Common,
    }
}

impl ShopItem {
    const fn of(mut self, rarity: Rarity) -> Self {
        self.rarity = rarity;
        self
    }
}

/// Tudo o que a loja mostra. Item fora de venda vira [`Availability::Retired`], não sai da lista.
pub const CATALOG: &[ShopItem] = {
    use CosmeticSlot::{Accessory, Banner, Clock, Pet, Shelf, Theme};
    use Price::{Coins, Free};
    use Rarity::{Legendary, Rare};
    &[
        item("tema_oliva", "Jardim de oliva", Theme, Free),
        item("tema_menta", "Beira-mar", Theme, Free),
        item("tema_cyber", "Noite de estudo", Theme, Free),
        item("tema_amber", "Café da tarde", Theme, Free),
        item("tema_sakura", "Cerejeira", Theme, Free),
        item("tema_lavanda", "Lavanda", Theme, Coins(200)),
        item("tema_barro", "Barro", Theme, Coins(200)),
        item("tema_aquario", "Aquário", Theme, Coins(1400)).of(Legendary),
        item("tema_navegacao", "Carta náutica", Theme, Coins(1400)).of(Legendary),
        item("tema_fliperama", "Fliperama", Theme, Coins(1400)).of(Legendary),
        item("fundo_tema", "Do tema", Banner, Free),
        item("fundo_colinas", "Colinas", Banner, Free),
        item("fundo_mar", "Mar", Banner, Free),
        item("fundo_cidade", "Cidade", Banner, Free),
        item("fundo_cafe", "Café", Banner, Free),
        item("fundo_cerejeiras", "Cerejeiras", Banner, Free),
        item("fundo_papel", "Papel", Banner, Free),
        item("fundo_liso", "Sem fundo", Banner, Free),
        item("fundo_floresta", "Floresta", Banner, Coins(120)),
        item("fundo_neve", "Neve", Banner, Coins(120)),
        item("fundo_recife", "Recife", Banner, Coins(300)).of(Rare),
        item("fundo_carta", "Carta náutica", Banner, Coins(300)).of(Rare),
        item("fundo_fliperama", "Fliperama", Banner, Coins(300)).of(Rare),
        item("fundo_aurora", "Aurora", Banner, Coins(900)).of(Legendary),
        item("relogio_marcas", "Marcas", Clock, Free),
        item("relogio_anel", "Anel liso", Clock, Free),
        item("relogio_orbita", "Órbita", Clock, Free),
        item("relogio_cozinha", "Cozinha", Clock, Free),
        item("relogio_flor", "Flor", Clock, Free),
        item("relogio_folhas", "Folhas", Clock, Coins(100)),
        item("relogio_neve", "Cristal de neve", Clock, Coins(100)),
        item("relogio_velas", "Velas", Clock, Coins(100)),
        item("relogio_vinil", "Vinil", Clock, Coins(120)),
        item("relogio_luas", "Fases da lua", Clock, Coins(120)),
        item("relogio_bolhas", "Bolhas", Clock, Coins(240)).of(Rare),
        item("relogio_ventos", "Rosa dos ventos", Clock, Coins(240)).of(Rare),
        item("relogio_ficha", "Ficha", Clock, Coins(240)).of(Rare),
        item("relogio_trem", "Trenzinho", Clock, Coins(360)).of(Rare),
        item("relogio_carpas", "Carpas", Clock, Coins(360)).of(Rare),
        item("relogio_ampulheta", "Ampulheta", Clock, Coins(360)).of(Rare),
        item("relogio_eclipse", "Eclipse", Clock, Coins(900)).of(Legendary),
        item("gato_tricolor", "Tricolor", Pet, Free),
        item("gato_laranja", "Mel", Pet, Free),
        item("gato_smoking", "Nanquim", Pet, Free),
        item("gato_cinza", "Fumaça", Pet, Free),
        item("gato_preto", "Gato preto", Pet, Coins(160)),
        item("gato_siames", "Siamês", Pet, Coins(160)),
        item("raposa", "Raposa", Pet, Coins(300)),
        item("cachorro", "Cachorro", Pet, Coins(300)),
        item("coelho", "Coelho", Pet, Coins(300)),
        item("capivara", "Capivara", Pet, Coins(300)),
        item("pinguim", "Pinguim", Pet, Coins(400)).of(Rare),
        item("panda", "Panda", Pet, Coins(400)).of(Rare),
        item("calopsita", "Calopsita", Pet, Coins(400)).of(Rare),
        item("leao", "Leão", Pet, Coins(440)).of(Rare),
        item("axolote", "Axolote", Pet, Coins(1000)).of(Legendary),
        item("cometa", "Cometa", Pet, Coins(1100)).of(Legendary),
        item("nebula", "Nébula", Pet, Coins(1200)).of(Legendary),
        item("acessorio_coleira", "Coleira", Accessory, Free),
        item("acessorio_laco", "Laço", Accessory, Free),
        item("acessorio_cachecol", "Cachecol", Accessory, Free),
        item("acessorio_oculos", "Óculos", Accessory, Free),
        item("acessorio_bandana", "Bandana", Accessory, Coins(40)),
        item("acessorio_flores", "Colar de flores", Accessory, Coins(60)),
        item("acessorio_lua", "Pingente de lua", Accessory, Coins(60)),
        item(
            "acessorio_marinheiro",
            "Gola de marinheiro",
            Accessory,
            Coins(60),
        ),
        item(
            "acessorio_coroa",
            "Coroa de vaga-lumes",
            Accessory,
            Coins(360),
        )
        .of(Rare),
        item("tabua_madeira", "Madeira do tema", Shelf, Free),
        item("tabua_areia", "Areia", Shelf, Coins(80)),
        item("tabua_rosada", "Cerejeira clara", Shelf, Coins(80)),
        item("tabua_anil", "Anil", Shelf, Coins(80)),
        item("tabua_nogueira", "Nogueira", Shelf, Coins(80)),
        item("tabua_musgo", "Musgo", Shelf, Coins(80)),
        item("tabua_ebano", "Ébano", Shelf, Coins(80)),
        item("tabua_coral", "Coral", Shelf, Coins(80)),
        item("tabua_neon", "Violeta néon", Shelf, Coins(80)),
    ]
};

/// O que só aquela peça faz.
#[must_use]
pub fn charm(key: &str) -> Option<&'static str> {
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

/// Conjuntos à venda.
pub const SETS: &[ShopSet] = &[
    ShopSet {
        key: "conjunto_aquario",
        name: "Fundo do mar",
        note: "Tema de vidro e bolhas, lago de carpas, tábua coral e o axolote",
        items: &["tema_aquario", "relogio_carpas", "tabua_coral", "axolote"],
    },
    ShopSet {
        key: "conjunto_navegacao",
        name: "Grande viagem",
        note: "Mapa antigo, ampulheta, gola de marinheiro, nogueira e a calopsita",
        items: &[
            "tema_navegacao",
            "relogio_ampulheta",
            "acessorio_marinheiro",
            "tabua_nogueira",
            "calopsita",
        ],
    },
    ShopSet {
        key: "conjunto_fliperama",
        name: "Fase final",
        note: "Tema de néon, ficha, tábua violeta e a Nébula",
        items: &["tema_fliperama", "relogio_ficha", "tabua_neon", "nebula"],
    },
    ShopSet {
        key: "conjunto_boreal",
        name: "Noite boreal",
        note: "Aurora sobre o lago, eclipse, pingente de lua, ébano e o Cometa",
        items: &[
            "tema_lavanda",
            "fundo_aurora",
            "relogio_eclipse",
            "acessorio_lua",
            "tabua_ebano",
            "cometa",
        ],
    },
    ShopSet {
        key: "conjunto_cerejeira",
        name: "Cerejeira",
        note: "Galho florido, relógio-flor, tábua rosada e o coelho",
        items: &[
            "tema_sakura",
            "fundo_cerejeiras",
            "relogio_flor",
            "tabua_rosada",
            "coelho",
        ],
    },
    ShopSet {
        key: "conjunto_floresta",
        name: "Floresta",
        note: "Pinheiros na neblina, coroa de folhas, tábua musgo e a raposa",
        items: &[
            "tema_oliva",
            "fundo_floresta",
            "relogio_folhas",
            "tabua_musgo",
            "raposa",
        ],
    },
    ShopSet {
        key: "conjunto_inverno",
        name: "Inverno",
        note: "Cabana na neve, cristal de gelo, ébano, lavanda e o siamês",
        items: &[
            "tema_lavanda",
            "fundo_neve",
            "relogio_neve",
            "tabua_ebano",
            "gato_siames",
        ],
    },
    ShopSet {
        key: "conjunto_noite",
        name: "Noite de estudo",
        note: "Cidade acesa, órbita lunar, tábua anil e o gato preto",
        items: &[
            "tema_cyber",
            "fundo_cidade",
            "relogio_orbita",
            "tabua_anil",
            "gato_preto",
        ],
    },
    ShopSet {
        key: "conjunto_cafe",
        name: "Café da tarde",
        note: "Balcão com janela, timer de cozinha, nogueira e o cachorro",
        items: &[
            "tema_amber",
            "fundo_cafe",
            "relogio_cozinha",
            "tabua_nogueira",
            "cachorro",
        ],
    },
    ShopSet {
        key: "conjunto_mar",
        name: "Beira-mar",
        note: "Farol e veleiro, anel liso, tábua de areia e a capivara",
        items: &[
            "tema_menta",
            "fundo_mar",
            "relogio_anel",
            "tabua_areia",
            "capivara",
        ],
    },
    ShopSet {
        key: "conjunto_oliva",
        name: "Jardim de oliva",
        note: "O padrão do app: colinas, marcas, madeira e o tricolor",
        items: &[
            "tema_oliva",
            "fundo_colinas",
            "relogio_marcas",
            "tabua_madeira",
            "gato_tricolor",
        ],
    },
];

/// Peça a pagar numa compra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PurchaseLine {
    /// Item.
    pub key: &'static str,
    /// Moedas, já com o desconto.
    pub coins: i64,
}

impl PurchaseLine {
    /// Chave que impede cobrar duas vezes o mesmo item do mesmo perfil.
    #[must_use]
    pub fn idempotency_key(&self, profile_id: &EntityId) -> String {
        format!("compra:{profile_id}:{}", self.key)
    }
}

/// Item com este identificador.
#[must_use]
pub fn find_item(key: &str) -> Option<&'static ShopItem> {
    CATALOG.iter().find(|item| item.key == key)
}

/// Conjunto com este identificador.
#[must_use]
pub fn find_set(key: &str) -> Option<&'static ShopSet> {
    SETS.iter().find(|set| set.key == key)
}

/// Identificadores comprados, inclusive os que já não estão no catálogo.
#[must_use]
pub fn purchased_items(entries: &[SignedWalletEntry]) -> BTreeSet<String> {
    entries
        .iter()
        .filter(|entry| entry.entry_type == LedgerEntryType::ShopPurchase)
        .map(|entry| entry.reference_id.clone())
        .collect()
}

/// Se a pessoa pode usar o item: comprou, ou ele vem com o app.
#[must_use]
pub fn can_use(key: &str, purchased: &BTreeSet<String>) -> bool {
    purchased.contains(key) || find_item(key).is_some_and(|item| item.price == Price::Free)
}

/// O que falta pagar para ter o item ou o conjunto; vazio quando tudo já é da pessoa.
///
/// No conjunto, só as peças que faltam entram, cada uma com o desconto.
pub fn purchase_lines(
    offer: &str,
    purchased: &BTreeSet<String>,
) -> Result<Vec<PurchaseLine>, DomainError> {
    let (keys, discount) = match (find_item(offer), find_set(offer)) {
        (Some(item), _) => (vec![item.key], 0),
        (None, Some(set)) => (set.items.to_vec(), SET_DISCOUNT_PCT),
        (None, None) => return Err(DomainError::ItemNotForSale(offer.to_string())),
    };
    keys.into_iter()
        .filter(|key| !can_use(key, purchased))
        .map(|key| {
            let price = find_item(key).map(|item| (item.price, item.availability));
            let Some((Price::Coins(coins), Availability::Ready)) = price else {
                return Err(DomainError::ItemNotForSale(key.to_string()));
            };
            Ok(PurchaseLine {
                key,
                coins: coins * (100 - discount) / 100,
            })
        })
        .collect()
}
