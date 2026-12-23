//! Estado e transições do módulo de Hábitos.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{
    EntityId, Habit, HabitActivity, overall_monthly_adherence_pct, parse_habit_entry,
};
use estudy_ui_kit::{CategoryColor, Icon};
use std::collections::BTreeSet;

use crate::command_palette::{AppRoute, PaletteAction, PaletteCommand};

/// Visões da tela de Hábitos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HabitsTab {
    /// Hoje, a semana e o mês em um olhar.
    #[default]
    Week,
    /// Calendário do mês com a aderência de cada hábito.
    Month,
    /// Constância das últimas semanas.
    Rhythm,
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
    /// Avança ou recua a semana exibida na grade (`-1` ou `+1`).
    ShiftWeek(i32),
    /// Avança ou recua o mês exibido no calendário de constância (`-1` ou `+1`).
    ShiftMonth(i32),
    /// Troca a visão da tela.
    SetTab(HabitsTab),
    /// Atualiza a linha digitada no campo de registro.
    NewTitleChanged(String),
    /// Grava a linha digitada: cria um hábito ou salva o que está em correção.
    CreateHabit,
    /// Leva um hábito ao campo para correção, ou desiste dela.
    EditHabit(Option<EntityId>),
    /// Troca a cor do hábito em correção.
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
    /// Segunda-feira da semana atualmente exibida na grade semanal.
    pub week_start: NaiveDate,
    /// Ano exibido no painel mensal.
    pub view_year: i32,
    /// Mês exibido no painel mensal (`1..=12`).
    pub view_month: u32,
    /// Visão aberta.
    pub tab: HabitsTab,
    /// Linha digitada no campo de registro.
    pub new_title: String,
    /// Hábito em correção no campo, se houver.
    pub editing: Option<EntityId>,
    dirty_habit_ids: BTreeSet<EntityId>,
    deleted_habit_ids: BTreeSet<EntityId>,
}

impl HabitsState {
    /// Inicializa uma amostra acolhedora de hábitos alinhada à data atual.
    #[must_use]
    pub fn sample(today: NaiveDate) -> Self {
        let week_start = monday_of_week(today);
        let mut reading_dates = BTreeSet::new();
        let mut workout_dates = BTreeSet::new();
        let mut english_dates = BTreeSet::new();
        let mut focus_dates = BTreeSet::new();

        for back in 0..14_i64 {
            let d = today - Duration::days(back);
            if back % 2 == 0 || back < 4 {
                reading_dates.insert(d);
            }
            if back % 3 != 1 {
                workout_dates.insert(d);
            }
            if back != 2 && back != 6 {
                english_dates.insert(d);
            }
            if back < 6 || back % 2 == 1 {
                focus_dates.insert(d);
            }
        }

        Self {
            habits: vec![
                Habit {
                    id: EntityId::new_v7(),
                    title: "Leitura".to_string(),
                    subtitle: "20 páginas antes de dormir".to_string(),
                    color_index: 3,
                    weekly_goal: 6,
                    completed_dates: reading_dates,
                },
                Habit {
                    id: EntityId::new_v7(),
                    title: "Academia".to_string(),
                    subtitle: "Treino de força · 50 min".to_string(),
                    color_index: 0,
                    weekly_goal: 5,
                    completed_dates: workout_dates,
                },
                Habit {
                    id: EntityId::new_v7(),
                    title: "Estudar Inglês".to_string(),
                    subtitle: "Active recall e listening · 25 min".to_string(),
                    color_index: 2,
                    weekly_goal: 6,
                    completed_dates: english_dates,
                },
                Habit {
                    id: EntityId::new_v7(),
                    title: "Revisão Espaçada".to_string(),
                    subtitle: "Flashcards do dia".to_string(),
                    color_index: 4,
                    weekly_goal: 7,
                    completed_dates: focus_dates,
                },
            ],
            week_start,
            view_year: today.year(),
            view_month: today.month(),
            tab: HabitsTab::default(),
            new_title: String::new(),
            editing: None,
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

    /// Quantos hábitos foram concluídos hoje e o total acompanhado.
    #[must_use]
    pub fn today_progress(&self, today: NaiveDate) -> (usize, usize) {
        let done = self.habits.iter().filter(|h| h.is_done_on(today)).count();
        (done, self.habits.len())
    }

    /// Percentual médio do mês exibido (`0..=100`).
    #[must_use]
    pub fn monthly_overall_pct(&self, today: NaiveDate) -> u8 {
        overall_monthly_adherence_pct(&self.habits, self.view_year, self.view_month, today)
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
                self.week_start += Duration::days(i64::from(delta_weeks) * 7);
            }
            HabitsMessage::ShiftMonth(delta_months) => {
                let total =
                    self.view_year * 12 + (self.view_month.cast_signed() - 1) + delta_months;
                self.view_year = total.div_euclid(12);
                self.view_month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(1);
            }
            HabitsMessage::SetTab(tab) => self.tab = tab,
            HabitsMessage::NewTitleChanged(val) => self.new_title = val,
            HabitsMessage::EditHabit(target) => {
                let habit = target.and_then(|id| self.habits.iter().find(|h| h.id == id));
                self.editing = habit.map(|h| h.id);
                self.new_title = habit.map(Habit::entry_text).unwrap_or_default();
            }
            HabitsMessage::NewColorSelected(color) => {
                let editing = self.editing;
                if let Some(habit) = self.habits.iter_mut().find(|h| Some(h.id) == editing) {
                    habit.color_index = color;
                    self.dirty_habit_ids.insert(habit.id);
                }
            }
            HabitsMessage::CreateHabit => self.submit_entry(),
            HabitsMessage::RemoveHabit(id) => {
                if self.editing == Some(id) {
                    self.editing = None;
                    self.new_title.clear();
                }
                self.habits.retain(|h| h.id != id);
                self.dirty_habit_ids.remove(&id);
                self.deleted_habit_ids.insert(id);
            }
            HabitsMessage::RestoreHabit(habit) => {
                let id = habit.id;
                self.deleted_habit_ids.remove(&id);
                if !self.habits.iter().any(|h| h.id == id) {
                    self.habits.push(habit);
                }
                self.dirty_habit_ids.insert(id);
            }
        }
    }

    fn submit_entry(&mut self) {
        let Some(entry) = parse_habit_entry(&self.new_title) else {
            return;
        };
        let editing = self.editing.take();
        let id = if let Some(habit) = self.habits.iter_mut().find(|h| Some(h.id) == editing) {
            habit.title = entry.title;
            habit.subtitle = entry.detail;
            habit.weekly_goal = entry.weekly_goal;
            habit.id
        } else {
            let id = EntityId::new_v7();
            self.habits.push(Habit {
                id,
                title: entry.title,
                subtitle: entry.detail,
                color_index: self.habits.len() % CategoryColor::ALL.len(),
                weekly_goal: entry.weekly_goal,
                completed_dates: BTreeSet::new(),
            });
            id
        };
        self.dirty_habit_ids.insert(id);
        self.new_title.clear();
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
