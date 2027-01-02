//! Jardim, pet e os desenhos, prontos em SVG.

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use estudy_app::{AchievementsService, GardenService, Look, ShopService};
use estudy_art::{
    GardenLight, Moment, PetLook, PetPlace, PetPose, PetPrefs, Scene, ThemeMode, alone, flair,
    lone_plant, patio, pet_svg, petted, scene_svg,
};
use estudy_domain::{GardenBlock, GardenStats, Species, Stage};

use super::{Core, Failure, FailureKind, count, rank, wall};

/// Canteiros mostrados de uma vez.
const BEDS: usize = 12;

/// Semente do herbário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedItem {
    /// Nome curto, para [`Core::choose_seed`] e [`Core::plant`].
    pub key: String,
    /// Nome.
    pub name: String,
    /// O que fazer para ganhar.
    pub rule: String,
    /// Quanto já foi feito.
    pub done: u32,
    /// Quanto é preciso.
    pub needed: u32,
    /// Já pode ser plantada.
    pub earned: bool,
    /// 0 comum, 1 rara, 2 lendária.
    pub rarity: u32,
    /// Família, no singular.
    pub kind: String,
    /// Quantas a pessoa já cultivou.
    pub grown: u32,
}

/// O que a tela Jardim mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GardenPage {
    /// Desenho das plantas desta semana.
    pub scene: String,
    /// Plantas desta semana.
    pub week_plants: u32,
    /// Plantas desde o começo.
    pub plants: u32,
    /// Minutos em foco desde o começo.
    pub minutes: u32,
    /// Blocos completos seguidos.
    pub streak: u32,
    /// Minutos de cada dia da semana, de segunda a domingo.
    pub week: Vec<u32>,
    /// Posição de hoje em `week`.
    pub today_index: u32,
    /// Semente do próximo bloco.
    pub seed: String,
    /// A mais perto de ser ganha.
    pub almost: Option<SeedItem>,
    /// Todas.
    pub seeds: Vec<SeedItem>,
}

/// O que o pet está fazendo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetMood {
    /// Sentado.
    Sit,
    /// Dormindo.
    Sleep,
    /// Lendo.
    Read,
    /// Comemorando.
    Cheer,
}

/// Um quadro do pet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PetFrame {
    /// Desenho.
    pub svg: String,
    /// Milissegundos até o próximo quadro diferente.
    pub wait_ms: u32,
}

impl Core {
    /// O Jardim desta semana, com a cena no tamanho pedido.
    pub fn garden(
        &self,
        width: f32,
        height: f32,
        dark: bool,
        now: i64,
    ) -> Result<GardenPage, Failure> {
        let now = wall(now)?;
        let day = now.date_naive();
        let conn = &self.lock().0;
        let blocks = GardenService::blocks(conn)?;
        let stats = GardenStats::of(&blocks, day);
        let seed = GardenService::seed(conn)?;
        let since = monday(day);
        let grown: Vec<_> = blocks
            .iter()
            .filter(|block| block.grew() && block.day() >= since)
            .map(|block| (block.species, block.stage()))
            .collect();
        let shown = &grown[grown.len().saturating_sub(BEDS)..];
        let scene = patio(
            light(now, dark),
            (shown, AchievementsService::log(conn)?.placed),
            (width, height),
            (0.0, "#000000"),
        );
        let (week, today_index) = week(&blocks, day);
        Ok(GardenPage {
            scene,
            week_plants: count(grown.len()),
            plants: count(stats.finished + stats.interrupted),
            minutes: stats.minutes,
            streak: count(stats.streak),
            week,
            today_index,
            seed: seed.key().to_string(),
            almost: stats
                .almost()
                .map(|(species, _)| seed_item(&stats, &blocks, species)),
            seeds: Species::ALL
                .into_iter()
                .map(|species| seed_item(&stats, &blocks, species))
                .collect(),
        })
    }

    /// Escolhe a semente do próximo bloco.
    pub fn choose_seed(&self, key: String, now: i64) -> Result<(), Failure> {
        let species = species(&key)?;
        GardenService::choose_seed(&self.lock().0, species, wall(now)?)?;
        Ok(())
    }

    /// Desenho de uma planta depois de `minutes` de foco; sem `key`, da semente escolhida.
    ///
    /// Com `ghost`, só a silhueta nessa cor.
    pub fn plant(
        &self,
        key: Option<String>,
        minutes: u32,
        ghost: Option<String>,
        dark: bool,
        now: i64,
    ) -> Result<String, Failure> {
        let species = match key {
            Some(key) => species(&key)?,
            None => GardenService::seed(&self.lock().0)?,
        };
        let look = (species, Stage::of(minutes));
        Ok(lone_plant(light(wall(now)?, dark), look, ghost.as_deref()))
    }

    /// Um quadro do pet, `seconds` depois de ele aparecer; vazio quando a pessoa o escondeu.
    pub fn pet(
        &self,
        mood: PetMood,
        seconds: f32,
        touched: Option<f32>,
    ) -> Result<Option<PetFrame>, Failure> {
        let conn = &self.lock().0;
        let prefs = PetPrefs::from_text(&Look::load(conn)?.pet);
        let Some(mut look) = prefs.companion().at(PetPlace::Home) else {
            return Ok(None);
        };
        look.head = AchievementsService::log(conn)?.worn;
        Ok(Some(drawn(look, mood, seconds, touched)))
    }

    /// O pet com itens da Loja, sem gravar nada.
    pub fn pet_wearing(
        &self,
        items: Vec<String>,
        mood: PetMood,
        seconds: f32,
        touched: Option<f32>,
    ) -> Result<PetFrame, Failure> {
        let conn = &self.lock().0;
        let mut look = ShopService::pet_wearing(&Look::load(conn)?.pet, &items)
            .choice
            .look;
        look.head = AchievementsService::log(conn)?.worn;
        Ok(drawn(look, mood, seconds, touched))
    }

    /// Nome que a pessoa deu ao pet.
    pub fn pet_name(&self) -> Result<String, Failure> {
        let prefs = PetPrefs::from_text(&Look::load(&self.lock().0)?.pet);
        Ok(prefs.display_name().to_string())
    }

    /// Paisagem de Hoje, no tamanho pedido; vazia quando a pessoa prefere sem fundo.
    pub fn landscape(
        &self,
        width: f32,
        height: f32,
        dark: bool,
    ) -> Result<Option<String>, Failure> {
        let look = Look::load(&self.lock().0)?;
        let scene = scene_of(look.banner(), look.theme());
        Ok(scene.map(|scene| scene_svg((scene, mode(dark)), (width, height), 0.0, "#000000")))
    }

    /// O fundo de um item da Loja; vazio para o que não é paisagem.
    pub fn backdrop(
        &self,
        item: String,
        width: f32,
        height: f32,
        dark: bool,
    ) -> Result<Option<String>, Failure> {
        let look = Look::load(&self.lock().0)?;
        let theme = item.strip_prefix("tema_").unwrap_or(look.theme());
        let scene = scene_of(&item, theme);
        Ok(scene.map(|scene| scene_svg((scene, mode(dark)), (width, height), 0.0, "#000000")))
    }
}

/// A cena de um fundo da Loja; o do tema acompanha as cores escolhidas.
fn scene_of(banner: &str, theme: &str) -> Option<Scene> {
    Some(match banner {
        "fundo_liso" => return None,
        "fundo_mar" => Scene::Sea,
        "fundo_cidade" => Scene::City,
        "fundo_cafe" => Scene::Cafe,
        "fundo_cerejeiras" => Scene::Cherry,
        "fundo_floresta" => Scene::Forest,
        "fundo_neve" => Scene::Snow,
        "fundo_recife" => Scene::Reef,
        "fundo_carta" => Scene::Chart,
        "fundo_fliperama" => Scene::Arcade,
        "fundo_aurora" => Scene::Aurora,
        _ => match theme {
            "menta" => Scene::Sea,
            "cyber" => Scene::City,
            "amber" => Scene::Cafe,
            "sakura" | "lavanda" => Scene::Cherry,
            "aquario" => Scene::Reef,
            "navegacao" => Scene::Chart,
            "fliperama" => Scene::Arcade,
            _ => Scene::Forest,
        },
    })
}

fn drawn(look: PetLook, mood: PetMood, seconds: f32, touched: Option<f32>) -> PetFrame {
    let pose = match mood {
        PetMood::Sit => PetPose::Sit,
        PetMood::Sleep => PetPose::Sleep,
        PetMood::Read => PetPose::Read,
        PetMood::Cheer => PetPose::Cheer,
    };
    let (moment, wait) = frame(look.rarity(), pose, seconds, touched);
    PetFrame {
        svg: pet_svg(look, pose, moment),
        wait_ms: millis(wait),
    }
}

/// O pet parado, para miniaturas.
pub(super) fn still_pet(look: PetLook) -> String {
    drawn(look, PetMood::Sit, 0.0, None).svg
}

fn frame(
    rarity: estudy_domain::Rarity,
    pose: PetPose,
    seconds: f32,
    touched: Option<f32>,
) -> (Moment, f32) {
    let (mut moment, mut wait) = alone(pose, seconds);
    if let Some(since) = touched {
        (moment, wait) = petted(pose, since, moment);
    }
    let (step, left) = flair(rarity, seconds, touched.is_some());
    moment.flair = step;
    (moment, wait.min(left))
}

/// Minutos de cada dia da semana de `today` e a posição dele.
pub(super) fn week(blocks: &[GardenBlock], today: NaiveDate) -> (Vec<u32>, u32) {
    let first = monday(today);
    let mut week = vec![0_u32; 7];
    for block in blocks {
        let at = usize::try_from((block.day() - first).num_days()).ok();
        if let Some(day) = at.and_then(|at| week.get_mut(at)) {
            *day += block.minutes;
        }
    }
    (week, today.weekday().num_days_from_monday())
}

fn monday(day: NaiveDate) -> NaiveDate {
    day - chrono::Days::new(day.weekday().num_days_from_monday().into())
}

fn seed_item(stats: &GardenStats, blocks: &[GardenBlock], species: Species) -> SeedItem {
    let progress = stats.progress(species);
    let grown = blocks
        .iter()
        .filter(|block| block.species == species && block.grew());
    SeedItem {
        key: species.key().to_string(),
        name: species.label().to_string(),
        rule: species.rule().to_string(),
        done: progress.done.min(progress.needed),
        needed: progress.needed,
        earned: progress.earned(),
        rarity: rank(species.rarity()),
        kind: species.kind().label().to_string(),
        grown: count(grown.count()),
    }
}

fn species(key: &str) -> Result<Species, Failure> {
    Species::from_key(key).ok_or_else(|| Failure {
        kind: FailureKind::NotFound,
        message: "planta não encontrada".to_string(),
    })
}

const fn mode(dark: bool) -> ThemeMode {
    if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

fn light(now: DateTime<Utc>, dark: bool) -> GardenLight {
    GardenLight::at(now.hour(), now.month(), mode(dark))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn millis(seconds: f32) -> u32 {
    (seconds.clamp(0.0, 60.0) * 1000.0).ceil() as u32
}
