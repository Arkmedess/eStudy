//! Conquistas: medalhas, sequência e o que elas rendem.

use estudy_app::{Achievements, AchievementsService, Look};
use estudy_art::{PetPlace, PetPrefs, lone_ornament};
use estudy_domain::{Medal, MedalArea, Prize};

use super::{Core, Failure, FailureKind, days_from, wall};

/// Item que uma medalha rende.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrizeItem {
    /// Nome curto, para [`Core::toggle_prize`].
    pub key: String,
    /// Nome.
    pub name: String,
    /// Vai no pet; senão, no Jardim.
    pub on_pet: bool,
    /// Já é da pessoa.
    pub owned: bool,
    /// Em uso.
    pub used: bool,
    /// Medalha que o rende.
    pub medal: String,
}

/// Uma medalha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MedalItem {
    /// Nome curto.
    pub key: String,
    /// Nome.
    pub name: String,
    /// O que ela pede.
    pub ask: String,
    /// Quanto já foi feito, sem passar do pedido.
    pub done: u32,
    /// Quanto ela pede.
    pub needed: u32,
    /// Há quantos dias foi ganha.
    pub days_ago: Option<i32>,
    /// Área: foco, estudos, leitura, tarefas, hábitos e jardim, nesta ordem.
    pub area: u32,
    /// Nome do item que ela rende.
    pub prize: Option<String>,
}

/// O que a tela Conquistas mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MedalsPage {
    /// Todas, na ordem do computador.
    pub medals: Vec<MedalItem>,
    /// Itens do pet e do Jardim.
    pub prizes: Vec<PrizeItem>,
    /// Dias seguidos agora.
    pub streak: u32,
    /// O melhor até hoje.
    pub best: u32,
    /// Proteções guardadas.
    pub shields: u32,
    /// As últimas cinco semanas, do dia mais antigo a hoje: 0 vazio, 1 ativo, 2 protegido.
    pub days: Vec<u8>,
}

impl Core {
    /// Medalhas, sequência e itens; entrega o que já foi alcançado.
    pub fn medals(&self, now: i64) -> Result<MedalsPage, Failure> {
        let now = wall(now)?;
        let (seen, _) = AchievementsService::review(&self.lock().0, now)?;
        let today = now.date_naive();
        let mark = |back: u64| {
            let day = today - chrono::Days::new(back);
            if seen.active.contains(&day) {
                1
            } else {
                u8::from(seen.streak.protected.contains(&day)) * 2
            }
        };
        Ok(MedalsPage {
            medals: Medal::ALL
                .into_iter()
                .map(|medal| item(&seen, medal, today))
                .collect(),
            prizes: Prize::ALL
                .into_iter()
                .map(|prize| prize_item(&seen, prize))
                .collect(),
            streak: seen.streak.current,
            best: seen.streak.best,
            shields: seen.streak.shields,
            days: (0..35).rev().map(mark).collect(),
        })
    }

    /// Entrega as medalhas recém-alcançadas e devolve o nome delas.
    pub fn new_medals(&self, now: i64) -> Result<Vec<String>, Failure> {
        let (_, new) = AchievementsService::review(&self.lock().0, wall(now)?)?;
        Ok(new.iter().map(|medal| medal.label().to_string()).collect())
    }

    /// Usa um item ganho ou o guarda.
    pub fn toggle_prize(&self, key: String, now: i64) -> Result<(), Failure> {
        let prize = prize(&key)?;
        Ok(AchievementsService::toggle(
            &self.lock().0,
            prize,
            wall(now)?,
        )?)
    }

    /// Desenho do item: o enfeite, ou o pet com o chapéu.
    pub fn prize_art(&self, key: String) -> Result<String, Failure> {
        let head = match prize(&key)? {
            Prize::Garden(ornament) => return Ok(lone_ornament(ornament)),
            Prize::Pet(head) => head,
        };
        let mut pet = PetPrefs::from_text(&Look::load(&self.lock().0)?.pet);
        pet.shown = true;
        let mut look = pet.choice.at(PetPlace::Home).unwrap_or(pet.choice.look);
        look.head = Some(head);
        Ok(super::garden::still_pet(look))
    }
}

fn prize(key: &str) -> Result<Prize, Failure> {
    let found = Prize::ALL.into_iter().find(|prize| prize.key() == key);
    found.ok_or_else(|| Failure {
        kind: FailureKind::NotFound,
        message: "item não encontrado".to_string(),
    })
}

fn item(seen: &Achievements, medal: Medal, today: chrono::NaiveDate) -> MedalItem {
    let earned = seen.log.earned.get(&medal).copied();
    MedalItem {
        key: medal.key().to_string(),
        name: medal.label().to_string(),
        ask: medal.ask().to_string(),
        done: seen.done(medal),
        needed: medal.needed(),
        days_ago: days_from(today, earned).map(|days| -days),
        area: match medal.area() {
            MedalArea::Focus => 0,
            MedalArea::Studies => 1,
            MedalArea::Reading => 2,
            MedalArea::Tasks => 3,
            MedalArea::Habits => 4,
            MedalArea::Garden => 5,
        },
        prize: medal.prize().map(|prize| prize.label().to_string()),
    }
}

fn prize_item(seen: &Achievements, prize: Prize) -> PrizeItem {
    PrizeItem {
        key: prize.key().to_string(),
        name: prize.label().to_string(),
        on_pet: matches!(prize, Prize::Pet(_)),
        owned: seen.log.owns(prize),
        used: seen.log.uses(prize),
        medal: prize.medal().label().to_string(),
    }
}
