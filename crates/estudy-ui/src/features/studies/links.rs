//! O que os Estudos sabem dos livros e das tarefas, montado pelo aplicativo.

use estudy_domain::{Citation, EntityId};

/// Livro ou tarefa que pode pertencer a uma matéria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkItem {
    /// Identificador no módulo de origem.
    pub id: EntityId,
    /// Título.
    pub title: String,
    /// Tarefa concluída ou livro terminado.
    pub done: bool,
}

/// Fotografia dos outros módulos usada na tela de Estudos.
#[derive(Debug, Clone, Default)]
pub struct StudyLinks {
    /// Livros da Estante.
    pub books: Vec<LinkItem>,
    /// Tarefas.
    pub tasks: Vec<LinkItem>,
    /// Notas do Segundo Cérebro.
    pub notes: Vec<NoteLink>,
}

/// Nota do Segundo Cérebro vista pelos Estudos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteLink {
    /// Identificador da nota.
    pub id: EntityId,
    /// Título.
    pub title: String,
    /// Tipo da anotação, já no rótulo da tela.
    pub kind: &'static str,
    /// É a página de um dia, e não uma anotação de assunto.
    pub day: bool,
    /// Nomes citados como `[[nome]]`.
    pub cites: Vec<Citation>,
}
