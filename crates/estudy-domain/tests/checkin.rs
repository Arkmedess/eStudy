//! Regras do check-in: um por dia, bônus pela soma do mês e relógio que não volta.

#![allow(clippy::unwrap_used)]

use chrono::NaiveDate;
use estudy_domain::{
    CHECKIN_COINS, CheckinStatus, DAILY_COIN_CAP, EntityId, LedgerEntryType, SignedWalletEntry,
    checkin_credits, checkin_days, checkin_status, checkins_in_month, coins_earned_on,
    coins_left_on,
};

fn day(month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, month, day).unwrap()
}

fn entry(kind: LedgerEntryType, amount: i64, reference: &str, on: NaiveDate) -> SignedWalletEntry {
    SignedWalletEntry {
        id: EntityId::new_v7(),
        seq: 1,
        prev_hash: String::new(),
        entry_type: kind,
        amount,
        reference_id: reference.to_string(),
        idempotency_key: String::new(),
        created_at: on.and_hms_opt(12, 0, 0).unwrap().and_utc(),
        hmac_sig: String::new(),
    }
}

/// Faz o check-in do dia e devolve quanto entrou.
fn check_in(entries: &mut Vec<SignedWalletEntry>, on: NaiveDate) -> i64 {
    let credits = checkin_credits(entries, on);
    let total = credits.iter().map(|credit| credit.amount).sum();
    entries.extend(credits.iter().map(|credit| {
        entry(
            LedgerEntryType::DailyCheckin,
            credit.amount,
            &credit.reference_id,
            on,
        )
    }));
    total
}

#[test]
fn a_day_pays_once() {
    let mut entries = Vec::new();
    assert_eq!(check_in(&mut entries, day(12, 23)), CHECKIN_COINS);
    assert_eq!(checkin_status(&entries, day(12, 23)), CheckinStatus::Done);
    assert_eq!(check_in(&mut entries, day(12, 23)), 0);
    assert_eq!(check_in(&mut entries, day(12, 24)), CHECKIN_COINS);
}

#[test]
fn month_bonuses_add_up_even_with_missed_days() {
    let mut entries = Vec::new();
    // Um dia sim, um dia não: 16 check-ins em dezembro.
    let paid: Vec<i64> = (1..=31)
        .step_by(2)
        .map(|date| check_in(&mut entries, day(12, date)))
        .collect();
    assert_eq!(paid[4], 25, "5º dia");
    assert_eq!(paid[9], 35, "10º dia");
    assert_eq!(paid.iter().sum::<i64>(), 16 * 5 + 20 + 30);
    assert_eq!(checkins_in_month(&checkin_days(&entries), day(12, 31)), 16);
}

#[test]
fn a_new_month_starts_counting_again() {
    let mut entries = Vec::new();
    for date in 27..=30 {
        check_in(&mut entries, day(11, date));
    }
    assert_eq!(check_in(&mut entries, day(12, 1)), CHECKIN_COINS);
}

#[test]
fn turning_the_clock_back_pays_nothing() {
    let mut entries = Vec::new();
    check_in(&mut entries, day(12, 23));
    for past in [day(12, 22), day(11, 5), day(1, 1)] {
        assert_eq!(
            checkin_status(&entries, past),
            CheckinStatus::ClockBehind(day(12, 23))
        );
        assert_eq!(check_in(&mut entries, past), 0);
    }

    let focus = vec![entry(LedgerEntryType::PomodoroFocus, 5, "s", day(12, 23))];
    assert_eq!(
        checkin_status(&focus, day(12, 22)),
        CheckinStatus::ClockBehind(day(12, 23)),
        "qualquer lançamento marca até onde o tempo já andou"
    );
}

#[test]
fn the_cap_leaves_room_for_todays_checkin() {
    let today = day(12, 23);
    let kind = LedgerEntryType::PomodoroFocus;
    assert_eq!(coins_left_on(&[], today, kind), DAILY_COIN_CAP - 5);

    let mut entries = vec![entry(kind, 145, "s", today)];
    assert_eq!(coins_left_on(&entries, today, kind), 0);
    assert_eq!(check_in(&mut entries, today), CHECKIN_COINS);
    assert_eq!(coins_earned_on(&entries, today), DAILY_COIN_CAP);
}

#[test]
fn a_bonus_that_does_not_fit_waits_for_the_next_checkin() {
    let mut entries = Vec::new();
    for date in 1..=4 {
        check_in(&mut entries, day(12, date));
    }
    entries.push(entry(LedgerEntryType::PomodoroFocus, 130, "s", day(12, 5)));
    assert_eq!(check_in(&mut entries, day(12, 5)), CHECKIN_COINS);
    assert_eq!(check_in(&mut entries, day(12, 6)), CHECKIN_COINS + 20);
    assert_eq!(check_in(&mut entries, day(12, 7)), CHECKIN_COINS);
}
