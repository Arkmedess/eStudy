//! Porta de relógio para determinismo em testes e suporte a relógio virtual.
//!
//! O app trabalha em horário de parede: o "14:00" de um compromisso é o que o relógio do
//! usuário mostra. Os instantes usam o tipo `DateTime<Utc>` sem conversão de fuso.

use chrono::{DateTime, Duration, Local, TimeZone, Utc};
use std::sync::{Arc, Mutex};

/// Contrato para obtenção do horário atual sem acoplar o domínio ao relógio do SO.
pub trait ClockPort: Send + Sync {
    /// Retorna a data e a hora de parede atuais.
    fn now(&self) -> DateTime<Utc>;
}

/// Data e hora locais de um instante, sem deslocamento de fuso.
fn wall_time<Tz: TimeZone>(instant: &DateTime<Tz>) -> DateTime<Utc> {
    instant.naive_local().and_utc()
}

/// Implementação padrão que delega ao relógio real do sistema operacional.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl ClockPort for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        wall_time(&Local::now())
    }
}

/// Relógio controlável em memória para testes unitários, modo Admin e QA E2E.
#[derive(Debug, Clone)]
pub struct FixedClock {
    now: Arc<Mutex<DateTime<Utc>>>,
}

impl FixedClock {
    /// Cria um relógio fixado no instante UTC informado.
    #[must_use]
    pub fn new(initial: DateTime<Utc>) -> Self {
        Self {
            now: Arc::new(Mutex::new(initial)),
        }
    }

    /// Avança o relógio virtual pela duração informada.
    pub fn advance(&self, delta: Duration) {
        if let Ok(mut guard) = self.now.lock() {
            *guard += delta;
        }
    }
}

impl ClockPort for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.now.lock().map_or(DateTime::UNIX_EPOCH, |guard| *guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_time_keeps_the_local_day_and_hour() {
        // 00:30 UTC do dia 23 ainda é 21:30 do dia 22 em UTC-3.
        let wall = DateTime::parse_from_rfc3339("2026-12-22T21:30:00-03:00")
            .map(|local| wall_time(&local).to_rfc3339());
        assert_eq!(wall, Ok("2026-12-22T21:30:00+00:00".to_string()));
    }
}
