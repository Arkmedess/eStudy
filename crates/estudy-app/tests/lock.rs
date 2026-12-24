//! Senha do app: só o resumo é guardado.

#![allow(clippy::unwrap_used)]

use chrono::Utc;
use estudy_app::{AppError, PasswordLock};

#[test]
fn the_password_is_checked_and_never_written_as_typed() {
    let mut conn = estudy_storage::open_in_memory().unwrap();
    estudy_storage::apply_migrations(&mut conn, None, Utc::now()).unwrap();
    assert!(!PasswordLock::is_set(&conn).unwrap());
    assert!(!PasswordLock::check(&conn, "").unwrap());
    let short = PasswordLock::set(&conn, "abc", Utc::now());
    assert!(matches!(short, Err(AppError::Invalid(_))));

    PasswordLock::set(&conn, "maçã verde", Utc::now()).unwrap();
    assert!(PasswordLock::check(&conn, "maçã verde").unwrap());
    assert!(!PasswordLock::check(&conn, "maçã").unwrap());
    let digest = PasswordLock::digest(&conn).unwrap().unwrap();
    assert!(digest.starts_with("$argon2id$") && !digest.contains("verde"));

    PasswordLock::keep(&conn, None, Utc::now()).unwrap();
    assert!(!PasswordLock::is_set(&conn).unwrap());
}
