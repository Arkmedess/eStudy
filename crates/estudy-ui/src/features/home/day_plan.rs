//! Linha do tempo do `Seu dia`: compromissos e trechos livres em ordem.

use chrono::{DateTime, Local, Timelike, Utc};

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
    /// Marcador do horário atual.
    Now {
        /// Minuto atual.
        minute: u16,
    },
}

/// Monta a linha entre `from` e `to`; `busy` são pares `(início, fim)`.
pub(crate) fn timeline(busy: &[(u16, u16)], from: u16, to: u16, now: u16) -> Vec<Segment> {
    let mut order: Vec<usize> = (0..busy.len()).collect();
    order.sort_by_key(|&index| busy[index]);
    let mut line = Vec::new();
    let mut cursor = from;
    for index in order {
        let (start, end) = busy[index];
        push_free(&mut line, cursor, start.min(to), now);
        line.push(Segment::Busy { index });
        cursor = cursor.max(end);
    }
    push_free(&mut line, cursor, to, now);
    line
}

/// Corta a janela livre nas horas cheias e no minuto atual.
fn push_free(line: &mut Vec<Segment>, from: u16, window_end: u16, now: u16) {
    let mut start = from;
    while start < window_end {
        if start == now {
            line.push(Segment::Now { minute: now });
        }
        let mut end = ((start / 60 + 1) * 60).min(window_end);
        if start < now && now < end {
            end = now;
        }
        line.push(Segment::Free {
            start,
            end,
            window_end,
        });
        start = end;
    }
}

/// Minuto do relógio de parede: os compromissos são digitados em horário local.
pub(crate) fn wall_minute(now: DateTime<Utc>) -> u16 {
    let local = now.with_timezone(&Local);
    u16::try_from(local.hour() * 60 + local.minute()).unwrap_or(0)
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
    use super::Segment::{Busy, Free, Now};
    use super::*;

    const fn free(start: u16, end: u16, window_end: u16) -> Segment {
        Free {
            start,
            end,
            window_end,
        }
    }

    #[test]
    fn splits_free_time_by_hour_and_marks_the_current_minute() {
        assert_eq!(
            timeline(&[(600, 660)], 540, 780, 690),
            [
                free(540, 600, 600),
                Busy { index: 0 },
                free(660, 690, 780),
                Now { minute: 690 },
                free(690, 720, 780),
                free(720, 780, 780),
            ]
        );
    }

    #[test]
    fn keeps_every_commitment_in_order_even_when_they_overlap() {
        assert_eq!(
            timeline(&[(630, 690), (600, 660)], 600, 690, 0),
            [Busy { index: 1 }, Busy { index: 0 }]
        );
    }
}
