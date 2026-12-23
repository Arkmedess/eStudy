//! Estado e transições do Calendário Unificado e Drawer "Hoje".

use chrono::{DateTime, Datelike, Duration, Months, NaiveDate, NaiveTime, Timelike, Utc};
use estudy_domain::{
    CalendarEvent, CalendarOccurrence, CalendarViewMode, EntityId, Project, RecurrenceRule, Task,
    expand_calendar_items,
};
use estudy_ui_kit::{CategoryColor, Icon};
use std::collections::BTreeSet;

use crate::command_palette::{AppRoute, PaletteAction, PaletteCommand};

/// As 5 categorias coloridas da Agenda exibidas na legenda e no formulário de compromisso.
pub const AGENDA_CATEGORIES: [(&str, &str, CategoryColor); 5] = [
    ("Pessoal", "terracotta", CategoryColor::Terracotta),
    ("Estudos", "slate", CategoryColor::Slate),
    ("Projetos", "sage", CategoryColor::Sage),
    ("Prazos", "ochre", CategoryColor::Ochre),
    ("Revisão", "lavender", CategoryColor::Lavender),
];

/// Rascunho do formulário rápido "+ Novo compromisso" / editar compromisso.
#[derive(Debug, Clone)]
pub struct CreateEventDraft {
    /// Indica se o formulário rápido está aberto.
    pub open: bool,
    /// Identificador do evento em edição, se não for criação.
    pub editing_event_id: Option<EntityId>,
    /// Título do novo evento.
    pub title: String,
    /// Hora de início (`HH:MM`).
    pub start_hhmm: String,
    /// Hora de fim (`HH:MM`).
    pub end_hhmm: String,
    /// Indica se o novo evento ocupa o dia inteiro.
    pub all_day: bool,
    /// Recorrência do novo evento.
    pub recurrence: Option<RecurrenceRule>,
    /// Índice na lista `AGENDA_CATEGORIES` (`0..5`).
    pub category_idx: usize,
}

impl Default for CreateEventDraft {
    fn default() -> Self {
        Self {
            open: false,
            editing_event_id: None,
            title: String::new(),
            start_hhmm: "10:00".to_string(),
            end_hhmm: "11:00".to_string(),
            all_day: false,
            recurrence: None,
            category_idx: 2,
        }
    }
}

/// Estado completo da fatia Calendário Unificado + Drawer "Hoje".
#[derive(Debug, Clone)]
pub struct CalendarState {
    /// Eventos salvos.
    pub events: Vec<CalendarEvent>,
    /// Modo de visualização ativo (`Ano / Mês / Semana / Dia`).
    pub view_mode: CalendarViewMode,
    /// Data de referência para navegação no calendário.
    pub cursor_date: NaiveDate,
    /// Visibilidade da barra lateral esquerda contextual (`240px`, `Ctrl+B`).
    pub sidebar_visible: bool,
    /// Projetos marcados nos checkboxes de filtro (vazio = todos visíveis).
    pub selected_project_ids: BTreeSet<EntityId>,
    /// Filtro rápido por tag.
    pub active_tag_filter: Option<String>,
    /// Filtro rápido por categoria na legenda inferior (`0..5`).
    pub active_category_filter: Option<usize>,
    /// Rascunho do formulário rápido "+ Novo compromisso".
    pub create_draft: CreateEventDraft,
    /// Controla abertura do Card do Dia ao clicar numa data da Agenda.
    pub day_peek_open: bool,
    /// Controla abertura do Drawer deslizante "Hoje".
    pub today_drawer_open: bool,
    dirty_event_ids: BTreeSet<EntityId>,
    deleted_event_ids: BTreeSet<EntityId>,
}

/// Mensagens da fatia Calendário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarMessage {
    /// Recolhe ou expande a barra lateral contextual (`Ctrl+B`).
    ToggleSidebar,
    /// Alterna entre `Ano / Mês / Semana / Dia`.
    SetViewMode(CalendarViewMode),
    /// Avança ou retrocede o período atual (`-1` ou `+1`).
    ShiftPeriod(i32),
    /// Salta diretamente para a data de hoje.
    JumpToToday(NaiveDate),
    /// Seleciona uma data específica (e salta para ela).
    SelectDate(NaiveDate),
    /// Abre o Card do Dia da Agenda para visualizar/criar/editar compromissos.
    OpenDayPeek(NaiveDate),
    /// Fecha o Card do Dia da Agenda.
    CloseDayPeek,
    /// Marca ou desmarca checkbox de filtro por projeto.
    ToggleProjectFilter(EntityId),
    /// Filtra por tag.
    ToggleTagFilter(Option<String>),
    /// Filtra pela categoria selecionada na legenda do rodapé.
    ToggleCategoryFilter(Option<usize>),
    /// Abre ou fecha o formulário "+ Novo compromisso".
    ToggleCreateForm,
    /// Abre o formulário preenchido para editar um evento existente.
    EditEvent(EntityId),
    /// Exclui (soft-delete) um evento existente.
    DeleteEvent(EntityId),
    /// Restaura um evento recém-excluído (Desfazer).
    RestoreEvent(CalendarEvent),
    /// Atualiza título do novo evento.
    NewTitleChanged(String),
    /// Atualiza início (`HH:MM`) do novo evento.
    NewStartChanged(String),
    /// Atualiza fim (`HH:MM`) do novo evento.
    NewEndChanged(String),
    /// Alterna dia inteiro no novo evento.
    ToggleNewAllDay,
    /// Define recorrência do novo evento.
    SetNewRecurrence(Option<RecurrenceRule>),
    /// Define a categoria colorida do compromisso no formulário.
    SetNewCategory(usize),
    /// Cria ou atualiza o evento na data selecionada.
    CreateEvent,
    /// Abre o Drawer "Hoje".
    OpenTodayDrawer,
    /// Cria um compromisso com dia e horário definidos (janela livre da Início).
    AddEventAt {
        /// Título.
        title: String,
        /// Dia.
        date: NaiveDate,
        /// Minuto de início.
        start_minute: u16,
        /// Minuto de término.
        end_minute: u16,
    },
    /// Fecha o Drawer "Hoje".
    CloseTodayDrawer,
}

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
            view_mode: CalendarViewMode::Month,
            cursor_date: today,
            sidebar_visible: true,
            selected_project_ids: BTreeSet::new(),
            active_tag_filter: None,
            active_category_filter: None,
            create_draft: CreateEventDraft::default(),
            day_peek_open: false,
            today_drawer_open: false,
            dirty_event_ids: BTreeSet::new(),
            deleted_event_ids: BTreeSet::new(),
        }
    }

    /// Extrai e limpa os IDs de eventos modificados para persistência seletiva.
    pub fn take_dirty_events(&mut self) -> Vec<EntityId> {
        std::mem::take(&mut self.dirty_event_ids)
            .into_iter()
            .collect()
    }

    /// Extrai e limpa os IDs de eventos removidos (soft-delete) para persistência no `SQLite`.
    pub fn take_deleted_events(&mut self) -> Vec<EntityId> {
        std::mem::take(&mut self.deleted_event_ids)
            .into_iter()
            .collect()
    }

    /// Intervalo `(início, fim)` visível no modo de calendário atual.
    #[must_use]
    pub fn visible_range(&self) -> (NaiveDate, NaiveDate) {
        match self.view_mode {
            CalendarViewMode::Year => {
                let start = NaiveDate::from_ymd_opt(self.cursor_date.year(), 1, 1)
                    .unwrap_or(self.cursor_date);
                let end = NaiveDate::from_ymd_opt(self.cursor_date.year(), 12, 31)
                    .unwrap_or(self.cursor_date);
                (start, end)
            }
            CalendarViewMode::Month => {
                let start =
                    NaiveDate::from_ymd_opt(self.cursor_date.year(), self.cursor_date.month(), 1)
                        .unwrap_or(self.cursor_date);
                let end = start
                    .checked_add_months(Months::new(1))
                    .map_or(self.cursor_date, |next| next - Duration::days(1));
                (start, end)
            }
            CalendarViewMode::Week => {
                let offset = i64::from(self.cursor_date.weekday().num_days_from_monday());
                let start = self.cursor_date - Duration::days(offset);
                (start, start + Duration::days(6))
            }
            CalendarViewMode::Day => (self.cursor_date, self.cursor_date),
        }
    }

    /// Expande eventos e tarefas com prazo aplicando os filtros de projeto, tag e categoria ativos.
    #[must_use]
    pub fn visible_occurrences(&self, tasks: &[Task]) -> Vec<CalendarOccurrence> {
        let (start, end) = self.visible_range();
        let all = expand_calendar_items(&self.events, tasks, start, end);
        all.into_iter()
            .filter(|occ| self.matches_filters(occ))
            .collect()
    }

    /// Expande todo o mês de `cursor_date` aplicando os filtros ativos (para a aba `Lista`).
    #[must_use]
    pub fn month_occurrences(&self, tasks: &[Task]) -> Vec<CalendarOccurrence> {
        let start = NaiveDate::from_ymd_opt(self.cursor_date.year(), self.cursor_date.month(), 1)
            .unwrap_or(self.cursor_date);
        let end = start
            .checked_add_months(Months::new(1))
            .map_or(self.cursor_date, |next| next - Duration::days(1));
        expand_calendar_items(&self.events, tasks, start, end)
            .into_iter()
            .filter(|occ| self.matches_filters(occ))
            .collect()
    }

    /// Retorna o índice de categoria (`0..5`) associado a uma ocorrência de calendário.
    #[must_use]
    pub fn occurrence_category_idx(&self, occ: &CalendarOccurrence) -> usize {
        if occ.is_task_deadline {
            return 3;
        }
        self.events
            .iter()
            .find(|ev| ev.id == occ.source_id)
            .map_or(2, |ev| category_idx_from_token(&ev.color_token))
    }

    /// Retorna a cor semântica de uma ocorrência da Agenda.
    #[must_use]
    pub fn occurrence_color(&self, occ: &CalendarOccurrence) -> CategoryColor {
        AGENDA_CATEGORIES[self.occurrence_category_idx(occ)].2
    }

    /// Lista todas as tags únicas dos eventos carregados.
    #[must_use]
    pub fn available_tags(&self) -> Vec<String> {
        let mut tags = BTreeSet::new();
        for ev in &self.events {
            for tag in &ev.tags {
                tags.insert(tag.clone());
            }
        }
        tags.into_iter().collect()
    }

    /// Processa mensagens da fatia Calendário.
    pub fn update(&mut self, message: CalendarMessage, now_utc: DateTime<Utc>) {
        match message {
            CalendarMessage::ToggleSidebar => self.sidebar_visible = !self.sidebar_visible,
            CalendarMessage::SetViewMode(mode) => self.view_mode = mode,
            CalendarMessage::ShiftPeriod(delta) => self.shift_period(delta),
            CalendarMessage::JumpToToday(today) => self.cursor_date = today,
            CalendarMessage::SelectDate(date) => self.cursor_date = date,
            CalendarMessage::OpenDayPeek(date) => {
                self.cursor_date = date;
                self.day_peek_open = true;
            }
            CalendarMessage::CloseDayPeek => {
                self.day_peek_open = false;
            }
            CalendarMessage::ToggleProjectFilter(project_id) => {
                if !self.selected_project_ids.remove(&project_id) {
                    self.selected_project_ids.insert(project_id);
                }
            }
            CalendarMessage::ToggleTagFilter(tag) => self.active_tag_filter = tag,
            CalendarMessage::ToggleCategoryFilter(cat) => {
                self.active_category_filter = if self.active_category_filter == cat {
                    None
                } else {
                    cat
                };
            }
            CalendarMessage::ToggleCreateForm => {
                self.create_draft.open = !self.create_draft.open;
                if self.create_draft.open {
                    self.create_draft.editing_event_id = None;
                    self.create_draft.title.clear();
                }
            }
            CalendarMessage::EditEvent(event_id) => self.start_edit_event(&event_id),
            CalendarMessage::DeleteEvent(event_id) => {
                let before = self.events.len();
                self.events.retain(|ev| ev.id != event_id);
                if self.events.len() < before {
                    self.dirty_event_ids.remove(&event_id);
                    self.deleted_event_ids.insert(event_id);
                }
            }
            CalendarMessage::RestoreEvent(mut event) => {
                let id = event.id;
                event.updated_at = now_utc;
                self.deleted_event_ids.remove(&id);
                match self.events.iter_mut().find(|ev| ev.id == id) {
                    Some(known) => *known = event,
                    None => self.events.push(event),
                }
                self.dirty_event_ids.insert(id);
            }
            CalendarMessage::NewTitleChanged(title) => self.create_draft.title = title,
            CalendarMessage::NewStartChanged(val) => self.create_draft.start_hhmm = val,
            CalendarMessage::NewEndChanged(val) => self.create_draft.end_hhmm = val,
            CalendarMessage::ToggleNewAllDay => {
                self.create_draft.all_day = !self.create_draft.all_day;
            }
            CalendarMessage::SetNewRecurrence(rule) => self.create_draft.recurrence = rule,
            CalendarMessage::SetNewCategory(idx) => {
                self.create_draft.category_idx = idx % AGENDA_CATEGORIES.len();
            }
            CalendarMessage::CreateEvent => self.create_or_update_event_from_form(now_utc),
            CalendarMessage::AddEventAt {
                title,
                date,
                start_minute,
                end_minute,
            } => self.add_event(&title, date, (start_minute, end_minute), now_utc),
            CalendarMessage::OpenTodayDrawer => self.today_drawer_open = true,
            CalendarMessage::CloseTodayDrawer => self.today_drawer_open = false,
        }
    }

    /// Cria rapidamente um evento no dia selecionado (usado também pelo `Ctrl+K > novo evento`).
    pub fn quick_add_event(&mut self, title: &str, now_utc: DateTime<Utc>) {
        self.add_event(title, self.cursor_date, (10 * 60, 11 * 60), now_utc);
    }

    /// Acrescenta um compromisso simples entre os minutos informados.
    fn add_event(
        &mut self,
        title: &str,
        date: NaiveDate,
        (start, end): (u16, u16),
        now_utc: DateTime<Utc>,
    ) {
        let trimmed = title.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let at = |minute: u16| combine_utc(date, u32::from(minute / 60), u32::from(minute % 60));
        let id = EntityId::new_v7();
        self.events.push(CalendarEvent {
            id,
            title: trimmed,
            description: String::new(),
            project_id: self.selected_project_ids.iter().next().copied(),
            starts_at: at(start),
            ends_at: at(end),
            all_day: false,
            recurrence: None,
            color_token: "accent".to_string(),
            tags: Vec::new(),
            created_at: now_utc,
            updated_at: now_utc,
        });
        self.dirty_event_ids.insert(id);
    }

    fn matches_filters(&self, occ: &CalendarOccurrence) -> bool {
        let project_ok = if self.selected_project_ids.is_empty() {
            true
        } else {
            occ.project_id
                .as_ref()
                .is_some_and(|id| self.selected_project_ids.contains(id))
        };

        let tag_ok = match &self.active_tag_filter {
            Some(tag) => occ
                .tags
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(tag)),
            None => true,
        };

        let cat_ok = match self.active_category_filter {
            Some(cat_idx) => self.occurrence_category_idx(occ) == cat_idx,
            None => true,
        };

        project_ok && tag_ok && cat_ok
    }

    fn shift_period(&mut self, delta: i32) {
        self.cursor_date = match self.view_mode {
            CalendarViewMode::Year => {
                let target_year = self.cursor_date.year() + delta;
                NaiveDate::from_ymd_opt(target_year, self.cursor_date.month(), 1)
                    .unwrap_or(self.cursor_date)
            }
            CalendarViewMode::Month => {
                if delta >= 0 {
                    self.cursor_date
                        .checked_add_months(Months::new(delta.unsigned_abs()))
                        .unwrap_or(self.cursor_date)
                } else {
                    self.cursor_date
                        .checked_sub_months(Months::new(delta.unsigned_abs()))
                        .unwrap_or(self.cursor_date)
                }
            }
            CalendarViewMode::Week => self.cursor_date + Duration::weeks(i64::from(delta)),
            CalendarViewMode::Day => self.cursor_date + Duration::days(i64::from(delta)),
        };
    }

    fn start_edit_event(&mut self, event_id: &EntityId) {
        let Some(ev) = self
            .events
            .iter()
            .find(|item| item.id == *event_id)
            .cloned()
        else {
            return;
        };
        self.cursor_date = ev.starts_at.date_naive();
        self.create_draft = CreateEventDraft {
            open: true,
            editing_event_id: Some(ev.id),
            title: ev.title,
            start_hhmm: format!("{:02}:{:02}", ev.starts_at.hour(), ev.starts_at.minute()),
            end_hhmm: format!("{:02}:{:02}", ev.ends_at.hour(), ev.ends_at.minute()),
            all_day: ev.all_day,
            recurrence: ev.recurrence,
            category_idx: category_idx_from_token(&ev.color_token),
        };
    }

    fn create_or_update_event_from_form(&mut self, now_utc: DateTime<Utc>) {
        let title = self.create_draft.title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let (sh, sm) = parse_hhmm(&self.create_draft.start_hhmm).unwrap_or((10, 0));
        let (eh, em) = parse_hhmm(&self.create_draft.end_hhmm).unwrap_or((11, 0));
        let starts_at = combine_utc(self.cursor_date, sh, sm);
        let mut ends_at = combine_utc(self.cursor_date, eh, em);
        if ends_at < starts_at {
            ends_at = starts_at + Duration::hours(1);
        }
        let color_token = AGENDA_CATEGORIES
            [self.create_draft.category_idx % AGENDA_CATEGORIES.len()]
        .1
        .to_string();

        if let Some(edit_id) = self.create_draft.editing_event_id.take()
            && let Some(ev) = self.events.iter_mut().find(|item| item.id == edit_id)
        {
            ev.title = title;
            ev.starts_at = starts_at;
            ev.ends_at = ends_at;
            ev.all_day = self.create_draft.all_day;
            ev.recurrence = self.create_draft.recurrence;
            ev.color_token = color_token;
            ev.updated_at = now_utc;
            self.dirty_event_ids.insert(edit_id);
        } else {
            let id = EntityId::new_v7();
            self.events.push(CalendarEvent {
                id,
                title,
                description: String::new(),
                project_id: self.selected_project_ids.iter().next().copied(),
                starts_at,
                ends_at,
                all_day: self.create_draft.all_day,
                recurrence: self.create_draft.recurrence,
                color_token,
                tags: Vec::new(),
                created_at: now_utc,
                updated_at: now_utc,
            });
            self.dirty_event_ids.insert(id);
        }

        self.create_draft.title.clear();
        self.create_draft.open = false;
    }

    /// Entradas pesquisáveis de compromissos para a paleta `Ctrl+K`.
    #[must_use]
    pub(crate) fn search_entries(&self) -> Vec<PaletteCommand> {
        self.events
            .iter()
            .map(|event| PaletteCommand {
                id: format!("event:{}", event.id),
                label: event.title.clone(),
                hint: format!("Compromisso · {}", event.starts_at.format("%d/%m %H:%M")),
                shortcut: None,
                icon: Icon::Calendar,
                action: PaletteAction::Navigate(AppRoute::Calendar),
            })
            .collect()
    }
}

fn category_idx_from_token(token: &str) -> usize {
    match token {
        "terracotta" | "coral" => 0,
        "slate" => 1,
        "ochre" | "warning" => 3,
        "lavender" => 4,
        _ => 2,
    }
}

fn combine_utc(date: NaiveDate, hour: u32, minute: u32) -> DateTime<Utc> {
    let time = NaiveTime::from_hms_opt(hour, minute, 0).unwrap_or(NaiveTime::MIN);
    DateTime::from_naive_utc_and_offset(date.and_time(time), Utc)
}

fn parse_hhmm(raw: &str) -> Option<(u32, u32)> {
    let mut parts = raw.trim().split(':');
    let h: u32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    (h < 24 && m < 60).then_some((h, m))
}

#[cfg(test)]
mod add_event_tests {
    use super::*;

    #[test]
    fn add_event_at_uses_the_chosen_day_and_hours() {
        let now = Utc::now();
        let date = now.date_naive();
        let mut state = CalendarState::sample(date, now, &[]);
        let before = state.events.len();
        state.update(
            CalendarMessage::AddEventAt {
                title: "  Leitura ".to_string(),
                date,
                start_minute: 18 * 60,
                end_minute: 19 * 60,
            },
            now,
        );
        assert_eq!(state.events.len(), before + 1);
        let created = state.events.last().map(|ev| {
            (
                ev.title.clone(),
                ev.starts_at == combine_utc(date, 18, 0),
                ev.ends_at == combine_utc(date, 19, 0),
                state.dirty_event_ids.contains(&ev.id),
            )
        });
        assert_eq!(created, Some(("Leitura".to_string(), true, true, true)));
    }
}
