//! Check-in diário: um por dia do calendário, com bônus pela soma de dias no mês.
//!
//! Tudo é lido dos lançamentos assinados da carteira; não há contador à parte para adulterar.

use std::collections::BTreeSet;

use chrono::{Datelike, NaiveDate};

use crate::ids::EntityId;
use crate::wallet::{DAILY_COIN_CAP, LedgerEntryType, SignedWalletEntry, coins_earned_on};

/// Moedas de cada check-in.
pub const CHECKIN_COINS: i64 = 5;
/// Bônus do mês: quantos dias e quantas moedas. Faltar não zera a conta.
pub const MONTH_BONUSES: [(usize, i64); 3] = [(5, 20), (10, 30), (20, 40)];

const DAY_PREFIX: &str = "checkin:";
const BONUS_PREFIX: &str = "bonus:";

/// Crédito que um check-in gera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckinCredit {
    /// Moedas.
    pub amount: i64,
    /// Referência assinada: `checkin:2026-12-23` ou `bonus:2026-12:5`.
    pub reference_id: String,
}

impl CheckinCredit {
    /// Chave que impede o mesmo crédito duas vezes para o mesmo perfil.
    #[must_use]
    pub fn idempotency_key(&self, profile_id: &EntityId) -> String {
        format!("{}:{profile_id}", self.reference_id)
    }
}

/// Se o check-in de hoje pode ser feito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckinStatus {
    /// Disponível.
    Open,
    /// Já foi feito hoje.
    Done,
    /// O relógio do computador está antes do último registro da carteira.
    ClockBehind(NaiveDate),
}

/// Dias com check-in.
#[must_use]
pub fn checkin_days(entries: &[SignedWalletEntry]) -> BTreeSet<NaiveDate> {
    entries
        .iter()
        .filter(|entry| entry.entry_type == LedgerEntryType::DailyCheckin)
        .filter_map(|entry| entry.reference_id.strip_prefix(DAY_PREFIX)?.parse().ok())
        .collect()
}

/// Dias de check-in no mês de `day`.
#[must_use]
pub fn checkins_in_month(days: &BTreeSet<NaiveDate>, day: NaiveDate) -> usize {
    let month = |date: &NaiveDate| (date.year(), date.month());
    days.iter()
        .filter(|date| month(date) == month(&day))
        .count()
}

/// Situação do check-in no dia.
///
/// Só vale do último registro em diante: voltar o relógio não abre dias passados.
#[must_use]
pub fn checkin_status(entries: &[SignedWalletEntry], today: NaiveDate) -> CheckinStatus {
    if checkin_days(entries).contains(&today) {
        return CheckinStatus::Done;
    }
    match entries.iter().map(SignedWalletEntry::day).max() {
        Some(last) if last > today => CheckinStatus::ClockBehind(last),
        _ => CheckinStatus::Open,
    }
}

/// O que o check-in de hoje credita: o dia e os bônus do mês já alcançados e ainda não pagos.
///
/// O bônus entra inteiro ou espera o próximo check-in do mês, quando o teto do dia deixar.
#[must_use]
pub fn checkin_credits(entries: &[SignedWalletEntry], today: NaiveDate) -> Vec<CheckinCredit> {
    if checkin_status(entries, today) != CheckinStatus::Open {
        return Vec::new();
    }
    let mut credits = vec![CheckinCredit {
        amount: CHECKIN_COINS,
        reference_id: format!("{DAY_PREFIX}{today}"),
    }];
    let mut room = DAILY_COIN_CAP - coins_earned_on(entries, today) - CHECKIN_COINS;
    let count = checkins_in_month(&checkin_days(entries), today) + 1;
    for (needed, amount) in MONTH_BONUSES {
        let reference_id = bonus_reference(today, needed);
        if count < needed || room < amount || has_reference(entries, &reference_id) {
            continue;
        }
        room -= amount;
        credits.push(CheckinCredit {
            amount,
            reference_id,
        });
    }
    credits
}

/// Se o bônus de `needed` dias já foi pago no mês de `day`.
#[must_use]
pub fn month_bonus_paid(entries: &[SignedWalletEntry], day: NaiveDate, needed: usize) -> bool {
    has_reference(entries, &bonus_reference(day, needed))
}

/// O que ainda cabe no dia para um ganho recorrente.
///
/// Até o check-in ser feito, as moedas dele ficam reservadas: um dia de muito foco não o impede.
#[must_use]
pub fn coins_left_on(
    entries: &[SignedWalletEntry],
    day: NaiveDate,
    entry_type: LedgerEntryType,
) -> i64 {
    let left = DAILY_COIN_CAP - coins_earned_on(entries, day);
    let waiting =
        entry_type != LedgerEntryType::DailyCheckin && !checkin_days(entries).contains(&day);
    let reserved = if waiting { CHECKIN_COINS } else { 0 };
    (left - reserved).max(0)
}

fn bonus_reference(day: NaiveDate, needed: usize) -> String {
    format!("{BONUS_PREFIX}{}:{needed}", day.format("%Y-%m"))
}

fn has_reference(entries: &[SignedWalletEntry], reference: &str) -> bool {
    entries.iter().any(|entry| {
        entry.entry_type == LedgerEntryType::DailyCheckin && entry.reference_id == reference
    })
}
