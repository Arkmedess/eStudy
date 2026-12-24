//! Compromissos de exemplo.

use estudy_domain::Project;

use super::{
    CalendarEvent, CalendarState, DateTime, Duration, EntityId, NaiveDate, RecurrenceRule, Utc,
    combine_utc,
};

impl CalendarState {
    /// Cria estado inicial com eventos realistas vinculados à data atual.
    #[must_use]
    pub fn sample(today: NaiveDate, now_utc: DateTime<Utc>, projects: &[Project]) -> Self {
        let first_proj = projects.first().map(|proj| proj.id);
        let second_proj = projects.get(1).map(|proj| proj.id);

        let events = vec![
            CalendarEvent {
                id: EntityId::new_v7(),
                title: "Bloco de revisão diária".to_string(),
                description: "Revisões espaçadas e flashcards".to_string(),
                project_id: second_proj,
                starts_at: combine_utc(today, 9, 0),
                ends_at: combine_utc(today, 10, 0),
                all_day: false,
                recurrence: Some(RecurrenceRule::Daily),
                color_token: "accent".to_string(),
                tags: vec!["estudos".to_string()],
                created_at: now_utc,
                updated_at: now_utc,
            },
            CalendarEvent {
                id: EntityId::new_v7(),
                title: "Desenvolvimento eStudy".to_string(),
                description: "Sessão focada na entrega atual".to_string(),
                project_id: first_proj,
                starts_at: combine_utc(today, 14, 0),
                ends_at: combine_utc(today, 16, 30),
                all_day: false,
                recurrence: Some(RecurrenceRule::Weekly),
                color_token: "accent".to_string(),
                tags: vec!["rust".to_string()],
                created_at: now_utc,
                updated_at: now_utc,
            },
            CalendarEvent {
                id: EntityId::new_v7(),
                title: "Sprint de Estudos".to_string(),
                description: "Evento multi-dia de preparação".to_string(),
                project_id: second_proj,
                starts_at: combine_utc(today, 0, 0),
                ends_at: combine_utc(today + Duration::days(2), 23, 59),
                all_day: true,
                recurrence: None,
                color_token: "warning".to_string(),
                tags: vec!["foco".to_string()],
                created_at: now_utc,
                updated_at: now_utc,
            },
        ];

        Self {
            events,
            ..Self::empty(today)
        }
    }
}
