//! Notas de exemplo.

use super::{DateTime, EntityId, KnowledgeNote, NoteKind, SecondBrainState, Utc, text_editor};

impl SecondBrainState {
    /// Cria uma base inicial de exemplo com notas, ideias, referências e links.
    #[must_use]
    pub fn sample(now_utc: DateTime<Utc>) -> Self {
        let first_id = EntityId::new_v7();
        let notes = vec![
            KnowledgeNote {
                id: first_id,
                title: "Princípios de UI Calma e Legível".to_string(),
                kind: NoteKind::Reference,
                body_md: "Hierarquia nasce de contraste tipográfico, alinhamento consistente e cor usada com intenção — nunca de bordas pesadas ou excesso de badges.".to_string(),
                source_url: None,
                tags: vec!["design".to_string(), "estudy".to_string()],
                pinned: true,
                day: None,
                created_at: now_utc,
                updated_at: now_utc,
            },
            KnowledgeNote {
                id: EntityId::new_v7(),
                title: "Resumo — Revisão Espaçada (1/7/14/30d)".to_string(),
                kind: NoteKind::Note,
                body_md: "Revisar ativamente antes da curva de esquecimento reduz o esforço total em até 60%. Combinar com blocos curtos de 25 minutos e registro de erros.".to_string(),
                source_url: None,
                tags: vec!["estudos".to_string(), "memoria".to_string()],
                pinned: false,
                day: None,
                created_at: now_utc,
                updated_at: now_utc,
            },
            KnowledgeNote {
                id: EntityId::new_v7(),
                title: "Ideia: Templates conectados de rotina".to_string(),
                kind: NoteKind::Idea,
                body_md: "Um botão rápido para instanciar um plano de estudo completo: cria tarefa, agenda primeira revisão e prepara o Pomodoro.".to_string(),
                source_url: None,
                tags: vec!["estudy".to_string(), "produto".to_string()],
                pinned: false,
                day: None,
                created_at: now_utc,
                updated_at: now_utc,
            },
            KnowledgeNote {
                id: EntityId::new_v7(),
                title: "Documentação oficial do Iced (Canvas & MVU)".to_string(),
                kind: NoteKind::Link,
                body_md: "Referência de arquitetura Elm/MVU, caches de Canvas e otimização de renderização com tiny-skia em Rust.".to_string(),
                source_url: Some("https://docs.rs/iced".to_string()),
                tags: vec!["rust".to_string(), "iced".to_string()],
                pinned: false,
                day: None,
                created_at: now_utc,
                updated_at: now_utc,
            },
        ];

        let body_editor =
            text_editor::Content::with_text(notes.first().map_or("", |n| n.body_md.as_str()));

        Self {
            notes,
            selected_note_id: Some(first_id),
            body_editor,
            ..Self::empty()
        }
    }
}
