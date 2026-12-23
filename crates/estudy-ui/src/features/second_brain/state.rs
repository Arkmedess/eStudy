//! Estado e transições do Segundo Cérebro.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{EntityId, KnowledgeNote, NoteKind, toggle_note_task};
use estudy_ui_kit::Icon;
use iced::widget::text_editor;
use std::collections::BTreeSet;

use super::editing::{self, NoteMark};
use crate::command_palette::{PaletteAction, PaletteCommand};

/// Aba ativa do painel lateral de edição/leitura de nota.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrainEditorTab {
    /// Modo de escrita Markdown.
    Write,
    /// Modo de visualização limpa.
    Preview,
}

/// Mensagens da fatia Segundo Cérebro.
#[derive(Debug, Clone)]
pub enum SecondBrainMessage {
    /// Seleciona uma nota para visualização/edição.
    SelectNote(EntityId),
    /// Cria uma nova nota em branco pronta para escrita.
    CreateNote,
    /// Captura uma nota rápida apenas pelo título sem abrir editor modal.
    QuickCaptureNote(String),
    /// Fecha o popup rápido de leitura/edição de nota.
    CloseNoteModal,
    /// Alterna aba `Escrever | Visualizar` no modal.
    SetEditorTab(BrainEditorTab),
    /// Atualiza o título da nota selecionada.
    TitleChanged(String),
    /// Atualiza o corpo Markdown da nota selecionada por string direta.
    BodyChanged(String),
    /// Processa ação multi-linha (`Enter`, digitação, seleção, colar) no `text_editor` da nota.
    BodyEditorAction(text_editor::Action),
    /// Altera o tipo (`Nota / Ideia / Referência / Link`) da nota selecionada.
    KindChanged(NoteKind),
    /// Alterna fixação no topo da grade.
    TogglePin(EntityId),
    /// Atualiza texto do campo de nova tag.
    NewTagInputChanged(String),
    /// Adiciona tag à nota selecionada.
    AddTag,
    /// Remove uma tag da nota selecionada.
    RemoveTag(String),
    /// Atualiza a URL de referência quando a nota é do tipo `Link`.
    SourceUrlChanged(String),
    /// Remove a nota selecionada.
    DeleteNote(EntityId),
    /// Restaura uma nota recém-excluída (Desfazer).
    RestoreNote(KnowledgeNote),
    /// Abre a página citada como `[[nome]]`; quem sabe onde ela mora é o aplicativo.
    OpenLink(String),
    /// Marca ou desmarca a tarefa desta linha da nota.
    ToggleTask(usize),
    /// Insere uma marca no cursor.
    Mark(NoteMark),
    /// Fecha a ligação que está sendo digitada com este nome.
    CompleteLink(String),
}

/// Estado completo do Segundo Cérebro.
#[derive(Debug)]
pub struct SecondBrainState {
    /// Notas armazenadas.
    pub notes: Vec<KnowledgeNote>,
    /// Nota atualmente selecionada.
    pub selected_note_id: Option<EntityId>,
    /// Indica se o modal amplo de leitura/edição está aberto.
    pub note_modal_open: bool,
    /// Buffer multi-linha real (`text_editor::Content`) sincronizado com a nota aberta.
    pub body_editor: text_editor::Content,
    /// Aba ativa do editor.
    pub editor_tab: BrainEditorTab,
    /// Campo temporário de nova tag.
    pub new_tag_input: String,
    dirty_note_ids: BTreeSet<EntityId>,
    deleted_note_ids: BTreeSet<EntityId>,
}

impl Clone for SecondBrainState {
    fn clone(&self) -> Self {
        Self {
            notes: self.notes.clone(),
            selected_note_id: self.selected_note_id,
            note_modal_open: self.note_modal_open,
            body_editor: text_editor::Content::with_text(&self.body_editor.text()),
            editor_tab: self.editor_tab,
            new_tag_input: self.new_tag_input.clone(),
            dirty_note_ids: self.dirty_note_ids.clone(),
            deleted_note_ids: self.deleted_note_ids.clone(),
        }
    }
}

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
            note_modal_open: false,
            body_editor,
            editor_tab: BrainEditorTab::Write,
            new_tag_input: String::new(),
            dirty_note_ids: BTreeSet::new(),
            deleted_note_ids: BTreeSet::new(),
        }
    }

    /// Consome e retorna os conjuntos de notas alteradas e removidas para persistência seletiva.
    pub fn take_dirty(&mut self) -> (Vec<EntityId>, Vec<EntityId>) {
        let dirty = self.dirty_note_ids.iter().copied().collect();
        let deleted = self.deleted_note_ids.iter().copied().collect();
        self.dirty_note_ids.clear();
        self.deleted_note_ids.clear();
        (dirty, deleted)
    }

    /// Retorna a nota selecionada atualmente para o painel de edição/leitura.
    #[must_use]
    pub fn selected_note(&self) -> Option<&KnowledgeNote> {
        let id = self.selected_note_id.as_ref()?;
        self.notes.iter().find(|n| &n.id == id)
    }

    /// Substitui as notas carregadas (ex.: `SQLite` no boot), seleciona a primeira e sincroniza o editor.
    pub fn load_notes(&mut self, notes: Vec<KnowledgeNote>) {
        self.notes = notes;
        self.selected_note_id = self.notes.first().map(|n| n.id);
        self.new_tag_input.clear();
        self.sync_body_editor_to_selection();
    }

    fn sync_body_editor_to_selection(&mut self) {
        let body = self.selected_note().map_or("", |n| n.body_md.as_str());
        self.body_editor = text_editor::Content::with_text(body);
    }

    /// Processa uma mensagem MVU atualizando o estado do Segundo Cérebro.
    pub fn update(&mut self, message: SecondBrainMessage, now_utc: DateTime<Utc>) {
        match message {
            SecondBrainMessage::SelectNote(id) => {
                if let Some(note) = self.notes.iter().find(|n| n.id == id) {
                    self.body_editor = text_editor::Content::with_text(&note.body_md);
                }
                self.selected_note_id = Some(id);
                self.note_modal_open = false;
                self.new_tag_input.clear();
                self.editor_tab = self.resting_tab();
            }
            SecondBrainMessage::CreateNote => self.create_new_note(now_utc),
            SecondBrainMessage::QuickCaptureNote(raw_title) => {
                self.quick_capture_note(&raw_title, now_utc);
            }
            SecondBrainMessage::CloseNoteModal => {
                self.note_modal_open = false;
            }
            SecondBrainMessage::BodyEditorAction(action) => {
                self.body_editor.perform(action);
                self.save_editor(now_utc);
            }
            SecondBrainMessage::Mark(mark) => {
                editing::insert_mark(&mut self.body_editor, mark);
                self.save_editor(now_utc);
            }
            SecondBrainMessage::CompleteLink(name) => {
                editing::complete_link(&mut self.body_editor, &name);
                self.save_editor(now_utc);
            }
            SecondBrainMessage::ToggleTask(line) => {
                self.mutate_selected_note(now_utc, |note| {
                    note.body_md = toggle_note_task(&note.body_md, line);
                });
                self.sync_body_editor_to_selection();
            }
            SecondBrainMessage::OpenLink(_) => {}
            SecondBrainMessage::SetEditorTab(tab) => self.editor_tab = tab,
            SecondBrainMessage::TitleChanged(title) => {
                self.mutate_selected_note(now_utc, |note| note.title = title);
            }
            SecondBrainMessage::BodyChanged(body) => {
                self.body_editor = text_editor::Content::with_text(&body);
                self.mutate_selected_note(now_utc, |note| note.body_md = body);
            }
            SecondBrainMessage::KindChanged(kind) => {
                self.mutate_selected_note(now_utc, |note| note.kind = kind);
            }
            SecondBrainMessage::TogglePin(id) => {
                if let Some(note) = self.notes.iter_mut().find(|n| n.id == id) {
                    note.pinned = !note.pinned;
                    note.updated_at = now_utc;
                    self.dirty_note_ids.insert(id);
                }
            }
            SecondBrainMessage::NewTagInputChanged(val) => self.new_tag_input = val,
            SecondBrainMessage::AddTag => self.add_tag_to_selected(now_utc),
            SecondBrainMessage::RemoveTag(tag) => {
                self.mutate_selected_note(now_utc, |note| {
                    note.tags
                        .retain(|existing| !existing.eq_ignore_ascii_case(&tag));
                });
            }
            SecondBrainMessage::SourceUrlChanged(raw) => {
                self.mutate_selected_note(now_utc, |note| {
                    let trimmed = raw.trim();
                    note.source_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
                });
            }
            SecondBrainMessage::DeleteNote(id) => {
                self.notes.retain(|n| n.id != id);
                self.dirty_note_ids.remove(&id);
                self.deleted_note_ids.insert(id);
                if self.selected_note_id.as_ref() == Some(&id) {
                    self.note_modal_open = false;
                    self.selected_note_id = self.notes.first().map(|n| n.id);
                    self.sync_body_editor_to_selection();
                }
            }
            SecondBrainMessage::RestoreNote(mut note) => {
                let id = note.id;
                note.updated_at = now_utc;
                self.deleted_note_ids.remove(&id);
                if !self.notes.iter().any(|n| n.id == id) {
                    self.notes.insert(0, note);
                }
                self.selected_note_id = Some(id);
                self.sync_body_editor_to_selection();
                self.dirty_note_ids.insert(id);
            }
        }
    }

    fn save_editor(&mut self, now_utc: DateTime<Utc>) {
        let updated = self.body_editor.text().trim_end_matches('\n').to_string();
        self.mutate_selected_note(now_utc, |note| note.body_md = updated);
    }

    /// Nota com texto abre para ler; em branco, pronta para escrever.
    fn resting_tab(&self) -> BrainEditorTab {
        let blank = self
            .selected_note()
            .is_none_or(|note| note.body_md.trim().is_empty());
        if blank {
            BrainEditorTab::Write
        } else {
            BrainEditorTab::Preview
        }
    }

    /// O que já foi digitado de uma ligação ainda aberta.
    #[must_use]
    pub(crate) fn typed_link(&self) -> Option<String> {
        if self.editor_tab == BrainEditorTab::Preview {
            return None;
        }
        editing::typed_link(&self.body_editor)
    }

    fn create_new_note(&mut self, now_utc: DateTime<Utc>) {
        let id = EntityId::new_v7();
        self.notes.insert(
            0,
            KnowledgeNote {
                id,
                title: "Nova nota".to_string(),
                kind: NoteKind::Note,
                body_md: String::new(),
                source_url: None,
                tags: Vec::new(),
                pinned: false,
                day: None,
                created_at: now_utc,
                updated_at: now_utc,
            },
        );
        self.dirty_note_ids.insert(id);
        self.selected_note_id = Some(id);
        self.body_editor = text_editor::Content::new();
        self.note_modal_open = false;
        self.editor_tab = BrainEditorTab::Write;
    }

    /// Abre a página do dia; sem uma, prepara a folha em branco, que só é gravada ao escrever.
    pub(crate) fn open_day(&mut self, day: NaiveDate, title: String, now_utc: DateTime<Utc>) {
        self.drop_blank_days(Some(day));
        let known = self.notes.iter().find(|note| note.day == Some(day));
        let id = known.map_or_else(EntityId::new_v7, |note| note.id);
        if known.is_none() {
            self.notes.push(KnowledgeNote {
                id,
                title,
                kind: NoteKind::Note,
                body_md: String::new(),
                source_url: None,
                tags: Vec::new(),
                pinned: false,
                day: Some(day),
                created_at: now_utc,
                updated_at: now_utc,
            });
        }
        self.update(SecondBrainMessage::SelectNote(id), now_utc);
    }

    /// Acrescenta um trecho ao fim da página do dia, criando a página se preciso.
    pub(crate) fn append_to_day(
        &mut self,
        day: NaiveDate,
        title: String,
        text: &str,
        now_utc: DateTime<Utc>,
    ) {
        let selected = self.selected_note_id;
        if !self.notes.iter().any(|note| note.day == Some(day)) {
            self.open_day(day, title, now_utc);
            self.selected_note_id = selected;
        }
        let Some(note) = self.notes.iter_mut().find(|note| note.day == Some(day)) else {
            return;
        };
        note.body_md = match note.body_md.trim_end() {
            "" => text.to_string(),
            body => format!("{body}\n\n{text}"),
        };
        note.updated_at = now_utc;
        self.dirty_note_ids.insert(note.id);
        self.sync_body_editor_to_selection();
    }

    /// Página de dia sem texto não fica guardada.
    pub(crate) fn drop_blank_days(&mut self, keep: Option<NaiveDate>) {
        let blank = |note: &KnowledgeNote| {
            note.day.is_some() && note.day != keep && note.body_md.trim().is_empty()
        };
        let gone: Vec<EntityId> = self
            .notes
            .iter()
            .filter(|note| blank(note))
            .map(|note| note.id)
            .collect();
        for id in gone {
            self.update(SecondBrainMessage::DeleteNote(id), DateTime::default());
        }
    }

    fn quick_capture_note(&mut self, raw_title: &str, now_utc: DateTime<Utc>) {
        let title = raw_title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let id = EntityId::new_v7();
        self.notes.insert(
            0,
            KnowledgeNote {
                id,
                title,
                kind: NoteKind::Note,
                body_md: String::new(),
                source_url: None,
                tags: Vec::new(),
                pinned: false,
                day: None,
                created_at: now_utc,
                updated_at: now_utc,
            },
        );
        self.dirty_note_ids.insert(id);
        if self.selected_note_id.is_none() {
            self.selected_note_id = Some(id);
            self.body_editor = text_editor::Content::new();
        }
        self.note_modal_open = false;
    }

    /// Guarda um trecho vindo de outro módulo como nota pronta.
    pub(crate) fn capture_excerpt(&mut self, title: &str, body: String, now_utc: DateTime<Utc>) {
        self.quick_capture_note(title, now_utc);
        if let Some(note) = self.notes.first_mut() {
            note.body_md = body;
            note.kind = NoteKind::Reference;
        }
    }

    fn mutate_selected_note(
        &mut self,
        now_utc: DateTime<Utc>,
        apply: impl FnOnce(&mut KnowledgeNote),
    ) {
        if let Some(id) = self.selected_note_id
            && let Some(note) = self.notes.iter_mut().find(|n| n.id == id)
        {
            apply(note);
            note.updated_at = now_utc;
            self.dirty_note_ids.insert(id);
        }
    }

    fn add_tag_to_selected(&mut self, now_utc: DateTime<Utc>) {
        let clean = self
            .new_tag_input
            .trim()
            .trim_start_matches('#')
            .to_string();
        if clean.is_empty() {
            return;
        }
        if let Some(id) = self.selected_note_id
            && let Some(note) = self.notes.iter_mut().find(|n| n.id == id)
            && !note.tags.iter().any(|t| t.eq_ignore_ascii_case(&clean))
        {
            note.tags.push(clean);
            note.updated_at = now_utc;
            self.dirty_note_ids.insert(id);
        }
        self.new_tag_input.clear();
    }

    /// Entradas pesquisáveis de notas para a paleta `Ctrl+K`.
    #[must_use]
    pub(crate) fn search_entries(&self) -> Vec<PaletteCommand> {
        self.notes
            .iter()
            .map(|note| PaletteCommand {
                id: format!("note:{}", note.id),
                label: note.title.clone(),
                hint: if note.day.is_some() {
                    "Página do dia".to_string()
                } else {
                    format!("Segundo cérebro · {}", note.kind.label())
                },
                shortcut: None,
                icon: Icon::Brain,
                action: PaletteAction::OpenNote(note.id),
            })
            .collect()
    }
}
