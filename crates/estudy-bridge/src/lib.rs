//! Ponte entre os casos de uso do `estudy-app` e o app de celular.
//!
//! Só converte tipos: regra de negócio mora no `estudy-app` ou no domínio. A API que o Dart vê
//! está em [`api`]; `frb_generated` é escrito por `scripts/phone_bridge.sh` e não se edita.

pub mod api;
mod journal;

#[allow(
    unsafe_code,
    missing_docs,
    rust_2018_idioms,
    unused,
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic
)]
mod frb_generated;
