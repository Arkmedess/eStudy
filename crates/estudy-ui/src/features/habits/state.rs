//! Estado e transições do módulo de Hábitos.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{EntityId, Habit, HabitActivity, days_in_month, parse_habit_entry};
use estudy_ui_kit::{CategoryColor, Icon};
use std::collections::BTreeSet;

use super::ideas::IDEAS;
use crate::command_palette::{AppRoute, PaletteAction, PaletteCommand};

/// Dados de exemplo para capturas e testes; ficam fora do programa publicado.
#[cfg(any(test, feature = "samples"))]
mod samples;

/// Visões da tela de Hábitos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HabitsTab {
    /// O dia escolhido, com hoje já aberto, e a ficha de um hábito.
    #[default]
    Week,
    /// Calendário do mês, com o dia aberto para corrigir.
    History,
}

/// Mensagens de interação da fatia Hábitos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HabitsMessage {
    /// Alterna a conclusão de um hábito em uma data específica.
    ToggleHabitDate {
        /// Identificador do hábito.
        habit_id: EntityId,
        /// Data alvo (`YYYY-MM-DD`).
        date: NaiveDate,
    },
    /// Avança ou recua a semana da faixa de dias (`-1` ou `+1`), no mesmo dia da semana.
    ShiftWeek(i32),
    /// Avança ou recua o mês exibido no calendário de constância (`-1` ou `+1`).
    ShiftMonth(i32),
    /// Troca a visão da tela.
    SetTab(HabitsTab),
    /// Atualiza a linha digitada no campo de registro.
    NewTitleChanged(String),
    /// Grava a linha digitada: cria um hábito ou salva o que está em correção.
    CreateHabit,
    /// Abre a ficha de um hábito na visão da semana.
    Open(EntityId),
    /// Cria um dos hábitos sugeridos, pela posição na lista.
    AddIdea(usize),
    /// Muda o nome do hábito aberto na ficha.
    Rename(String),
    /// Muda o detalhe do hábito aberto na ficha.
    Describe(String),
    /// Uma vez a mais ou a menos por semana.
    StepGoal(i8),
    /// Escolhe o dia que está sendo marcado.
    OpenDay(NaiveDate),
    /// Mostra no calendário um hábito só, ou todos.
    ShowOnly(Option<EntityId>),
    /// Troca a cor do hábito aberto na ficha.
    NewColorSelected(usize),
    /// Remove um hábito da lista.
    RemoveHabit(EntityId),
    /// Restaura um hábito recém-excluído (Desfazer).
    RestoreHabit(Habit),
}

/// Estado completo da fatia Hábitos.
#[derive(Debug, Clone)]
pub struct HabitsState {
    /// Lista de hábitos acompanhados.
    pub habits: Vec<Habit>,
    /// Segunda-feira da semana mostrada na faixa de dias.
    pub week_start: NaiveDate,
    /// Ano exibido no painel mensal.
    pub view_year: i32,
    /// Mês exibido no painel mensal (`1..=12`).
    pub view_month: u32,
    /// Visão aberta.
    pub tab: HabitsTab,
    /// Linha digitada no campo de registro.
    pub new_title: String,
    /// Hábito aberto na ficha; sem escolha, o primeiro.
    pub open: Option<EntityId>,
    /// Dia que está sendo marcado, nas duas visões.
    pub day: NaiveDate,
    /// Único hábito mostrado no calendário, se houver.
    pub only: Option<EntityId>,
    /// O campo do nome está vazio; o hábito guarda o nome anterior até alguém escrever outro.
    pub(super) nameless: bool,
    /// Último dia em que a tela foi usada.
    seen: NaiveDate,
    dirty_habit_ids: BTreeSet<EntityId>,
    deleted_habit_ids: BTreeSet<EntityId>,
}

impl HabitsState {
    /// Nenhum hábito, na semana de hoje.
    #[must_use]
    pub fn empty(today: NaiveDate) -> Self {
        Self {
            habits: Vec::new(),
            week_start: monday_of_week(today),
            view_year: today.year(),
            view_month: today.month(),
            tab: HabitsTab::default(),
            new_title: String::new(),
            open: None,
            day: today,
            only: None,
            nameless: false,
            seen: today,
            dirty_habit_ids: BTreeSet::new(),
            deleted_habit_ids: BTreeSet::new(),
        }
    }

    /// Consome e retorna os conjuntos de hábitos alterados e removidos para persistência seletiva.
    pub fn take_dirty(&mut self) -> (Vec<EntityId>, Vec<EntityId>) {
        let dirty = self.dirty_habit_ids.iter().copied().collect();
        let deleted = self.deleted_habit_ids.iter().copied().collect();
        self.dirty_habit_ids.clear();
        self.deleted_habit_ids.clear();
        (dirty, deleted)
    }

    /// Devolve à fila o que o banco recusou, para tentar de novo na próxima gravação.
    pub fn put_back(&mut self, dirty: &[EntityId], deleted: &[EntityId]) {
        self.dirty_habit_ids.extend(dirty);
        self.deleted_habit_ids.extend(deleted);
    }

    /// Passa a marcar um dia, com a semana dele na faixa.
    pub(crate) fn go_to(&mut self, day: NaiveDate) {
        self.day = day;
        self.week_start = monday_of_week(day);
    }

    /// Depois da meia-noite, quem estava em hoje continua em hoje.
    pub(crate) fn turn_day(&mut self, today: NaiveDate) {
        if self.seen != today {
            if self.day == self.seen {
                self.go_to(today);
            }
            self.seen = today;
        }
    }

    /// Quantos hábitos foram concluídos hoje e o total acompanhado.
    #[must_use]
    pub fn today_progress(&self, today: NaiveDate) -> (usize, usize) {
        let done = self.habits.iter().filter(|h| h.is_done_on(today)).count();
        (done, self.habits.len())
    }

    /// Hábito mostrado na ficha.
    #[must_use]
    pub fn open_habit(&self) -> Option<&Habit> {
        let chosen = self.habits.iter().find(|h| Some(h.id) == self.open);
        chosen.or_else(|| self.habits.first())
    }

    /// Muda o hábito da ficha e o separa para gravar.
    fn change_open(&mut self, change: impl FnOnce(&mut Habit)) {
        let open = self.open_habit().map(|h| h.id);
        if let Some(habit) = self.habits.iter_mut().find(|h| Some(h.id) == open) {
            change(habit);
            self.dirty_habit_ids.insert(habit.id);
        }
    }

    /// Processa uma mensagem MVU atualizando o estado de hábitos.
    pub fn update(&mut self, message: HabitsMessage) {
        match message {
            HabitsMessage::ToggleHabitDate { habit_id, date } => {
                if let Some(habit) = self.habits.iter_mut().find(|h| h.id == habit_id) {
                    habit.toggle_on(date);
                    self.dirty_habit_ids.insert(habit_id);
                }
            }
            HabitsMessage::ShiftWeek(delta_weeks) => {
                self.go_to(self.day + Duration::days(i64::from(delta_weeks) * 7));
            }
            HabitsMessage::ShiftMonth(delta_months) => {
                let total =
                    self.view_year * 12 + (self.view_month.cast_signed() - 1) + delta_months;
                self.view_year = total.div_euclid(12);
                self.view_month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(1);
                // O dia aberto acompanha o mês exibido.
                let last = days_in_month(self.view_year, self.view_month);
                let day = self.day.day().min(last);
                let day = NaiveDate::from_ymd_opt(self.view_year, self.view_month, day);
                self.go_to(day.unwrap_or(self.day));
            }
            HabitsMessage::SetTab(tab) => self.tab = tab,
            HabitsMessage::NewTitleChanged(val) => self.new_title = val,
            HabitsMessage::Open(id) => {
                self.open_sheet(id);
            }
            HabitsMessage::AddIdea(index) => {
                if let Some(idea) = IDEAS.get(index) {
                    self.add(Habit {
                        id: EntityId::new_v7(),
                        title: idea.title.to_string(),
                        subtitle: idea.detail.to_string(),
                        color_index: idea.color_index,
                        weekly_goal: idea.weekly_goal,
                        completed_dates: BTreeSet::new(),
                    });
                }
            }
            HabitsMessage::Rename(name) => {
                self.nameless = name.trim().is_empty();
                if !self.nameless {
                    self.change_open(|habit| habit.title = name);
                }
            }
            HabitsMessage::Describe(detail) => self.change_open(|habit| habit.subtitle = detail),
            HabitsMessage::StepGoal(step) => self.change_open(|habit| {
                habit.weekly_goal = habit.weekly_goal.saturating_add_signed(step).clamp(1, 7);
            }),
            HabitsMessage::NewColorSelected(color) => {
                self.change_open(|habit| habit.color_index = color);
            }
            HabitsMessage::OpenDay(day) => self.go_to(day),
            HabitsMessage::ShowOnly(only) => self.only = only,
            HabitsMessage::CreateHabit => self.submit_entry(),
            HabitsMessage::RemoveHabit(id) => {
                self.habits.retain(|h| h.id != id);
                if self.only == Some(id) {
                    self.only = None;
                }
                self.nameless = false;
                self.dirty_habit_ids.remove(&id);
                self.deleted_habit_ids.insert(id);
            }
            HabitsMessage::RestoreHabit(habit) => {
                let id = habit.id;
                self.deleted_habit_ids.remove(&id);
                if !self.habits.iter().any(|h| h.id == id) {
                    // Volta para a mesma linha: os identificadores seguem a ordem de criação.
                    let place = self.habits.iter().position(|h| h.id > id);
                    self.habits
                        .insert(place.unwrap_or(self.habits.len()), habit);
                }
                self.open_sheet(id);
                self.dirty_habit_ids.insert(id);
            }
        }
    }

    fn submit_entry(&mut self) {
        let Some(entry) = parse_habit_entry(&self.new_title) else {
            return;
        };
        self.add(Habit {
            id: EntityId::new_v7(),
            title: entry.title,
            subtitle: entry.detail,
            color_index: self.habits.len() % CategoryColor::ALL.len(),
            weekly_goal: entry.weekly_goal,
            completed_dates: BTreeSet::new(),
        });
        self.new_title.clear();
    }

    /// Guarda um hábito novo, já aberto na ficha para ajustar o resto.
    fn add(&mut self, habit: Habit) {
        let id = habit.id;
        self.habits.push(habit);
        self.dirty_habit_ids.insert(id);
        self.open_sheet(id);
    }

    fn open_sheet(&mut self, id: EntityId) {
        self.open = Some(id);
        self.nameless = false;
        self.tab = HabitsTab::Week;
    }

    /// Marca no dia os hábitos que acompanham a atividade e devolve os nomes marcados agora.
    pub fn mark(&mut self, activity: HabitActivity<'_>, date: NaiveDate) -> Vec<String> {
        let mut marked = Vec::new();
        for habit in &mut self.habits {
            if habit.follows(activity) && !habit.is_done_on(date) {
                habit.toggle_on(date);
                self.dirty_habit_ids.insert(habit.id);
                marked.push(habit.title.clone());
            }
        }
        marked
    }

    /// Badge exibida na barra lateral (`concluídos/total` do dia).
    #[must_use]
    pub(crate) fn nav_badge(&self, today: NaiveDate) -> Option<String> {
        let (done, total) = self.today_progress(today);
        (total > 0).then(|| format!("{done}/{total}"))
    }

    /// Entradas pesquisáveis de hábitos para a paleta `Ctrl+K`.
    #[must_use]
    pub(crate) fn search_entries(&self) -> Vec<PaletteCommand> {
        self.habits
            .iter()
            .map(|habit| PaletteCommand {
                id: format!("habit:{}", habit.id),
                label: habit.title.clone(),
                hint: if habit.subtitle.is_empty() {
                    "Hábito".to_string()
                } else {
                    format!("Hábito · {}", habit.subtitle)
                },
                shortcut: None,
                icon: Icon::Flame,
                action: PaletteAction::Navigate(AppRoute::Habits),
            })
            .collect()
    }
}

/// Pílula resumida de hábito exposta pela API interna para a Home.
pub(crate) struct HabitHomePill<'a> {
    pub(crate) id: EntityId,
    pub(crate) title: &'a str,
    pub(crate) checked: bool,
    pub(crate) color_index: usize,
}

impl HabitsState {
    /// Retorna até `limit` hábitos prontos para o check-in compacto do dia.
    #[must_use]
    pub(crate) fn home_pills(&self, today: NaiveDate, limit: usize) -> Vec<HabitHomePill<'_>> {
        self.habits
            .iter()
            .take(limit)
            .map(|habit| HabitHomePill {
                id: habit.id,
                title: habit.title.as_str(),
                checked: habit.is_done_on(today),
                color_index: habit.color_index,
            })
            .collect()
    }
}

fn monday_of_week(date: NaiveDate) -> NaiveDate {
    let offset = i64::from(date.weekday().num_days_from_monday());
    date - Duration::days(offset)
}

#[cfg(test)]
mod tests {
    use super::{HabitsState, NaiveDate};

    #[test]
    fn midnight_moves_whoever_was_on_today() {
        let day = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap_or_default();
        let mut state = HabitsState::empty(day(27));
        state.turn_day(day(28));
        assert_eq!((state.day, state.week_start), (day(28), day(28)));

        state.go_to(day(24));
        state.turn_day(day(29));
        assert_eq!((state.day, state.week_start), (day(24), day(21)));
    }
}
