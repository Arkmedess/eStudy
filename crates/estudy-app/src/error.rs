//! Erros dos casos de uso e limites dos textos recebidos.

use estudy_domain::EntityId;
use estudy_storage::StorageError;

const MAX_TITLE: usize = 200;
const MAX_BODY: usize = 20_000;

/// Por que um pedido não foi atendido.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// O pedido veio incompleto ou fora dos limites.
    #[error("{0}")]
    Invalid(String),
    /// O item citado não existe.
    #[error("{0}")]
    NotFound(String),
    /// O banco recusou.
    #[error("o banco do eStudy não respondeu: {0}")]
    Storage(#[from] StorageError),
}

/// Título de uma linha, sem espaços nas pontas.
pub(crate) fn title(raw: &str, what: &str) -> Result<String, AppError> {
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        return Err(AppError::Invalid(format!("{what}: não pode ficar vazio")));
    }
    within(clean, what, MAX_TITLE)
}

/// Texto longo, que pode ficar vazio.
pub(crate) fn body(raw: &str, what: &str) -> Result<String, AppError> {
    within(raw.trim().to_string(), what, MAX_BODY)
}

fn within(text: String, what: &str, max: usize) -> Result<String, AppError> {
    if text.chars().count() > max {
        return Err(AppError::Invalid(format!(
            "{what}: passa de {max} caracteres"
        )));
    }
    Ok(text)
}

/// Item pedido que o banco não tem.
pub(crate) fn missing(what: &str) -> AppError {
    AppError::NotFound(what.to_string())
}

/// Identificador recebido em texto.
pub(crate) fn id(raw: &str) -> Result<EntityId, AppError> {
    EntityId::parse(raw).map_err(|err| AppError::Invalid(err.to_string()))
}
