//! Estado e transições do módulo de Estudos (`Estudy`).

use chrono::{DateTime, Duration, NaiveDate, Utc};
use estudy_domain::{
    EntityId, ErrorNote, Flashcard, FocusDetails, FocusSessionDraft, PomodoroPreset, RecallRating,
    ReviewAlgorithm, SpacedReview, StudyModality, StudySessionRecord, StudySubject, StudyTopic,
    advance_subject_turn, current_cycle_subject, join_error_cause, record_cycle_minutes,
    same_topic, split_error_cause,
};
use estudy_ui_kit::Icon;
use iced::widget::text_editor;
use std::collections::BTreeSet;

use super::notebook::NotebookPlace;
use super::today::{ReviewSession, past_day, redo_title};
use super::topics::{RenameDraft, TopicMessage};
use crate::command_palette::{AppRoute, PaletteAction, PaletteCommand};

/// Meta semanal de quem ainda não escolheu uma.
const DEFAULT_WEEKLY_GOAL_HOURS: u8 = 10;

/// Aba principal exibida na área de trabalho de Estudos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudiesTab {
    /// Ciclo contínuo de matérias e fila de revisões espaçadas.
    #[default]
    CycleAndReviews,
    /// Uma página por dia, com o que aconteceu nele.
    Days,
    /// Sessão de flashcards com *Active Recall*.
    Flashcards,
    /// Caderno de erros em modo lista + detalhe inline.
    ErrorNotebook,
    /// Gráficos e indicadores de desempenho.
    Analytics,
}

impl StudiesTab {
    /// Lista ordenada das abas do módulo.
    pub const ALL: [Self; 5] = [
        Self::CycleAndReviews,
        Self::Days,
        Self::Flashcards,
        Self::ErrorNotebook,
        Self::Analytics,
    ];

    /// Rótulo exibido nos seletores segmentados.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CycleAndReviews => "Central",
            Self::Days => "Dias",
            Self::Flashcards => "Cartões",
            Self::ErrorNotebook => "Erros",
            Self::Analytics => "Desempenho",
        }
    }
}

/// Janela de tempo do desempenho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatsRange {
    /// Últimos 7 dias.
    Week,
    /// Últimos 30 dias.
    #[default]
    Month,
    /// Últimos 90 dias.
    Quarter,
    /// Tudo o que está carregado.
    All,
}

impl StatsRange {
    /// Opções na ordem exibida.
    pub const ALL: [Self; 4] = [Self::Week, Self::Month, Self::Quarter, Self::All];

    /// Rótulo do seletor.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Week => "7 dias",
            Self::Month => "30 dias",
            Self::Quarter => "90 dias",
            Self::All => "Tudo",
        }
    }

    pub(super) const fn days(self) -> Option<u64> {
        match self {
            Self::Week => Some(7),
            Self::Month => Some(30),
            Self::Quarter => Some(90),
            Self::All => None,
        }
    }
}

/// Conjunto de alterações pendentes para gravação em lote no `SQLite`.
#[derive(Debug, Clone, Default)]
pub struct StudiesDirtyBatch {
    /// Identificadores de matérias alteradas ou criadas.
    pub dirty_subject_ids: BTreeSet<EntityId>,
    /// Identificadores de matérias removidas.
    pub deleted_subject_ids: BTreeSet<EntityId>,
    /// Identificadores de revisões alteradas ou criadas.
    pub dirty_review_ids: BTreeSet<EntityId>,
    /// Identificadores de revisões removidas.
    pub deleted_review_ids: BTreeSet<EntityId>,
    /// Identificadores de flashcards alterados ou criados.
    pub dirty_flashcard_ids: BTreeSet<EntityId>,
    /// Identificadores de flashcards removidos.
    pub deleted_flashcard_ids: BTreeSet<EntityId>,
    /// Identificadores de registros de erro alterados ou criados.
    pub dirty_error_ids: BTreeSet<EntityId>,
    /// Identificadores de registros de erro removidos.
    pub deleted_error_ids: BTreeSet<EntityId>,
    /// Novas sessões de estudo acumuladas desde a última gravação.
    pub pending_sessions: Vec<StudySessionRecord>,
    /// Registros de estudo apagados.
    pub deleted_session_ids: BTreeSet<EntityId>,
    /// Assuntos do sumário alterados ou criados.
    pub dirty_topic_ids: BTreeSet<EntityId>,
    /// Assuntos do sumário removidos.
    pub deleted_topic_ids: BTreeSet<EntityId>,
}

impl StudiesDirtyBatch {
    /// Informa se todas as coleções deste lote estão vazias.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.dirty_subject_ids.is_empty()
            && self.deleted_subject_ids.is_empty()
            && self.dirty_review_ids.is_empty()
            && self.deleted_review_ids.is_empty()
            && self.dirty_flashcard_ids.is_empty()
            && self.deleted_flashcard_ids.is_empty()
            && self.dirty_error_ids.is_empty()
            && self.deleted_error_ids.is_empty()
            && self.pending_sessions.is_empty()
            && self.deleted_session_ids.is_empty()
            && self.dirty_topic_ids.is_empty()
            && self.deleted_topic_ids.is_empty()
    }
}

/// Mensagens de interação da fatia de Estudos.
#[derive(Debug, Clone, PartialEq)]
pub enum StudiesMessage {
    /// Alterna entre as abas da área de Estudos.
    SetTab(StudiesTab),
    /// Seleciona a matéria ativa para filtrar revisões, cartões e erros.
    SelectSubject(EntityId),
    /// Atualiza o campo inline de nome para nova matéria.
    NewSubjectNameChanged(String),
    /// Cria uma nova matéria no final da fila do ciclo.
    CreateSubject,
    /// Alterna a cor de categoria da matéria.
    CycleSubjectColor(EntityId),
    /// Passa a vez da matéria atual do ciclo para o final da rotação.
    AdvanceCycleTurn,
    /// Pede a duração do foco na matéria informada.
    StartSubjectFocus(EntityId),
    /// Começa o foco da matéria com a duração escolhida.
    ConfirmSubjectFocus(PomodoroPreset),
    /// Fecha a escolha de duração sem começar nada.
    CancelSubjectFocus,
    /// Atualiza a linha de registro rápido.
    QuickEntryChanged(String),
    /// Registra o que foi digitado na linha rápida.
    SubmitQuickEntry,
    /// Mostra ou esconde o registro detalhado.
    ToggleDetails,
    /// Começa a fila de revisão de hoje.
    StartReview,
    /// Mostra a resposta do item em revisão.
    RevealAnswer,
    /// Avalia o item em revisão e passa ao próximo.
    RateCurrent(RecallRating),
    /// Tira o item atual das revisões.
    DropCurrent,
    /// Corrige a pergunta de um cartão.
    EditCardFront(EntityId, String),
    /// Corrige a resposta de um cartão.
    EditCardBack(EntityId, String),
    /// Digitação na lista de cartões em lote.
    BulkCardsAction(text_editor::Action),
    /// Cria um cartão por linha válida da lista.
    CreateBulkCards,
    /// Mostra os erros de uma matéria ou de todas.
    SetErrorFilter(Option<EntityId>),
    /// Causa do erro que está sendo anotado.
    PickNewCause(&'static str),
    /// Correção do erro que está sendo anotado.
    NewErrorCorrectionChanged(String),
    /// Causa do erro aberto.
    PickCause(&'static str),
    /// Cria um cartão a partir de um erro corrigido.
    CardFromError(EntityId),
    /// Período mostrado no desempenho.
    SetStatsRange(StatsRange),
    /// Apaga um registro de estudo.
    RemoveSession(EntityId),
    /// Data do registro detalhado, `dd/mm`; vazio é hoje.
    SessionDateChanged(String),
    /// Assunto do registro detalhado, que vira revisão.
    SessionTopicChanged(String),
    /// Sai da revisão sem avaliar o restante.
    EndReview,
    /// Abre ou fecha a edição de uma matéria.
    EditSubject(Option<EntityId>),
    /// Muda o nome da matéria em edição.
    SubjectNameEdited(String),
    /// Soma ou tira 15 minutos da meta por volta da matéria em edição.
    AdjustSubjectTarget(i8),
    /// Data da prova digitada como `dd/mm` ou `dd/mm/aaaa`.
    SubjectExamEdited(String),
    /// Liga ou desliga um livro à matéria em edição.
    ToggleBookLink(EntityId),
    /// Liga ou desliga uma tarefa à matéria em edição.
    ToggleTaskLink(EntityId),
    /// Atualiza o título da nova tarefa da matéria.
    SubjectTaskTitleChanged(String),
    /// Cria em Tarefas a tarefa digitada, já ligada à matéria.
    CreateSubjectTask,
    /// Soma ou tira uma hora da meta semanal.
    AdjustWeeklyGoal(i8),
    /// Marca um assunto no sumário, na matéria dona dele.
    SelectTopic(EntityId, String),
    /// Nome do assunto em digitação no sumário.
    TopicDraftChanged(String),
    /// Adiciona o assunto digitado.
    SubmitTopicDraft,
    /// Escolhe a parte que recebe o próximo assunto; vazio é sem parte.
    PickPart(String),
    /// Começa uma parte nova.
    NewPart,
    /// Nome da parte nova.
    PartDraftChanged(String),
    /// Abre a caixa para colar a ementa.
    OpenSyllabus,
    /// Digitação na ementa.
    SyllabusAction(text_editor::Action),
    /// Fecha a ementa sem adicionar.
    CancelSyllabus,
    /// Transforma as linhas da ementa em assuntos.
    SubmitSyllabus,
    /// Muda a anotação de um assunto.
    TopicNoteChanged(String, String),
    /// Põe um assunto ainda não visto nas revisões.
    MarkTopicSeen(String),
    /// Revisa só este assunto.
    ReviewTopic(EntityId),
    /// Tira o assunto do sumário e das revisões.
    RemoveTopic(String),
    /// Busca, nome, ordem e ligações de um assunto.
    Topic(TopicMessage),
    /// Remove uma matéria da lista (suporta `Desfazer`).
    RemoveSubject(EntityId),
    /// Restaura uma matéria recém-removida.
    RestoreSubject(Box<StudySubject>),
    /// Avalia uma revisão pendente e recalcula seu próximo intervalo.
    RateReview {
        /// Identificador da revisão avaliada.
        review_id: EntityId,
        /// Qualidade de recordação escolhida.
        rating: RecallRating,
    },
    /// Remove uma revisão espaçada.
    RemoveReview(EntityId),
    /// Atualiza o texto da frente do novo flashcard.
    NewFlashcardFrontChanged(String),
    /// Atualiza o texto do verso do novo flashcard.
    NewFlashcardBackChanged(String),
    /// Cria um flashcard para a matéria selecionada.
    CreateFlashcard,
    /// Seleciona um flashcard específico na fila.
    SelectFlashcard(EntityId),
    /// Vira o flashcard ativo para mostrar ou ocultar a resposta.
    FlipFlashcard,
    /// Avalia o flashcard ativo (`Errei` | `Difícil` | `Bom` | `Fácil`).
    RateActiveFlashcard(RecallRating),
    /// Remove um flashcard.
    RemoveFlashcard(EntityId),
    /// Seleciona um registro do caderno de erros.
    SelectErrorNote(EntityId),
    /// Atualiza o campo inline de criação rápida de erro.
    QuickErrorSummaryChanged(String),
    /// Cria um novo registro no caderno de erros.
    CreateErrorNote,
    /// Edita o enunciado ou contexto do erro selecionado.
    ErrorQuestionChanged(String),
    /// Edita o motivo da falha no erro selecionado.
    ErrorReasonChanged(String),
    /// Edita a correção ou regra de ouro no erro selecionado.
    ErrorCorrectionChanged(String),
    /// Remove o registro do caderno de erros.
    RemoveErrorNote(EntityId),
    /// Seleciona a modalidade para o registro rápido de sessão.
    QuickSessionModalityChanged(StudyModality),
    /// Seleciona a duração em minutos do registro rápido de sessão.
    QuickSessionDurationChanged(u16),
    /// Atualiza a quantidade total de questões resolvidas.
    QuickQuestionsTotalChanged(String),
    /// Atualiza a quantidade de questões acertadas.
    QuickQuestionsRightChanged(String),
    /// Salva a sessão rápida preenchida no formulário inline.
    LogQuickSession,
}

/// Onde entra o próximo assunto digitado no sumário.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PartChoice {
    /// Na parte do último assunto.
    #[default]
    Last,
    /// Numa parte já escolhida; vazio é sem parte.
    Existing(String),
    /// Numa parte nova, com o nome ainda em digitação.
    Naming(String),
}

/// Estado completo da fatia de Estudos.
#[derive(Debug, Clone)]
pub struct StudiesState {
    /// Matérias do ciclo de estudos ordenadas por `cycle_position`.
    pub subjects: Vec<StudySubject>,
    /// Revisões espaçadas acompanhadas.
    pub reviews: Vec<SpacedReview>,
    /// Flashcards de revisão ativa.
    pub flashcards: Vec<Flashcard>,
    /// Entradas do caderno de erros.
    pub error_notes: Vec<ErrorNote>,
    /// Histórico de sessões registradas para métricas e evolução diária.
    pub sessions: Vec<StudySessionRecord>,
    /// Aba visível na coluna direita.
    pub active_tab: StudiesTab,
    /// Matéria selecionada no painel esquerdo.
    pub selected_subject_id: Option<EntityId>,
    /// Flashcard atualmente aberto no palco de *Active Recall*.
    pub selected_flashcard_id: Option<EntityId>,
    /// Indica se o verso do flashcard ativo está revelado.
    pub flashcard_revealed: bool,
    /// Registro atualmente aberto no caderno de erros.
    pub selected_error_id: Option<EntityId>,
    /// Rascunho inline para criação de matéria.
    pub new_subject_name: String,
    /// Rascunho de frente para novo flashcard.
    pub new_flashcard_front: String,
    /// Rascunho de verso para novo flashcard.
    pub new_flashcard_back: String,
    /// Rascunho de 1 linha para novo erro.
    pub quick_error_summary: String,
    /// Modalidade selecionada no registro rápido.
    pub session_modality: StudyModality,
    /// Duração selecionada no registro rápido (`15`, `25` ou `50` min).
    pub session_minutes: u16,
    /// Rascunho de total de questões resolvidas.
    pub session_questions_total: String,
    /// Rascunho de questões corretas.
    pub session_questions_right: String,
    /// Matéria esperando a escolha da duração do foco.
    pub focus_request: Option<EntityId>,
    /// Linha do registro rápido.
    pub quick_entry: String,
    /// Registro detalhado aberto.
    pub details_open: bool,
    /// Revisão em andamento.
    pub review: Option<ReviewSession>,
    /// Matéria em edição.
    pub editing_subject_id: Option<EntityId>,
    /// Data da prova em digitação.
    pub exam_draft: String,
    /// Título da nova tarefa da matéria em edição.
    pub subject_task_draft: String,
    /// Meta semanal em horas; `0` é estudar sem meta.
    pub weekly_goal_hours: u8,
    /// Lista colada para criar cartões em lote.
    pub bulk_cards: text_editor::Content,
    /// Matéria filtrada no caderno de erros.
    pub error_filter: Option<EntityId>,
    /// Causa do erro em anotação.
    pub new_error_cause: Option<&'static str>,
    /// Correção do erro em anotação.
    pub new_error_correction: String,
    /// Período do desempenho.
    pub stats_range: StatsRange,
    /// Data do registro detalhado em digitação.
    pub session_date: String,
    /// Assunto do registro detalhado.
    pub session_topic: String,
    /// Assuntos gravados dos sumários.
    pub topics: Vec<StudyTopic>,
    /// Assunto marcado no sumário.
    pub selected_topic: Option<String>,
    /// Assunto sendo digitado no sumário.
    pub topic_draft: String,
    /// Parte que recebe o próximo assunto.
    pub part_choice: PartChoice,
    /// Página aberta no caderno.
    pub notebook: NotebookPlace,
    /// Ementa sendo colada; `None` é caixa fechada.
    pub syllabus_draft: Option<text_editor::Content>,
    /// Busca de assuntos em todas as matérias.
    pub topic_search: String,
    /// Assunto sendo renomeado.
    pub rename: Option<RenameDraft>,
    /// Cartão sendo escrito no marcador, `pergunta ; resposta`.
    pub card_draft: String,
    /// Assunto cuja escolha de cartões, erros e notas está aberta.
    pub linking: Option<String>,
    pub(super) dirty_topic_ids: BTreeSet<EntityId>,
    pub(super) deleted_topic_ids: BTreeSet<EntityId>,
    pub(super) deleted_session_ids: BTreeSet<EntityId>,
    pub(super) dirty_subject_ids: BTreeSet<EntityId>,
    deleted_subject_ids: BTreeSet<EntityId>,
    pub(super) dirty_review_ids: BTreeSet<EntityId>,
    deleted_review_ids: BTreeSet<EntityId>,
    pub(super) dirty_flashcard_ids: BTreeSet<EntityId>,
    deleted_flashcard_ids: BTreeSet<EntityId>,
    pub(super) dirty_error_ids: BTreeSet<EntityId>,
    deleted_error_ids: BTreeSet<EntityId>,
    pub(super) pending_sessions: Vec<StudySessionRecord>,
}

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
            active_tab: StudiesTab::CycleAndReviews,
            selected_subject_id: Some(ed_id),
            selected_flashcard_id: Some(fc_first),
            flashcard_revealed: false,
            selected_error_id: Some(err_first),
            new_subject_name: String::new(),
            new_flashcard_front: String::new(),
            new_flashcard_back: String::new(),
            quick_error_summary: String::new(),
            session_modality: StudyModality::Theory,
            session_minutes: 25,
            session_questions_total: String::new(),
            session_questions_right: String::new(),
            focus_request: None,
            quick_entry: String::new(),
            details_open: false,
            review: None,
            editing_subject_id: None,
            exam_draft: String::new(),
            subject_task_draft: String::new(),
            weekly_goal_hours: DEFAULT_WEEKLY_GOAL_HOURS,
            bulk_cards: text_editor::Content::new(),
            error_filter: None,
            new_error_cause: None,
            new_error_correction: String::new(),
            stats_range: StatsRange::default(),
            session_date: String::new(),
            session_topic: String::new(),
            topics,
            selected_topic: None,
            topic_draft: String::new(),
            part_choice: PartChoice::Last,
            notebook: NotebookPlace::Topic,
            syllabus_draft: None,
            topic_search: String::new(),
            rename: None,
            card_draft: String::new(),
            linking: None,
            dirty_topic_ids: BTreeSet::new(),
            deleted_topic_ids: BTreeSet::new(),
            deleted_session_ids: BTreeSet::new(),
            dirty_subject_ids: BTreeSet::new(),
            deleted_subject_ids: BTreeSet::new(),
            dirty_review_ids: BTreeSet::new(),
            deleted_review_ids: BTreeSet::new(),
            dirty_flashcard_ids: BTreeSet::new(),
            deleted_flashcard_ids: BTreeSet::new(),
            dirty_error_ids: BTreeSet::new(),
            deleted_error_ids: BTreeSet::new(),
            pending_sessions: Vec::new(),
        }
    }

    /// Recebe os assuntos gravados no banco.
    pub fn load_topics(&mut self, topics: Vec<StudyTopic>) {
        self.topics = topics;
    }

    /// Substitui os dados em memória pelos registros carregados do banco local sem sujar flags de envio.
    pub fn load_from_parts(
        &mut self,
        subjects: Vec<StudySubject>,
        reviews: Vec<SpacedReview>,
        flashcards: Vec<Flashcard>,
        error_notes: Vec<ErrorNote>,
        sessions: Vec<StudySessionRecord>,
    ) {
        self.subjects = subjects;
        self.reviews = reviews;
        self.flashcards = flashcards;
        self.error_notes = error_notes;
        self.sessions = sessions;
        self.selected_subject_id = current_cycle_subject(&self.subjects)
            .map(|s| s.id)
            .or_else(|| self.subjects.first().map(|s| s.id));
        self.selected_flashcard_id = self.flashcards.first().map(|f| f.id);
        self.flashcard_revealed = false;
        self.selected_error_id = self.error_notes.first().map(|e| e.id);
        self.review = None;
        self.selected_topic = None;
        self.clear_syllabus_drafts();
        self.editing_subject_id = None;
        self.error_filter = None;
        self.clear_dirty_flags();
    }

    /// Retira as pendências acumuladas para persistência incremental em lote.
    #[must_use]
    pub fn take_dirty(&mut self) -> StudiesDirtyBatch {
        StudiesDirtyBatch {
            dirty_subject_ids: std::mem::take(&mut self.dirty_subject_ids),
            deleted_subject_ids: std::mem::take(&mut self.deleted_subject_ids),
            dirty_review_ids: std::mem::take(&mut self.dirty_review_ids),
            deleted_review_ids: std::mem::take(&mut self.deleted_review_ids),
            dirty_flashcard_ids: std::mem::take(&mut self.dirty_flashcard_ids),
            deleted_flashcard_ids: std::mem::take(&mut self.deleted_flashcard_ids),
            dirty_error_ids: std::mem::take(&mut self.dirty_error_ids),
            deleted_error_ids: std::mem::take(&mut self.deleted_error_ids),
            pending_sessions: std::mem::take(&mut self.pending_sessions),
            deleted_session_ids: std::mem::take(&mut self.deleted_session_ids),
            dirty_topic_ids: std::mem::take(&mut self.dirty_topic_ids),
            deleted_topic_ids: std::mem::take(&mut self.deleted_topic_ids),
        }
    }

    fn clear_dirty_flags(&mut self) {
        self.dirty_subject_ids.clear();
        self.deleted_subject_ids.clear();
        self.dirty_review_ids.clear();
        self.deleted_review_ids.clear();
        self.dirty_flashcard_ids.clear();
        self.deleted_flashcard_ids.clear();
        self.dirty_error_ids.clear();
        self.deleted_error_ids.clear();
        self.dirty_topic_ids.clear();
        self.deleted_topic_ids.clear();
        self.pending_sessions.clear();
        self.deleted_session_ids.clear();
    }

    /// Matéria atualmente priorizada pelo ciclo contínuo ou pela seleção do usuário.
    #[must_use]
    pub fn active_subject(&self) -> Option<&StudySubject> {
        self.selected_subject_id
            .as_ref()
            .and_then(|id| self.subjects.iter().find(|s| &s.id == id))
            .or_else(|| current_cycle_subject(&self.subjects))
            .or_else(|| self.subjects.first())
    }

    /// Nome da matéria para exibição em badges a partir do identificador.
    #[must_use]
    pub fn subject_name(&self, subject_id: &EntityId) -> &str {
        self.subjects
            .iter()
            .find(|s| &s.id == subject_id)
            .map_or("Matéria", |s| s.name.as_str())
    }

    /// Quantidade de revisões e cartões com vencimento até `today`.
    #[must_use]
    pub fn pending_due_count(&self, today: NaiveDate) -> usize {
        self.due_queue(today).len()
    }

    /// Flashcard ativo no palco de revisão (prioriza o selecionado ou o próximo vencido).
    #[must_use]
    pub fn active_flashcard(&self, today: NaiveDate) -> Option<&Flashcard> {
        self.selected_flashcard_id
            .as_ref()
            .and_then(|id| self.flashcards.iter().find(|f| &f.id == id))
            .or_else(|| self.flashcards.iter().find(|f| f.due_date <= today))
            .or_else(|| self.flashcards.first())
    }

    /// Registro atualmente selecionado no caderno de erros.
    #[must_use]
    pub fn active_error_note(&self) -> Option<&ErrorNote> {
        self.selected_error_id
            .as_ref()
            .and_then(|id| self.error_notes.iter().find(|e| &e.id == id))
            .or_else(|| self.error_notes.first())
    }

    /// Aplica uma transição MVU pura no estado de Estudos.
    pub fn update(&mut self, message: StudiesMessage, now_utc: DateTime<Utc>) {
        let today = now_utc.date_naive();
        match message {
            StudiesMessage::SetTab(tab) => self.active_tab = tab,
            StudiesMessage::SelectSubject(id) => self.select_subject(id),
            StudiesMessage::StartSubjectFocus(id) => {
                self.selected_subject_id = Some(id);
                self.focus_request = Some(id);
            }
            StudiesMessage::ConfirmSubjectFocus(_) | StudiesMessage::CancelSubjectFocus => {
                self.focus_request = None;
            }
            StudiesMessage::NewSubjectNameChanged(text) => self.new_subject_name = text,
            StudiesMessage::CreateSubject => self.create_subject(),
            StudiesMessage::CycleSubjectColor(id) => self.cycle_subject_color(&id),
            StudiesMessage::AdvanceCycleTurn => self.advance_turn(),
            StudiesMessage::RemoveSubject(id) => self.remove_subject(&id),
            StudiesMessage::RestoreSubject(subject) => self.restore_subject(*subject),
            message @ (StudiesMessage::QuickEntryChanged(_)
            | StudiesMessage::SubmitQuickEntry
            | StudiesMessage::ToggleDetails
            | StudiesMessage::StartReview
            | StudiesMessage::RevealAnswer
            | StudiesMessage::RateCurrent(_)
            | StudiesMessage::DropCurrent
            | StudiesMessage::EndReview) => self.update_today(message, today),
            message @ (StudiesMessage::EditSubject(_)
            | StudiesMessage::SubjectNameEdited(_)
            | StudiesMessage::AdjustSubjectTarget(_)
            | StudiesMessage::SubjectExamEdited(_)
            | StudiesMessage::ToggleBookLink(_)
            | StudiesMessage::ToggleTaskLink(_)
            | StudiesMessage::SubjectTaskTitleChanged(_)
            | StudiesMessage::CreateSubjectTask
            | StudiesMessage::AdjustWeeklyGoal(_)) => self.update_subject(message, today),
            message @ (StudiesMessage::EditCardFront(..)
            | StudiesMessage::EditCardBack(..)
            | StudiesMessage::BulkCardsAction(_)
            | StudiesMessage::CreateBulkCards
            | StudiesMessage::SetErrorFilter(_)
            | StudiesMessage::PickNewCause(_)
            | StudiesMessage::NewErrorCorrectionChanged(_)
            | StudiesMessage::PickCause(_)
            | StudiesMessage::CardFromError(_)
            | StudiesMessage::SetStatsRange(_)
            | StudiesMessage::RemoveSession(_)) => self.update_library(message, now_utc),
            message @ (StudiesMessage::SelectTopic(..)
            | StudiesMessage::TopicDraftChanged(_)
            | StudiesMessage::SubmitTopicDraft
            | StudiesMessage::PickPart(_)
            | StudiesMessage::NewPart
            | StudiesMessage::PartDraftChanged(_)
            | StudiesMessage::OpenSyllabus
            | StudiesMessage::SyllabusAction(_)
            | StudiesMessage::CancelSyllabus
            | StudiesMessage::SubmitSyllabus
            | StudiesMessage::TopicNoteChanged(..)
            | StudiesMessage::MarkTopicSeen(_)
            | StudiesMessage::ReviewTopic(_)
            | StudiesMessage::RemoveTopic(_)) => self.update_syllabus(message, today),
            StudiesMessage::Topic(message) => self.update_topic(message, today),
            other => self.update_secondary(other, today, now_utc),
        }
    }

    fn update_secondary(
        &mut self,
        message: StudiesMessage,
        today: NaiveDate,
        now_utc: DateTime<Utc>,
    ) {
        match message {
            StudiesMessage::RateReview { review_id, rating } => {
                self.rate_review(&review_id, rating, today);
            }
            StudiesMessage::RemoveReview(id) => self.remove_review(&id),
            StudiesMessage::NewFlashcardFrontChanged(text) => self.new_flashcard_front = text,
            StudiesMessage::NewFlashcardBackChanged(text) => self.new_flashcard_back = text,
            StudiesMessage::CreateFlashcard => self.create_flashcard(today),
            StudiesMessage::SelectFlashcard(id) => {
                self.selected_flashcard_id = Some(id);
                self.flashcard_revealed = false;
            }
            StudiesMessage::FlipFlashcard => self.flashcard_revealed = !self.flashcard_revealed,
            StudiesMessage::RateActiveFlashcard(rating) => {
                self.rate_active_flashcard(rating, today);
            }
            StudiesMessage::RemoveFlashcard(id) => self.remove_flashcard(&id),
            StudiesMessage::SelectErrorNote(id) => self.selected_error_id = Some(id),
            StudiesMessage::QuickErrorSummaryChanged(text) => self.quick_error_summary = text,
            StudiesMessage::CreateErrorNote => self.create_error_note(now_utc),
            StudiesMessage::ErrorQuestionChanged(val) => self.rename_error(val),
            StudiesMessage::ErrorReasonChanged(val) => {
                if let Some(note) = self.shown_error() {
                    let cause = split_error_cause(&note.mistake_reason).0;
                    let (id, reason) = (note.id, join_error_cause(cause, &val));
                    self.set_reason(id, reason);
                }
            }
            StudiesMessage::ErrorCorrectionChanged(val) => {
                if let Some(id) = self.shown_error().map(|e| e.id)
                    && let Some(err) = self.error_notes.iter_mut().find(|e| e.id == id)
                {
                    err.correction_md = val;
                    self.dirty_error_ids.insert(id);
                }
            }
            StudiesMessage::RemoveErrorNote(id) => self.remove_error_note(&id),
            StudiesMessage::QuickSessionModalityChanged(m) => self.session_modality = m,
            StudiesMessage::QuickSessionDurationChanged(mins) => self.session_minutes = mins,
            StudiesMessage::QuickQuestionsTotalChanged(val) => self.session_questions_total = val,
            StudiesMessage::QuickQuestionsRightChanged(val) => self.session_questions_right = val,
            StudiesMessage::SessionDateChanged(val) => self.session_date = val,
            StudiesMessage::SessionTopicChanged(val) => self.session_topic = val,
            StudiesMessage::LogQuickSession => self.log_quick_session(today),
            StudiesMessage::SetTab(_)
            | StudiesMessage::SelectSubject(_)
            | StudiesMessage::NewSubjectNameChanged(_)
            | StudiesMessage::CreateSubject
            | StudiesMessage::CycleSubjectColor(_)
            | StudiesMessage::AdvanceCycleTurn
            | StudiesMessage::StartSubjectFocus(_)
            | StudiesMessage::ConfirmSubjectFocus(_)
            | StudiesMessage::CancelSubjectFocus
            | StudiesMessage::RemoveSubject(_)
            | StudiesMessage::RestoreSubject(_)
            | StudiesMessage::QuickEntryChanged(_)
            | StudiesMessage::SubmitQuickEntry
            | StudiesMessage::ToggleDetails
            | StudiesMessage::StartReview
            | StudiesMessage::RevealAnswer
            | StudiesMessage::RateCurrent(_)
            | StudiesMessage::DropCurrent
            | StudiesMessage::EndReview
            | StudiesMessage::EditCardFront(..)
            | StudiesMessage::EditCardBack(..)
            | StudiesMessage::BulkCardsAction(_)
            | StudiesMessage::CreateBulkCards
            | StudiesMessage::SetErrorFilter(_)
            | StudiesMessage::PickNewCause(_)
            | StudiesMessage::NewErrorCorrectionChanged(_)
            | StudiesMessage::PickCause(_)
            | StudiesMessage::CardFromError(_)
            | StudiesMessage::SetStatsRange(_)
            | StudiesMessage::RemoveSession(_)
            | StudiesMessage::EditSubject(_)
            | StudiesMessage::SubjectNameEdited(_)
            | StudiesMessage::AdjustSubjectTarget(_)
            | StudiesMessage::SubjectExamEdited(_)
            | StudiesMessage::ToggleBookLink(_)
            | StudiesMessage::ToggleTaskLink(_)
            | StudiesMessage::SubjectTaskTitleChanged(_)
            | StudiesMessage::CreateSubjectTask
            | StudiesMessage::AdjustWeeklyGoal(_)
            | StudiesMessage::SelectTopic(..)
            | StudiesMessage::TopicDraftChanged(_)
            | StudiesMessage::SubmitTopicDraft
            | StudiesMessage::PickPart(_)
            | StudiesMessage::NewPart
            | StudiesMessage::PartDraftChanged(_)
            | StudiesMessage::OpenSyllabus
            | StudiesMessage::SyllabusAction(_)
            | StudiesMessage::CancelSyllabus
            | StudiesMessage::SubmitSyllabus
            | StudiesMessage::TopicNoteChanged(..)
            | StudiesMessage::MarkTopicSeen(_)
            | StudiesMessage::ReviewTopic(_)
            | StudiesMessage::RemoveTopic(_)
            | StudiesMessage::Topic(_) => {}
        }
    }

    fn create_subject(&mut self) {
        let name = self.new_subject_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let next_pos = u32::try_from(self.subjects.len()).unwrap_or(u32::MAX);
        let id = EntityId::new_v7();
        let subject = StudySubject {
            id,
            name,
            color_index: self.subjects.len() % 7,
            cycle_position: next_pos,
            target_minutes: 90,
            completed_minutes: 0,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        };
        self.subjects.push(subject);
        self.selected_subject_id = Some(id);
        self.new_subject_name.clear();
        self.dirty_subject_ids.insert(id);
        self.deleted_subject_ids.remove(&id);
    }

    fn cycle_subject_color(&mut self, id: &EntityId) {
        if let Some(subject) = self.subjects.iter_mut().find(|s| &s.id == id) {
            subject.color_index = (subject.color_index + 1) % 7;
            self.dirty_subject_ids.insert(*id);
        }
    }

    fn advance_turn(&mut self) {
        let target_id = current_cycle_subject(&self.subjects).map(|s| s.id);
        if let Some(id) = target_id
            && advance_subject_turn(&mut self.subjects, &id)
        {
            for sub in &self.subjects {
                self.dirty_subject_ids.insert(sub.id);
            }
            self.selected_subject_id = current_cycle_subject(&self.subjects).map(|s| s.id);
        }
    }

    fn remove_subject(&mut self, id: &EntityId) {
        let before = self.subjects.len();
        self.subjects.retain(|s| &s.id != id);
        if self.subjects.len() < before {
            self.dirty_subject_ids.remove(id);
            self.deleted_subject_ids.insert(*id);
            if self.selected_subject_id.as_ref() == Some(id) {
                self.selected_subject_id = self.subjects.first().map(|s| s.id);
            }
        }
    }

    fn restore_subject(&mut self, subject: StudySubject) {
        let id = subject.id;
        self.deleted_subject_ids.remove(&id);
        self.dirty_subject_ids.insert(id);
        if !self.subjects.iter().any(|s| s.id == id) {
            self.subjects.push(subject);
            self.subjects.sort_by_key(|s| s.cycle_position);
        }
        self.selected_subject_id = Some(id);
    }

    /// Credita no ciclo um bloco vindo do Foco. A linha do banco é gravada pelo Foco,
    /// por isso a sessão entra só na memória.
    pub(crate) fn credit_focus_block(&mut self, block: &FocusSessionDraft) {
        let Some(subject_id) = block.subject_id else {
            return;
        };
        let minutes = u16::try_from(block.duration_minutes).unwrap_or(u16::MAX);
        if record_cycle_minutes(&mut self.subjects, &subject_id, minutes) {
            self.dirty_subject_ids.insert(subject_id);
        }
        self.sessions.push(StudySessionRecord {
            id: block.id,
            subject_id,
            modality: StudyModality::from_db_str(block.modality.as_str()),
            duration_minutes: minutes,
            questions_total: u16::try_from(block.questions_total).unwrap_or(u16::MAX),
            questions_right: u16::try_from(block.questions_right).unwrap_or(u16::MAX),
            session_date: block.ended_at.date_naive(),
            topic_id: None,
        });
    }

    /// Completa o bloco com o que a pessoa contou depois; a linha do banco é a do foco.
    pub(crate) fn describe_focus_block(&mut self, details: &FocusDetails) {
        let found = self.sessions.iter_mut().rev();
        if let Some(session) = found
            .take(50)
            .find(|session| session.id == details.session_id)
        {
            session.modality = StudyModality::from_db_str(details.modality.as_str());
            session.questions_total = u16::try_from(details.questions_total).unwrap_or(u16::MAX);
            session.questions_right = u16::try_from(details.questions_right).unwrap_or(u16::MAX);
        }
    }

    pub(super) fn record_minutes_and_session(
        &mut self,
        subject_id: &EntityId,
        modality: StudyModality,
        minutes: u16,
        questions_total: u16,
        questions_right: u16,
        today: NaiveDate,
    ) {
        if minutes == 0 && questions_total == 0 {
            return;
        }
        if record_cycle_minutes(&mut self.subjects, subject_id, minutes) {
            self.dirty_subject_ids.insert(*subject_id);
        }
        let session = StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: *subject_id,
            modality,
            duration_minutes: minutes,
            questions_total,
            questions_right: questions_right.min(questions_total),
            session_date: today,
            topic_id: None,
        };
        self.sessions.push(session.clone());
        self.pending_sessions.push(session);
    }

    pub(super) fn schedule_review(
        &mut self,
        subject_id: EntityId,
        topic_title: String,
        algorithm: ReviewAlgorithm,
        due_date: NaiveDate,
    ) {
        // O mesmo assunto não entra duas vezes na fila: só antecipa a data.
        let known = self
            .reviews
            .iter_mut()
            .find(|r| r.subject_id == subject_id && same_topic(&r.topic_title, &topic_title));
        if let Some(review) = known {
            if due_date < review.due_date {
                review.due_date = due_date;
                self.dirty_review_ids.insert(review.id);
            }
            return;
        }
        let id = EntityId::new_v7();
        self.reviews.insert(
            0,
            SpacedReview {
                id,
                subject_id,
                topic_title,
                algorithm,
                interval_days: 1,
                ease_factor: 2.5,
                stability: 1.0,
                difficulty: 5.0,
                due_date,
                completed_at: None,
            },
        );
        self.dirty_review_ids.insert(id);
        self.deleted_review_ids.remove(&id);
    }

    /// Mantém a revisão "Refazer" com o mesmo enunciado do erro.
    fn rename_error(&mut self, summary: String) {
        let Some(id) = self.shown_error().map(|e| e.id) else {
            return;
        };
        self.selected_error_id = Some(id);
        let Some(err) = self.error_notes.iter_mut().find(|e| e.id == id) else {
            return;
        };
        let old = redo_title(&err.question_summary);
        err.question_summary = summary;
        let (new, subject_id) = (redo_title(&err.question_summary), err.subject_id);
        self.dirty_error_ids.insert(id);
        let redo = self
            .reviews
            .iter_mut()
            .find(|r| r.subject_id == subject_id && r.topic_title == old);
        if let Some(review) = redo {
            review.topic_title = new;
            self.dirty_review_ids.insert(review.id);
        }
    }

    /// Reagenda o tópico. Avaliar não registra tempo: só o que a pessoa estudou conta.
    pub(super) fn rate_review(
        &mut self,
        review_id: &EntityId,
        rating: RecallRating,
        today: NaiveDate,
    ) {
        if let Some(review) = self.reviews.iter_mut().find(|r| &r.id == review_id) {
            review.apply_review(rating, today);
            self.dirty_review_ids.insert(*review_id);
            let (subject_id, title) = (review.subject_id, review.topic_title.clone());
            self.count_recall(subject_id, &title, rating);
        }
    }

    pub(super) fn remove_review(&mut self, review_id: &EntityId) {
        let before = self.reviews.len();
        self.reviews.retain(|r| &r.id != review_id);
        if self.reviews.len() < before {
            self.dirty_review_ids.remove(review_id);
            self.deleted_review_ids.insert(*review_id);
        }
    }

    pub(super) fn create_flashcard(&mut self, today: NaiveDate) {
        let front = self.new_flashcard_front.trim().to_string();
        let back = self.new_flashcard_back.trim().to_string();
        if front.is_empty() || back.is_empty() {
            return;
        }
        let Some(subject_id) = self.active_subject().map(|s| s.id) else {
            return;
        };
        let id = self.add_card(subject_id, front, back, today);
        self.selected_flashcard_id = Some(id);
        self.flashcard_revealed = false;
        self.new_flashcard_front.clear();
        self.new_flashcard_back.clear();
    }

    /// Cria um cartão para revisar hoje e devolve o identificador.
    pub(crate) fn add_card(
        &mut self,
        subject_id: EntityId,
        front: String,
        back: String,
        today: NaiveDate,
    ) -> EntityId {
        let id = EntityId::new_v7();
        self.flashcards.insert(
            0,
            Flashcard {
                id,
                subject_id,
                front_md: front,
                back_md: back,
                due_date: today,
                interval_days: 1,
                ease_factor: 2.5,
                reps: 0,
                lapses: 0,
                last_rating: None,
            },
        );
        self.dirty_flashcard_ids.insert(id);
        self.deleted_flashcard_ids.remove(&id);
        id
    }

    fn rate_active_flashcard(&mut self, rating: RecallRating, today: NaiveDate) {
        let Some(active_id) = self.active_flashcard(today).map(|f| f.id) else {
            return;
        };
        if let Some(card) = self.flashcards.iter_mut().find(|f| f.id == active_id) {
            card.apply_rating(rating, today);
            self.dirty_flashcard_ids.insert(active_id);
        }
        self.flashcard_revealed = false;
        let next = self
            .flashcards
            .iter()
            .find(|f| f.id != active_id && f.due_date <= today)
            .or_else(|| self.flashcards.iter().find(|f| f.id != active_id))
            .map(|f| f.id);
        if let Some(next_id) = next {
            self.selected_flashcard_id = Some(next_id);
        }
    }

    pub(super) fn remove_flashcard(&mut self, id: &EntityId) {
        let before = self.flashcards.len();
        self.flashcards.retain(|f| &f.id != id);
        if self.flashcards.len() < before {
            self.dirty_flashcard_ids.remove(id);
            self.deleted_flashcard_ids.insert(*id);
            if self.selected_flashcard_id.as_ref() == Some(id) {
                self.selected_flashcard_id = self.flashcards.first().map(|f| f.id);
                self.flashcard_revealed = false;
            }
        }
    }

    fn create_error_note(&mut self, now_utc: DateTime<Utc>) {
        let summary = self.quick_error_summary.trim().to_string();
        if summary.is_empty() {
            return;
        }
        let Some(subject_id) = self.active_subject().map(|s| s.id) else {
            return;
        };
        let id = EntityId::new_v7();
        self.error_notes.insert(
            0,
            ErrorNote {
                id,
                subject_id,
                question_summary: summary,
                mistake_reason: join_error_cause(self.new_error_cause.take(), ""),
                correction_md: std::mem::take(&mut self.new_error_correction)
                    .trim()
                    .to_string(),
                created_at: now_utc,
            },
        );
        self.selected_error_id = Some(id);
        let redo = redo_title(&self.error_notes[0].question_summary);
        self.quick_error_summary.clear();
        self.dirty_error_ids.insert(id);
        self.deleted_error_ids.remove(&id);
        if let Some(tomorrow) = now_utc.date_naive().succ_opt() {
            self.schedule_review(subject_id, redo, ReviewAlgorithm::Fixed, tomorrow);
        }
    }

    fn remove_error_note(&mut self, id: &EntityId) {
        let before = self.error_notes.len();
        self.error_notes.retain(|e| &e.id != id);
        if self.error_notes.len() < before {
            self.dirty_error_ids.remove(id);
            self.deleted_error_ids.insert(*id);
            if self.selected_error_id.as_ref() == Some(id) {
                self.selected_error_id = self.error_notes.first().map(|e| e.id);
            }
        }
    }

    fn log_quick_session(&mut self, today: NaiveDate) {
        let Some(subject_id) = self.active_subject().map(|s| s.id) else {
            return;
        };
        let day = past_day(&self.session_date, today).unwrap_or(today);
        let total = if self.session_modality == StudyModality::Questions {
            self.session_questions_total
                .trim()
                .parse::<u16>()
                .unwrap_or(0)
        } else {
            0
        };
        let right = if self.session_modality == StudyModality::Questions {
            self.session_questions_right
                .trim()
                .parse::<u16>()
                .unwrap_or(0)
                .min(total)
        } else {
            0
        };
        self.record_minutes_and_session(
            &subject_id,
            self.session_modality,
            self.session_minutes,
            total,
            right,
            day,
        );
        let topic = self.session_topic.trim().to_string();
        if self.session_minutes > 0 || total > 0 {
            self.tag_last_session(subject_id, &topic);
        }
        if let (false, Some(review_day)) = (topic.is_empty(), day.succ_opt()) {
            self.schedule_review(subject_id, topic, ReviewAlgorithm::Fsrs, review_day);
        }
        self.session_topic.clear();
        self.session_date.clear();
        self.session_questions_total.clear();
        self.session_questions_right.clear();
    }

    /// Badge exibida na barra lateral para revisões espaçadas pendentes.
    #[must_use]
    pub(crate) fn nav_badge(&self, today: NaiveDate) -> Option<String> {
        let due = self.pending_due_count(today);
        (due > 0).then(|| due.to_string())
    }

    /// Entradas pesquisáveis de matérias para a paleta `Ctrl+K`.
    #[must_use]
    pub(crate) fn search_entries(&self) -> Vec<PaletteCommand> {
        self.subjects
            .iter()
            .map(|subject| PaletteCommand {
                id: format!("subject:{}", subject.id),
                label: subject.name.clone(),
                hint: format!(
                    "Estudos · {}/{} min",
                    subject.completed_minutes, subject.target_minutes
                ),
                shortcut: None,
                icon: Icon::GraduationCap,
                action: PaletteAction::Navigate(AppRoute::Studies),
            })
            .chain(self.subjects.iter().flat_map(|subject| {
                let entries = self.syllabus_of(subject.id).into_iter();
                entries.map(move |entry| PaletteCommand {
                    id: format!("topic:{}:{}", subject.id, entry.title),
                    label: entry.title.clone(),
                    hint: format!("Assunto · {}", subject.name),
                    shortcut: None,
                    icon: Icon::GraduationCap,
                    action: PaletteAction::OpenTopic(subject.id, entry.title),
                })
            }))
            .collect()
    }
}

/// Resumo da matéria atual no ciclo contínuo exposto pela API interna de `studies`.
pub(crate) struct StudyTurnSummary<'a> {
    pub(crate) subject_id: EntityId,
    pub(crate) name: &'a str,
    pub(crate) color_index: usize,
    pub(crate) completed_minutes: u16,
    pub(crate) target_minutes: u16,
    pub(crate) due_reviews: usize,
}

impl StudiesState {
    /// Retorna o resumo da matéria da vez e revisões pendentes para a Home.
    #[must_use]
    pub(crate) fn active_cycle_summary(&self, today: NaiveDate) -> Option<StudyTurnSummary<'_>> {
        let subj = current_cycle_subject(&self.subjects)?;
        let due_reviews = self.reviews.iter().filter(|r| r.due_date <= today).count();
        Some(StudyTurnSummary {
            subject_id: subj.id,
            name: subj.name.as_str(),
            color_index: subj.color_index,
            completed_minutes: subj.completed_minutes,
            target_minutes: subj.target_minutes,
            due_reviews,
        })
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
