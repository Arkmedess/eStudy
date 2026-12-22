//! Repositório transacional `SQLite` para o módulo de Estudos (sem consultas N+1).

use chrono::{DateTime, Duration, NaiveDate, SecondsFormat, Utc};
use estudy_domain::{
    EntityId, ErrorNote, Flashcard, RecallRating, ReviewAlgorithm, SpacedReview, StudyModality,
    StudySessionRecord, StudySubject, StudyTopic,
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageError;

#[derive(Debug, Default, Serialize, Deserialize)]
struct TopicExtra {
    #[serde(default)]
    part: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    position: u32,
    #[serde(default)]
    recalled: u32,
    #[serde(default)]
    forgot: u32,
    #[serde(default)]
    card_ids: Vec<String>,
    #[serde(default)]
    error_ids: Vec<String>,
    #[serde(default)]
    note_ids: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct SubjectExtra {
    #[serde(default)]
    color_index: usize,
    #[serde(default)]
    completed_minutes: u16,
    #[serde(default)]
    exam_date: Option<NaiveDate>,
    #[serde(default)]
    book_ids: Vec<String>,
    #[serde(default)]
    task_ids: Vec<String>,
}

fn id_strings(ids: &[EntityId]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

fn parse_ids(raw: &[String]) -> Vec<EntityId> {
    raw.iter()
        .filter_map(|id| EntityId::parse(id).ok())
        .collect()
}

/// Fotografia em lote de todos os dados ativos do módulo de Estudos no `SQLite`.
#[derive(Debug, Clone, Default)]
pub struct StudiesSnapshot {
    /// Matérias do ciclo contínuo ordenadas por `cycle_position`.
    pub subjects: Vec<StudySubject>,
    /// Revisões espaçadas ativas ordenadas por vencimento.
    pub reviews: Vec<SpacedReview>,
    /// Flashcards ativos ordenados por próxima revisão.
    pub flashcards: Vec<Flashcard>,
    /// Registros ativos do Caderno de Erros.
    pub error_notes: Vec<ErrorNote>,
    /// Sessões de estudo registradas para gráficos e estatísticas.
    pub sessions: Vec<StudySessionRecord>,
    /// Assuntos do sumário das matérias.
    pub topics: Vec<StudyTopic>,
}

/// Operações de persistência do módulo de Estudos em `SQLite`.
pub struct SqliteStudiesRepository;

impl SqliteStudiesRepository {
    /// Carrega matérias, revisões, flashcards, erros, sessões e assuntos em 6 consultas (sem N+1).
    pub fn load_all(conn: &Connection) -> Result<StudiesSnapshot, StorageError> {
        Ok(StudiesSnapshot {
            subjects: load_subjects(conn)?,
            reviews: load_reviews(conn)?,
            flashcards: load_flashcards(conn)?,
            error_notes: load_error_notes(conn)?,
            sessions: load_study_sessions(conn)?,
            topics: load_topics(conn)?,
        })
    }

    /// Salva (upsert) um assunto do sumário em `study_topics`.
    ///
    /// Recriar um assunto apagado reaproveita a linha antiga, por causa do nome único na matéria.
    pub fn save_topic(
        conn: &Connection,
        topic: &StudyTopic,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        let extra = TopicExtra {
            part: topic.part.clone(),
            note: topic.note.clone(),
            position: topic.position,
            recalled: topic.recalled,
            forgot: topic.forgot,
            card_ids: id_strings(&topic.card_ids),
            error_ids: id_strings(&topic.error_ids),
            note_ids: id_strings(&topic.note_ids),
        };
        let extra_json = serde_json::to_string(&extra).unwrap_or_else(|_| "{}".to_string());
        // Um assunto apagado não pode impedir outro de assumir o nome.
        conn.execute(
            "DELETE FROM study_topics
             WHERE subject_id = ?1 AND title = ?2 AND id <> ?3 AND deleted_at IS NOT NULL",
            params![
                topic.subject_id.to_string(),
                topic.title,
                topic.id.to_string()
            ],
        )?;
        conn.execute(
            "INSERT INTO study_topics (id, subject_id, title, extra_json, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                extra_json = excluded.extra_json,
                updated_at = excluded.updated_at,
                deleted_at = NULL
             ON CONFLICT(subject_id, title) DO UPDATE SET
                extra_json = excluded.extra_json,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                topic.id.to_string(),
                topic.subject_id.to_string(),
                topic.title,
                extra_json,
                now_iso,
            ],
        )?;
        Ok(())
    }

    /// Marca um assunto como excluído (*soft delete*).
    pub fn delete_topic(
        conn: &Connection,
        topic_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE study_topics SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, topic_id.to_string()],
        )?;
        Ok(())
    }

    /// Salva (upsert) uma disciplina do ciclo contínuo em `study_subjects`.
    pub fn save_subject(
        conn: &Connection,
        subject: &StudySubject,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        let extra = SubjectExtra {
            color_index: subject.color_index,
            completed_minutes: subject.completed_minutes,
            exam_date: subject.exam_date,
            book_ids: id_strings(&subject.book_ids),
            task_ids: id_strings(&subject.task_ids),
        };
        let extra_json = serde_json::to_string(&extra).unwrap_or_else(|_| "{}".to_string());
        let id_str = subject.id.to_string();

        conn.execute(
            "INSERT INTO study_subjects (
                id, name, color_token, cycle_position, target_minutes,
                active_in_cycle, extra_json, created_at, updated_at
             ) VALUES (?1, ?2, 'accent', ?3, ?4, ?5, ?6, ?7, ?7)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                cycle_position = excluded.cycle_position,
                target_minutes = excluded.target_minutes,
                active_in_cycle = excluded.active_in_cycle,
                extra_json = excluded.extra_json,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                id_str,
                subject.name,
                i64::from(subject.cycle_position),
                i64::from(subject.target_minutes.max(1)),
                i64::from(subject.active_in_cycle),
                extra_json,
                now_iso,
            ],
        )?;
        Ok(())
    }

    /// Marca uma disciplina como excluída (*soft delete*).
    pub fn delete_subject(
        conn: &Connection,
        subject_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE study_subjects SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, subject_id.to_string()],
        )?;
        Ok(())
    }

    /// Salva (upsert) uma revisão espaçada em `spaced_reviews`.
    pub fn save_review(
        conn: &Connection,
        review: &SpacedReview,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        let due_str = review.due_date.format("%Y-%m-%d").to_string();
        let completed_iso = review
            .completed_at
            .map(|dt| dt.to_rfc3339_opts(SecondsFormat::Secs, true));

        conn.execute(
            "INSERT INTO spaced_reviews (
                id, subject_id, topic_title, algorithm, interval_days,
                ease_factor, stability, difficulty, due_date, completed_at,
                created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)
             ON CONFLICT(id) DO UPDATE SET
                subject_id = excluded.subject_id,
                topic_title = excluded.topic_title,
                algorithm = excluded.algorithm,
                interval_days = excluded.interval_days,
                ease_factor = excluded.ease_factor,
                stability = excluded.stability,
                difficulty = excluded.difficulty,
                due_date = excluded.due_date,
                completed_at = excluded.completed_at,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                review.id.to_string(),
                review.subject_id.to_string(),
                review.topic_title,
                review.algorithm.as_db_str(),
                i64::from(review.interval_days.max(1)),
                review.ease_factor,
                review.stability,
                review.difficulty,
                due_str,
                completed_iso,
                now_iso,
            ],
        )?;
        Ok(())
    }

    /// Marca uma revisão espaçada como excluída (*soft delete*).
    pub fn delete_review(
        conn: &Connection,
        review_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE spaced_reviews SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, review_id.to_string()],
        )?;
        Ok(())
    }

    /// Salva (upsert) um flashcard em `flashcards`.
    pub fn save_flashcard(
        conn: &Connection,
        card: &Flashcard,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        let due_str = card.due_date.format("%Y-%m-%d").to_string();
        let rating_str = card.last_rating.map(RecallRating::as_db_str);

        conn.execute(
            "INSERT INTO flashcards (
                id, subject_id, front_md, back_md, due_at, interval_days,
                ease_factor, reps, lapses, last_rating, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)
             ON CONFLICT(id) DO UPDATE SET
                subject_id = excluded.subject_id,
                front_md = excluded.front_md,
                back_md = excluded.back_md,
                due_at = excluded.due_at,
                interval_days = excluded.interval_days,
                ease_factor = excluded.ease_factor,
                reps = excluded.reps,
                lapses = excluded.lapses,
                last_rating = excluded.last_rating,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                card.id.to_string(),
                card.subject_id.to_string(),
                card.front_md,
                card.back_md,
                due_str,
                i64::from(card.interval_days),
                card.ease_factor,
                i64::from(card.reps),
                i64::from(card.lapses),
                rating_str,
                now_iso,
            ],
        )?;
        Ok(())
    }

    /// Marca um flashcard como excluído (*soft delete*).
    pub fn delete_flashcard(
        conn: &Connection,
        card_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE flashcards SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, card_id.to_string()],
        )?;
        Ok(())
    }

    /// Salva (upsert) um item no Caderno de Erros (`error_notebook`).
    pub fn save_error_note(
        conn: &Connection,
        note: &ErrorNote,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let created_iso = note.created_at.to_rfc3339_opts(SecondsFormat::Secs, true);
        let updated_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "INSERT INTO error_notebook (
                id, subject_id, question_summary, mistake_reason, correction_md,
                created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                subject_id = excluded.subject_id,
                question_summary = excluded.question_summary,
                mistake_reason = excluded.mistake_reason,
                correction_md = excluded.correction_md,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                note.id.to_string(),
                note.subject_id.to_string(),
                note.question_summary,
                note.mistake_reason,
                note.correction_md,
                created_iso,
                updated_iso,
            ],
        )?;
        Ok(())
    }

    /// Marca um registro do Caderno de Erros como excluído (*soft delete*).
    pub fn delete_error_note(
        conn: &Connection,
        note_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE error_notebook SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, note_id.to_string()],
        )?;
        Ok(())
    }

    /// Marca um registro de estudo como excluído (*soft delete*).
    pub fn delete_study_session(
        conn: &Connection,
        session_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE study_sessions SET deleted_at = ?1 WHERE id = ?2",
            params![now_iso, session_id.to_string()],
        )?;
        Ok(())
    }

    /// Grava um registro de sessão de estudo (minutos e questões) para estatísticas.
    pub fn insert_study_session(
        conn: &Connection,
        session: &StudySessionRecord,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let subj_str = session.subject_id.to_string();
        let subj_exists: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM study_subjects WHERE id = ?1)",
            [&subj_str],
            |row| row.get(0),
        )?;
        let subject_fk = subj_exists.then_some(subj_str);

        let mins = session.duration_minutes.max(1);
        let base_dt = session
            .session_date
            .and_hms_opt(12, 0, 0)
            .map_or(now, |naive| DateTime::from_naive_utc_and_offset(naive, Utc));
        let started_iso = base_dt.to_rfc3339_opts(SecondsFormat::Secs, true);
        let ended_iso = (base_dt + Duration::minutes(i64::from(mins)))
            .to_rfc3339_opts(SecondsFormat::Secs, true);
        let date_str = session.session_date.format("%Y-%m-%d").to_string();

        conn.execute(
            "INSERT OR IGNORE INTO study_sessions (
                id, subject_id, modality, duration_minutes, questions_total,
                questions_right, session_date, started_at, ended_at, created_at, topic_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10,
                (SELECT id FROM study_topics WHERE id = ?11))",
            params![
                session.id.to_string(),
                subject_fk,
                session.modality.as_db_str(),
                i64::from(mins),
                i64::from(session.questions_total),
                i64::from(session.questions_right.min(session.questions_total)),
                date_str,
                started_iso,
                ended_iso,
                ended_iso,
                session.topic_id.map(|id| id.to_string()),
            ],
        )?;
        Ok(())
    }
}

fn load_subjects(conn: &Connection) -> Result<Vec<StudySubject>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, cycle_position, target_minutes, active_in_cycle, extra_json
         FROM study_subjects
         WHERE deleted_at IS NULL
         ORDER BY cycle_position ASC, created_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (raw_id, name, pos, target_mins, active, extra_raw) = row?;
        let extra: SubjectExtra = serde_json::from_str(&extra_raw).unwrap_or_default();
        out.push(StudySubject {
            id: EntityId::parse(&raw_id)?,
            name,
            color_index: extra.color_index,
            cycle_position: u32::try_from(pos.max(0)).unwrap_or(0),
            target_minutes: u16::try_from(target_mins.max(1)).unwrap_or(60),
            completed_minutes: extra.completed_minutes,
            active_in_cycle: active != 0,
            exam_date: extra.exam_date,
            book_ids: parse_ids(&extra.book_ids),
            task_ids: parse_ids(&extra.task_ids),
        });
    }
    Ok(out)
}

fn load_topics(conn: &Connection) -> Result<Vec<StudyTopic>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, subject_id, title, extra_json FROM study_topics
         WHERE deleted_at IS NULL
         ORDER BY created_at ASC, id ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (raw_id, raw_sub, title, extra_raw) = row?;
        let extra: TopicExtra = serde_json::from_str(&extra_raw).unwrap_or_default();
        out.push(StudyTopic {
            id: EntityId::parse(&raw_id)?,
            subject_id: EntityId::parse(&raw_sub)?,
            title,
            part: extra.part,
            note: extra.note,
            position: extra.position,
            recalled: extra.recalled,
            forgot: extra.forgot,
            card_ids: parse_ids(&extra.card_ids),
            error_ids: parse_ids(&extra.error_ids),
            note_ids: parse_ids(&extra.note_ids),
        });
    }
    Ok(out)
}

fn load_reviews(conn: &Connection) -> Result<Vec<SpacedReview>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, subject_id, topic_title, algorithm, interval_days,
                ease_factor, stability, difficulty, due_date, completed_at
         FROM spaced_reviews
         WHERE deleted_at IS NULL
         ORDER BY due_date ASC, created_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, f64>(5)?,
            row.get::<_, f64>(6)?,
            row.get::<_, f64>(7)?,
            row.get::<_, String>(8)?,
            row.get::<_, Option<String>>(9)?,
        ))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (raw_id, raw_sub, topic, algo_raw, int_days, ease, stab, diff, due_raw, comp_raw) =
            row?;
        let due_date = NaiveDate::parse_from_str(&due_raw, "%Y-%m-%d")
            .unwrap_or_else(|_| Utc::now().date_naive());
        let completed_at = comp_raw
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Utc));

        out.push(SpacedReview {
            id: EntityId::parse(&raw_id)?,
            subject_id: EntityId::parse(&raw_sub)?,
            topic_title: topic,
            algorithm: ReviewAlgorithm::from_db_str(&algo_raw),
            interval_days: u16::try_from(int_days.max(1)).unwrap_or(1),
            ease_factor: ease,
            stability: stab,
            difficulty: diff,
            due_date,
            completed_at,
        });
    }
    Ok(out)
}

fn load_flashcards(conn: &Connection) -> Result<Vec<Flashcard>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, subject_id, front_md, back_md, due_at, interval_days,
                ease_factor, reps, lapses, last_rating
         FROM flashcards
         WHERE deleted_at IS NULL
         ORDER BY due_at ASC, created_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, f64>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, i64>(8)?,
            row.get::<_, Option<String>>(9)?,
        ))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (raw_id, raw_sub, front, back, due_raw, int_days, ease, reps, lapses, rating_raw) =
            row?;
        let due_prefix = due_raw.get(..10).unwrap_or(&due_raw);
        let due_date = NaiveDate::parse_from_str(due_prefix, "%Y-%m-%d")
            .unwrap_or_else(|_| Utc::now().date_naive());

        out.push(Flashcard {
            id: EntityId::parse(&raw_id)?,
            subject_id: EntityId::parse(&raw_sub)?,
            front_md: front,
            back_md: back,
            due_date,
            interval_days: u16::try_from(int_days.max(0)).unwrap_or(0),
            ease_factor: ease,
            reps: u32::try_from(reps.max(0)).unwrap_or(0),
            lapses: u32::try_from(lapses.max(0)).unwrap_or(0),
            last_rating: rating_raw.as_deref().and_then(RecallRating::from_db_str),
        });
    }
    Ok(out)
}

fn load_error_notes(conn: &Connection) -> Result<Vec<ErrorNote>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, subject_id, question_summary, mistake_reason, correction_md, created_at
         FROM error_notebook
         WHERE deleted_at IS NULL
         ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (raw_id, raw_sub, question, reason, correction, created_raw) = row?;
        let created_at = DateTime::parse_from_rfc3339(&created_raw)
            .map_or_else(|_| Utc::now(), |dt| dt.with_timezone(&Utc));
        out.push(ErrorNote {
            id: EntityId::parse(&raw_id)?,
            subject_id: EntityId::parse(&raw_sub)?,
            question_summary: question,
            mistake_reason: reason,
            correction_md: correction,
            created_at,
        });
    }
    Ok(out)
}

fn load_study_sessions(conn: &Connection) -> Result<Vec<StudySessionRecord>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, subject_id, modality, duration_minutes, questions_total,
                questions_right, session_date, topic_id
         FROM study_sessions
         WHERE deleted_at IS NULL AND subject_id IS NOT NULL
         ORDER BY session_date DESC, ended_at DESC
         LIMIT 2000",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, Option<String>>(7)?,
        ))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (raw_id, raw_sub, mod_raw, mins, q_total, q_right, date_raw, topic_raw) = row?;
        let session_date = NaiveDate::parse_from_str(&date_raw, "%Y-%m-%d")
            .unwrap_or_else(|_| Utc::now().date_naive());
        out.push(StudySessionRecord {
            id: EntityId::parse(&raw_id)?,
            subject_id: EntityId::parse(&raw_sub)?,
            modality: StudyModality::from_db_str(&mod_raw),
            duration_minutes: u16::try_from(mins.max(1)).unwrap_or(1),
            questions_total: u16::try_from(q_total.max(0)).unwrap_or(0),
            questions_right: u16::try_from(q_right.max(0)).unwrap_or(0),
            session_date,
            topic_id: topic_raw.and_then(|id| EntityId::parse(&id).ok()),
        });
    }
    Ok(out)
}
