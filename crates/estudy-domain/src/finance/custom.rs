//! O que a pessoa cadastra: as contas em que guarda dinheiro e os temas de gasto dela.

use chrono::{Days, NaiveDate};

use super::{MoneyCategory, MoneyPlace, from_key, key_of};
use crate::EntityId;

/// Dia da fatura de quem ainda não escolheu.
const DEFAULT_CARD_DAY: u32 = 10;
/// Intervalo mais comum entre o fechamento e o vencimento.
const DEFAULT_CLOSES_BEFORE: u32 = 7;
/// Maior intervalo aceito.
pub const MAX_CLOSES_BEFORE: u32 = 20;

/// Tipo de conta. Decide se o dinheiro dela entra no que dá para gastar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    /// Conta corrente ou de pagamento.
    Checking,
    /// Poupança ou investimento: fica fora do que está livre.
    Savings,
    /// Dinheiro vivo.
    Cash,
    /// Vale-refeição, vale-transporte, saldo de aplicativo.
    Voucher,
    /// Cartão de crédito: vira dívida até a fatura ser paga.
    Card,
}

impl AccountKind {
    /// Todos, na ordem em que aparecem.
    pub const ALL: [Self; 5] = [
        Self::Checking,
        Self::Savings,
        Self::Cash,
        Self::Voucher,
        Self::Card,
    ];

    const KEYS: [(Self, &'static str); 5] = [
        (Self::Checking, "checking"),
        (Self::Savings, "savings"),
        (Self::Cash, "cash"),
        (Self::Voucher, "voucher"),
        (Self::Card, "card"),
    ];

    /// Nome gravado no banco.
    #[must_use]
    pub fn key(self) -> &'static str {
        key_of(&Self::KEYS, &self)
    }

    /// Tipo pelo nome gravado.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        from_key(&Self::KEYS, key)
    }

    /// Nome mostrado.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Checking => "Conta",
            Self::Savings => "Poupança",
            Self::Cash => "Dinheiro",
            Self::Voucher => "Vale",
            Self::Card => "Cartão",
        }
    }

    /// Se o saldo conta no que está livre para gastar.
    #[must_use]
    pub const fn is_spendable(self) -> bool {
        matches!(self, Self::Checking | Self::Cash | Self::Voucher)
    }
}

/// Um lugar em que há dinheiro, ou um cartão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyAccount {
    /// Como os lançamentos se referem a ela.
    pub place: MoneyPlace,
    /// Nome.
    pub name: String,
    /// Tipo.
    pub kind: AccountKind,
    /// Dia em que a fatura vence; só vale para cartão.
    pub card_day: u32,
    /// Quantos dias antes do vencimento a fatura fecha; o que é comprado daí em diante vai para
    /// a seguinte.
    pub closes_before: u32,
}

impl MoneyAccount {
    /// Conta nova, sem nome.
    #[must_use]
    pub fn new(kind: AccountKind) -> Self {
        Self {
            place: MoneyPlace::Own(EntityId::new_v7()),
            name: String::new(),
            kind,
            card_day: DEFAULT_CARD_DAY,
            closes_before: DEFAULT_CLOSES_BEFORE,
        }
    }

    /// Dia em que fecha a fatura que vence em `due`.
    #[must_use]
    pub fn closing(&self, due: NaiveDate) -> NaiveDate {
        due - Days::new(self.closes_before.into())
    }

    /// As três com que todo mundo começa.
    #[must_use]
    pub fn standard() -> Vec<Self> {
        let first = [
            (MoneyPlace::Bank, AccountKind::Checking),
            (MoneyPlace::Cash, AccountKind::Cash),
            (MoneyPlace::Card, AccountKind::Card),
        ];
        first
            .map(|(place, kind)| Self {
                place,
                name: place.label().to_string(),
                kind,
                card_day: DEFAULT_CARD_DAY,
                closes_before: DEFAULT_CLOSES_BEFORE,
            })
            .to_vec()
    }
}

/// Tema de gasto criado pela pessoa, como `Gatos` ou `Academia`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyTheme {
    /// Identificador.
    pub id: EntityId,
    /// Nome.
    pub name: String,
    /// Nome do desenho escolhido; a tela sabe qual é.
    pub icon: String,
    /// Posição da cor na paleta de temas.
    pub color: u8,
}

impl MoneyTheme {
    /// Assunto que os lançamentos dele usam.
    #[must_use]
    pub const fn category(&self) -> MoneyCategory {
        MoneyCategory::Custom(self.id)
    }
}
