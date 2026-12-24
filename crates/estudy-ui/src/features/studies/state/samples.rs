//! Matérias, cartões e sessões de exemplo.

use chrono::Duration;

use super::{
    DateTime, EntityId, ErrorNote, Flashcard, NaiveDate, RecallRating, ReviewAlgorithm,
    SpacedReview, StudiesState, StudyModality, StudySessionRecord, StudySubject, StudyTopic, Utc,
};

impl StudiesState {
    /// Inicializa uma amostra acolhedora com ciclo ativo, revisões, flashcards e métricas.
    #[must_use]
    pub fn sample(today: NaiveDate, now_utc: DateTime<Utc>) -> Self {
        let subjects = sample_subjects();
        let ed_id = subjects[0].id;
        let reviews = sample_reviews(&subjects, today, now_utc);
        let flashcards = sample_flashcards(&subjects, today);
        let fc_first = flashcards[0].id;
        let error_notes = sample_error_notes(&subjects, now_utc);
        let err_first = error_notes[0].id;
        let mut sessions = sample_sessions(&subjects, today);
        let mut topics = sample_topics(ed_id);
        // O assunto em revisão chega com histórico, para o placar ter o que mostrar.
        if let Some(topic) = topics
            .iter_mut()
            .find(|t| t.title.starts_with("Árvores B+"))
        {
            topic.recalled = 3;
            topic.forgot = 1;
            topic.card_ids.push(fc_first);
            topic.error_ids.extend(
                error_notes
                    .iter()
                    .find(|e| e.subject_id == ed_id)
                    .map(|e| e.id),
            );
        }

        let reviewed = topics.iter().find(|t| t.recalled > 0).map(|t| t.id);
        if let Some(session) = sessions
            .iter_mut()
            .find(|s| s.subject_id == ed_id && s.questions_total > 0)
        {
            session.topic_id = reviewed;
        }

        Self {
            subjects,
            reviews,
            flashcards,
            error_notes,
            sessions,
            topics,
            selected_subject_id: Some(ed_id),
            selected_flashcard_id: Some(fc_first),
            selected_error_id: Some(err_first),
            ..Self::empty()
        }
    }
}

fn sample_topics(subject_id: EntityId) -> Vec<StudyTopic> {
    [
        ("Lineares", "Vetores e listas"),
        ("Lineares", "Pilhas e filas"),
        ("Árvores", "Heaps"),
        ("Árvores", "Árvores B+ e balanceamento AVL"),
        ("Grafos", "Busca em largura"),
        ("Grafos", "Caminho mínimo"),
    ]
    .into_iter()
    .zip(0_u32..)
    .map(|((part, title), position)| StudyTopic::new(subject_id, title, part, position))
    .collect()
}

fn sample_subjects() -> Vec<StudySubject> {
    vec![
        StudySubject {
            id: EntityId::new_v7(),
            name: "Estruturas de Dados".to_string(),
            color_index: 2,
            cycle_position: 0,
            target_minutes: 90,
            completed_minutes: 50,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
        StudySubject {
            id: EntityId::new_v7(),
            name: "Cálculo II".to_string(),
            color_index: 1,
            cycle_position: 1,
            target_minutes: 120,
            completed_minutes: 45,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
        StudySubject {
            id: EntityId::new_v7(),
            name: "Inglês Técnico".to_string(),
            color_index: 0,
            cycle_position: 2,
            target_minutes: 60,
            completed_minutes: 60,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
        StudySubject {
            id: EntityId::new_v7(),
            name: "Arquitetura de Software".to_string(),
            color_index: 4,
            cycle_position: 3,
            target_minutes: 90,
            completed_minutes: 25,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
    ]
}

fn sample_reviews(
    subjects: &[StudySubject],
    today: NaiveDate,
    now_utc: DateTime<Utc>,
) -> Vec<SpacedReview> {
    vec![
        SpacedReview {
            id: EntityId::new_v7(),
            subject_id: subjects[0].id,
            topic_title: "Árvores B+ e balanceamento AVL".to_string(),
            algorithm: ReviewAlgorithm::Fsrs,
            interval_days: 7,
            ease_factor: 2.5,
            stability: 5.5,
            difficulty: 4.5,
            due_date: today,
            completed_at: None,
        },
        SpacedReview {
            id: EntityId::new_v7(),
            subject_id: subjects[1].id,
            topic_title: "Integrais múltiplas e jacobiano".to_string(),
            algorithm: ReviewAlgorithm::Fixed,
            interval_days: 1,
            ease_factor: 2.5,
            stability: 1.0,
            difficulty: 5.0,
            due_date: today - Duration::days(1),
            completed_at: None,
        },
        SpacedReview {
            id: EntityId::new_v7(),
            subject_id: subjects[3].id,
            topic_title: "Fronteiras Hexagonais vs. Vertical Slice".to_string(),
            algorithm: ReviewAlgorithm::Fsrs,
            interval_days: 14,
            ease_factor: 2.6,
            stability: 12.0,
            difficulty: 4.0,
            due_date: today + Duration::days(3),
            completed_at: Some(now_utc - Duration::days(1)),
        },
    ]
}

fn sample_flashcards(subjects: &[StudySubject], today: NaiveDate) -> Vec<Flashcard> {
    vec![
        Flashcard {
            id: EntityId::new_v7(),
            subject_id: subjects[0].id,
            front_md: "Qual é a complexidade amortizada de inserção em um Vec redimensionável?"
                .to_string(),
            back_md:
                "O(1) amortizado — dobrar a capacidade garante custo linear dividido pelas N inserções."
                    .to_string(),
            due_date: today,
            interval_days: 1,
            ease_factor: 2.5,
            reps: 2,
            lapses: 0,
            last_rating: Some(RecallRating::Good),
        },
        Flashcard {
            id: EntityId::new_v7(),
            subject_id: subjects[1].id,
            front_md: "Quando o determinante jacobiano anula em uma mudança de variáveis?"
                .to_string(),
            back_md:
                "Nos pontos em que a transformação deixa de ser localmente injetiva (colapso de área/volume)."
                    .to_string(),
            due_date: today,
            interval_days: 3,
            ease_factor: 2.4,
            reps: 1,
            lapses: 0,
            last_rating: Some(RecallRating::Hard),
        },
        Flashcard {
            id: EntityId::new_v7(),
            subject_id: subjects[2].id,
            front_md: "Traduza o termo técnico 'backpressure' em sistemas de mensageria."
                .to_string(),
            back_md:
                "Contrapressão — mecanismo pelo qual consumidores lentos sinalizam aos produtores para desacelerar."
                    .to_string(),
            due_date: today + Duration::days(2),
            interval_days: 7,
            ease_factor: 2.6,
            reps: 4,
            lapses: 0,
            last_rating: Some(RecallRating::Easy),
        },
    ]
}

fn sample_error_notes(subjects: &[StudySubject], now_utc: DateTime<Utc>) -> Vec<ErrorNote> {
    vec![
        ErrorNote {
            id: EntityId::new_v7(),
            subject_id: subjects[1].id,
            question_summary: "Limites de integração ao converter coordenadas cartesianas para polares".to_string(),
            mistake_reason: "Distração: esqueci de multiplicar o integrando pelo fator radial r (r dr dθ).".to_string(),
            correction_md: "Regra prática: dA = r · dr · dθ sempre que sair de (x, y) para (r, θ).".to_string(),
            created_at: now_utc - Duration::days(2),
        },
        ErrorNote {
            id: EntityId::new_v7(),
            subject_id: subjects[0].id,
            question_summary: "Remoção em Árvore Binária de Busca com dois filhos".to_string(),
            mistake_reason: "Teoria: troquei o nó pelo sucessor in-order sem remover o sucessor da subárvore direita.".to_string(),
            correction_md: "Copiar a chave do menor nó da direita e chamar remoção recursiva apenas nessa subárvore.".to_string(),
            created_at: now_utc - Duration::days(1),
        },
    ]
}

fn sample_sessions(subjects: &[StudySubject], today: NaiveDate) -> Vec<StudySessionRecord> {
    vec![
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: subjects[0].id,
            modality: StudyModality::Theory,
            duration_minutes: 50,
            questions_total: 0,
            questions_right: 0,
            session_date: today - Duration::days(6),
            topic_id: None,
        },
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: subjects[1].id,
            modality: StudyModality::Questions,
            duration_minutes: 45,
            questions_total: 12,
            questions_right: 9,
            session_date: today - Duration::days(4),
            topic_id: None,
        },
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: subjects[2].id,
            modality: StudyModality::Review,
            duration_minutes: 30,
            questions_total: 10,
            questions_right: 9,
            session_date: today - Duration::days(2),
            topic_id: None,
        },
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: subjects[3].id,
            modality: StudyModality::Theory,
            duration_minutes: 40,
            questions_total: 0,
            questions_right: 0,
            session_date: today - Duration::days(1),
            topic_id: None,
        },
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: subjects[0].id,
            modality: StudyModality::Questions,
            duration_minutes: 50,
            questions_total: 15,
            questions_right: 13,
            session_date: today,
            topic_id: None,
        },
    ]
}
