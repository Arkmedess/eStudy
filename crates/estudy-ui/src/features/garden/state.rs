//! Estado do Jardim e o que ele mostra em cada período.

use std::collections::BTreeSet;

use chrono::{DateTime, Datelike, Days, Months, NaiveDate, Utc};
use estudy_domain::{EntityId, GardenBlock, GardenStats, Rarity, Species, Stage, split_nursery};
use estudy_ui_kit::{BedPlant, CategoryColor, GardenBed, GardenSpan, GardenTouch, Soil};

use crate::shared::{month_name_pt, weekday_full_pt};

/// Canteiros no dia e na faixa de cada dia da semana.
const DAY_BEDS: usize = 12;
const WEEK_PLANTS: usize = 8;
const MONTH_PLANTS: usize = 4;
const YEAR_PLANTS: u32 = 16;
/// Minutos que cada planta do ano representa.
const MINUTES_PER_SAMPLE: u32 = 132;

/// Abas do Jardim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GardenTab {
    /// O jardim em si.
    #[default]
    Garden,
    /// As espécies.
    Herbarium,
    /// Quando e quanto se foca.
    Rhythm,
}

/// Prateleira do Herbário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HerbariumShelf {
    /// As comuns.
    Common,
    /// As raras e as lendárias.
    Special,
}

impl HerbariumShelf {
    /// As duas, na ordem da tela.
    pub const ALL: [Self; 2] = [Self::Common, Self::Special];

    /// Onde a espécie fica.
    #[must_use]
    pub fn of(species: Species) -> Self {
        if species.rarity() == Rarity::Common {
            Self::Common
        } else {
            Self::Special
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Common => "Comuns",
            Self::Special => "Raras e lendárias",
        }
    }
}

/// Mensagens da fatia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GardenMessage {
    /// Troca de aba.
    SetTab(GardenTab),
    /// Troca o período da cena e volta para hoje.
    SetSpan(GardenSpan),
    /// Período anterior.
    Older,
    /// Período seguinte.
    Newer,
    /// Clique na cena.
    Touch(GardenTouch),
    /// Escolhe um bloco pela lista.
    Select(EntityId),
    /// Usa a espécie no próximo bloco.
    ChooseSeed(Species),
    /// Abre a ficha da espécie no Herbário.
    OpenSpecies(Species),
    /// Mostra outra forma da espécie aberta no Herbário.
    ShowForm(Stage),
    /// Troca a prateleira do Herbário.
    OpenShelf(HerbariumShelf),
    /// Texto de "No que você vai focar?".
    DraftChanged(String),
    /// Começa um bloco com o texto digitado.
    Plant,
    /// Foca de novo no mesmo assunto.
    FocusAgain(EntityId),
    /// Abre a tarefa, a matéria ou o livro do bloco.
    Open(EntityId),
    /// Mostra o bloco em andamento.
    ShowFocus,
}

/// O que o Jardim pede aos outros módulos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GardenRequest {
    /// Trocar a semente do próximo bloco.
    Seed(Species),
    /// Começar um bloco; sem texto, segue o alvo sugerido.
    Plant(Option<String>),
    /// Repetir o assunto deste bloco.
    FocusAgain(EntityId),
    /// Abrir o que foi focado neste bloco.
    Open(EntityId),
    /// Ir para a tela de Foco.
    ShowFocus,
}

/// Dias mostrados na cena.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Period {
    pub(super) first: NaiveDate,
    pub(super) last: NaiveDate,
    pub(super) label: String,
}

impl Period {
    pub(super) fn holds(&self, day: NaiveDate) -> bool {
        (self.first..=self.last).contains(&day)
    }
}

/// Estado completo do Jardim.
#[derive(Debug, Clone)]
pub struct GardenState {
    /// Todos os blocos de foco, em ordem de início.
    pub blocks: Vec<GardenBlock>,
    /// Aba aberta.
    pub tab: GardenTab,
    /// Período da cena.
    pub span: GardenSpan,
    /// Quantos períodos antes do atual.
    pub back: u32,
    /// Bloco escolhido; sem escolha, vale o último.
    pub selected: Option<EntityId>,
    /// O pet foi chamado até a planta escolhida.
    pub follow: bool,
    /// Espécie aberta no Herbário; sem escolha, vale a próxima semente.
    pub species: Option<Species>,
    /// Prateleira aberta no Herbário; sem escolha, a da ficha.
    pub shelf: Option<HerbariumShelf>,
    /// Forma mostrada na ficha; sem escolha, a plena.
    pub form: Option<Stage>,
    /// Texto de "No que você vai focar?".
    pub draft: String,
}

impl Default for GardenState {
    fn default() -> Self {
        Self {
            blocks: Vec::new(),
            tab: GardenTab::Garden,
            span: GardenSpan::Day,
            back: 0,
            selected: None,
            follow: false,
            species: None,
            shelf: None,
            form: None,
            draft: String::new(),
        }
    }
}

impl GardenState {
    /// Atualiza o Jardim; devolve o que precisa acontecer fora dele.
    pub fn update(&mut self, message: GardenMessage, today: NaiveDate) -> Option<GardenRequest> {
        match message {
            GardenMessage::SetTab(tab) => self.tab = tab,
            GardenMessage::SetSpan(span) => {
                self.span = span;
                self.back = 0;
                self.follow = false;
            }
            GardenMessage::Older => {
                if self.has_older(today) {
                    self.back += 1;
                    self.follow = false;
                }
            }
            GardenMessage::Newer => {
                self.back = self.back.saturating_sub(1);
                self.follow = false;
            }
            GardenMessage::Touch(GardenTouch::Plant(index)) => {
                self.selected = self.blocks.get(index).map(|block| block.id);
                self.follow = true;
            }
            GardenMessage::Touch(GardenTouch::Nursery) => {
                self.selected = self.nursery().last().map(|block| block.id);
                self.follow = false;
            }
            GardenMessage::Select(id) => {
                self.selected = Some(id);
                self.follow = true;
            }
            GardenMessage::ChooseSeed(species) => {
                let earned = GardenStats::of(&self.blocks, today)
                    .progress(species)
                    .earned();
                return earned.then_some(GardenRequest::Seed(species));
            }
            GardenMessage::OpenShelf(row) => self.shelf = Some(row),
            GardenMessage::ShowForm(stage) => self.form = Some(stage),
            GardenMessage::OpenSpecies(species) => {
                self.form = None;
                self.species = Some(species);
                self.shelf = Some(HerbariumShelf::of(species));
                self.tab = GardenTab::Herbarium;
            }
            GardenMessage::DraftChanged(text) => self.draft = text,
            GardenMessage::Plant | GardenMessage::Touch(GardenTouch::Next) => return self.plant(),
            GardenMessage::FocusAgain(id) => return Some(GardenRequest::FocusAgain(id)),
            GardenMessage::Open(id) => return Some(GardenRequest::Open(id)),
            GardenMessage::ShowFocus => return Some(GardenRequest::ShowFocus),
        }
        None
    }

    #[allow(clippy::unnecessary_wraps)]
    fn plant(&mut self) -> Option<GardenRequest> {
        let draft = std::mem::take(&mut self.draft);
        let title = draft.trim();
        Some(GardenRequest::Plant(
            (!title.is_empty()).then(|| title.to_string()),
        ))
    }

    /// Acrescenta um bloco recém-encerrado e o destaca, já no canteiro de hoje.
    pub fn grow(&mut self, block: GardenBlock) {
        if block.grew() {
            self.selected = Some(block.id);
            self.back = 0;
            self.follow = false;
        }
        self.blocks.push(block);
    }

    /// Bloco em destaque.
    #[must_use]
    pub fn current(&self) -> Option<&GardenBlock> {
        let chosen = self
            .selected
            .and_then(|id| self.blocks.iter().find(|block| block.id == id));
        chosen.or_else(|| self.blocks.iter().rev().find(|block| block.grew()))
    }

    /// Mudas à espera de um bloco concluído.
    #[must_use]
    pub fn nursery(&self) -> Vec<&GardenBlock> {
        split_nursery(&self.blocks).1
    }

    /// Plantas dos canteiros, com a posição de cada uma em `blocks`.
    fn planted(&self) -> Vec<(usize, &GardenBlock)> {
        let waiting: BTreeSet<EntityId> = self.nursery().iter().map(|block| block.id).collect();
        self.blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.grew() && !waiting.contains(&block.id))
            .collect()
    }

    /// Plantas de um dia, na ordem em que entraram.
    pub(super) fn planted_on(&self, day: NaiveDate) -> Vec<&GardenBlock> {
        let mut plants = self.planted();
        plants.retain(|(_, block)| block.day() == day);
        plants.into_iter().map(|(_, block)| block).collect()
    }

    /// Últimas plantas do dia como espécie e tamanho, para o cartão da Início.
    #[must_use]
    pub fn patio(&self, today: NaiveDate, room: usize) -> Vec<&GardenBlock> {
        let plants = self.planted_on(today);
        let skip = plants.len().saturating_sub(room);
        plants.into_iter().skip(skip).collect()
    }

    pub(super) fn has_older(&self, today: NaiveDate) -> bool {
        let first = self.blocks.first().map(GardenBlock::day);
        first.is_some_and(|day| day < self.period(today).first)
    }

    /// Dias mostrados agora.
    pub(super) fn period(&self, today: NaiveDate) -> Period {
        let back = self.back;
        match self.span {
            GardenSpan::Day => {
                let day = today - Days::new(u64::from(back));
                Period {
                    first: day,
                    last: day,
                    label: day_label(day, today),
                }
            }
            GardenSpan::Week => {
                let last = today - Days::new(u64::from(back) * 7);
                let first = last - Days::new(6);
                let head = if first.month() == last.month() {
                    first.day().to_string()
                } else {
                    format!("{} de {}", first.day(), month_name_pt(first.month()))
                };
                Period {
                    first,
                    last,
                    label: format!("{head} – {} de {}", last.day(), month_name_pt(last.month())),
                }
            }
            GardenSpan::Month => {
                let start = today.with_day(1).unwrap_or(today);
                let first = start - Months::new(back);
                Period {
                    first,
                    last: first + Months::new(1) - Days::new(1),
                    label: format!(
                        "{} de {}",
                        capital(month_name_pt(first.month())),
                        first.year()
                    ),
                }
            }
            GardenSpan::Year => {
                let year = today.year() - i32::try_from(back).unwrap_or(0);
                Period {
                    first: NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(today),
                    last: NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(today),
                    label: year.to_string(),
                }
            }
        }
    }

    /// Plantas e minutos do período, contando no tempo também o que não virou planta.
    pub(super) fn totals(&self, period: &Period) -> (usize, u32) {
        let planted = self.planted();
        let plants = planted.iter().filter(|(_, b)| period.holds(b.day()));
        let blocks = self.blocks.iter().filter(|b| period.holds(b.day()));
        (plants.count(), blocks.map(|b| b.minutes).sum())
    }

    /// Canteiros do período; `paint` dá a cor da plaquinha.
    pub(super) fn beds(
        &self,
        period: &Period,
        today: NaiveDate,
        paint: impl Fn(&GardenBlock) -> CategoryColor,
    ) -> Vec<GardenBed> {
        let mut plants = self.planted();
        plants.retain(|(_, block)| period.holds(block.day()));
        let plant = |&(id, block): &(usize, &GardenBlock)| BedPlant {
            id,
            species: block.species,
            stage: block.stage(),
            tag: (self.span == GardenSpan::Day).then(|| paint(block)),
            hint: [
                block.species.label().to_string(),
                title_of(block).to_string(),
                format!(
                    "{} {} · {} · {} min",
                    block.day().day(),
                    short_month(block.day().month()),
                    block.started_at.format("%H:%M"),
                    block.minutes
                ),
            ],
        };
        match self.span {
            GardenSpan::Day => day_beds(&plants, self.back == 0, plant),
            GardenSpan::Week => (0..7)
                .map(|n| {
                    let day = period.first + Days::new(n);
                    let mine = on(&plants, day);
                    let name = format!("{} {}", short_weekday(day), day.day());
                    let time = self.minutes_on(day);
                    let rest = if time == 0 {
                        "descanso".to_string()
                    } else {
                        duration(time)
                    };
                    let skip = mine.len().saturating_sub(WEEK_PLANTS);
                    GardenBed {
                        plants: mine[skip..].iter().map(plant).collect(),
                        label: Some([format!("{name} · {rest}"), name]),
                        today: day == today,
                        ..GardenBed::default()
                    }
                })
                .collect(),
            GardenSpan::Month => month_days(period)
                .map(|day| {
                    let soil = match day {
                        day if !period.holds(day) => Soil::Grass,
                        day if day > today => Soil::Resting,
                        _ => Soil::Tilled,
                    };
                    let label = period.holds(day).then(|| {
                        let number = day.day().to_string();
                        [number.clone(), number]
                    });
                    GardenBed {
                        plants: tallest(on(&plants, day), MONTH_PLANTS)
                            .iter()
                            .map(plant)
                            .collect(),
                        label,
                        today: day == today,
                        soil,
                        ..GardenBed::default()
                    }
                })
                .collect(),
            GardenSpan::Year => (1..=12)
                .map(|month| {
                    let mine: Vec<_> = plants
                        .iter()
                        .filter(|(_, block)| block.day().month() == month)
                        .copied()
                        .collect();
                    let minutes: u32 = mine.iter().map(|(_, block)| block.minutes).sum();
                    let room = minutes.div_ceil(MINUTES_PER_SAMPLE).min(YEAR_PLANTS);
                    let name = short_month(month);
                    GardenBed {
                        plants: tallest(mine, usize::try_from(room).unwrap_or(0))
                            .iter()
                            .map(plant)
                            .collect(),
                        label: Some([format!("{name} · {} h", minutes / 60), name.to_string()]),
                        today: (period.first.year(), month) == (today.year(), today.month()),
                        ..GardenBed::default()
                    }
                })
                .collect(),
        }
    }

    pub(crate) fn minutes_on(&self, day: NaiveDate) -> u32 {
        let mine = self.blocks.iter().filter(|block| block.day() == day);
        mine.map(|block| block.minutes).sum()
    }
}

type Planted<'a> = (usize, &'a GardenBlock);

fn day_beds(
    plants: &[Planted<'_>],
    open: bool,
    plant: impl Fn(&Planted<'_>) -> BedPlant,
) -> Vec<GardenBed> {
    // Hoje sempre sobra um canteiro para o próximo bloco.
    let room = DAY_BEDS - usize::from(open);
    let shown = &plants[plants.len().saturating_sub(room)..];
    let mut beds: Vec<GardenBed> = shown
        .iter()
        .map(|item| {
            let start = item.1.started_at.format("%H:%M").to_string();
            GardenBed {
                plants: vec![plant(item)],
                label: Some([format!("{start} · {} min", item.1.minutes), start]),
                ..GardenBed::default()
            }
        })
        .collect();
    if open {
        beds.push(GardenBed {
            label: Some(["próximo bloco".to_string(), "próximo".to_string()]),
            next: true,
            ..GardenBed::default()
        });
    }
    beds.resize_with(DAY_BEDS, GardenBed::default);
    beds
}

fn on<'a>(plants: &[Planted<'a>], day: NaiveDate) -> Vec<Planted<'a>> {
    let mine = plants.iter().filter(|(_, block)| block.day() == day);
    mine.copied().collect()
}

/// As de mais minutos primeiro.
fn tallest(mut plants: Vec<Planted<'_>>, room: usize) -> Vec<Planted<'_>> {
    plants.sort_by_key(|(_, block)| std::cmp::Reverse(block.minutes));
    plants.truncate(room);
    plants
}

/// Semanas inteiras, de segunda a domingo, que cobrem o mês.
fn month_days(period: &Period) -> impl Iterator<Item = NaiveDate> + use<> {
    let before = u64::from(period.first.weekday().num_days_from_monday());
    let after = u64::from(6 - period.last.weekday().num_days_from_monday());
    let start = period.first - Days::new(before);
    let end = period.last + Days::new(after);
    start.iter_days().take_while(move |day| *day <= end)
}

/// O que foi focado, ou o nome de um bloco sem alvo.
pub(super) fn title_of(block: &GardenBlock) -> &str {
    block.title.as_deref().unwrap_or("Bloco livre")
}

/// Projeto ou matéria do bloco.
pub(super) fn area_of(block: &GardenBlock) -> &str {
    let loose = if block.reading { "Leitura" } else { "Livre" };
    block.area.as_deref().unwrap_or(loose)
}

/// `45 min`, `3 h` ou `4 h 25`.
pub(super) fn duration(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, rest) => format!("{hours} h {rest:02}"),
    }
}

pub(super) fn end_of(block: &GardenBlock) -> DateTime<Utc> {
    block.started_at + chrono::Duration::minutes(i64::from(block.minutes))
}

/// `Hoje`, `Ontem` ou `qui, 17 dez`.
pub(super) fn when(day: NaiveDate, today: NaiveDate) -> String {
    match (today - day).num_days() {
        0 => "Hoje".to_string(),
        1 => "Ontem".to_string(),
        _ => format!(
            "{}, {} {}",
            short_weekday(day),
            day.day(),
            short_month(day.month())
        ),
    }
}

fn day_label(day: NaiveDate, today: NaiveDate) -> String {
    let mut label = format!(
        "{}, {} de {}",
        weekday_full_pt(day.weekday()),
        day.day(),
        month_name_pt(day.month())
    );
    if day.year() != today.year() {
        label = format!("{label} de {}", day.year());
    }
    label
}

pub(super) const fn short_month(month: u32) -> &'static str {
    match month {
        1 => "jan",
        2 => "fev",
        3 => "mar",
        4 => "abr",
        5 => "mai",
        6 => "jun",
        7 => "jul",
        8 => "ago",
        9 => "set",
        10 => "out",
        11 => "nov",
        _ => "dez",
    }
}

/// Dias da semana a partir de segunda.
pub(super) const WEEKDAYS: [&str; 7] = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];

pub(super) fn short_weekday(day: NaiveDate) -> &'static str {
    WEEKDAYS[day.weekday() as usize]
}

pub(super) fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    fn block(month: u32, day: u32, hour: u32, minutes: u32) -> GardenBlock {
        GardenBlock {
            id: EntityId::new_v7(),
            title: None,
            area: None,
            task_id: None,
            subject_id: None,
            started_at: Utc.with_ymd_and_hms(2026, month, day, hour, 0, 0).unwrap(),
            minutes,
            interrupted: false,
            reading: false,
            questions: (0, 0),
            note: None,
            species: Species::Daisy,
        }
    }

    fn garden(blocks: Vec<GardenBlock>) -> GardenState {
        GardenState {
            blocks,
            ..GardenState::default()
        }
    }

    fn beds(state: &GardenState, today: NaiveDate) -> Vec<GardenBed> {
        state.beds(&state.period(today), today, |_| CategoryColor::Sage)
    }

    #[test]
    fn today_always_keeps_a_bed_for_the_next_block() {
        let today = day(12, 23);
        let many = (0..14).map(|n| block(12, 23, 6 + n, 25)).collect();
        for blocks in [Vec::new(), many] {
            let beds = beds(&garden(blocks), today);
            assert_eq!(beds.len(), 12);
            assert_eq!(beds.iter().filter(|bed| bed.next).count(), 1);
        }
    }

    #[test]
    fn a_past_day_has_no_next_bed() {
        let mut state = garden(vec![block(12, 22, 9, 25), block(12, 23, 9, 25)]);
        state.update(GardenMessage::Older, day(12, 23));

        let beds = beds(&state, day(12, 23));

        assert_eq!(state.period(day(12, 23)).label, "Terça, 22 de dezembro");
        assert_eq!(beds.iter().filter(|bed| bed.next).count(), 0);
        assert_eq!(beds.iter().map(|bed| bed.plants.len()).sum::<usize>(), 1);
    }

    #[test]
    fn walking_back_stops_at_the_first_block() {
        let mut state = garden(vec![block(12, 22, 9, 25)]);
        for _ in 0..5 {
            state.update(GardenMessage::Older, day(12, 23));
        }
        assert_eq!(state.back, 1);
        for _ in 0..5 {
            state.update(GardenMessage::Newer, day(12, 23));
        }
        assert_eq!(state.back, 0);
    }

    #[test]
    fn the_month_fills_whole_weeks_and_rests_the_days_ahead() {
        let mut state = garden(vec![block(12, 23, 9, 25)]);
        state.span = GardenSpan::Month;

        let beds = beds(&state, day(12, 23));

        assert_eq!(beds.len() % 7, 0);
        let of = |soil| beds.iter().filter(|bed| bed.soil == soil).count();
        assert_eq!(of(Soil::Tilled), 23);
        assert_eq!(of(Soil::Resting), 8);
        assert_eq!(beds.iter().filter(|bed| bed.today).count(), 1);
    }

    #[test]
    fn a_month_of_31_days_counts_back_through_short_months() {
        let mut state = garden(vec![block(1, 5, 9, 25)]);
        state.span = GardenSpan::Month;
        state.back = 1;
        assert_eq!(state.period(day(3, 31)).label, "Fevereiro de 2026");
    }

    #[test]
    fn crowded_periods_keep_the_longest_blocks() {
        let mut state = garden((0..6).map(|n| block(12, 10, 8 + n, 10 + n * 10)).collect());
        state.span = GardenSpan::Month;

        let beds = beds(&state, day(12, 23));

        let plants = &beds
            .iter()
            .find(|bed| !bed.plants.is_empty())
            .unwrap()
            .plants;
        let ids: Vec<_> = plants.iter().map(|plant| plant.id).collect();
        assert_eq!(ids, [5, 4, 3, 2]);
    }

    #[test]
    fn a_seedling_waits_in_the_nursery_and_not_in_a_bed() {
        let mut seedling = block(12, 23, 10, 12);
        seedling.interrupted = true;
        let id = seedling.id;
        let mut state = garden(vec![block(12, 23, 9, 25), seedling]);
        assert_eq!(state.planted_on(day(12, 23)).len(), 1);

        state.update(GardenMessage::Touch(GardenTouch::Nursery), day(12, 23));
        assert_eq!(state.current().map(|block| block.id), Some(id));

        state.grow(block(12, 23, 11, 25));
        assert_eq!(state.planted_on(day(12, 23)).len(), 3);
        assert_eq!(state.nursery().len(), 0);
    }

    #[test]
    fn only_an_earned_seed_can_be_chosen() {
        let mut state = garden(vec![block(12, 23, 9, 25)]);
        let mut choose = |species| state.update(GardenMessage::ChooseSeed(species), day(12, 23));
        assert_eq!(
            choose(Species::Daisy),
            Some(GardenRequest::Seed(Species::Daisy))
        );
        assert_eq!(choose(Species::Jabuticaba), None);
    }

    #[test]
    fn opening_a_plant_opens_its_shelf() {
        let mut state = GardenState::default();
        state.update(GardenMessage::OpenSpecies(Species::Guardian), day(12, 23));
        assert_eq!(state.shelf, Some(HerbariumShelf::Special));
        state.update(
            GardenMessage::OpenShelf(HerbariumShelf::Common),
            day(12, 23),
        );
        assert_eq!(state.shelf, Some(HerbariumShelf::Common));
        assert_eq!(state.species, Some(Species::Guardian));
    }

    #[test]
    fn planting_takes_the_typed_text_once() {
        let mut state = GardenState::default();
        state.update(
            GardenMessage::DraftChanged("  Lista 3 ".to_string()),
            day(12, 23),
        );
        let first = state.update(GardenMessage::Plant, day(12, 23));
        assert_eq!(
            first,
            Some(GardenRequest::Plant(Some("Lista 3".to_string())))
        );
        let second = state.update(GardenMessage::Plant, day(12, 23));
        assert_eq!(second, Some(GardenRequest::Plant(None)));
    }

    #[test]
    fn durations_read_like_a_clock() {
        assert_eq!(duration(45), "45 min");
        assert_eq!(duration(180), "3 h");
        assert_eq!(duration(265), "4 h 25");
    }
}
