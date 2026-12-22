//! Sumário da matéria: ementa colada, memória e revisões já registradas.

#![allow(clippy::expect_used)]

use chrono::NaiveDate;
use estudy_domain::{
    EntityId, ReviewAlgorithm, SpacedReview, StudyTopic, memory_level, parse_syllabus, syllabus,
    wikilinks,
};

fn review(subject_id: EntityId, title: &str, interval_days: u16, day: u32) -> SpacedReview {
    SpacedReview {
        id: EntityId::new_v7(),
        subject_id,
        topic_title: title.to_string(),
        algorithm: ReviewAlgorithm::Fixed,
        interval_days,
        ease_factor: 2.5,
        stability: 1.0,
        difficulty: 5.0,
        due_date: NaiveDate::from_ymd_opt(2026, 12, day).expect("data válida"),
        completed_at: None,
    }
}

fn topic(subject_id: EntityId, title: &str, part: &str, position: u32) -> StudyTopic {
    StudyTopic::new(subject_id, title, part, position)
}

#[test]
fn syllabus_lines_ending_in_colon_open_a_part() {
    let parsed = parse_syllabus("Vetores\n\nÁrvores:\n  - AVL \n• Heaps\n:\n");
    let pairs: Vec<(&str, &str)> = parsed
        .iter()
        .map(|(part, title)| (part.as_str(), title.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [("", "Vetores"), ("Árvores", "AVL"), ("Árvores", "Heaps")]
    );
}

#[test]
fn memory_level_follows_the_review_interval() {
    let subject = EntityId::new_v7();
    let levels: Vec<u8> = [1, 7, 14, 30, 60]
        .iter()
        .map(|days| memory_level(&review(subject, "a", *days, 22)))
        .collect();
    assert_eq!(levels, [1, 2, 3, 4, 5]);
}

#[test]
fn summary_joins_topics_and_reviews_without_repeating_or_losing_any() {
    let subject = EntityId::new_v7();
    let topics = [
        topic(subject, "Heaps", "Árvores", 1),
        topic(subject, "AVL", "Árvores", 0),
        topic(EntityId::new_v7(), "De outra matéria", "", 0),
    ];
    let reviews = [
        review(subject, "avl ", 7, 25),
        review(subject, "avl", 30, 23),
        review(subject, "Pilhas", 14, 30),
        review(subject, "Refazer: questão 3", 1, 22),
    ];
    let entries = syllabus(subject, &topics, &reviews);
    let seen: Vec<(&str, &str, u8)> = entries
        .iter()
        .map(|e| (e.part.as_str(), e.title.as_str(), e.level))
        .collect();
    assert_eq!(
        seen,
        [
            ("", "Pilhas", 3),
            ("Árvores", "AVL", 4),
            ("Árvores", "Heaps", 0)
        ]
    );
    assert_eq!(entries[1].review_id, Some(reviews[1].id));
    assert_eq!(entries[2].due, None);
}

#[test]
fn wikilinks_list_the_names_a_note_cites() {
    let cited = wikilinks("ver [[Árvores AVL]] e [[ Heaps ]], não árvores nem [[]] nem [[aberto");
    assert_eq!(cited, ["Árvores AVL", "Heaps"]);
}
