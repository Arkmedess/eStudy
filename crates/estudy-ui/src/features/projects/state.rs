//! Estado e transições da fatia Tarefas & Projetos (`Semana | Calendário | Kanban`, Drag & Drop, Menu de Contexto e Modais).

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{
    EisenhowerQuadrant, EntityId, MAX_FOCUS_PINNED_TASKS, MAX_TASK_CHECKLIST_ITEMS, PomodoroPreset,
    Project, ProjectFramework, ProjectStatus, Task, TaskChecklistItem, TaskPriority,
    TaskProjectLink, TaskStatus, TaskTurn, classify_task_turn, parse_quick_entry,
    validate_focus_pin_budget,
};
use estudy_ui_kit::Icon;
use iced::widget::text_editor;
use std::collections::BTreeSet;

use super::routine::{RoutineEditor, RoutineMessage};
use crate::command_palette::{PaletteAction, PaletteCommand};

/// Modo principal da tela `Tarefas` (`Semana | Calendário | Kanban`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TasksViewMode {
    /// Visão semanal fluida com bandeja `SEM DIA` e 4 períodos por dia (padrão).
    Week,
    /// Grade mensal de tarefas com abertura do Card do Dia ao clicar.
    Calendar,
    /// Quadro Kanban em 4 colunas.
    Kanban,
    /// Grade da semana que se repete.
    Routine,
    /// Revisão da semana.
    Review,
}

impl TasksViewMode {
    /// Opções exibidas no seletor segmentado principal de Tarefas.
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Week, "Semana"),
        (Self::Kanban, "Quadro"),
        (Self::Calendar, "Mês"),
        (Self::Routine, "Rotina"),
        (Self::Review, "Revisão"),
    ];
}

/// Alvo de soltura para o Drag & Drop de cartões de tarefa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DragTarget {
    /// Bandeja horizontal `SEM DIA` (remove data e horário).
    Unscheduled,
    /// Coluna de um dia e período específico (`Qualquer hora / Manhã / Tarde / Noite`).
    DayTurn {
        /// Data alvo.
        date: NaiveDate,
        /// Período do dia.
        turn: TaskTurn,
    },
    /// Coluna de status no modo Kanban.
    KanbanStatus(TaskStatus),
}

/// Submenu aberto no menu de contexto de clique direito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContextSubmenu {
    /// Escolha rápida de status.
    Status,
    /// Escolha rápida de prioridade.
    Priority,
    /// Escolha rápida de período do dia.
    Turn,
    /// Escolha rápida de data.
    Day,
}

/// Menu de contexto flutuante ancorado na posição `(x, y)` do cursor.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskContextMenu {
    /// Tarefa alvo do clique direito.
    pub task_id: EntityId,
    /// Coordenada horizontal na janela.
    pub x: f32,
    /// Coordenada vertical na janela.
    pub y: f32,
    /// Submenu expandido lateralmente, se houver.
    pub submenu: Option<ContextSubmenu>,
}

/// Modo de operação do modal central de tarefa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskModalMode {
    /// Criação de uma nova tarefa.
    Create,
    /// Edição de uma tarefa existente.
    Edit(EntityId),
}

/// Estado do modal central estruturado (`Nova tarefa` / `Editar tarefa`) com `text_editor` multi-linha real.
#[derive(Debug)]
pub struct TaskModalState {
    /// Criação ou edição.
    pub mode: TaskModalMode,
    /// Título editável.
    pub title: String,
    /// Conteúdo multi-linha real (`Enter` insere quebra de linha).
    pub notes_content: text_editor::Content,
    /// Itens da checklist em edição.
    pub checklist: Vec<TaskChecklistItem>,
    /// Campo temporário para novo item da checklist.
    pub new_checklist_title: String,
    /// Status selecionado.
    pub status: TaskStatus,
    /// Prioridade selecionada.
    pub priority: TaskPriority,
    /// Se `true`, agenda em `date` + `turn`; se `false`, fica em `SEM DIA`.
    pub has_date: bool,
    /// Data selecionada.
    pub date: NaiveDate,
    /// Dia da entrega.
    pub deadline: Option<NaiveDate>,
    /// Período do dia selecionado.
    pub turn: TaskTurn,
    /// Projeto vinculado principal (`None` = Nenhum).
    pub project_id: Option<EntityId>,
    /// Aviso de validação opcional.
    pub notice: Option<String>,
}

impl Clone for TaskModalState {
    fn clone(&self) -> Self {
        Self {
            mode: self.mode.clone(),
            title: self.title.clone(),
            notes_content: text_editor::Content::with_text(&self.notes_content.text()),
            checklist: self.checklist.clone(),
            new_checklist_title: self.new_checklist_title.clone(),
            status: self.status,
            priority: self.priority,
            has_date: self.has_date,
            date: self.date,
            deadline: self.deadline,
            turn: self.turn,
            project_id: self.project_id,
            notice: self.notice.clone(),
        }
    }
}

/// Evento próximo exibido como contexto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpcomingEventItem {
    /// Horário ou data resumida (ex.: `Hoje · 18:00`).
    pub when_label: String,
    /// Título do evento.
    pub title: String,
    /// Projeto relacionado, se houver.
    pub project_title: Option<String>,
}

/// Modo do editor de descrição Markdown legado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescriptionTab {
    /// Campo de escrita em Markdown.
    Write,
    /// Visualização formatada do Markdown.
    Preview,
}

/// Estado de edição direta por ID de tarefa (mantido para compatibilidade de contratos MVU).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDrawerState {
    /// Identificador da tarefa aberta.
    pub task_id: EntityId,
    /// Aba ativa da descrição (`Escrever` ou `Visualizar`).
    pub description_tab: DescriptionTab,
    /// Texto temporário para adicionar item na checklist (`0/20`).
    pub new_checklist_title: String,
    /// Texto temporário para adicionar uma tag.
    pub new_tag_name: String,
    /// Mensagem de feedback ou erro de regra.
    pub notice: Option<String>,
}

/// Estado completo da fatia Tarefas & Projetos.
#[derive(Debug, Clone)]
pub struct ProjectsState {
    /// Projetos ativos.
    pub projects: Vec<Project>,
    /// Tarefas ativas.
    pub tasks: Vec<Task>,
    /// Próximos eventos.
    pub upcoming_events: Vec<UpcomingEventItem>,
    /// Projeto atualmente filtrado (`None` exibe todos).
    pub selected_project_id: Option<EntityId>,
    /// Filtro rápido por tag (`None` exibe todas).
    pub active_tag_filter: Option<String>,
    /// Flag de visibilidade contextual legada.
    pub sidebar_visible: bool,
    /// Ano exibido no calendário mensal de tarefas.
    pub calendar_year: i32,
    /// Mês exibido no calendário mensal de tarefas (`1..=12`).
    pub calendar_month: u32,
    /// Dia de referência selecionado.
    pub selected_day: NaiveDate,
    /// Texto rápido para criar nova tarefa.
    pub quick_task_title: String,
    /// Conjunto de tarefas selecionadas para Foco Semanal.
    pub weekly_focus_ids: BTreeSet<EntityId>,
    /// Estado de edição contextual por tarefa.
    pub drawer: Option<TaskDrawerState>,
    /// Modo de visualização principal (`Semana | Calendário | Kanban`).
    pub view_mode: TasksViewMode,
    /// Segunda-feira de referência da semana exibida.
    pub week_start: NaiveDate,
    /// Tarefa atualmente sendo arrastada no Drag & Drop.
    pub dragging_task_id: Option<EntityId>,
    /// Tarefa aguardando deslocamento mínimo (`>= 6px`) antes de iniciar Drag & Drop.
    pub pending_drag_task: Option<(EntityId, f32, f32)>,
    /// Zona de soltura atualmente destacada sob o cursor durante o arraste.
    pub hovered_drop_target: Option<DragTarget>,
    /// Última coordenada conhecida do cursor `(x, y)` na janela.
    pub cursor_pos: (f32, f32),
    /// Menu de contexto aberto no clique direito sobre um cartão.
    pub context_menu: Option<TaskContextMenu>,
    /// Modal central estruturado de criação/edição de tarefa.
    pub task_modal: Option<TaskModalState>,
    /// Card do Dia aberto ao clicar numa célula do modo Calendário.
    pub day_peek_date: Option<NaiveDate>,
    /// Indica se o modal de criação rápida de projeto está aberto.
    pub create_project_modal_open: bool,
    /// Bloco em edição na aba `Rotina`.
    pub routine: RoutineEditor,
    /// Tarefa esperando a escolha da duração antes de o foco começar.
    pub focus_request: Option<EntityId>,
    /// Nome temporário para o novo projeto em criação.
    pub new_project_title: String,
    /// Índice de cor (`0..7`) selecionado para o novo projeto.
    pub new_project_color_idx: usize,
    /// Indica se a bandeja horizontal `Sem dia` está expandida para exibir todos os cartões.
    pub unscheduled_expanded: bool,
    /// Rascunho de criação rápida inline em uma coluna de dia (`Semana`).
    pub inline_day_draft: Option<(NaiveDate, String)>,
    /// Rascunho de criação rápida inline em uma coluna do `Kanban`.
    pub inline_kanban_draft: Option<(TaskStatus, String)>,
    dirty_project_ids: BTreeSet<EntityId>,
    dirty_task_ids: BTreeSet<EntityId>,
    deleted_task_ids: BTreeSet<EntityId>,
    deferred_task_ids: BTreeSet<EntityId>,
}

/// Mensagens da fatia Projetos / Tarefas.
#[derive(Debug, Clone)]
pub enum ProjectsMessage {
    /// Alterna entre `Semana | Calendário | Kanban`.
    SetTasksViewMode(TasksViewMode),
    /// Avança ou retrocede a semana exibida (`-1` ou `+1`).
    ShiftWeek(i64),
    /// Salta diretamente para a semana que contém a data informada.
    JumpToWeekOf(NaiveDate),
    /// Conclui ou reabre uma tarefa em 1 clique direto no cartão (`○ -> ✓`).
    ToggleTaskDone(EntityId),
    /// Cicla o status direto na pílula do cartão (`A fazer -> Em andamento -> Concluído`).
    CycleTaskStatus(EntityId),
    /// Registra o pressionamento sobre um cartão antes do threshold de arraste (`>= 6px`).
    PointerDownTask(EntityId),
    /// Inicia o arraste de um cartão de tarefa.
    BeginDragTask(EntityId),
    /// Atualiza a zona de soltura sob o cursor durante o arraste.
    HoverDropTarget(Option<DragTarget>),
    /// Solta a tarefa arrastada na zona destacada atual.
    DropTask,
    /// Cancela o arraste ativo sem mover a tarefa.
    CancelDrag,
    /// Atualiza a posição do cursor na janela `(x, y)`.
    CursorMoved(f32, f32),
    /// Reagenda para hoje uma tarefa que ficou para trás.
    MoveTaskToToday(EntityId),
    /// Abre o menu de contexto na posição atual do cursor para a tarefa.
    OpenContextMenu(EntityId),
    /// Fecha o menu de contexto.
    CloseContextMenu,
    /// Abre um submenu lateral dentro do menu de contexto.
    SetContextSubmenu(Option<ContextSubmenu>),
    /// Altera prioridade diretamente pelo menu de contexto.
    ContextSetPriority(EntityId, TaskPriority),
    /// Altera período do dia diretamente pelo menu de contexto.
    ContextSetTurn(EntityId, TaskTurn),
    /// Reagenda rapidamente pelo menu de contexto (`None` = Sem dia, `Some(dias)` a partir de `selected_day`).
    ContextSetDayOffset(EntityId, Option<i64>),
    /// Muda o dia de fazer, mantendo o período (`None` = sem dia).
    PlanDay(EntityId, Option<NaiveDate>),
    /// Duplica uma tarefa existente.
    DuplicateTask(EntityId),
    /// Exclui (soft-delete) uma tarefa existente.
    DeleteTask(EntityId),
    /// Restaura uma tarefa recém-excluída (Desfazer).
    RestoreTask(Box<Task>),
    /// Aba `Rotina` (tratada pelo app, que grava na Agenda).
    Routine(RoutineMessage),
    /// Começa o foco pedido, na duração escolhida (tratado pelo app).
    ConfirmFocus(PomodoroPreset),
    /// Desiste do foco pedido.
    CancelFocus,
    /// Passa para hoje as tarefas abertas com data vencida.
    BringOverdueToToday(NaiveDate),
    /// Abre o formulário de compromisso no dia (tratado pelo app).
    NewAppointment(NaiveDate),
    /// Abre um compromisso para edição (tratado pelo app).
    EditAppointment(EntityId),
    /// Apaga um compromisso (tratado pelo app).
    DeleteAppointment(EntityId),
    /// Abre o modal central para criar nova tarefa (com data e período opcionais pré-preenchidos).
    OpenCreateTaskModal {
        /// Data inicial sugerida (`None` = Sem dia).
        date: Option<NaiveDate>,
        /// Período inicial sugerido.
        turn: TaskTurn,
    },
    /// Abre o modal central para editar uma tarefa existente.
    OpenEditTaskModal(EntityId),
    /// Fecha o modal central sem salvar alterações pendentes de criação.
    CloseTaskModal,
    /// Confirma e salva os dados do modal central de tarefa.
    SaveTaskModal,
    /// Atualiza o título no modal central.
    ModalTitleChanged(String),
    /// Processa ação multi-linha (`Enter`, digitação, seleção, colar) no `text_editor` de notas.
    ModalNotesAction(text_editor::Action),
    /// Atualiza o input de novo item da checklist no modal.
    ModalChecklistInputChanged(String),
    /// Adiciona novo item à checklist no modal.
    ModalAddChecklistItem,
    /// Alterna conclusão de item da checklist no modal.
    ModalToggleChecklistItem(EntityId),
    /// Remove item da checklist no modal.
    ModalRemoveChecklistItem(EntityId),
    /// Altera status no modal.
    ModalSetStatus(TaskStatus),
    /// Altera prioridade no modal.
    ModalSetPriority(TaskPriority),
    /// Tira o dia de fazer.
    ModalClearDate,
    /// Define ou tira o prazo.
    ModalSetDeadline(Option<NaiveDate>),
    /// Define a data agendada no modal.
    ModalSetDate(NaiveDate),
    /// Avança ou recua a data agendada no modal em `delta` dias.
    ModalShiftDate(i64),
    /// Define o período agendado no modal.
    ModalSetTurn(TaskTurn),
    /// Define o projeto vinculado no modal.
    ModalSetProject(Option<EntityId>),
    /// Abre ou fecha o modal de criação de novo projeto.
    ToggleCreateProjectModal,
    /// Atualiza o nome digitado para o novo projeto.
    NewProjectTitleChanged(String),
    /// Seleciona o índice de cor do novo projeto.
    NewProjectColorSelected(usize),
    /// Cria o novo projeto e já o seleciona como filtro ativo.
    CreateProject,
    /// Expande ou recolhe a bandeja horizontal `Sem dia` na visão semanal.
    ToggleUnscheduledTray,
    /// Abre campo de criação rápida inline no cabeçalho do dia informado.
    OpenInlineDayDraft(NaiveDate),
    /// Atualiza o título digitado no rascunho inline do dia.
    InlineDayDraftChanged(String),
    /// Cria a tarefa digitada no rascunho inline do dia.
    SubmitInlineDayDraft,
    /// Fecha o rascunho inline do dia sem salvar.
    CloseInlineDayDraft,
    /// Abre campo de criação rápida inline na base de uma coluna do Kanban.
    OpenInlineKanbanDraft(TaskStatus),
    /// Atualiza o título digitado no rascunho inline do Kanban.
    InlineKanbanDraftChanged(String),
    /// Cria a tarefa digitada na coluna do Kanban.
    SubmitInlineKanbanDraft,
    /// Fecha o rascunho inline do Kanban sem salvar.
    CloseInlineKanbanDraft,
    /// Abre o Card do Dia ao clicar em uma data do calendário mensal.
    OpenDayPeek(NaiveDate),
    /// Fecha o Card do Dia.
    CloseDayPeek,
    /// Recolhe ou expande a barra contextual legada.
    ToggleSidebar,
    /// Seleciona um projeto (`None` mostra visão agregada).
    SelectProject(Option<EntityId>),
    /// Altera o framework opcional do projeto selecionado.
    SwitchFramework(ProjectFramework),
    /// Filtra tarefas por tag.
    ToggleTagFilter(Option<String>),
    /// Navega para o mês anterior ou próximo no calendário.
    ShiftCalendarMonth(i32),
    /// Seleciona um dia específico no calendário.
    SelectCalendarDay(NaiveDate),
    /// Atualiza o título da barra de criação rápida de tarefa.
    QuickTaskTitleChanged(String),
    /// Cria nova tarefa no projeto/coluna padrão.
    CreateQuickTask,
    /// Cria nova tarefa diretamente em um dia e turno específicos.
    CreateQuickTaskInTurn {
        /// Data alvo no calendário.
        date: NaiveDate,
        /// Turno selecionado.
        turn: TaskTurn,
    },
    /// Inicia um bloco Pomodoro imediatamente vinculado a esta tarefa.
    StartFocusForTask(EntityId),
    /// Move uma tarefa para outra coluna de status.
    MoveTaskStatus(EntityId, TaskStatus),
    /// Move uma tarefa para um quadrante na Matriz de Eisenhower.
    SetTaskQuadrant(EntityId, EisenhowerQuadrant),
    /// Inclui ou remove uma tarefa das metas de Foco Semanal.
    ToggleWeeklyFocus(EntityId),
    /// Abre a edição por ID da tarefa (e sincroniza o modal central).
    OpenTaskDrawer(EntityId),
    /// Fecha a edição da tarefa.
    CloseTaskDrawer,
    /// Alterna aba `Escrever / Visualizar` na descrição Markdown.
    SetDescriptionTab(DescriptionTab),
    /// Atualiza título da tarefa em edição.
    DrawerTitleChanged(String),
    /// Atualiza descrição Markdown da tarefa em edição.
    DrawerDescriptionChanged(String),
    /// Atualiza horário de início da tarefa em edição.
    DrawerStartAtChanged(String),
    /// Atualiza prazo da tarefa em edição.
    DrawerDueAtChanged(String),
    /// Seleciona recorrência da tarefa em edição.
    DrawerRecurrenceChanged(Option<String>),
    /// Alterna prioridade da tarefa em edição.
    DrawerPriorityChanged(TaskPriority),
    /// Alterna fixação em "Em foco" respeitando o limite de 5.
    DrawerToggleFocusPin,
    /// Vincula ou desvincula a tarefa de um projeto.
    DrawerToggleProjectLink(EntityId),
    /// Atualiza texto do novo item de checklist.
    DrawerChecklistInputChanged(String),
    /// Adiciona item à checklist (`0/20`).
    DrawerAddChecklistItem,
    /// Marca ou desmarca um item da checklist.
    DrawerToggleChecklistItem(EntityId),
    /// Remove um item da checklist.
    DrawerRemoveChecklistItem(EntityId),
    /// Atualiza texto da nova tag.
    DrawerTagInputChanged(String),
    /// Adiciona tag à tarefa aberta.
    DrawerAddTag,
    /// Remove tag da tarefa aberta.
    DrawerRemoveTag(String),
}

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
        let monday_offset = i64::from(today.weekday().num_days_from_monday());
        let week_start = today - Duration::days(monday_offset);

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
            selected_project_id: None,
            active_tag_filter: None,
            sidebar_visible: true,
            calendar_year: today.year(),
            calendar_month: today.month(),
            selected_day: today,
            quick_task_title: String::new(),
            weekly_focus_ids,
            drawer: None,
            view_mode: TasksViewMode::Week,
            week_start,
            dragging_task_id: None,
            pending_drag_task: None,
            hovered_drop_target: None,
            cursor_pos: (260.0, 200.0),
            context_menu: None,
            task_modal: None,
            day_peek_date: None,
            create_project_modal_open: false,
            routine: RoutineEditor::default(),
            focus_request: None,
            new_project_title: String::new(),
            new_project_color_idx: 0,
            unscheduled_expanded: false,
            inline_day_draft: None,
            inline_kanban_draft: None,
            dirty_project_ids: BTreeSet::new(),
            dirty_task_ids: BTreeSet::new(),
            deleted_task_ids: BTreeSet::new(),
            deferred_task_ids: BTreeSet::new(),
        }
    }

    /// Informa se há arraste ou menu contextual precisando de eventos de mouse da janela.
    #[must_use]
    pub const fn needs_pointer_tracking(&self) -> bool {
        self.dragging_task_id.is_some() || self.context_menu.is_some()
    }

    /// Promove edições em rascunho no Drawer para gravação pendente.
    pub fn flush_deferred(&mut self) {
        self.dirty_task_ids.append(&mut self.deferred_task_ids);
    }

    /// Extrai e limpa os IDs de projetos e tarefas que precisam ser persistidos.
    pub fn take_dirty(&mut self) -> (Vec<EntityId>, Vec<EntityId>) {
        let projects = std::mem::take(&mut self.dirty_project_ids)
            .into_iter()
            .collect();
        let tasks = std::mem::take(&mut self.dirty_task_ids)
            .into_iter()
            .collect();
        (projects, tasks)
    }

    /// Extrai e limpa os IDs de tarefas removidas (soft-delete) para persistência no `SQLite`.
    pub fn take_deleted_tasks(&mut self) -> Vec<EntityId> {
        std::mem::take(&mut self.deleted_task_ids)
            .into_iter()
            .collect()
    }

    /// Marca os projetos e tarefas atuais como pendentes para gravação inicial (seed).
    pub fn mark_all_dirty(&mut self) {
        for proj in &self.projects {
            self.dirty_project_ids.insert(proj.id);
        }
        for task in &self.tasks {
            self.dirty_task_ids.insert(task.id);
        }
    }

    /// Retorna o projeto ativo atualmente (ou o primeiro da lista).
    #[must_use]
    pub fn active_project(&self) -> Option<&Project> {
        match &self.selected_project_id {
            Some(id) => self.projects.iter().find(|project| project.id == *id),
            None => self.projects.first(),
        }
    }

    /// Framework ativo para visualização de projeto.
    #[must_use]
    pub fn active_framework(&self) -> ProjectFramework {
        self.active_project()
            .map_or(ProjectFramework::WeeklyTurns, |project| project.framework)
    }

    /// Lista todas as tags únicas ordenadas alfabeticamente.
    #[must_use]
    pub fn available_tags(&self) -> Vec<String> {
        let mut set = BTreeSet::new();
        for task in &self.tasks {
            for tag in &task.tags {
                set.insert(tag.clone());
            }
        }
        set.into_iter().collect()
    }

    /// Retorna as tarefas filtradas por projeto e tag selecionados.
    #[must_use]
    pub fn filtered_tasks(&self) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|task| {
                let project_ok = match &self.selected_project_id {
                    Some(proj_id) => task
                        .project_links
                        .iter()
                        .any(|link| link.project_id == *proj_id),
                    None => true,
                };
                let tag_ok = match &self.active_tag_filter {
                    Some(tag) => task
                        .tags
                        .iter()
                        .any(|candidate| candidate.eq_ignore_ascii_case(tag)),
                    None => true,
                };
                project_ok && tag_ok
            })
            .collect()
    }

    /// Retorna a tarefa aberta atualmente no Drawer legado.
    #[must_use]
    pub fn drawer_task(&self) -> Option<&Task> {
        let drawer = self.drawer.as_ref()?;
        self.tasks.iter().find(|task| task.id == drawer.task_id)
    }

    /// Retorna o título do primeiro projeto vinculado à tarefa, se houver.
    #[must_use]
    pub fn task_project_info(&self, task: &Task) -> Option<(usize, &Project)> {
        let link = task.project_links.first()?;
        self.projects
            .iter()
            .enumerate()
            .find(|(_, p)| p.id == link.project_id)
    }

    /// Processa mensagens da fatia Tarefas & Projetos.
    #[allow(clippy::too_many_lines)]
    pub fn update(&mut self, message: ProjectsMessage, now_utc: chrono::DateTime<chrono::Utc>) {
        match message {
            ProjectsMessage::SetTasksViewMode(mode) => {
                self.view_mode = mode;
                self.context_menu = None;
            }
            ProjectsMessage::ShiftWeek(delta_weeks) => {
                self.week_start += Duration::weeks(delta_weeks);
                self.selected_day = self.week_start;
            }
            ProjectsMessage::JumpToWeekOf(date) => {
                let offset = i64::from(date.weekday().num_days_from_monday());
                self.week_start = date - Duration::days(offset);
                self.selected_day = date;
                self.calendar_year = date.year();
                self.calendar_month = date.month();
            }
            ProjectsMessage::ToggleTaskDone(id) => self.toggle_task_done(&id, now_utc),
            ProjectsMessage::CycleTaskStatus(id) => self.cycle_task_status(&id, now_utc),
            ProjectsMessage::PointerDownTask(id) => {
                self.context_menu = None;
                self.pending_drag_task = Some((id, self.cursor_pos.0, self.cursor_pos.1));
            }
            ProjectsMessage::BeginDragTask(id) => {
                self.context_menu = None;
                self.pending_drag_task = None;
                self.dragging_task_id = Some(id);
            }
            ProjectsMessage::HoverDropTarget(target) => {
                if self.dragging_task_id.is_some() {
                    self.hovered_drop_target = target;
                }
            }
            ProjectsMessage::MoveTaskToToday(id) => self.move_to_today(id, now_utc),
            ProjectsMessage::PlanDay(id, day) => self.plan_day(id, day, now_utc),
            ProjectsMessage::DropTask => {
                self.pending_drag_task = None;
                self.finish_drop(now_utc);
            }
            ProjectsMessage::CancelDrag => {
                self.pending_drag_task = None;
                self.dragging_task_id = None;
                self.hovered_drop_target = None;
            }
            ProjectsMessage::CursorMoved(x, y) => {
                self.cursor_pos = (x, y);
                if self.dragging_task_id.is_none()
                    && let Some((task_id, sx, sy)) = &self.pending_drag_task
                    && (x - *sx).hypot(y - *sy) >= 6.0
                {
                    self.dragging_task_id = Some(*task_id);
                    self.pending_drag_task = None;
                }
            }
            ProjectsMessage::OpenContextMenu(task_id) => {
                let (x, y) = self.cursor_pos;
                self.dragging_task_id = None;
                self.context_menu = Some(TaskContextMenu {
                    task_id,
                    x,
                    y,
                    submenu: None,
                });
            }
            ProjectsMessage::CloseContextMenu
            | ProjectsMessage::StartFocusForTask(_)
            | ProjectsMessage::ConfirmFocus(_) => {
                self.context_menu = None;
            }
            ProjectsMessage::SetContextSubmenu(submenu) => {
                if let Some(menu) = &mut self.context_menu {
                    menu.submenu = submenu;
                }
            }
            ProjectsMessage::ContextSetPriority(id, prio) => {
                if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                    task.priority = prio;
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(id);
                }
                self.context_menu = None;
            }
            ProjectsMessage::ContextSetTurn(id, turn) => {
                let fallback_day = self.selected_day;
                if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                    let day = task.planned_day().unwrap_or(fallback_day);
                    let stamp = format_date_and_turn(day, turn);
                    task.plan(Some(stamp));
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(id);
                }
                self.context_menu = None;
            }
            ProjectsMessage::CancelFocus => self.focus_request = None,
            ProjectsMessage::Routine(_)
            | ProjectsMessage::NewAppointment(_)
            | ProjectsMessage::EditAppointment(_)
            | ProjectsMessage::DeleteAppointment(_) => {}
            ProjectsMessage::BringOverdueToToday(today) => {
                self.bring_overdue_to(today, now_utc);
            }
            ProjectsMessage::ContextSetDayOffset(id, maybe_offset) => {
                let base_day = self.selected_day;
                if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                    if let Some(offset) = maybe_offset {
                        let target_day = base_day + Duration::days(offset);
                        let turn = classify_existing_or_anytime(task);
                        let stamp = format_date_and_turn(target_day, turn);
                        task.plan(Some(stamp));
                    } else {
                        task.plan(None);
                    }
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(id);
                }
                self.context_menu = None;
            }
            ProjectsMessage::DuplicateTask(id) => self.duplicate_task(&id, now_utc),
            ProjectsMessage::DeleteTask(id) => self.delete_task(&id),
            ProjectsMessage::RestoreTask(boxed_task) => {
                let mut task = *boxed_task;
                let id = task.id;
                task.updated_at = now_utc;
                self.deleted_task_ids.remove(&id);
                if !self.tasks.iter().any(|t| t.id == id) {
                    self.tasks.push(task);
                }
                self.dirty_task_ids.insert(id);
            }
            ProjectsMessage::OpenCreateTaskModal { date, turn } => {
                self.context_menu = None;
                self.open_create_modal(date, turn);
            }
            ProjectsMessage::OpenEditTaskModal(id) => {
                self.context_menu = None;
                self.open_edit_modal(&id);
            }
            ProjectsMessage::CloseTaskModal => {
                self.task_modal = None;
            }
            ProjectsMessage::SaveTaskModal => self.save_task_modal(now_utc),
            ProjectsMessage::OpenDayPeek(date) => {
                self.day_peek_date = Some(date);
                self.selected_day = date;
            }
            ProjectsMessage::CloseDayPeek => {
                self.day_peek_date = None;
            }
            ProjectsMessage::ToggleSidebar => self.sidebar_visible = !self.sidebar_visible,
            ProjectsMessage::SelectProject(id) => self.selected_project_id = id,
            ProjectsMessage::SwitchFramework(framework) => self.switch_framework(framework),
            ProjectsMessage::ToggleTagFilter(tag) => self.active_tag_filter = tag,
            ProjectsMessage::ShiftCalendarMonth(delta) => self.shift_month(delta),
            ProjectsMessage::SelectCalendarDay(day) => self.selected_day = day,
            ProjectsMessage::QuickTaskTitleChanged(title) => self.quick_task_title = title,
            ProjectsMessage::CreateQuickTask => self.create_quick_task(now_utc),
            ProjectsMessage::CreateQuickTaskInTurn { date, turn } => {
                self.create_quick_task_in_turn(date, turn, now_utc);
            }
            ProjectsMessage::MoveTaskStatus(id, status) => {
                self.move_task_status(&id, status, now_utc);
                self.context_menu = None;
            }
            ProjectsMessage::SetTaskQuadrant(id, quadrant) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
                    task.eisenhower_quadrant = Some(quadrant);
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(id);
                }
            }
            ProjectsMessage::ToggleWeeklyFocus(id) => {
                if !self.weekly_focus_ids.remove(&id) {
                    self.weekly_focus_ids.insert(id);
                }
            }
            ProjectsMessage::OpenTaskDrawer(task_id) => {
                self.flush_deferred();
                self.open_edit_modal(&task_id);
                self.drawer = Some(TaskDrawerState {
                    task_id,
                    description_tab: DescriptionTab::Write,
                    new_checklist_title: String::new(),
                    new_tag_name: String::new(),
                    notice: None,
                });
            }
            ProjectsMessage::CloseTaskDrawer => {
                self.flush_deferred();
                self.drawer = None;
                self.task_modal = None;
            }
            ProjectsMessage::ToggleUnscheduledTray
            | ProjectsMessage::OpenInlineDayDraft(_)
            | ProjectsMessage::InlineDayDraftChanged(_)
            | ProjectsMessage::SubmitInlineDayDraft
            | ProjectsMessage::CloseInlineDayDraft
            | ProjectsMessage::OpenInlineKanbanDraft(_)
            | ProjectsMessage::InlineKanbanDraftChanged(_)
            | ProjectsMessage::SubmitInlineKanbanDraft
            | ProjectsMessage::CloseInlineKanbanDraft => {
                self.update_inline_drafts(message, now_utc);
            }
            other => {
                self.update_modal_or_drawer(other, now_utc);
            }
        }
    }

    /// Soma um bloco de foco concluído à tarefa de onde ele partiu.
    pub(crate) fn count_pomodoro(&mut self, task_id: EntityId) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == task_id) {
            task.completed_pomos = task.completed_pomos.saturating_add(1);
            self.dirty_task_ids.insert(task_id);
        }
    }

    fn toggle_task_done(&mut self, task_id: &EntityId, now_utc: chrono::DateTime<chrono::Utc>) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == *task_id) {
            task.status = if task.status == TaskStatus::Done {
                TaskStatus::Todo
            } else {
                TaskStatus::Done
            };
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(*task_id);
        }
        self.context_menu = None;
    }

    fn cycle_task_status(&mut self, task_id: &EntityId, now_utc: chrono::DateTime<chrono::Utc>) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == *task_id) {
            task.status = match task.status {
                TaskStatus::Backlog | TaskStatus::Todo => TaskStatus::InProgress,
                TaskStatus::InProgress => TaskStatus::Done,
                TaskStatus::Done => TaskStatus::Todo,
            };
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(*task_id);
        }
    }

    fn move_to_today(&mut self, task_id: EntityId, now_utc: chrono::DateTime<chrono::Utc>) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            let stamp = format_date_and_turn(now_utc.date_naive(), TaskTurn::Anytime);
            task.plan(Some(stamp));
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(task_id);
        }
    }

    fn plan_day(
        &mut self,
        id: EntityId,
        day: Option<NaiveDate>,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
            let turn = classify_existing_or_anytime(task);
            task.plan(day.map(|day| format_date_and_turn(day, turn)));
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(id);
        }
    }

    fn finish_drop(&mut self, now_utc: chrono::DateTime<chrono::Utc>) {
        let Some(task_id) = self.dragging_task_id.take() else {
            self.hovered_drop_target = None;
            return;
        };
        let Some(target) = self.hovered_drop_target.take() else {
            return;
        };
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            match target {
                DragTarget::Unscheduled => {
                    task.plan(None);
                }
                DragTarget::DayTurn { date, turn } => {
                    let stamp = format_date_and_turn(date, turn);
                    task.plan(Some(stamp));
                }
                DragTarget::KanbanStatus(status) => {
                    task.status = status;
                }
            }
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(task_id);
        }
    }

    fn duplicate_task(&mut self, task_id: &EntityId, now_utc: chrono::DateTime<chrono::Utc>) {
        if let Some(source) = self.tasks.iter().find(|t| t.id == *task_id).cloned() {
            let new_id = EntityId::new_v7();
            let checklist = source
                .checklist
                .into_iter()
                .map(|mut item| {
                    item.id = EntityId::new_v7();
                    item
                })
                .collect();
            self.tasks.push(Task {
                id: new_id,
                title: format!("{} (cópia)", source.title),
                checklist,
                created_at: now_utc,
                updated_at: now_utc,
                ..source
            });
            self.dirty_task_ids.insert(new_id);
        }
        self.context_menu = None;
    }

    fn delete_task(&mut self, task_id: &EntityId) {
        let before = self.tasks.len();
        self.tasks.retain(|t| t.id != *task_id);
        if self.tasks.len() < before {
            self.dirty_task_ids.remove(task_id);
            self.deferred_task_ids.remove(task_id);
            self.deleted_task_ids.insert(*task_id);
        }
        if self.drawer.as_ref().is_some_and(|d| &d.task_id == task_id) {
            self.drawer = None;
        }
        if self
            .task_modal
            .as_ref()
            .is_some_and(|m| matches!(&m.mode, TaskModalMode::Edit(id) if id == task_id))
        {
            self.task_modal = None;
        }
        self.context_menu = None;
    }

    fn open_create_modal(&mut self, date: Option<NaiveDate>, turn: TaskTurn) {
        let default_proj = self
            .selected_project_id
            .or_else(|| self.projects.first().map(|p| p.id));
        self.task_modal = Some(TaskModalState {
            mode: TaskModalMode::Create,
            title: String::new(),
            notes_content: text_editor::Content::new(),
            checklist: Vec::new(),
            new_checklist_title: String::new(),
            status: TaskStatus::Todo,
            priority: TaskPriority::Medium,
            has_date: date.is_some(),
            date: date.unwrap_or(self.selected_day),
            deadline: None,
            turn,
            project_id: default_proj,
            notice: None,
        });
    }

    fn open_edit_modal(&mut self, task_id: &EntityId) {
        let Some(task) = self.tasks.iter().find(|t| t.id == *task_id) else {
            return;
        };
        let parsed_date = task.planned_day();
        let turn = classify_existing_or_anytime(task);
        let project_id = task.project_links.first().map(|l| l.project_id);
        self.task_modal = Some(TaskModalState {
            mode: TaskModalMode::Edit(task.id),
            title: task.title.clone(),
            notes_content: text_editor::Content::with_text(&task.description_md),
            checklist: task.checklist.clone(),
            new_checklist_title: String::new(),
            status: task.status,
            priority: task.priority,
            has_date: parsed_date.is_some(),
            date: parsed_date.unwrap_or(self.selected_day),
            deadline: task.deadline(),
            turn,
            project_id,
            notice: None,
        });
    }

    fn save_task_modal(&mut self, now_utc: chrono::DateTime<chrono::Utc>) {
        let Some(modal) = self.task_modal.clone() else {
            return;
        };
        let clean_title = modal.title.trim().to_string();
        if clean_title.is_empty() {
            if let Some(m) = &mut self.task_modal {
                m.notice = Some("Digite o que precisa ser feito antes de salvar.".to_string());
            }
            return;
        }
        let stamp = modal
            .has_date
            .then(|| format_date_and_turn(modal.date, modal.turn));
        let raw_notes = modal.notes_content.text();
        let notes_md = raw_notes.trim_end_matches('\n').to_string();
        let links = modal
            .project_id
            .map(|project_id| {
                vec![TaskProjectLink {
                    project_id,
                    milestone_name: None,
                }]
            })
            .unwrap_or_default();

        match modal.mode {
            TaskModalMode::Create => {
                let id = EntityId::new_v7();
                let mut task = Task {
                    id,
                    title: clean_title,
                    description_md: notes_md,
                    status: modal.status,
                    priority: modal.priority,
                    eisenhower_quadrant: None,
                    pinned_focus: false,
                    start_at: stamp.clone(),
                    due_at: stamp,
                    recurrence: None,
                    estimated_pomos: 1,
                    completed_pomos: 0,
                    project_links: links,
                    tags: Vec::new(),
                    checklist: modal.checklist,
                    created_at: now_utc,
                    updated_at: now_utc,
                };
                task.set_deadline(modal.deadline);
                self.tasks.push(task);
                self.dirty_task_ids.insert(id);
            }
            TaskModalMode::Edit(id) => {
                if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                    task.title = clean_title;
                    task.description_md = notes_md;
                    task.status = modal.status;
                    task.priority = modal.priority;
                    task.plan(stamp);
                    task.set_deadline(modal.deadline);
                    task.project_links = links;
                    task.checklist = modal.checklist;
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(id);
                }
            }
        }
        self.task_modal = None;
        self.drawer = None;
    }

    fn create_project_from_modal(&mut self, now_utc: chrono::DateTime<chrono::Utc>) {
        let title = self.new_project_title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let id = EntityId::new_v7();
        let sort_order = i32::try_from(self.projects.len()).unwrap_or(0);
        let color_token = color_token_for_index(self.new_project_color_idx).to_string();
        self.projects.push(Project {
            id,
            title,
            description: String::new(),
            color_token,
            status: ProjectStatus::InProgress,
            framework: ProjectFramework::WeeklyTurns,
            sort_order,
            created_at: now_utc,
            updated_at: now_utc,
        });
        self.dirty_project_ids.insert(id);
        self.selected_project_id = Some(id);
        self.new_project_title.clear();
        self.create_project_modal_open = false;
    }

    fn update_modal_or_drawer(
        &mut self,
        message: ProjectsMessage,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        match message {
            ProjectsMessage::ModalTitleChanged(val) => {
                if let Some(m) = &mut self.task_modal {
                    m.title = val;
                    m.notice = None;
                }
            }
            ProjectsMessage::ModalNotesAction(action) => {
                if let Some(m) = &mut self.task_modal {
                    m.notes_content.perform(action);
                }
            }
            ProjectsMessage::ModalChecklistInputChanged(val) => {
                if let Some(m) = &mut self.task_modal {
                    m.new_checklist_title = val;
                }
            }
            ProjectsMessage::ModalAddChecklistItem => {
                if let Some(m) = &mut self.task_modal {
                    let item_title = m.new_checklist_title.trim().to_string();
                    if item_title.is_empty() {
                        return;
                    }
                    if m.checklist.len() >= MAX_TASK_CHECKLIST_ITEMS {
                        m.notice = Some(format!(
                            "Limite máximo de {MAX_TASK_CHECKLIST_ITEMS} itens na checklist."
                        ));
                        return;
                    }
                    let order = i32::try_from(m.checklist.len()).unwrap_or(0);
                    m.checklist.push(TaskChecklistItem {
                        id: EntityId::new_v7(),
                        title: item_title,
                        done: false,
                        sort_order: order,
                    });
                    m.new_checklist_title.clear();
                }
            }
            ProjectsMessage::ModalToggleChecklistItem(item_id) => {
                if let Some(m) = &mut self.task_modal
                    && let Some(item) = m.checklist.iter_mut().find(|i| i.id == item_id)
                {
                    item.done = !item.done;
                }
            }
            ProjectsMessage::ModalRemoveChecklistItem(item_id) => {
                if let Some(m) = &mut self.task_modal {
                    m.checklist.retain(|i| i.id != item_id);
                }
            }
            ProjectsMessage::ModalSetStatus(status) => {
                if let Some(m) = &mut self.task_modal {
                    m.status = status;
                }
            }
            ProjectsMessage::ModalSetPriority(prio) => {
                if let Some(m) = &mut self.task_modal {
                    m.priority = prio;
                }
            }
            ProjectsMessage::ModalClearDate => {
                if let Some(m) = &mut self.task_modal {
                    m.has_date = false;
                }
            }
            ProjectsMessage::ModalSetDeadline(deadline) => {
                if let Some(m) = &mut self.task_modal {
                    m.deadline = deadline;
                }
            }
            ProjectsMessage::ModalSetDate(date) => {
                if let Some(m) = &mut self.task_modal {
                    m.date = date;
                    m.has_date = true;
                }
            }
            ProjectsMessage::ModalShiftDate(delta_days) => {
                if let Some(m) = &mut self.task_modal {
                    m.date += Duration::days(delta_days);
                    m.has_date = true;
                }
            }
            ProjectsMessage::ModalSetTurn(turn) => {
                if let Some(m) = &mut self.task_modal {
                    m.turn = turn;
                }
            }
            ProjectsMessage::ModalSetProject(proj_id) => {
                if let Some(m) = &mut self.task_modal {
                    m.project_id = proj_id;
                }
            }
            ProjectsMessage::ToggleCreateProjectModal
            | ProjectsMessage::NewProjectTitleChanged(_)
            | ProjectsMessage::NewProjectColorSelected(_)
            | ProjectsMessage::CreateProject => self.update_create_project_modal(message, now_utc),
            other => self.update_drawer(other, now_utc),
        }
    }

    fn update_inline_drafts(
        &mut self,
        message: ProjectsMessage,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        match message {
            ProjectsMessage::ToggleUnscheduledTray => {
                self.unscheduled_expanded = !self.unscheduled_expanded;
            }
            ProjectsMessage::OpenInlineDayDraft(date) => {
                self.inline_day_draft = Some((date, String::new()));
                self.selected_day = date;
            }
            ProjectsMessage::InlineDayDraftChanged(val) => {
                if let Some((_, draft)) = &mut self.inline_day_draft {
                    *draft = val;
                }
            }
            ProjectsMessage::SubmitInlineDayDraft => {
                if let Some((date, raw)) = self.inline_day_draft.take() {
                    let clean = raw.trim().to_string();
                    if !clean.is_empty() {
                        self.insert_inline_task(
                            clean,
                            TaskStatus::Todo,
                            Some(date),
                            TaskTurn::Anytime,
                            now_utc,
                        );
                    }
                }
            }
            ProjectsMessage::CloseInlineDayDraft => self.inline_day_draft = None,
            ProjectsMessage::OpenInlineKanbanDraft(status) => {
                self.inline_kanban_draft = Some((status, String::new()));
            }
            ProjectsMessage::InlineKanbanDraftChanged(val) => {
                if let Some((_, draft)) = &mut self.inline_kanban_draft {
                    *draft = val;
                }
            }
            ProjectsMessage::SubmitInlineKanbanDraft => {
                if let Some((status, raw)) = self.inline_kanban_draft.take() {
                    let clean = raw.trim().to_string();
                    if !clean.is_empty() {
                        self.insert_inline_task(clean, status, None, TaskTurn::Anytime, now_utc);
                    }
                }
            }
            ProjectsMessage::CloseInlineKanbanDraft => self.inline_kanban_draft = None,
            _ => {}
        }
    }

    fn update_create_project_modal(
        &mut self,
        message: ProjectsMessage,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        match message {
            ProjectsMessage::ToggleCreateProjectModal => {
                self.create_project_modal_open = !self.create_project_modal_open;
                if self.create_project_modal_open {
                    self.new_project_title.clear();
                    self.new_project_color_idx = self.projects.len() % 7;
                }
            }
            ProjectsMessage::NewProjectTitleChanged(title) => self.new_project_title = title,
            ProjectsMessage::NewProjectColorSelected(idx) => {
                self.new_project_color_idx = idx % 7;
            }
            ProjectsMessage::CreateProject => self.create_project_from_modal(now_utc),
            _ => {}
        }
    }

    fn switch_framework(&mut self, framework: ProjectFramework) {
        let target_id = self
            .selected_project_id
            .or_else(|| self.projects.first().map(|p| p.id));
        if let Some(id) = target_id
            && let Some(project) = self.projects.iter_mut().find(|proj| proj.id == id)
        {
            project.framework = framework;
            self.dirty_project_ids.insert(id);
        }
        self.view_mode = match framework {
            ProjectFramework::WeeklyTurns => TasksViewMode::Week,
            ProjectFramework::Kanban
            | ProjectFramework::Milestones
            | ProjectFramework::Eisenhower
            | ProjectFramework::WeeklyFocus => TasksViewMode::Kanban,
        };
    }

    fn shift_month(&mut self, delta: i32) {
        let total_months =
            self.calendar_year * 12 + (self.calendar_month.cast_signed() - 1) + delta;
        self.calendar_year = total_months.div_euclid(12);
        self.calendar_month = u32::try_from(total_months.rem_euclid(12) + 1).unwrap_or(1);
    }

    fn insert_inline_task(
        &mut self,
        title: String,
        status: TaskStatus,
        date: Option<NaiveDate>,
        turn: TaskTurn,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) -> EntityId {
        let links = self
            .selected_project_id
            .or_else(|| self.projects.first().map(|proj| proj.id))
            .map(|project_id| {
                vec![TaskProjectLink {
                    project_id,
                    milestone_name: None,
                }]
            })
            .unwrap_or_default();

        let stamp = date.map(|d| format_date_and_turn(d, turn));
        let id = EntityId::new_v7();
        self.tasks.push(Task {
            id,
            title,
            description_md: String::new(),
            status,
            priority: TaskPriority::Medium,
            eisenhower_quadrant: None,
            pinned_focus: false,
            start_at: stamp.clone(),
            due_at: stamp,
            recurrence: None,
            estimated_pomos: 1,
            completed_pomos: 0,
            project_links: links,
            tags: Vec::new(),
            checklist: Vec::new(),
            created_at: now_utc,
            updated_at: now_utc,
        });
        self.dirty_task_ids.insert(id);
        id
    }

    /// Cria a tarefa lendo data, período e horário escritos no fim da frase.
    fn insert_from_text(
        &mut self,
        text: &str,
        date: Option<NaiveDate>,
        turn: TaskTurn,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        let entry = parse_quick_entry(text, now_utc.date_naive());
        let date = entry.date.or(date);
        let turn = entry.turn.unwrap_or(turn);
        let id = self.insert_inline_task(entry.title, TaskStatus::Todo, date, turn, now_utc);
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) else {
            return;
        };
        if let (Some(date), Some((hour, minute))) = (date, entry.time) {
            let stamp = format!("{} {hour:02}:{minute:02}", date.format("%Y-%m-%d"));
            task.plan(Some(stamp));
        }
        task.set_deadline(entry.deadline);
    }

    fn create_quick_task(&mut self, now_utc: chrono::DateTime<chrono::Utc>) {
        let title = self.quick_task_title.trim().to_string();
        if title.is_empty() {
            return;
        }
        self.insert_from_text(&title, None, TaskTurn::Anytime, now_utc);
        self.quick_task_title.clear();
    }

    /// Cria uma tarefa sem data a partir de outro módulo, sem mexer no rascunho da captura.
    pub(crate) fn add_task_titled(
        &mut self,
        title: &str,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) -> Option<EntityId> {
        let title = title.trim();
        if title.is_empty() {
            return None;
        }
        let before = self.tasks.len();
        self.insert_from_text(title, None, TaskTurn::Anytime, now_utc);
        self.tasks.get(before).map(|task| task.id)
    }

    /// Troca o título de uma tarefa.
    pub(crate) fn rename_task(
        &mut self,
        id: EntityId,
        title: String,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
            task.title = title;
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(id);
        }
    }

    fn create_quick_task_in_turn(
        &mut self,
        date: NaiveDate,
        turn: TaskTurn,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        let title = if self.quick_task_title.trim().is_empty() {
            self.open_create_modal(Some(date), turn);
            return;
        } else {
            self.quick_task_title.trim().to_string()
        };
        self.insert_from_text(&title, Some(date), turn, now_utc);
        self.quick_task_title.clear();
    }

    /// Mantém o período de cada tarefa ao trocar a data.
    fn bring_overdue_to(&mut self, today: NaiveDate, now_utc: chrono::DateTime<chrono::Utc>) {
        for task in &mut self.tasks {
            let overdue = task.planned_day().is_some_and(|date| date < today);
            if !overdue || task.status == TaskStatus::Done {
                continue;
            }
            let stamp = format_date_and_turn(today, classify_existing_or_anytime(task));
            task.plan(Some(stamp));
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(task.id);
        }
    }

    fn move_task_status(
        &mut self,
        task_id: &EntityId,
        status: TaskStatus,
        now_utc: chrono::DateTime<chrono::Utc>,
    ) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == *task_id) {
            task.status = status;
            task.updated_at = now_utc;
            self.dirty_task_ids.insert(*task_id);
        }
    }

    fn update_drawer(&mut self, message: ProjectsMessage, now_utc: chrono::DateTime<chrono::Utc>) {
        let Some(drawer) = &mut self.drawer else {
            return;
        };
        let target_id = drawer.task_id;

        match message {
            ProjectsMessage::SetDescriptionTab(tab) => drawer.description_tab = tab,
            ProjectsMessage::DrawerChecklistInputChanged(val) => {
                drawer.new_checklist_title = val;
            }
            ProjectsMessage::DrawerTagInputChanged(val) => drawer.new_tag_name = val,
            ProjectsMessage::DrawerTitleChanged(title) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.title = title;
                    task.updated_at = now_utc;
                    self.deferred_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerDescriptionChanged(desc) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.description_md = desc;
                    task.updated_at = now_utc;
                    self.deferred_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerStartAtChanged(val) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.start_at = (!val.trim().is_empty()).then_some(val);
                    task.updated_at = now_utc;
                    self.deferred_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerDueAtChanged(val) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.due_at = (!val.trim().is_empty()).then_some(val);
                    task.updated_at = now_utc;
                    self.deferred_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerRecurrenceChanged(rec) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.recurrence = rec;
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerPriorityChanged(priority) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.priority = priority;
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerToggleFocusPin => self.toggle_drawer_focus_pin(&target_id),
            ProjectsMessage::DrawerToggleProjectLink(project_id) => {
                self.toggle_drawer_project_link(&target_id, project_id);
            }
            ProjectsMessage::DrawerAddChecklistItem => self.add_drawer_checklist_item(&target_id),
            ProjectsMessage::DrawerToggleChecklistItem(item_id) => {
                self.toggle_drawer_checklist_item(&target_id, &item_id);
            }
            ProjectsMessage::DrawerRemoveChecklistItem(item_id) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.checklist.retain(|item| item.id != item_id);
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(target_id);
                }
            }
            ProjectsMessage::DrawerAddTag => self.add_drawer_tag(&target_id),
            ProjectsMessage::DrawerRemoveTag(tag) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == target_id) {
                    task.tags.retain(|item| item != &tag);
                    task.updated_at = now_utc;
                    self.dirty_task_ids.insert(target_id);
                }
            }
            _ => {}
        }
    }

    /// Marca ou desmarca um passo da tarefa em foco.
    pub(crate) fn toggle_step(&mut self, task_id: EntityId, item_id: EntityId) {
        self.toggle_drawer_checklist_item(&task_id, &item_id);
    }

    fn toggle_drawer_focus_pin(&mut self, task_id: &EntityId) {
        let pinned_count = self.tasks.iter().filter(|task| task.pinned_focus).count();
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == *task_id) else {
            return;
        };

        let next_pin = !task.pinned_focus;
        match validate_focus_pin_budget(pinned_count, next_pin, task.pinned_focus) {
            Ok(()) => {
                task.pinned_focus = next_pin;
                self.dirty_task_ids.insert(*task_id);
                if let Some(drawer) = &mut self.drawer {
                    drawer.notice = None;
                }
            }
            Err(_) => {
                if let Some(drawer) = &mut self.drawer {
                    drawer.notice = Some(format!(
                        "Limite de {MAX_FOCUS_PINNED_TASKS} itens em foco já atingido."
                    ));
                }
            }
        }
    }

    fn toggle_drawer_project_link(&mut self, task_id: &EntityId, project_id: EntityId) {
        let Some(task) = self.tasks.iter_mut().find(|task| task.id == *task_id) else {
            return;
        };
        if let Some(pos) = task
            .project_links
            .iter()
            .position(|link| link.project_id == project_id)
        {
            task.project_links.remove(pos);
        } else {
            task.project_links.push(TaskProjectLink {
                project_id,
                milestone_name: None,
            });
        }
        self.dirty_task_ids.insert(*task_id);
    }

    fn add_drawer_checklist_item(&mut self, task_id: &EntityId) {
        let Some(drawer) = &mut self.drawer else {
            return;
        };
        let title = drawer.new_checklist_title.trim().to_string();
        if title.is_empty() {
            return;
        }

        let Some(task) = self.tasks.iter_mut().find(|task| task.id == *task_id) else {
            return;
        };

        match task.add_checklist_item(title) {
            Ok(()) => {
                drawer.new_checklist_title.clear();
                drawer.notice = None;
                self.dirty_task_ids.insert(*task_id);
            }
            Err(_) => {
                drawer.notice = Some(format!(
                    "Limite máximo de {MAX_TASK_CHECKLIST_ITEMS} itens na checklist atingido."
                ));
            }
        }
    }

    fn toggle_drawer_checklist_item(&mut self, task_id: &EntityId, item_id: &EntityId) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == *task_id)
            && let Some(item) = task.checklist.iter_mut().find(|item| item.id == *item_id)
        {
            item.done = !item.done;
            self.dirty_task_ids.insert(*task_id);
        }
    }

    fn add_drawer_tag(&mut self, task_id: &EntityId) {
        let Some(drawer) = &mut self.drawer else {
            return;
        };
        let tag = drawer.new_tag_name.trim().to_string();
        if tag.is_empty() {
            return;
        }
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == *task_id)
            && !task
                .tags
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&tag))
        {
            task.tags.push(tag);
            self.dirty_task_ids.insert(*task_id);
        }
        drawer.new_tag_name.clear();
    }

    /// Quantidade de tarefas ainda não concluídas.
    #[must_use]
    pub fn open_tasks_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.status != TaskStatus::Done)
            .count()
    }

    /// Badge exibida na barra lateral para tarefas pendentes.
    #[must_use]
    pub(crate) fn nav_badge(&self) -> Option<String> {
        let count = self.open_tasks_count();
        (count > 0).then(|| count.to_string())
    }

    /// Retorna o título de um projeto por ID para popups e resumos.
    #[must_use]
    pub(crate) fn project_title(&self, project_id: EntityId) -> Option<&str> {
        self.projects
            .iter()
            .find(|p| p.id == project_id)
            .map(|p| p.title.as_str())
    }

    /// Retorna `(título, status)` de uma tarefa por ID para popups rápidos.
    #[must_use]
    pub(crate) fn task_quick_info(&self, task_id: EntityId) -> Option<(&str, &'static str)> {
        self.tasks
            .iter()
            .find(|t| t.id == task_id)
            .map(|t| (t.title.as_str(), t.status.label()))
    }

    /// Entradas pesquisáveis de projetos e tarefas para a paleta `Ctrl+K`.
    #[must_use]
    pub(crate) fn search_entries(&self) -> Vec<PaletteCommand> {
        let mut entries = Vec::with_capacity(self.projects.len() + self.tasks.len());
        for proj in &self.projects {
            entries.push(PaletteCommand {
                id: format!("proj:{}", proj.id),
                label: proj.title.clone(),
                hint: format!("Projeto · {}", proj.status.label()),
                shortcut: None,
                icon: Icon::FolderKanban,
                action: PaletteAction::OpenProject(proj.id),
            });
        }
        for task in &self.tasks {
            entries.push(PaletteCommand {
                id: format!("task:{}", task.id),
                label: task.title.clone(),
                hint: format!("Tarefa · {}", task.status.label()),
                shortcut: None,
                icon: Icon::CheckSquare,
                action: PaletteAction::OpenTask(task.id),
            });
        }
        entries
    }
}

/// Quadro resumido de tarefas exposto pela API interna para a Home.
pub(crate) struct HomeBoard<'a> {
    pub(crate) todo: Vec<&'a Task>,
    pub(crate) doing: Vec<&'a Task>,
    /// Concluídas, da mais recente para a mais antiga.
    pub(crate) done: Vec<&'a Task>,
}

impl ProjectsState {
    /// Separa as tarefas nas três colunas da Home; `Backlog` entra em "A fazer".
    #[must_use]
    pub(crate) fn home_board(&self) -> HomeBoard<'_> {
        let pick = |wanted: &[TaskStatus]| -> Vec<&Task> {
            self.tasks
                .iter()
                .filter(|task| wanted.contains(&task.status))
                .collect()
        };
        let mut done = pick(&[TaskStatus::Done]);
        done.sort_by_key(|task| std::cmp::Reverse(task.updated_at));
        HomeBoard {
            todo: pick(&[TaskStatus::Todo, TaskStatus::Backlog]),
            doing: pick(&[TaskStatus::InProgress]),
            done,
        }
    }

    /// Tarefas com data anterior a `today` ainda não concluídas.
    #[must_use]
    pub(crate) fn overdue_tasks(&self, today: NaiveDate) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|task| task.status != TaskStatus::Done)
            .filter(|task| task.planned_day().is_some_and(|date| date < today))
            .collect()
    }

    /// Nome e cor do primeiro projeto vinculado à tarefa.
    #[must_use]
    pub(crate) fn task_project(&self, task: &Task) -> Option<(&str, usize)> {
        let id = task.project_links.first()?.project_id;
        self.projects
            .iter()
            .enumerate()
            .find(|(_, project)| project.id == id)
            .map(|(idx, project)| {
                let color = project_color_index(&project.color_token, idx);
                (project.title.as_str(), color)
            })
    }

    /// Retorna as próximas `limit` tarefas ordenadas por prioridade de execução no dia.
    #[must_use]
    pub(crate) fn ordered_action_tasks(&self, today: NaiveDate, limit: usize) -> Vec<&Task> {
        let mut ordered: Vec<&Task> = self.tasks.iter().collect();
        ordered.sort_by_key(|task| {
            let done_rank = u8::from(task.status == TaskStatus::Done);
            let doing_rank = u8::from(task.status != TaskStatus::InProgress);
            let overdue_rank = u8::from(task.planned_day().is_none_or(|d| d > today));
            (done_rank, doing_rank, overdue_rank)
        });
        ordered.truncate(limit);
        ordered
    }
}

/// Converte `color_token` salvo no projeto para o índice estável de `CategoryColor`, usando `fallback_idx` para tokens legados.
#[must_use]
pub fn project_color_index(color_token: &str, fallback_idx: usize) -> usize {
    match color_token {
        "sage" => 0,
        "terracotta" => 1,
        "slate" => 2,
        "ochre" => 3,
        "lavender" => 4,
        "moss" => 5,
        "coral" => 6,
        _ => fallback_idx % 7,
    }
}

const fn color_token_for_index(index: usize) -> &'static str {
    match index % 7 {
        0 => "sage",
        1 => "terracotta",
        2 => "slate",
        3 => "ochre",
        4 => "lavender",
        5 => "moss",
        _ => "coral",
    }
}

fn classify_existing_or_anytime(task: &Task) -> TaskTurn {
    task.planned_stamp().map_or(TaskTurn::Anytime, |stamp| {
        classify_task_turn(Some(stamp), None, task.priority)
    })
}

fn format_date_and_turn(date: NaiveDate, turn: TaskTurn) -> String {
    let hour = turn.default_hour();
    if hour.is_empty() {
        date.format("%Y-%m-%d").to_string()
    } else {
        format!("{} {hour}", date.format("%Y-%m-%d"))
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod home_board_tests {
    use super::*;

    #[test]
    fn brings_only_open_overdue_tasks_to_today() {
        let now = now();
        let today = now.date_naive();
        let mut state = ProjectsState::sample(today, now);
        let yesterday = today - Duration::days(1);
        state.tasks[0].start_at = Some(format!("{yesterday} 14:00"));
        state.tasks[0].due_at = None;
        state.tasks[0].status = TaskStatus::Todo;
        state.tasks[1].start_at = Some(yesterday.to_string());
        state.tasks[1].status = TaskStatus::Done;

        state.update(ProjectsMessage::BringOverdueToToday(today), now);

        let moved = format!("{today} 14:00");
        assert_eq!(state.tasks[0].start_at.as_deref(), Some(moved.as_str()));
        assert_eq!(state.tasks[1].planned_day(), Some(yesterday));
    }

    #[test]
    fn quick_entry_schedules_the_day_and_time_written_in_the_text() {
        let now = now();
        let mut state = ProjectsState::sample(now.date_naive(), now);
        state.update(
            ProjectsMessage::QuickTaskTitleChanged("Revisar notas amanhã às 15h".into()),
            now,
        );
        state.update(
            ProjectsMessage::CreateQuickTaskInTurn {
                date: now.date_naive(),
                turn: TaskTurn::Anytime,
            },
            now,
        );
        let task = state.tasks.last().unwrap();
        assert_eq!(task.title, "Revisar notas");
        assert_eq!(task.start_at.as_deref(), Some("2026-12-23 15:00"));
    }

    fn now() -> chrono::DateTime<chrono::Utc> {
        "2026-12-22T15:00:00Z".parse().unwrap()
    }

    #[test]
    fn overdue_task_leaves_the_list_after_moving_to_today() {
        let today = now().date_naive();
        let mut state = ProjectsState::sample(today, now());
        let id = state.tasks[0].id;
        state.tasks[0].status = TaskStatus::Todo;
        state.tasks[0].start_at = Some("2026-12-20".to_string());
        assert!(state.overdue_tasks(today).iter().any(|t| t.id == id));

        state.update(ProjectsMessage::MoveTaskToToday(id), now());

        assert!(!state.overdue_tasks(today).iter().any(|t| t.id == id));
    }

    #[test]
    fn every_task_lands_in_exactly_one_column() {
        let state = ProjectsState::sample(now().date_naive(), now());
        let board = state.home_board();
        assert_eq!(
            board.todo.len() + board.doing.len() + board.done.len(),
            state.tasks.len()
        );
    }
}
