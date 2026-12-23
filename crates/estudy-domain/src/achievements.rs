//! Medalhas, itens que elas rendem e a sequência de dias com proteção.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use chrono::{Days, NaiveDate};

use crate::ids::EntityId;

/// Dias ativos que rendem uma proteção.
pub const DAYS_PER_SHIELD: u32 = 7;
/// Proteções guardadas ao mesmo tempo.
pub const MAX_SHIELDS: u32 = 2;

/// O que o pet usa na cabeça.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Headwear {
    /// Flor na orelha.
    Flower,
    /// Touca de lã.
    WoolHat,
    /// Capelo de formatura.
    GradCap,
    /// Chapéu de palha.
    StrawHat,
    /// Fone de ouvido.
    Headphones,
}

/// Enfeite do Jardim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ornament {
    /// Lanterna.
    Lantern,
    /// Banco de madeira.
    Bench,
    /// Casinha de pássaro.
    Birdhouse,
    /// Laguinho.
    Pond,
}

/// Item ganho com uma medalha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Prize {
    /// Para o pet.
    Pet(Headwear),
    /// Para o Jardim.
    Garden(Ornament),
}

impl Prize {
    /// Todos os itens, os do pet primeiro.
    pub const ALL: [Self; 9] = [
        Self::Pet(Headwear::Flower),
        Self::Pet(Headwear::WoolHat),
        Self::Pet(Headwear::GradCap),
        Self::Pet(Headwear::StrawHat),
        Self::Pet(Headwear::Headphones),
        Self::Garden(Ornament::Lantern),
        Self::Garden(Ornament::Bench),
        Self::Garden(Ornament::Birdhouse),
        Self::Garden(Ornament::Pond),
    ];

    /// Chave gravada.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Pet(Headwear::Flower) => "flor",
            Self::Pet(Headwear::WoolHat) => "touca",
            Self::Pet(Headwear::GradCap) => "capelo",
            Self::Pet(Headwear::StrawHat) => "palha",
            Self::Pet(Headwear::Headphones) => "fone",
            Self::Garden(Ornament::Lantern) => "lanterna",
            Self::Garden(Ornament::Bench) => "banco",
            Self::Garden(Ornament::Birdhouse) => "casinha",
            Self::Garden(Ornament::Pond) => "lago",
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pet(Headwear::Flower) => "Flor na orelha",
            Self::Pet(Headwear::WoolHat) => "Touca de lã",
            Self::Pet(Headwear::GradCap) => "Capelo",
            Self::Pet(Headwear::StrawHat) => "Chapéu de palha",
            Self::Pet(Headwear::Headphones) => "Fone de ouvido",
            Self::Garden(Ornament::Lantern) => "Lanterna",
            Self::Garden(Ornament::Bench) => "Banco de madeira",
            Self::Garden(Ornament::Birdhouse) => "Casinha de pássaro",
            Self::Garden(Ornament::Pond) => "Laguinho",
        }
    }

    /// Medalha que rende o item.
    #[must_use]
    pub fn medal(self) -> Medal {
        let mut medals = Medal::ALL.into_iter();
        medals
            .find(|medal| medal.prize() == Some(self))
            .unwrap_or(Medal::FirstBlock)
    }
}

/// Área do app a que a medalha pertence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MedalArea {
    /// Foco.
    Focus,
    /// Estudos e anotações.
    Studies,
    /// Leitura.
    Reading,
    /// Tarefas.
    Tasks,
    /// Constância.
    Habits,
    /// Jardim.
    Garden,
}

/// Medalhas que dá para ganhar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Medal {
    /// Primeiro bloco de foco.
    FirstBlock,
    /// Dez blocos.
    TenBlocks,
    /// Cem blocos.
    HundredBlocks,
    /// Blocos de manhã cedo.
    BeforeSunrise,
    /// Cartões revisados.
    CardsOnTable,
    /// Assuntos firmes na memória.
    FirmTopics,
    /// Erros refeitos.
    LearnedFromErrors,
    /// Anotações ligadas.
    ConnectedNotes,
    /// Primeiro livro.
    FirstBook,
    /// Cinco livros.
    FullShelf,
    /// Páginas lidas.
    ThousandPages,
    /// Trechos guardados.
    Highlighter,
    /// Tudo o que estava marcado para o dia.
    RoundDay,
    /// Dias fechados.
    CleanDesk,
    /// Semanas revisadas.
    LookingBack,
    /// Entregas antes do prazo.
    NoRush,
    /// Sete dias seguidos.
    OneWeek,
    /// Trinta dias seguidos.
    OneMonth,
    /// Volta depois de uma pausa.
    WelcomeBack,
    /// Plantas no Jardim.
    HandsInSoil,
}

/// Texto e regra de uma medalha.
struct MedalInfo {
    key: &'static str,
    name: &'static str,
    ask: &'static str,
    needed: u32,
    area: MedalArea,
    prize: Option<Prize>,
}

const fn info(
    (key, name, ask): (&'static str, &'static str, &'static str),
    needed: u32,
    area: MedalArea,
    prize: Option<Prize>,
) -> MedalInfo {
    MedalInfo {
        key,
        name,
        ask,
        needed,
        area,
        prize,
    }
}

impl Medal {
    /// Todas, na ordem exibida.
    pub const ALL: [Self; 20] = [
        Self::FirstBlock,
        Self::TenBlocks,
        Self::HundredBlocks,
        Self::BeforeSunrise,
        Self::CardsOnTable,
        Self::FirmTopics,
        Self::LearnedFromErrors,
        Self::ConnectedNotes,
        Self::FirstBook,
        Self::FullShelf,
        Self::ThousandPages,
        Self::Highlighter,
        Self::RoundDay,
        Self::CleanDesk,
        Self::LookingBack,
        Self::NoRush,
        Self::OneWeek,
        Self::OneMonth,
        Self::WelcomeBack,
        Self::HandsInSoil,
    ];

    #[rustfmt::skip]
    const fn info(self) -> MedalInfo {
        use MedalArea::{Focus, Garden, Habits, Reading, Studies, Tasks};
        use Prize::{Garden as Yard, Pet};
        match self {
            Self::FirstBlock => info(("primeiro", "Primeiro bloco", "Terminar um bloco de foco"), 1, Focus, None),
            Self::TenBlocks => info(("dez", "Pegou o ritmo", "Terminar 10 blocos"), 10, Focus, Some(Pet(Headwear::Flower))),
            Self::HundredBlocks => info(("cem", "Cem blocos", "Terminar 100 blocos"), 100, Focus, Some(Pet(Headwear::Headphones))),
            Self::BeforeSunrise => info(("manha", "Antes do sol", "3 blocos antes das 9h"), 3, Focus, None),
            Self::CardsOnTable => info(("cartoes", "Cartas na mesa", "Revisar 100 cartões"), 100, Studies, None),
            Self::FirmTopics => info(("firme", "Assunto firme", "Firmar 10 assuntos"), 10, Studies, Some(Pet(Headwear::GradCap))),
            Self::LearnedFromErrors => info(("erros", "Aprendi com o erro", "Refazer 20 erros e acertar"), 20, Studies, None),
            Self::ConnectedNotes => info(("ligacoes", "Tudo se liga", "Fazer 25 ligações entre notas"), 25, Studies, None),
            Self::FirstBook => info(("livro", "Primeira página", "Terminar um livro"), 1, Reading, Some(Yard(Ornament::Lantern))),
            Self::FullShelf => info(("estante", "Prateleira cheia", "Terminar 5 livros"), 5, Reading, Some(Yard(Ornament::Bench))),
            Self::ThousandPages => info(("paginas", "Mil páginas", "Ler 1.000 páginas"), 1000, Reading, Some(Pet(Headwear::WoolHat))),
            Self::Highlighter => info(("trechos", "Marca-texto", "Guardar 30 trechos"), 30, Reading, None),
            Self::RoundDay => info(("redondo", "Dia redondo", "Fazer tudo o que marcou no dia"), 1, Tasks, None),
            Self::CleanDesk => info(("fechar", "Mesa limpa", "Fechar o dia 10 vezes"), 10, Tasks, None),
            Self::LookingBack => info(("revisao", "Olhar para trás", "Revisar 4 semanas"), 4, Tasks, Some(Yard(Ornament::Birdhouse))),
            Self::NoRush => info(("prazo", "Sem correria", "Entregar 10 tarefas antes do prazo"), 10, Tasks, None),
            Self::OneWeek => info(("sete", "Uma semana", "7 dias seguidos"), 7, Habits, None),
            Self::OneMonth => info(("trinta", "Um mês inteiro", "30 dias seguidos"), 30, Habits, Some(Pet(Headwear::StrawHat))),
            Self::WelcomeBack => info(("volta", "Bom te ver de novo", "Voltar depois de uma pausa"), 1, Habits, None),
            Self::HandsInSoil => info(("terra", "Mãos na terra", "Plantar 50 vezes"), 50, Garden, Some(Yard(Ornament::Pond))),
        }
    }

    /// Chave gravada.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.info().key
    }

    /// Medalha da chave gravada.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|medal| medal.key() == key)
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        self.info().name
    }

    /// O que ela pede.
    #[must_use]
    pub const fn ask(self) -> &'static str {
        self.info().ask
    }

    /// Quanto é preciso.
    #[must_use]
    pub const fn needed(self) -> u32 {
        self.info().needed
    }

    /// Área do app.
    #[must_use]
    pub const fn area(self) -> MedalArea {
        self.info().area
    }

    /// Item que vem junto.
    #[must_use]
    pub const fn prize(self) -> Option<Prize> {
        self.info().prize
    }
}

/// A sequência de dias, contada desde o primeiro dia ativo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DayStreak {
    /// Dias ativos na sequência de agora.
    pub current: u32,
    /// Maior sequência.
    pub best: u32,
    /// Proteções guardadas.
    pub shields: u32,
    /// Dias ativos já somados para a próxima proteção.
    pub toward_next: u32,
    /// Dias em branco cobertos por uma proteção.
    pub protected: BTreeSet<NaiveDate>,
    /// Vezes em que a pessoa voltou depois de perder a sequência.
    pub comebacks: u32,
}

impl DayStreak {
    /// Percorre os dias ativos até `today`.
    ///
    /// Um dia em branco gasta uma proteção: não conta nem quebra. Hoje em branco ainda
    /// não é um dia perdido.
    #[must_use]
    pub fn of(active: &BTreeSet<NaiveDate>, today: NaiveDate) -> Self {
        let mut streak = Self::default();
        let mut expected: Option<NaiveDate> = None;
        for day in active.range(..=today) {
            if let Some(expected) = expected {
                streak.skip(expected, *day);
            }
            streak.keep();
            expected = Some(*day + Days::new(1));
        }
        if let Some(expected) = expected {
            streak.skip(expected, today);
        }
        streak
    }

    /// Dias em branco de `from` até a véspera de `until`.
    fn skip(&mut self, from: NaiveDate, until: NaiveDate) {
        let mut day = from;
        while day < until && self.current > 0 {
            if self.shields == 0 {
                self.current = 0;
            } else {
                self.shields -= 1;
                self.protected.insert(day);
            }
            day = day + Days::new(1);
        }
    }

    fn keep(&mut self) {
        self.comebacks += u32::from(self.current == 0 && self.best > 0);
        self.current += 1;
        self.best = self.best.max(self.current);
        if self.shields < MAX_SHIELDS {
            self.toward_next += 1;
            if self.toward_next == DAYS_PER_SHIELD {
                self.toward_next = 0;
                self.shields += 1;
            }
        }
    }
}

/// O que as conquistas gravam: só o que o resto do app não guarda.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AchievementLog {
    /// Medalhas ganhas e o dia de cada uma.
    pub earned: BTreeMap<Medal, NaiveDate>,
    /// Dias com tarefa concluída ou revisão, que não deixam data em outro lugar.
    pub days: BTreeSet<NaiveDate>,
    /// Dias fechados.
    pub closed: BTreeSet<NaiveDate>,
    /// Segundas-feiras das semanas revisadas.
    pub reviewed: BTreeSet<NaiveDate>,
    /// Tarefas entregues antes do prazo.
    pub early: BTreeSet<EntityId>,
    /// Já houve um dia com tudo feito.
    pub round_day: bool,
    /// O que o pet está usando.
    pub worn: Option<Headwear>,
    /// O enfeite que está no Jardim.
    pub placed: Option<Ornament>,
}

fn join<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    let items: Vec<_> = items.into_iter().map(|item| item.to_string()).collect();
    items.join(",")
}

fn split<T: std::str::FromStr>(value: &str) -> impl Iterator<Item = T> + '_ {
    value.split(',').filter_map(|item| item.parse().ok())
}

impl AchievementLog {
    /// Se a medalha que rende o item já foi ganha.
    #[must_use]
    pub fn owns(&self, prize: Prize) -> bool {
        self.earned.contains_key(&prize.medal())
    }

    /// Se o item está em uso.
    #[must_use]
    pub fn uses(&self, prize: Prize) -> bool {
        match prize {
            Prize::Pet(item) => self.worn == Some(item),
            Prize::Garden(item) => self.placed == Some(item),
        }
    }

    /// Usa o item, ou o guarda se já estava em uso. Sem a medalha, nada muda.
    pub fn toggle(&mut self, prize: Prize) {
        if !self.owns(prize) {
            return;
        }
        let on = !self.uses(prize);
        match prize {
            Prize::Pet(item) => self.worn = on.then_some(item),
            Prize::Garden(item) => self.placed = on.then_some(item),
        }
    }

    /// Formato `chave=valor` por linha.
    #[must_use]
    pub fn to_text(&self) -> String {
        let earned = self.earned.iter();
        let using = Prize::ALL.into_iter().filter(|prize| self.uses(*prize));
        let mut text = String::new();
        for (key, value) in [
            (
                "earned",
                join(earned.map(|(medal, day)| format!("{}:{day}", medal.key()))),
            ),
            ("days", join(&self.days)),
            ("closed", join(&self.closed)),
            ("reviewed", join(&self.reviewed)),
            ("early", join(&self.early)),
            ("round", self.round_day.to_string()),
            ("using", join(using.map(Prize::key))),
        ] {
            let _ = writeln!(text, "{key}={value}");
        }
        text
    }

    /// Lê o formato de [`Self::to_text`]; o que não for reconhecido é ignorado.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut log = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "earned" => {
                    let medals = value.split(',').filter_map(|item| {
                        let (medal, day) = item.split_once(':')?;
                        Some((Medal::from_key(medal)?, day.parse().ok()?))
                    });
                    log.earned = medals.collect();
                }
                "days" => log.days = split(value).collect(),
                "closed" => log.closed = split(value).collect(),
                "reviewed" => log.reviewed = split(value).collect(),
                "early" => {
                    let ids = value.split(',').filter_map(|id| EntityId::parse(id).ok());
                    log.early = ids.collect();
                }
                "round" => log.round_day = value == "true",
                "using" => {
                    for prize in Prize::ALL {
                        if value.split(',').any(|item| item == prize.key()) {
                            log.toggle(prize);
                        }
                    }
                }
                _ => {}
            }
        }
        log
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn days(list: impl IntoIterator<Item = u32>) -> BTreeSet<NaiveDate> {
        list.into_iter().map(day).collect()
    }

    #[test]
    fn medals_and_prizes_have_stable_and_unique_keys() {
        let keys: BTreeSet<_> = Medal::ALL.into_iter().map(Medal::key).collect();
        assert_eq!(keys.len(), Medal::ALL.len());
        for medal in Medal::ALL {
            assert_eq!(Medal::from_key(medal.key()), Some(medal));
        }
        for prize in Prize::ALL {
            assert_eq!(prize.medal().prize(), Some(prize), "{prize:?}");
        }
    }

    #[test]
    fn seven_active_days_earn_a_shield_that_covers_a_blank_day() {
        let streak = DayStreak::of(&days((6..=10).chain(12..=14)), day(14));
        // Só cinco dias antes do branco: ainda não havia proteção.
        assert_eq!((streak.current, streak.comebacks), (3, 1));

        let streak = DayStreak::of(&days((4..=10).chain(12..=14)), day(14));
        assert_eq!((streak.current, streak.best), (10, 10));
        assert_eq!(streak.protected, days([11]));
        assert_eq!((streak.shields, streak.toward_next), (0, 3));
        assert_eq!(streak.comebacks, 0);
    }

    #[test]
    fn at_most_two_shields_are_kept() {
        let active = days(1..=20);
        let full = DayStreak::of(&active, day(20));
        assert_eq!((full.shields, full.toward_next), (2, 0));

        let used = DayStreak::of(&active, day(22));
        assert_eq!((used.current, used.shields), (20, 1));
        let gone = DayStreak::of(&active, day(24));
        assert_eq!((gone.current, gone.best, gone.shields), (0, 20, 0));
        assert_eq!(gone.protected, days([21, 22]));
    }

    #[test]
    fn a_blank_today_is_not_lost_yet_and_the_future_does_not_count() {
        let streak = DayStreak::of(&days([20, 21, 22, 25]), day(23));
        assert_eq!((streak.current, streak.best), (3, 3));
        assert_eq!(
            DayStreak::of(&BTreeSet::new(), day(23)),
            DayStreak::default()
        );
    }

    #[test]
    fn a_very_old_day_does_not_make_the_count_walk_every_day_since() {
        let old = NaiveDate::from_ymd_opt(1, 1, 1).unwrap();
        let streak = DayStreak::of(&[old, day(23)].into(), day(23));
        assert_eq!((streak.current, streak.comebacks), (1, 1));
    }

    #[test]
    fn the_log_is_read_back() {
        let mut log = AchievementLog {
            earned: [(Medal::TenBlocks, day(9)), (Medal::FirstBook, day(18))].into(),
            days: days([1, 2]),
            closed: days([2]),
            reviewed: days([14]),
            early: [EntityId::new_v7()].into(),
            round_day: true,
            ..AchievementLog::default()
        };
        log.toggle(Prize::Pet(Headwear::Flower));
        log.toggle(Prize::Garden(Ornament::Lantern));
        assert_eq!(AchievementLog::from_text(&log.to_text()), log);
        assert_eq!(
            AchievementLog::from_text("days=ontem\nlixo\nearned=nada:2026-12-01"),
            AchievementLog::default()
        );
    }

    #[test]
    fn only_earned_items_can_be_used() {
        let hat = Prize::Pet(Headwear::StrawHat);
        let mut log = AchievementLog::default();
        log.toggle(hat);
        assert_eq!(log.worn, None);
        log.earned.insert(Medal::OneMonth, day(30));
        log.toggle(hat);
        assert_eq!(log.worn, Some(Headwear::StrawHat));
        log.toggle(hat);
        assert_eq!(log.worn, None);
        // Item em uso gravado sem a medalha não vale.
        assert_eq!(AchievementLog::from_text("using=palha\n").worn, None);
    }
}
