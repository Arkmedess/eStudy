//! O que a tela de Conquistas mostra e o que ela muda.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use estudy_domain::{AchievementLog, DayStreak, Medal, Prize};

/// Abas da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AchievementsTab {
    /// Quem estuda e o que já construiu.
    #[default]
    Profile,
    /// Medalhas.
    Medals,
    /// Dias seguidos e proteções.
    Streak,
    /// Itens do pet e do Jardim.
    Items,
}

/// Quais medalhas aparecem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MedalFilter {
    /// Todas.
    #[default]
    All,
    /// Só as ganhas.
    Earned,
    /// Só as que faltam, a mais perto primeiro.
    Missing,
}

/// Mensagens da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AchievementsMessage {
    /// Troca de aba.
    SetTab(AchievementsTab),
    /// Troca o filtro das medalhas.
    SetFilter(MedalFilter),
    /// Mostra os detalhes de uma medalha.
    Select(Medal),
    /// Mostra a medalha na aba delas, vindo de outra.
    Open(Medal),
    /// Usa um item ou o guarda.
    ToggleItem(Prize),
}

/// Quanto já foi feito de cada medalha; quem não aparece está em zero.
pub type Tally = BTreeMap<Medal, u32>;

/// Estado das Conquistas.
#[derive(Debug, Clone, Default)]
pub struct AchievementsState {
    /// Aba aberta.
    pub tab: AchievementsTab,
    /// Filtro das medalhas.
    pub filter: MedalFilter,
    /// Medalha escolhida; sem escolha, vale a que está mais perto.
    pub selected: Option<Medal>,
    /// O que fica gravado.
    pub log: AchievementLog,
    /// Andamento de cada medalha.
    pub tally: Tally,
    /// Dias com alguma atividade.
    pub active: BTreeSet<NaiveDate>,
    /// Sequência de agora.
    pub streak: DayStreak,
}

impl AchievementsState {
    /// Aplica uma mensagem da tela.
    pub fn update(&mut self, message: AchievementsMessage) {
        match message {
            AchievementsMessage::SetTab(tab) => self.tab = tab,
            AchievementsMessage::SetFilter(filter) => self.filter = filter,
            AchievementsMessage::Select(medal) => self.selected = Some(medal),
            AchievementsMessage::Open(medal) => {
                self.selected = Some(medal);
                self.tab = AchievementsTab::Medals;
            }
            AchievementsMessage::ToggleItem(prize) => self.log.toggle(prize),
        }
    }

    /// Entrega as medalhas que o andamento já alcança e devolve as novas.
    pub fn award(&mut self, today: NaiveDate) -> Vec<Medal> {
        let reached = |medal: &Medal| self.tally.get(medal).copied() >= Some(medal.needed());
        let new: Vec<_> = Medal::ALL
            .into_iter()
            .filter(|medal| !self.has(*medal) && reached(medal))
            .collect();
        self.log
            .earned
            .extend(new.iter().map(|medal| (*medal, today)));
        new
    }

    /// Se a medalha já foi ganha.
    #[must_use]
    pub fn has(&self, medal: Medal) -> bool {
        self.log.earned.contains_key(&medal)
    }

    /// Quanto já foi feito, sem passar do que ela pede.
    #[must_use]
    pub fn done(&self, medal: Medal) -> u32 {
        if self.has(medal) {
            return medal.needed();
        }
        let done = self.tally.get(&medal).copied().unwrap_or(0);
        done.min(medal.needed())
    }

    /// Andamento de 0 a 1.
    #[must_use]
    pub fn ratio(&self, medal: Medal) -> f32 {
        let part = |n: u32| f32::from(u16::try_from(n).unwrap_or(u16::MAX));
        part(self.done(medal)) / part(medal.needed())
    }

    /// As medalhas que faltam, a mais perto primeiro.
    #[must_use]
    pub fn missing(&self) -> Vec<Medal> {
        let mut missing: Vec<_> = Medal::ALL.into_iter().filter(|m| !self.has(*m)).collect();
        missing.sort_by_key(|medal| Reverse(self.done(*medal) * 1000 / medal.needed()));
        missing
    }

    /// As medalhas do filtro escolhido.
    #[must_use]
    pub fn shown(&self) -> Vec<Medal> {
        let mut all = Medal::ALL.to_vec();
        match self.filter {
            MedalFilter::All => all,
            MedalFilter::Earned => {
                all.retain(|medal| self.has(*medal));
                all
            }
            MedalFilter::Missing => self.missing(),
        }
    }

    /// Medalha em detalhe.
    #[must_use]
    pub fn current(&self) -> Medal {
        let nearest = || self.missing().first().copied();
        self.selected.or_else(nearest).unwrap_or(Medal::FirstBlock)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()
    }

    #[test]
    fn a_medal_is_given_once_and_stays_when_the_count_drops() {
        let mut state = AchievementsState {
            tally: [(Medal::FirstBlock, 1), (Medal::TenBlocks, 9)].into(),
            ..AchievementsState::default()
        };
        assert_eq!(state.award(today()), [Medal::FirstBlock]);
        assert_eq!(state.award(today()), []);
        state.tally.clear();
        assert_eq!(state.done(Medal::FirstBlock), 1);
        assert_eq!(state.done(Medal::TenBlocks), 0);
    }

    #[test]
    fn the_missing_filter_starts_with_the_nearest_one() {
        let mut state = AchievementsState {
            tally: [
                (Medal::FirstBlock, 3),
                (Medal::TenBlocks, 4),
                (Medal::ThousandPages, 742),
            ]
            .into(),
            ..AchievementsState::default()
        };
        state.award(today());
        state.update(AchievementsMessage::SetFilter(MedalFilter::Missing));
        assert_eq!(state.shown()[..2], [Medal::ThousandPages, Medal::TenBlocks]);
        assert_eq!(state.shown().len(), 19);
        assert_eq!(state.current(), Medal::ThousandPages);
        state.update(AchievementsMessage::SetFilter(MedalFilter::Earned));
        assert_eq!(state.shown(), [Medal::FirstBlock]);
        assert!(state.ratio(Medal::ThousandPages) < 1.0);
    }
}
