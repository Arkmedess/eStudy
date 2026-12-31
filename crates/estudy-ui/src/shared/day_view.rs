//! Onde a régua do `Seu dia` começa.

/// Trecho do dia mostrado ao entrar na Início.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DayView {
    /// Uma hora antes de agora.
    #[default]
    Now,
    /// O compromisso em andamento ou o próximo; sem nenhum, como em [`Self::Now`].
    NextEvent,
    /// O começo do dia.
    Start,
}

/// As horas do `Seu dia` que já passaram.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EarlierHours {
    #[default]
    Folded,
    Shown,
}

impl EarlierHours {
    pub(crate) fn toggled(self) -> Self {
        match self {
            Self::Folded => Self::Shown,
            Self::Shown => Self::Folded,
        }
    }
}

impl DayView {
    /// Minuto em que a régua `from..to` começa, dados os compromissos `(início, fim)`. É sempre
    /// uma hora cheia, e ao menos uma hora do dia continua à mostra.
    #[must_use]
    pub(crate) fn opens_at(self, busy: &[(u16, u16)], now: u16, (from, to): (u16, u16)) -> u16 {
        let recent = now.saturating_sub(60);
        let wanted = match self {
            Self::Start => from,
            Self::Now => recent,
            Self::NextEvent => {
                let ahead = busy.iter().filter(|(_, end)| *end > now);
                ahead.map(|(start, _)| *start).min().unwrap_or(recent)
            }
        };
        (wanted / 60 * 60).min(to.saturating_sub(60)).max(from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUSY: [(u16, u16); 3] = [(840, 990), (540, 600), (1200, 1260)];
    const DAY: (u16, u16) = (480, 1320);

    #[test]
    fn the_day_opens_where_the_person_chose() {
        assert_eq!(DayView::Now.opens_at(&BUSY, 760, DAY), 660);
        assert_eq!(DayView::Start.opens_at(&BUSY, 760, DAY), 480);
        assert_eq!(DayView::NextEvent.opens_at(&BUSY, 760, DAY), 840);
    }

    #[test]
    fn a_running_commitment_counts_as_the_next_one() {
        assert_eq!(DayView::NextEvent.opens_at(&BUSY, 560, DAY), 540);
    }

    #[test]
    fn with_nothing_ahead_the_next_one_is_the_current_hour() {
        assert_eq!(DayView::NextEvent.opens_at(&BUSY, 1290, DAY), 1200);
    }

    #[test]
    fn outside_the_ruler_it_stops_at_the_edges() {
        assert_eq!(DayView::Now.opens_at(&[], 30, DAY), 480);
        assert_eq!(DayView::Now.opens_at(&[], 1430, DAY), 1260);
    }
}
