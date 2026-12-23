//! Estado da Loja e as contas que as abas mostram.

use std::collections::BTreeSet;

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{
    Availability, CheckinStatus, CosmeticSlot, LedgerEntryType, MONTH_BONUSES, Price,
    SignedWalletEntry, WalletBook, can_use, checkin_days, checkin_status, checkins_in_month,
    coins_earned_on, find_item, find_set, month_bonus_paid, purchase_lines, purchased_items,
};

/// Dias usados para estimar o ritmo de ganho.
const PACE_DAYS: u64 = 14;

/// Abas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopTab {
    /// O que há para escolher.
    #[default]
    Showcase,
    /// O que já é da pessoa.
    Inventory,
    /// Extrato e check-in.
    Ledger,
}

/// Prateleira da vitrine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Aisle {
    /// Um pouco de cada.
    #[default]
    All,
    /// Conjuntos.
    Sets,
    /// Um tipo de peça.
    Slot(CosmeticSlot),
}

/// Lançamentos mostrados no extrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LedgerFilter {
    /// Todos.
    #[default]
    All,
    /// Só ganhos.
    Earned,
    /// Só gastos.
    Spent,
}

/// A carteira do jeito que o shell a entregou.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WalletView {
    /// Ainda não foi lida.
    #[default]
    Loading,
    /// Lida; pode estar travada.
    Ready(Box<WalletBook>),
    /// Não abriu.
    Failed(String),
}

/// Pedido que mexe no banco, atendido pelo shell desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalletRequest {
    /// Check-in de hoje.
    CheckIn,
    /// Compra de um item ou conjunto.
    Buy(&'static str),
    /// Ler a carteira de novo.
    Reload,
}

/// Mensagens da Loja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopMessage {
    /// Troca de aba.
    SetTab(ShopTab),
    /// Abre uma prateleira da vitrine.
    OpenAisle(Aisle),
    /// Mostra o item ao lado.
    Select(&'static str),
    /// Pede confirmação antes de gastar.
    AskBuy(&'static str),
    /// Desiste da compra.
    CancelBuy,
    /// Compra o que foi pedido.
    ConfirmBuy,
    /// Check-in de hoje.
    CheckIn,
    /// Veste o app com o item, sem gravar.
    Try(&'static str),
    /// Volta ao visual da pessoa.
    StopTrying,
    /// Passa a usar o item; no acessório em uso, tira.
    Equip(&'static str),
    /// Filtro do extrato.
    SetFilter(LedgerFilter),
    /// Página do extrato.
    ShowPage(usize),
    /// Esconde ou mostra moedas e Loja.
    SetHidden(bool),
    /// Lê a carteira de novo.
    Retry,
    /// Abre as cópias em Ajustes.
    OpenCopies,
}

/// Situação de um item ou conjunto para a pessoa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Em uso.
    Worn,
    /// Já é da pessoa.
    Owned,
    /// À venda por estas moedas.
    ForSale(i64),
    /// Ainda não chegou.
    Soon,
    /// Não está à venda.
    Closed,
}

/// Linha do extrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LedgerRow {
    pub(super) when: String,
    pub(super) origin: String,
    pub(super) coins: i64,
    pub(super) balance: i64,
}

/// Bônus do mês: dias, moedas e quanto falta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Bonus {
    pub(super) needed: usize,
    pub(super) coins: i64,
    pub(super) paid: bool,
    pub(super) missing: usize,
}

/// Estado da Loja.
#[derive(Debug, Clone)]
pub struct ShopState {
    /// Aba aberta.
    pub tab: ShopTab,
    /// Prateleira aberta.
    pub aisle: Aisle,
    /// Item ou conjunto mostrado ao lado.
    pub selected: &'static str,
    /// Compra à espera de confirmação.
    pub confirming: Option<&'static str>,
    /// Filtro do extrato.
    pub filter: LedgerFilter,
    /// Página do extrato.
    pub page: usize,
    /// Moedas e Loja escondidas; o saldo continua guardado.
    pub hidden: bool,
    wallet: WalletView,
    owned: BTreeSet<String>,
}

impl Default for ShopState {
    fn default() -> Self {
        Self {
            tab: ShopTab::default(),
            aisle: Aisle::default(),
            selected: "conjunto_cerejeira",
            confirming: None,
            filter: LedgerFilter::default(),
            page: 0,
            hidden: false,
            wallet: WalletView::default(),
            owned: BTreeSet::new(),
        }
    }
}

impl ShopState {
    /// Troca a carteira mostrada.
    pub fn set_wallet(&mut self, wallet: WalletView) {
        if let WalletView::Ready(book) = &wallet {
            self.owned = purchased_items(&book.entries);
        }
        self.wallet = wallet;
    }

    /// A carteira como está.
    #[must_use]
    pub const fn wallet(&self) -> &WalletView {
        &self.wallet
    }

    /// Itens comprados.
    #[must_use]
    pub const fn owned(&self) -> &BTreeSet<String> {
        &self.owned
    }

    /// Lançamentos que conferem.
    #[must_use]
    pub fn entries(&self) -> &[SignedWalletEntry] {
        match &self.wallet {
            WalletView::Ready(book) => &book.entries,
            _ => &[],
        }
    }

    /// Saldo, quando a carteira foi lida.
    #[must_use]
    pub fn balance(&self) -> Option<i64> {
        match &self.wallet {
            WalletView::Ready(book) => Some(book.balance),
            _ => None,
        }
    }

    /// Se dá para ganhar e gastar: carteira lida e conferida.
    #[must_use]
    pub fn usable(&self) -> bool {
        matches!(&self.wallet, WalletView::Ready(book) if !book.locked)
    }

    /// Se há um check-in a fazer hoje.
    #[must_use]
    pub fn can_check_in(&self, today: NaiveDate) -> bool {
        self.usable() && checkin_status(self.entries(), today) == CheckinStatus::Open
    }

    /// Se a pessoa pode usar o item. Sem uma carteira conferida, vale o benefício da dúvida.
    #[must_use]
    pub fn may_use(&self, key: &str) -> bool {
        !self.usable() || can_use(key, &self.owned)
    }

    /// Situação do item ou conjunto.
    #[must_use]
    pub fn standing(&self, key: &str, worn: &BTreeSet<&'static str>) -> Standing {
        if find_item(key).is_some_and(|item| item.availability == Availability::Soon) {
            return Standing::Soon;
        }
        if find_set(key).map_or_else(
            || worn.contains(key),
            |set| set.items.iter().all(|item| worn.contains(item)),
        ) {
            return Standing::Worn;
        }
        match purchase_lines(key, &self.owned) {
            Ok(lines) if lines.is_empty() => Standing::Owned,
            Ok(lines) => Standing::ForSale(lines.iter().map(|line| line.coins).sum()),
            Err(_) => Standing::Closed,
        }
    }

    /// O que as peças que faltam custariam uma a uma.
    pub(super) fn separate_price(&self, set: &str) -> i64 {
        let items = find_set(set).map_or(&[][..], |set| set.items);
        let missing = items.iter().filter(|key| !can_use(key, &self.owned));
        missing
            .filter_map(|key| match find_item(key)?.price {
                Price::Coins(coins) => Some(coins),
                _ => None,
            })
            .sum()
    }

    /// Dias até juntar `missing` moedas no ritmo das últimas duas semanas.
    pub(super) fn days_to_earn(&self, missing: i64, today: NaiveDate) -> Option<i64> {
        let earned: i64 = (0..PACE_DAYS)
            .map(|back| coins_earned_on(self.entries(), today - Days::new(back)))
            .sum();
        let days = i64::try_from(PACE_DAYS).ok()?;
        (earned > 0).then(|| (missing * days + earned - 1) / earned)
    }

    pub(super) fn bonuses(&self, today: NaiveDate) -> [Bonus; 3] {
        let entries = self.entries();
        let done = checkins_in_month(&checkin_days(entries), today);
        MONTH_BONUSES.map(|(needed, coins)| Bonus {
            needed,
            coins,
            paid: month_bonus_paid(entries, today, needed),
            missing: needed.saturating_sub(done),
        })
    }

    /// Dia em que o próximo bônus chega, se nenhum check-in faltar até lá.
    pub(super) fn next_bonus_day(&self, today: NaiveDate) -> Option<NaiveDate> {
        let next = self.bonuses(today).into_iter().find(|bonus| !bonus.paid)?;
        let done_today = checkin_days(self.entries()).contains(&today);
        let ahead = next.missing.max(1) - usize::from(!done_today);
        let day = today.checked_add_days(Days::new(u64::try_from(ahead).ok()?))?;
        (day.month() == today.month()).then_some(day)
    }

    /// Lançamentos do filtro, do mais novo para o mais antigo.
    pub(super) fn ledger(&self, today: NaiveDate) -> Vec<LedgerRow> {
        let WalletView::Ready(book) = &self.wallet else {
            return Vec::new();
        };
        let mut balance = 0;
        let mut rows = Vec::with_capacity(book.entries.len());
        for entry in &book.entries {
            balance += entry.amount;
            let wanted = match self.filter {
                LedgerFilter::All => true,
                LedgerFilter::Earned => entry.amount > 0,
                LedgerFilter::Spent => entry.amount < 0,
            };
            if wanted {
                rows.push(LedgerRow {
                    when: when(entry, today),
                    origin: origin(entry, book),
                    coins: entry.amount,
                    balance,
                });
            }
        }
        rows.reverse();
        rows
    }

    /// Comprados que não existem mais no catálogo.
    pub(super) fn unknown_items(&self) -> Vec<&str> {
        let unknown = self.owned.iter().filter(|key| find_item(key).is_none());
        unknown.map(String::as_str).collect()
    }
}

/// `hoje 10:12`, `ontem 08:30`, `21/12 16:20`.
fn when(entry: &SignedWalletEntry, today: NaiveDate) -> String {
    let hour = entry.created_at.format("%H:%M");
    let day = entry.day();
    match (today - day).num_days() {
        0 => format!("hoje {hour}"),
        1 => format!("ontem {hour}"),
        _ if day.year() == today.year() => format!("{} {hour}", day.format("%d/%m")),
        _ => format!("{} {hour}", day.format("%d/%m/%Y")),
    }
}

/// `Foco · 25 min · Cálculo`, `Check-in diário`, `Loja · Lavanda`.
fn origin(entry: &SignedWalletEntry, book: &WalletBook) -> String {
    let reference = entry.reference_id.as_str();
    match entry.entry_type {
        LedgerEntryType::PomodoroFocus => match book.blocks.get(reference) {
            Some((minutes, Some(title))) => format!("Foco · {minutes} min · {title}"),
            Some((minutes, None)) => format!("Foco · {minutes} min"),
            None => "Foco".to_string(),
        },
        LedgerEntryType::DailyCheckin => match reference.strip_prefix("bonus:") {
            Some(bonus) => {
                let needed = bonus.rsplit(':').next().unwrap_or_default();
                format!("Bônus · {needed}º dia do mês")
            }
            None => "Check-in diário".to_string(),
        },
        LedgerEntryType::ShopPurchase => {
            let name = find_item(reference).map_or(reference, |item| item.name);
            format!("Loja · {name}")
        }
        LedgerEntryType::RoutineGoal => "Meta de rotina".to_string(),
        LedgerEntryType::AchievementReward => "Conquista".to_string(),
        LedgerEntryType::AdminGrant => "Ajuste manual".to_string(),
        LedgerEntryType::StreakFreezePurchase => "Proteção de sequência".to_string(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use chrono::{DateTime, TimeZone, Utc};
    use estudy_domain::EntityId;

    fn at(day: u32, hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
    }

    fn day(day: u32) -> NaiveDate {
        at(day, 0).date_naive()
    }

    fn entry(
        entry_type: LedgerEntryType,
        amount: i64,
        reference_id: &str,
        created_at: DateTime<Utc>,
    ) -> SignedWalletEntry {
        SignedWalletEntry {
            id: EntityId::new_v7(),
            seq: 0,
            entry_type,
            amount,
            reference_id: reference_id.to_string(),
            idempotency_key: String::new(),
            created_at,
            prev_hash: String::new(),
            hmac_sig: String::new(),
        }
    }

    fn shop(entries: Vec<SignedWalletEntry>, locked: bool) -> ShopState {
        let balance = entries.iter().map(|entry| entry.amount).sum();
        let mut state = ShopState::default();
        state.set_wallet(WalletView::Ready(Box::new(WalletBook {
            entries,
            balance,
            locked,
            blocks: std::iter::once(("b1".to_string(), (25, Some("Cálculo".to_string()))))
                .collect(),
        })));
        state
    }

    #[test]
    fn the_ledger_reads_from_newest_to_oldest_with_the_balance_of_each_moment() {
        use LedgerEntryType::{DailyCheckin, PomodoroFocus, ShopPurchase};
        let mut state = shop(
            vec![
                entry(DailyCheckin, 100, "checkin:2026-12-21", at(21, 8)),
                entry(ShopPurchase, -80, "tabua_anil", at(22, 9)),
                entry(PomodoroFocus, 5, "b1", at(23, 10)),
            ],
            false,
        );
        let rows = state.ledger(day(23));
        let seen: Vec<_> = rows
            .iter()
            .map(|row| (row.when.as_str(), row.origin.as_str(), row.balance))
            .collect();
        assert_eq!(
            seen,
            [
                ("hoje 10:00", "Foco · 25 min · Cálculo", 25),
                ("ontem 09:00", "Loja · Anil", 20),
                ("21/12 08:00", "Check-in diário", 100),
            ]
        );
        state.filter = LedgerFilter::Spent;
        assert_eq!(state.ledger(day(23)).len(), 1);
    }

    #[test]
    fn standing_tells_what_can_be_done_with_each_item() {
        let bought = entry(LedgerEntryType::ShopPurchase, -80, "tabua_anil", at(22, 9));
        let state = shop(vec![bought], false);
        let worn = BTreeSet::from(["tema_oliva"]);
        assert_eq!(state.standing("tema_oliva", &worn), Standing::Worn);
        assert_eq!(state.standing("tabua_anil", &worn), Standing::Owned);
        assert_eq!(state.standing("conjunto_noite", &worn), Standing::Owned);
        assert_eq!(state.standing("tema_barro", &worn), Standing::ForSale(200));
        assert_eq!(state.standing("conjunto_mar", &worn), Standing::ForSale(60));
        assert_eq!(state.separate_price("conjunto_mar"), 80);
        assert_eq!(state.standing("coelho", &worn), Standing::Soon);
        assert_eq!(state.standing("nada", &worn), Standing::Closed);
    }

    #[test]
    fn a_locked_wallet_blocks_the_check_in_but_takes_nothing_away() {
        let state = shop(Vec::new(), true);
        assert!(!state.usable());
        assert!(!state.can_check_in(day(23)));
        assert!(state.may_use("tema_lavanda"));
        let open = shop(Vec::new(), false);
        assert!(open.can_check_in(day(23)));
        assert!(!open.may_use("tema_lavanda"));
    }

    #[test]
    fn the_next_bonus_lands_after_the_days_that_are_missing() {
        let checkins = |days: std::ops::RangeInclusive<u32>| {
            days.map(|d| {
                let reference = format!("checkin:2026-12-{d:02}");
                entry(LedgerEntryType::DailyCheckin, 5, &reference, at(d, 8))
            })
            .collect()
        };
        // Três feitos, contando hoje: faltam dois dias.
        assert_eq!(
            shop(checkins(1..=3), false).next_bonus_day(day(3)),
            Some(day(5))
        );
        // Hoje ainda não foi: ele conta.
        assert_eq!(
            shop(checkins(1..=3), false).next_bonus_day(day(4)),
            Some(day(5))
        );
        assert_eq!(shop(Vec::new(), false).next_bonus_day(day(30)), None);
    }

    #[test]
    fn the_pace_comes_from_the_last_two_weeks() {
        let gain = entry(LedgerEntryType::PomodoroFocus, 28, "b1", at(20, 9));
        let state = shop(vec![gain], false);
        assert_eq!(state.days_to_earn(5, day(23)), Some(3));
        assert_eq!(shop(Vec::new(), false).days_to_earn(5, day(23)), None);
    }
}
