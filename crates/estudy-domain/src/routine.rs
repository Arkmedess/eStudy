//! Rotina fixa (faculdade, trabalho, estudo, exercício) e tempo livre de cada dia.

use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveTime, Timelike, Utc};

use crate::{CalendarEvent, EntityId, RecurrenceRule, expand_calendar_items};

/// Etiqueta que marca um evento da Agenda como parte da rotina.
const ROUTINE_TAG: &str = "rotina";

/// Etiqueta do horário fixo em que dá para estudar: aparece, mas não tira tempo livre.
const OPEN_TAG: &str = "livre";

/// Etiqueta da semana em que o horário fixo não acontece, seguida da segunda-feira.
const SKIP_PREFIX: &str = "pula:";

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
    /// Treino ou caminhada.
    Exercise,
}

impl RoutineKind {
    /// Todos os tipos, na ordem exibida.
    pub const ALL: [Self; 4] = [Self::College, Self::Work, Self::Study, Self::Exercise];

    /// Nome exibido, também usado como etiqueta.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::College => "Faculdade",
            Self::Work => "Trabalho",
            Self::Study => "Estudo",
            Self::Exercise => "Exercício",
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
    /// Dá para estudar durante o compromisso: o tempo continua livre.
    pub open: bool,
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
            open: has_tag(&item.tags, OPEN_TAG),
        })
        .collect();
    blocks.sort_by_key(|block| (block.start, block.end));
    blocks
}

/// Trechos sem compromisso dentro de `from..to`. Horários em que dá para estudar contam como livres.
#[must_use]
pub fn free_gaps(blocks: &[BusyBlock], from: u16, to: u16) -> Vec<(u16, u16)> {
    let mut gaps = Vec::new();
    let mut cursor = from;
    for block in blocks.iter().filter(|block| !block.open) {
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

/// Horário fixo da semana, reunindo os dias em que se repete.
///
/// Cada dia é um evento semanal da Agenda; `ids` guarda qual evento cuida de cada dia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineBlock {
    /// Nome do horário.
    pub title: String,
    /// Tipo, que define a cor.
    pub kind: RoutineKind,
    /// Dias marcados (`0` = segunda).
    pub weekdays: [bool; 7],
    /// Minuto inicial.
    pub start: u16,
    /// Minuto final.
    pub end: u16,
    /// Dá para estudar neste horário.
    pub open: bool,
    ids: [Option<EntityId>; 7],
    skipped: Vec<String>,
}

/// Eventos a gravar e a apagar para a Agenda refletir um horário fixo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutineChange {
    /// Eventos novos ou alterados.
    pub save: Vec<CalendarEvent>,
    /// Eventos dos dias desmarcados.
    pub remove: Vec<EntityId>,
}

impl RoutineBlock {
    /// Horário novo em um único dia, ainda fora da Agenda.
    #[must_use]
    pub fn new(kind: RoutineKind, weekday: usize, start: u16, end: u16) -> Self {
        let mut weekdays = [false; 7];
        if let Some(day) = weekdays.get_mut(weekday) {
            *day = true;
        }
        Self {
            title: kind.label().to_string(),
            kind,
            weekdays,
            start,
            end,
            open: false,
            ids: [None; 7],
            skipped: Vec::new(),
        }
    }

    /// Evento que representa o bloco enquanto ele existir.
    #[must_use]
    pub fn id(&self) -> Option<EntityId> {
        self.ids.into_iter().flatten().next()
    }

    /// Indica se o evento pertence a este bloco.
    #[must_use]
    pub fn owns(&self, id: EntityId) -> bool {
        self.ids.contains(&Some(id))
    }

    /// Eventos do bloco.
    pub fn ids(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.ids.iter().flatten().copied()
    }

    /// Indica se o bloco não acontece na semana de `monday`.
    #[must_use]
    pub fn skips(&self, monday: NaiveDate) -> bool {
        self.skipped.contains(&skip_tag(monday))
    }

    /// Pula a semana de `monday`, ou volta atrás. Semanas passadas saem da lista.
    pub fn toggle_skip(&mut self, monday: NaiveDate) {
        let tag = skip_tag(monday);
        let skipped = self.skipped.contains(&tag);
        self.skipped.retain(|other| *other > tag);
        if !skipped {
            self.skipped.push(tag);
        }
    }

    /// Eventos que passam a valer. Dias novos começam na semana de `monday`; os que já existiam
    /// continuam com o mesmo registro.
    #[must_use]
    pub fn change(
        &self,
        events: &[CalendarEvent],
        monday: NaiveDate,
        now: DateTime<Utc>,
    ) -> RoutineChange {
        let mut change = RoutineChange::default();
        for (offset, (selected, id)) in (0_u64..7).zip(self.weekdays.into_iter().zip(self.ids)) {
            let known = events.iter().find(|event| Some(event.id) == id);
            let Some(date) = known
                .map(|event| event.starts_at.date_naive())
                .or_else(|| monday.checked_add_days(Days::new(offset)))
            else {
                continue;
            };
            if selected {
                change.save.push(self.event(known, date, now));
            } else {
                change.remove.extend(id);
            }
        }
        change
    }

    fn event(
        &self,
        known: Option<&CalendarEvent>,
        date: NaiveDate,
        now: DateTime<Utc>,
    ) -> CalendarEvent {
        let mut tags = vec![ROUTINE_TAG.to_string(), self.kind.label().to_lowercase()];
        if self.open {
            tags.push(OPEN_TAG.to_string());
        }
        tags.extend(self.skipped.iter().cloned());
        CalendarEvent {
            id: known.map_or_else(EntityId::new_v7, |event| event.id),
            title: self.title.clone(),
            description: known.map_or_else(String::new, |event| event.description.clone()),
            project_id: known.and_then(|event| event.project_id),
            starts_at: date.and_time(time_of(self.start)).and_utc(),
            ends_at: date.and_time(time_of(self.end)).and_utc(),
            all_day: false,
            recurrence: Some(RecurrenceRule::Weekly),
            color_token: "slate".to_string(),
            tags,
            created_at: known.map_or(now, |event| event.created_at),
            updated_at: now,
        }
    }

    /// Mesmo horário fixo em outro dia da semana.
    fn matches(&self, other: &Self) -> bool {
        (&self.title, self.kind, self.start, self.end, self.open)
            == (&other.title, other.kind, other.start, other.end, other.open)
    }

    fn from_event(event: &CalendarEvent) -> Option<(usize, Self)> {
        if !has_tag(&event.tags, ROUTINE_TAG) {
            return None;
        }
        let day = event.starts_at.weekday().num_days_from_monday() as usize;
        let kind = RoutineKind::from_tags(&event.tags).unwrap_or(RoutineKind::Study);
        let (start, end) = (minute_of(event.starts_at), minute_of(event.ends_at));
        let mut block = Self::new(kind, day, start, end.max(start + 1));
        block.title.clone_from(&event.title);
        block.open = has_tag(&event.tags, OPEN_TAG);
        block.ids[day] = Some(event.id);
        block.skipped = event
            .tags
            .iter()
            .filter(|tag| tag.starts_with(SKIP_PREFIX))
            .cloned()
            .collect();
        Some((day, block))
    }
}

/// Horários fixos da Agenda, juntando os dias que têm o mesmo nome e horário.
#[must_use]
pub fn routine_blocks(events: &[CalendarEvent]) -> Vec<RoutineBlock> {
    let mut blocks: Vec<RoutineBlock> = Vec::new();
    for (day, found) in events.iter().filter_map(RoutineBlock::from_event) {
        let same = |block: &&mut RoutineBlock| block.ids[day].is_none() && block.matches(&found);
        if let Some(block) = blocks.iter_mut().find(same) {
            block.weekdays[day] = true;
            block.ids[day] = found.ids[day];
        } else {
            blocks.push(found);
        }
    }
    blocks.sort_by(|a, b| (a.start, &a.title).cmp(&(b.start, &b.title)));
    blocks
}

/// Horários fixos de um dia da semana, em ordem, sem os compromissos avulsos da Agenda.
#[must_use]
pub fn routine_day(blocks: &[RoutineBlock], weekday: usize) -> Vec<BusyBlock> {
    blocks
        .iter()
        .filter(|block| block.weekdays.get(weekday) == Some(&true))
        .map(|block| BusyBlock {
            title: block.title.clone(),
            start: block.start,
            end: block.end,
            kind: Some(block.kind),
            open: block.open,
        })
        .collect()
}

/// Indica se um evento repetido fica de fora na semana de `date`.
pub(crate) fn skips_week_of(event: &CalendarEvent, date: NaiveDate) -> bool {
    event.tags.iter().any(|tag| tag.starts_with(SKIP_PREFIX))
        && has_tag(&event.tags, &skip_tag(monday_of(date)))
}

/// Segunda-feira da semana de `date`.
#[must_use]
pub fn monday_of(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.weekday().num_days_from_monday().into())
}

/// Segunda-feira da semana em revisão. Na segunda ainda se revisa a semana que acabou.
#[must_use]
pub fn week_in_review(today: NaiveDate) -> NaiveDate {
    monday_of(today - Days::new(1))
}

fn skip_tag(monday: NaiveDate) -> String {
    format!("{SKIP_PREFIX}{monday}")
}

fn has_tag(tags: &[String], wanted: &str) -> bool {
    tags.iter().any(|tag| tag == wanted)
}

fn minute_of(when: DateTime<Utc>) -> u16 {
    u16::try_from(when.hour() * 60 + when.minute()).unwrap_or(0)
}

/// A meia-noite do fim do dia vira 23:59, para o evento não passar para o dia seguinte.
fn time_of(minute: u16) -> NaiveTime {
    let minute = u32::from(minute.min(24 * 60 - 1));
    NaiveTime::from_hms_opt(minute / 60, minute % 60, 0).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monday() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 21).unwrap_or_default()
    }

    fn block(start: u16, end: u16) -> BusyBlock {
        BusyBlock {
            title: String::new(),
            start,
            end,
            kind: None,
            open: false,
        }
    }

    #[test]
    fn routine_repeats_on_the_chosen_weekdays() {
        let mut lessons = RoutineBlock::new(RoutineKind::College, 0, 8 * 60, 12 * 60);
        lessons.weekdays[2] = true;
        let events = lessons.change(&[], monday(), Utc::now()).save;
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
            open: false,
        };
        let day = [block(8, 12), block(13, 17)];
        assert_eq!(fit_block(&day, 9 * 60, 60), Some((12 * 60, 13 * 60)));
        assert_eq!(fit_block(&day, 9 * 60, 115), Some((17 * 60, 17 * 60 + 115)));
        assert_eq!(fit_block(&[], 9 * 60, 25), Some((9 * 60, 9 * 60 + 25)));
        assert_eq!(fit_block(&[block(7, 23)], 9 * 60, 25), None);
    }

    #[test]
    fn changing_a_block_keeps_the_records_of_the_days_that_stay() {
        let mut gym = RoutineBlock::new(RoutineKind::Exercise, 0, 18 * 60, 19 * 60);
        gym.weekdays[2] = true;
        let events = gym.change(&[], monday(), Utc::now()).save;

        let found = routine_blocks(&events);
        assert_eq!(found.len(), 1);
        let mut gym = found[0].clone();
        assert_eq!(
            gym.weekdays,
            [true, false, true, false, false, false, false]
        );

        (gym.weekdays[0], gym.weekdays[4], gym.end) = (false, true, 20 * 60);
        let change = gym.change(&events, monday() + Days::new(7), Utc::now());
        assert_eq!(change.remove, [events[0].id]);
        assert_eq!(change.save[0].id, events[1].id);
        assert_eq!(change.save[0].starts_at, events[1].starts_at);
        assert_eq!(minute_of(change.save[0].ends_at), 20 * 60);
        assert_eq!(
            change.save[1].starts_at.date_naive(),
            monday() + Days::new(11)
        );
    }

    #[test]
    fn skipping_a_week_leaves_the_others_alone() {
        let mut work = RoutineBlock::new(RoutineKind::Work, 1, 13 * 60, 17 * 60);
        work.toggle_skip(monday());
        let events = work.change(&[], monday(), Utc::now()).save;
        let tuesday = monday() + Days::new(1);
        assert_eq!(busy_blocks(&events, tuesday), []);
        assert_eq!(busy_blocks(&events, tuesday + Days::new(7)).len(), 1);

        let mut work = routine_blocks(&events)[0].clone();
        assert!(work.skips(monday()));
        work.toggle_skip(monday());
        assert!(!work.skips(monday()));
    }

    #[test]
    fn monday_still_reviews_the_week_that_ended() {
        let day = |offset| monday() + Days::new(offset);
        assert_eq!(week_in_review(day(6)), monday());
        assert_eq!(week_in_review(day(7)), monday());
        assert_eq!(week_in_review(day(8)), day(7));
    }

    #[test]
    fn a_block_where_one_can_study_stays_free() {
        let mut quiet = RoutineBlock::new(RoutineKind::Work, 0, 8 * 60, 12 * 60);
        quiet.open = true;
        let events = quiet.change(&[], monday(), Utc::now()).save;
        let blocks = busy_blocks(&events, monday());
        assert_eq!(blocks.len(), 1);
        assert_eq!(free_gaps(&blocks, 420, 780), [(420, 780)]);
    }
}
