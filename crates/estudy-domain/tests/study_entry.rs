//! Registro de estudo em uma linha.

#![allow(clippy::expect_used)]

use chrono::NaiveDate;
use estudy_domain::{
    EntityId, StudyModality, StudySessionRecord, StudySubject, parse_study_entry, parse_study_tag,
    week_study_minutes,
};

fn subject(name: &str) -> StudySubject {
    StudySubject {
        id: EntityId::new_v7(),
        name: name.to_string(),
        color_index: 0,
        cycle_position: 0,
        target_minutes: 60,
        completed_minutes: 0,
        active_in_cycle: true,
        exam_date: None,
        book_ids: Vec::new(),
        task_ids: Vec::new(),
    }
}

#[test]
fn reads_time_questions_subject_and_topic_from_one_line() {
    let subjects = [subject("Cálculo II"), subject("Rust")];

    let entry = parse_study_entry("40min cálculo integrais duplas", &subjects);
    assert_eq!(entry.minutes, Some(40));
    assert_eq!(entry.subject, Some(subjects[0].id));
    assert_eq!(entry.topic.as_deref(), Some("integrais duplas"));

    let entry = parse_study_entry("1h30 de rust", &subjects);
    assert_eq!(entry.minutes, Some(90));
    assert_eq!(entry.subject, Some(subjects[1].id));
    assert_eq!(entry.topic, None);

    let entry = parse_study_entry("12/15 calculo ii", &subjects);
    assert_eq!(entry.questions, Some((12, 15)));
    assert_eq!(entry.minutes, None);
    assert_eq!(entry.topic, None);
}

#[test]
fn keeps_plain_text_as_a_topic() {
    let entry = parse_study_entry("Capítulo 3 de fotossíntese", &[subject("Biologia")]);
    assert_eq!(entry.minutes, None);
    assert_eq!(entry.subject, None);
    assert_eq!(entry.topic.as_deref(), Some("Capítulo 3 de fotossíntese"));
}

#[test]
fn links_a_task_by_hashtag() {
    let subjects = [subject("Cálculo II")];
    let (id, title) = parse_study_tag("Lista 4 #calculo amanhã", &subjects).expect("marca");
    assert_eq!(id, subjects[0].id);
    assert_eq!(title, "Lista 4 amanhã");
    assert!(parse_study_tag("Lista #outra", &subjects).is_none());
}

#[test]
fn sums_only_the_current_week() {
    let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).expect("data");
    let session = |date, minutes| StudySessionRecord {
        id: EntityId::new_v7(),
        subject_id: EntityId::new_v7(),
        modality: StudyModality::Theory,
        duration_minutes: minutes,
        questions_total: 0,
        questions_right: 0,
        session_date: date,
        topic_id: None,
    };
    // 22/12/2026 é uma terça-feira.
    let week = week_study_minutes(
        &[
            session(day(20), 90),
            session(day(21), 30),
            session(day(22), 45),
        ],
        day(22),
    );
    assert_eq!(week, [30, 45, 0, 0, 0, 0, 0]);
}

#[test]
fn splits_and_joins_the_error_cause() {
    use estudy_domain::{join_error_cause, split_error_cause};
    assert_eq!(
        split_error_cause("Distração: esqueci o raio"),
        (Some("Distração"), "esqueci o raio")
    );
    assert_eq!(split_error_cause("Tempo"), (Some("Tempo"), ""));
    assert_eq!(split_error_cause("Temporal"), (None, "Temporal"));
    assert_eq!(join_error_cause(Some("Chute"), ""), "Chute");
}

#[test]
fn counts_the_streak_and_the_coming_reviews() {
    use estudy_domain::{due_forecast, study_streak};
    let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).expect("data");
    let session = |date| StudySessionRecord {
        id: EntityId::new_v7(),
        subject_id: EntityId::new_v7(),
        modality: StudyModality::Theory,
        duration_minutes: 10,
        questions_total: 0,
        questions_right: 0,
        session_date: date,
        topic_id: None,
    };
    let sessions = [session(day(19)), session(day(20)), session(day(21))];
    assert_eq!(study_streak(&sessions, day(22)), 3);
    assert_eq!(study_streak(&sessions, day(23)), 0);
    assert_eq!(
        due_forecast([day(10), day(22), day(24), day(30)], day(22), 3),
        [2, 0, 1]
    );
}
