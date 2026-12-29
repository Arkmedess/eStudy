//! Horários dos rituais, respostas da pessoa e o rascunho do fechamento do dia.

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use estudy_domain::{EntityId, monday_of};

/// Quantas tarefas podem ficar no topo da Início.
pub(super) const PRIORITIES: usize = 3;
/// Os horários andam de meia em meia hora.
const STEP: u16 = 30;
/// Quem vai dormir tarde ainda fecha o dia de ontem.
const NIGHT_ENDS: u32 = 4;
const LAST_SLOT: u16 = 24 * 60 - STEP;

/// Convite que a Início mostra na hora marcada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invite {
    /// Fechar o dia.
    CloseDay,
    /// Revisar a semana.
    ReviewWeek,
}

/// Como foi o dia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// Dia produtivo.
    Good,
    /// Dia comum.
    Plain,
    /// Dia pesado.
    Heavy,
}

impl Mood {
    /// Opções, na ordem exibida.
    pub const ALL: [Self; 3] = [Self::Good, Self::Plain, Self::Heavy];

    /// Palavra que vai para a página do dia.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Good => "Rendeu",
            Self::Plain => "Normal",
            Self::Heavy => "Pesado",
        }
    }
}

/// Destino de uma tarefa que sobrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextStep {
    /// Já foi feita.
    Done,
    /// Vai para esta data.
    Day(NaiveDate),
    /// Perde o dia de fazer.
    NoDay,
}

/// Ações dos rituais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RitualMessage {
    /// Liga ou desliga o convite para fechar o dia.
    SetCloseDay(bool),
    /// Adianta ou atrasa meia hora o fechamento do dia.
    ShiftCloseDay(i8),
    /// Liga ou desliga o convite para revisar a semana.
    SetReview(bool),
    /// Adianta ou atrasa meia hora a revisão.
    ShiftReview(i8),
    /// Passa a revisão para o dia seguinte da semana.
    NextReviewDay,
    /// Aceita o convite da Início.
    Accept(Invite),
    /// Dispensa o convite até a próxima vez.
    Dismiss(Invite),
    /// Fecha a janela sem mudar nada.
    CancelClose,
    /// Escolhe o destino de uma tarefa que sobrou; repetir desfaz.
    Decide(EntityId, NextStep),
    /// Dá o mesmo destino às tarefas que ainda não têm um.
    DecideAll(Vec<EntityId>, NextStep),
    /// Marca ou desmarca um hábito do dia que está sendo fechado.
    ToggleHabit(EntityId),
    /// Linha sobre o dia.
    LineChanged(String),
    /// Como foi o dia; repetir desfaz.
    SetMood(Mood),
    /// Fecha o dia: move as tarefas e grava a linha.
    ConfirmClose,
    /// Põe ou tira uma tarefa das prioridades da próxima semana.
    TogglePriority(EntityId),
    /// Abre a tarefa para marcar o dia ou dividir em passos.
    OpenTask(EntityId),
    /// Apaga a tarefa, com opção de desfazer.
    DropTask(EntityId),
    /// Abre a página de hoje em Estudos › Dias.
    SeeDays,
    /// Conclui a revisão da semana.
    FinishReview,
}

/// O que está sendo respondido na janela de fechar o dia.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Closing {
    /// Destino escolhido para cada tarefa.
    pub(super) steps: BTreeMap<EntityId, NextStep>,
    pub(super) line: String,
    pub(super) mood: Option<Mood>,
    /// Hábitos que estavam sem marcar quando a janela abriu.
    pub(crate) missed: Vec<EntityId>,
}

impl Closing {
    /// Rascunho novo, com os hábitos ainda por marcar.
    #[must_use]
    pub fn new(missed: Vec<EntityId>) -> Self {
        Self {
            missed,
            ..Self::default()
        }
    }

    /// Destino escolhido para a tarefa.
    #[must_use]
    pub fn step(&self, task: EntityId) -> Option<NextStep> {
        self.steps.get(&task).copied()
    }

    /// Destinos escolhidos.
    pub fn steps(&self) -> impl Iterator<Item = (EntityId, NextStep)> + '_ {
        self.steps.iter().map(|(id, step)| (*id, *step))
    }

    /// Trecho em Markdown para a página do dia.
    #[must_use]
    pub fn entry(&self) -> Option<String> {
        let mood = self.mood.map(|mood| format!("**{}.**", mood.label()));
        let line = Some(self.line.trim()).filter(|line| !line.is_empty());
        match (mood, line) {
            (Some(mood), Some(line)) => Some(format!("{mood} {line}")),
            (Some(mood), None) => Some(mood),
            (None, line) => line.map(str::to_string),
        }
    }
}

/// Rituais da pessoa. Tudo, menos `closing`, é gravado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rituals {
    /// Convite para fechar o dia ligado.
    pub close_on: bool,
    /// Minuto do dia em que o convite aparece.
    pub close_at: u16,
    /// Convite para revisar a semana ligado.
    pub review_on: bool,
    /// Dia da semana da revisão (`0` = segunda).
    pub review_day: u8,
    /// Minuto do dia da revisão.
    pub review_at: u16,
    /// Último dia fechado ou dispensado.
    close_answered: Option<NaiveDate>,
    /// Segunda-feira da última semana revista ou dispensada.
    review_answered: Option<NaiveDate>,
    /// Tarefas escolhidas e a segunda-feira da semana a que pertencem.
    priorities: Vec<EntityId>,
    priorities_week: Option<NaiveDate>,
    /// Quantas vezes cada tarefa mudou de dia sem ser feita.
    postponed: BTreeMap<EntityId, u32>,
    /// Janela de fechar o dia aberta.
    pub closing: Option<Closing>,
}

impl Default for Rituals {
    fn default() -> Self {
        Self {
            close_on: true,
            close_at: 21 * 60 + 30,
            review_on: true,
            review_day: 6,
            review_at: 17 * 60,
            close_answered: None,
            review_answered: None,
            priorities: Vec::new(),
            priorities_week: None,
            postponed: BTreeMap::new(),
            closing: None,
        }
    }
}

impl Rituals {
    /// Convite que cabe agora, se houver.
    #[must_use]
    pub fn invite(&self, now: DateTime<Utc>) -> Option<Invite> {
        let today = now.date_naive();
        let minute = u16::try_from(now.hour() * 60 + now.minute()).unwrap_or(0);
        let weekday = today.weekday().num_days_from_monday();
        let review = self.review_on
            && weekday == u32::from(self.review_day)
            && minute >= self.review_at
            && self.review_answered != Some(monday_of(today));
        if review {
            return Some(Invite::ReviewWeek);
        }
        let day = day_to_close(now);
        let close = self.close_on
            && (minute >= self.close_at || day < today)
            && self.close_answered != Some(day);
        close.then_some(Invite::CloseDay)
    }

    /// Indica se ainda há algum convite por vir ou por responder hoje.
    #[must_use]
    pub const fn any_on(&self) -> bool {
        self.close_on || self.review_on
    }

    /// Marca o convite como respondido até a próxima vez.
    pub fn answer(&mut self, invite: Invite, today: NaiveDate) {
        match invite {
            Invite::CloseDay => self.close_answered = Some(today),
            Invite::ReviewWeek => self.review_answered = Some(monday_of(today)),
        }
    }

    /// Prioridades escolhidas para a semana de `monday`.
    #[must_use]
    pub fn priorities_for(&self, monday: NaiveDate) -> &[EntityId] {
        if self.priorities_week == Some(monday) {
            &self.priorities
        } else {
            &[]
        }
    }

    /// Põe ou tira uma prioridade da semana de `monday`. Passar do limite não muda nada.
    pub fn toggle_priority(&mut self, task: EntityId, monday: NaiveDate) {
        if self.priorities_week != Some(monday) {
            self.priorities.clear();
            self.priorities_week = Some(monday);
        }
        if let Some(at) = self.priorities.iter().position(|id| *id == task) {
            self.priorities.remove(at);
        } else if self.priorities.len() < PRIORITIES {
            self.priorities.push(task);
        }
    }

    /// Quantas vezes a tarefa foi adiada.
    #[must_use]
    pub fn postponed(&self, task: EntityId) -> u32 {
        self.postponed.get(&task).copied().unwrap_or(0)
    }

    /// Conta mais um adiamento.
    pub fn postpone(&mut self, task: EntityId) {
        *self.postponed.entry(task).or_default() += 1;
    }

    /// Esquece os adiamentos de tarefas que não estão mais abertas.
    pub fn keep_postponed(&mut self, open: impl Fn(EntityId) -> bool) {
        self.postponed.retain(|id, _| open(*id));
    }

    /// Ações que só mexem nos horários e no rascunho. As demais ficam com o app.
    pub fn update(&mut self, message: &RitualMessage) {
        match message {
            RitualMessage::SetCloseDay(on) => self.close_on = *on,
            RitualMessage::ShiftCloseDay(step) => shift(&mut self.close_at, *step),
            RitualMessage::SetReview(on) => self.review_on = *on,
            RitualMessage::ShiftReview(step) => shift(&mut self.review_at, *step),
            RitualMessage::NextReviewDay => self.review_day = (self.review_day + 1) % 7,
            RitualMessage::CancelClose => self.closing = None,
            RitualMessage::Decide(task, step) => {
                if let Some(closing) = &mut self.closing
                    && closing.steps.insert(*task, *step) == Some(*step)
                {
                    closing.steps.remove(task);
                }
            }
            RitualMessage::DecideAll(tasks, step) => {
                if let Some(closing) = &mut self.closing {
                    for task in tasks {
                        closing.steps.entry(*task).or_insert(*step);
                    }
                }
            }
            RitualMessage::LineChanged(line) => {
                if let Some(closing) = &mut self.closing {
                    closing.line.clone_from(line);
                }
            }
            RitualMessage::SetMood(mood) => {
                if let Some(closing) = &mut self.closing {
                    closing.mood = (closing.mood != Some(*mood)).then_some(*mood);
                }
            }
            _ => {}
        }
    }

    /// Formato `chave=valor` por linha.
    #[must_use]
    pub fn to_text(&self) -> String {
        let day = |date: Option<NaiveDate>| date.map_or_else(String::new, |date| date.to_string());
        let priorities: Vec<_> = self.priorities.iter().map(EntityId::to_string).collect();
        let postponed: Vec<_> = self
            .postponed
            .iter()
            .map(|(id, times)| format!("{id}:{times}"))
            .collect();
        format!(
            "close={},{}\nreview={},{},{}\nclosed={}\nreviewed={}\nweek={}\npriorities={}\npostponed={}\n",
            self.close_on,
            self.close_at,
            self.review_on,
            self.review_day,
            self.review_at,
            day(self.close_answered),
            day(self.review_answered),
            day(self.priorities_week),
            priorities.join(","),
            postponed.join(","),
        )
    }

    /// Lê o formato de [`Self::to_text`]; o que não for reconhecido mantém o padrão.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut rituals = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let parts: Vec<&str> = value.split(',').collect();
            match (key, parts.as_slice()) {
                ("close", [on, at]) => {
                    rituals.close_on = *on == "true";
                    rituals.close_at = at.parse().unwrap_or(rituals.close_at).min(LAST_SLOT);
                }
                ("review", [on, day, at]) => {
                    rituals.review_on = *on == "true";
                    rituals.review_day = day.parse().unwrap_or(rituals.review_day).min(6);
                    rituals.review_at = at.parse().unwrap_or(rituals.review_at).min(LAST_SLOT);
                }
                ("closed", _) => rituals.close_answered = value.parse().ok(),
                ("reviewed", _) => rituals.review_answered = value.parse().ok(),
                ("week", _) => rituals.priorities_week = value.parse().ok(),
                ("priorities", ids) => {
                    let ids = ids.iter().filter_map(|id| EntityId::parse(id).ok());
                    rituals.priorities = ids.take(PRIORITIES).collect();
                }
                ("postponed", pairs) => {
                    let pairs = pairs.iter().filter_map(|pair| {
                        let (id, times) = pair.split_once(':')?;
                        Some((EntityId::parse(id).ok()?, times.parse().ok()?))
                    });
                    rituals.postponed = pairs.collect();
                }
                _ => {}
            }
        }
        rituals
    }
}

/// Dia que está terminando: até as 4h ainda é a noite do dia anterior.
#[must_use]
pub fn day_to_close(now: DateTime<Utc>) -> NaiveDate {
    let today = now.date_naive();
    if now.hour() < NIGHT_ENDS {
        today.pred_opt().unwrap_or(today)
    } else {
        today
    }
}

fn shift(minute: &mut u16, step: i8) {
    let step = i16::from(step) * STEP.cast_signed();
    *minute = minute.saturating_add_signed(step).min(LAST_SLOT);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use chrono::Days;

    fn at(text: &str) -> DateTime<Utc> {
        format!("{text}:00Z").parse().unwrap()
    }

    #[test]
    fn invites_come_at_their_time_and_only_until_answered() {
        let mut rituals = Rituals::default();
        // 23/12/2026 é quarta; 27/12, domingo.
        assert_eq!(rituals.invite(at("2026-12-23T21:00")), None);
        let night = at("2026-12-23T21:45");
        assert_eq!(rituals.invite(night), Some(Invite::CloseDay));
        rituals.answer(Invite::CloseDay, night.date_naive());
        assert_eq!(rituals.invite(night), None);

        let sunday = at("2026-12-27T22:00");
        assert_eq!(rituals.invite(sunday), Some(Invite::ReviewWeek));
        rituals.answer(Invite::ReviewWeek, sunday.date_naive());
        assert_eq!(rituals.invite(sunday), Some(Invite::CloseDay));
        rituals.close_on = false;
        assert_eq!(rituals.invite(sunday), None);
    }

    #[test]
    fn after_midnight_the_day_to_close_is_still_yesterday() {
        let mut rituals = Rituals::default();
        let late = at("2026-12-24T01:30");
        assert_eq!(day_to_close(late).to_string(), "2026-12-23");
        assert_eq!(rituals.invite(late), Some(Invite::CloseDay));
        rituals.answer(Invite::CloseDay, day_to_close(late));
        assert_eq!(rituals.invite(late), None);
        assert_eq!(rituals.invite(at("2026-12-24T09:00")), None);
        assert_eq!(
            rituals.invite(at("2026-12-24T22:00")),
            Some(Invite::CloseDay)
        );
    }

    #[test]
    fn deciding_all_keeps_what_was_already_chosen() {
        let (first, second) = (EntityId::new_v7(), EntityId::new_v7());
        let mut rituals = Rituals {
            closing: Some(Closing::default()),
            ..Rituals::default()
        };
        rituals.update(&RitualMessage::Decide(first, NextStep::Done));
        let tomorrow = NextStep::Day("2026-12-24".parse().unwrap());
        rituals.update(&RitualMessage::DecideAll(vec![first, second], tomorrow));
        let closing = rituals.closing.unwrap();
        assert_eq!(closing.step(first), Some(NextStep::Done));
        assert_eq!(closing.step(second), Some(tomorrow));
    }

    #[test]
    fn only_three_priorities_fit_and_each_week_starts_over() {
        let monday: NaiveDate = "2026-12-28".parse().unwrap();
        let mut rituals = Rituals::default();
        let tasks: Vec<_> = (0..4).map(|_| EntityId::new_v7()).collect();
        for task in &tasks {
            rituals.toggle_priority(*task, monday);
        }
        assert_eq!(rituals.priorities_for(monday), &tasks[..3]);
        rituals.toggle_priority(tasks[0], monday);
        assert_eq!(rituals.priorities_for(monday), &tasks[1..3]);
        assert_eq!(rituals.priorities_for(monday + Days::new(7)), []);
    }

    #[test]
    fn choices_survive_being_written_and_read() {
        let monday: NaiveDate = "2026-12-28".parse().unwrap();
        let task = EntityId::new_v7();
        let mut rituals = Rituals::default();
        rituals.update(&RitualMessage::SetReview(false));
        rituals.update(&RitualMessage::ShiftCloseDay(-3));
        rituals.update(&RitualMessage::NextReviewDay);
        rituals.toggle_priority(task, monday);
        rituals.postpone(task);
        rituals.answer(Invite::CloseDay, monday);

        let read = Rituals::from_text(&rituals.to_text());
        assert_eq!(read, rituals);
        assert_eq!((read.close_at, read.review_day), (20 * 60, 0));
        assert_eq!(Rituals::from_text("close=x\nlixo"), Rituals::default());
    }

    #[test]
    fn repeating_a_choice_takes_it_back() {
        let task = EntityId::new_v7();
        let mut rituals = Rituals {
            closing: Some(Closing::default()),
            ..Rituals::default()
        };
        for expected in [Some(NextStep::NoDay), None] {
            rituals.update(&RitualMessage::Decide(task, NextStep::NoDay));
            assert_eq!(rituals.closing.as_ref().unwrap().step(task), expected);
        }
        rituals.update(&RitualMessage::SetMood(Mood::Good));
        rituals.update(&RitualMessage::LineChanged(" Manhã boa ".into()));
        let entry = rituals.closing.unwrap().entry();
        assert_eq!(entry.as_deref(), Some("**Rendeu.** Manhã boa"));
    }
}
