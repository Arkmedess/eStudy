//! Hábitos de exemplo.

use chrono::Weekday;

use super::{BTreeSet, Datelike, Duration, EntityId, Habit, HabitsState, NaiveDate};

impl HabitsState {
    /// Inicializa uma amostra acolhedora de hábitos alinhada à data atual.
    #[must_use]
    pub fn sample(today: NaiveDate) -> Self {
        let mut reading_dates = BTreeSet::new();
        let mut workout_dates = BTreeSet::new();
        let mut english_dates = BTreeSet::new();
        let mut focus_dates = BTreeSet::new();

        for back in 0..112_i64 {
            let d = today - Duration::days(back);
            // Domingo é folga na maioria das semanas, como no uso de verdade.
            if d.weekday() == Weekday::Sun && back % 3 != 0 {
                continue;
            }
            if back * 37 % 11 < 8 {
                reading_dates.insert(d);
            }
            if back * 29 % 13 < 8 {
                workout_dates.insert(d);
            }
            if back * 41 % 17 < 13 {
                english_dates.insert(d);
            }
            if back < 6 || back * 23 % 19 < 17 {
                focus_dates.insert(d);
            }
        }

        Self {
            habits: vec![
                Habit {
                    id: EntityId::new_v7(),
                    title: "Leitura".to_string(),
                    subtitle: "20 páginas antes de dormir".to_string(),
                    color_index: 3,
                    weekly_goal: 6,
                    completed_dates: reading_dates,
                },
                Habit {
                    id: EntityId::new_v7(),
                    title: "Academia".to_string(),
                    subtitle: "Treino de força · 50 min".to_string(),
                    color_index: 0,
                    weekly_goal: 4,
                    completed_dates: workout_dates,
                },
                Habit {
                    id: EntityId::new_v7(),
                    title: "Estudar Inglês".to_string(),
                    subtitle: "Active recall e listening · 25 min".to_string(),
                    color_index: 2,
                    weekly_goal: 6,
                    completed_dates: english_dates,
                },
                Habit {
                    id: EntityId::new_v7(),
                    title: "Revisão Espaçada".to_string(),
                    subtitle: "Flashcards do dia".to_string(),
                    color_index: 4,
                    weekly_goal: 7,
                    completed_dates: focus_dates,
                },
            ],
            ..Self::empty(today)
        }
    }
}
