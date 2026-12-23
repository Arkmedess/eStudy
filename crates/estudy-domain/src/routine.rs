//! Rotina fixa (faculdade, trabalho, estudo) e tempo livre de cada dia.

use chrono::{DateTime, Days, NaiveDate, NaiveTime, Utc};

use crate::{CalendarEvent, EntityId, RecurrenceRule, expand_calendar_items};

/// Etiqueta que marca um evento da Agenda como parte da rotina.
pub const ROUTINE_TAG: &str = "rotina";

/// Início do dia considerado no tempo livre (07:00, em minutos).
pub const DAY_WINDOW_START: u16 = 7 * 60;

/// Fim do dia considerado no tempo livre (23:00, em minutos).
pub const DAY_WINDOW_END: u16 = 23 * 60;

/// Tipo de horário fixo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutineKind {
    /// Aulas.
    College,
    /// Expediente.
    Work,
    /// Grupo ou bloco de estudo.
    Study,
}

impl RoutineKind {
    /// Todos os tipos, na ordem exibida.
    pub const ALL: [Self; 3] = [Self::College, Self::Work, Self::Study];

    /// Nome exibido, também usado como etiqueta.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::College => "Faculdade",
            Self::Work => "Trabalho",
            Self::Study => "Estudo",
        }
    }

    /// Tipo registrado nas etiquetas de um evento da rotina.
    #[must_use]
    pub fn from_tags(tags: &[String]) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| {
            tags.iter()
                .any(|tag| tag.eq_ignore_ascii_case(kind.label()))
        })
    }
}

/// Compromisso com horário em um dia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusyBlock {
    /// Título do evento.
    pub title: String,
    /// Minuto inicial.
    pub start: u16,
    /// Minuto final.
    pub end: u16,
    /// Tipo, quando vem da rotina.
    pub kind: Option<RoutineKind>,
}

/// Compromissos com horário de `date`, em ordem. Eventos de dia inteiro não ocupam horas.
#[must_use]
pub fn busy_blocks(events: &[CalendarEvent], date: NaiveDate) -> Vec<BusyBlock> {
    let mut blocks: Vec<BusyBlock> = expand_calendar_items(events, &[], date, date)
        .into_iter()
        .filter(|item| !item.all_day)
        .map(|item| BusyBlock {
            title: item.title,
            start: item.start_minute,
            end: item.end_minute,
            kind: RoutineKind::from_tags(&item.tags),
        })
        .collect();
    blocks.sort_by_key(|block| (block.start, block.end));
    blocks
}

/// Trechos sem compromisso dentro de `from..to`.
#[must_use]
pub fn free_gaps(blocks: &[BusyBlock], from: u16, to: u16) -> Vec<(u16, u16)> {
    let mut gaps = Vec::new();
    let mut cursor = from;
    for block in blocks {
        if block.start.min(to) > cursor {
            gaps.push((cursor, block.start.min(to)));
        }
        cursor = cursor.max(block.end);
    }
    if to > cursor {
        gaps.push((cursor, to));
    }
    gaps
}

/// Primeiro vão, a partir de `from`, em que `minutes` cabem inteiros.
#[must_use]
pub fn fit_block(blocks: &[BusyBlock], from: u16, minutes: u16) -> Option<(u16, u16)> {
    free_gaps(blocks, from, DAY_WINDOW_END)
        .into_iter()
        .find(|(start, end)| end - start >= minutes)
        .map(|(start, _)| (start, start + minutes))
}

/// Um evento semanal por dia marcado, a partir da semana de `week_start` (segunda-feira).
#[must_use]
pub fn routine_events(
    kind: RoutineKind,
    title: &str,
    weekdays: [bool; 7],
    (start, end): (NaiveTime, NaiveTime),
    week_start: NaiveDate,
    now: DateTime<Utc>,
) -> Vec<CalendarEvent> {
    (0_u64..7)
        .zip(weekdays)
        .filter(|(_, selected)| *selected)
        .filter_map(|(offset, _)| week_start.checked_add_days(Days::new(offset)))
        .map(|date| CalendarEvent {
            id: EntityId::new_v7(),
            title: title.to_string(),
            description: String::new(),
            project_id: None,
            starts_at: date.and_time(start).and_utc(),
            ends_at: date.and_time(end).and_utc(),
            all_day: false,
            recurrence: Some(RecurrenceRule::Weekly),
            color_token: "slate".to_string(),
            tags: vec![ROUTINE_TAG.to_string(), kind.label().to_lowercase()],
            created_at: now,
            updated_at: now,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monday() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 21).unwrap_or_default()
    }

    fn time(hour: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, 0, 0).unwrap_or_default()
    }

    fn block(start: u16, end: u16) -> BusyBlock {
        BusyBlock {
            title: String::new(),
            start,
            end,
            kind: None,
        }
    }

    #[test]
    fn routine_repeats_on_the_chosen_weekdays() {
        let events = routine_events(
            RoutineKind::College,
            "Aulas",
            [true, false, true, false, false, false, false],
            (time(8), time(12)),
            monday(),
            Utc::now(),
        );
        assert_eq!(events.len(), 2);

        let next_wednesday = monday() + Days::new(9);
        let blocks = busy_blocks(&events, next_wednesday);
        assert_eq!(blocks.len(), 1);
        assert_eq!(
            (blocks[0].start, blocks[0].end, blocks[0].kind),
            (480, 720, Some(RoutineKind::College))
        );
        assert_eq!(busy_blocks(&events, monday() + Days::new(1)), []);
    }

    #[test]
    fn free_time_skips_overlaps_and_stays_inside_the_window() {
        let blocks = [block(360, 480), block(600, 720), block(660, 780)];
        assert_eq!(
            free_gaps(&blocks, DAY_WINDOW_START, DAY_WINDOW_END),
            [(480, 600), (780, 1380)]
        );
        assert_eq!(free_gaps(&[], 420, 480), [(420, 480)]);
    }

    #[test]
    fn focus_goes_to_the_first_gap_where_it_fits_whole() {
        let block = |start: u16, end: u16| BusyBlock {
            title: String::new(),
            start: start * 60,
            end: end * 60,
            kind: None,
        };
        let day = [block(8, 12), block(13, 17)];
        assert_eq!(fit_block(&day, 9 * 60, 60), Some((12 * 60, 13 * 60)));
        assert_eq!(fit_block(&day, 9 * 60, 115), Some((17 * 60, 17 * 60 + 115)));
        assert_eq!(fit_block(&[], 9 * 60, 25), Some((9 * 60, 9 * 60 + 25)));
        assert_eq!(fit_block(&[block(7, 23)], 9 * 60, 25), None);
    }
}
