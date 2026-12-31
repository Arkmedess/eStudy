//! Módulo de Agenda.

use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};
use estudy_domain::{
    CalendarEvent, CalendarOccurrence, EntityId, expand_calendar_items, same_topic,
};
use estudy_storage::{SqliteCalendarRepository, SqliteProjectRepository, StorageError};
use rusqlite::Connection;

use crate::Saved;
use crate::error::{AppError, body, id, missing, title};

/// Compromisso a criar.
#[derive(Debug, Clone)]
pub struct NewEvent {
    /// Título.
    pub title: String,
    /// Detalhes.
    pub description: String,
    /// Dia.
    pub day: NaiveDate,
    /// Início; sem ele, ocupa o dia todo.
    pub start: Option<NaiveTime>,
    /// Fim; sem ele, dura uma hora.
    pub end: Option<NaiveTime>,
}

/// Casos de uso da Agenda.
pub struct AgendaService;

impl AgendaService {
    /// Compromissos e prazos de `from` a `to`, em ordem de dia e horário.
    pub fn between(
        conn: &Connection,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<CalendarOccurrence>, StorageError> {
        let events = SqliteCalendarRepository::list_events(conn)?;
        let tasks = SqliteProjectRepository::list_tasks(conn)?;
        Ok(expand_calendar_items(&events, &tasks, from, to))
    }

    /// Cria um compromisso; o mesmo título no mesmo início não entra duas vezes.
    pub fn create(
        conn: &mut Connection,
        new: &NewEvent,
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        let title = title(&new.title, "título")?;
        let description = body(&new.description, "detalhes")?;
        let (starts_at, ends_at) = span(new)?;
        let known = SqliteCalendarRepository::list_events(conn)?
            .into_iter()
            .find(|event| event.starts_at == starts_at && same_topic(&event.title, &title));
        if let Some(event) = known {
            return Ok(Saved::new(event.id, &event.title, false));
        }
        let event = CalendarEvent {
            id: EntityId::new_v7(),
            title,
            description,
            project_id: None,
            starts_at,
            ends_at,
            all_day: new.start.is_none(),
            recurrence: None,
            color_token: "accent".to_string(),
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        SqliteCalendarRepository::save_event(conn, &event, None)?;
        Ok(Saved::new(event.id, &event.title, true))
    }

    /// Apaga um compromisso e as repetições dele; devolve o que saiu, para poder voltar atrás.
    pub fn delete(
        conn: &mut Connection,
        event_id: &str,
        now: DateTime<Utc>,
    ) -> Result<CalendarEvent, AppError> {
        let wanted = id(event_id)?;
        let events = SqliteCalendarRepository::list_events(conn)?;
        let found = events.into_iter().find(|event| event.id == wanted);
        let event = found.ok_or_else(|| missing("compromisso não encontrado"))?;
        SqliteCalendarRepository::soft_delete_event(conn, &wanted, now)?;
        Ok(event)
    }

    /// Traz de volta um compromisso apagado.
    pub fn restore(
        conn: &mut Connection,
        mut event: CalendarEvent,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        event.updated_at = now;
        Ok(SqliteCalendarRepository::save_event(conn, &event, None)?)
    }
}

fn span(new: &NewEvent) -> Result<(DateTime<Utc>, DateTime<Utc>), AppError> {
    let last = new.day.and_hms_opt(23, 59, 0).unwrap_or_default();
    let Some(start) = new.start else {
        if new.end.is_some() {
            return Err(AppError::Invalid("fim: falta o início".to_string()));
        }
        return Ok((new.day.and_time(NaiveTime::MIN).and_utc(), last.and_utc()));
    };
    let from = new.day.and_time(start);
    let to = new.end.map_or_else(
        || (from + Duration::hours(1)).min(last),
        |end| new.day.and_time(end),
    );
    if to <= from {
        return Err(AppError::Invalid(
            "fim: precisa ser depois do início, no mesmo dia".to_string(),
        ));
    }
    Ok((from.and_utc(), to.and_utc()))
}
