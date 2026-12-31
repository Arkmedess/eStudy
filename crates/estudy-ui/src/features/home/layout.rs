//! Preferências da Início: fundo do topo, blocos ocultos, ordem das colunas e cidade do clima.

use std::collections::BTreeSet;

use estudy_ui_kit::{Scene, ThemePreset};

/// Fundo da faixa superior.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Wallpaper {
    /// A cena do tema em uso.
    #[default]
    Theme,
    /// Colinas suaves com sol.
    Hills,
    /// Mar, farol e veleiro.
    Sea,
    /// Prédios com janelas acesas.
    City,
    /// Balcão de café.
    Cafe,
    /// Cerejeiras em flor.
    Cherry,
    /// Pinheiros na neblina.
    Forest,
    /// Cabana na neve.
    Snow,
    /// Aurora boreal sobre um lago.
    Aurora,
    /// Fundo do mar.
    Reef,
    /// Carta náutica.
    Chart,
    /// Tela de fliperama.
    Arcade,
    /// Papel pautado.
    Paper,
    /// Sem fundo.
    Plain,
}

/// Bloco que pode ser ocultado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HomeBlock {
    /// Kanban das tarefas.
    Tasks,
    /// Pendências e agenda do dia.
    Day,
    /// Relógio de foco.
    Clock,
    /// Vasos e mascote.
    Garden,
    /// Leitura em andamento.
    Book,
    /// Espaço reservado para finanças.
    Finance,
}

/// Coluna da grade; a ordem é escolhida pelo usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeColumn {
    /// Kanban.
    Tasks,
    /// Seu dia.
    Day,
    /// Relógio, jardim, leitura e finanças.
    Side,
}

impl Wallpaper {
    /// Opções na ordem do painel.
    pub const ALL: [Self; 14] = [
        Self::Theme,
        Self::Hills,
        Self::Sea,
        Self::City,
        Self::Cafe,
        Self::Cherry,
        Self::Forest,
        Self::Snow,
        Self::Aurora,
        Self::Reef,
        Self::Chart,
        Self::Arcade,
        Self::Paper,
        Self::Plain,
    ];

    /// Chave gravada no arquivo de preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            // Até a 0.8 só havia as colinas, gravadas mesmo por quem nunca escolheu fundo.
            Self::Theme => "hills",
            Self::Hills => "meadow",
            Self::Sea => "sea",
            Self::City => "city",
            Self::Cafe => "cafe",
            Self::Cherry => "cherry",
            Self::Forest => "forest",
            Self::Snow => "snow",
            Self::Aurora => "aurora",
            Self::Reef => "reef",
            Self::Chart => "chart",
            Self::Arcade => "arcade",
            Self::Paper => "paper",
            Self::Plain => "plain",
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Theme => "Do tema",
            Self::Hills => "Colinas",
            Self::Sea => "Mar",
            Self::City => "Cidade",
            Self::Cafe => "Café",
            Self::Cherry => "Cerejeiras",
            Self::Forest => "Floresta",
            Self::Snow => "Neve",
            Self::Aurora => "Aurora",
            Self::Reef => "Recife",
            Self::Chart => "Carta náutica",
            Self::Arcade => "Fliperama",
            Self::Paper => "Papel",
            Self::Plain => "Sem fundo",
        }
    }

    /// Cena desenhada pelo kit; `None` para colinas, papel e sem fundo.
    #[must_use]
    pub const fn scene(self, preset: ThemePreset) -> Option<Scene> {
        match self {
            Self::Theme => preset.scene(),
            Self::Sea => Some(Scene::Sea),
            Self::City => Some(Scene::City),
            Self::Cafe => Some(Scene::Cafe),
            Self::Cherry => Some(Scene::Cherry),
            Self::Forest => Some(Scene::Forest),
            Self::Snow => Some(Scene::Snow),
            Self::Aurora => Some(Scene::Aurora),
            Self::Reef => Some(Scene::Reef),
            Self::Chart => Some(Scene::Chart),
            Self::Arcade => Some(Scene::Arcade),
            Self::Hills | Self::Paper | Self::Plain => None,
        }
    }
}

impl HomeBlock {
    /// Blocos na ordem do painel.
    pub const ALL: [Self; 6] = [
        Self::Tasks,
        Self::Day,
        Self::Clock,
        Self::Garden,
        Self::Book,
        Self::Finance,
    ];

    /// Chave gravada no arquivo de preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Day => "day",
            Self::Clock => "clock",
            Self::Garden => "garden",
            Self::Book => "book",
            Self::Finance => "finance",
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Tasks => "Tarefas",
            Self::Day => "Seu dia",
            Self::Clock => "Relógio",
            Self::Garden => "Jardim",
            Self::Book => "Leitura",
            Self::Finance => "Finanças",
        }
    }
}

impl HomeColumn {
    /// Ordem inicial das colunas.
    pub const DEFAULT_ORDER: [Self; 3] = [Self::Tasks, Self::Day, Self::Side];

    /// Chave gravada no arquivo de preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Day => "day",
            Self::Side => "side",
        }
    }

    /// Nome exibido em Ajustes.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Tasks => "Tarefas",
            Self::Day => "Seu dia",
            Self::Side => "Pomodoro",
        }
    }
}

/// O que Ajustes muda na Início.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutMessage {
    /// Troca o fundo da faixa superior.
    SetWallpaper(Wallpaper),
    /// Oculta ou mostra um bloco.
    ToggleBlock(HomeBlock),
    /// Desloca a coluna uma posição (`-1` esquerda, `1` direita).
    MoveColumn(HomeColumn, i8),
    /// Texto digitado no campo de cidade.
    CityChanged(String),
    /// Grava a cidade digitada.
    SubmitCity,
    /// Confirma que um compromisso passado aconteceu (chave `id@data`).
    ConfirmOccurrence(String),
}

/// Preferências da Início. `city_draft` não é gravado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomePrefs {
    /// Fundo escolhido.
    pub wallpaper: Wallpaper,
    /// Blocos ocultos.
    pub hidden: BTreeSet<HomeBlock>,
    /// Ordem das colunas, da esquerda para a direita.
    pub columns: [HomeColumn; 3],
    /// Vazia mantém o clima desligado.
    pub city: String,
    /// Compromissos já confirmados, no formato `id@data`.
    pub confirmed: BTreeSet<String>,
    /// Cidade em digitação.
    pub city_draft: String,
}

impl Default for HomePrefs {
    fn default() -> Self {
        Self {
            wallpaper: Wallpaper::default(),
            hidden: BTreeSet::new(),
            columns: HomeColumn::DEFAULT_ORDER,
            city: String::new(),
            confirmed: BTreeSet::new(),
            city_draft: String::new(),
        }
    }
}

impl HomePrefs {
    /// Indica se o bloco está visível.
    #[must_use]
    pub fn shows(&self, block: HomeBlock) -> bool {
        !self.hidden.contains(&block)
    }

    /// Aplica a mensagem e indica se há algo novo para gravar.
    pub fn apply(&mut self, message: LayoutMessage) -> bool {
        match message {
            LayoutMessage::CityChanged(draft) => {
                self.city_draft = draft;
                false
            }
            LayoutMessage::SubmitCity => {
                let city = self.city_draft.trim().to_string();
                let changed = city != self.city;
                self.city = city;
                changed
            }
            LayoutMessage::SetWallpaper(wallpaper) => {
                let changed = wallpaper != self.wallpaper;
                self.wallpaper = wallpaper;
                changed
            }
            LayoutMessage::ToggleBlock(block) => {
                if !self.hidden.remove(&block) {
                    self.hidden.insert(block);
                }
                true
            }
            LayoutMessage::MoveColumn(column, step) => self.move_column(column, step),
            LayoutMessage::ConfirmOccurrence(key) => self.confirmed.insert(key),
        }
    }

    fn move_column(&mut self, column: HomeColumn, step: i8) -> bool {
        let Some(from) = self.columns.iter().position(|c| *c == column) else {
            return false;
        };
        let Some(to) = from
            .checked_add_signed(isize::from(step))
            .filter(|to| *to < self.columns.len())
        else {
            return false;
        };
        self.columns.swap(from, to);
        true
    }

    /// Formato `chave=valor` por linha.
    #[must_use]
    pub fn to_text(&self) -> String {
        let hidden: Vec<_> = self.hidden.iter().map(|b| b.key()).collect();
        let columns = self.columns.map(HomeColumn::key);
        let confirmed: Vec<_> = self.confirmed.iter().map(String::as_str).collect();
        format!(
            "wallpaper={}\nhidden={}\ncolumns={}\ncity={}\nconfirmed={}\n",
            self.wallpaper.key(),
            hidden.join(","),
            columns.join(","),
            self.city.replace(['\n', '\r'], " "),
            confirmed.join(","),
        )
    }

    /// Lê o formato de [`Self::to_text`]; linhas desconhecidas ou inválidas são ignoradas.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut prefs = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "wallpaper" => {
                    if let Some(found) = Wallpaper::ALL.into_iter().find(|w| w.key() == value) {
                        prefs.wallpaper = found;
                    }
                }
                "hidden" => {
                    prefs.hidden = value
                        .split(',')
                        .filter_map(|k| HomeBlock::ALL.into_iter().find(|b| b.key() == k))
                        .collect();
                }
                "columns" => {
                    if let Some(columns) = parse_columns(value) {
                        prefs.columns = columns;
                    }
                }
                "city" => prefs.city = value.trim().to_string(),
                "confirmed" => {
                    prefs.confirmed = value
                        .split(',')
                        .filter(|k| !k.is_empty())
                        .map(str::to_string)
                        .collect();
                }
                _ => {}
            }
        }
        prefs
    }
}

/// Só aceita a lista se trouxer cada coluna exatamente uma vez.
fn parse_columns(value: &str) -> Option<[HomeColumn; 3]> {
    let found: Vec<_> = value
        .split(',')
        .filter_map(|k| HomeColumn::DEFAULT_ORDER.into_iter().find(|c| c.key() == k))
        .collect();
    let columns: [HomeColumn; 3] = found.try_into().ok()?;
    HomeColumn::DEFAULT_ORDER
        .iter()
        .all(|c| columns.contains(c))
        .then_some(columns)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_preferences_are_read_back() {
        let mut prefs = HomePrefs::default();
        prefs.apply(LayoutMessage::SetWallpaper(Wallpaper::Paper));
        prefs.apply(LayoutMessage::ToggleBlock(HomeBlock::Finance));
        prefs.apply(LayoutMessage::MoveColumn(HomeColumn::Side, -1));
        prefs.apply(LayoutMessage::CityChanged(" Recife ".to_string()));
        assert!(prefs.apply(LayoutMessage::SubmitCity));

        let read = HomePrefs::from_text(&prefs.to_text());

        assert_eq!(read.wallpaper, Wallpaper::Paper);
        assert!(!read.shows(HomeBlock::Finance));
        assert_eq!(
            read.columns,
            [HomeColumn::Tasks, HomeColumn::Side, HomeColumn::Day]
        );
        assert_eq!(read.city, "Recife");
    }

    #[test]
    fn old_default_background_follows_the_theme() {
        let read = HomePrefs::from_text("wallpaper=hills");
        assert_eq!(read.wallpaper, Wallpaper::Theme);
        assert_eq!(
            read.wallpaper.scene(ThemePreset::EstudyMenta),
            Some(Scene::Sea)
        );
        assert_eq!(Wallpaper::Hills.scene(ThemePreset::EstudyMenta), None);
    }

    #[test]
    fn confirmed_occurrence_is_remembered() {
        let mut prefs = HomePrefs::default();
        assert!(prefs.apply(LayoutMessage::ConfirmOccurrence("a@2026-12-21".to_string())));

        let read = HomePrefs::from_text(&prefs.to_text());

        assert!(read.confirmed.contains("a@2026-12-21"));
    }

    #[test]
    fn moving_past_the_edge_changes_nothing() {
        let mut prefs = HomePrefs::default();
        assert!(!prefs.apply(LayoutMessage::MoveColumn(HomeColumn::Tasks, -1)));
        assert_eq!(prefs.columns, HomeColumn::DEFAULT_ORDER);
    }

    #[test]
    fn broken_file_falls_back_to_defaults() {
        let read = HomePrefs::from_text("wallpaper=neon\ncolumns=day,day,day\nlixo");
        assert_eq!(read, HomePrefs::default());
    }
}
