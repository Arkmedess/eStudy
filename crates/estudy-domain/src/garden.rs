//! Regras puras do Jardim: cada bloco de foco vira uma planta.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Days, NaiveDate, Timelike, Utc};

use crate::focus::{FocusDetails, FocusModality, FocusSessionDraft};
use crate::ids::EntityId;
use crate::rarity::Rarity;

/// Foco mínimo, em minutos, para um bloco interrompido deixar uma muda.
pub const SEEDLING_MINUTES: u32 = 5;

/// Família da planta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlantKind {
    /// Flor.
    Flower,
    /// Arbusto.
    Shrub,
    /// Árvore.
    Tree,
    /// Suculenta.
    Succulent,
}

impl PlantKind {
    /// Todas as famílias.
    pub const ALL: [Self; 4] = [Self::Flower, Self::Shrub, Self::Tree, Self::Succulent];

    /// Nome no singular.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flower => "Flor",
            Self::Shrub => "Arbusto",
            Self::Tree => "Árvore",
            Self::Succulent => "Suculenta",
        }
    }

    /// Nome no plural.
    #[must_use]
    pub const fn plural(self) -> &'static str {
        match self {
            Self::Flower => "Flores",
            Self::Shrub => "Arbustos",
            Self::Tree => "Árvores",
            Self::Succulent => "Suculentas",
        }
    }
}

/// Espécies que podem ser plantadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species {
    /// Margarida.
    Daisy,
    /// Tulipa.
    Tulip,
    /// Lavanda.
    Lavender,
    /// Girassol.
    Sunflower,
    /// Hortênsia.
    Hydrangea,
    /// Roseira.
    Rose,
    /// Ipê-amarelo.
    Ipe,
    /// Cerejeira.
    Cherry,
    /// Pinheiro.
    Pine,
    /// Limoeiro.
    Lemon,
    /// Cacto.
    Cactus,
    /// Rosa-de-pedra.
    Echeveria,
    /// Jabuticabeira.
    Jabuticaba,
    /// Glicínia.
    Wisteria,
    /// Bordo-japonês.
    Maple,
    /// Flor-da-lua.
    Moonflower,
    /// Árvore de Natal.
    Christmas,
    /// Guardiã da mata.
    Guardian,
    /// Flor-coroa.
    Crown,
    /// Árvore cósmica.
    Cosmic,
    /// Árvore-constelação.
    Constellation,
}

impl Species {
    /// Todas as espécies, na ordem do Herbário.
    pub const ALL: [Self; 21] = [
        Self::Daisy,
        Self::Echeveria,
        Self::Tulip,
        Self::Lavender,
        Self::Sunflower,
        Self::Hydrangea,
        Self::Rose,
        Self::Cactus,
        Self::Pine,
        Self::Ipe,
        Self::Cherry,
        Self::Lemon,
        Self::Jabuticaba,
        Self::Wisteria,
        Self::Maple,
        Self::Moonflower,
        Self::Christmas,
        Self::Guardian,
        Self::Crown,
        Self::Constellation,
        Self::Cosmic,
    ];

    /// Chave gravada no banco.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Daisy => "margarida",
            Self::Tulip => "tulipa",
            Self::Lavender => "lavanda",
            Self::Sunflower => "girassol",
            Self::Hydrangea => "hortensia",
            Self::Rose => "roseira",
            Self::Ipe => "ipe",
            Self::Cherry => "cerejeira",
            Self::Pine => "pinheiro",
            Self::Lemon => "limoeiro",
            Self::Cactus => "cacto",
            Self::Echeveria => "echeveria",
            Self::Jabuticaba => "jabuticabeira",
            Self::Wisteria => "glicinia",
            Self::Maple => "bordo",
            Self::Moonflower => "flor_da_lua",
            Self::Christmas => "arvore_natal",
            Self::Guardian => "guardia_mata",
            Self::Crown => "flor_coroa",
            Self::Cosmic => "arvore_cosmica",
            Self::Constellation => "arvore_constelacao",
        }
    }

    /// Espécie da chave gravada.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|species| species.key() == key)
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Daisy => "Margarida",
            Self::Tulip => "Tulipa",
            Self::Lavender => "Lavanda",
            Self::Sunflower => "Girassol",
            Self::Hydrangea => "Hortênsia",
            Self::Rose => "Roseira",
            Self::Ipe => "Ipê-amarelo",
            Self::Cherry => "Cerejeira",
            Self::Pine => "Pinheiro",
            Self::Lemon => "Limoeiro",
            Self::Cactus => "Cacto",
            Self::Echeveria => "Rosa-de-pedra",
            Self::Jabuticaba => "Jabuticabeira",
            Self::Wisteria => "Glicínia",
            Self::Maple => "Bordo-japonês",
            Self::Moonflower => "Flor-da-lua",
            Self::Christmas => "Árvore de Natal",
            Self::Guardian => "Guardiã da mata",
            Self::Crown => "Flor-coroa",
            Self::Cosmic => "Árvore cósmica",
            Self::Constellation => "Árvore-constelação",
        }
    }

    /// Família.
    #[must_use]
    pub const fn kind(self) -> PlantKind {
        match self {
            Self::Daisy
            | Self::Tulip
            | Self::Lavender
            | Self::Sunflower
            | Self::Moonflower
            | Self::Crown => PlantKind::Flower,
            Self::Hydrangea | Self::Rose => PlantKind::Shrub,
            Self::Ipe
            | Self::Cherry
            | Self::Pine
            | Self::Lemon
            | Self::Jabuticaba
            | Self::Wisteria
            | Self::Maple
            | Self::Christmas
            | Self::Guardian
            | Self::Cosmic
            | Self::Constellation => PlantKind::Tree,
            Self::Cactus | Self::Echeveria => PlantKind::Succulent,
        }
    }

    /// O que conquista a semente.
    #[must_use]
    pub const fn rule(self) -> &'static str {
        match self {
            Self::Daisy | Self::Echeveria => "primeira semente",
            Self::Tulip => "10 blocos concluídos",
            Self::Lavender => "5 blocos de leitura",
            Self::Sunflower => "3 blocos antes das 9h",
            Self::Hydrangea => "3 dias seguidos",
            Self::Rose => "5 dias na mesma semana",
            Self::Cactus => "um bloco depois das 21h",
            Self::Pine => "um bloco de 50 min",
            Self::Ipe => "25 h de foco somadas",
            Self::Cherry => "7 dias seguidos",
            Self::Lemon => "200 questões resolvidas",
            Self::Jabuticaba => "400 h de foco somadas",
            Self::Wisteria => "60 blocos concluídos",
            Self::Maple => "50 h de foco somadas",
            Self::Moonflower => "10 blocos depois das 21h",
            Self::Christmas => "7 dias no mesmo dezembro",
            Self::Guardian => "14 sementes conquistadas",
            Self::Crown => "30 dias seguidos",
            Self::Cosmic => "250 h de foco somadas",
            Self::Constellation => "100 h de foco somadas",
        }
    }

    /// Nome da forma que a planta toma no estágio, em quem tem mais de uma.
    #[must_use]
    pub const fn form(self, stage: Stage) -> Option<&'static str> {
        match (self, stage) {
            (Self::Constellation, Stage::Formed) => Some("Chorão"),
            (Self::Constellation, Stage::Full) => Some("Florida"),
            _ => None,
        }
    }

    /// Raridade, que decide o desenho e o movimento.
    #[must_use]
    pub const fn rarity(self) -> Rarity {
        match self {
            Self::Wisteria | Self::Maple | Self::Moonflower => Rarity::Rare,
            Self::Christmas | Self::Guardian | Self::Crown | Self::Cosmic | Self::Constellation => {
                Rarity::Legendary
            }
            _ => Rarity::Common,
        }
    }
}

/// Tamanho da planta, pelos minutos focados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    /// Menos de 15 minutos.
    Sprout,
    /// De 15 a 24.
    Young,
    /// De 25 a 49.
    Formed,
    /// 50 ou mais.
    Full,
}

impl Stage {
    /// Todos os estágios, do menor ao maior.
    pub const ALL: [Self; 4] = [Self::Sprout, Self::Young, Self::Formed, Self::Full];

    /// Estágio dos minutos focados.
    #[must_use]
    pub const fn of(minutes: u32) -> Self {
        match minutes {
            0..=14 => Self::Sprout,
            15..=24 => Self::Young,
            25..=49 => Self::Formed,
            _ => Self::Full,
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sprout => "Broto",
            Self::Young => "Jovem",
            Self::Formed => "Formada",
            Self::Full => "Plena",
        }
    }

    /// Faixa de minutos.
    #[must_use]
    pub const fn range(self) -> &'static str {
        match self {
            Self::Sprout => "até 14 min",
            Self::Young => "15 a 24 min",
            Self::Formed => "25 a 49 min",
            Self::Full => "50 min ou mais",
        }
    }
}

/// Bloco de foco do ponto de vista do Jardim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GardenBlock {
    /// Sessão de foco.
    pub id: EntityId,
    /// O que foi focado; `None` em bloco livre.
    pub title: Option<String>,
    /// Projeto ou matéria.
    pub area: Option<String>,
    /// Tarefa focada.
    pub task_id: Option<EntityId>,
    /// Matéria focada.
    pub subject_id: Option<EntityId>,
    /// Início, na hora local.
    pub started_at: DateTime<Utc>,
    /// Minutos focados, sem as pausas.
    pub minutes: u32,
    /// Parou antes do fim.
    pub interrupted: bool,
    /// Bloco de leitura.
    pub reading: bool,
    /// Questões feitas e acertos.
    pub questions: (u32, u32),
    /// Anotação do bloco.
    pub note: Option<String>,
    /// Semente usada.
    pub species: Species,
}

impl GardenBlock {
    /// Bloco recém-encerrado; `area` é o nome do projeto ou da matéria.
    #[must_use]
    pub fn from_session(session: &FocusSessionDraft, area: Option<String>) -> Self {
        Self {
            id: session.id,
            title: session.title.clone(),
            area,
            task_id: session.task_id,
            subject_id: session.subject_id,
            started_at: session.started_at,
            minutes: session.duration_minutes,
            interrupted: session.interrupted,
            reading: session.modality == FocusModality::Reading,
            questions: (session.questions_total, session.questions_right),
            note: session.note_capture.clone(),
            species: session.species,
        }
    }

    /// Acrescenta o que a pessoa contou depois do bloco.
    pub fn describe(&mut self, details: &FocusDetails) {
        self.reading = details.modality == FocusModality::Reading;
        self.questions = (details.questions_total, details.questions_right);
        self.note.clone_from(&details.note);
    }

    /// Dia em que o bloco começou.
    #[must_use]
    pub fn day(&self) -> NaiveDate {
        self.started_at.date_naive()
    }

    /// Se o bloco deixou planta.
    #[must_use]
    pub const fn grew(&self) -> bool {
        !self.interrupted || self.minutes >= SEEDLING_MINUTES
    }

    /// Tamanho da planta.
    #[must_use]
    pub const fn stage(&self) -> Stage {
        Stage::of(self.minutes)
    }
}

/// Espécie de um bloco antigo, gravado antes do Jardim: sempre a mesma para a mesma sessão.
#[must_use]
pub fn species_before_garden(id: EntityId) -> Species {
    const COMMON: [Species; 4] = [
        Species::Daisy,
        Species::Echeveria,
        Species::Tulip,
        Species::Sunflower,
    ];
    let sum = id.to_string().bytes().fold(0_usize, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(usize::from(byte))
    });
    COMMON[sum % COMMON.len()]
}

/// Quanto falta para uma semente: o que já foi feito e o necessário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// Feito, nunca acima do necessário.
    pub done: u32,
    /// Necessário.
    pub needed: u32,
}

impl Progress {
    fn new(done: usize, needed: u32) -> Self {
        let done = u32::try_from(done).unwrap_or(u32::MAX);
        Self {
            done: done.min(needed),
            needed,
        }
    }

    /// Se a semente já é da pessoa.
    #[must_use]
    pub const fn earned(self) -> bool {
        self.done >= self.needed
    }
}

/// Retrato do histórico, usado nas conquistas e no ritmo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GardenStats {
    /// Blocos levados até o fim.
    pub finished: usize,
    /// Blocos interrompidos.
    pub interrupted: usize,
    /// Minutos focados, contando os interrompidos.
    pub minutes: u32,
    /// Maior sequência de dias.
    pub best_streak: usize,
    /// Sequência que chega até hoje ou ontem.
    pub streak: usize,
    readings: usize,
    early: usize,
    late: usize,
    long: usize,
    questions: u32,
    best_week: usize,
    best_december: usize,
    /// Dias com bloco no dezembro mais recente.
    pub last_december: usize,
}

impl GardenStats {
    /// Percorre o histórico.
    #[must_use]
    pub fn of(blocks: &[GardenBlock], today: NaiveDate) -> Self {
        let mut stats = Self::default();
        let mut days = BTreeSet::new();
        for block in blocks {
            stats.minutes += block.minutes;
            stats.questions += block.questions.0;
            if block.interrupted {
                stats.interrupted += 1;
                continue;
            }
            let hour = block.started_at.hour();
            stats.finished += 1;
            stats.readings += usize::from(block.reading);
            stats.early += usize::from((4..9).contains(&hour));
            stats.late += usize::from(hour >= 21);
            stats.long += usize::from(block.minutes >= 50);
            days.insert(block.day());
        }
        (stats.best_streak, stats.streak) = streaks(&days, today);
        let mut weeks: BTreeMap<(i32, u32), usize> = BTreeMap::new();
        for day in &days {
            let week = day.iso_week();
            *weeks.entry((week.year(), week.week())).or_default() += 1;
        }
        stats.best_week = weeks.into_values().max().unwrap_or(0);
        let mut decembers: BTreeMap<i32, usize> = BTreeMap::new();
        for day in days.iter().filter(|day| day.month() == 12) {
            *decembers.entry(day.year()).or_default() += 1;
        }
        stats.last_december = decembers.values().next_back().copied().unwrap_or(0);
        stats.best_december = decembers.into_values().max().unwrap_or(0);
        stats
    }

    /// Andamento da conquista de uma espécie.
    #[must_use]
    pub fn progress(&self, species: Species) -> Progress {
        let hours = usize::try_from(self.minutes / 60).unwrap_or(usize::MAX);
        let questions = usize::try_from(self.questions).unwrap_or(usize::MAX);
        let (done, needed) = match species {
            Species::Daisy | Species::Echeveria => (1, 1),
            Species::Tulip => (self.finished, 10),
            Species::Lavender => (self.readings, 5),
            Species::Sunflower => (self.early, 3),
            Species::Hydrangea => (self.best_streak, 3),
            Species::Rose => (self.best_week, 5),
            Species::Cactus => (self.late, 1),
            Species::Pine => (self.long, 1),
            Species::Ipe => (hours, 25),
            Species::Cherry => (self.best_streak, 7),
            Species::Lemon => (questions, 200),
            Species::Jabuticaba => (hours, 400),
            Species::Wisteria => (self.finished, 60),
            Species::Maple => (hours, 50),
            Species::Moonflower => (self.late, 10),
            Species::Christmas => (self.best_december, 7),
            Species::Guardian => (self.gathered(), 14),
            Species::Crown => (self.best_streak, 30),
            Species::Cosmic => (hours, 250),
            Species::Constellation => (hours, 100),
        };
        Progress::new(done, needed)
    }

    /// Sementes comuns e raras já conquistadas.
    fn gathered(&self) -> usize {
        Species::ALL
            .into_iter()
            .filter(|species| species.rarity() != Rarity::Legendary)
            .filter(|species| self.progress(*species).earned())
            .count()
    }

    /// Semente ainda não conquistada que está mais perto.
    #[must_use]
    pub fn almost(&self) -> Option<(Species, Progress)> {
        Species::ALL
            .into_iter()
            .map(|species| (species, self.progress(species)))
            .filter(|(_, progress)| !progress.earned())
            .max_by_key(|(_, progress)| progress.done * 1000 / progress.needed)
    }
}

/// Maior sequência de dias e a que ainda está de pé.
fn streaks(days: &BTreeSet<NaiveDate>, today: NaiveDate) -> (usize, usize) {
    let (mut best, mut run) = (0, 0);
    let mut last: Option<NaiveDate> = None;
    for day in days {
        run = match last {
            Some(previous) if previous + Days::new(1) == *day => run + 1,
            _ => 1,
        };
        best = best.max(run);
        last = Some(*day);
    }
    let alive = last.is_some_and(|day| day + Days::new(1) >= today);
    (best, if alive { run } else { 0 })
}

/// Separa o que já está no canteiro das mudas à espera no viveiro.
///
/// A muda sai do viveiro quando um bloco posterior chega ao fim. Espera a ordem de início.
#[must_use]
pub fn split_nursery(blocks: &[GardenBlock]) -> (Vec<&GardenBlock>, Vec<&GardenBlock>) {
    let last_finished = blocks
        .iter()
        .filter(|block| !block.interrupted)
        .map(|block| block.started_at)
        .max();
    blocks
        .iter()
        .filter(|block| block.grew())
        .partition(|block| {
            !block.interrupted || last_finished.is_some_and(|end| end > block.started_at)
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn block(day: u32, hour: u32, minutes: u32) -> GardenBlock {
        GardenBlock {
            id: EntityId::new_v7(),
            title: None,
            area: None,
            task_id: None,
            subject_id: None,
            started_at: Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap(),
            minutes,
            interrupted: false,
            reading: false,
            questions: (0, 0),
            note: None,
            species: Species::Daisy,
        }
    }

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn keys_go_back_to_the_same_species() {
        for species in Species::ALL {
            assert_eq!(Species::from_key(species.key()), Some(species));
        }
        assert_eq!(Species::from_key("samambaia"), None);
    }

    #[test]
    fn the_constellation_tree_has_two_forms_and_the_others_only_one() {
        let forms = Stage::ALL.map(|stage| Species::Constellation.form(stage));
        assert_eq!(forms, [None, None, Some("Chorão"), Some("Florida")]);
        assert!(
            Stage::ALL
                .iter()
                .all(|s| Species::Cosmic.form(*s).is_none())
        );
    }

    #[test]
    fn the_plant_grows_with_the_focused_minutes() {
        let stages = [0, 14, 15, 24, 25, 49, 50, 120].map(Stage::of);
        assert_eq!(
            stages,
            [
                Stage::Sprout,
                Stage::Sprout,
                Stage::Young,
                Stage::Young,
                Stage::Formed,
                Stage::Formed,
                Stage::Full,
                Stage::Full,
            ]
        );
    }

    #[test]
    fn a_new_garden_starts_with_two_seeds() {
        let stats = GardenStats::of(&[], day(23));
        let owned: Vec<_> = Species::ALL
            .into_iter()
            .filter(|species| stats.progress(*species).earned())
            .collect();
        assert_eq!(owned, [Species::Daisy, Species::Echeveria]);
    }

    #[test]
    fn history_earns_seeds() {
        let mut blocks: Vec<_> = (14..=18).map(|d| block(d, 8, 25)).collect();
        blocks.push(block(18, 22, 50));
        let stats = GardenStats::of(&blocks, day(19));
        for earned in [
            Species::Sunflower,
            Species::Hydrangea,
            Species::Rose,
            Species::Cactus,
            Species::Pine,
        ] {
            assert!(stats.progress(earned).earned(), "{earned:?}");
        }
        assert_eq!(
            stats.progress(Species::Cherry),
            Progress { done: 5, needed: 7 }
        );
        assert_eq!((stats.best_streak, stats.streak), (5, 5));
        assert_eq!(GardenStats::of(&blocks, day(21)).streak, 0);
    }

    #[test]
    fn december_days_count_only_inside_the_same_year() {
        let mut blocks: Vec<_> = (1..=5).map(|d| block(d, 10, 25)).collect();
        let mut earlier = block(20, 10, 25);
        earlier.started_at = Utc.with_ymd_and_hms(2025, 12, 20, 10, 0, 0).unwrap();
        blocks.push(earlier);
        let stats = GardenStats::of(&blocks, day(5));
        let tree = |stats: &GardenStats| stats.progress(Species::Christmas).done;
        assert_eq!((tree(&stats), stats.last_december), (5, 5));

        blocks.extend((6..=7).map(|d| block(d, 10, 25)));
        let stats = GardenStats::of(&blocks, day(7));
        assert!(stats.progress(Species::Christmas).earned());
    }

    #[test]
    fn the_guardian_waits_for_the_other_seeds() {
        let guardian = |stats: &GardenStats| stats.progress(Species::Guardian).done;
        assert_eq!(guardian(&GardenStats::of(&[], day(1))), 2);
        let everything = GardenStats {
            finished: 60,
            minutes: 60 * 60,
            best_streak: 7,
            readings: 5,
            early: 3,
            late: 10,
            long: 1,
            questions: 200,
            best_week: 7,
            ..GardenStats::default()
        };
        assert!(everything.progress(Species::Guardian).earned());
        assert!(!everything.progress(Species::Crown).earned());
    }

    #[test]
    fn interrupted_blocks_count_minutes_but_no_block() {
        let mut stopped = block(20, 8, 40);
        stopped.interrupted = true;
        let stats = GardenStats::of(&[stopped], day(20));
        assert_eq!((stats.minutes, stats.finished, stats.streak), (40, 0, 0));
    }

    #[test]
    fn a_seedling_waits_for_the_next_finished_block() {
        let mut seedling = block(20, 8, 12);
        seedling.interrupted = true;
        let mut too_short = block(20, 9, 4);
        too_short.interrupted = true;
        let mut blocks = vec![seedling, too_short];
        let (planted, nursery) = split_nursery(&blocks);
        assert_eq!((planted.len(), nursery.len()), (0, 1));

        blocks.push(block(20, 10, 25));
        let (planted, nursery) = split_nursery(&blocks);
        assert_eq!((planted.len(), nursery.len()), (2, 0));
    }
}
