//! Regras puras do módulo de Estudos: ciclo contínuo, revisões espaçadas, flashcards e métricas.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use std::collections::HashMap;

use crate::ids::EntityId;

/// Degraus padrão do algoritmo fixo de revisão espaçada (`1/7/14/30/60d`).
pub const FIXED_REVIEW_INTERVALS: [u16; 5] = [1, 7, 14, 30, 60];

/// Modalidade de sessão de estudo registrada pelo usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StudyModality {
    /// Leitura ou aula teórica.
    Theory,
    /// Resolução de bateria de questões.
    Questions,
    /// Revisão espaçada ou flashcards.
    Review,
}

impl StudyModality {
    /// Todas as modalidades selecionáveis na tela de Estudos.
    pub const ALL: [Self; 3] = [Self::Theory, Self::Questions, Self::Review];

    /// Representação estável no banco `SQLite`.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Theory => "theory",
            Self::Questions => "questions",
            Self::Review => "review",
        }
    }

    /// Converte texto persistido no `SQLite` para [`StudyModality`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "questions" => Self::Questions,
            "review" => Self::Review,
            _ => Self::Theory,
        }
    }

    /// Rótulo legível em português.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Theory => "Teoria",
            Self::Questions => "Questões",
            Self::Review => "Revisão",
        }
    }
}

/// Algoritmo de agendamento de revisões espaçadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReviewAlgorithm {
    /// Degraus fixos (`1`, `7`, `14`, `30` e `60` dias).
    Fixed,
    /// Agendamento adaptativo inspirado em `FSRS`.
    Fsrs,
}

impl ReviewAlgorithm {
    /// Todos os algoritmos disponíveis para revisões.
    pub const ALL: [Self; 2] = [Self::Fixed, Self::Fsrs];

    /// Representação estável no banco `SQLite`.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Fsrs => "fsrs",
        }
    }

    /// Converte texto persistido no `SQLite` para [`ReviewAlgorithm`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "fsrs" => Self::Fsrs,
            _ => Self::Fixed,
        }
    }

    /// Rótulo curto para alternadores de interface.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fixed => "Fixo",
            Self::Fsrs => "FSRS",
        }
    }
}

/// Avaliação de lembrança aplicada em revisões espaçadas e flashcards (`Active Recall`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecallRating {
    /// Não lembrou; reinicia o intervalo.
    Again,
    /// Lembrou com esforço.
    Hard,
    /// Lembrou bem dentro do esperado.
    Good,
    /// Lembrou com folga imediata.
    Easy,
}

impl RecallRating {
    /// Todas as respostas de revisão em ordem crescente de facilidade.
    pub const ALL: [Self; 4] = [Self::Again, Self::Hard, Self::Good, Self::Easy];

    /// Representação estável no banco `SQLite`.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Again => "again",
            Self::Hard => "hard",
            Self::Good => "good",
            Self::Easy => "easy",
        }
    }

    /// Converte texto persistido no `SQLite` para [`RecallRating`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Option<Self> {
        match raw {
            "again" => Some(Self::Again),
            "hard" => Some(Self::Hard),
            "good" => Some(Self::Good),
            "easy" => Some(Self::Easy),
            _ => None,
        }
    }

    /// Rótulo legível em português.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Again => "Errei",
            Self::Hard => "Difícil",
            Self::Good => "Bom",
            Self::Easy => "Fácil",
        }
    }
}

/// Disciplina pertencente ao ciclo contínuo de estudos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudySubject {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Nome da matéria.
    pub name: String,
    /// Índice estável da cor na paleta de categorias (`0..7`).
    pub color_index: usize,
    /// Posição de ordem dentro do ciclo contínuo.
    pub cycle_position: u32,
    /// Meta de minutos por volta na matéria.
    pub target_minutes: u16,
    /// Minutos já concluídos na volta corrente.
    pub completed_minutes: u16,
    /// Define se participa atualmente do rodízio do ciclo.
    pub active_in_cycle: bool,
    /// Data da prova ou da entrega que a matéria prepara, se houver.
    pub exam_date: Option<NaiveDate>,
    /// Livros da Estante que pertencem à matéria.
    pub book_ids: Vec<EntityId>,
    /// Tarefas que pertencem à matéria.
    pub task_ids: Vec<EntityId>,
}

impl StudySubject {
    /// Porcentagem concluída na volta atual (`0..=100`).
    #[must_use]
    pub fn progress_pct(&self) -> u8 {
        let target = u32::from(self.target_minutes.max(1));
        let done = u32::from(self.completed_minutes).min(target);
        let pct = (done * 100) / target;
        u8::try_from(pct.min(100)).unwrap_or(100)
    }
}

/// Retorna a matéria ativa da vez no ciclo contínuo (menor `cycle_position` ainda incompleta).
#[must_use]
pub fn current_cycle_subject(subjects: &[StudySubject]) -> Option<&StudySubject> {
    let mut active: Vec<&StudySubject> = subjects.iter().filter(|s| s.active_in_cycle).collect();
    if active.is_empty() {
        return None;
    }
    active.sort_by_key(|s| s.cycle_position);
    active
        .iter()
        .copied()
        .find(|s| s.completed_minutes < s.target_minutes.max(1))
        .or_else(|| active.first().copied())
}

/// Soma minutos concluídos para `subject_id` e reinicia o ciclo quando todas as ativas completam a volta.
pub fn record_cycle_minutes(
    subjects: &mut [StudySubject],
    subject_id: &EntityId,
    minutes: u16,
) -> bool {
    if let Some(subject) = subjects.iter_mut().find(|s| s.id == *subject_id) {
        subject.completed_minutes = subject.completed_minutes.saturating_add(minutes);
    }
    reset_cycle_if_lap_finished(subjects)
}

/// Conclui a vez de `subject_id` na volta atual, passando para a próxima matéria do ciclo.
pub fn advance_subject_turn(subjects: &mut [StudySubject], subject_id: &EntityId) -> bool {
    if let Some(subject) = subjects.iter_mut().find(|s| s.id == *subject_id) {
        subject.completed_minutes = subject.completed_minutes.max(subject.target_minutes.max(1));
    }
    reset_cycle_if_lap_finished(subjects)
}

fn reset_cycle_if_lap_finished(subjects: &mut [StudySubject]) -> bool {
    let has_active = subjects.iter().any(|s| s.active_in_cycle);
    if !has_active {
        return false;
    }
    let all_done = subjects
        .iter()
        .filter(|s| s.active_in_cycle)
        .all(|s| s.completed_minutes >= s.target_minutes.max(1));
    if !all_done {
        return false;
    }
    for subject in subjects.iter_mut().filter(|s| s.active_in_cycle) {
        subject.completed_minutes = 0;
    }
    true
}

/// Revisão espaçada vinculada a um tópico de estudo.
#[derive(Debug, Clone, PartialEq)]
pub struct SpacedReview {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Disciplina associada.
    pub subject_id: EntityId,
    /// Título do tópico a revisar.
    pub topic_title: String,
    /// Algoritmo usado (`Fixed` ou `Fsrs`).
    pub algorithm: ReviewAlgorithm,
    /// Intervalo atual em dias (`>= 1`).
    pub interval_days: u16,
    /// Fator de facilidade compatível com SM-2 (`>= 1.3`).
    pub ease_factor: f64,
    /// Estabilidade da memória no modo `FSRS`.
    pub stability: f64,
    /// Dificuldade estimada (`1.0..=10.0`) no modo `FSRS`.
    pub difficulty: f64,
    /// Próxima data agendada para revisão.
    pub due_date: NaiveDate,
    /// Instante da última conclusão, se já foi revisada ao menos uma vez.
    pub completed_at: Option<DateTime<Utc>>,
}

impl SpacedReview {
    /// Recalcula intervalo e próxima data com base na avaliação `rating`.
    pub fn apply_review(&mut self, rating: RecallRating, today: NaiveDate) {
        match self.algorithm {
            ReviewAlgorithm::Fixed => {
                self.interval_days = next_fixed_interval(self.interval_days, rating);
            }
            ReviewAlgorithm::Fsrs => {
                let (next_d, next_s, next_days) =
                    next_fsrs_state(self.difficulty, self.stability, rating);
                self.difficulty = next_d;
                self.stability = next_s;
                self.interval_days = next_days;
            }
        }
        self.due_date = today + Duration::days(i64::from(self.interval_days));
        self.completed_at = today
            .and_hms_opt(12, 0, 0)
            .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc));
    }
}

fn next_fixed_interval(current_days: u16, rating: RecallRating) -> u16 {
    let idx = FIXED_REVIEW_INTERVALS
        .iter()
        .position(|&step| step >= current_days)
        .unwrap_or(FIXED_REVIEW_INTERVALS.len() - 1);
    match rating {
        RecallRating::Again => FIXED_REVIEW_INTERVALS[0],
        RecallRating::Hard => current_days.max(FIXED_REVIEW_INTERVALS[0]),
        RecallRating::Good => {
            let next_idx = (idx + 1).min(FIXED_REVIEW_INTERVALS.len() - 1);
            FIXED_REVIEW_INTERVALS[next_idx]
        }
        RecallRating::Easy => {
            let next_idx = (idx + 2).min(FIXED_REVIEW_INTERVALS.len() - 1);
            FIXED_REVIEW_INTERVALS[next_idx]
        }
    }
}

fn next_fsrs_state(difficulty: f64, stability: f64, rating: RecallRating) -> (f64, f64, u16) {
    let base_d = difficulty.clamp(1.0, 10.0);
    let base_s = stability.max(1.0);
    let (delta_d, next_s) = match rating {
        RecallRating::Again => (0.8, (base_s * 0.45).max(1.0)),
        RecallRating::Hard => (0.3, (base_s * 1.25).max(1.0)),
        RecallRating::Good => (-0.1, base_s * (1.85 + (11.0 - base_d) * 0.12)),
        RecallRating::Easy => (-0.4, base_s * (2.60 + (11.0 - base_d) * 0.18)),
    };
    let next_d = (base_d + delta_d).clamp(1.0, 10.0);
    let bounded_s = next_s.clamp(1.0, 365.0);
    let days = days_from_float(bounded_s);
    (next_d, bounded_s, days)
}

fn days_from_float(value: f64) -> u16 {
    let rounded = value.round().clamp(1.0, f64::from(u16::MAX));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let raw = rounded as u16;
    raw.max(1)
}

/// Cartão de repetição espaçada (*Active Recall*) com frente e verso em texto.
#[derive(Debug, Clone, PartialEq)]
pub struct Flashcard {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Disciplina associada.
    pub subject_id: EntityId,
    /// Pergunta exibida na frente do cartão.
    pub front_md: String,
    /// Resposta oculta revelada sob demanda.
    pub back_md: String,
    /// Data prevista da próxima revisão.
    pub due_date: NaiveDate,
    /// Intervalo corrente em dias.
    pub interval_days: u16,
    /// Fator de facilidade (`>= 1.3`).
    pub ease_factor: f64,
    /// Quantidade total de revisões realizadas.
    pub reps: u32,
    /// Quantidade de lapsos (`Again`).
    pub lapses: u32,
    /// Última avaliação registrada neste cartão.
    pub last_rating: Option<RecallRating>,
}

impl Flashcard {
    /// Atualiza intervalo, repetições e data do cartão após resposta do usuário.
    pub fn apply_rating(&mut self, rating: RecallRating, today: NaiveDate) {
        self.reps = self.reps.saturating_add(1);
        self.last_rating = Some(rating);

        let cur = f64::from(self.interval_days.max(1));
        match rating {
            RecallRating::Again => {
                self.lapses = self.lapses.saturating_add(1);
                self.ease_factor = (self.ease_factor - 0.2).max(1.3);
                self.interval_days = 1;
            }
            RecallRating::Hard => {
                self.ease_factor = (self.ease_factor - 0.1).max(1.3);
                self.interval_days = days_from_float((cur * 1.2).max(1.0));
            }
            RecallRating::Good => {
                self.interval_days = days_from_float((cur * self.ease_factor).max(3.0));
            }
            RecallRating::Easy => {
                self.ease_factor = (self.ease_factor + 0.15).min(3.2);
                self.interval_days = days_from_float((cur * self.ease_factor * 1.3).max(4.0));
            }
        }
        self.due_date = today + Duration::days(i64::from(self.interval_days));
    }
}

/// Registro no Caderno de Erros para revisar falhas em questões e simulados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorNote {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Disciplina relacionada.
    pub subject_id: EntityId,
    /// Enunciado ou resumo da questão errada.
    pub question_summary: String,
    /// Causa principal do erro (distração, lacuna teórica, pegadinha).
    pub mistake_reason: String,
    /// Correção anotada pelo estudante.
    pub correction_md: String,
    /// Data e hora de criação.
    pub created_at: DateTime<Utc>,
}

/// Registro resumido de sessão de estudo para indicadores e gráficos de desempenho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudySessionRecord {
    /// Identificador único da sessão.
    pub id: EntityId,
    /// Matéria estudada.
    pub subject_id: EntityId,
    /// Modalidade praticada (`Theory`, `Questions` ou `Review`).
    pub modality: StudyModality,
    /// Duração registrada em minutos.
    pub duration_minutes: u16,
    /// Total de questões resolvidas na sessão.
    pub questions_total: u16,
    /// Acertos obtidos na sessão.
    pub questions_right: u16,
    /// Data calendário da sessão.
    pub session_date: NaiveDate,
    /// Assunto do sumário a que a sessão pertence.
    pub topic_id: Option<EntityId>,
}

/// Calcula o aproveitamento percentual (`0..=100`) agregado em questões resolvidas.
#[must_use]
pub fn overall_question_accuracy(sessions: &[StudySessionRecord]) -> Option<u8> {
    let mut total = 0_u32;
    let mut right = 0_u32;
    for session in sessions {
        total = total.saturating_add(u32::from(session.questions_total));
        right = right.saturating_add(u32::from(
            session.questions_right.min(session.questions_total),
        ));
    }
    if total == 0 {
        return None;
    }
    let pct = (right * 100) / total;
    Some(u8::try_from(pct.min(100)).unwrap_or(100))
}

/// Soma minutos totais estudados por matéria mantendo a ordem de `subjects`.
#[must_use]
pub fn minutes_per_subject(
    subjects: &[StudySubject],
    sessions: &[StudySessionRecord],
) -> Vec<(EntityId, u32)> {
    let mut totals: HashMap<&EntityId, u32> = HashMap::new();
    for session in sessions {
        let entry = totals.entry(&session.subject_id).or_insert(0);
        *entry = entry.saturating_add(u32::from(session.duration_minutes));
    }
    subjects
        .iter()
        .map(|subject| {
            let mins = totals.get(&subject.id).copied().unwrap_or(0);
            (subject.id, mins)
        })
        .collect()
}

/// Constrói a série diária de minutos estudados nos últimos `days` dias terminando em `today`.
#[must_use]
pub fn daily_study_minutes_series(
    sessions: &[StudySessionRecord],
    today: NaiveDate,
    days: usize,
) -> Vec<f32> {
    if days == 0 {
        return Vec::new();
    }
    let mut by_day: HashMap<NaiveDate, u32> = HashMap::new();
    for session in sessions {
        let entry = by_day.entry(session.session_date).or_insert(0);
        *entry = entry.saturating_add(u32::from(session.duration_minutes));
    }

    let mut out = Vec::with_capacity(days);
    for offset in (0..days).rev() {
        let days_back = i64::try_from(offset).unwrap_or(i64::MAX);
        let day = today - Duration::days(days_back);
        let mins = by_day.get(&day).copied().unwrap_or(0);
        out.push(f32::from(u16::try_from(mins).unwrap_or(u16::MAX)));
    }
    out
}

/// Minutos de cada dia, de segunda a domingo, na semana que contém `today`.
#[must_use]
pub fn week_study_minutes(sessions: &[StudySessionRecord], today: NaiveDate) -> [u32; 7] {
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let mut week = [0_u32; 7];
    for session in sessions {
        let offset = (session.session_date - monday).num_days();
        if let Ok(index) = usize::try_from(offset)
            && let Some(day) = week.get_mut(index)
        {
            *day = day.saturating_add(u32::from(session.duration_minutes));
        }
    }
    week
}
