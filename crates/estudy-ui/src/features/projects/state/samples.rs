//! Tarefas e projetos de exemplo.

use super::{
    BTreeSet, Duration, EisenhowerQuadrant, EntityId, NaiveDate, Project, ProjectFramework,
    ProjectStatus, ProjectsState, Task, TaskChecklistItem, TaskPriority, TaskProjectLink,
    TaskStatus, UpcomingEventItem,
};

impl ProjectsState {
    /// Cria um estado inicial de demonstração alinhado à data atual.
    #[must_use]
    pub fn sample(today: NaiveDate, now_utc: chrono::DateTime<chrono::Utc>) -> Self {
        let proj_estudy = EntityId::new_v7();
        let proj_semestre = EntityId::new_v7();

        let projects = vec![
            Project {
                id: proj_estudy,
                title: "eStudy Desktop".to_string(),
                description: "Aplicativo local-first em Rust e Iced".to_string(),
                color_token: "accent".to_string(),
                status: ProjectStatus::InProgress,
                framework: ProjectFramework::WeeklyTurns,
                sort_order: 0,
                created_at: now_utc,
                updated_at: now_utc,
            },
            Project {
                id: proj_semestre,
                title: "Semestre Engenharia".to_string(),
                description: "Provas, listas e entregas da faculdade".to_string(),
                color_token: "warning".to_string(),
                status: ProjectStatus::InProgress,
                framework: ProjectFramework::Milestones,
                sort_order: 1,
                created_at: now_utc,
                updated_at: now_utc,
            },
        ];

        let tasks = sample_tasks(&proj_estudy, &proj_semestre, today, now_utc);
        let mut weekly_focus_ids = BTreeSet::new();
        if let Some(first) = tasks.first() {
            weekly_focus_ids.insert(first.id);
        }

        Self {
            projects,
            tasks,
            upcoming_events: vec![
                UpcomingEventItem {
                    when_label: "Hoje · 19:00".to_string(),
                    title: "Bloco de revisão Cálculo".to_string(),
                    project_title: Some("Semestre Engenharia".to_string()),
                },
                UpcomingEventItem {
                    when_label: "Amanhã · 10:00".to_string(),
                    title: "Revisar marcos da entrega".to_string(),
                    project_title: Some("eStudy Desktop".to_string()),
                },
            ],
            weekly_focus_ids,
            ..Self::empty(today)
        }
    }
}

fn sample_tasks(
    proj_estudy: &EntityId,
    proj_semestre: &EntityId,
    today: NaiveDate,
    now_utc: chrono::DateTime<chrono::Utc>,
) -> Vec<Task> {
    let today_str = today.format("%Y-%m-%d").to_string();
    let tomorrow_str = (today + Duration::days(1)).format("%Y-%m-%d").to_string();
    vec![
        Task {
            id: EntityId::new_v7(),
            title: "Kanban 4 colunas e filtros por tag".to_string(),
            description_md:
                "# Escopo\n- Visão Semana, Calendário e Kanban\n- Drag & Drop fluido entre turnos"
                    .to_string(),
            status: TaskStatus::InProgress,
            priority: TaskPriority::High,
            eisenhower_quadrant: Some(EisenhowerQuadrant::Do),
            pinned_focus: true,
            start_at: Some(format!("{today_str} 09:00")),
            due_at: Some(format!("{today_str} 18:00")),
            recurrence: None,
            estimated_pomos: 3,
            completed_pomos: 1,
            project_links: vec![TaskProjectLink {
                project_id: *proj_estudy,
                milestone_name: Some("Marco v0.2.0".to_string()),
            }],
            tags: vec!["rust".to_string(), "ui".to_string()],
            checklist: vec![
                TaskChecklistItem {
                    id: EntityId::new_v7(),
                    title: "Modelar colunas e turnos".to_string(),
                    done: true,
                    sort_order: 0,
                },
                TaskChecklistItem {
                    id: EntityId::new_v7(),
                    title: "Conectar Modal multi-linha".to_string(),
                    done: false,
                    sort_order: 1,
                },
            ],
            created_at: now_utc,
            updated_at: now_utc,
        },
        Task {
            id: EntityId::new_v7(),
            title: "Lista 3 de Cálculo Vetorial".to_string(),
            description_md: "Resolver exercícios ímpares da seção 14.4.".to_string(),
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            eisenhower_quadrant: Some(EisenhowerQuadrant::Schedule),
            pinned_focus: false,
            start_at: Some(tomorrow_str.clone()),
            due_at: Some(tomorrow_str),
            recurrence: Some("semanal".to_string()),
            estimated_pomos: 2,
            completed_pomos: 0,
            project_links: vec![TaskProjectLink {
                project_id: *proj_semestre,
                milestone_name: Some("Prova P2".to_string()),
            }],
            tags: vec!["calculo".to_string()],
            checklist: Vec::new(),
            created_at: now_utc,
            updated_at: now_utc,
        },
        Task {
            id: EntityId::new_v7(),
            title: "Organizar arquivos de projetos antigos".to_string(),
            description_md: "Revisar pastas do semestre anterior.".to_string(),
            status: TaskStatus::Todo,
            priority: TaskPriority::Low,
            eisenhower_quadrant: Some(EisenhowerQuadrant::Do),
            pinned_focus: false,
            start_at: None,
            due_at: None,
            recurrence: None,
            estimated_pomos: 2,
            completed_pomos: 0,
            project_links: vec![TaskProjectLink {
                project_id: *proj_estudy,
                milestone_name: Some("Marco v0.1.0".to_string()),
            }],
            tags: vec!["design".to_string()],
            checklist: Vec::new(),
            created_at: now_utc,
            updated_at: now_utc,
        },
    ]
}
