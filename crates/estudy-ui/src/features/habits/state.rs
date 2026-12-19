//! Estado e transições do módulo de Hábitos.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{EntityId, Habit, overall_monthly_adherence_pct};
use estudy_ui_kit::Icon;
use std::collections::BTreeSet;

use crate::command_palette::{AppRoute, PaletteAction, PaletteCommand};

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
    /// Atualiza o título digitado para o novo hábito.
    NewTitleChanged(String),
    /// Atualiza a meta/descrição digitada para o novo hábito.
    NewSubtitleChanged(String),
    /// Cria um novo hábito na lista.
    CreateHabit,
    /// Abre ou fecha o formulário inline de criação de hábito.
    ToggleCreateForm,
    /// Seleciona o índice de cor para o novo hábito.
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
    /// Texto temporário para título de novo hábito.
    pub new_title: String,
    /// Texto temporário para descrição/meta de novo hábito.
    pub new_subtitle: String,
    /// Indica se o formulário inline de novo hábito está aberto no rodapé da grade.
    pub create_open: bool,
    /// Índice de cor (`0..7`) selecionado para o novo hábito.
    pub new_color_index: usize,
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
            new_title: String::new(),
            new_subtitle: String::new(),
            create_open: false,
            new_color_index: 5,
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
            HabitsMessage::NewTitleChanged(val) => self.new_title = val,
            HabitsMessage::NewSubtitleChanged(val) => self.new_subtitle = val,
            HabitsMessage::ToggleCreateForm => {
                self.create_open = !self.create_open;
                if self.create_open {
                    self.new_title.clear();
                    self.new_subtitle.clear();
                    self.new_color_index = self.habits.len() % 7;
                }
            }
            HabitsMessage::NewColorSelected(idx) => {
                self.new_color_index = idx % 7;
            }
            HabitsMessage::CreateHabit => {
                let title = self.new_title.trim().to_string();
                if title.is_empty() {
                    return;
                }
                let subtitle = if self.new_subtitle.trim().is_empty() {
                    "Rotina diária".to_string()
                } else {
                    self.new_subtitle.trim().to_string()
                };
                let new_id = EntityId::new_v7();
                let color_index = self.new_color_index;
                self.habits.push(Habit {
                    id: new_id,
                    title,
                    subtitle,
                    color_index,
                    weekly_goal: 5,
                    completed_dates: BTreeSet::new(),
                });
                self.dirty_habit_ids.insert(new_id);
                self.new_title.clear();
                self.new_subtitle.clear();
                self.create_open = false;
                self.new_color_index = (self.new_color_index + 1) % 7;
            }
            HabitsMessage::RemoveHabit(id) => {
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
                hint: format!("Hábito · {}", habit.subtitle),
                shortcut: None,
                icon: Icon::Flame,
                action: PaletteAction::Navigate(AppRoute::Habits),
            })
            .collect()
    }
}

/// Pílula resumida de hábito exposta pela API interna para a faixa superior da Home.
pub(crate) struct HabitHomePill<'a> {
    pub(crate) id: EntityId,
    pub(crate) title: &'a str,
    pub(crate) checked: bool,
    pub(crate) streak_days: u32,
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
                streak_days: habit.current_streak(today),
            })
            .collect()
    }
}

fn monday_of_week(date: NaiveDate) -> NaiveDate {
    let offset = i64::from(date.weekday().num_days_from_monday());
    date - Duration::days(offset)
}
