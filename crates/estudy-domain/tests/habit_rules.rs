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
fn the_entry_text_of_a_habit_parses_back_to_it() {
    let mut reading = habit("Ler", 5, &[]);
    reading.subtitle = "20 páginas".to_string();
    assert_eq!(entry(&reading.entry_text()), owned("Ler", "20 páginas", 5));
    assert_eq!(habit("Meditar", 7, &[]).entry_text(), "Meditar");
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
fn a_habit_is_due_until_done_today_or_the_week_goal_is_met() {
    assert!(habit("Academia", 2, &[14]).is_due(day(16)));
    assert!(!habit("Academia", 2, &[14, 15]).is_due(day(16)));
    assert!(!habit("Meditar", 7, &[16]).is_due(day(16)));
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
fn the_share_of_the_goal_compares_marks_with_what_the_period_asked_for() {
    let daily = habit("Ler", 7, &[18, 19, 20, 21, 22]);
    assert!((daily.goal_share(day(22), 10) - 0.5).abs() < 0.001);

    let twice = habit("Academia", 2, &[2, 9, 10, 16, 17]);
    assert!((twice.goal_share(day(22), 7) - 1.0).abs() < 0.001);
    assert!((twice.goal_share(day(22), 21) - (5.0 / 6.0)).abs() < 0.001);
}
