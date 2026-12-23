//! Linha do tempo do `Seu dia`: compromissos e trechos livres em ordem.

use chrono::{DateTime, Timelike, Utc};

/// Pedaço da linha do tempo; minutos contados desde a meia-noite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Segment {
    /// Trecho sem compromisso, nunca atravessando uma hora cheia.
    Free {
        /// Início do trecho.
        start: u16,
        /// Fim do trecho.
        end: u16,
        /// Fim de toda a janela livre em que o trecho está.
        window_end: u16,
    },
    /// Compromisso, pelo índice na lista recebida.
    Busy {
        /// Posição em `busy`.
        index: usize,
    },
}

/// Monta a linha entre `from` e `to`; `busy` são pares `(início, fim)`.
pub(crate) fn timeline(busy: &[(u16, u16)], from: u16, to: u16) -> Vec<Segment> {
    let mut order: Vec<usize> = (0..busy.len()).collect();
    order.sort_by_key(|&index| busy[index]);
    let mut line = Vec::new();
    let mut cursor = from;
    for index in order {
        let (start, end) = busy[index];
        push_free(&mut line, cursor, start.min(to));
        line.push(Segment::Busy { index });
        cursor = cursor.max(end);
    }
    push_free(&mut line, cursor, to);
    line
}

/// Corta a janela livre nas horas cheias.
fn push_free(line: &mut Vec<Segment>, from: u16, window_end: u16) {
    let mut start = from;
    while start < window_end {
        let end = ((start / 60 + 1) * 60).min(window_end);
        line.push(Segment::Free {
            start,
            end,
            window_end,
        });
        start = end;
    }
}

/// Minuto do dia no horário de parede entregue pelo relógio do app.
pub(crate) fn wall_minute(now: DateTime<Utc>) -> u16 {
    u16::try_from(now.hour() * 60 + now.minute()).unwrap_or(0)
}

/// Nome do período em que um minuto cai.
pub(crate) const fn period_of(minute: u16) -> &'static str {
    if minute < 12 * 60 {
        "Manhã"
    } else if minute < 18 * 60 {
        "Tarde"
    } else {
        "Noite"
    }
}

#[cfg(test)]
mod tests {
    use super::Segment::{Busy, Free};
    use super::*;

    const fn free(start: u16, end: u16, window_end: u16) -> Segment {
        Free {
            start,
            end,
            window_end,
        }
    }

    #[test]
    fn splits_free_time_by_hour() {
        assert_eq!(
            timeline(&[(600, 660)], 540, 780),
            [
                free(540, 600, 600),
                Busy { index: 0 },
                free(660, 720, 780),
                free(720, 780, 780),
            ]
        );
    }

    #[test]
    fn keeps_every_commitment_in_order_even_when_they_overlap() {
        assert_eq!(
            timeline(&[(630, 690), (600, 660)], 600, 690),
            [Busy { index: 1 }, Busy { index: 0 }]
        );
    }
}
