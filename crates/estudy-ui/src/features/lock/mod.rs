//! Senha do app: tela de bloqueio e as janelas que pedem ou trocam a senha.

mod state;
mod view;

pub use state::{LockAnswer, LockField, LockMessage, LockPrompt, LockRequest, LockState, Secret};
pub(crate) use view::{view_lock_dialog, view_lock_screen};
