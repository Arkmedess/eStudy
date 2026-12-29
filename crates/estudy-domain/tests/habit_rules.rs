//! Regras da tela de Hábitos: cadastro em uma linha, sequência, pendência e ligações.

#![allow(clippy::expect_used)]

use chrono::NaiveDate;
use estudy_domain::{EntityId, Habit, HabitActivity, Streak, parse_habit_entry};
use std::collections::BTreeSet;

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).expect("data")
}

fn habit(title: &str, weekly_goal: u8, done: &[u32]) -> Habit {
    Habit {
        id: EntityId::new_v7(),
        title: title.to_string(),
        subtitle: String::new(),
        color_index: 0,
        weekly_goal,
        completed_dates: done.iter().copied().map(day).collect::<BTreeSet<_>>(),
    }
}

fn entry(input: &str) -> (String, String, u8) {
    let parsed = parse_habit_entry(input).expect("entrada válida");
    (parsed.title, parsed.detail, parsed.weekly_goal)
}

fn owned(title: &str, detail: &str, goal: u8) -> (String, String, u8) {
    (title.to_string(), detail.to_string(), goal)
}

#[test]
fn a_single_line_names_the_habit_its_detail_and_the_weekly_goal() {
    assert_eq!(entry("Meditar"), owned("Meditar", "", 7));
    assert_eq!(entry("  Academia 3x "), owned("Academia", "", 3));
    assert_eq!(entry("Correr 2x por semana"), owned("Correr", "", 2));
    assert_eq!(entry("Ler — 20 páginas 5x"), owned("Ler", "20 páginas", 5));
    assert_eq!(
        entry("Alongar - 10 min todo dia"),
        owned("Alongar", "10 min", 7)
    );
    // Fora de 1–7 não é meta: faz parte do nome.
    assert_eq!(entry("Série 10x"), owned("Série 10x", "", 7));
    assert!(parse_habit_entry("   ").is_none());
    assert!(parse_habit_entry("3x").is_none());
}

#[test]
fn a_daily_habit_counts_days_and_a_weekly_one_counts_weeks_on_goal() {
    // Dezembro de 2026: o dia 7 é segunda-feira.
    assert_eq!(
        habit("Meditar", 7, &[13, 14, 15]).streak(day(16)),
        Streak::Days(3)
    );
    let gym = habit("Academia", 2, &[1, 3, 8, 10, 15]);
    assert_eq!(gym.streak(day(16)), Streak::Weeks(2));
    let met = habit("Academia", 2, &[8, 10, 14, 15]);
    assert_eq!(met.streak(day(16)), Streak::Weeks(2));
    assert_eq!(habit("Academia", 2, &[]).streak(day(16)), Streak::Weeks(0));
}

#[test]
fn the_longest_run_survives_a_later_gap() {
    assert_eq!(habit("Meditar", 7, &[1, 2, 3, 4, 8, 9]).longest_run(), 4);
    assert_eq!(habit("Meditar", 7, &[]).longest_run(), 0);
}

#[test]
fn reading_and_studying_reach_the_habits_that_name_them() {
    let reading = HabitActivity::Reading;
    assert!(habit("Leitura", 7, &[]).follows(reading));
    assert!(habit("Ler antes de dormir", 7, &[]).follows(reading));
    assert!(!habit("Academia", 7, &[]).follows(reading));
    let maths = HabitActivity::Study("Cálculo");
    assert!(habit("Estudar", 7, &[]).follows(maths));
    assert!(habit("Revisar cálculo", 7, &[]).follows(maths));
    assert!(!habit("Estudar Inglês", 7, &[]).follows(maths));
    assert!(!habit("Academia", 7, &[]).follows(HabitActivity::Study("")));
    let english = HabitActivity::Study("Inglês Técnico para Negócios");
    assert!(habit("Estudar Inglês", 6, &[]).follows(english));
    assert!(!habit("Estudar para concurso", 6, &[]).follows(english));
    assert!(!habit("Conversar em inglês", 6, &[]).follows(english));
}

#[test]
fn the_month_goal_follows_the_weekly_one() {
    assert_eq!(habit("Ler", 7, &[]).month_goal(2026, 12), 31);
    assert_eq!(habit("Academia", 4, &[]).month_goal(2026, 12), 18);
    assert_eq!(habit("Academia", 4, &[]).month_goal(2026, 2), 16);
    assert_eq!(habit("Faxina", 1, &[]).month_goal(2026, 11), 4);
}

#[test]
fn weekdays_are_counted_from_monday() {
    // 7 e 14 de dezembro de 2026 caem na segunda; 13, no domingo.
    let counts = habit("Ler", 7, &[7, 13, 14]).weekday_counts();
    assert_eq!(counts, [2, 0, 0, 0, 0, 0, 1]);
}
